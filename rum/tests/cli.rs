use std::process::Command;

#[test]
fn invalid_arguments() {
    for args in [vec![], vec!["one", "two"], vec!["nonexistent-test-file.um"]] {
        let result = Command::new(env!("CARGO_BIN_EXE_rum")).args(args).output().unwrap();
        assert!(!result.status.success());
        assert!(!result.stderr.is_empty());
        assert!(result.stdout.is_empty());
    }
}
