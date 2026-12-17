use ara1187::grafico::chart_svg;
use ara1187::json::parse_entries;
use ara1187::nucleo::{analyze,demo_entries,Entry};
use ara1187::web::PAGE;
use std::collections::BTreeSet;
fn keys(lang:&str)->BTreeSet<String>{
    let start=PAGE.find(&format!("\"{}\":",lang)).unwrap();
    let rest=&PAGE[start..];let end=rest.find("\n \"").unwrap_or(rest.len());
    let block=&rest[..end.min(rest.len())];
    block.lines().filter_map(|l|{let l=l.trim();l.strip_prefix('"')})
        .filter_map(|l|l.split('"').next().map(|s|s.to_string())).filter(|k|k!=lang).collect()}
#[test]fn demo_patterns(){
    let s=analyze(&demo_entries()).unwrap();
    assert_eq!(s.count,10);assert!((s.mean-4.8).abs()<1e-9);
    assert!(s.trend<0.0);assert_eq!(s.top_trigger,"evening");
    assert_eq!(s.high_days,2);assert!(s.mean_with_contact<s.mean_without_contact);
    assert_eq!(s.best_date,"2026-12-16");}
#[test]fn validation(){
    let bad=vec![Entry{date:"2026-12-17".into(),intensity:11.0,contact_minutes:0.0,triggers:vec![]}];
    assert!(analyze(&bad).is_err());assert!(analyze(&[]).is_err());}
#[test]fn parse_example(){
    let v=parse_entries(r#"{"entries":[{"date":"2026-12-17","intensity":3,"contact_minutes":55,"triggers":["call"]}]}"#).unwrap();
    assert_eq!(v.len(),1);assert_eq!(v[0].triggers,vec!["call".to_string()]);}
#[test]fn chart_deterministic(){
    assert_eq!(chart_svg(&demo_entries()),chart_svg(&demo_entries()));
    assert!(chart_svg(&demo_entries()).contains("ARA 1187"));}
#[test]fn trilingual_page(){
    assert!(PAGE.contains("localStorage"));assert!(PAGE.contains("ara1187-lang"));
    for l in ["en","pt","es"]{assert!(PAGE.contains(&format!("data-lang=\"{}\"",l)));}
    assert_eq!(keys("en"),keys("pt"));assert_eq!(keys("en"),keys("es"));
    assert!(keys("en").contains("limits"));}
#[test]fn readmes_link_each_other(){
    for f in ["README.md","README.pt-BR.md","README.es.md"]{
        let t=std::fs::read_to_string(f).unwrap_or_else(|_|panic!("missing {f}"));
        for other in ["README.md","README.pt-BR.md","README.es.md"]{assert!(t.contains(other),"{f} lacks {other}");}}}
