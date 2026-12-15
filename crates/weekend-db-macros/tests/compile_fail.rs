//! Actual downstream rustc compilation, beyond expansion-function diagnostics.
//!
//! The test process still runs under the parent suite's sanitizer. Nested Cargo
//! checks only assert compile-time diagnostics and use an uninstrumented host
//! build: otherwise global sanitizer flags also instrument the host proc macro,
//! which rustc rejects before it can diagnose the deliberately malformed input.
#[path = "ui/cases.rs"]
mod ui;
use std::{fs, process::Command};

// Compare the library diagnostic before rustc adds its location and context.
mod model {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/model.rs"));
}
mod record {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/record.rs"));
}
mod resolution {
    include!(concat!(env!("CARGO_MANIFEST_DIR"), "/src/resolution.rs"));
}

#[test]
fn each_ui_case_has_one_matching_expansion_error() {
    for (derive, source, expected, ..) in ui::CASES {
        let input = syn::parse_str(source).unwrap();
        let result = match derive {
            "Model" => model::expand(input),
            "Record" => record::expand(input),
            "Resolution" => resolution::expand(input),
            _ => panic!("unknown derive {derive}"),
        };
        let mut errors = result.unwrap_err().into_iter();
        assert_eq!(
            errors.next().unwrap().to_string(),
            expected,
            "{derive}: {source}"
        );
        assert!(errors.next().is_none(), "{derive}: {source}");
    }
}

fn diagnostic_environment(command: &mut Command) {
    // Include command-local overrides so regression tests need no process-wide
    // environment mutation (which would race with parallel tests).
    let keys = std::env::vars_os()
        .map(|(key, _)| key)
        .chain(command.get_envs().map(|(key, _)| key.to_owned()))
        .collect::<Vec<_>>();
    for key in keys {
        let name = key.to_string_lossy();
        if matches!(
            name.as_ref(),
            "RUSTFLAGS"
                | "RUSTDOCFLAGS"
                | "CARGO_ENCODED_RUSTFLAGS"
                | "CARGO_ENCODED_RUSTDOCFLAGS"
                | "CARGO_BUILD_RUSTFLAGS"
                | "CARGO_BUILD_RUSTDOCFLAGS"
                | "CARGO_BUILD_TARGET"
                | "CARGO_UNSTABLE_BUILD_STD"
                | "CARGO_UNSTABLE_BUILD_STD_FEATURES"
        ) || (name.starts_with("CARGO_TARGET_") && name.ends_with("_RUSTFLAGS"))
        {
            command.env_remove(key);
        }
    }
}

#[test]
fn diagnostic_commands_remove_inherited_instrumentation_and_target_selection() {
    let mut command = Command::new(env!("CARGO"));
    let names = [
        "RUSTFLAGS",
        "RUSTDOCFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_ENCODED_RUSTDOCFLAGS",
        "CARGO_BUILD_RUSTFLAGS",
        "CARGO_BUILD_RUSTDOCFLAGS",
        "CARGO_BUILD_TARGET",
        "CARGO_UNSTABLE_BUILD_STD",
        "CARGO_UNSTABLE_BUILD_STD_FEATURES",
        "CARGO_TARGET_AARCH64_APPLE_DARWIN_RUSTFLAGS",
        "CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_RUSTFLAGS",
    ];
    for name in names {
        command.env(name, "deliberately-invalid-instrumentation-or-target");
    }
    command.env("RUSTUP_TOOLCHAIN", "preserve-toolchain");
    diagnostic_environment(&mut command);
    for name in names {
        assert!(
            command
                .get_envs()
                .any(|(key, value)| key == name && value.is_none())
        );
    }
    assert!(
        command
            .get_envs()
            .any(|(key, value)| key == "RUSTUP_TOOLCHAIN"
                && value == Some(std::ffi::OsStr::new("preserve-toolchain")))
    );
}

#[test]
fn malformed_attributes_fail_in_downstream_compilation() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
    let dir = std::env::temp_dir().join(format!("weekend-macro-ui-{}", std::process::id()));
    fs::create_dir_all(dir.join("src")).unwrap();
    fs::write(dir.join("Cargo.toml"), format!(
        "[package]\nname='macro-ui'\nversion='0.0.0'\nedition='2024'\n[workspace]\n[dependencies]\nweekend-db-macros={{path={:?}}}\n", root)).unwrap();
    for (derive, source, expected, line, column) in ui::CASES {
        fs::write(
            dir.join("src/lib.rs"),
            format!("#[derive(weekend_db_macros::{derive})]\n{source}\n"),
        )
        .unwrap();
        let mut command = Command::new(env!("CARGO"));
        command
            .args([
                "check",
                "--offline",
                "--quiet",
                "--color=never",
                "--message-format=short",
            ])
            .arg("--manifest-path")
            .arg(dir.join("Cargo.toml"))
            .current_dir(&dir)
            .env("CARGO_TARGET_DIR", dir.join("target"));
        diagnostic_environment(&mut command);
        let result = command.output().unwrap();
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert_eq!(result.status.code(), Some(101), "{source}: {stderr}");
        assert!(
            expected_failure(
                &stderr,
                &format!("src/lib.rs:{line}:{column}: error: {expected}")
            ),
            "expected {expected:?} for {source}: {stderr}"
        );
    }
    fs::remove_dir_all(dir).unwrap();
}

fn expected_failure(stderr: &str, expected: &str) -> bool {
    let normalized = stderr.replace('\\', "/");
    let mut lines = normalized.lines();
    lines.next() == Some(expected)
        && lines.next() == Some("error: could not compile `macro-ui` (lib) due to 1 previous error")
        && lines.next().is_none()
}

#[test]
fn source_echo_or_secondary_error_cannot_supply_the_expected_diagnostic() {
    let expected = "src/lib.rs:2:42: error: unknown field in wire order";
    let suffix = "error: could not compile `macro-ui` (lib) due to 1 previous error";
    assert!(expected_failure(
        &format!("{expected}\n{suffix}\n"),
        expected
    ));
    assert!(expected_failure(
        &format!("{}\r\n{suffix}\r\n", expected.replace('/', "\\")),
        expected
    ));
    for bad in [
        "other error\nunknown field in wire order".to_owned(),
        expected.replace(":42:", ":41:"),
        format!("{expected}\nerror: unrelated"),
    ] {
        assert!(!expected_failure(&format!("{bad}\n{suffix}"), expected));
    }
}
