use std::{fs,process::Command,os::unix::fs::PermissionsExt};
#[test]
fn startup_cache_restart_disconnect_reconnect_and_account_switch(){
 let root=std::path::PathBuf::from("/tmp").join(format!("curio-feed-{}",std::process::id()));fs::create_dir(&root).unwrap();fs::set_permissions(&root,fs::Permissions::from_mode(0o700)).unwrap();
 let bin=root.join("bin");fs::create_dir(&bin).unwrap();let gh=bin.join("gh");
 let set=|owner:&str|{fs::write(&gh,format!("#!/bin/sh\ncase \"$1 $2\" in\n'api user') echo '{{\"login\":\"{owner}\"}}';;\n'repo list') echo '[{{\"name\":\"video\",\"visibility\":\"PRIVATE\",\"description\":\"secret local label\"}}]';;\n'search repos') echo '[{{\"fullName\":\"public/example\",\"description\":\"public\"}}]';;\n*) exit 1;;\nesac\n")).unwrap();fs::set_permissions(&gh,fs::Permissions::from_mode(0o700)).unwrap();};
 let run=|offline:bool,path:&str|{let mut c=Command::new(env!("CARGO_BIN_EXE_curio"));c.args(["--check","--data-dir",root.to_str().unwrap()]).env("PATH",path);if offline{c.arg("--offline");}let o=c.output().unwrap();assert_eq!(o.status.success(),offline || !path.is_empty(),"{:?}",o);serde_json::from_slice::<serde_json::Value>(&o.stdout).unwrap()};
 assert!(run(true,"")["snapshot"].is_null());
 set("first");assert_eq!(run(false,bin.to_str().unwrap())["snapshot"]["matches"],1);
 let before=fs::read(root.join("github-v1.json")).unwrap();
 let offline=run(true,"");assert_eq!(offline["snapshot"]["projects"],1);assert!(!offline.to_string().contains("secret local label"));
 let failed=run(false,"");assert!(failed["connection"].as_str().unwrap().starts_with("disconnected"));
 assert_eq!(fs::read(root.join("github-v1.json")).unwrap(),before);
 set("second");assert_eq!(run(false,bin.to_str().unwrap())["snapshot"]["matches"],1);let stored:serde_json::Value=serde_json::from_slice(&fs::read(root.join("github-v1.json")).unwrap()).unwrap();assert_eq!(stored["owner"],"second");
 fs::write(root.join("github-v1.json"),"{}").unwrap();let o=Command::new(env!("CARGO_BIN_EXE_curio")).args(["--check","--offline","--data-dir",root.to_str().unwrap()]).env("PATH","").output().unwrap();assert!(!o.status.success());
 fs::remove_dir_all(root).unwrap();
}
