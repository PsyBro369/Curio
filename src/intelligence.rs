use serde_json::Value;
use std::collections::{BTreeSet};
use std::process::Command;
pub fn text(v:&Value,k:&str)->String{v[k].as_str().unwrap_or("Unknown").chars().filter(|c|!c.is_control()).collect()}
pub fn api(endpoint:&str)->Result<Value,String>{
 let o=Command::new("gh").args(["api",endpoint]).output().map_err(|e|e.to_string())?;
 if !o.status.success(){return Err(String::from_utf8_lossy(&o.stderr).trim().to_string())}
 serde_json::from_slice(&o.stdout).map_err(|e|e.to_string())
}
fn valid_repo(s:&str)->bool{let parts:Vec<_>=s.split('/').collect();parts.len()==2&&parts.iter().all(|p|!p.is_empty()&&*p!="."&&*p!=".."&&p.chars().all(|c|c.is_ascii_alphanumeric()||"._-".contains(c)))}
fn features(tree:&Value)->BTreeSet<String>{
 let mut out=BTreeSet::new();
 for x in tree["tree"].as_array().into_iter().flatten(){let p=text(x,"path").to_lowercase();
 for (name,needles) in [("Tests",&["test","spec"][..]),("CI",&[".github/workflows/"][..]),("Container setup",&["dockerfile","compose.yaml","compose.yml"][..]),("Documentation",&["readme","docs/"][..]),("Rust manifest",&["cargo.toml"][..]),("Python packaging",&["pyproject.toml","requirements.txt"][..]),("JavaScript packaging",&["package.json"][..]),("License file",&["license","copying"][..])]{if needles.iter().any(|n|p.contains(n)){out.insert(name.into());}}
 }out
}
pub struct Snapshot{meta:Value,features:BTreeSet<String>,complete:bool,tree_error:Option<String>, revision:String, evidence:crate::evidence::Evidence}
pub fn snapshot(repo:&str)->Result<Snapshot,String>{
 if !valid_repo(repo){return Err("Invalid repository identifier".into())}
 let meta=api(&format!("repos/{repo}"))?;
 let branch=api(&format!("repos/{repo}/git/ref/heads/{}",encode(&text(&meta,"default_branch"))));
 let revision=branch.as_ref().map(|b|text(&b["object"],"sha")).unwrap_or_else(|_|"Unknown".into());
 let tree=branch.and_then(|b|api(&format!("repos/{repo}/git/trees/{}?recursive=1",text(&b["object"],"sha"))));
 let evidence=tree.as_ref().map(|t|crate::evidence::collect(repo,t)).unwrap_or_default();
 let (features,complete,tree_error)=match tree{Ok(t)=>(features(&t),!t["truncated"].as_bool().unwrap_or(true),None),Err(e)=>(BTreeSet::new(),false,Some(e))};
 Ok(Snapshot{meta,features,complete,tree_error,revision,evidence})
}
fn encode(s:&str)->String{s.bytes().map(|b|if b.is_ascii_alphanumeric()||b"-_.".contains(&b){(b as char).to_string()}else{format!("%{b:02X}")}).collect()}
fn license(m:&Value)->String{let s=text(&m["license"],"spdx_id");if s=="NOASSERTION"||s=="Unknown"{"Unknown / manual review required".into()}else{s}}
fn state(s:&Snapshot,k:&str)->&'static str{if s.features.contains(k){"Detected"}else if s.complete{"Not detected"}else{"Unknown"}}
pub fn report(a:&str,b:&str)->Result<String,String>{
 let a=snapshot(a)?;let b=snapshot(b)?;
 let mut out=format!("REPOSITORY COMPARISON\n{}  vs  {}\n\n",text(&a.meta,"full_name"),text(&b.meta,"full_name"));
 for (label,s) in [("YOUR PROJECT",&a),("DISCOVERED PROJECT",&b)]{
 out.push_str(&format!("{label}\n{}\nLanguage: {} | Stars: {} | Forks: {}\nLicense: {}\nUpdated: {} | Archived: {}\n{}\n\n",text(&s.meta,"description"),text(&s.meta,"language"),s.meta["stargazers_count"],s.meta["forks_count"],license(&s.meta),text(&s.meta,"pushed_at"),s.meta["archived"],text(&s.meta,"html_url")));
 out.push_str(&format!("Revision: {}\n",s.revision));
 if let Some(e)=&s.tree_error{out.push_str(&format!("Tree unavailable: {}\n",e.chars().filter(|c|!c.is_control()).collect::<String>()));}
 }
 out.push_str("FILE-TREE SIGNALS  | YOURS / EXTERNAL\n");
 for k in ["Tests","CI","Container setup","Documentation","Rust manifest","Python packaging","JavaScript packaging","License file"]{out.push_str(&format!("{k}: {} / {}\n",state(&a,k),state(&b,k)));}
 out.push_str("\nPOTENTIAL AREAS TO INVESTIGATE\n");
 for k in b.features.difference(&a.features){out.push_str(&format!("- External {k}: inspect implementation before adopting.\n"));}
 out.push_str(&crate::evidence::comparison(&a.evidence,&b.evidence));
 out.push_str("\nGUARDRAILS\nFile names are evidence signals, not verified functionality or quality. License identifiers are not compatibility decisions. No external code executed, copied or merged.\n");
 Ok(out)
}
pub fn agent_plan(a:&str,b:&str)->String{format!("PERSONAL AGENT / PROPOSAL ONLY\n\nTarget: {a}\nCandidate: {b}\n\n1. Inspect comparison evidence and user goal.\n2. Verify source license and dependency compatibility.\n3. Review specific implementation and alternatives.\n4. Propose scoped changes and tests.\n5. Request explicit approval before writing to an isolated branch.\n6. Validate and present diff before merge.\n\nProvider: not connected. No model invoked, no source sent, no changes made.")}
#[cfg(test)]mod tests{use super::*;#[test]fn identifiers(){assert!(valid_repo("abc/repo-1"));assert!(!valid_repo("a/../b"));assert!(!valid_repo("a/x?secret"));}#[test]fn signals(){let t=serde_json::json!({"tree":[{"path":"tests/demo.py"},{"path":".github/workflows/test.yml"},{"path":"Cargo.toml"}]});let f=features(&t);assert!(f.contains("Tests"));assert!(f.contains("CI"));assert!(!f.contains("License file"));}#[test]fn unknown(){let s=Snapshot{meta:Value::Null,features:BTreeSet::new(),complete:false,tree_error:None,revision:String::new(),evidence:Default::default()};assert_eq!(state(&s,"Tests"),"Unknown");}#[test]fn agent(){assert!(agent_plan("a/b","c/d").contains("Provider: not connected"));}}
