#[cfg(all(test, unix, any(target_os = "macos", target_os = "linux")))]
mod tests_artifacts {
    use super::*;

    // A private shared library checks this caller's ABI contract. All handles
    // refer to static storage so even a changed cleanup call cannot free
    // someone else's memory. This does not qualify an engine binary.
    const PROVIDER: &str = r#"
#include <stdint.h>
#include <stddef.h>
#include <string.h>

static char db, value, tx, snapshot, found, file;
static int opened, created;
static uint64_t stored;
uint32_t wdb_abi_version(void) { return 1; }
uint32_t wdb_format_version(void) { return 2; }
uint32_t wdb_features(void) { return 3; }
static int text(const char *s, uint8_t *out, size_t n, size_t *len) {
    if (!len) return 1;
    *len = strlen(s);
    if (!out || n < *len) return 5;
    memcpy(out, s, *len);
    return 0;
}
int wdb_source_id(uint8_t *out, size_t n, size_t *len) { return text("fixture", out, n, len); }
int wdb_package_version(uint8_t *out, size_t n, size_t *len) { return text("0.1", out, n, len); }
int wdb_open(void **out) { *out = &db; return 0; }
int wdb_collection_create(void *d, uint64_t *id) { *id = 19; return d != &db; }
int wdb_value_make(void *d, int kind, uint64_t bits, const uint8_t *data, size_t n, void **out) {
    *out = &value; stored = bits;
    return d != &db || kind != 3 || data || n;
}
int wdb_tx_begin(void *d, int mode, void **out) { *out = &tx; return d != &db || mode; }
static int bad_key(uint64_t id, const uint8_t *k, size_t n) {
    return id != 19 || n != 10 || !k || memcmp(k,"binary\0key",10);
}
int wdb_tx_put(void *t, uint64_t id, const uint8_t *k, size_t n, void *v) {
    return t != &tx || v != &value || bad_key(id,k,n);
}
int wdb_tx_commit(void *t, uint64_t *rev) { *rev = 2; return t != &tx; }
int wdb_tx_release(void *t) { return t != &tx; }
int wdb_snapshot_acquire(void *d, void **out) { *out = &snapshot; snapshot = 1; return d != &db; }
int wdb_snapshot_get(void *s, uint64_t id, const uint8_t *k, size_t n, void **out) {
    *out = &found;
    return s != &snapshot || bad_key(id,k,n);
}
int wdb_value_scalar(void *v, uint64_t *bits) { *bits = stored; return v != &found; }
int wdb_value_release(void *v) { return v != &value && v != &found; }
int wdb_snapshot_release(void *s) { snapshot = 0; return s != &snapshot; }
int wdb_close(void *d) {
    if (d == &file) { opened = 0; return 0; }
    if (d != &db) return 1;
    return snapshot ? 6 : 0;
}
int wdb_file_create(const uint8_t *p, size_t n, void **out) {
    created = opened = 1; *out = &file;
    return !p || !n;
}
int wdb_file_open(const uint8_t *p, size_t n, void **out) {
    *out = NULL;
    if (!created || !p || !n) return 1;
    if (opened) return 6;
    opened = 1; *out = &file; return 0;
}
int wdb_file_compact(const uint8_t *p, size_t n, uint64_t *before, uint64_t *after) {
    *before = 8192; *after = 4096;
    return !p || !n || !created || opened;
}
"#;

    #[test]
    fn smoke_consumer_checks_binary_keys_leases_and_exact_library_identity() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "abi-provider")?;
        let source = tmp.path().join("provider.c");
        let library = tmp.path().join("provider.so");
        std::fs::write(&source, PROVIDER)?;
        let kind = if cfg!(target_os = "macos") {
            "-dynamiclib"
        } else {
            "-shared"
        };
        let compiled = std::process::Command::new("cc")
            .args(["-std=c11", "-fPIC", kind, "-o"])
            .arg(&library)
            .arg(&source)
            .output()?;
        assert!(
            compiled.status.success(),
            "{}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        assert!(smoke(&library, Some("fixture"), Some(3)).is_ok());
        for (id, mask, reason) in [
            (Some("other"), None, "source_id mismatch"),
            (None, Some(0), "feature mask mismatch"),
        ] {
            let result = smoke(&library, id, mask);
            assert!(
                matches!(&result,Err(error) if error.to_string().contains(reason)),
                "{result:?}"
            );
        }
        // Keep the original success and mismatch calls in order. The
        // second feature check is the pinned mismatch witness.
        assert!(smoke(&library, None, Some(3)).is_ok());
        Ok(())
    }

    #[test]
    fn smoke_rejects_changed_format_before_accepting_a_provider() -> Result<()> {
        let tmp = Scratch::new(&std::env::temp_dir(), "abi-mismatch")?;
        let source = tmp.path().join("provider.c");
        let kind = if cfg!(target_os = "macos") {
            "-dynamiclib"
        } else {
            "-shared"
        };
        let other = tmp.path().join("changed.so");
        let mismatched = PROVIDER.replace(
            "wdb_format_version(void) { return 2;",
            "wdb_format_version(void) { return 3;",
        );
        assert_ne!(mismatched, PROVIDER);
        std::fs::write(&source, mismatched)?;
        let compiled = std::process::Command::new("cc")
            .args(["-std=c11", "-fPIC", kind, "-o"])
            .arg(&other)
            .arg(&source)
            .output()?;
        assert!(compiled.status.success());
        assert_eq!(
            smoke(&other, None, None)
                .err()
                .map(|e| e.to_string())
                .as_deref(),
            Some("ABI/format version mismatch")
        );
        Ok(())
    }
}
