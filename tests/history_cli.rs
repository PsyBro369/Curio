use std::process::Command;
#[test]
fn offline_cli_never_needs_github_and_rejects_git_storage() {
    let run = |args: &[&str]| Command::new(env!("CARGO_BIN_EXE_curio")).args(args).env("PATH", "").output().unwrap();
    let plan = run(&["plan", "docs/examples/comparison.json"]);
    assert!(plan.status.success());
    let v: serde_json::Value = serde_json::from_slice(&plan.stdout).unwrap();
    assert_eq!(v["planner"], "deterministic-local-v1");
    assert_eq!(v["transfer_allowed"], false);
    let cwd = std::env::current_dir().unwrap();
    let rejected = run(&["history", "--data-dir", cwd.to_str().unwrap(), "list"]);
    assert!(!rejected.status.success());
    assert!(String::from_utf8_lossy(&rejected.stderr).contains("outside git"));
    assert!(!cwd.join("curio-history-v1").exists());
}


#[test]
fn export_is_explicit_and_bad_destinations_fail_before_github() {
    let binary=env!("CARGO_BIN_EXE_curio");
    let cwd=std::env::current_dir().unwrap();
    for args in [
        vec!["--compare", "me/private", "peer/repo", "--export"],
        vec!["--compare", "me/private", "peer/repo", "--export", "relative.json"],
    ] {
        let out=Command::new(binary).args(args).env("PATH","").output().unwrap();
        assert!(!out.status.success());
        assert!(!String::from_utf8_lossy(&out.stderr).contains("No such file"));
    }
    let path=cwd.join("target/should-not-export.json");
    let out=Command::new(binary).args(["--compare","me/private","peer/repo","--export",path.to_str().unwrap()]).env("PATH","").output().unwrap();
    assert!(!out.status.success());
    assert!(String::from_utf8_lossy(&out.stderr).contains("outside git"));
    assert!(!path.exists());
}
