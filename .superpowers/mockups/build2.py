import pathlib, base64
pad = pathlib.Path('src/lib/pads/ps5.svg').read_text(encoding='utf-8')
F = pathlib.Path('node_modules/@fontsource-variable/geist/files')
def b64(n): return base64.b64encode((F / n).read_bytes()).decode()
faces = ''.join(f"@font-face{{font-family:Geist;font-weight:100 900;src:url(data:font/woff2;base64,{b64(n)}) format('woff2');unicode-range:{r}}}" for n, r in (
    ('geist-latin-wght-normal.woff2', 'U+0000-00FF,U+0131,U+2000-206F,U+20AC,U+2122'),
    ('geist-latin-ext-wght-normal.woff2', 'U+0100-02BA,U+1E00-1E9F')))

LOGO = '<svg viewBox="0 0 64 64"><rect width="64" height="64" rx="17" fill="url(#g)"/><path d="M45 25a15 15 0 1 0 1 12" fill="none" stroke="#fff" stroke-width="6" stroke-linecap="round"/><path d="M49 16v12H37z" fill="#fff" stroke="#fff" stroke-width="2" stroke-linejoin="round"/><circle cx="32" cy="32" r="5.5" fill="#fff"/></svg>'
def ic(d, extra=''): return f'<svg class="ic" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.7" stroke-linecap="round" stroke-linejoin="round" {extra}>{d}</svg>'
I = {
 '__MIN__': ic('<path d="M6 12h12"/>'), '__MAX__': ic('<rect x="6.5" y="6.5" width="11" height="11" rx="2"/>'), '__X__': ic('<path d="M7 7l10 10M17 7L7 17"/>'),
 '__PLUS__': ic('<path d="M12 5v14M5 12h14"/>'), '__PLAY__': '<svg class="ic" viewBox="0 0 24 24" fill="currentColor"><path d="M8 5.5v13l11-6.5z"/></svg>',
 '__MORE__': ic('<circle cx="5" cy="12" r="1"/><circle cx="12" cy="12" r="1"/><circle cx="19" cy="12" r="1"/>'),
 '__LOOP__': ic('<path d="M17 3l3 3-3 3"/><path d="M4 11V9a3 3 0 013-3h13M7 21l-3-3 3-3"/><path d="M20 13v2a3 3 0 01-3 3H4"/>'),
 '__SPEED__': ic('<path d="M5 18a9 9 0 1114 0"/><path d="M12 13l4-4"/>'),
}

html = r'''<!doctype html><html lang="tr"><meta charset="utf-8"><title>comacro - premium taslak</title>
<style>__FACES__
:root{--bg:#0a0a0c;--side:#0e0e11;--card:#121216;--raise:#19191f;--line:rgba(255,255,255,.07);--line2:rgba(255,255,255,.12);--text:#f4f4f6;--soft:#b4b4be;--muted:#73737f;--accent:#8b7cff;--rec:#ff5a67;--pad-line:#8f8f9c;--pad-fill:#141418}
*{box-sizing:border-box;margin:0;padding:0}
body{background:#000;color:var(--text);font:14px/1.5 Geist,sans-serif;letter-spacing:-.006em;-webkit-font-smoothing:antialiased;padding:16px;display:flex;justify-content:center}
button{font:inherit;color:inherit;letter-spacing:inherit;background:none;border:0;cursor:pointer}
.ic{width:17px;height:17px;flex:none}
.g{width:11px;height:11px;fill:none;stroke:currentColor;stroke-width:1.4;stroke-linejoin:round;display:block}
.win{width:1280px;height:800px;background:var(--bg);border:1px solid var(--line2);border-radius:14px;overflow:hidden;display:grid;grid-template-columns:268px 1fr;grid-template-rows:56px minmax(0,1fr)}
.brand{background:var(--side);border-right:1px solid var(--line);display:flex;align-items:center;gap:11px;padding:6px 22px 0;font-weight:600;font-size:17px;letter-spacing:-.035em}
.brand svg{width:28px;height:28px}
.bar{display:flex;align-items:center;justify-content:space-between;padding-left:32px}
nav{display:flex;gap:26px;height:100%}
nav button{color:var(--muted);font-weight:500;border-bottom:1.5px solid transparent;border-top:1.5px solid transparent}
nav button.on{color:var(--text);border-bottom-color:var(--text)}
.wc{display:flex;align-self:flex-start}
.wc button{width:46px;height:36px;display:grid;place-items:center;color:var(--muted)}
.wc button:hover{background:var(--raise);color:var(--text)}
.wc button:last-child:hover{background:#c42b1c;color:#fff}
aside{background:var(--side);border-right:1px solid var(--line);padding:22px 12px 16px;display:flex;flex-direction:column;gap:2px}
.lbl{color:var(--muted);font-size:12.5px;font-weight:500}
.sh{display:flex;justify-content:space-between;align-items:center;padding:0 10px 12px}
.sh button{color:var(--soft);display:grid;place-items:center}
.m{padding:11px 12px;border-radius:10px;border:1px solid transparent}
.m b{display:block;font-weight:500}
.m small{color:var(--muted);font-size:12px;font-variant-numeric:tabular-nums}
.m.on{background:var(--raise);border-color:var(--line)}
.dev{margin-top:auto;border-top:1px solid var(--line);padding:16px 10px 2px;display:flex;gap:11px;align-items:center}
.dot{width:7px;height:7px;border-radius:50%;background:#3ddc97;box-shadow:0 0 0 4px rgba(61,220,151,.12);flex:none}
.dev b{display:block;font-weight:500;font-size:13px}
.dev small{color:var(--muted);font-size:12px}
main{min-height:0;min-width:0;display:flex;flex-direction:column;padding:26px 32px 24px;gap:18px}
.head{display:flex;justify-content:space-between;align-items:flex-start}
h1{font-size:27px;font-weight:600;letter-spacing:-.035em;line-height:1.2}
.sub{color:var(--muted);margin-top:4px;font-size:13px}
.actions{display:flex;gap:10px;align-items:center}
.btn{height:40px;padding:0 18px;border-radius:10px;display:flex;align-items:center;gap:9px;font-weight:500;border:1px solid var(--line2);background:var(--card)}
.btn.primary{background:var(--text);color:#0a0a0c;border-color:var(--text)}
.btn kbd{font:500 11px Geist,sans-serif;color:var(--muted);border:1px solid var(--line2);border-radius:5px;padding:1px 6px}
.btn.icon{width:40px;padding:0;justify-content:center}
.recdot{width:9px;height:9px;border-radius:50%;background:var(--rec)}
.live .btn.rec{background:var(--rec);border-color:var(--rec);color:#fff}
.live .btn.rec .recdot{background:#fff;border-radius:2px}
.stage{flex:1;min-height:0;position:relative;background:radial-gradient(50% 58% at 50% 48%,rgba(139,124,255,.09),transparent)}
.stage>svg{position:absolute;inset:0;width:100%;height:100%}
.stage svg *{vector-effect:non-scaling-stroke}
.stage .area{fill:var(--pad-fill)}.stage .line,.stage [stroke]{stroke:var(--pad-line);stroke-width:1.25px}.stage .ink{fill:var(--pad-line)}
.stage .part .area{fill:color-mix(in srgb,var(--accent) var(--level,0%),var(--pad-fill))}
.stage .part>.ink:only-child{fill:color-mix(in srgb,var(--accent) var(--level,0%),var(--pad-line))}
.stage .on .glyph{fill:#fff;stroke:#fff}
.card{background:var(--card);border:1px solid var(--line);border-radius:14px}
.history{padding:14px 18px 12px}
.hh{display:flex;justify-content:space-between;align-items:center;margin-bottom:8px}
.feed{display:flex;gap:5px;height:24px;justify-content:flex-end;overflow:hidden}
.key{min-width:28px;height:24px;border-radius:6px;background:var(--raise);border:1px solid var(--line);display:grid;place-items:center;font-size:11.5px;font-weight:600;padding:0 6px;flex:none;color:var(--soft)}
.lane{display:grid;grid-template-columns:34px 1fr;align-items:center;height:18px;font-size:11.5px;font-weight:500;color:var(--muted)}
.track{position:relative;height:100%;border-top:1px solid var(--line)}
.track i{position:absolute;top:6px;height:6px;border-radius:3px;background:var(--accent)}
.foot{display:flex;gap:26px;color:var(--muted);font-size:13px}
.foot span{display:flex;gap:8px;align-items:center}
.foot b{color:var(--soft);font-weight:500}
</style>
<svg width="0" height="0" style="position:absolute"><defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1"><stop offset="0" stop-color="#a193ff"/><stop offset="1" stop-color="#5a46e0"/></linearGradient></defs></svg>
<div class="win live" id="win">
<div class="brand">__LOGO__comacro</div>
<div class="bar"><nav><button class="on">Stüdyo</button><button>Drift</button><button>Ayarlar</button></nav>
<div class="wc"><button aria-label="Küçült">__MIN__</button><button aria-label="Büyüt">__MAX__</button><button aria-label="Kapat">__X__</button></div></div>
<aside><div class="sh"><span class="lbl">Makrolar</span><button aria-label="İçe aktar">__PLUS__</button></div>
<div class="m on"><b>Kombo saldırı</b><small>4,2 sn · 18 girdi</small></div>
<div class="m"><b>Hızlı yeniden doldur</b><small>1,8 sn · 6 girdi</small></div>
<div class="m"><b>Balık tutma döngüsü</b><small>12,6 sn · 41 girdi</small></div>
<div class="dev"><span class="dot"></span><div><b>DualSense</b><small>Bağlı · Bluetooth</small></div></div></aside>
<main>
<div class="head"><div><h1>Kombo saldırı</h1><div class="sub" id="sub"></div></div>
<div class="actions"><button class="btn rec" id="rec"></button><button class="btn primary">__PLAY__Oynat <kbd>F9</kbd></button><button class="btn icon" aria-label="Diğer">__MORE__</button></div></div>
<div class="stage">__PAD__</div>
<div class="card history"><div class="hh"><span class="lbl">Girdi geçmişi</span><div class="feed" id="feed"></div></div><div id="lanes"></div></div>
<div class="foot"><span>__LOOP__Tekrar <b>Sonsuz</b></span><span>__SPEED__Hız <b>1×</b></span></div>
</main></div>
<script>
const rows=[['<svg class="g" viewBox="0 0 12 12"><path d="M2.5 2.5l7 7M9.5 2.5l-7 7"/></svg>',"btn-a"],['<svg class="g" viewBox="0 0 12 12"><circle cx="6" cy="6" r="4.2"/></svg>',"btn-b"],['<svg class="g" viewBox="0 0 12 12"><rect x="2.2" y="2.2" width="7.6" height="7.6"/></svg>',"btn-x"],['<svg class="g" viewBox="0 0 12 12"><path d="M6 1.8l4.6 8H1.4z"/></svg>',"btn-y"],["L1","btn-lb"],["R2","trg-r"]];
const lanes=document.getElementById('lanes'),feed=document.getElementById('feed'),rec=document.getElementById('rec'),win=document.getElementById('win'),sub=document.getElementById('sub');
const tracks=rows.map(([n])=>{const d=document.createElement('div');d.className='lane';d.innerHTML=`<span>${n}</span><div class="track"></div>`;lanes.append(d);return d.lastChild});
let segs=[],t=0,on=true,open={};
function step(){if(!on)return;t++;
  rows.forEach(([n,id],i)=>{
    if(!open[i]&&Math.random()<.016){open[i]={i,s:t,len:8+Math.random()*30};segs.push(open[i]);const k=document.createElement('div');k.className='key';k.innerHTML=n;feed.append(k);if(feed.children.length>14)feed.firstChild.remove()}
    const a=open[i];if(a){a.e=t;if(t-a.s>a.len)delete open[i]}
    const el=document.getElementById(id);if(el){el.style.setProperty('--level',open[i]?'100%':'0%');el.classList.toggle('on',!!open[i])}})}
function draw(){const W=420,from=Math.max(0,t-W);
  tracks.forEach((tr,i)=>tr.innerHTML=segs.filter(s=>s.i===i&&s.e>from).map(s=>`<i style="left:${Math.max(0,s.s-from)/W*100}%;width:${Math.max(.6,(s.e-Math.max(s.s,from))/W*100)}%"></i>`).join(''));
  const sec=(t/60).toFixed(1).replace('.',',');
  rec.innerHTML=on?`<span class="recdot"></span>Kaydı bitir`:`<span class="recdot"></span>Kayıt <kbd>F8</kbd>`;
  sub.textContent=on?`Kaydediliyor · ${sec} sn`:'4,2 sn · 18 girdi · bugün 22:14';win.classList.toggle('live',on)}
function frame(){step();draw();requestAnimationFrame(frame)}
rec.onclick=()=>{on=!on;if(on){t=0;segs=[];open={};feed.innerHTML=''}};
for(let k=0;k<260;k++)step();
frame();
</script></html>'''
html = html.replace('__FACES__', faces).replace('__LOGO__', LOGO).replace('__PAD__', pad)
for k, v in I.items(): html = html.replace(k, v)
pathlib.Path('.superpowers/mockups/premium-taslak.html').write_text(html, encoding='utf-8')
