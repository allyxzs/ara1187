//! Minimal JSON helpers (no external crates).
use crate::nucleo::Entry;
fn field_str(obj:&str,key:&str)->Option<String>{
    let pat=format!("\"{}\"",key);let i=obj.find(&pat)?+pat.len();
    let rest=obj[i..].trim_start().strip_prefix(':')?.trim_start().strip_prefix('"')?;
    Some(rest[..rest.find('"')?].to_string())}
fn field_num(obj:&str,key:&str)->Option<f64>{
    let pat=format!("\"{}\"",key);let i=obj.find(&pat)?+pat.len();
    let rest=obj[i..].trim_start().strip_prefix(':')?.trim_start();
    let mut end=0;for(j,ch)in rest.char_indices(){
        if ch.is_ascii_digit()||ch=='.'||ch=='-'{end=j+ch.len_utf8();}else{break;}}
    rest[..end].parse().ok()}
fn field_arr(obj:&str,key:&str)->Vec<String>{
    let pat=format!("\"{}\"",key);
    let Some(i)=obj.find(&pat)else{return vec![]};
    let Some(open)=obj[i..].find('[')else{return vec![]};
    let Some(close)=obj[i+open..].find(']')else{return vec![]};
    let inner=&obj[i+open+1..i+open+close];
    inner.split('"').skip(1).step_by(2).map(|s|s.to_string()).collect()}
/// Parse {"entries":[{...}, ...]} (also accepts a bare array).
pub fn parse_entries(input:&str)->Result<Vec<Entry>,String>{
    let mut out=Vec::new();let mut depth=0i32;let mut start:Option<usize>=None;
    for(i,ch)in input.char_indices(){match ch{
        '{'=>{if depth==1{start=Some(i);}depth+=1;}
        '}'=>{depth-=1;if depth==1{if let Some(s)=start.take(){
            let obj=&input[s..=i];
            if let Some(date)=field_str(obj,"date"){
                out.push(Entry{date,
                    intensity:field_num(obj,"intensity").ok_or("missing intensity")?,
                    contact_minutes:field_num(obj,"contact_minutes").unwrap_or(0.0),
                    triggers:field_arr(obj,"triggers")});}}}}
        _=>{}}}
    if out.is_empty(){return Err("no entries found".into());}
    Ok(out)}
