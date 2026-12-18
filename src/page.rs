pub const PAGE: &str = r##"<!DOCTYPE html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1699 · Central Science Hub</title>
<style>
*{box-sizing:border-box} body{margin:0;font-family:system-ui,Segoe UI,Roboto,sans-serif;background:#070b14;color:#e5eefc}
:root{--accent:#f472b6} header,.wrap{max-width:1180px;margin:auto;padding:20px}
.hero{position:relative;overflow:hidden;border:1px solid #ffffff2a;border-radius:28px;padding:34px;backdrop-filter:blur(14px);box-shadow:0 24px 70px #0009}
h1{font-size:clamp(30px,6vw,58px);margin:.1em 0} .sub{font-size:clamp(16px,2.4vw,22px);color:#cbd5e1;max-width:760px}
.pill{display:inline-block;padding:7px 14px;border:1px solid var(--accent);border-radius:999px;color:var(--accent);font-weight:700}
.langs{display:flex;gap:8px;flex-wrap:wrap;margin:16px 0} button,select,input{font:inherit}
button,.langs button{background:#ffffff14;color:#fff;border:1px solid #ffffff33;border-radius:999px;padding:10px 18px;cursor:pointer}
button.primary{background:var(--accent);color:#111827;font-weight:800;border:0} button[aria-pressed=true]{background:var(--accent);color:#111827;font-weight:800}
.grid{display:grid;grid-template-columns:repeat(auto-fit,minmax(180px,1fr));gap:16px;margin:18px 0}
.metric,.card,.panel{background:#ffffff10;border:1px solid #ffffff24;border-radius:22px;padding:20px;backdrop-filter:blur(12px)}
.metric b{font-size:44px;display:block;color:var(--accent)} .cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(250px,1fr));gap:16px}
.card h3{margin:.2em 0} .card a{color:var(--accent);font-weight:700} textarea{width:100%;min-height:150px;background:#020617;color:#e2e8f0;border:1px solid #ffffff33;border-radius:16px;padding:14px}
.controls{display:flex;gap:12px;flex-wrap:wrap;align-items:center;margin:16px 0} .controls input,.controls select{flex:1 1 200px;padding:12px;border-radius:999px;border:1px solid #ffffff33;background:#0f172a;color:#fff}
small,.muted{color:#94a3b8} @media(max-width:640px){header,.wrap{padding:12px}.hero{padding:22px}}
.hero{background:linear-gradient(#83184366 0 58%,#500724 58% 62%,#111827 62%)} .cards{grid-template-columns:repeat(auto-fill,minmax(230px,1fr))}
</style></head><body>
<header><section class="hero">
<span class="pill" data-i18n="hero"></span><h1 data-i18n="title"></h1><p class="sub" data-i18n="subtitle"></p>
<div class="langs" role="group" aria-label="Language"><span data-i18n="language"></span>
<button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></div>
<p class="muted" data-i18n="privacy"></p></section></header>
<main class="wrap">
<section class="grid"><div class="metric"><span data-i18n="total"></span><b id="m-total">–</b></div>
<div class="metric"><span data-i18n="average"></span><b id="m-avg">–</b></div>
<div class="metric"><span data-i18n="top"></span><b id="m-top" style="font-size:26px">–</b></div></section>
<div class="controls"><input id="q" type="search"><label><span data-i18n="filter"></span>
<select id="filter"><option value="" data-i18n="all"></option></select></label></div>
<section id="cards" class="cards"></section><p id="empty" class="muted" hidden data-i18n="empty"></p>
<section class="panel" style="margin-top:20px"><h2 data-i18n="input"></h2>
<textarea id="input" aria-label="JSON"></textarea>
<div class="controls"><button class="primary" id="run" data-i18n="run"></button><button id="demo" data-i18n="demo"></button></div>
<h2 data-i18n="result"></h2><pre id="result" style="white-space:pre-wrap"></pre>
<p class="muted" data-i18n="limit"></p></section></main>
<script>
const I18N={"en": {"title": "ARA 1699 · Central Science Hub", "subtitle": "Every 16xx science agent on one laboratory bench — search, filter, open.", "hero": "Laboratory hub bench", "demo": "Load demo", "run": "Run analysis", "input": "Your JSON input", "result": "Result", "total": "Records", "average": "Average score", "top": "Top record", "search": "Search cards…", "filter": "Filter", "all": "All", "privacy": "Local & private — runs only on 127.0.0.1, no cloud, no telemetry.", "language": "Language", "score": "Score", "category": "Category", "detail": "Detail", "open": "Open repository", "port": "Port", "empty": "No records match.", "limit": "The hub catalogs names and links only; each agent runs locally on its own port."}, "pt": {"title": "ARA 1699 · Central de Ciência", "subtitle": "Todos os agents de ciência 16xx numa bancada só — busque, filtre, abra.", "hero": "Bancada central do laboratório", "demo": "Carregar demo", "run": "Executar análise", "input": "Seu JSON de entrada", "result": "Resultado", "total": "Registros", "average": "Pontuação média", "top": "Registro destaque", "search": "Buscar cartões…", "filter": "Filtrar", "all": "Todos", "privacy": "Local e privado — roda só em 127.0.0.1, sem nuvem, sem telemetria.", "language": "Idioma", "score": "Pontuação", "category": "Categoria", "detail": "Detalhe", "open": "Abrir repositório", "port": "Porta", "empty": "Nenhum registro corresponde.", "limit": "A central cataloga nomes e links apenas; cada agent roda localmente na sua porta."}, "es": {"title": "ARA 1699 · Central de Ciencia", "subtitle": "Todos los agentes de ciencia 16xx en una mesa — busca, filtra, abre.", "hero": "Mesa central del laboratorio", "demo": "Cargar demo", "run": "Ejecutar análisis", "input": "Tu JSON de entrada", "result": "Resultado", "total": "Registros", "average": "Puntuación media", "top": "Registro destacado", "search": "Buscar tarjetas…", "filter": "Filtrar", "all": "Todos", "privacy": "Local y privado — corre solo en 127.0.0.1, sin nube, sin telemetría.", "language": "Idioma", "score": "Puntuación", "category": "Categoría", "detail": "Detalle", "open": "Abrir repositorio", "port": "Puerto", "empty": "Ningún registro coincide.", "limit": "La central cataloga nombres y enlaces; cada agente corre localmente en su puerto."}};
const EXAMPLE={"query": "lab", "lang": ""};
let lang=localStorage.getItem('ara1699-lang')||'en'; if(!I18N[lang])lang='en';
let data=null;
const $=id=>document.getElementById(id);
function t(k){return I18N[lang][k]||k}
function applyLang(){document.documentElement.lang=lang==='pt'?'pt-BR':lang;
 document.querySelectorAll('[data-i18n]').forEach(e=>e.textContent=t(e.dataset.i18n));
 document.querySelectorAll('[data-lang]').forEach(b=>b.setAttribute('aria-pressed',b.dataset.lang===lang));
 $('q').placeholder=t('search'); render();}
function esc(s){return String(s??'').replace(/[&<>"']/g,c=>({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]))}
function render(){if(!data)return; $('m-total').textContent=data.total; $('m-avg').textContent=data.average_score;
 $('m-top').textContent=data.top||'–'; $('result').textContent=JSON.stringify(data,null,2);
 const q=$('q').value.toLowerCase(), f=$('filter').value;
 const items=(data.items||[]).filter(x=>(!f||x.category===f)&&JSON.stringify(x).toLowerCase().includes(q));
 $('empty').hidden=items.length>0;
 $('cards').innerHTML=items.map(x=>`<article class="card"><small>${esc(x.category)}</small><h3>${esc(x.name)}</h3>
 <p>${esc(x.detail)}</p><p><b>${t('score')}:</b> ${esc(x.score)}${x.port?` · <b>${t('port')}:</b> ${esc(x.port)}`:''}</p>
 ${x.url?`<a href="${esc(x.url)}" target="_blank" rel="noopener">${t('open')}</a>`:''}</article>`).join('');}
function setData(d){data=d; const cats=[...new Set((d.items||[]).map(x=>x.category))].sort();
 $('filter').innerHTML=`<option value="">${t('all')}</option>`+cats.map(c=>`<option>${esc(c)}</option>`).join(''); render();}
async function loadDemo(){const r=await fetch('/api/demo'); setData(await r.json());}
$('demo').onclick=loadDemo;
$('run').onclick=async()=>{try{const body=JSON.parse($('input').value);
 const r=await fetch('/api/search',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify(body)});
 setData(await r.json());}catch(e){$('result').textContent=String(e)}};
$('q').oninput=render; $('filter').onchange=render;
document.querySelectorAll('[data-lang]').forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem('ara1699-lang',lang);applyLang();});
$('input').value=JSON.stringify(EXAMPLE,null,2); applyLang(); loadDemo();
</script></body></html>
"##;
