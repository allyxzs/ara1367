//! Trilingual page for ARA 1367 (EN default, PT, ES): a clickable poster
//! wall ("arquivo de cartazes") in flag green, dark premium glass/neon.
pub const PAGE: &str = r#"<!doctype html>
<html lang="en"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1">
<title>ARA 1367 — Popular Festivals Archive</title>
<style>
*{box-sizing:border-box}body{margin:0;font-family:system-ui,sans-serif;background:radial-gradient(900px 520px at 8% -12%,#14532d,transparent),radial-gradient(820px 520px at 112% 112%,#052e16,transparent),radial-gradient(500px 300px at 85% -5%,rgba(250,204,21,.16),transparent),#04150c;color:#ecfdf5}
.wrap{max-width:1180px;margin:auto;padding:22px}header{display:flex;flex-wrap:wrap;gap:14px;align-items:center;justify-content:space-between}
.pill{display:inline-flex;gap:6px;background:rgba(255,255,255,.07);border:1px solid rgba(134,239,172,.28);border-radius:999px;padding:6px;backdrop-filter:blur(12px)}
.pill button{border:0;border-radius:999px;padding:8px 16px;background:transparent;color:#bbf7d0;font-weight:700;cursor:pointer}
.pill button.on{background:linear-gradient(90deg,#16a34a,#22c55e);color:#04150c;box-shadow:0 0 18px rgba(34,197,94,.55)}
h1{font-size:clamp(30px,5vw,54px);margin:18px 0 4px;letter-spacing:-.5px}.sub{color:#a7d7b8;max-width:760px;line-height:1.55}
.flag{display:inline-block;width:54px;height:8px;border-radius:99px;background:linear-gradient(90deg,#22c55e 0 62%,#facc15 62% 84%,#2563eb 84%);vertical-align:middle;margin-right:12px;box-shadow:0 0 14px rgba(34,197,94,.6)}
.stats{display:grid;grid-template-columns:repeat(auto-fit,minmax(160px,1fr));gap:14px;margin-top:18px}
.stat{background:rgba(255,255,255,.06);border:1px solid rgba(134,239,172,.22);border-radius:24px;padding:18px;backdrop-filter:blur(14px)}
.stat b{font-size:42px;display:block;color:#4ade80;text-shadow:0 0 18px rgba(74,222,128,.45)}
.stat span{color:#a7d7b8;font-size:13px;text-transform:uppercase;letter-spacing:.08em}
.card{background:rgba(255,255,255,.055);border:1px solid rgba(134,239,172,.2);border-radius:28px;padding:22px;backdrop-filter:blur(14px);margin-top:18px}
.wall{display:grid;grid-template-columns:repeat(auto-fit,minmax(240px,1fr));gap:20px;padding:8px 2px}
.poster{position:relative;border-radius:10px 10px 18px 18px;padding:20px 18px 16px;cursor:pointer;background:linear-gradient(165deg,rgba(34,197,94,.24),rgba(255,255,255,.05) 55%);border:1px solid rgba(134,239,172,.4);transition:transform .18s,box-shadow .18s;min-height:212px}
.poster:nth-child(3n+1){transform:rotate(-1.4deg)}.poster:nth-child(3n+2){transform:rotate(1.1deg) translateY(6px)}.poster:nth-child(3n){transform:rotate(-.6deg)}
.poster:hover{transform:rotate(0) translateY(-4px);box-shadow:0 14px 34px rgba(0,0,0,.45),0 0 22px rgba(34,197,94,.35)}
.poster.sel{outline:2px solid #facc15;box-shadow:0 0 26px rgba(250,204,21,.35)}
.poster::before{content:"";position:absolute;top:-9px;left:50%;width:16px;height:16px;margin-left:-8px;border-radius:50%;background:radial-gradient(circle at 35% 30%,#fef9c3,#eab308);box-shadow:0 2px 6px rgba(0,0,0,.6)}
.poster .stripe{height:10px;border-radius:99px;background:linear-gradient(90deg,#22c55e,#facc15,#2563eb);margin-bottom:12px}
.poster h3{margin:0 0 6px;font-size:21px;line-height:1.2}
.poster .where{color:#a7d7b8;font-size:14px}
.monthbadge{display:inline-block;background:#facc15;color:#14532d;font-weight:800;border-radius:999px;padding:3px 12px;font-size:13px;margin:10px 0}
.bar{height:12px;border-radius:99px;background:rgba(255,255,255,.14);overflow:hidden;margin-top:8px}
.bar i{display:block;height:100%;background:linear-gradient(90deg,#16a34a,#4ade80)}
.riskpill{display:inline-block;border-radius:999px;padding:4px 12px;font-weight:800;font-size:13px;margin-top:12px}
.riskpill.low{background:rgba(34,197,94,.22);color:#86efac}.riskpill.moderate{background:rgba(250,204,21,.2);color:#fde047}
.riskpill.high{background:rgba(249,115,22,.22);color:#fdba74}.riskpill.critical{background:rgba(239,68,68,.24);color:#fca5a5}
.grid2{display:grid;grid-template-columns:repeat(auto-fit,minmax(280px,1fr));gap:18px}
.kv{display:flex;flex-wrap:wrap;gap:8px;justify-content:space-between;padding:10px 0;border-bottom:1px dashed rgba(134,239,172,.2)}
.chip{display:inline-block;background:rgba(250,204,21,.16);color:#fde047;border:1px solid rgba(250,204,21,.4);border-radius:999px;padding:4px 12px;margin:4px 4px 0 0;font-size:13px;font-weight:700}
.row{display:flex;flex-wrap:wrap;gap:10px;justify-content:space-between;padding:12px 16px;border-radius:16px;background:rgba(255,255,255,.05);margin-top:10px}
textarea{width:100%;min-height:130px;border-radius:16px;border:1px solid rgba(134,239,172,.3);background:#03120a;color:#ecfdf5;padding:14px;font-family:monospace}
.btn{border:0;border-radius:999px;padding:12px 24px;font-weight:800;background:linear-gradient(90deg,#16a34a,#22c55e);color:#04150c;cursor:pointer;margin-top:12px;box-shadow:0 0 18px rgba(34,197,94,.45)}
.note{color:#93c5a5;font-size:14px;line-height:1.55;margin-top:14px}
</style></head><body><div class="wrap">
<header><div class="pill"><strong style="padding:8px 10px">ARA 1367</strong></div>
<nav class="pill"><button data-lang="en">EN</button><button data-lang="pt">PT</button><button data-lang="es">ES</button></nav></header>
<h1><span class="flag"></span><span data-i18n="title"></span></h1><p class="sub" data-i18n="subtitle"></p>
<p class="note" data-i18n="fictional"></p>
<section class="stats" id="stats"></section>
<section class="card"><h2 data-i18n="wall"></h2><p class="note" data-i18n="wallhint"></p><div class="wall" id="wall"></div></section>
<div class="grid2">
<section class="card"><h2 data-i18n="detail"></h2><div id="detail"></div></section>
<section class="card"><h2 data-i18n="categories"></h2><div id="cats"></div>
<h2 data-i18n="duplicates"></h2><div id="dups"></div></section>
</div>
<section class="card"><h2 data-i18n="try"></h2><p class="note" data-i18n="tryhint"></p>
<textarea id="input"></textarea><br><button class="btn" id="run" data-i18n="analyze"></button><p id="msg" class="note"></p></section>
<p class="note" data-i18n="limits"></p></div>
<script>
const I18N={
en:{title:"Popular Festivals Archive",subtitle:"A poster-wall archive for popular festivals: records and metadata preserved locally, with completeness, preservation risk, missing fields and duplicate detection.",fictional:"Demo data is fictional: invented generic names and places, fixed date 2026-12-17. It asserts nothing about any real festival.",stats_records:"records",stats_completeness:"mean completeness",stats_risk:"mean preservation risk",stats_high:"high / critical risk",stats_dup:"duplicate groups",wall:"Poster wall",wallhint:"Each poster is one archive record, ordered by preservation risk. Click a poster to inspect its metadata.",detail:"Record detail",completeness:"metadata completeness",risk:"preservation risk",place:"Place",month:"Month",category:"Category",first:"First recorded",media:"Media items",sources:"Sources",consent:"Consent flag",yes:"yes",no:"no / pending",missing:"Missing fields",none_missing:"Nothing missing — complete record.",categories:"Mean by category",duplicates:"Possible duplicates (name + place)",no_duplicates:"No duplicates found.",try:"Archive your records",tryhint:"Paste JSON like the example (records with name, place, month, category, first_recorded, media, sources, description, consent) and analyze locally.",analyze:"Analyze archive",limits:"Honest limits: a local organizer of metadata you supply. It is not an official collection and does not verify authenticity, dates or real consent — flags are reported exactly as supplied.",low:"low",moderate:"moderate",high:"high",critical:"critical",f_name:"name",f_place:"place",f_month:"month",f_category:"category",f_first_recorded:"first recorded",f_media:"media",f_sources:"sources",f_description:"description",f_consent:"consent",ok:"Archive updated.",err:"Invalid JSON or record values."},
pt:{title:"Arquivo de Festas Populares",subtitle:"Um arquivo de cartazes das festas populares: registros e metadados preservados localmente, com completude, risco de preservação, campos faltantes e detecção de duplicados.",fictional:"Os dados da demo são fictícios: nomes e lugares genéricos inventados, data fixa 2026-12-17. Nada afirmam sobre nenhuma festa real.",stats_records:"registros",stats_completeness:"completude média",stats_risk:"risco médio de preservação",stats_high:"risco alto / crítico",stats_dup:"grupos duplicados",wall:"Parede de cartazes",wallhint:"Cada cartaz é um registro do arquivo, ordenado por risco de preservação. Clique num cartaz para inspecionar os metadados.",detail:"Detalhe do registro",completeness:"completude dos metadados",risk:"risco de preservação",place:"Local",month:"Mês",category:"Categoria",first:"Primeiro registro",media:"Itens de mídia",sources:"Fontes",consent:"Consentimento",yes:"sim",no:"não / pendente",missing:"Campos faltantes",none_missing:"Nada faltando — registro completo.",categories:"Média por categoria",duplicates:"Possíveis duplicados (nome + local)",no_duplicates:"Nenhum duplicado encontrado.",try:"Arquive seus registros",tryhint:"Cole JSON como o exemplo (registros com name, place, month, category, first_recorded, media, sources, description, consent) e analise localmente.",analyze:"Analisar arquivo",limits:"Limites honestos: organizador local de metadados que você fornece. Não é um acervo oficial e não verifica autenticidade, datas nem consentimento real — as marcas são relatadas exatamente como fornecidas.",low:"baixo",moderate:"moderado",high:"alto",critical:"crítico",f_name:"nome",f_place:"local",f_month:"mês",f_category:"categoria",f_first_recorded:"primeiro registro",f_media:"mídia",f_sources:"fontes",f_description:"descrição",f_consent:"consentimento",ok:"Arquivo atualizado.",err:"JSON ou valores de registro inválidos."},
es:{title:"Archivo de Fiestas Populares",subtitle:"Un archivo de carteles de las fiestas populares: registros y metadatos preservados localmente, con completitud, riesgo de preservación, campos faltantes y detección de duplicados.",fictional:"Los datos de la demo son ficticios: nombres y lugares genéricos inventados, fecha fija 2026-12-17. No afirman nada sobre ninguna fiesta real.",stats_records:"registros",stats_completeness:"completitud media",stats_risk:"riesgo medio de preservación",stats_high:"riesgo alto / crítico",stats_dup:"grupos duplicados",wall:"Pared de carteles",wallhint:"Cada cartel es un registro del archivo, ordenado por riesgo de preservación. Haz clic en un cartel para inspeccionar sus metadatos.",detail:"Detalle del registro",completeness:"completitud de metadatos",risk:"riesgo de preservación",place:"Lugar",month:"Mes",category:"Categoría",first:"Primer registro",media:"Elementos multimedia",sources:"Fuentes",consent:"Consentimiento",yes:"sí",no:"no / pendiente",missing:"Campos faltantes",none_missing:"No falta nada: registro completo.",categories:"Media por categoría",duplicates:"Posibles duplicados (nombre + lugar)",no_duplicates:"No se encontraron duplicados.",try:"Archiva tus registros",tryhint:"Pega JSON como el ejemplo (registros con name, place, month, category, first_recorded, media, sources, description, consent) y analiza localmente.",analyze:"Analizar archivo",limits:"Límites honestos: organizador local de metadatos que aportas. No es una colección oficial y no verifica autenticidad, fechas ni consentimiento real: las marcas se informan exactamente como se aportaron.",low:"bajo",moderate:"moderado",high:"alto",critical:"crítico",f_name:"nombre",f_place:"lugar",f_month:"mes",f_category:"categoría",f_first_recorded:"primer registro",f_media:"multimedia",f_sources:"fuentes",f_description:"descripción",f_consent:"consentimiento",ok:"Archivo actualizado.",err:"JSON o valores de registro no válidos."}};
let lang=localStorage.getItem("ara1367-lang")||"en"; if(!I18N[lang])lang="en";
let data=null,sel=0;
function esc(s){return String(s).replace(/&/g,"&amp;").replace(/</g,"&lt;").replace(/>/g,"&gt;").replace(/"/g,"&quot;");}
function apply(){document.documentElement.lang=lang==="pt"?"pt-BR":lang;
 document.querySelectorAll("[data-i18n]").forEach(e=>e.textContent=I18N[lang][e.dataset.i18n]);
 document.querySelectorAll("[data-lang]").forEach(b=>b.classList.toggle("on",b.dataset.lang===lang));
 if(data)render();}
function render(){const t=I18N[lang];
 document.getElementById("stats").innerHTML=
  [[data.count,t.stats_records],[data.mean_completeness.toFixed(1)+"%",t.stats_completeness],
   [data.mean_risk.toFixed(1),t.stats_risk],[data.high_risk,t.stats_high],[data.duplicate_groups,t.stats_dup]]
  .map(x=>'<div class="stat"><b>'+x[0]+'</b><span>'+x[1]+'</span></div>').join("");
 document.getElementById("wall").innerHTML=data.ranking.map((r,i)=>
  '<article class="poster'+(i===sel?" sel":"")+'" data-i="'+i+'"><div class="stripe"></div><h3>'+esc(r.name)+'</h3>'+
  '<div class="where">'+esc(r.place||"—")+' · '+esc(r.category||"—")+'</div>'+
  '<span class="monthbadge">'+t.month+" "+(r.month||"—")+'</span>'+
  '<div>'+t.completeness+" "+r.completeness.toFixed(1)+'%</div><div class="bar"><i style="width:'+r.completeness+'%"></i></div>'+
  '<span class="riskpill '+r.level+'">'+t.risk+" "+r.risk+" · "+t[r.level]+'</span></article>').join("");
 document.querySelectorAll("[data-i]").forEach(e=>e.onclick=()=>{sel=+e.dataset.i;render();});
 const r=data.ranking[sel];
 const kv=[[t.place,r.place||"—"],[t.month,r.month||"—"],[t.category,r.category||"—"],
  [t.first,r.first_recorded||"—"],[t.media,r.media],[t.sources,r.sources],
  [t.consent,r.consent?t.yes:t.no],[t.completeness,r.completeness.toFixed(1)+"%"],
  [t.risk,r.risk+" · "+t[r.level]]];
 document.getElementById("detail").innerHTML="<h3>"+esc(r.name)+"</h3>"+
  (r.description?"<p class=\"note\">"+esc(r.description)+"</p>":"")+
  kv.map(x=>'<div class="kv"><span>'+x[0]+'</span><strong>'+esc(x[1])+'</strong></div>').join("")+
  "<h4>"+t.missing+"</h4>"+(r.missing.length?r.missing.map(m=>'<span class="chip">'+t["f_"+m]+'</span>').join(""):"<p class=\"note\">"+t.none_missing+"</p>");
 document.getElementById("cats").innerHTML=data.categories.map(c=>
  '<div class="row"><strong>'+esc(c.category)+'</strong><span>'+c.count+" · "+c.mean_completeness.toFixed(1)+"% · "+t.risk+" "+c.mean_risk.toFixed(1)+"</span></div>").join("");
 document.getElementById("dups").innerHTML=data.duplicates.length?data.duplicates.map(d=>
  '<div class="row"><strong>'+esc(d.key)+'</strong><span>×'+d.count+"</span></div>").join("")
  :'<p class="note">'+t.no_duplicates+"</p>";}
document.querySelectorAll("[data-lang]").forEach(b=>b.onclick=()=>{lang=b.dataset.lang;localStorage.setItem("ara1367-lang",lang);apply();});
document.getElementById("run").onclick=async()=>{try{const r=await fetch("/api/archive",{method:"POST",headers:{"Content-Type":"application/json"},body:document.getElementById("input").value});
 if(!r.ok)throw 0; data=await r.json(); sel=0; render(); document.getElementById("msg").textContent=I18N[lang].ok;}
 catch(e){document.getElementById("msg").textContent=I18N[lang].err;}};
fetch("/api/demo").then(r=>r.json()).then(d=>{data=d;apply();});
document.getElementById("input").value=JSON.stringify({records:[{name:"Festa Inventada da Colheita Verde",place:"Vila Exemplo",month:6,category:"harvest",first_recorded:1987,media:24,sources:4,description:"Fictional harvest celebration invented for this demo archive.",consent:true}]},null,2);
apply();
</script></body></html>
"#;
