//! Partition mutation replays by source module. Keep the complete inventory
//! and both natural observations intact, including the original site indices.
use serde_json::Value;
use std::{env, sync::OnceLock};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Scope {
    Standard,
    LinuxQuota,
}

pub(super) fn quota_module(file: &str) -> Option<&'static str> {
    Some(match file {
        "xtask/src/quota_guest.rs" => "quota_guest",
        "xtask/src/quota_host.rs" => "quota_host",
        "xtask/src/quota_oracle.rs" => "quota_oracle",
        "xtask/src/quota_writeback.rs" => "quota_host::writeback",
        _ => return None,
    })
}

pub(super) fn host() -> String {
    format!("{}-{}", env::consts::OS, env::consts::ARCH)
}

pub(super) fn scope() -> Scope {
    static SELECTED: OnceLock<Scope> = OnceLock::new();
    *SELECTED.get_or_init(|| match env::var_os("WDB_R1_REPLAY") {
        None => Scope::Standard,
        Some(value) if value == "linux-quota" && cfg!(target_os = "linux") => Scope::LinuxQuota,
        Some(value) => panic!("unsupported WDB_R1_REPLAY {value:?} on {}", host()),
    })
}

impl Scope {
    pub(super) fn directory(self) -> &'static str {
        match self {
            Self::Standard => "tier-a",
            Self::LinuxQuota => "tier-a-linux-quota",
        }
    }

    pub(super) fn contains(self, id: &str) -> bool {
        let quota = id
            .strip_prefix("xtask::xtask:")
            .and_then(|rest| rest.split_once(':'))
            .and_then(|(file, _)| quota_module(file))
            .is_some();
        quota == (self == Self::LinuxQuota)
    }

    pub(super) fn includes(self, row: &Value) -> bool {
        self.contains(row["id"].as_str().unwrap())
    }

    pub(super) fn verify(self, report: &Value) {
        assert_eq!(report["host"], host());
        assert_eq!(report["scope"], self.directory());
        let rows = report["cases"].as_array().unwrap();
        assert!(
            !rows.is_empty() && rows.iter().all(|row| self.includes(row)),
            "empty or mixed replay"
        );
    }
}

#[test]
fn quota_replay_rejects_a_different_host_target_or_module() {
    use serde_json::json;
    let q = Scope::LinuxQuota;
    let id = "xtask::xtask:xtask/src/quota_host.rs:1:2:if";
    let report = json!({"host":host(),"scope":q.directory(),"cases":[{"id":id}]});
    q.verify(&report);
    assert!(!Scope::Standard.contains(id));
    assert!(q.contains(&id.replace("quota_host", "quota_writeback")));
    for wrong in [
        id.replace("::xtask:", "::another:"),
        id.replace("quota_host", "quota_host_copy"),
        id.replace("quota_host", "quota_append"),
    ] {
        let mut mixed = report.clone();
        mixed["cases"]
            .as_array_mut()
            .unwrap()
            .push(json!({"id":wrong}));
        assert!(std::panic::catch_unwind(|| q.verify(&mixed)).is_err());
    }
    for (key, value) in [
        ("host", json!("other")),
        ("scope", json!("tier-a")),
        ("cases", json!([])),
    ] {
        let mut invalid = report.clone();
        invalid[key] = value;
        assert!(std::panic::catch_unwind(|| q.verify(&invalid)).is_err());
    }
}
