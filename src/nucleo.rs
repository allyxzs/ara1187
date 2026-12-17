//! Core of ARA 1187 Loneliness Diary (Diário de Solidão).
use std::collections::BTreeMap;
#[derive(Clone, Debug)]
pub struct Entry { pub date: String, pub intensity: f64, pub contact_minutes: f64, pub triggers: Vec<String> }
#[derive(Clone, Debug)]
pub struct Summary { pub count: usize, pub mean: f64, pub trend: f64, pub contact_mean: f64,
    pub best_date: String, pub best: f64, pub worst_date: String, pub worst: f64,
    pub top_trigger: String, pub top_trigger_count: usize, pub high_days: usize,
    pub mean_with_contact: f64, pub mean_without_contact: f64, pub suggestion: String }
fn e(date:&str,i:f64,c:f64,t:&[&str])->Entry{Entry{date:date.into(),intensity:i,contact_minutes:c,triggers:t.iter().map(|s|s.to_string()).collect()}}
pub fn demo_entries()->Vec<Entry>{vec![
 e("2026-12-08",7.0,10.0,&["evening","work"]),e("2026-12-09",6.0,25.0,&["evening"]),
 e("2026-12-10",8.0,0.0,&["weekend","silence"]),e("2026-12-11",5.0,45.0,&["work"]),
 e("2026-12-12",4.0,60.0,&["evening"]),e("2026-12-13",6.0,20.0,&["silence"]),
 e("2026-12-14",3.0,75.0,&["walk"]),e("2026-12-15",4.0,40.0,&["evening"]),
 e("2026-12-16",2.0,90.0,&["walk","call"]),e("2026-12-17",3.0,55.0,&["call"])]}
pub fn analyze(entries:&[Entry])->Result<Summary,String>{
    if entries.is_empty(){return Err("no entries".into());}
    for x in entries{
        if x.date.len()!=10{return Err(format!("bad date {}",x.date));}
        if !(0.0..=10.0).contains(&x.intensity){return Err("intensity must be 0-10".into());}
        if x.contact_minutes<0.0{return Err("contact_minutes must be >= 0".into());}}
    let n=entries.len() as f64;
    let mean=entries.iter().map(|x|x.intensity).sum::<f64>()/n;
    let half=entries.len()/2;
    let (first,second)=if half==0{(mean,mean)}else{
        (entries[..half].iter().map(|x|x.intensity).sum::<f64>()/half as f64,
         entries[half..].iter().map(|x|x.intensity).sum::<f64>()/(entries.len()-half) as f64)};
    let best=entries.iter().min_by(|a,b|a.intensity.partial_cmp(&b.intensity).unwrap()).unwrap();
    let worst=entries.iter().max_by(|a,b|a.intensity.partial_cmp(&b.intensity).unwrap()).unwrap();
    let mut trig:BTreeMap<&str,usize>=BTreeMap::new();
    for x in entries{for t in &x.triggers{*trig.entry(t.as_str()).or_default()+=1;}}
    let (top_trigger,top_trigger_count)=trig.iter().max_by_key(|(_,v)|**v)
        .map(|(k,v)|(k.to_string(),*v)).unwrap_or(("-".into(),0));
    let avg=|pred:&dyn Fn(&Entry)->bool|{let v:Vec<&Entry>=entries.iter().filter(|x|pred(x)).collect();
        if v.is_empty(){0.0}else{v.iter().map(|x|x.intensity).sum::<f64>()/v.len() as f64}};
    let high_days=entries.iter().filter(|x|x.intensity>=7.0).count();
    let suggestion=if mean>=6.5||high_days>=3{"support"}else if mean>=4.0{"reach"}else{"gentle"};
    Ok(Summary{count:entries.len(),mean,trend:second-first,
        contact_mean:entries.iter().map(|x|x.contact_minutes).sum::<f64>()/n,
        best_date:best.date.clone(),best:best.intensity,worst_date:worst.date.clone(),worst:worst.intensity,
        top_trigger,top_trigger_count,high_days,
        mean_with_contact:avg(&|x|x.contact_minutes>=30.0),
        mean_without_contact:avg(&|x|x.contact_minutes<30.0),
        suggestion:suggestion.into()})}
pub fn summary_json(s:&Summary)->String{format!(
 "{{\"count\":{},\"mean\":{:.4},\"trend\":{:.4},\"contact_mean\":{:.4},\"best_date\":\"{}\",\"best\":{:.2},\"worst_date\":\"{}\",\"worst\":{:.2},\"top_trigger\":\"{}\",\"top_trigger_count\":{},\"high_days\":{},\"mean_with_contact\":{:.4},\"mean_without_contact\":{:.4},\"suggestion\":\"{}\"}}",
 s.count,s.mean,s.trend,s.contact_mean,s.best_date,s.best,s.worst_date,s.worst,
 s.top_trigger.replace('"',""),s.top_trigger_count,s.high_days,s.mean_with_contact,s.mean_without_contact,s.suggestion)}
