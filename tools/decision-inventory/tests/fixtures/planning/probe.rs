#[cfg(test)]
mod tests_planning {
    use super::*;
    use crate::support::Scratch;

    #[test]
    fn native_probe_binds_both_consumers_to_the_same_local_object() {
        let tmp = Scratch::new(&std::env::temp_dir(), "tiny-link").unwrap();
        let root = tmp.path().join("toy");
        let input = root.join("consumers");
        fs::create_dir_all(&input).unwrap();
        fs::write(
            input.join("contract.c"),
            "int value(void); int valid(void){return value()==42;}",
        )
        .unwrap();
        fs::write(
            input.join("main.c"),
            "int valid(void); int main(void){return !valid();}",
        )
        .unwrap();
        fs::write(
            input.join("rust.rs"),
            r#"unsafe extern "C" {fn value()->i32;} fn main(){assert_eq!(unsafe{value()},42);}"#,
        )
        .unwrap();
        fs::write(root.join("fixture.c"), "int value(void){return 42;}").unwrap();
        fs::write(
            root.join("fail.rs"),
            r#"compile_error!("fixture diagnostic"); fn main(){}"#,
        )
        .unwrap();
        let runner = Run::new(root.clone());
        let mut c = Campaign::detached(&runner, &tmp.path().join("output"), "native toy").unwrap();
        c.evidence["results"] = json!([]);
        let obj = c.output.join("fixture.o");
        let mut args = cmd(["cc", "-c", "fixture.c", "-o"]);
        args.push(path(&obj));
        c.command(args, "object", None, 30.).unwrap();
        consumers(&mut c, &root, "tiny", &obj, false).unwrap();
        assert_eq!(
            c.evidence["results"][0],
            json!({"case":"tiny","c":"pass","rust":"pass","library_sha256":sha(&obj).unwrap()})
        );
        expected(
            &mut c,
            cmd(["rustc", "fail.rs"]),
            "negative",
            "fixture diagnostic",
        )
        .unwrap();
        assert_eq!(c.evidence["results"][1]["diagnostic"], "pass");
        assert!(
            expected(
                &mut c,
                cmd(["rustc", "fail.rs"]),
                "other",
                "unrelated diagnostic"
            )
            .is_err()
        );
        assert_eq!(c.evidence["results"].as_array().unwrap().len(), 2);
    }

    #[test]
    fn odin_staging_selects_requested_input_and_rejects_an_external_library_before_execution() {
        let tmp = Scratch::new(&std::env::temp_dir(), "odin-stage").unwrap();
        let root = tmp.path().join("toy");
        let inputs = root.join("consumers");
        for name in [
            "odin/main.odin",
            "integration/plain.odin",
            "integration/wgpu.odin",
        ] {
            let file = inputs.join(name);
            fs::create_dir_all(file.parent().unwrap()).unwrap();
            fs::write(file, name).unwrap();
        }
        let mut runner = Run::new(root.clone());
        runner.env.insert(path("PATH"), path(root.join("missing")));
        let mut c = Campaign::detached(&runner, &tmp.path().join("output"), "check stage").unwrap();
        for (wgpu, name) in [(false, "plain"), (true, "wgpu")] {
            assert!(odin(&mut c, &root, "toy", &root.join("outside"), wgpu).is_err());
            let staged = c.output.join(format!("toy-{name}-source"));
            assert_eq!(
                fs::read_to_string(staged.join("main.odin")).unwrap(),
                "odin/main.odin"
            );
            assert_eq!(
                fs::read_to_string(staged.join("integration.odin")).unwrap(),
                format!("integration/{name}.odin")
            );
        }
        assert_eq!(c.evidence["commands"], json!([]));
    }
}
