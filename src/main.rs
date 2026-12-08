mod evidence;
mod discovery;
use discovery::discover;
mod intelligence;
use serde_json::Value;
use std::{io::{self},process::Command,sync::mpsc,thread,time::Duration};
use crossterm::{event::{self,Event,KeyCode,KeyModifiers},execute,terminal::{enable_raw_mode,disable_raw_mode,EnterAlternateScreen,LeaveAlternateScreen}};
use ratatui::{Terminal,backend::CrosstermBackend,layout::{Constraint,Direction,Layout},style::{Color,Style,Modifier},widgets::{Block,Borders,List,ListItem,ListState,Paragraph,Wrap},text::{Line,Span}};
fn gh(a:&[&str])->Result<Value,String>{let o=Command::new("gh").args(a).output().map_err(|e|e.to_string())?;if !o.status.success(){return Err(String::from_utf8_lossy(&o.stderr).trim().into())}serde_json::from_slice(&o.stdout).map_err(|e|e.to_string())}
fn f<'a>(v:&'a Value,k:&str)->&'a str{v[k].as_str().unwrap_or("")}
fn clean(s:&str)->String{s.chars().filter(|c|!c.is_control()).collect()}
struct Restore;impl Drop for Restore{fn drop(&mut self){let _=disable_raw_mode();let _=execute!(io::stdout(),LeaveAlternateScreen);}}
fn main()->Result<(),Box<dyn std::error::Error>>{
 let args: Vec<String> = std::env::args().collect();
 if args.get(1).map(String::as_str) == Some("provider") {
     println!("{}", curio::provider::cli(&args[2..])?);
     return Ok(());
 }

 if matches!(args.get(1).map(String::as_str), Some("history" | "plan")) {
     println!("{}", curio::history::cli(&args[1..])?);
     return Ok(());
 }
 if matches!(args.get(1).map(String::as_str), Some("serve" | "client")) {
     if args.len() > 3 { return Err("Usage: curio serve|client [LOOPBACK_IP:PORT]".into()); }
     let addr = args.get(2).map(String::as_str).unwrap_or("127.0.0.1:7878").parse()?;
     if args[1] == "serve" {
         let listener = curio::local::bind(addr)?;
         println!("Curio local rooms on {} (unauthenticated, ephemeral, loopback only)", listener.local_addr()?);
         curio::local::serve(listener, std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)))?;
     } else { curio::local::client(addr)?; }
     return Ok(());
 }
 // Explicit comparison dispatch avoids unrelated account/discovery requests.
 if args.get(1).map(String::as_str) == Some("--compare") {
     if args.len() != 4 && !(args.len() == 6 && args[4] == "--export") {
         return Err("Usage: curio --compare OWNER/REPO OWNER/REPO [--export NEW_ABSOLUTE_FILE]".into());
     }
     if args.len() == 6 {
         curio::history::check_export_path(std::path::Path::new(&args[5]))?;
         println!("{}", intelligence::export(&args[2], &args[3], std::path::Path::new(&args[5]))?);
     } else { println!("{}", intelligence::report(&args[2], &args[3])?); }
     return Ok(());
 }
 let user=gh(&["api","user"])?;let owner=f(&user,"login").to_string();let v=gh(&["repo","list",&owner,"--limit","100","--json","name,visibility,description"])?;let repos=v.as_array().ok_or("Invalid repo response")?.clone();
 if repos.is_empty(){println!("No repositories found.");return Ok(())}
 if std::env::args().any(|a|a=="--check"){let (r,q)=discover(&repos,&owner)?;println!("{} repositories; portfolio -> {:?}: {} matches",repos.len(),q,r.len());return Ok(())}
 enable_raw_mode()?;let _restore=Restore;execute!(io::stdout(),EnterAlternateScreen)?;let mut terminal=Terminal::new(CrosstermBackend::new(io::stdout()))?;
 let (tx,rx)=mpsc::channel();let mut idx=0usize;let mut ri=0usize;let mut focus=false;let mut rows:Vec<Value>=vec![];let mut status:String;let mut cache=std::collections::HashMap::new();let mut inflight=std::collections::HashSet::new();
 let portfolio_key=repos.len();let mut portfolio=true;
 let start=|i:usize, pending:&mut std::collections::HashSet<usize>|{if !pending.is_empty(){return}pending.insert(i);let tx=tx.clone();let r=if i==portfolio_key{repos.clone()}else{vec![repos[i].clone()]};let o=owner.clone();thread::spawn(move||{let _=tx.send((i,discover(&r,&o)));});};
 start(portfolio_key,&mut inflight);
 let (report_tx,report_rx)=mpsc::channel::<Result<String,String>>();
 let mut overlay:Option<String>=None;let mut scroll=0u16;let mut busy=false;

 loop{
 if let Ok(res)=report_rx.try_recv(){busy=false;overlay=Some(res.unwrap_or_else(|e|format!("Comparison failed: {e}")));scroll=0;}
 while let Ok((i,res))=rx.try_recv(){inflight.remove(&i);cache.insert(i,res);}
 let key=if portfolio{portfolio_key}else{idx};
 if !cache.contains_key(&key){start(key,&mut inflight)}
 if let Some(res)=cache.get(&key){match res{Ok((r,q))=>{rows=r.clone();status=if q.is_empty(){"No safe topic inferred for this scope yet.".into()}else{format!("{} matches · {}",r.len(),q.join(" / "))}},Err(e)=>{rows.clear();status=format!("GitHub search error: {}",clean(e));}}}else{rows.clear();status="Discovering related public projects…".into();}
 ri=ri.min(rows.len().saturating_sub(1));
 terminal.draw(|frame|{let area=frame.area();if let Some(ref report)=overlay{frame.render_widget(Paragraph::new(report.as_str()).style(Style::default().fg(Color::Rgb(205,216,240)).bg(Color::Rgb(12,17,28))).wrap(Wrap{trim:false}).scroll((scroll,0)).block(Block::default().title(" CURIO INTELLIGENCE  |  ↑↓ Scroll · Esc Back ").borders(Borders::ALL).border_style(Style::default().fg(Color::Rgb(139,163,255)))),area);return;}let outer=Layout::default().direction(Direction::Vertical).constraints([Constraint::Length(3),Constraint::Min(6),Constraint::Length(3)]).split(area);
 let p=Style::default().fg(Color::Rgb(139,163,255));let bg=Style::default().bg(Color::Rgb(12,17,28));let mint=Style::default().fg(Color::Rgb(92,224,174));
 frame.render_widget(Paragraph::new(Line::from(vec![Span::styled("  ◈ CURIO  /  DISCOVER   ",p.add_modifier(Modifier::BOLD)),Span::styled(format!("● {}  ·  {} projects",owner,repos.len()),mint)])).style(bg).block(Block::default().borders(Borders::ALL).border_style(p)),outer[0]);
 let cols=Layout::default().direction(Direction::Horizontal).constraints([Constraint::Percentage(32),Constraint::Percentage(68)]).split(outer[1]);
 let left=List::new(repos.iter().map(|r|ListItem::new(Line::from(vec![Span::raw(clean(f(r,"name"))),Span::styled(if f(r,"visibility")=="PUBLIC"{"  ◇"}else{"  ◆"},mint)]))).collect::<Vec<_>>()).block(Block::default().title(" YOUR PROJECTS ").borders(Borders::ALL).border_style(if !focus{p}else{Style::default().fg(Color::DarkGray)})).style(bg).highlight_style(Style::default().bg(Color::Rgb(41,57,91)).fg(Color::White).add_modifier(Modifier::BOLD)).highlight_symbol("▸ ");
 let mut ls=ListState::default();ls.select(Some(idx));frame.render_stateful_widget(left,cols[0],&mut ls);
 let right=Layout::default().direction(Direction::Vertical).constraints([Constraint::Length(3),Constraint::Min(2),Constraint::Length(6)]).split(cols[1]);
 frame.render_widget(Paragraph::new(vec![Line::styled(if portfolio{"Related to your portfolio".into()}else{format!("Related to {}",clean(f(&repos[idx],"name")))},p),Line::raw(&status)]).wrap(Wrap{trim:true}).style(bg),right[0]);
 let items=rows.iter().map(|r|ListItem::new(vec![Line::from(vec![Span::styled(clean(f(r,"fullName")),p),Span::styled(format!("  ★ {}",r["stargazersCount"].as_u64().unwrap_or(0)),Style::default().fg(Color::Yellow))]),Line::raw(clean(f(r,"description"))),Line::raw(format!("Sources: {}",r["sourceProjects"].as_array().unwrap().iter().filter_map(Value::as_str).map(clean).collect::<Vec<_>>().join(", ")))])).collect::<Vec<_>>();
 let list=List::new(items).block(Block::default().title(" PUBLIC DISCOVERY ").borders(Borders::ALL).border_style(if focus{p}else{Style::default().fg(Color::DarkGray)})).style(bg).highlight_style(Style::default().bg(Color::Rgb(35,48,75))).highlight_symbol("▸ ");let mut rs=ListState::default();if !rows.is_empty(){rs.select(Some(ri))}frame.render_stateful_widget(list,right[1],&mut rs);
 let info=rows.get(ri).map(|r|format!("Target: {} | Owner: {}\n{}\n{}",clean(discovery::source_project(r,f(&repos[idx],"name"))),f(r,"fullName").split('/').next().unwrap_or(""),clean(f(r,"url")),clean(f(r,"description")))).unwrap_or_else(||"Select a project. Discovery starts automatically.".into());
 frame.render_widget(Paragraph::new(info).wrap(Wrap{trim:true}).style(bg).block(Block::default().title(" PROJECT INSPECTOR ").borders(Borders::ALL).border_style(p)),right[2]);
 frame.render_widget(Paragraph::new(" ↑↓ Navigate   Tab Switch   P Portfolio/project   C Compare   A Agent plan   R Refresh   Q Quit   ◇ Public / ◆ Private ").style(bg).block(Block::default().borders(Borders::ALL).border_style(p)),outer[2]);})?;
 if event::poll(Duration::from_millis(150))?{if let Event::Key(k)=event::read()?{if k.kind!=event::KeyEventKind::Press{continue}if overlay.is_some(){match k.code{KeyCode::Esc|KeyCode::Char('q')=>{if !busy{overlay=None}},KeyCode::Down=>scroll=scroll.saturating_add(1),KeyCode::Up=>scroll=scroll.saturating_sub(1),_=>{}}continue}let old=idx;match k.code{
 KeyCode::Char('c') if !k.modifiers.contains(KeyModifiers::CONTROL)=>{if let Some(r)=rows.get(ri){let a=format!("{}/{}",owner,discovery::source_project(r,f(&repos[idx],"name")));let b=f(r,"fullName").to_owned();let t=report_tx.clone();busy=true;scroll=0;overlay=Some("Fetching revision-pinned metadata and bounded source evidence…".into());thread::spawn(move||{let _=t.send(intelligence::report(&a,&b));});}},
 KeyCode::Char('a')=>{if let Some(r)=rows.get(ri){scroll=0;overlay=Some(intelligence::agent_plan(&format!("{}/{}",owner,discovery::source_project(r,f(&repos[idx],"name"))),f(r,"fullName")));}},
KeyCode::Char('q')|KeyCode::Esc=>break,KeyCode::Char('c') if k.modifiers.contains(KeyModifiers::CONTROL)=>break,KeyCode::Tab=>focus=!focus,KeyCode::Down=>if focus{ri=(ri+1).min(rows.len().saturating_sub(1))}else{idx=(idx+1).min(repos.len()-1)},KeyCode::Up=>if focus{ri=ri.saturating_sub(1)}else{idx=idx.saturating_sub(1)},KeyCode::Char('p')|KeyCode::Char('P')=>{portfolio=!portfolio;ri=0},KeyCode::Char('r')=>{if inflight.is_empty(){cache.remove(&key);}},_=>{}}if old!=idx{ri=0;}}}
 }
 Ok(())
}
