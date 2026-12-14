//! Replay additional raw receipts against the same Git extraction as R1.
use super::{Index, Pins};
use crate::{benchmark, delivery_matrix::Candidate, fuzz, resource_campaign, soak};
use anyhow::{Result, ensure};
use serde_json::{Value, json};
use std::path::Path;

fn require_full(manifest: &Value) -> Result<()> {
    ensure!(
        manifest.get("base") == Some(&Value::Null)
            && manifest["r1"]["full"] == true
            && manifest["r1"]["windows_publication"]["required"] == true
            && manifest["coverage"]["required"] == true,
        "candidate evidence requires a full plan without a diff base"
    );
    Ok(())
}

fn bind_engine(controller: &Value, key: &str, revision: &str, files: &Value) -> Result<()> {
    ensure!(
        controller["engine_revision"] == revision
            && controller["dirty"] == false
            && controller[key] == *files,
        "workload engine or driver differs from the candidate"
    );
    Ok(())
}

fn pinned(report: Value, pin: &str) -> Result<Value> {
    ensure!(report["evidence_sha256"] == pin, "campaign pin mismatch");
    Ok(report)
}

pub(super) fn check(
    index: &mut Index,
    pins: &mut Pins,
    root: &Path,
    src: &Path,
    manifest: &Value,
) -> Result<()> {
    require_full(manifest)?;
    let revision = pins.revision.clone();
    let candidate = Candidate::from_tree(revision.clone(), src)?;
    index.check(pins, "fuzz", ["fuzz"], |[pin]| {
        pinned(fuzz::verify(&root.join("fuzz"), &revision, src)?, pin)
    });
    index.check(pins, "benchmark", ["benchmark"], |[pin]| {
        pinned(
            benchmark::verify(&root.join("benchmark"), &revision, src)?,
            pin,
        )
    });
    index.check(pins, "soak", ["soak"], |[pin]| {
        let dir = root.join("soak");
        ensure!(dir.symlink_metadata()?.is_dir(), "invalid soak directory");
        let (report, controller) = soak::replay(&dir, Some(pin))?;
        bind_engine(
            &controller,
            "engine_source_sha256",
            &revision,
            &candidate.files,
        )?;
        Ok(json!({"evidence_sha256":pin,"seconds":controller["seconds"],"summary":report}))
    });
    index.check(pins, "resource", ["resource"], |[pin]| {
        let dir = root.join("resource");
        ensure!(
            dir.symlink_metadata()?.is_dir(),
            "invalid resource directory"
        );
        resource_campaign::verify(
            &dir,
            pin,
            resource_campaign::Profile::Envelope,
            |controller, _| bind_engine(controller, "source_sha256", &revision, &candidate.files),
        )?;
        Ok(json!({"evidence_sha256":pin,"engine_revision":revision,"profile":"envelope"}))
    });
    for lane in Candidate::lanes() {
        index.check(pins, lane, [lane], |[pin]| {
            let dir = root.join(lane);
            ensure!(
                dir.symlink_metadata()?.is_dir(),
                "invalid delivery directory"
            );
            candidate.pinned_lane(&dir, lane, pin)
        });
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_candidate_receipt_is_required_even_after_schedule_success() {
        let dir = crate::support::Scratch::new(&std::env::temp_dir(), "candidate-index").unwrap();
        std::fs::write(
            dir.path().join("Cargo.toml"),
            "[package]\nrust-version='1.100'\n",
        )
        .unwrap();
        let manifest = json!({"base":null,"r1":{"full":true,"windows_publication":{"required":true}},
            "coverage":{"required":true}});
        let expected = [
            "fuzz",
            "benchmark",
            "soak",
            "resource",
            "macos-arm64",
            "linux-arm64",
            "linux-x64",
            "windows-x64",
        ];
        for supplied in [false, true] {
            let mut pins = Pins {
                revision: "candidate".into(),
                plan_sha256: "plan".into(),
                receipts: Default::default(),
            };
            if supplied {
                for key in expected {
                    pins.receipts.insert(key.into(), "missing-file".into());
                }
            }
            let mut index = Index::default();
            index.rows.insert("coverage", json!({"complete":true}));
            assert!(index.complete());
            check(&mut index, &mut pins, dir.path(), dir.path(), &manifest).unwrap();
            assert!(!index.complete());
            assert!(pins.receipts.is_empty());
            assert_eq!(index.rows.len(), 1);
            if supplied {
                assert!(index.missing.is_empty());
                assert_eq!(index.rejected.len(), expected.len());
                assert!(expected.iter().all(|key| index.rejected.contains_key(key)));
            } else {
                assert!(index.rejected.is_empty());
                assert_eq!(index.missing, expected);
            }
        }
    }

    #[test]
    fn candidate_requires_unfiltered_plan_and_every_platform_gate() {
        let full = json!({"base":null,"r1":{"full":true,"windows_publication":{"required":true}},
            "coverage":{"required":true}});
        require_full(&full).unwrap();
        for field in [
            "/base",
            "/r1/full",
            "/r1/windows_publication/required",
            "/coverage/required",
        ] {
            let mut changed = full.clone();
            *changed.pointer_mut(field).unwrap() = json!(false);
            assert!(require_full(&changed).is_err(), "{field}");
        }
    }

    #[test]
    fn campaign_and_driver_identity_are_independent_of_internal_success() {
        let files = json!({"engine":"a","driver":"b"});
        let receipt = json!({"engine_revision":"frozen","dirty":false,"files":files});
        bind_engine(&receipt, "files", "frozen", &files).unwrap();
        for (field, value) in [
            ("/engine_revision", json!("other")),
            ("/dirty", json!(true)),
            ("/files/driver", json!("other")),
            ("/files/engine", json!("other")),
        ] {
            let mut changed = receipt.clone();
            *changed.pointer_mut(field).unwrap() = value;
            assert!(
                bind_engine(&changed, "files", "frozen", &files).is_err(),
                "{field}"
            );
        }
        let report = json!({"evidence_sha256":"expected"});
        pinned(report.clone(), "expected").unwrap();
        assert!(pinned(report, "different").is_err());
    }
}
