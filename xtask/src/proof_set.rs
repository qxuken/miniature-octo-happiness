//! Transfer opaque proof archives. The caller supplies an independent trusted
//! manifest and exclusive use of the new output directory.
use crate::assurance::{absolute, fresh_output};
use anyhow::{Context, Result, ensure};
use clap::{Args, Subcommand};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    fs::{self, File},
    io::{Read, Write},
    os::unix::fs::{DirBuilderExt, MetadataExt, OpenOptionsExt},
    path::{Path, PathBuf},
};

const MARKER: &str = "SHA256SUMS";
const PENDING: &str = "SHA256SUMS.partial";
const MAX_MANIFEST: u64 = 1024 * 1024;

#[derive(Args)]
pub struct Options {
    /// Trusted checksum list from the reviewed checkout.
    #[arg(long)]
    manifest: PathBuf,
    /// Archive pool for stage, completed directory for verify or restore.
    #[arg(long)]
    source: PathBuf,
    #[command(subcommand)]
    action: Action,
}

#[derive(Subcommand)]
enum Action {
    /// Copy only the listed archives into a new directory.
    Stage { output: PathBuf },
    /// Reopen and check every archive and the exact directory contents.
    Verify,
    /// Require a verified source set before creating a fresh local copy.
    Restore { output: PathBuf },
}

fn entries(manifest: &str) -> Result<BTreeMap<&str, &str>> {
    let mut files = BTreeMap::new();
    for line in manifest.lines() {
        let (hash, name) = line.split_once("  ").context("expected SHA256  filename")?;
        ensure!(
            hash.len() == 64
                && hash
                    .bytes()
                    .all(|b| b.is_ascii_hexdigit() && !b.is_ascii_uppercase()),
            "invalid SHA-256"
        );
        ensure!(
            name.as_bytes()
                .first()
                .is_some_and(u8::is_ascii_alphanumeric)
                && name
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
                && !name.eq_ignore_ascii_case(MARKER)
                && !name.eq_ignore_ascii_case(PENDING),
            "expected an archive basename"
        );
        ensure!(
            files.insert(name, hash).is_none(),
            "duplicate archive {name}"
        );
    }
    ensure!(!files.is_empty(), "empty proof manifest");
    Ok(files)
}

fn regular(path: &Path) -> Result<File> {
    let file = File::options()
        .read(true)
        .custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK)
        .open(path)
        .with_context(|| format!("open {}", path.display()))?;
    ensure!(
        file.metadata()?.is_file(),
        "expected regular file {}",
        path.display()
    );
    Ok(file)
}

fn read_manifest(path: &Path) -> Result<String> {
    let mut text = String::new();
    regular(path)?
        .take(MAX_MANIFEST + 1)
        .read_to_string(&mut text)?;
    ensure!(
        text.len() as u64 <= MAX_MANIFEST,
        "oversized proof manifest"
    );
    Ok(text)
}

fn create(path: &Path) -> Result<File> {
    Ok(File::options()
        .write(true)
        .create_new(true)
        .mode(0o600)
        .open(path)?)
}

fn verify_files(dir: &Path, files: &BTreeMap<&str, &str>, sealed: bool) -> Result<u64> {
    let mut total = 0u64;
    let mut count = 0usize;
    for entry in fs::read_dir(dir)? {
        let name = entry?.file_name();
        count += 1;
        ensure!(
            (sealed && name == MARKER) || name.to_str().is_some_and(|s| files.contains_key(s)),
            "unexpected entry {name:?}"
        );
    }
    ensure!(
        count == files.len() + usize::from(sealed),
        "incomplete proof set"
    );
    for (&name, &expected) in files {
        let mut digest = Sha256::new();
        let size = std::io::copy(&mut regular(&dir.join(name))?, &mut digest)?;
        ensure!(
            format!("{:x}", digest.finalize()) == expected,
            "digest mismatch for {name}"
        );
        total = total
            .checked_add(size)
            .context("proof byte count overflow")?;
    }
    Ok(total)
}

fn transfer(
    source: &Path,
    output: &Path,
    manifest: &str,
    files: &BTreeMap<&str, &str>,
    mut copy: impl FnMut(&mut File, &mut File) -> std::io::Result<u64>,
    mut sync: impl FnMut(&File) -> std::io::Result<()>,
) -> Result<u64> {
    fs::DirBuilder::new().mode(0o700).create(output)?;
    for &name in files.keys() {
        let mut input = regular(&source.join(name))?;
        let mut out = create(&output.join(name))?;
        copy(&mut input, &mut out).with_context(|| format!("copy {name}"))?;
        sync(&out)?;
    }
    // Hash the destination after closing the writers. A partial or failed
    // transfer must never acquire a completed manifest.
    let total = verify_files(output, files, false)?;
    let pending = output.join(PENDING);
    let mut marker = create(&pending)?;
    marker.write_all(manifest.as_bytes())?;
    sync(&marker)?;
    drop(marker);
    let dir = File::open(output)?;
    sync(&dir)?;
    fs::rename(pending, output.join(MARKER))?;
    sync(&dir)?;
    let parent = File::open(output.parent().context("missing output parent")?)?;
    sync(&parent)?;
    Ok(total)
}

pub fn run(root: &Path, options: Options) -> Result<()> {
    let pin = absolute(root, &options.manifest);
    let manifest = read_manifest(&pin)?;
    let files = entries(&manifest)?;
    let source = absolute(root, &options.source);
    ensure!(
        source.symlink_metadata()?.is_dir(),
        "expected proof directory"
    );
    let verify = || {
        let marker = source.join(MARKER);
        let identity = |path: &Path| -> Result<_> {
            let meta = path
                .symlink_metadata()
                .with_context(|| format!("inspect manifest identity {}", path.display()))?;
            Ok((meta.dev(), meta.ino()))
        };
        ensure!(
            identity(&marker)? != identity(&pin)?,
            "verification requires an independent manifest"
        );
        ensure!(
            read_manifest(&marker)? == manifest,
            "proof manifest mismatch"
        );
        verify_files(&source, &files, true)
    };
    if matches!(options.action, Action::Restore { .. }) {
        verify()?;
    }
    let bytes = match options.action {
        Action::Verify => verify()?,
        Action::Stage { output } | Action::Restore { output } => {
            let output = fresh_output(root, &output)?;
            ensure!(
                !output.starts_with(dunce::canonicalize(&source)?),
                "output inside proof source"
            );
            transfer(
                &source,
                &output,
                &manifest,
                &files,
                std::io::copy,
                File::sync_all,
            )?
        }
    };
    println!(
        "{} proof archives verified, {bytes} bytes, manifest {:x}",
        files.len(),
        Sha256::digest(manifest.as_bytes())
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::support::Scratch;
    use std::os::unix::fs::symlink;

    const PIN: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";
    fn fixture() -> Scratch {
        let scratch = Scratch::new(&std::env::temp_dir(), "proof-set").unwrap();
        let root = scratch.path();
        fs::create_dir(root.join("pool")).unwrap();
        fs::write(root.join("pool/one.zip"), b"abc").unwrap();
        fs::write(root.join("pool/other"), b"ignore").unwrap();
        fs::write(root.join("pins"), format!("{PIN}  one.zip\n")).unwrap();
        scratch
    }
    fn execute(root: &Path, source: &str, action: Action) -> Result<()> {
        run(
            root,
            Options {
                manifest: "pins".into(),
                source: source.into(),
                action,
            },
        )
    }
    fn stage(root: &Path) -> Result<()> {
        execute(
            root,
            "pool",
            Action::Stage {
                output: "copy".into(),
            },
        )
    }
    fn restore(root: &Path, name: &str) -> Result<()> {
        execute(
            root,
            "copy",
            Action::Restore {
                output: name.into(),
            },
        )
    }

    #[test]
    fn copies_only_listed_files_and_requires_fresh_independent_output() {
        let scratch = fixture();
        let root = scratch.path();
        stage(root).unwrap();
        assert!(stage(root).is_err());
        assert!(!root.join("copy/other").exists());
        assert!(restore(root, "copy/nested").is_err());
        symlink(root.join("copy"), root.join("alias")).unwrap();
        assert!(restore(root, "alias/nested").is_err());
        restore(root, "restored").unwrap();
        fs::write(root.join("copy/one.zip"), b"def").unwrap();
        assert!(restore(root, "bad").is_err());
        assert!(!root.join("bad").exists());
        execute(root, "restored", Action::Verify).unwrap();
        assert_eq!(fs::read(root.join("pool/one.zip")).unwrap(), b"abc");
    }

    #[test]
    fn interrupted_or_corrupt_copy_never_counts_as_complete() {
        let scratch = fixture();
        let root = scratch.path();
        fs::write(
            root.join("pins"),
            format!("{PIN}  one.zip\n{PIN}  two.zip\n"),
        )
        .unwrap();
        assert!(stage(root).is_err());
        assert!(root.join("copy/one.zip").is_file());
        assert!(!root.join("copy/SHA256SUMS").exists());
        assert!(restore(root, "bad").is_err());
        fs::write(root.join("pool/two.zip"), b"def").unwrap();
        assert!(
            execute(
                root,
                "pool",
                Action::Stage {
                    output: "corrupt".into()
                }
            )
            .is_err()
        );
        assert!(!root.join("corrupt/SHA256SUMS").exists());
        fs::write(root.join("pool/two.zip"), b"abc").unwrap();
        execute(
            root,
            "pool",
            Action::Stage {
                output: "retry".into(),
            },
        )
        .unwrap();
        execute(root, "retry", Action::Verify).unwrap();
    }

    #[test]
    fn the_stored_manifest_cannot_verify_itself() {
        let scratch = fixture();
        let root = scratch.path();
        stage(root).unwrap();
        fs::hard_link(root.join("copy/SHA256SUMS"), root.join("alias")).unwrap();
        for manifest in ["copy/SHA256SUMS", "alias"] {
            let error = run(
                root,
                Options {
                    source: "copy".into(),
                    manifest: manifest.into(),
                    action: Action::Verify,
                },
            )
            .unwrap_err();
            assert!(error.to_string().contains("independent manifest"));
        }
    }

    #[test]
    fn rejects_extra_missing_replaced_and_aliased_files() {
        let scratch = fixture();
        let root = scratch.path();
        stage(root).unwrap();
        let verify = || execute(root, "copy", Action::Verify);
        let extra = root.join("copy/extra");
        fs::write(&extra, b"abc").unwrap();
        assert!(verify().is_err());
        fs::remove_file(extra).unwrap();
        let marker = root.join("copy").join(MARKER);
        fs::write(&marker, format!("{PIN}  other\n")).unwrap();
        assert!(verify().is_err());
        fs::copy(root.join("pins"), &marker).unwrap();
        let file = root.join("copy/one.zip");
        fs::remove_file(&file).unwrap();
        assert!(verify().is_err());
        symlink(root.join("pool/one.zip"), &file).unwrap();
        assert!(verify().is_err());
        fs::remove_file(file).unwrap();
        fs::create_dir(root.join("copy/one.zip")).unwrap();
        assert!(verify().is_err());
    }

    #[test]
    fn rejects_malformed_duplicate_and_nonlocal_names() {
        for bad in [
            "",
            "invalid",
            "abcd  file",
            &format!("{PIN}  a\n{PIN}  a"),
            &format!("{}  file", PIN.to_uppercase()),
        ] {
            assert!(entries(bad).is_err());
        }
        for name in [
            "", ".", "..", "../x", "/abs", "x/y", "x\\y", "z:x", "a b", "a\0", MARKER, PENDING,
        ] {
            assert!(entries(&format!("{PIN}  {name}")).is_err());
        }
    }

    #[test]
    fn invalid_pins_fail_before_creating_any_output() {
        let scratch = fixture();
        let root = scratch.path();
        let pins = root.join("pins");
        let valid = fs::read(&pins).unwrap();
        fs::remove_file(&pins).unwrap();
        assert!(stage(root).unwrap_err().to_string().starts_with("open "));
        assert!(!root.join("copy").exists());
        // An invalid UTF-8 suffix must not turn into a valid prefix or empty set.
        fs::write(&pins, [valid.as_slice(), &[0xff]].concat()).unwrap();
        let error = stage(root).unwrap_err();
        assert_eq!(
            error.downcast_ref::<std::io::Error>().unwrap().kind(),
            std::io::ErrorKind::InvalidData
        );
        assert!(!root.join("copy").exists());
        fs::write(&pins, [valid.as_slice(), b"malformed"].concat()).unwrap();
        assert_eq!(
            stage(root).unwrap_err().to_string(),
            "expected SHA256  filename"
        );
        assert!(!root.join("copy").exists());
        fs::write(&pins, valid).unwrap();
        stage(root).unwrap();
    }

    #[test]
    fn only_a_verified_set_can_be_restored() {
        let scratch = fixture();
        let root = scratch.path();
        stage(root).unwrap();
        let marker = root.join("copy").join(MARKER);
        fs::remove_file(&marker).unwrap();
        // The payload alone is valid. Copying it would silently reseal an interrupted set.
        for error in [
            execute(root, "copy", Action::Verify).unwrap_err(),
            restore(root, "restore").unwrap_err(),
        ] {
            assert!(error.to_string().starts_with("inspect manifest identity "));
            assert!(error.to_string().ends_with("copy/SHA256SUMS"));
            assert_eq!(
                error.downcast_ref::<std::io::Error>().unwrap().kind(),
                std::io::ErrorKind::NotFound
            );
        }
        assert!(!root.join("restore").exists());
        fs::copy(root.join("pins"), marker).unwrap();
        execute(root, "copy", Action::Verify).unwrap();
        restore(root, "restore").unwrap();
        assert_eq!(
            restore(root, "restore").unwrap_err().to_string(),
            "fresh output with existing parent required"
        );
        execute(root, "restore", Action::Verify).unwrap();
    }

    #[test]
    fn restore_stops_on_copy_and_sync_failures_and_retries_fresh() {
        let scratch = fixture();
        let root = scratch.path();
        let manifest = format!("{PIN}  one.zip\n{PIN}  two.zip\n");
        fs::write(root.join("pins"), &manifest).unwrap();
        fs::write(root.join("pool/two.zip"), b"abc").unwrap();
        stage(root).unwrap();
        let files = entries(&manifest).unwrap();
        // Fail after a prefix and after all bytes, then at each sync in order.
        for fault in 0..8 {
            let name = format!("interrupted-{fault}");
            let output = root.join(&name);
            let mut copies = 0;
            let mut syncs = 0;
            let error = transfer(
                &root.join("copy"),
                &output,
                &manifest,
                &files,
                |input, out| {
                    copies += 1;
                    if copies == 2 && fault < 2 {
                        let length = if fault == 0 { 1 } else { 3 };
                        std::io::copy(&mut input.take(length), out)?;
                        return Err(std::io::Error::from_raw_os_error(libc::ENOSPC));
                    }
                    std::io::copy(input, out)
                },
                |file| {
                    syncs += 1;
                    if fault == syncs + 1 {
                        return Err(std::io::Error::from_raw_os_error(libc::EIO));
                    }
                    file.sync_all()
                },
            )
            .unwrap_err();
            let errno = if fault < 2 { libc::ENOSPC } else { libc::EIO };
            assert_eq!(
                error
                    .downcast_ref::<std::io::Error>()
                    .unwrap()
                    .raw_os_error(),
                Some(errno)
            );
            assert_eq!(syncs, if fault < 2 { 1 } else { fault - 1 });
            assert_eq!(fs::read(output.join("one.zip")).unwrap(), b"abc");
            if fault == 2 {
                assert!(!output.join("two.zip").exists());
            } else {
                let expected = if fault == 0 { &b"a"[..] } else { &b"abc"[..] };
                assert_eq!(fs::read(output.join("two.zip")).unwrap(), expected);
            }
            // The last two syncs follow the rename. Visible bytes can verify
            // even though the failed transfer could not confirm durability.
            assert_eq!(output.join(PENDING).exists(), matches!(fault, 4 | 5));
            assert_eq!(output.join(MARKER).exists(), fault >= 6);
            assert_eq!(execute(root, &name, Action::Verify).is_ok(), fault >= 6);
            execute(root, "copy", Action::Verify).unwrap();
            assert!(restore(root, &name).is_err());
            let retry = format!("retry-{fault}");
            restore(root, &retry).unwrap();
            execute(root, &retry, Action::Verify).unwrap();
        }
    }

    #[test]
    fn copy_stops_at_the_first_failed_file_or_readback() {
        let scratch = fixture();
        let root = scratch.path();
        let file = root.join("pool/one.zip");
        fs::remove_file(&file).unwrap();
        let error = stage(root).unwrap_err();
        assert!(error.to_string().starts_with("open "));
        assert!(!root.join("copy/one.zip").exists());
        assert!(!root.join("copy").join(MARKER).exists());
        fs::write(&file, b"def").unwrap();
        let copy = |name: &str| {
            execute(
                root,
                "pool",
                Action::Stage {
                    output: name.into(),
                },
            )
        };
        assert_eq!(
            copy("bad").unwrap_err().to_string(),
            "digest mismatch for one.zip"
        );
        assert!(!root.join("bad").join(PENDING).exists());
        assert!(!root.join("bad").join(MARKER).exists());
        fs::write(file, b"abc").unwrap();
        copy("good").unwrap();
        let archive = root.join("good/one.zip");
        fs::remove_file(&archive).unwrap();
        symlink(root.join("pool/one.zip"), archive).unwrap();
        assert!(
            execute(root, "good", Action::Verify)
                .unwrap_err()
                .to_string()
                .starts_with("open ")
        );
    }
}
