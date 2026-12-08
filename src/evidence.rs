use serde_json::Value;
use std::{collections::{BTreeMap,BTreeSet},process::Command};
const MAX_FILES:usize=8;
const MAX_BYTES:u64=48_000;
const MAX_TOTAL:u64=180_000;
const RULES:&[(&str,&[&str])]=&[
 ("Terminal UI",&["ratatui","crossterm","textual","curses","terminal ui"]),
 ("GitHub integration",&["github api","api.github.com","gh api","octokit","github.com/repos/"]),
 ("Agent orchestration",&["agent orchestration","multi-agent","multi_agent","agentexecutor","agent executor"]),
 ("Persistent storage",&["sqlite","postgresql","sqlx","rusqlite","sqlite3"]),
 ("Semantic retrieval",&["embedding","vector search","faiss","qdrant"]),
 ("Real-time messaging",&["websocket","web_socket","socket.io"]),
 ("HTTP service",&["axum","fastapi","flask","express()","http server"]),
 ("Model integration",&["openai","anthropic","ollama","llm provider"]),
 ("Testing",&["#[test]","unittest","pytest","describe(","#[tokio::test]"]),
 ("CI automation",&["github actions","runs-on:","cargo test","pytest"]),
 ("Authorization",&["oauth","permission scope","rbac","access token"]),
 ("Async concurrency",&["tokio","asyncio","thread::spawn","async fn"]),
 ("Container infrastructure",&["dockerfile","docker compose","docker run","from python","from rust"]),
 ("Video processing",&["ffmpeg","opencv","scene detection","video clipping"]),
];
#[derive(Debug,Clone)]pub struct Hit{pub path:String,pub line:usize,pub term:String,pub kind:&'static str}
#[derive(Debug,Default)]pub struct Evidence{pub hits:BTreeMap<String,Vec<Hit>>,pub scanned:usize,pub skipped:usize,pub errors:usize,pub selected:usize,pub tree_truncated:bool}
fn allowed(path:&str)->Option<(u8,&'static str)>{
 let p=path.to_ascii_lowercase();let file=p.rsplit('/').next()?;
 if p.split('/').any(|x|x.starts_with('.')&&x!=".github"||matches!(x,"node_modules"|"vendor"|"target"|"dist"|"build"|"fixtures"|"secrets"|"credentials"|"keys"))||["secret","credential","password","private_key","token","apikey","api_key"].iter().any(|x|file.contains(x)){return None}
 if matches!(file,"readme.md"|"readme.rst"|"readme.txt"|"readme"){return Some((0,"documentation"))}
 if matches!(file,"cargo.toml"|"pyproject.toml"|"package.json"|"requirements.txt"|"go.mod"|"dockerfile"|"compose.yaml"|"compose.yml"){return Some((1,"manifest"))}
 if p.starts_with(".github/workflows/")&&(p.ends_with(".yml")||p.ends_with(".yaml")){return Some((2,"configuration"))}
 if ["rs","py","ts","tsx","js","go","java","cpp","c","h"].iter().any(|x|p.ends_with(&format!(".{x}"))){return Some((if ["main.rs","lib.rs","app.py","main.py","index.ts","server.ts","server.py"].contains(&file){2}else{3},"source"))}
 None
}
fn scan(path:&str,kind:&'static str,body:&str,e:&mut Evidence){
 let mut found=BTreeSet::new();
 for (i,line) in body.lines().enumerate(){let lower=line.to_ascii_lowercase(); if kind=="source" && (lower.contains("needle") || lower.contains("rules") || lower.contains("term:") || lower.contains("features(tree") || lower.contains("for (name,needles)")) {continue} for (cap,terms) in RULES{if found.contains(cap){continue}if let Some(term)=terms.iter().find(|term|lower.contains(**term)){found.insert(cap);let hits=e.hits.entry((*cap).into()).or_default();if hits.len()<3{hits.push(Hit{path:path.into(),line:i+1,term:(*term).into(),kind});}}}}
}
fn valid_sha(s:&str)->bool{s.len()==40&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn blob(repo:&str,sha:&str)->Result<String,String>{
 if !valid_sha(sha){return Err("invalid blob revision".into())}
 let out=Command::new("gh").args(["api","-H","Accept: application/vnd.github.raw+json",&format!("repos/{repo}/git/blobs/{sha}")]).output().map_err(|e|e.to_string())?;
 if !out.status.success()||out.stdout.len()>MAX_BYTES as usize{return Err("blob unavailable or too large".into())}
 String::from_utf8(out.stdout).map_err(|_|"not UTF-8".into())
}
pub fn collect(repo:&str,tree:&Value)->Evidence{
 let mut e=Evidence{tree_truncated:tree["truncated"].as_bool().unwrap_or(true),..Default::default()};
 let mut candidates=vec![];
 for v in tree["tree"].as_array().into_iter().flatten(){if v["type"]!="blob"{continue}let Some(p)=v["path"].as_str() else{continue};let Some((rank,kind))=allowed(p) else{continue};let Some(size)=v["size"].as_u64() else{continue};let Some(sha)=v["sha"].as_str() else{continue};if size>MAX_BYTES||!valid_sha(sha){e.skipped+=1;continue}candidates.push((rank,p,kind,size,sha));}
 candidates.sort_by_key(|(r,p,_,_,_)|(*r,p.matches('/').count(),*p));let mut bytes=0;
 for (_,p,k,size,sha) in candidates{if e.selected>=MAX_FILES||bytes+size>MAX_TOTAL{e.skipped+=1;continue}e.selected+=1;bytes+=size;match blob(repo,sha){Ok(body)=>{e.scanned+=1;scan(p,k,&body,&mut e)},Err(_)=>e.errors+=1}}
 e
}
fn cite(h:&Hit)->String{format!("{}:{} [{}; term: {}]",h.path.chars().filter(|c|!c.is_control()).collect::<String>(),h.line,h.kind,h.term)}
pub fn comparison(a:&Evidence,b:&Evidence)->String{
 let mut s=format!("\nSOURCE EVIDENCE (bounded lexical analysis)\nYours: {} files read, {} skipped, {} errors; tree truncated: {}\nExternal: {} files read, {} skipped, {} errors; tree truncated: {}\n",a.scanned,a.skipped,a.errors,a.tree_truncated,b.scanned,b.skipped,b.errors,b.tree_truncated);
 let keys:BTreeSet<_>=a.hits.keys().chain(b.hits.keys()).collect();
 for k in keys{let x=a.hits.get(k);let y=b.hits.get(k);let state=match(x,y){(Some(_),Some(_))=>"Shared signal",(Some(_),None)=>"Your signal / external unknown",(None,Some(_))=>"External signal / yours unknown",_=>"Unknown"};s.push_str(&format!("\n{k} | {state}\n"));for (label,hits) in [("Yours",x),("External",y)]{if let Some(hits)=hits{for h in hits.iter().take(2){s.push_str(&format!("  {label}: {}\n",cite(h)))}}}}
 s.push_str("\nThese are content indicators, not proof of implemented functionality. Missing signals are unknown, not absent. Documentation may describe future work. No raw source excerpts or secrets are printed. No model, execution or integration performed.\n");s
}
#[cfg(test)]mod tests{use super::*;#[test]fn filtering(){assert!(allowed("src/main.rs").is_some());assert!(allowed(".env").is_none());assert!(allowed("src/token.py").is_none());assert!(allowed("vendor/code.rs").is_none());assert!(allowed(".git/config").is_none())}#[test]fn evidence(){let mut e=Evidence::default();scan("src/main.rs","source","use ratatui;\nuse sqlx;\nuse ratatui;",&mut e);assert_eq!(e.hits["Terminal UI"][0].line,1);assert_eq!(e.hits["Terminal UI"].len(),1);assert!(comparison(&e,&Evidence::default()).contains("external unknown"));}#[test]fn no_raw_content(){let mut e=Evidence::default();scan("README.md","documentation","openai secret-value-123",&mut e);assert!(!comparison(&e,&Evidence::default()).contains("secret-value-123"));}#[test]fn sha(){assert!(!valid_sha("main"));assert!(valid_sha(&"a".repeat(40)));}}
