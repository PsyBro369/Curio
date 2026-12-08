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
// Fixed dependency names are the only manifest values retained in reports.
const DEPENDENCIES: &[(&str, &str)] = &[
 ("ratatui", "Terminal UI"), ("crossterm", "Terminal UI"), ("textual", "Terminal UI"),
 ("octokit", "GitHub integration"), ("@octokit/rest", "GitHub integration"),
 ("sqlx", "Persistent storage"), ("rusqlite", "Persistent storage"),
 ("qdrant-client", "Semantic retrieval"), ("faiss-cpu", "Semantic retrieval"),
 ("websockets", "Real-time messaging"), ("socket.io", "Real-time messaging"),
 ("axum", "HTTP service"), ("fastapi", "HTTP service"), ("flask", "HTTP service"), ("express", "HTTP service"),
 ("openai", "Model integration"), ("anthropic", "Model integration"),
 ("pytest", "Testing"), ("tokio", "Async concurrency"), ("opencv-python", "Video processing"),
];
fn record(e: &mut Evidence, cap: &str, path: &str, line: usize, term: &str, kind: &'static str) {
 let hits = e.hits.entry(cap.into()).or_default();
 if !hits.iter().any(|h| h.path == path && h.kind == kind) && hits.len() < MAX_FILES {
  hits.push(Hit { path: path.into(), line, term: term.into(), kind });
 }
}
fn dependency(e: &mut Evidence, path: &str, line: usize, name: &str) {
 if let Some((name, cap)) = DEPENDENCIES.iter().find(|(n, _)| *n == name) {
  record(e, cap, path, line, name, "dependency declaration");
 }
}
fn manifest(path: &str, body: &str, e: &mut Evidence) {
 let file = path.rsplit('/').next().unwrap_or("").to_ascii_lowercase();
 if file == "package.json" {
  // Parse structure first: prose, scripts and keyword lists are not dependencies.
  if let Ok(v) = serde_json::from_str::<Value>(body) {
   for section in ["dependencies", "devDependencies", "peerDependencies", "optionalDependencies"] {
    if let Some(deps) = v[section].as_object() {
     for name in deps.keys() {
      // A JSON key may occur elsewhere, so do not guess its line number.
      dependency(e, path, 0, name);
     }
    }
   }
  }
 } else if file == "cargo.toml" {
  let mut section = String::new();
  for (i, line) in body.lines().enumerate() {
   let line = line.split('#').next().unwrap_or("").trim();
   if line.starts_with('[') && line.ends_with(']') {
    section = line[1..line.len()-1].to_string();
   } else if ["dependencies", "dev-dependencies", "build-dependencies"].iter().any(|d| section == *d || section.ends_with(&format!(".{d}"))) {
    if let Some((key, value)) = line.split_once('=') {
     if !value.trim().is_empty() { dependency(e, path, i+1, key.trim().trim_matches('"')); }
    }
   }
  }
 } else if file == "requirements.txt" {
  for (i, line) in body.lines().enumerate() {
   let line = line.trim();
   let name: String = line.chars().take_while(|c| c.is_ascii_alphanumeric() || "-_.".contains(*c)).collect();
   let rest = line[name.len()..].trim_start();
   if rest.is_empty() || rest.starts_with(['=', '<', '>', '!', '~', '[', ';', '#']) {
    dependency(e, path, i+1, &name.to_ascii_lowercase().replace('_', "-"));
   }
  }
 }
}
// Conservative lexical mask: strings and comments cannot establish implementation.
// Unrecognized syntax may be missed; this is not a language parser.
fn source_lines(body: &str) -> Vec<String> {
 let chars: Vec<char> = body.chars().collect();
 let mut lines = vec![String::new()];
 let (mut i, mut quote, mut block, mut comment) = (0, None, false, false);
 while i < chars.len() {
  let c = chars[i]; let next = chars.get(i+1).copied();
  if c == '\n' { lines.push(String::new()); comment = false; i += 1; continue; }
  if comment { i += 1; continue; }
  if block { if c == '*' && next == Some('/') { block = false; i += 2; } else { i += 1; } continue; }
  if let Some(q) = quote {
   if c == '\\' { if next == Some('\n') { lines.push(String::new()); } i += 2; continue; }
   if c == q { quote = None; }
   i += 1; continue;
  }
  if c == '/' && next == Some('*') { block = true; i += 2; continue; }
  if (c == '/' && next == Some('/')) || (c == '#' && next != Some('[')) { comment = true; i += 1; continue; }
  if c == '"' || c == '\'' || c == '`' { quote = Some(c); lines.last_mut().unwrap().push(' '); i += 1; continue; }
  lines.last_mut().unwrap().push(c); i += 1;
 }
 lines
}
fn matches_term(line: &str, term: &str) -> bool {
 line.match_indices(term).any(|(i, _)| {
  let identifier = |c: char| c.is_alphanumeric() || c == '_';
  !line[..i].chars().next_back().is_some_and(identifier)
   && !line[i+term.len()..].chars().next().is_some_and(identifier)
 })
}
fn scan(path:&str,kind:&'static str,body:&str,e:&mut Evidence){
 if kind == "manifest" { manifest(path, body, e); return; }
 let lines = if kind == "source" { source_lines(body) } else { body.lines().map(str::to_string).collect() };
 for (i, line) in lines.iter().enumerate() {
  let lower = line.to_ascii_lowercase();
  for (cap, terms) in RULES {
   if let Some(term) = terms.iter().find(|term| matches_term(&lower, term)) {
    record(e, cap, path, i+1, term, kind);
   }
  }
 }
}
fn valid_sha(s:&str)->bool{s.len()==40&&s.bytes().all(|b|b.is_ascii_hexdigit())}
fn blob(repo:&str,sha:&str)->Result<String,String>{
 if !valid_sha(sha){return Err("invalid blob revision".into())}
 let out=Command::new("gh").args(["api","-H","Accept: application/vnd.github.raw+json",&format!("repos/{repo}/git/blobs/{sha}")]).output().map_err(|e|e.to_string())?;
 if !out.status.success()||out.stdout.len()>MAX_BYTES as usize{return Err("blob unavailable or too large".into())}
 String::from_utf8(out.stdout).map_err(|_|"not UTF-8".into())
}
pub fn collect(repo:&str,tree:&Value)->Evidence{
 collect_with(tree, |sha| blob(repo,sha))
}
pub(crate) fn collect_with(tree:&Value, mut fetch: impl FnMut(&str)->Result<String,String>)->Evidence{
 let mut e=Evidence{tree_truncated:tree["truncated"].as_bool().unwrap_or(true),..Default::default()};
 let mut candidates=vec![];
 for v in tree["tree"].as_array().into_iter().flatten(){if v["type"]!="blob"{continue}let Some(p)=v["path"].as_str() else{continue};let Some((rank,kind))=allowed(p) else{continue};let Some(size)=v["size"].as_u64() else{continue};let Some(sha)=v["sha"].as_str() else{continue};if size>MAX_BYTES||!valid_sha(sha){e.skipped+=1;continue}candidates.push((rank,p,kind,size,sha));}
 candidates.sort_by_key(|(r,p,_,_,_)|(*r,p.matches('/').count(),*p));let mut bytes=0;
 for (_,p,k,size,sha) in candidates{if e.selected>=MAX_FILES||bytes+size>MAX_TOTAL{e.skipped+=1;continue}e.selected+=1;bytes+=size;match fetch(sha){Ok(body) if body.len() <= MAX_BYTES as usize && body.len() as u64 == size => {e.scanned+=1;scan(p,k,&body,&mut e)},_=>e.errors+=1}}
 e
}
fn cite(h:&Hit)->String{
 let path: String = h.path.chars().filter(|c|!c.is_control()).collect();
 let location = if h.line == 0 { format!("{path} (structured dependency key)") } else { format!("{path}:{}", h.line) };
 format!("{location} [{}; term: {}]", h.kind, h.term)
}
fn evidence_rank(kind: &str) -> u8 {
 match kind { "source" => 0, "dependency declaration" => 1, "configuration" => 2, _ => 3 }
}
fn support(hits: &[Hit]) -> &'static str {
 if hits.iter().any(|h| h.kind == "source") { "source implementation signal (lexical)" }
 else if hits.iter().any(|h| h.kind == "dependency declaration") { "declared dependency; usage unverified" }
 else { "context only; implementation unknown" }
}
pub fn comparison(a:&Evidence,b:&Evidence)->String{
 let mut s=format!("\nSOURCE EVIDENCE (bounded lexical analysis)\nYours: {} files read, {} skipped, {} errors; tree truncated: {}\nExternal: {} files read, {} skipped, {} errors; tree truncated: {}\n",a.scanned,a.skipped,a.errors,a.tree_truncated,b.scanned,b.skipped,b.errors,b.tree_truncated);
 let keys:BTreeSet<_>=a.hits.keys().chain(b.hits.keys()).collect();
 if keys.is_empty() { s.push_str("No supported signals in sampled files; capabilities unknown.\nInvestigate: select relevant entry points and dependency manifests for manual review.\n"); }
 for k in keys{
  let x=a.hits.get(k);let y=b.hits.get(k);
  let state=match(x,y){(Some(_),Some(_))=>"Evidence-backed similarity (signal only)",(Some(_),None)=>"Your signal / external unknown",(None,Some(_))=>"External signal / yours unknown",_=>"Unknown"};
  s.push_str(&format!("\n{k} | {state}\n"));
  for (label,hits) in [("Yours",x),("External",y)]{
   if let Some(hits)=hits{
    s.push_str(&format!("  {label}: {}\n", support(hits)));
    let mut ranked: Vec<_> = hits.iter().collect();
    ranked.sort_by_key(|h| (evidence_rank(h.kind), &h.path, h.line));
    for h in ranked.iter().take(2){s.push_str(&format!("    {}\n",cite(h)))}
   }
  }
  if let Some(hits) = y {
   let mut ranked: Vec<_> = hits.iter().collect();
   ranked.sort_by_key(|h| (evidence_rank(h.kind), &h.path, h.line));
   let h = ranked[0];
   if h.kind == "source" || h.kind == "dependency declaration" {
    s.push_str(&format!("  Candidate strength to investigate: {k} — {}; not verified capability or superiority.\n", support(hits)));
   }
   let action = match h.kind {
    "source" => "trace callers and inspect tests to verify reachable behavior",
    "dependency declaration" => "check dependency scope/version and locate actual imports or call sites",
    _ => "locate implementation and tests before treating this claim as functionality",
   };
   s.push_str(&format!("  Investigate {k}: start at {}; {action}.\n", cite(h)));
  }
 }
 s.push_str("\nEvidence labels describe support, not quality scores. These are content indicators, not proof of implemented functionality. Missing signals are unknown, not absent. Documentation may describe future work. No raw source excerpts or secrets are printed. No model, execution or integration performed.\n");s
}
#[cfg(test)]mod tests{use super::*;#[test]fn filtering(){assert!(allowed("src/main.rs").is_some());assert!(allowed(".env").is_none());assert!(allowed("src/token.py").is_none());assert!(allowed("vendor/code.rs").is_none());assert!(allowed(".git/config").is_none())}#[test]fn evidence(){let mut e=Evidence::default();scan("src/main.rs","source","use ratatui;\nuse sqlx;\nuse ratatui;",&mut e);assert_eq!(e.hits["Terminal UI"][0].line,1);assert_eq!(e.hits["Terminal UI"].len(),1);assert!(comparison(&e,&Evidence::default()).contains("external unknown"));}#[test]fn no_raw_content(){let mut e=Evidence::default();scan("README.md","documentation","openai secret-value-123",&mut e);assert!(!comparison(&e,&Evidence::default()).contains("secret-value-123"));}#[test]fn sha(){assert!(!valid_sha("main"));assert!(valid_sha(&"a".repeat(40)));}}

#[cfg(test)]
mod milestone_tests {
 use super::*;
 #[test]
 fn keyword_lists_comments_and_identifier_substrings_are_not_implementation() {
  let mut e = Evidence::default();
  scan("src/catalog.rs", "source", r#"
const CATALOG: &[&str] = &["openai", "ratatui", "sqlite", "async fn"];
// use sqlx;
/* use axum;
use tokio; */
let myopenaihelper = 1;
let embedding_count = 0;
"#, &mut e);
  assert!(e.hits.is_empty());
 }
 #[test]
 fn own_rule_catalog_does_not_report_its_listed_capabilities() {
  let mut e = Evidence::default();
  scan("src/evidence.rs", "source", include_str!("evidence.rs"), &mut e);
  assert_eq!(e.hits.keys().map(String::as_str).collect::<Vec<_>>(), vec!["Testing"]);
 }
 #[test]
 fn cargo_dependencies_require_dependency_sections() {
  let mut e = Evidence::default();
  scan("Cargo.toml", "manifest", "[package]\nname = \"openai\"\n[dependencies]\nratatui = \"0.29\"\n[target.'cfg(unix)'.dev-dependencies]\ntokio = { version = \"1\" }\n[package.metadata]\nsqlx = \"planned\"", &mut e);
  assert_eq!(e.hits.len(), 2);
  assert_eq!(e.hits["Terminal UI"][0].line, 4);
  assert_eq!(support(&e.hits["Terminal UI"]), "declared dependency; usage unverified");
 }
 #[test]
 fn json_dependency_keys_not_scripts_or_descriptions() {
  let mut e = Evidence::default();
  scan("package.json", "manifest", r#"{"description":"openai", "scripts":{"test":"pytest"},"dependencies":{"express":"^4","@octokit/rest":"*"},"devDependencies":{"openai":"*"}}"#, &mut e);
  assert_eq!(e.hits.len(), 3);
  assert!(!e.hits.contains_key("Testing"));
  assert_eq!(e.hits["HTTP service"][0].line, 0);
  assert!(comparison(&e, &e).contains("structured dependency key"));
  let mut invalid = Evidence::default();
  scan("package.json", "manifest", "{ openai", &mut invalid);
  assert!(invalid.hits.is_empty());
 }
 #[test]
 fn requirements_are_declarations_not_comments_or_urls() {
  let mut e = Evidence::default();
  scan("requirements.txt", "manifest", "# openai\nhttps://example.org/anthropic\npytest>=8\nfastapi[standard]==0.1\nnot-openai==1", &mut e);
  assert_eq!(e.hits.len(), 2);
  assert_eq!(e.hits["Testing"][0].line, 3);
 }
 #[test]
 fn documentation_is_context_and_empty_partial_scans_are_unknown() {
  let mut e = Evidence { errors: 1, skipped: 4, tree_truncated: true, ..Default::default() };
  scan("README.md", "documentation", "Planned: openai", &mut e);
  let report = comparison(&Evidence::default(), &e);
  assert!(report.contains("context only; implementation unknown"));
  assert!(report.contains("yours unknown"));
  assert!(report.contains("locate implementation and tests"));
  assert!(!report.contains("Candidate strength to investigate:"));
  assert!(comparison(&Evidence::default(), &Evidence::default()).contains("capabilities unknown"));
 }
 #[test]
 fn source_citations_rank_before_context_and_suggestions_are_specific() {
  let mut e = Evidence::default();
  scan("README.md", "documentation", "ratatui", &mut e);
  scan("Cargo.toml", "manifest", "[dependencies]\nratatui = \"0.29\"", &mut e);
  scan("src/main.rs", "source", "use ratatui::Terminal;", &mut e);
  let report = comparison(&e, &e);
  assert!(report.contains("Evidence-backed similarity"));
  assert!(report.find("src/main.rs:1").unwrap() < report.find("Cargo.toml:2").unwrap());
  assert!(report.contains("trace callers and inspect tests"));
  assert!(report.contains("Candidate strength to investigate: Terminal UI"));
  assert_eq!(report, comparison(&e, &e));
 }
}
