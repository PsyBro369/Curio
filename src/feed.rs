//! Last successful portfolio snapshot; failed refreshes never replace it.
use serde_json::{json,Value};
use curio::state::State;
use std::time::{SystemTime,UNIX_EPOCH};
pub fn validate(v:&Value)->Result<(),String>{
    if v["schema"]!=1 || v["saved_unix"].as_u64().is_none() {return Err("invalid cache schema/time".into())}
    let owner=v["owner"].as_str().ok_or("invalid cached owner")?;
    if owner.is_empty() || owner.len()>100 || !owner.bytes().all(|b|b.is_ascii_alphanumeric()||b==b'-') {return Err("invalid cached owner".into())}
    let repos=v["repos"].as_array().ok_or("invalid cached projects")?;
    let rows=v["rows"].as_array().ok_or("invalid cached results")?;
    if repos.len()>100 || rows.len()>144 {return Err("cache count exceeded".into())}
    for r in repos { if r["name"].as_str().is_none() || r["description"].as_str().is_none() || !["PUBLIC","PRIVATE","INTERNAL"].contains(&r["visibility"].as_str().unwrap_or("")) {return Err("invalid cached project".into())} }
    for r in rows { if r["fullName"].as_str().is_none() || r["sourceProjects"].as_array().is_none_or(|a|a.len()>100||a.iter().any(|v|v.as_str().is_none())) {return Err("invalid cached result".into())} }
    if v["queries"].as_array().is_none_or(|a|a.len()>12||a.iter().any(|q|q.as_str().is_none())) {return Err("invalid cached queries".into())}
    Ok(())
}
pub fn load(state:Option<&State>)->Result<Option<Value>,String>{
    let v=match state {Some(s)=>s.read("github-v1.json")?,None=>None};
    if let Some(v)=&v {validate(v)?;} Ok(v)
}
pub fn refresh()->Result<Value,String>{
    let user=crate::gh(&["api","user"])?;
    let owner=crate::f(&user,"login");
    let response=crate::gh(&["repo","list",owner,"--limit","100","--json","name,visibility,description"])?;
    let repos:Vec<_>=response.as_array().ok_or("invalid repositories")?.iter().take(100).map(|r|json!({"name":crate::f(r,"name"),"visibility":crate::f(r,"visibility"),"description":crate::f(r,"description")})).collect();
    let (rows,queries)=crate::discovery::discover(&repos,owner)?;
    let rows:Vec<_>=rows.iter().map(|r|json!({"fullName":crate::f(r,"fullName"),"description":crate::f(r,"description"),"url":crate::f(r,"url"),"stargazersCount":r["stargazersCount"],"sourceProjects":r["sourceProjects"]})).collect();
    let v=json!({"schema":1,"saved_unix":SystemTime::now().duration_since(UNIX_EPOCH).map_err(|_|"invalid clock")?.as_secs(),"owner":owner,"repos":repos,"rows":rows,"queries":queries});
    validate(&v)?;Ok(v)
}
pub fn cached_result(v:&Value)->(Vec<Value>,Vec<String>){
    (v["rows"].as_array().unwrap().clone(),v["queries"].as_array().unwrap().iter().map(|q|q.as_str().unwrap().to_owned()).collect())
}
