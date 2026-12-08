use serde_json::Value;
use std::io::{self, Write, IsTerminal};
use std::process::Command;
fn gh(args:&[&str])->Result<Value,String>{
 let out=Command::new("gh").args(args).output().map_err(|e|e.to_string())?;
 if !out.status.success(){return Err(String::from_utf8_lossy(&out.stderr).trim().to_string())}
 serde_json::from_slice(&out.stdout).map_err(|e|e.to_string())
}
fn field<'a>(v:&'a Value,k:&str)->&'a str{v[k].as_str().unwrap_or("")}
fn clean(s:&str)->String{s.chars().filter(|c|!c.is_control()).collect()}
fn color(s:&str,c:&str)->String{if io::stdout().is_terminal() && std::env::var_os("NO_COLOR").is_none(){format!("\x1b[{}m{}\x1b[0m",c,clean(s))}else{clean(s)}}
fn ask(s:&str)->Option<String>{print!("{}",color(s,"1;36"));io::stdout().flush().ok()?;let mut b=String::new();if io::stdin().read_line(&mut b).ok()?==0{return None}Some(b.trim().to_owned())}
fn suggestion(name:&str)->&str{match name.to_lowercase().as_str(){
 "curio"=>"terminal collaboration agents","clipdesk"=>"video clipping automation","content-engine"=>"ai video generation pipeline","universal-mcp-installer"=>"mcp server management","agent-workspace"=>"ai agent workspace","agent-memory-core"=>"ai agent memory","sentinel-core"=>"agent monitoring",_=>""}}
fn search(q:&str,owner:&str)->Result<(),String>{
 if q.trim().is_empty(){return Err("Enter a public search phrase.".into())}
 // Query is explicitly confirmed by user. Never automatically send private repo metadata.
 if q.chars().any(|c| !(c.is_alphanumeric()||c==' '||c=='-'||c=='_')){return Err("Use plain keywords, without search operators.".into())}
 let v=gh(&["search","repos",&format!("{q} is:public"),"--limit","20","--json","fullName,description,stargazersCount,url"])?;
 let rows=v.as_array().ok_or("Unexpected search response")?;
 let mut n=0;
 for r in rows {let name=field(r,"fullName");if name.split('/').next().is_some_and(|x|x.eq_ignore_ascii_case(owner)){continue}n+=1;
 println!("\n{} {}  {} {}",color(&format!("{n:02}"),"36"),color(name,"1;96"),color("★","33"),r["stargazersCount"].as_u64().unwrap_or(0));
 println!("   {}",clean(field(r,"description")));println!("   {}",color(field(r,"url"),"34"));}
 if n==0{println!("{}",color("No external matches. Try fewer keywords.","33"))}
 else{println!("\n{} public repositories found (up to 20; GitHub search relevance).",n);}
 Ok(())
}
fn main()->Result<(),String>{
 let user=gh(&["api","user"])?;let login=field(&user,"login");
 let v=gh(&["repo","list",login,"--limit","100","--json","name,visibility"])?;
 let repos=v.as_array().ok_or("Unexpected repository response")?;
 loop{
 println!("\n{}",color("╔════════ CURIO / DISCOVERY ════════╗","1;36"));
 println!("  GitHub: {}  |  {} repositories loaded",color(login,"1;32"),repos.len());
 println!("  Select a repository to find related public projects.\n");
 for (i,r) in repos.iter().enumerate(){let vis=field(r,"visibility");println!("  {:>2}. {:<32} {}",i+1,color(field(r,"name"),"1;97"),color(vis,if vis=="PUBLIC"{"32"}else{"33"}));}
 println!("\n  {} Manual public search    {} Exit",color("S","36"),color("0","36"));
 let Some(choice)=ask("curio > ") else{break};
 if choice=="0"{break}
 let q=if choice.eq_ignore_ascii_case("s"){ask("Public search keywords > ")}else if let Ok(i)=choice.parse::<usize>(){
 if i==0||i>repos.len(){println!("Invalid selection.");continue}
 let r=&repos[i-1];let name=field(r,"name");println!("Selected: {}",color(name,"1;36"));
 println!("Search sends your chosen keywords to GitHub. Private repository names and descriptions are not sent automatically.");
 let hint=suggestion(name);
 if !hint.is_empty(){println!("Suggested generic keywords: {}",color(hint,"35"))}
 let Some(q)=ask("Enter keywords (blank accepts suggestion) > ") else{break};
 Some(if q.is_empty(){hint.to_owned()}else{q})
 }else{println!("Choose a repository number or S.");continue};
 let Some(q)=q else{break};if q.is_empty(){continue}
 println!("Searching GitHub for: {}",clean(&q));
 if let Err(e)=search(&q,login){println!("{}",color(&format!("Search failed: {e}"),"31"))}
 if ask("\nEnter to return > ").is_none(){break}
 }
 Ok(())
}
