import pathlib
pad = pathlib.Path('src/lib/pads/ps5.svg').read_text(encoding='utf-8')

A = '<svg viewBox="0 0 64 64"><rect width="64" height="64" rx="16" fill="url(#g)"/><path d="M46 24a16 16 0 1 0 1 14" fill="none" stroke="#fff" stroke-width="6" stroke-linecap="round"/><path d="M50 14v13H37z" fill="#fff"/><circle cx="32" cy="32" r="6" fill="#fff"/></svg>'
B = '<svg viewBox="0 0 64 64"><rect width="64" height="64" rx="16" fill="url(#g)"/><g fill="#fff"><rect x="12" y="34" width="10" height="18" rx="5" opacity=".55"/><rect x="27" y="23" width="10" height="29" rx="5" opacity=".78"/><rect x="42" y="12" width="10" height="40" rx="5"/></g></svg>'
C = '<svg viewBox="0 0 64 64"><rect width="64" height="64" rx="16" fill="url(#g)"/><g fill="#fff"><circle cx="32" cy="15" r="7"/><circle cx="15" cy="32" r="7"/><circle cx="32" cy="49" r="7"/></g><path d="M43 23l15 9-15 9z" fill="#fff"/></svg>'

html = r'''<!doctype html><html lang="tr"><meta charset="utf-8"><title>comacro - arayüz taslağı</title>
<style>
:root{--bg:#0b0d12;--card:#12151d;--line:#222735;--text:#eceef4;--muted:#8a91a5;--accent:#7c6cff;--accent2:#22d3ee;--rec:#ff4d5e;--pad-line:#cfd3e0;--pad-fill:#171b25;--on-accent:#fff;--warn:#f59e0b}
*{box-sizing:border-box;margin:0}
body{background:#05060a;color:var(--text);font:14px/1.45 "Segoe UI Variable","Segoe UI",system-ui,sans-serif;padding:20px;display:flex;flex-direction:column;align-items:center;gap:20px}
button{font:inherit;color:inherit;background:none;border:0;cursor:pointer}
.win{width:1280px;height:800px;background:var(--bg);border:1px solid var(--line);border-radius:12px;overflow:hidden;display:flex;flex-direction:column}
.bar{height:52px;display:flex;align-items:center;padding-left:18px;border-bottom:1px solid var(--line)}
.brand{display:flex;align-items:center;gap:10px;font-weight:700;font-size:18px;letter-spacing:-.02em;width:260px}
.brand svg{width:28px;height:28px}
nav{display:flex;gap:4px;background:var(--card);padding:4px;border-radius:10px;margin:0 auto}
nav button{padding:4px 22px;border-radius:7px;color:var(--muted)}
nav button.on{background:#232838;color:var(--text)}
.wc{display:flex;height:100%;width:260px;justify-content:flex-end}
.wc button{width:48px;height:100%;color:var(--muted)}
.wc button:hover{background:#1c2030;color:var(--text)}
.wc button:last-child:hover{background:#c42b1c;color:#fff}
.body{flex:1;display:grid;grid-template-columns:264px 1fr;grid-template-rows:minmax(0,1fr);min-height:0}
aside{border-right:1px solid var(--line);padding:20px 16px;display:flex;flex-direction:column;gap:6px}
h2{font-size:11px;letter-spacing:.12em;text-transform:uppercase;color:var(--muted);font-weight:600}
aside h2{margin:0 8px 10px}
.m{padding:10px 12px;border-radius:10px;display:flex;justify-content:space-between;align-items:center}
.m small{color:var(--muted)}
.m.on{background:color-mix(in srgb,var(--accent) 18%,transparent)}
.ghost{margin-top:auto;border:1px dashed var(--line);border-radius:10px;padding:10px;color:var(--muted)}
main{min-height:0;display:flex;flex-direction:column;padding:20px 28px;gap:16px;min-width:0}
.top{display:flex;justify-content:space-between;align-items:center}
.chip{background:var(--card);border:1px solid var(--line);border-radius:999px;padding:6px 14px;display:flex;gap:8px;align-items:center}
.dot{width:8px;height:8px;border-radius:50%;background:#34d399}
.stage{flex:1;min-height:0;position:relative;background:radial-gradient(closest-side,color-mix(in srgb,var(--accent) 13%,transparent),transparent)}
.stage>svg{position:absolute;inset:0;width:100%;height:100%}
.stage .area{fill:var(--pad-fill)}.stage .line,.stage [stroke]{stroke:var(--pad-line)}.stage .ink{fill:var(--pad-line)}
.stage .part .area{fill:color-mix(in srgb,var(--accent) var(--level,0%),var(--pad-fill))}
.stage .overlay .area{fill:color-mix(in srgb,var(--accent) var(--level,0%),transparent)}
.stage .part>.ink:only-child{fill:color-mix(in srgb,var(--accent) var(--level,0%),var(--pad-line))}
.stage .on .glyph{fill:#fff;stroke:#fff}
.history{background:var(--card);border:1px solid var(--line);border-radius:14px;padding:14px 16px}
.hh{display:flex;justify-content:space-between;align-items:center;margin-bottom:10px}
.feed{display:flex;gap:6px;height:24px;overflow:hidden;justify-content:flex-end}
.key{min-width:30px;height:24px;border-radius:7px;background:#232838;display:grid;place-items:center;font-size:12px;font-weight:700;padding:0 7px;flex:none}
.lane{display:grid;grid-template-columns:34px 1fr;align-items:center;height:17px;font-size:11px;color:var(--muted)}
.track{position:relative;height:11px;border-radius:4px;background:#0e1118;overflow:hidden}
.track i{position:absolute;top:0;bottom:0;border-radius:3px}
.controls{display:flex;align-items:center;gap:12px}
.rec{background:var(--rec);color:#fff;font-weight:700;padding:13px 30px;border-radius:999px;min-width:220px}
.play{background:var(--card);border:1px solid var(--line);padding:12px 28px;border-radius:999px;font-weight:600}
.opts{margin-left:auto;display:flex;gap:10px;color:var(--muted)}
.logos{width:1280px;display:grid;grid-template-columns:repeat(3,1fr);gap:16px}
.logos button{background:var(--card);border:2px solid var(--line);border-radius:16px;padding:22px;display:flex;align-items:center;gap:18px;text-align:left}
.logos button.on{border-color:var(--accent)}
.logos svg{width:72px;height:72px;flex:none}
.logos b{font-size:28px;letter-spacing:-.02em;display:block}
.logos span{color:var(--muted)}
</style>
<svg width="0" height="0" style="position:absolute"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#8b5cf6"/><stop offset="1" stop-color="#4f46e5"/></linearGradient></defs></svg>
<div class="logos">
<button class="on" data-l="A">__A__<div><b>comacro</b><span>A · Döngü: kaydet ve tekrarla</span></div></button>
<button data-l="B">__B__<div><b>comacro</b><span>B · Ritim: girdi zaman çizgisi</span></div></button>
<button data-l="C">__C__<div><b>comacro</b><span>C · Tuşlar: dizi oynatma</span></div></button>
</div>
<div class="win">
<div class="bar"><div class="brand"><span id="mark">__A__</span>comacro</div>
<nav><button class="on">Stüdyo</button><button>Drift</button><button>Ayarlar</button></nav>
<div class="wc"><button>&#8212;</button><button>&#9633;</button><button>&#10005;</button></div></div>
<div class="body">
<aside><h2>Makrolar</h2>
<div class="m on"><span>Kombo saldırı</span><small>4.2 sn</small></div>
<div class="m"><span>Hızlı yeniden doldur</span><small>1.8 sn</small></div>
<div class="m"><span>Balık tutma döngüsü</span><small>12.6 sn</small></div>
<button class="ghost">+ İçe aktar</button></aside>
<main>
<div class="top"><div class="chip"><span class="dot"></span>DualSense Wireless Controller</div><div class="chip" id="status">Hazır</div></div>
<div class="stage">__PAD__</div>
<div class="history"><div class="hh"><h2>Girdi geçmişi</h2><div class="feed" id="feed"></div></div><div id="lanes"></div></div>
<div class="controls"><button class="rec" id="rec"></button><button class="play">&#9654; Oynat <small style="color:var(--muted)">F9</small></button>
<div class="opts"><div class="chip">Tekrar: sonsuz</div><div class="chip">Hız: 1×</div></div></div>
</main></div></div>
<script>
const rows=[["✕","btn-a","#60a5fa"],["○","btn-b","#f87171"],["□","btn-x","#f0abfc"],["△","btn-y","#34d399"],["L1","btn-lb","#a78bfa"],["R2","trg-r","#fbbf24"]];
const lanes=document.getElementById('lanes'),feed=document.getElementById('feed'),rec=document.getElementById('rec');
const tracks=rows.map(([n])=>{const d=document.createElement('div');d.className='lane';d.innerHTML=`<span>${n}</span><div class="track"></div>`;lanes.append(d);return d.lastChild});
let segs=[],t=0,on=true,open={};
function frame(){
  if(on){t++;
    rows.forEach(([n,id,c],i)=>{
      if(!open[i]&&Math.random()<.018){open[i]={i,s:t,len:8+Math.random()*30};segs.push(open[i]);
        const k=document.createElement('div');k.className='key';k.textContent=n;k.style.color=c;feed.append(k);if(feed.children.length>14)feed.firstChild.remove()}
      const a=open[i];if(a){a.e=t;if(t-a.s>a.len)delete open[i]}
      const el=document.getElementById(id);if(el){el.style.setProperty('--level',open[i]?'100%':'0%');el.classList.toggle('on',!!open[i])}
    });
    const W=420,from=Math.max(0,t-W);
    tracks.forEach((tr,i)=>tr.innerHTML=segs.filter(s=>s.i===i&&s.e>from).map(s=>`<i style="left:${Math.max(0,s.s-from)/W*100}%;width:${(s.e-Math.max(s.s,from))/W*100}%;background:${rows[i][2]}"></i>`).join(''));
  }
  rec.innerHTML=on?`&#9632; Kaydı bitir · ${(t/60).toFixed(1)} sn`:'&#9679; Kayda başla · F8';
  document.getElementById('status').textContent=on?'● Kaydediliyor':'Hazır';
  requestAnimationFrame(frame)}
for(let k=0;k<330;k++){frame.pre=1}
rec.onclick=()=>{on=!on;if(on){t=0;segs=[];open={};feed.innerHTML=''}};
document.querySelectorAll('.logos button').forEach(b=>b.onclick=()=>{document.querySelectorAll('.logos button').forEach(x=>x.classList.toggle('on',x===b));document.getElementById('mark').innerHTML=b.querySelector('svg').outerHTML});
frame();
</script></html>'''
html = html.replace('for(let k=0;k<330;k++){frame.pre=1}\n','')
for key, val in (('__A__', A), ('__B__', B), ('__C__', C), ('__PAD__', pad)):
    html = html.replace(key, val)
pathlib.Path('.superpowers/mockups/arayuz-taslak.html').write_text(html, encoding='utf-8')
