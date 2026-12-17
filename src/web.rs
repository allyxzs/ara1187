//! Trilingual page for ARA 1187 (EN default, PT, ES).
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1187 — Loneliness Diary</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 88% -10%,#123a7a,transparent),radial-gradient(700px 500px at 0% 110%,#0b2a5b,transparent),#04102a;color:#eaf2ff;min-height:100vh}
.wrap{max-width:1180px;margin:auto;padding:22px}
header{display:flex;flex-wrap:wrap;gap:12px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;flex-wrap:wrap;gap:6px;background:rgba(255,255,255,.08);border:1px solid rgba(255,255,255,.18);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#eaf2ff;font-weight:800;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#ffd166,#38bdf8);color:#111827}
h1{font-size:clamp(30px,5vw,54px);margin:16px 0 4px;line-height:1.05}
.sub{color:#a9c2e8;max-width:760px;line-height:1.55}
.card{background:rgba(255,255,255,.07);border:1px solid rgba(255,255,255,.15);border-radius:26px;padding:22px;backdrop-filter:blur(14px);margin-top:18px;box-shadow:0 18px 50px rgba(0,0,0,.35)}
.metrics{display:grid;grid-template-columns:repeat(auto-fit,minmax(200px,1fr));gap:14px}
.metric{border-radius:22px;padding:18px;background:linear-gradient(145deg,rgba(255,255,255,.10),rgba(255,255,255,.03));border:1px solid rgba(255,255,255,.14)}
.metric b{font-size:clamp(30px,4vw,44px);display:block;color:#ffd166;overflow-wrap:anywhere}
.metric span{color:#a9c2e8}
.row{display:flex;flex-wrap:wrap;gap:8px 14px;justify-content:space-between;padding:13px 16px;border-radius:16px;background:rgba(255,255,255,.06);margin-top:10px;border-left:5px solid #ffd166}
textarea{width:100%;min-height:150px;border-radius:16px;border:1px solid rgba(255,255,255,.22);background:rgba(0,0,0,.35);color:#eaf2ff;padding:14px;font-family:ui-monospace,monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:900;background:linear-gradient(90deg,#ffd166,#38bdf8);color:#111827;cursor:pointer;margin:12px 8px 0 0}
.btn.ghost{background:rgba(255,255,255,.10);color:#eaf2ff;border:1px solid rgba(255,255,255,.25)}
.note{color:#a9c2e8;font-size:14px;line-height:1.6;margin-top:16px}
.lighthouse{position:relative;height:150px;margin-top:10px;overflow:hidden;border-radius:26px;background:linear-gradient(180deg,#071a3d,#04102a);border:1px solid rgba(255,209,102,.35)}.beam{position:absolute;right:120px;top:34px;width:62%;height:54px;background:linear-gradient(90deg,transparent,rgba(255,209,102,.55));clip-path:polygon(0 38%,100% 0,100% 100%,0 62%);animation:sweep 7s ease-in-out infinite alternate}@keyframes sweep{from{transform:rotate(-4deg)}to{transform:rotate(5deg)}}.tower{position:absolute;right:74px;bottom:0;width:54px;height:118px;background:repeating-linear-gradient(180deg,#f8fafc 0 22px,#1d4ed8 22px 44px);clip-path:polygon(18% 0,82% 0,100% 100%,0 100%)}.lamp{position:absolute;right:88px;top:14px;width:26px;height:26px;border-radius:50%;background:#ffd166;box-shadow:0 0 34px #ffd166}.row{border-left-color:#ffd166}
@media(max-width:640px){.wrap{padding:14px}.card{padding:16px}}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1187</strong><span style="padding:8px 4px" data-i18n="local"></span></div>
<nav class="pill" aria-label="Language"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<div class="lighthouse" aria-hidden="true"><div class="beam"></div><div class="tower"><i></i><i></i><i></i></div><div class="lamp"></div></div>
<h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<section class="card"><h2 data-i18n="overview"></h2><div class="metrics" id="metrics"></div>
<h3 data-i18n="details"></h3><div id="rows"></div></section>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input" aria-label="JSON"></textarea><br>
<button class="btn" id="run" data-i18n="run"></button><button class="btn ghost" id="demo" data-i18n="demo"></button>
<p id="msg" class="note" role="status"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
 "en": {
  "local": "local · private",
  "title": "Loneliness Diary",
  "subtitle": "A lighthouse log for lonely days: record intensity, contact minutes and triggers, and see patterns — gently, privately, offline.",
  "overview": "Your log at a glance",
  "details": "Days and patterns",
  "try": "Analyze your entries",
  "tryhint": "Paste JSON like the example (entries with date, intensity 0–10, contact_minutes, triggers). Nothing leaves this machine.",
  "run": "Analyze diary",
  "demo": "Load demo",
  "ok": "Diary updated.",
  "err": "Invalid JSON or values (intensity must be 0–10).",
  "mean": "mean intensity",
  "trend": "trend (2nd half − 1st)",
  "contact": "mean contact min/day",
  "best": "lightest day",
  "worst": "heaviest day",
  "top": "most frequent trigger",
  "high": "high days (≥7)",
  "withc": "intensity with ≥30 min contact",
  "withoutc": "intensity with <30 min contact",
  "sug_gentle": "Keep the rhythm that is helping; note what worked.",
  "sug_reach": "Consider one small, low-pressure contact today.",
  "sug_support": "Heavy stretch: consider telling a trusted person or a professional.",
  "limits": "Honest limits: a private self-reflection diary, not a diagnosis or therapy, and not a crisis service. If loneliness comes with thoughts of harming yourself, contact local emergency services, a crisis line in your country, or a trusted person right away. A health professional can offer support this tool cannot."
 },
 "pt": {
  "local": "local · privado",
  "title": "Diário de Solidão",
  "subtitle": "Um diário de farol para dias solitários: registre intensidade, minutos de contato e gatilhos, e veja padrões — com gentileza, privacidade e offline.",
  "overview": "Seu diário em resumo",
  "details": "Dias e padrões",
  "try": "Analise seus registros",
  "tryhint": "Cole JSON como o exemplo (entries com date, intensity 0–10, contact_minutes, triggers). Nada sai desta máquina.",
  "run": "Analisar diário",
  "demo": "Carregar demo",
  "ok": "Diário atualizado.",
  "err": "JSON ou valores inválidos (intensity deve ser 0–10).",
  "mean": "intensidade média",
  "trend": "tendência (2ª metade − 1ª)",
  "contact": "contato médio min/dia",
  "best": "dia mais leve",
  "worst": "dia mais pesado",
  "top": "gatilho mais frequente",
  "high": "dias altos (≥7)",
  "withc": "intensidade com ≥30 min de contato",
  "withoutc": "intensidade com <30 min de contato",
  "sug_gentle": "Mantenha o ritmo que está ajudando; anote o que funcionou.",
  "sug_reach": "Considere um contato pequeno e sem pressão hoje.",
  "sug_support": "Trecho pesado: considere contar a uma pessoa de confiança ou a um profissional.",
  "limits": "Limites honestos: diário privado de autorreflexão, não é diagnóstico nem terapia, e não é serviço de crise. Se a solidão vier com pensamentos de se machucar, procure imediatamente emergência local, uma linha de crise do seu país ou uma pessoa de confiança. Um profissional de saúde pode oferecer apoio que esta ferramenta não pode."
 },
 "es": {
  "local": "local · privado",
  "title": "Diario de Soledad",
  "subtitle": "Un diario de faro para días solitarios: registra intensidad, minutos de contacto y detonantes, y observa patrones, con calma, privacidad y sin conexión.",
  "overview": "Tu diario en resumen",
  "details": "Días y patrones",
  "try": "Analiza tus registros",
  "tryhint": "Pega JSON como el ejemplo (entries con date, intensity 0–10, contact_minutes, triggers). Nada sale de esta máquina.",
  "run": "Analizar diario",
  "demo": "Cargar demo",
  "ok": "Diario actualizado.",
  "err": "JSON o valores no válidos (intensity debe ser 0–10).",
  "mean": "intensidad media",
  "trend": "tendencia (2.ª mitad − 1.ª)",
  "contact": "contacto medio min/día",
  "best": "día más ligero",
  "worst": "día más pesado",
  "top": "detonante más frecuente",
  "high": "días altos (≥7)",
  "withc": "intensidad con ≥30 min de contacto",
  "withoutc": "intensidad con <30 min de contacto",
  "sug_gentle": "Mantén el ritmo que te está ayudando; anota qué funcionó.",
  "sug_reach": "Considera un contacto pequeño y sin presión hoy.",
  "sug_support": "Tramo pesado: considera contarlo a una persona de confianza o a un profesional.",
  "limits": "Límites honestos: diario privado de autorreflexión, no es diagnóstico ni terapia, y no es un servicio de crisis. Si la soledad viene con pensamientos de hacerte daño, contacta de inmediato con emergencias locales, una línea de crisis de tu país o una persona de confianza. Un profesional de salud puede ofrecer un apoyo que esta herramienta no puede."
 }
};
let lang=localStorage.getItem("ara1187-lang")||"en"; if(!I18N[lang])lang="en";
let data=null;
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;");}
function extra(d,t){return{metrics:[[t.mean,d.mean.toFixed(2)],[t.trend,(d.trend>0?"+":"")+d.trend.toFixed(2)],[t.contact,d.contact_mean.toFixed(0)]],
rows:[[t.best,d.best_date+" · "+d.best.toFixed(1)],[t.worst,d.worst_date+" · "+d.worst.toFixed(1)],[t.top,d.top_trigger+" ×"+d.top_trigger_count],[t.high,String(d.high_days)],[t.withc,d.mean_with_contact.toFixed(2)],[t.withoutc,d.mean_without_contact.toFixed(2)],["→",t["sug_"+d.suggestion]]]}}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]||e.dataset.i18n);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];const x=extra(data,t);
 document.getElementById("metrics").innerHTML=x.metrics.map(m=>'<div class="metric"><b>'+esc(m[1])+'</b><span>'+esc(m[0])+'</span></div>').join("");
 document.getElementById("rows").innerHTML=x.rows.map(r=>'<div class="row"><span>'+esc(r[0])+'</span><strong>'+esc(r[1])+'</strong></div>').join("");}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1187-lang",lang);apply();});
async function loadDemo(){const r=await fetch("/api/demo");data=await r.json();render();}
document.getElementById("demo").onclick=async()=>{await loadDemo();document.getElementById("msg").textContent=I18N[lang].ok;};
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/analyze",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0;data=await r.json();render();document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
document.getElementById("input").value="{\"entries\": [{\"date\": \"2026-12-08\", \"intensity\": 7, \"contact_minutes\": 10, \"triggers\": [\"evening\", \"work\"]}, {\"date\": \"2026-12-09\", \"intensity\": 6, \"contact_minutes\": 25, \"triggers\": [\"evening\"]}, {\"date\": \"2026-12-10\", \"intensity\": 8, \"contact_minutes\": 0, \"triggers\": [\"weekend\", \"silence\"]}, {\"date\": \"2026-12-11\", \"intensity\": 5, \"contact_minutes\": 45, \"triggers\": [\"work\"]}, {\"date\": \"2026-12-12\", \"intensity\": 4, \"contact_minutes\": 60, \"triggers\": [\"evening\"]}, {\"date\": \"2026-12-13\", \"intensity\": 6, \"contact_minutes\": 20, \"triggers\": [\"silence\"]}, {\"date\": \"2026-12-14\", \"intensity\": 3, \"contact_minutes\": 75, \"triggers\": [\"walk\"]}, {\"date\": \"2026-12-15\", \"intensity\": 4, \"contact_minutes\": 40, \"triggers\": [\"evening\"]}, {\"date\": \"2026-12-16\", \"intensity\": 2, \"contact_minutes\": 90, \"triggers\": [\"walk\", \"call\"]}, {\"date\": \"2026-12-17\", \"intensity\": 3, \"contact_minutes\": 55, \"triggers\": [\"call\"]}]}";
loadDemo().then(apply);apply();
</script></body></html>
"#;
