use ara1187::grafico::chart_svg;
use ara1187::json::parse_entries;
use ara1187::nucleo::{analyze,demo_entries,summary_json,Summary};
use ara1187::web::PAGE;
use std::io::{Read,Write};
use std::net::TcpListener;
fn show(s:&Summary,lang:&str){
    let title=match lang{"pt"=>"ARA 1187 — Diário de Solidão (demo, 2026-12-17)",
        "es"=>"ARA 1187 — Diario de Soledad (demo, 2026-12-17)",
        _=>"ARA 1187 — Loneliness Diary (demo, 2026-12-17)"};
    println!("{}",title);
    println!("{} days · mean intensity {:.2} · trend {:+.2} · contact {:.0} min/day",s.count,s.mean,s.trend,s.contact_mean);
    println!("lightest {} ({:.1}) · heaviest {} ({:.1}) · top trigger {} x{} · {} high days",
        s.best_date,s.best,s.worst_date,s.worst,s.top_trigger,s.top_trigger_count,s.high_days);
    println!("intensity with >=30 min contact {:.2} vs <30 min {:.2} · next step: {}",
        s.mean_with_contact,s.mean_without_contact,s.suggestion);
    println!("Note: private diary, not therapy or a crisis service; in crisis seek local emergency/crisis line or a trusted person.");}
fn respond(stream:&mut std::net::TcpStream,code:&str,ctype:&str,body:&str){
    let _=write!(stream,"HTTP/1.1 {}\r\nContent-Type: {}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",code,ctype,body.len(),body);}
fn serve(){
    let listener=TcpListener::bind("127.0.0.1:11870").expect("bind 127.0.0.1:11870");
    println!("ARA 1187 Loneliness Diary at http://127.0.0.1:11870");
    for stream in listener.incoming(){
        let mut stream=match stream{Ok(s)=>s,Err(_)=>continue};
        let mut raw:Vec<u8>=Vec::new();let mut buf=[0u8;8192];
        loop{let n=stream.read(&mut buf).unwrap_or(0);if n==0{break;}
            raw.extend_from_slice(&buf[..n]);
            let text=String::from_utf8_lossy(&raw);
            if let Some(pos)=text.find("\r\n\r\n"){
                let want:usize=text[..pos].lines()
                    .find_map(|l|l.to_lowercase().strip_prefix("content-length:").and_then(|v|v.trim().parse().ok()))
                    .unwrap_or(0);
                if raw.len()>=pos+4+want{break;}}
            if raw.len()>1_000_000{break;}}
        let req=String::from_utf8_lossy(&raw).to_string();
        let first=req.lines().next().unwrap_or("").to_string();
        if first.starts_with("GET /api/health"){
            respond(&mut stream,"200 OK","application/json","{\"ok\":true,\"agente\":\"ara1187\",\"porta\":11870}");
        }else if first.starts_with("GET /api/demo"){
            let s=analyze(&demo_entries()).unwrap();
            respond(&mut stream,"200 OK","application/json",&summary_json(&s));
        }else if first.starts_with("POST /api/analyze"){
            let body=req.split("\r\n\r\n").nth(1).unwrap_or("");
            match parse_entries(body).and_then(|e|analyze(&e)){
                Ok(s)=>respond(&mut stream,"200 OK","application/json",&summary_json(&s)),
                Err(e)=>respond(&mut stream,"400 Bad Request","application/json",&format!("{{\"error\":\"{}\"}}",e.replace('"',"'")))}
        }else if first.starts_with("GET / ")||first.starts_with("GET /index"){
            respond(&mut stream,"200 OK","text/html; charset=utf-8",PAGE);
        }else{respond(&mut stream,"404 Not Found","application/json","{\"error\":\"not found\"}");}}}
fn main(){
    let args:Vec<String>=std::env::args().skip(1).collect();
    let lang=args.windows(2).find(|w|w[0]=="--lang").map(|w|w[1].as_str()).unwrap_or("en");
    match args.first().map(|s|s.as_str()).unwrap_or("demo"){
        "--version"|"version"=>println!("ara1187 1.0.0"),
        "demo"=>show(&analyze(&demo_entries()).unwrap(),lang),
        "analyze"|"diario"=>{
            let path=args.get(1).expect("usage: ara1187 analyze exemplo/diario.json");
            let raw=std::fs::read_to_string(path).expect("read example");
            show(&analyze(&parse_entries(&raw).expect("parse entries")).expect("analyze"),lang);}
        "grafico"=>{
            let out=args.get(1).map(|s|s.as_str()).unwrap_or("assets/grafico.svg");
            std::fs::write(out,chart_svg(&demo_entries())).expect("write chart");
            println!("wrote {}",out);}
        "serve"=>serve(),
        _=>{eprintln!("commands: demo | analyze <file.json> | grafico [out.svg] | serve | --version [--lang en|pt|es]");std::process::exit(2);}}}
