//! Deterministic SVG chart: intensity bars per diary day.
use crate::nucleo::Entry;
pub fn chart_svg(entries:&[Entry])->String{
    let mut s=String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 760 360\" font-family=\"sans-serif\">\n<rect width=\"760\" height=\"360\" fill=\"#04102a\"/>\n<text x=\"36\" y=\"42\" fill=\"#eaf2ff\" font-size=\"24\" font-weight=\"700\">ARA 1187 — Loneliness Diary</text>\n<text x=\"36\" y=\"68\" fill=\"#a9c2e8\" font-size=\"14\">felt intensity 0–10 per day (demo, 2026-12-17)</text>\n");
    let bw=600.0/entries.len().max(1) as f64;
    for(i,e)in entries.iter().enumerate(){
        let h=e.intensity/10.0*210.0;let x=60.0+i as f64*bw;
        let color=if e.intensity>=7.0{"#fb7185"}else if e.intensity>=4.0{"#ffd166"}else{"#38bdf8"};
        s+=&format!("<rect x=\"{:.1}\" y=\"{:.1}\" width=\"{:.1}\" height=\"{:.1}\" rx=\"6\" fill=\"{}\"/>\n",x,300.0-h,bw-10.0,h,color);
        s+=&format!("<text x=\"{:.1}\" y=\"{:.1}\" fill=\"#eaf2ff\" font-size=\"13\" text-anchor=\"middle\">{:.0}</text>\n",x+(bw-10.0)/2.0,290.0-h,e.intensity);
        s+=&format!("<text x=\"{:.1}\" y=\"322\" fill=\"#a9c2e8\" font-size=\"11\" text-anchor=\"middle\">{}</text>\n",x+(bw-10.0)/2.0,&e.date[5..]);}
    s+="<line x1=\"48\" y1=\"300\" x2=\"712\" y2=\"300\" stroke=\"#33507f\" stroke-width=\"2\"/>\n</svg>\n";s}
