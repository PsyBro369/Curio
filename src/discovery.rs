use serde_json::Value;
use crate::f;
use std::collections::HashMap;

pub const MAX_PROJECTS: usize = 100;
pub const MAX_QUERIES: usize = 12;
pub const RESULTS_PER_QUERY: usize = 12;

pub fn queries(r:&Value)->Vec<&'static str>{
 let s=format!("{} {}",f(r,"name"),f(r,"description")).to_lowercase();
 // Only fixed public vocabulary may leave the local machine. No raw private metadata.
 let rules=[(&["terminal","curio"][..],"terminal collaboration"),(&["clip","video","media"][..],"video editing automation"),(&["mcp"][..],"mcp server management"),(&["memory"][..],"ai agent memory"),(&["agent","orchestration"][..],"ai agent orchestration"),(&["chess"][..],"chess visualization"),(&["monitor","sentinel"][..],"system monitoring"),(&["download"][..],"download manager"),(&["flowise","workflow"][..],"ai workflow automation"),(&["comfy","nodes"][..],"comfyui custom nodes"),(&["desktop"][..],"desktop automation"),(&["web","creative"][..],"creative web design")];
 let mut out=Vec::new();for (keys,q) in rules{if keys.iter().any(|k|s.contains(k)){out.push(q)}}out.truncate(2);out
}

// The plan contains only static allowlisted queries. Project indices stay local.
fn plan(repos: &[Value]) -> Vec<(&'static str, Vec<usize>)> {
    let mut plan: Vec<(&str, Vec<usize>)> = Vec::new();
    for (i, repo) in repos.iter().take(MAX_PROJECTS).enumerate() {
        for query in queries(repo) {
            if let Some((_, sources)) = plan.iter_mut().find(|(q, _)| *q == query) {
                sources.push(i);
            } else if plan.len() < MAX_QUERIES {
                plan.push((query, vec![i]));
            }
        }
    }
    plan
}

pub fn discover_with(
    repos: &[Value], owner: &str,
    mut search: impl FnMut(&str) -> Result<Value, String>,
) -> Result<(Vec<Value>, Vec<&'static str>), String> {
    let plan = plan(repos);
    let mut results: Vec<Value> = Vec::new();
    let mut seen = HashMap::new();
    for (query, sources) in &plan {
        let response = search(&format!("{query} is:public"))?;
        for candidate in response.as_array().ok_or("Invalid search response")?.iter().take(RESULTS_PER_QUERY) {
            let name = f(candidate, "fullName");
            let Some((candidate_owner, repo)) = name.split_once('/') else { continue };
            if candidate_owner.is_empty() || repo.is_empty() || candidate_owner.eq_ignore_ascii_case(owner) { continue }
            let next = results.len();
            let index = *seen.entry(name.to_ascii_lowercase()).or_insert_with(|| {
                let mut row = candidate.clone();
                row["sourceProjects"] = serde_json::json!([]);
                results.push(row);
                next
            });
            let provenance = results[index]["sourceProjects"].as_array_mut().unwrap();
            for source in sources {
                let name = serde_json::json!(f(&repos[*source], "name"));
                if !provenance.contains(&name) { provenance.push(name); }
            }
        }
    }
    Ok((results, plan.into_iter().map(|(q, _)| q).collect()))
}

pub fn source_project<'a>(row: &'a Value, selected: &'a str) -> &'a str {
    let sources = row["sourceProjects"].as_array();
    if sources.is_some_and(|s| s.iter().any(|v| v.as_str() == Some(selected))) { selected }
    else { sources.and_then(|s| s.first()).and_then(Value::as_str).unwrap_or(selected) }
}

pub fn discover(repos: &[Value], owner: &str) -> Result<(Vec<Value>, Vec<&'static str>), String> {
    discover_with(repos, owner, |query| crate::gh(&[
        "search", "repos", query, "--limit", "12", "--json",
        "fullName,description,stargazersCount,url,updatedAt",
    ]))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn shared_queries_merge_case_insensitive_results_and_provenance() {
        let repos = vec![json!({"name":"private-video"}), json!({"name":"private-media agent"})];
        let mut calls = Vec::new();
        let (rows, _) = discover_with(&repos, "ME", |q| {
            calls.push(q.to_string());
            Ok(json!([{"fullName":"other/Repo"}, {"fullName":"OTHER/repo"}, {"fullName":"me/own"}, {}]))
        }).unwrap();
        assert_eq!(calls, ["video editing automation is:public", "ai agent orchestration is:public"]);
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0]["sourceProjects"], json!(["private-video", "private-media agent"]));
        assert_eq!(source_project(&rows[0], "private-media agent"), "private-media agent");
        assert_eq!(source_project(&rows[0], "unrelated"), "private-video");
    }

    #[test]
    fn requests_are_bounded_and_never_include_raw_metadata() {
        let names = ["terminal", "video", "mcp", "memory", "agent", "chess", "monitor", "download", "workflow", "comfy", "desktop", "web"];
        let repos: Vec<_> = (0..150).map(|i| json!({"name":names[i % names.len()], "description":"SECRET_TOKEN customer@example.com https://private.invalid"})).collect();
        let mut count = 0;
        let (rows, qs) = discover_with(&repos, "me", |q| {
            count += 1;
            assert!(!q.contains("SECRET"));
            assert!(!q.contains('@'));
            assert!(!q.contains("private.invalid"));
            assert!(q.ends_with(" is:public"));
            Ok(Value::Array((0..30).map(|i| json!({"fullName":format!("public/repo-{count}-{i}")})).collect()))
        }).unwrap();
        assert_eq!(count, MAX_QUERIES);
        assert_eq!(qs.len(), MAX_QUERIES);
        assert_eq!(rows.len(), MAX_QUERIES * RESULTS_PER_QUERY);
        let mut capped = vec![json!({"name":"unclassified"}); MAX_PROJECTS];
        capped.push(json!({"name":"video"}));
        assert!(plan(&capped).is_empty());
    }

    #[test]
    fn unknown_topics_make_no_requests_and_selected_scope_stays_local() {
        let (rows, qs) = discover_with(&[json!({"name":"secret-xyz"})], "me", |_| panic!("unexpected request")).unwrap();
        assert!(rows.is_empty() && qs.is_empty());
        assert_eq!(queries(&json!({"name":"video mcp agent"})).len(), 2);
        let (rows, _) = discover_with(&[json!({"name":"video"})], "me", |_| Ok(json!([{"fullName":"other/repo"}]))).unwrap();
        assert_eq!(rows[0]["sourceProjects"], json!(["video"]));
    }

    #[test]
    fn errors_and_malformed_responses_are_reported() {
        let repos = [json!({"name":"video"})];
        assert_eq!(discover_with(&repos, "me", |_| Err("rate limited".into())).unwrap_err(), "rate limited");
        assert!(discover_with(&repos, "me", |_| Ok(json!({}))).is_err());
    }
}
