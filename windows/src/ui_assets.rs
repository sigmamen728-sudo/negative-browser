//! Embedded UI templates, localization strings, and brand assets compiled directly into Rust.

pub const SHELL_HTML: &str = r####"<!doctype html><html lang=tr><meta charset=utf-8><meta http-equiv="Content-Security-Policy" content="default-src 'none'; base-uri 'none'; form-action 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src https: data:; worker-src blob:"><style>*{box-sizing:border-box}body{margin:0;color:#edeaf6;background:#101017;font:14px 'Segoe UI Variable','Segoe UI',sans-serif}button,input,select{font:inherit;color:inherit}button{border:0;background:none;border-radius:9px;cursor:pointer}button:hover{background:#393743}header,nav{display:flex;align-items:center;padding:0 12px;gap:6px}header{height:44px;background:#19181f}nav{height:52px;background:#24232c;border-bottom:1px solid #393842}nav button,#add{width:34px;height:34px;font-size:20px}#tabs{display:flex;gap:4px;overflow:auto;scrollbar-width:none}.tab{display:flex;align-items:center;gap:8px;height:32px;min-width:72px;max-width:188px;padding:0 10px;color:#b9b5c9;animation:enter .18s;transition:background .15s,opacity .12s;position:relative}.tab.active{background:#393742;color:white}.tab span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}.tab i{color:#b0a1fa;font-style:normal}.tab b{opacity:0;margin-left:auto}.tab:hover b,.tab:focus-visible b{opacity:1}.loading:after{content:'';position:absolute;bottom:0;width:25%;height:2px;background:#ae9eff;animation:load .8s infinite alternate}@keyframes load{from{left:10%}to{left:64%}}@keyframes enter{from{transform:translateY(6px);opacity:0}}.wake{animation:enter .3s}#add{display:inline-flex;align-items:center;justify-content:center;padding:0;transition:transform .22s cubic-bezier(.22,1.4,.36,1),background .18s,color .18s}#add:hover{transform:scale(1.12)}#add:active{transform:scale(.93)}form{display:flex;align-items:center;gap:12px;background:#17161e;border:1px solid #464250;border-radius:13px;padding:0 14px}.addr{flex:1;height:36px}.addr:focus-within,.search:focus-within{border-color:#ab9bec}input{flex:1;min-width:0;border:0;background:none;outline:0}main{height:calc(100vh - 96px);overflow:auto;padding:clamp(24px,5vw,70px) 7vw;background:radial-gradient(ellipse at 85% 0%,#27243755,transparent 65%),#111117}.brand{letter-spacing:.3em;font-weight:650;font-size:12px;color:#c8c3d9}.hero{isolation:isolate;position:relative;overflow:hidden;margin:22px 0 30px;padding:clamp(35px,5vw,78px);border-radius:24px;border:1px solid #45404f;background:linear-gradient(115deg,#25222e,#272636 72%,#302840);box-shadow:0 16px 40px #0003}h1{font-size:clamp(40px,5vw,76px);font-weight:520;letter-spacing:-.065em;margin:12px 0 32px}.date{color:#c1bbcf}.search{height:53px;width:min(72%,480px);background:#15141ce8}.search button{font-size:20px}.art{z-index:-1;position:absolute;right:0;top:0;width:41%;height:100%;transform:rotate(-26deg)}.art i{position:absolute;width:65%;height:75%;border:2px solid;border-color:#c9b7fa #8495da #525a92 #ad95da;border-radius:41%;transform:translate(calc(var(--n)*3px),calc(var(--n)*2px)) skewY(-13deg)}h2{font-size:14px;font-weight:550;color:#bcb7cb}.links{display:flex;gap:9px;flex-wrap:wrap}.links button{background:#24232b;border:1px solid #35343f;padding:13px 20px}.links button:hover{background:#322f3c}.panel{position:fixed;z-index:3;background:#25242e;border:1px solid #494651;box-shadow:0 14px 42px #0007;padding:8px;border-radius:14px;width:234px}.panel button,.panel label{display:block;width:100%;padding:9px;text-align:left}.panel select{background:#191820;color:#ddd;border:0;border-radius:5px;padding:4px}.panel button:disabled{opacity:.35}@media(prefers-reduced-motion:reduce){*,*:after{animation:none!important;transition:none!important}}</style>
<header><div id=winControls aria-label="Pencere denetimleri"><button id=winClose class="wc wc-close" title="Kapat" aria-label="Kapat"><svg viewBox="0 0 12 12" aria-hidden="true"><path d="M3.2 3.2l5.6 5.6M8.8 3.2L3.2 8.8"/></svg></button><button id=winMin class="wc wc-min" title="Küçült" aria-label="Küçült"><svg viewBox="0 0 12 12" aria-hidden="true"><path d="M2.6 6h6.8"/></svg></button><button id=winMax class="wc wc-max" title="Ekranı kapla" aria-label="Ekranı kapla"><svg viewBox="0 0 12 12" aria-hidden="true"><path d="M6 2.6v6.8M2.6 6h6.8"/></svg></button></div><div id=tabGroups></div><div id=tabs></div><button id=add title="Yeni sekme" aria-label="Yeni sekme"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 5v14M5 12h14"/></svg></button></header><nav><button data-c=back title=Geri aria-label=Geri><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M15 6l-6 6 6 6"/></svg></button><button data-c=forward title=İleri aria-label=İleri><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M9 6l6 6-6 6"/></svg></button><button data-c=reload title=Yenile aria-label=Yenile><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M20 12a8 8 0 1 1-2.34-5.66"/><path d="M20 4v5h-5"/></svg></button><button data-c=home id=homeButton title="Ana sayfa" aria-label="Ana sayfa"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 10.5L12 4l8 6.5"/><path d="M6.5 9.5V20h11V9.5"/></svg></button><form class=addr><span id=addrEngineBtn class=eng-switch role=button tabindex=0 aria-haspopup=listbox></span><div id=addrEnginePicker class=eng-picker hidden></div><input id=address placeholder="Web’de arayın veya adres girin"></form><button id=shieldsButton title="NEGATIVE Kalkanlar" aria-label="NEGATIVE Kalkanlar"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 3l7 3v5c0 4.8-3 8.4-7 10-4-1.6-7-5.2-7-10V6l7-3z"/></svg><span class="sh-cnt"></span></button><button id=extensionsButton title="Eklentiler" aria-label="Eklentiler"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M14.7 6.3a2.3 2.3 0 1 0-3.4 0H7v4.3a2.3 2.3 0 1 0 0 3.4V18h4.3a2.3 2.3 0 1 0 3.4 0H19v-4.3a2.3 2.3 0 1 0 0-3.4V6.3h-4.3z"/></svg></button><button id=downloadsButton title="İndirilenler" aria-label="İndirilenler"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 4v11"/><path d="M7.5 11.5L12 16l4.5-4.5"/><path d="M5 19.5h14"/></svg></button><button id=turboButton title="Turbo Mod" aria-label="Turbo Mod"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M13 2L4 14h7l-1 8 9-12h-7l1-8z"/></svg></button><button id=ramButton title="Tarayıcı belleği"><svg viewBox="0 0 24 24" aria-hidden="true"><rect x="7" y="7" width="10" height="10" rx="2"/><path d="M9 3v4M15 3v4M9 17v4M15 17v4M3 9h4M3 15h4M17 9h4M17 15h4"/></svg><output>— MiB</output></button><button id=statisticsButton title="İstatistikler" aria-label="İstatistikler" aria-haspopup=true><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 19v-6"/><path d="M12 19V7"/><path d="M18 19v-9"/></svg></button><button id=settings title="Menü" aria-label="Menü" aria-haspopup=true><svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="5.5" cy="12" r="1.4" fill="currentColor" stroke="none"/><circle cx="12" cy="12" r="1.4" fill="currentColor" stroke="none"/><circle cx="18.5" cy="12" r="1.4" fill="currentColor" stroke="none"/></svg></button></nav>
<div id=bookmarks><button id=saveSite title="Kısayol kaydet">☆</button><div id=bookmarkItems></div><button id=bookmarksMore title="Diğer yer işaretleri" aria-label="Diğer yer işaretleri" hidden>»</button></div><div id=bookmarksOverflow hidden></div><main><div class=brand>NEGATIVE</div><section class=hero><div class=date></div><h1>Yeni sekme</h1><form class=search><span id=homeEngineBtn class="eng-switch eng-home" role=button tabindex=0 aria-haspopup=listbox></span><div id=homeEnginePicker class="eng-picker eng-picker-home" hidden></div><input placeholder="Web’de ara"><button title=Ara>↗</button></form><div class=art></div></section><h2>Hızlı erişim</h2><div class=links></div></main><aside class=panel hidden></aside>__LOCALIZATION__<script>
const $=x=>document.querySelector(x),send=x=>chrome.webview.postMessage(x),panel=$('aside'),tabs=$('#tabs');let rows=[],drag,activeTab,activeUrl;
const address=$('#address'),homeSearch=$('.search input'),drafts=new Map(),searchDrafts=new Map();
address.oninput=()=>{if(activeTab)drafts.set(activeTab,address.value)};
homeSearch.oninput=()=>{if(activeTab)searchDrafts.set(activeTab,homeSearch.value)};
$('.art').remove();
$('.date').textContent=new Intl.DateTimeFormat('tr',{weekday:'long',month:'long',day:'numeric'}).format(new Date());
for(let [name,site] of [['Google','google.com'],['YouTube','youtube.com'],['GitHub','github.com'],['Wikipedia','wikipedia.org']]){let b=document.createElement('button');b.textContent=name+'  ↗';b.onclick=()=>send('go '+site);$('.links').append(b)}
document.querySelectorAll('form').forEach(f=>f.onsubmit=e=>{e.preventDefault();let i=f.querySelector('input');if(!activeTab||!i.value.trim())return;
const value=i.value;
drafts.delete(activeTab);searchDrafts.delete(activeTab);homeSearch.value='';
send('tabgo '+activeTab+' '+value);i.blur()});$('#add').onclick=()=>send('new');document.querySelectorAll('[data-c]').forEach(b=>b.onclick=()=>send(b.dataset.c));
function dismiss(){panel.hidden=true;send('dismiss')}
$('#settings').onclick=()=>{if(!panel.hidden)dismiss();send('menu-open')};document.onpointerdown=e=>{if(!panel.hidden&&!panel.contains(e.target)&&!e.target.closest('#settings'))dismiss()};document.onkeydown=e=>{if(e.key==='Escape'&&!panel.hidden)dismiss()};
chrome.webview.addEventListener('message',({data})=>{if(data==='focus'){$('#address').focus();$('#address').select();return}if(!data.startsWith("home=")&&!data.startsWith("perf="))return;const p=new URLSearchParams(data);rows=p.getAll('tab').map(v=>v.split('\t'));let a=rows.find(t=>t[1].includes('a'));if(!a)return;$('main').hidden=p.get('home')!=='1';if(activeTab!==a[0] || activeUrl!==a[3]){
 if(activeTab===a[0]&&activeUrl!==a[3]&&!drafts.has(a[0])) address.scrollLeft=0;
 activeTab=a[0];activeUrl=a[3];
 const displayUrl=activeUrl.startsWith('negative://settings')?'negative://settings':activeUrl;
 address.value=drafts.get(activeTab)??displayUrl;
 homeSearch.value=searchDrafts.get(activeTab)??'';
}
const live=new Set(rows.map(t=>t[0]));
for(const id of drafts.keys())if(!live.has(id))drafts.delete(id);
for(const id of searchDrafts.keys())if(!live.has(id))searchDrafts.delete(id);
rows.forEach(([id,f,title,url,icon],pos)=>{let b=document.getElementById('t'+id);if(!b){b=document.createElement('button');b.className='tab';b.id='t'+id;b.draggable=true;b.innerHTML='<i></i><span></span><b>×</b>';b.onclick=e=>{if(e.target.tagName==='B'){b.style.opacity=0;setTimeout(()=>send('close '+id),120)}else send('select '+id)};b.oncontextmenu=e=>{e.preventDefault();const x=e.clientX||b.getBoundingClientRect().left;send('tab-menu-open '+id+' '+Math.max(0,Math.round(x)))};b.ondragstart=()=>drag=id;b.ondragover=e=>e.preventDefault();b.ondrop=e=>{e.preventDefault();send('move '+drag+' '+id)}}b.classList.toggle('active',f.includes('a'));b.classList.toggle('loading',f.includes('l'));let i=b.firstChild;const imageKey=(f.includes('s')?'sleep:':'')+(f.includes('p')?'◆':icon||'◈');if(i.dataset.key!==imageKey){i.dataset.key=imageKey;if(i.classList.contains('sleep')&&!f.includes('s'))b.animate([{opacity:.35},{opacity:1}],200);i.classList.toggle('sleep',f.includes('s'));i.textContent=f.includes('p')?'◆':'◈';if(!f.includes('p')&&/^(https:\/\/|data:image\/png;base64,)/.test(icon)){let img=new Image(16,16);img.referrerPolicy='no-referrer';img.src=icon;i.replaceChildren(img)}}const caption=title==='New tab'?I18n.text(document.documentElement.lang,'Yeni sekme'):title;if(b.children[1].textContent!==caption)b.children[1].textContent=caption;b.title=(f.includes('k')?'🔒 ':'')+(f.includes('s')?(I18n.text(document.documentElement.lang,'Uyuyor')+' · '):'')+(url||I18n.text(document.documentElement.lang,'Yeni sekme'));if(tabs.children[pos]!==b)tabs.insertBefore(b,tabs.children[pos]||null)});for(let b of [...tabs.children])if(!rows.some(t=>'t'+t[0]===b.id))b.remove()});send('ready');
</script>
"####;

pub const BRAND_HTML: &str = r####"
<style>
:root[data-edition=negative] body{color:#fff7f7;background:#141013}
[data-edition=negative] header{background:#1b1518}
[data-edition=negative] nav,[data-edition=negative] #bookmarks{background:#271c20;border-color:#483237}
[data-edition=negative] main{background:radial-gradient(ellipse at 82% 0%,#4d1d2855,transparent 62%),#151113}
[data-edition=negative] .hero{background:radial-gradient(ellipse at 87% 18%,#8d2138,transparent 63%),linear-gradient(110deg,#282026,#311b24);border-color:#59353d}
[data-edition=negative] .tab.active,[data-edition=negative] #rail button.on{background:#502c35}
[data-edition=negative] .loading:after{background:var(--accent)}
[data-edition=negative] #center,[data-edition=negative] #rail{background:#20171c}
[data-edition=negative] .toolshelf button{background:#281b23;border-color:#533139}
.hero .art{display:none}
#downloadsButton span{font:17px "Segoe MDL2 Assets",sans-serif}
#extensionsButton{font-size:16px}
#bookmarks{height:34px;display:flex;align-items:center;background:#24232c;padding:0 12px;gap:5px;overflow:auto;scrollbar-width:none}
#bookmarks button{padding:4px 8px;white-space:nowrap;font-size:12px}
#bookmarks button:first-child{color:var(--accent);font-weight:650}
#bookmarkItems{display:flex}
main{height:calc(100vh - 130px)}
.focus #bookmarks{display:none}
#stats{display:flex;flex-wrap:wrap;gap:10px}
#stats div{min-width:145px;display:grid;gap:5px;border-radius:11px;border:1px solid #ffffff20;background:#ffffff07;padding:10px 14px;color:#ddd4dc}
#stats strong{font-size:22px;color:var(--accent)}
#welcome{position:fixed;inset:0;z-index:30;margin:auto;background:var(--surface,#241a21);color:var(--ink,#fff);border:1px solid var(--border,#826173);border-radius:20px;width:min(540px,94vw);max-height:88vh;overflow:auto;padding:26px 28px;box-shadow:0 26px 90px #000a;animation:enter .24s ease-out}
[data-edition=babaogul] #welcome{background:#241b34}
#welcome::backdrop{background:#09060bc9;backdrop-filter:blur(8px)}
#welcome img{width:64px;border-radius:16px}
#welcome h2{font-size:22px;color:var(--ink,#fff);margin:0 0 6px}
#welcome p{margin:0 0 16px;font-size:13px;color:var(--muted,#c4bac9)}
#welcome label{display:flex;align-items:center;justify-content:space-between;gap:12px;margin:10px 0;font-size:13.5px}
#welcome label.chk{justify-content:flex-start}
#welcome input{flex:none;accent-color:var(--accent)}
#welcome select{background:var(--entry,#39313e);color:var(--ink,#fff);border:1px solid var(--border,#55475a);padding:6px 10px;border-radius:8px}
#welcome .w-swatches{display:flex;gap:8px;flex-wrap:wrap;margin:8px 0 14px}
#welcome .w-sw{display:inline-flex;align-items:center;gap:6px;padding:6px 10px;border-radius:10px;border:1px solid var(--border,#55475a);background:var(--entry,#2d2431);color:var(--ink,#fff);font-size:12px;margin:0}
#welcome .w-sw.on{border:2px solid var(--accent)}
#welcome .w-sw i{width:12px;height:12px;border-radius:50%;display:inline-block}
#welcome .w-actions{display:flex;gap:8px;flex-wrap:wrap;margin-top:16px}
#welcome button.w-primary{background:var(--accent);color:var(--accent-text,#160d18);font-weight:700;padding:10px 18px;border-radius:10px}
#welcome button.w-sec{background:var(--entry,#39313e);color:var(--ink,#fff);border:1px solid var(--border,#55475a);padding:10px 14px;border-radius:10px}
</style>
<script>
const BRAND='__BROWSER_NAME__';
const ACCENT=BRAND==='NEGATIVE'?'#ff6073':'#bbaaff';
document.documentElement.dataset.edition=BRAND==='NEGATIVE'?'negative':'babaogul';
$('.brand').textContent=BRAND;
document.title=BRAND;
</script>
"####;

pub const ULTIMATE_HTML: &str = r####"<style>
:root{--accent:#bbaaff;--surface:#201e2b}.hero{background:radial-gradient(ellipse at 90% 25%,color-mix(in srgb,var(--accent) 25%,#171521),transparent 62%),linear-gradient(115deg,#22202e,#242437)}.brand,.tab.active i{color:var(--accent)}.launch{margin-left:auto;white-space:nowrap;padding:6px 12px;color:var(--accent);border:1px solid #4c435c;font-weight:600}#center{position:fixed;inset:44px 0 0;z-index:7;background:#13131b;display:grid;grid-template-columns:190px 1fr;animation:enter .18s}#center[hidden]{display:none}#rail{padding:22px 12px;background:#191821;overflow:auto;border-right:1px solid #35323f}#rail strong{display:block;font-size:11px;letter-spacing:.18em;color:var(--accent);padding:0 10px 18px}#rail button{display:block;text-align:left;width:100%;padding:10px;color:#bdb8cc}#rail button.on{background:#332e42;color:#efeaff}#desk{padding:clamp(16px,3vw,44px);overflow:auto}#desk h1{font-size:32px;margin:6px 0 20px}.deskbar{display:flex;justify-content:space-between;align-items:center}.deskbar button{font-size:24px}.cards{display:grid;grid-template-columns:repeat(auto-fill,minmax(180px,1fr));gap:12px}.card,.line{border:1px solid #3b3748;background:var(--surface);padding:12px;border-radius:14px;margin:6px 0;color:#e4dfef}.card{text-align:left;min-height:98px;overflow:hidden}.card img{width:100%;height:86px;object-fit:cover;border-radius:8px}.card small,.line small{display:block;color:#aaa3ba;overflow-wrap:anywhere;margin:5px 0}.line{display:flex;align-items:center;gap:9px;flex-wrap:wrap}.line button,#desk>button,#body>button{background:#383243;padding:8px 12px}.line input,.line select,#body textarea,.filter{background:#16151e;border:1px solid #484152;border-radius:8px;padding:9px;color:#eae5f4}.filter{width:100%;margin:0 0 14px}#body textarea{width:100%;min-height:220px;resize:vertical}.focus nav{display:none}.focus main{height:calc(100vh - 44px)}.toast{position:fixed;right:14px;top:4px;background:#40354d;border-radius:9px;padding:8px;z-index:12}.silent *, .silent *:after{animation:none!important;transition:none!important}
.task-details{flex:1;min-width:140px}.task-metrics{min-width:155px}.task-row button:disabled,#desk button:disabled{opacity:.55;cursor:default}
</style><section id=center hidden><div id=rail></div><section id=desk><div class=deskbar><h1></h1><button aria-label=Kapat>×</button></div><div id=body></div></section></section>
<script>
(()=>{const center=$('#center'),body=$('#body'),rail=$('#rail'),defaults={notes:'',clips:[],spaces:{},groups:{},collapsedGroups:[],theme:ACCENT,colorTheme:'classic',uiStyle:'classic',uiLayout:'classic',glassOpacity:12,glassBackdrop:'acrylic',glassBorder:14,glassRadius:14,glassTint:'theme',glassShader:true,glassPreset:'regular',glassRefraction:72,glassChroma:20,glassEdge:42,glassSpecular:48,glassFresnel:100,glassBlur:24,glassBevel:0,language:'tr',onboarded:false,motion:true,start:'',previous:[],keys:{},sites:{},marks:[],passwords:[],importedAccount:'',readingList:[],showHomeButton:true,showDownloadsButton:true,showExtensionsButton:true,showStatisticsButton:true,pins:[],hiddenExtensions:[],history:[],queries:[],bookmarksBar:true,suggestions:true,memoryBadge:true,showStats:true,light:false,appearanceMode:'auto',searchEngine:'google',engineHomePage:false,browserEngine:'chromium',standaloneEnginePath:'',winControlsSide:'left',launchIntro:true,saveHistory:true,keepSession:true,samplePeriod:10,backgroundJobs:false,sleepDelay:60,power:'balanced',ramLimit:2,passwordAutosave:true,tabLimit:20,blockAds:true,blockTrackers:true,lazyImages:false,preconnect:false,turboMode:false,turboHighCpu:true,turboHoverPrefetch:true,turboNoPageAnim:false,turboBlockFonts:false,fingerprintShield:true,shieldsDisabled:[]};let cfg=structuredClone(defaults),ready=false,view='',previous=[],perf='',timer,downloadTimer,shots=new Map(),search='',sessionKey='',detectedBrowsers=[],importStatus='',current=()=>rows.find(t=>t[1].includes('a')),host=u=>{try{return new URL(u).hostname}catch{return ''}};
$('#winClose').onclick=()=>send('win-close');
$('#winMin').onclick=()=>send('win-min');
$('#winMax').onclick=()=>send('win-max');
$('header').addEventListener('pointerdown',e=>{
 if(e.button!==0||e.detail>1)return;
 if(e.target.closest('button,input,select,#winControls,.tab'))return;
 send('win-drag');
});
$('header').addEventListener('dblclick',e=>{
 if(e.target.closest('button,input,select,#winControls,.tab'))return;
 send('win-max');
});
const COLOR_THEMES=[
 {id:'classic',name:'Negative Klasik',mode:'dual',descTr:'Varsayılan Negative görünümü',descEn:'Default Negative appearance',swatches:['#1b1518','#271c20',ACCENT]},
 {id:'liquid-glass',name:'Liquid Glass',mode:'dual',descTr:'rust-glass optik kırılma, canlı yay fiziği ve kristal saydamlık',descEn:'rust-glass optical refraction, spring physics, and crystal translucency',swatches:['#0d1322','#1b2640','#7dd3fc'],
  dark:{chrome:'#0c101b',toolbar:'#111726',canvas:'#090d16',entry:'#151d30',surface:'#141c2e',ink:'#f3f7ff',muted:'#a8b8d4',border:'#2a3854',hover:'rgba(147,197,253,.11)',tabActive:'#1c2842',accent:'#7dd3fc',accentText:'#061320',danger:'#fb7185'},
  light:{chrome:'#eaf1fb',toolbar:'#f2f7ff',canvas:'#f8fbff',entry:'#ffffff',surface:'#f4f8ff',ink:'#0f172a',muted:'#475569',border:'#cbd8ea',hover:'rgba(15,23,42,.055)',tabActive:'#ffffff',accent:'#0284c7',accentText:'#ffffff',danger:'#dc2626'}},
 {id:'fluent',name:'Fluent',mode:'dual',descTr:'Windows 11 Fluent yumuşak görünüm',descEn:'Windows 11 Fluent soft appearance',swatches:['#202020','#2C2C2C','#60CDFF'],
  dark:{chrome:'#202020',toolbar:'#252525',canvas:'#141414',entry:'#2C2C2C',surface:'#2C2C2C',ink:'#F0F0F0',muted:'#B3B3B3',border:'#3A3A3A',hover:'rgba(255,255,255,.07)',tabActive:'#333333',accent:'#60CDFF',accentText:'#0B0B0B',danger:'#FF99A4'},
  light:{chrome:'#F3F3F3',toolbar:'#F9F9F9',canvas:'#FFFFFF',entry:'#FFFFFF',surface:'#F9F9F9',ink:'#1A1A1A',muted:'#5F5F5F',border:'#E2E2E2',hover:'rgba(0,0,0,.045)',tabActive:'#FFFFFF',accent:'#005FB8',accentText:'#FFFFFF',danger:'#C42B1C'}},
 {id:'oled',name:'OLED Siyah',mode:'dark',descTr:'Saf siyah (#000000) OLED yüzeyler ve net beyaz metin',descEn:'Pure black (#000000) OLED surfaces and crisp white text',swatches:['#000000','#0A0A0A','#60CDFF'],
  dark:{chrome:'#000000',toolbar:'#050505',canvas:'#000000',entry:'#0A0A0A',surface:'#0A0A0A',ink:'#FFFFFF',muted:'#B8B8B8',border:'#262626',hover:'rgba(255,255,255,.09)',tabActive:'#141414',accent:'#60CDFF',accentText:'#000000',danger:'#FF99A4'}},
 {id:'deep-tide',name:'Deep Tide',mode:'dual',descTr:'Derin okyanus mavileri ve turkuaz vurgu',descEn:'Deep sea blues with teal accent',swatches:['#0E1A24','#152633','#3DD6C6'],
  dark:{chrome:'#0E1A24',toolbar:'#11202C',canvas:'#0B141C',entry:'#152633',surface:'#152633',ink:'#E4EEF3',muted:'#A9BFCC',border:'#254252',hover:'rgba(127,180,204,.11)',tabActive:'#1D3444',accent:'#3DD6C6',accentText:'#04201D',danger:'#FF7A7A'},
  light:{chrome:'#E6F0F2',toolbar:'#DCEAED',canvas:'#F4F9FA',entry:'#FFFFFF',surface:'#FFFFFF',ink:'#12303A',muted:'#3E5F6B',border:'#BFD4DA',hover:'rgba(18,48,58,.06)',tabActive:'#F4F9FA',accent:'#00766C',accentText:'#FFFFFF',danger:'#B3261E'}},
 {id:'glacier',name:'Glacier',mode:'dual',descTr:'Serin buz grileri ve berrak mavi vurgu',descEn:'Cool frost greys with clear blue accent',swatches:['#E9EEF3','#FFFFFF','#1F5FBF'],
  dark:{chrome:'#14191F',toolbar:'#10151A',canvas:'#0F1318',entry:'#1B222A',surface:'#1B222A',ink:'#E6ECF2',muted:'#AAB8C6',border:'#2C3846',hover:'rgba(143,168,194,.11)',tabActive:'#25303B',accent:'#7FAEF5',accentText:'#0A1A33',danger:'#FF8A80'},
  light:{chrome:'#E9EEF3',toolbar:'#E1E8EF',canvas:'#F7F9FB',entry:'#FFFFFF',surface:'#FFFFFF',ink:'#17232F',muted:'#455768',border:'#C7D4E0',hover:'rgba(23,35,47,.06)',tabActive:'#F7F9FB',accent:'#1F5FBF',accentText:'#FFFFFF',danger:'#B3261E'}},
 {id:'solarized',name:'Solarized',mode:'dual',descTr:'Klasik Solarized koyu ve açık palet',descEn:'Classic Solarized dark and light palette',swatches:['#073642','#002B36','#268BD2'],
  dark:{chrome:'#073642',toolbar:'#052F3A',canvas:'#002B36',entry:'#073642',surface:'#073642',ink:'#93A1A1',muted:'#839496',border:'#2B4E58',hover:'rgba(147,161,161,.11)',tabActive:'#0B414F',accent:'#268BD2',accentText:'#FDF6E3',danger:'#DC322F'},
  light:{chrome:'#EEE8D5',toolbar:'#E6DFCB',canvas:'#FDF6E3',entry:'#EEE8D5',surface:'#EEE8D5',ink:'#586E75',muted:'#657B83',border:'#CBC5B2',hover:'rgba(88,110,117,.09)',tabActive:'#FDF6E3',accent:'#268BD2',accentText:'#FDF6E3',danger:'#DC322F'}},
 {id:'catppuccin-mocha',name:'Catppuccin Mocha',mode:'dark',descTr:'Pastel koyu renk paleti',descEn:'Soothing pastel dark palette',swatches:['#1E1E2E','#313244','#94E2D5'],
  dark:{chrome:'#181825',toolbar:'#1E1E2E',canvas:'#1E1E2E',entry:'#181825',surface:'#242438',ink:'#CDD6F4',muted:'#9399B2',border:'#313244',hover:'rgba(205,214,244,.08)',tabActive:'#313244',accent:'#94E2D5',accentText:'#11111B',danger:'#F38BA8'}},
 {id:'catppuccin-latte',name:'Catppuccin Latte',mode:'light',descTr:'Pastel açık renk paleti',descEn:'Soothing pastel light palette',swatches:['#EFF1F5','#E6E9EF','#179299'],
  light:{chrome:'#E6E9EF',toolbar:'#EFF1F5',canvas:'#EFF1F5',entry:'#FFFFFF',surface:'#E6E9EF',ink:'#4C4F69',muted:'#6C6F85',border:'#CCD0DA',hover:'rgba(76,79,105,.08)',tabActive:'#DCE0E8',accent:'#179299',accentText:'#FFFFFF',danger:'#D20F39'}},
 {id:'nord',name:'Nord',mode:'dark',descTr:'Arktik mavi-gri koyu tema',descEn:'Arctic north-bluish dark theme',swatches:['#2E3440','#3B4252','#88C0D0'],
  dark:{chrome:'#2E3440',toolbar:'#343B48',canvas:'#292E39',entry:'#3B4252',surface:'#3B4252',ink:'#E5E9F0',muted:'#D8DEE9',border:'#434C5E',hover:'rgba(229,233,240,.08)',tabActive:'#434C5E',accent:'#88C0D0',accentText:'#2E3440',danger:'#BF616A'}},
 {id:'dracula',name:'Dracula',mode:'dark',descTr:'Canlı gece moru ve camgöbeği',descEn:'Vibrant dark purple and cyan',swatches:['#282936','#3A3C4E','#A1EFE4'],
  dark:{chrome:'#21222C',toolbar:'#282936',canvas:'#282936',entry:'#3A3C4E',surface:'#323444',ink:'#E9E9F4',muted:'#A8AFCB',border:'#4D4F68',hover:'rgba(233,233,244,.08)',tabActive:'#4D4F68',accent:'#A1EFE4',accentText:'#1E1F29',danger:'#EA51B2'}},
 {id:'tokyo-city',name:'Tokyo City',mode:'dark',descTr:'Gece yarısı çelik mavisi',descEn:'Midnight steel blue',swatches:['#171D23','#1D252C','#89DDFF'],
  dark:{chrome:'#14191F',toolbar:'#171D23',canvas:'#13181E',entry:'#1D252C',surface:'#1D252C',ink:'#D8E2EC',muted:'#B7C5D3',border:'#28323A',hover:'rgba(216,226,236,.08)',tabActive:'#28323A',accent:'#89DDFF',accentText:'#0E1419',danger:'#F7768E'}},
 {id:'gruvbox',name:'Gruvbox',mode:'dark',descTr:'Sıcak retro koyu palet',descEn:'Warm retro dark palette',swatches:['#282828','#3C3836','#8EC07C'],
  dark:{chrome:'#1D2021',toolbar:'#282828',canvas:'#282828',entry:'#3C3836',surface:'#32302F',ink:'#D5C4A1',muted:'#BDAE93',border:'#504945',hover:'rgba(213,196,161,.08)',tabActive:'#504945',accent:'#8EC07C',accentText:'#1D2021',danger:'#FB4934'}}
];
const UI_STYLES=[
 ['classic','Klasik (Negative)','Classic (Negative)'],
 ['fluent','Fluent','Fluent'],
 ['liquid','Liquid Glass (HyperGlass)','Liquid Glass (HyperGlass)']
];
function getThemeDef(id=cfg.colorTheme){return COLOR_THEMES.find(item=>item.id===id)||COLOR_THEMES[0]}
function activeThemePalette(){
 const def=getThemeDef();
 if(def.id==='classic')return null;
 const useLight=def.mode==='light'||(def.mode==='dual'&&cfg.light);
 const pal=useLight?(def.light||def.dark):(def.dark||def.light);
 return pal?{...pal,accent:cfg.theme||pal.accent,isLight:useLight}:null;
}
function systemPrefersLight(){
 if(typeof window.__negSystemLight==='boolean')return window.__negSystemLight;
 return !!(window.matchMedia&&window.matchMedia('(prefers-color-scheme: light)').matches);
}
function resolvedLight(){
 const m=cfg.appearanceMode||'auto';
 if(m==='light')return true;
 if(m==='dark')return false;
 return systemPrefersLight();
}
function applyTheme(){
 if((cfg.appearanceMode||'auto')==='auto')cfg.light=resolvedLight();
 const def=getThemeDef();
 const pal=activeThemePalette();
 const style=UI_STYLES.some(s=>s[0]===cfg.uiStyle)?cfg.uiStyle:'classic';
 document.body.dataset.theme=def.id;
 document.body.dataset.style=style;
 document.documentElement.dataset.style=style;
 const vars=['--chrome','--toolbar','--canvas','--entry','--surface','--ink','--muted','--border','--hover','--tab-active','--accent-text','--danger'];
 const isLight=pal?pal.isLight:cfg.light;
 if(pal){
  document.body.classList.toggle('light',pal.isLight);
  document.body.style.colorScheme=pal.isLight?'light':'dark';
  const map={'--chrome':pal.chrome,'--toolbar':pal.toolbar,'--canvas':pal.canvas,'--entry':pal.entry,'--surface':pal.surface,'--ink':pal.ink,'--muted':pal.muted,'--border':pal.border,'--hover':pal.hover,'--tab-active':pal.tabActive,'--accent-text':pal.accentText,'--danger':pal.danger};
  for(const [k,v] of Object.entries(map))document.body.style.setProperty(k,v);
  document.documentElement.style.setProperty('--accent',cfg.theme||pal.accent);
 }else{
  for(const k of vars)document.body.style.removeProperty(k);
  document.body.style.removeProperty('color-scheme');
  document.body.classList.toggle('light',cfg.light);
  document.documentElement.style.setProperty('--accent',cfg.theme);
 }
 const et=window.__extTheme;
 const mainEl=$('main');
 if(et&&typeof et==='object'){
  if(et.chrome)document.body.style.setProperty('--chrome',et.chrome);
  if(et.toolbar)document.body.style.setProperty('--toolbar',et.toolbar);
  if(et.canvas)document.body.style.setProperty('--canvas',et.canvas);
  if(et.entry)document.body.style.setProperty('--entry',et.entry);
  if(et.ink)document.body.style.setProperty('--ink',et.ink);
  if(et.muted)document.body.style.setProperty('--muted',et.muted);
  if(et.accent)document.documentElement.style.setProperty('--accent',et.accent);
  if(mainEl&&et.ntpImage){mainEl.style.backgroundImage='url("'+et.ntpImage+'")';mainEl.style.backgroundSize='cover';mainEl.style.backgroundPosition='center';}
 }else if(mainEl){
  mainEl.style.backgroundImage='';
 }
 const rawOp=Number(cfg.glassOpacity);
 const op=Number.isFinite(rawOp)?Math.max(0,Math.min(75,rawOp)):12;
 const rawBdr=Number(cfg.glassBorder);
 const bdr=Number.isFinite(rawBdr)?Math.max(0,Math.min(40,rawBdr)):14;
 const rawRad=Number(cfg.glassRadius);
 const rad=Number.isFinite(rawRad)?Math.max(0,Math.min(24,rawRad)):14;
 const tint=cfg.glassTint==='dark'?(isLight?'#f4f7fb':'#09090d'):cfg.glassTint==='clear'?'transparent':cfg.glassTint==='accent'?'var(--accent)':'var(--canvas)';
 document.body.style.setProperty('--glass-op',op+'%');
 document.body.style.setProperty('--glass-head',Math.max(0,op-4)+'%');
 document.body.style.setProperty('--glass-bar',Math.min(78,op+2)+'%');
 document.body.style.setProperty('--glass-card',Math.min(80,op+7)+'%');
 document.body.style.setProperty('--glass-glow',op<=5?'0%':Math.min(10,Math.round(op*0.4))+'%');
 document.body.style.setProperty('--glass-bdr',bdr+'%');
 document.body.style.setProperty('--glass-rad',rad+'px');
 document.body.style.setProperty('--glass-tint',tint);
 const backdropMode=style==='liquid'?(cfg.glassBackdrop||'acrylic'):style==='fluent'?'mica':'classic';
 send('backdrop '+backdropMode+' '+(isLight?'0':'1')+' '+((cfg.appearanceMode||'auto')==='auto'?'1':'0'));
 window.NegativeLiquidGlass?.sync(cfg,isLight);
 if(!window.__negThemeMediaBound&&window.matchMedia){
  window.__negThemeMediaBound=true;
  const mq=window.matchMedia('(prefers-color-scheme: light)');
  const onSys=()=>{if((cfg.appearanceMode||'auto')==='auto'){cfg.light=systemPrefersLight();applyTheme();}};
  if(mq.addEventListener)mq.addEventListener('change',onSys);
  window.__negSetSystemTheme=(l)=>{window.__negSystemLight=!!l;onSys();};
 }
}
const names=['Sekme radarı','Komut paleti','Çalışma alanları','İndirmeler','Performans','Ağ izleme','Notlar ve pano','Yer işaretleri','Site profilleri','Ayarlar','İzin merkezi','Eklentiler','Geçmiş','Hakkında','İstatistikler','Sekme görev yöneticisi','Site yayını','Şifre yöneticisi','Okuma listesi','Gizlilik merkezi','Tarayıcı profilleri','Klavye kısayolları'];
function el(tag,txt='',cls=''){let e=document.createElement(tag);e.className=cls;e.textContent=txt;return e}
function btn(label,fn,container=body){let b=el('button',label);b.onclick=fn;container.append(b);return b}
function line(label=''){let d=el('div',label,'line');body.append(d);return d}
function field(holder,value,placeholder){let i=el('input');i.value=value||'';i.placeholder=placeholder;holder.append(i);return i}
function save(){send("bindings "+Object.keys(cfg.keys).join(""));if(ready)send('prefs '+JSON.stringify(cfg))}
function toast(t){let d=el('div',t,'toast');document.body.append(d);setTimeout(()=>d.remove(),2300)}
function exit(){const a=current();center.hidden=true;document.body.classList.remove('center-open');clearInterval(downloadTimer);if(a?.[3]?.startsWith('negative://settings')){if(rows.length>1)send('close '+a[0]);else send('home');}else dismiss()}
function show(name=names[9]){if(!panel.hidden){panel.hidden=true;}const target=name||names[9];view=target;send('settings-tab '+target);center.hidden=false;document.body.classList.add('center-open');render();if(target==='Sekme radarı')for(let t of rows.filter(t=>t[3]&&!t[1].includes('s')).slice(0,12))send('preview '+t[0])}
function act(s){exit();send(s)}
function apply(){applyLanguage();applySettings();renderBookmarks();applyTheme();document.body.classList.toggle('silent',!cfg.motion)}
function openURLs(list){exit();for(const u of list)if(/^https?:\/\//i.test(u))send('open '+u)}
const actions={'Yeni sekme':()=>act('new'),'Son kapatılan sekme':()=>act('restore'),'Sekme ara':()=>show(names[0]),'Sekmeyi kilitle / aç':()=>act('lock '+current()[0]),'Sesi aç / kapat':()=>act('mute '+current()[0]),'Odak modu':()=>{document.body.classList.toggle('focus');act('focusmode')},'Okuma görünümü':()=>act('reader'),'Video penceresi':()=>act('popout'),'Ekran görüntüsü · PNG':()=>act('shot'),'Sayfayı kaydet · MHTML':()=>act('capture'),'Sekme görev yöneticisi':()=>show(names[15]),'Chromium görev yöneticisi':()=>act('memory'),'Geliştirici araçları':()=>act('inspect')};
function goHome(){
    const start=cfg.start.trim();
    if(cfg.engineHomePage){
        const map={google:'https://www.google.com/',bing:'https://www.bing.com/',duckduckgo:'https://duckduckgo.com/',brave:'https://search.brave.com/',yandex:'https://yandex.com/',startpage:'https://www.startpage.com/',yahoo:'https://search.yahoo.com/'};
        send('go '+(map[cfg.searchEngine||'google']||map.google));
        return;
    }
    if(start)act('go '+start);else act('home');
}
$('#homeButton').onclick=goHome;
function groupName(url){
    return Object.hasOwn(cfg.groups,url)?String(cfg.groups[url]).trim():'';
}
function paintTabGroups(){
    const bar=$('#tabGroups');
    const groups=new Map();
    for(const [id,flags,,url] of rows){
        const name=groupName(url);
        if(name){if(!groups.has(name))groups.set(name,[]);groups.get(name).push(id);}
        const tab=$('#t'+id);
        if(tab)tab.classList.toggle('group-collapsed',Boolean(name&&cfg.collapsedGroups.includes(name)&&!flags.includes('a')));
    }
    const key=JSON.stringify([...groups].map(([name,ids])=>[name,ids.length,cfg.collapsedGroups.includes(name)]));
    if(bar.dataset.state===key)return;
    bar.dataset.state=key;bar.replaceChildren();
    for(const [name,ids] of groups){
        const collapsed=cfg.collapsedGroups.includes(name);
        const group=btn((collapsed?'▸ ':'▾ ')+name+' · '+ids.length,()=>{
            cfg.collapsedGroups=collapsed?cfg.collapsedGroups.filter(value=>value!==name):[...cfg.collapsedGroups,name];
            save();paintTabGroups();
        },bar);
        group.title=name;group.setAttribute('aria-expanded',String(!collapsed));
    }
}
const railOrder=[names[9],names[7],names[12],names[3],names[17],names[11],names[19],names[4],names[15],names[16],names[20],names[18],names[21],names[0],names[2],names[10],names[8],names[5],names[6],names[1],names[13]];
function render(){clearInterval(downloadTimer);rail.replaceChildren(el('strong',tr('Ayarlar','Settings')));for(let n of railOrder)btn(localLabel(n),()=>show(n),rail).classList.toggle('on',n===view);$('#desk h1').textContent=localLabel(view);body.replaceChildren();let t=current();if(!t)return;
if(view===names[0]||view===names[1]){let f=el('input','','filter');f.placeholder=view===names[0]?tr('Sekme, site veya grup ara'):tr('Komut ara');body.append(f);let box=el('div','','cards');body.append(box);
function paint(){box.replaceChildren();if(view===names[1]){for(let [n,fn] of Object.entries(actions))if(tr(n).toLocaleLowerCase(cfg.language).includes(f.value.toLocaleLowerCase(cfg.language)))btn(tr(n),fn,box);return}
for(let r of rows){let [id,flags,title,url]=r,g=groupName(url);if(!(title+url+g).toLowerCase().includes(f.value.toLowerCase()))continue;let c=el('div','','card');box.append(c);if(shots.has(id)){let img=new Image();img.src=shots.get(id);c.append(img)}btn(title==='New tab'?tr('Yeni sekme'):title,()=>act('select '+id),c);c.append(el('small',[host(url),g,flags.includes('s')?tr('Uyuyor'):''].filter(Boolean).join(' · ')));if(url){btn(tr('Grup'),()=>{let i=field(c,g,tr('Grup adı'));i.focus();i.onchange=()=>{cfg.groups[url]=i.value.trim().slice(0,60);save();paintTabGroups();paint()}},c);if(!flags.includes('a'))btn(tr('Yan yana'),()=>act('split '+id),c)}}}paint();f.oninput=paint;f.onkeydown=e=>{if(e.key==='Enter')box.querySelector('button')?.click()};f.focus();if(view===names[0]){
    btn(tr('Tek bölmeye dön'),()=>act('split '+t[0]));
    btn(tr('Yinelenen sekmeleri kapat','Close duplicate tabs'),()=>{
        if(confirm(tr('Aynı adrese sahip yinelenen sekmeler kapatılsın mı?','Close duplicate tabs with the same address?')))act('tab-deduplicate');
    });
}return}
if(view===names[2]){let d=line(),i=field(d,'',tr('Çalışma alanı adı'));btn(tr('Sekmeleri kaydet'),()=>{if(i.value.trim()){cfg.spaces[i.value.trim()]=rows.map(r=>r[3]).filter(Boolean);save();render()}},d);for(let [n,v] of Object.entries(cfg.spaces))btn(n+' · '+v.length,()=>openURLs(v));btn(tr('Önceki oturumu aç')+' · '+previous.length,()=>openURLs(previous));return}
if(view===names[3]){line(tr('İndirme bilgileri yükleniyor…'));send('transfers');downloadTimer=setInterval(()=>send('transfers'),1500);return}
if(view===names[15]){showTaskManager();return}
if(view===names[16]){showSiteHost();return}
if(view===names[17]){showPasswords();return}
if(view===names[18]){showReadingList();return}
if(view===names[19]){showPrivacyCenter();return}
if(view===names[20]){showProfiles();return}
if(view===names[21]){showShortcuts();return}
if(view===names[4]){line(perf||tr('İlk süreç ölçümü bekleniyor')).id='livePerf';line(tr('Sekmeler')+': '+rows.length+' · '+tr('Uyuyan sekme')+': '+rows.filter(r=>r[1].includes('s')).length);btn(tr('Sekme görev yöneticisi'),actions['Sekme görev yöneticisi']);btn(tr('Chromium görev yöneticisi'),actions['Chromium görev yöneticisi']);return}
if(view===names[5]){if(t[3]){line(tr('Sayfanın kaynak kayıtları yükleniyor…'));send('network')}else line(tr('Ağ kayıtlarını görmek için bir site açın.'));return}
if(view===names[6]){let a=el('textarea');a.placeholder=tr('Hızlı not…');a.value=cfg.notes;body.append(a);a.oninput=()=>{cfg.notes=a.value;save()};let d=line(),i=field(d,'',tr('Pano geçmişine eklemek için buraya yapıştırın'));i.onpaste=e=>{let v=e.clipboardData.getData('text/plain');if(v){cfg.clips=[v.slice(0,8000),...cfg.clips].slice(0,25);save();setTimeout(render)}};cfg.clips.forEach(v=>btn(v.slice(0,100),()=>{a.value+=v;a.oninput()}));return}
if(view===names[7]){
 const addRow=line(),titleIn=field(addRow,'',tr('Başlık (isteğe bağlı)','Title (optional)')),urlIn=field(addRow,'','https://…');
 btn(tr('Kısayol ekle','Add shortcut'),()=>{
  let raw=urlIn.value.trim();if(!raw)return;
  if(!/^https?:\/\//i.test(raw))raw='https://'+raw;
  addMark(raw,titleIn.value.trim());
  urlIn.value='';titleIn.value='';render();
 },addRow);
 btn(tr('Bu sayfayı kaydet'),()=>{
  const a=current();
  if(a?.[3]&&/^https?:\/\//i.test(a[3])){addMark(a[3],a[2],a[4]);render();}
 });
 btn(tr('Diğer tarayıcılardan aktar','Import from other browsers'),()=>show(names[9]));
 for(const raw of cfg.marks){
  const m=normMark(raw);if(!m)continue;
  let d=line();
  btn(m.title||host(m.url)||m.url,()=>act('open '+m.url),d);
  d.append(el('small',m.url));
  btn(tr('Kaldır'),()=>{removeMark(m.url);render()},d);
 }
 return;
}
if(view===names[8]){let h=host(t[3]);if(!h){line(tr('Site profili için bir web sayfası açın.'));return}let d=line(h),s=el('select');for(let z of [.75,1,1.25,1.5,2])s.add(new Option('%'+z*100,z));s.value=cfg.sites[h]||1;d.append(s);s.onchange=()=>{cfg.sites[h]=+s.value;save();send('zoom '+s.value)};btn(tr('Uyku istisnasını değiştir'),()=>act('exclude '+t[0]));return}
if(view===names[10]){line(host(t[3])||tr('Bir web sayfası açın'));for(let [k,n] of [['camera',tr('Kamera')],['mic',tr('Mikrofon')],['geo',tr('Konum')],['notifications',tr('Bildirimler')]]){let l=line(n);btn(tr('Engelle'),()=>send('permission '+k+' deny'),l);btn(tr('Varsayılan'),()=>send('permission '+k+' default'),l)}return}
if(view===names[11]){let store=line(),u=field(store,/^https:\/\/chromewebstore\.google\.com\/detail\//.test(t[3])?t[3]:'',tr('Chrome Web Mağazası bağlantısı'));btn(tr('Paketi getir'),()=>send('storefetch '+u.value),store);let info=line(tr('WebView2, paketlenmemiş Chromium eklentilerini yükler. manifest.json dosyasını seçin. Eklenti çalışırken klasörü yerinde tutun.'));info.id='extstatus';let l=line(),i=field(l,'',tr('Eklenti klasörünün tam yolu'));btn(tr('Dosya seç…'),()=>send('extpick'),l);btn(tr('Yükle'),()=>send('extprepare '+i.value),l);btn(tr('Listeyi yenile'),()=>send('extensions'));let list=el('div');list.id='extensions';body.append(list);send('extensions');return}
if(view===names[12]){
    const filter=el('input','','filter');filter.placeholder=tr('Geçmişte ara','Search history');body.append(filter);
    const list=el('div');body.append(list);
    function paint(){
        list.replaceChildren();
        const text=filter.value.toLocaleLowerCase();
        for(const entry of cfg.history.filter(entry=>(entry.title+' '+entry.url).toLocaleLowerCase().includes(text))){
            const row=el('div','','line');list.append(row);
            btn(entry.title||host(entry.url),()=>act('open '+entry.url),row);row.append(el('small',entry.url));
        }
        if(!list.childElementCount)list.textContent=tr('Geçmiş boş','No history');
    }
    filter.oninput=paint;paint();return;
}
if(view===names[13]){line(BRAND+' v'+(window.NegativeUpdater?.currentVersion||'1.5.0'));line(tr('Windows tarayıcısı · Saf Rust + Chromium (WebView2)','Windows browser · Pure Rust + Chromium (WebView2)'));const updRow=line(tr('Güncelleme','Updates'));const updSt=el('span','','upd-inline-status');updSt.id='negUpdInlineStatus';const updBtn=btn(tr('GitHub güncellemelerini denetle','Check GitHub for updates'),()=>window.NegativeUpdater?.checkManual(updBtn,updSt),updRow);updRow.append(updSt);btn(tr('GitHub sayfasını aç','Open GitHub repository'),()=>act('open https://github.com/sigmamen728-sudo/negative-browser'));return;}
const settingsSearch=settingsFilter();btn(tr('Dil ve Windows ayarları'),()=>welcome(false));const updLine=line(BRAND+' v'+(window.NegativeUpdater?.currentVersion||'1.5.0'));const updStatus=el('span','','upd-inline-status');updStatus.id='negUpdInlineStatus';const updCheckBtn=btn(tr('Güncellemeleri denetle','Check for updates'),()=>window.NegativeUpdater?.checkManual(updCheckBtn,updStatus),updLine);updLine.append(updStatus);browserSettings();let d=line(tr('Vurgu rengi'));const dots=el('div','','accent-dots');d.append(dots);for(let color of [ACCENT,'#60CDFF','#3DD6C6','#7FAEF5','#94E2D5','#88C0D0','#A1EFE4','#8EC07C','#69d9c1','#ed9cbd']){let b=btn('●',()=>{cfg.theme=color;apply();save();render()},dots);b.style.color=color;b.title=color;b.classList.toggle('active',(cfg.theme||'').toLowerCase()===color.toLowerCase())}btn(tr('Tema rengini sıfırla','Reset theme accent'),()=>{const def=getThemeDef();const pal=def.id==='classic'?null:(def.mode==='light'||(def.mode==='dual'&&cfg.light)?(def.light||def.dark):(def.dark||def.light));cfg.theme=pal?pal.accent:ACCENT;apply();save();render()},d);settingsSearch.focus()}
const localLabel=name=>I18n.text(cfg.language,name);
let lastZoom='',statistics='0|0|0';
const wordKeys={
 welcome:'Hoş geldiniz',lang:'Dil',desktop:'Masaüstü kısayolu oluştur',default:'Varsayılan tarayıcı ayarlarını aç',
 done:'Devam et',close:'Vazgeç',search:'Web’de arayın veya adres girin',web:'Web’de ara',
 tab:'Yeni sekme',quick:'Hızlı erişim',save:'Kısayol kaydet',pages:'Yüklenen sayfa',
 average:'Ortalama yükleme',sleep:'Uyuyan sekme',mail:'Posta Kutusu'
};
const language=(locale=cfg.language)=>Object.fromEntries(
    Object.entries(wordKeys).map(([key,label])=>[key,I18n.text(locale,label)])
);
const modes = [
    ['memory','En az RAM','Lowest RAM','Boşta kalan uygun sekmeleri 30 saniyeden itibaren uyutur.','Sleeps eligible idle tabs from 30 seconds.'],
    ['balanced','Dengeli','Balanced','Seçtiğin süreyi kullanır ve bellek baskısında daha erken uyutur.','Uses your sleep delay and sleeps earlier under pressure.'],
    ['speed','En hızlı','Fastest','Zamana bağlı sekme uykusunu kapatır.','Disables time-based tab sleep.'],
    ['capacity','En çok sekme','Most tabs','Bellek baskısı oluştuğunda uygun arka plan sekmelerini birlikte uyutur.','Sleeps eligible background tabs together under memory pressure.']
];
const tr = (turkish,english)=>I18n.text(cfg.language,turkish,english);
function settingsFilter(){
    const search=el('input','','filter');
    search.type='search';search.placeholder=tr('Ayarlarda ara','Search settings');
    search.setAttribute('aria-label',search.placeholder);body.append(search);
    search.oninput=()=>{
        const query=search.value.trim().toLocaleLowerCase(cfg.language);
        for(const row of body.children){
            if(row===search)continue;
            const label=(row.textContent+' '+[...row.querySelectorAll('input')].map(i=>i.placeholder).join(' ')).toLocaleLowerCase(cfg.language);
            row.classList.toggle('settings-filtered',!label.includes(query));
        }
    };
    return search;
}
function preferenceToggle(label,key,holder=body){
    const row=el('div','','line');holder.append(row);
    const title=el('label',label);
    const input=el('input');input.type='checkbox';input.checked=Boolean(cfg[key]);
    input.onchange=()=>{
        cfg[key]=input.checked;
        if(key==='saveHistory')send('jump-history '+Number(cfg.saveHistory));
        applySettings();save();
    };
    title.append(input);row.append(title);
}
function showProfiles(){
    if(cfg.privateWindow){line(tr('Profilleri normal pencereden yönetebilirsin.','Manage profiles from a regular window.'));return;}
    line(tr('Her profil ayrı geçmiş, yer işareti, şifre ve ayar kullanır.','Each profile has separate history, bookmarks, passwords, and settings.'));
    const row=line(),input=field(row,'',tr('Profil adı','Profile name'));
    input.maxLength=32;input.setAttribute('aria-label',tr('Profil adı','Profile name'));
    const open=()=>send('profile-open '+input.value);
    input.onkeydown=event=>{if(event.key==='Enter')open();};
    btn(tr('Profili aç veya oluştur','Open or create profile'),open,row);
    const status=line();status.id='profilesStatus';status.setAttribute('role','status');
    const list=el('div');list.id='profilesList';body.append(list);
    send('profiles-list');
}
function showShortcuts(){
    const commands=[
        ['Yeni sekme','Ctrl+T'],['Sekmeyi kapat','Ctrl+W'],['Yeni pencere','Ctrl+N'],
        ['Yeni gizli pencere','Ctrl+Shift+N'],['Dosya aç…','Ctrl+O'],['Sayfada bul','Ctrl+F'],
        ['Sekme ara','Ctrl+Shift+A'],['Komut paleti','Ctrl+K'],['Geçmiş','Ctrl+H'],
        ['İndirilenler','Ctrl+J'],['Yenile','Ctrl+R'],['Tam ekran','F11']
    ];
    for(const [title,keys] of commands){
        const row=line(tr(title));row.classList.add('shortcut-line');row.append(el('kbd',keys));
    }
    for(const [key,action] of Object.entries(cfg.keys)){
        const row=line(tr(action));row.classList.add('shortcut-line');row.append(el('kbd','Alt+'+key.toUpperCase()));
    }
}
function showReadingList(){
    if(cfg.privateWindow){line(tr('Okuma listesi normal pencerelerde kullanılabilir.','Reading list is available in regular windows.'));return;}
    const add=btn(tr('Bu sayfayı okuma listesine ekle','Add this page to reading list'),()=>{
        const [, ,title,url]=current()||[];
        if(!isSessionAddress(url))return;
        if(!cfg.readingList.some(entry=>entry.url===url)){
            cfg.readingList.unshift({url,title:title.slice(0,240),read:false});
            cfg.readingList=cfg.readingList.slice(0,100);
            save();
        }
        render();
    });
    add.disabled=!isSessionAddress(current()?.[3]);
    if(!cfg.readingList.length)line(tr('Okuma listesi boş.','The reading list is empty.'));
    for(const entry of cfg.readingList){
        const row=line();
        const open=btn(entry.title||host(entry.url),()=>act('open '+entry.url),row);
        open.title=entry.url;
        btn(entry.read?tr('Okunmadı olarak işaretle','Mark unread'):tr('Okundu olarak işaretle','Mark read'),()=>{
            entry.read=!entry.read;save();render();
        },row);
        btn(tr('Kaldır'),()=>{cfg.readingList=cfg.readingList.filter(item=>item!==entry);save();render();},row);
    }
}
function showPrivacyCenter(){
    preferenceToggle(tr('Reklam engelleyici','Ad blocker'),'blockAds');
    preferenceToggle(tr('İzleyici engelleyici','Tracker blocker'),'blockTrackers');
    preferenceToggle(tr('Gezinme geçmişi ve aramaları kaydet','Save browsing and search history'),'saveHistory');
    preferenceToggle(tr('Adres yazarken HTTPS ön bağlantısı','HTTPS preconnect while typing'),'preconnect');
    btn(tr('İzin merkezi'),()=>show(names[10]));
    btn(tr('Şifre yöneticisi'),()=>show(names[17]));
}
function browserSettings() {
    const toggle=preferenceToggle;
    function choice(label,key,options,type=String) {
        const row = line();
        const title=el('label',label),select=el('select');
        for(const [value,text] of options)select.add(new Option(text,value));
        select.value=cfg[key];
        select.onchange=()=>{cfg[key]=type(select.value);applySettings();save();if(key==='uiStyle')render();};
        title.append(select);row.append(title);
    }
    toggle(tr('Yer işaretleri çubuğu','Bookmarks bar'),'bookmarksBar');
    toggle(tr('Animasyonlar','Animations'),'motion');
    const turboWrap=el('div','','line theme-section turbo-card');
    const turboHead=el('div','','theme-section-head');
    turboHead.append(el('strong','⚡ '+tr('Turbo Mod (Maksimum Hız)','Turbo Mode (Maximum Speed)')),el('small',tr('Her şeyi en üst hız ayarlarına alır: yüksek CPU önceliği, bağlantı ön yükleme, anlık tepki','Maximizes speed: high CPU priority, hover prefetch, zero-delay UI, and aggressive optimizations')));
    turboWrap.append(turboHead);
    const turboBox=el('div','','glass-controls');
    function turboToggle(lbl,key,isMaster=false){
        const r=el('div','','glass-row');
        const c=el('input');c.type='checkbox';c.checked=!!cfg[key];
        c.onchange=()=>{
            cfg[key]=c.checked;
            if(isMaster&&c.checked){
                cfg.power='speed';cfg.blockAds=true;cfg.blockTrackers=true;cfg.preconnect=true;cfg.lazyImages=true;cfg.motion=false;
            }
            applySettings();save();if(isMaster)render();
        };
        const l=el('label');l.style.cssText='display:flex;align-items:center;justify-content:space-between;width:100%;gap:12px;cursor:pointer';
        l.append(el('span',lbl),c);r.append(l);turboBox.append(r);
    }
    turboToggle(tr('Turbo Modu Etkinleştir','Enable Turbo Mode'),'turboMode',true);
    turboToggle(tr('Yüksek CPU önceliği (Windows HIGH_PRIORITY)','High CPU priority (Windows HIGH_PRIORITY)'),'turboHighCpu');
    turboToggle(tr('Bağlantı üzerine gelince ön yükleme (Hover Prefetch)','Prefetch links on hover (DNS + TLS + Prefetch)'),'turboHoverPrefetch');
    turboToggle(tr('Sayfa animasyonlarını sıfırla (0ms tepki)','Disable page animations (0ms response)'),'turboNoPageAnim');
    turboToggle(tr('Harici web yazı tiplerini engelle (Ultra hızlı metin)','Block external web fonts (Ultra-fast text)'),'turboBlockFonts');
    turboWrap.append(turboBox);
    body.append(turboWrap);
    const engWrap=el('div','','line theme-section');
    const engHead=el('div','','theme-section-head');
    engHead.append(el('strong','⚙ '+tr('Tarayıcı Altyapısı (Motor Seçimi)','Browser Engine (Rendering Engine)')),el('small',tr('WebKit kullanılmaz. Chromium (tam eklenti + GPU), Bağımsız Chromium veya NEGATIVE Saf Rust Motoru arasında geçiş yapın.','Zero WebKit. Switch between Chromium (full extensions + GPU), Standalone Chromium folder, or NEGATIVE Pure Rust Engine.')));
    engWrap.append(engHead);
    const engBox=el('div','','glass-controls');
    const engRow=el('div','','glass-row');
    const engSel=el('select');
    for(const [v,a,b] of [
        ['chromium','Chromium (Blink + V8 · Tam Eklenti & GPU)','Chromium (Blink + V8 · Full Extensions & GPU)'],
        ['firefox','Firefox / Gecko Uyumluluk Profili (Eklentiler Çalışır)','Firefox / Gecko Compatibility Profile (Extensions Work)'],
        ['standalone','Bağımsız Chromium (Taşınabilir Motor Klasörü)','Standalone Chromium (Portable Engine Folder)'],
        ['rust','NEGATIVE Saf Rust Motoru (WinHTTP + Rust HTML · 0 JS)','NEGATIVE Pure Rust Engine (WinHTTP + Rust HTML · 0 JS)']
    ])engSel.add(new Option(tr(a,b),v));
    engSel.value=cfg.browserEngine||'chromium';
    engSel.onchange=()=>{cfg.browserEngine=engSel.value;applySettings();save();render();toast(tr('Tarayıcı altyapısı güncellendi','Browser engine updated'));};
    engRow.append(el('span',tr('Aktif altyapı','Active engine')),engSel);
    engBox.append(engRow);
    if((cfg.browserEngine||'chromium')==='standalone'){
        const dirRow=el('div','','glass-row');
        const dirIn=el('input');dirIn.value=cfg.standaloneEnginePath||'';dirIn.placeholder='C:\\...\\engine\\chromium (msedgewebview2.exe / chrome.exe)';
        dirIn.style.cssText='flex:1;min-width:180px';
        const saveDir=el('button',tr('Klasörü Kaydet','Save Folder'));
        saveDir.onclick=()=>{cfg.standaloneEnginePath=dirIn.value.trim();save();send('engine-set-dir '+cfg.standaloneEnginePath);};
        dirRow.append(dirIn,saveDir);
        engBox.append(dirRow);
    }
    engWrap.append(engBox);
    body.append(engWrap);
    choice(tr('Arama motoru','Search engine'),'searchEngine',[['google','Google'],['bing','Bing'],['duckduckgo','DuckDuckGo'],['brave','Brave'],['yandex','Yandex'],['startpage','Startpage'],['yahoo','Yahoo']]);
    choice(tr('Arayüz düzeni','Interface layout'),'uiLayout',[['classic',tr('Klasik','Classic')],['phi',tr('Basic','Basic')]]);
    toggle(tr('Ana sayfada arama motorunu aç (Google/DuckDuckGo vb.)','Use search engine as Home page (Google/DuckDuckGo, etc.)'),'engineHomePage');
    choice(tr('Pencere düğmeleri konumu','Window buttons position'),'winControlsSide',[['left',tr('Sol (macOS)','Left (macOS)')],['right',tr('Sağ (Windows)','Right (Windows)')]]);
    choice(tr('Görünüm','Appearance'),'appearanceMode',[['auto',tr('Otomatik (Sistem)','Auto (System)')],['dark',tr('Koyu','Dark')],['light',tr('Açık','Light')]],value=>{cfg.light=value==='light'?true:value==='dark'?false:systemPrefersLight();return value;});
    choice(tr('Arayüz stili','Interface style'),'uiStyle',UI_STYLES.map(([value,a,b])=>[value,tr(a,b)]));
    if(cfg.uiStyle==='liquid'){
    const glassWrap=el('div','','line theme-section');
    const glassHead=el('div','','theme-section-head');
    glassHead.append(el('strong',tr('Liquid Glass ayarları','Liquid Glass settings')),el('small',tr('Cam opaklığı ve köşe yuvarlaklığı','Glass opacity and corner roundness')));
    const glassBox=el('div','','glass-controls');
    function glassSlider(label,key,min,max,unit){
        const row=el('div','','glass-row');
        const wrap=el('div','','glass-slider-wrap');
        const input=el('input');
        input.type='range';input.min=String(min);input.max=String(max);input.value=String(cfg[key]);
        const out=el('output',cfg[key]+unit);
        input.oninput=()=>{cfg[key]=Number(input.value);out.textContent=cfg[key]+unit;applyTheme();};
        input.onchange=()=>{save();};
        wrap.append(input,out);
        row.append(el('span',label),wrap);
        glassBox.append(row);
    }
    glassSlider(tr('Cam opaklığı','Glass opacity'),'glassOpacity',0,75,'%');
    glassSlider(tr('Köşe yuvarlaklığı','Corner roundness'),'glassRadius',0,24,' px');
    const resetRow=el('div','','glass-row');
    btn(tr('Varsayılan cam ayarları','Reset glass settings'),()=>{
        cfg.glassOpacity=12;cfg.glassBackdrop='acrylic';cfg.glassBorder=14;cfg.glassRadius=14;cfg.glassTint='theme';
        cfg.glassShader=true;cfg.glassPreset='regular';cfg.glassRefraction=72;cfg.glassChroma=20;cfg.glassEdge=42;cfg.glassSpecular=48;cfg.glassFresnel=100;cfg.glassBlur=24;cfg.glassBevel=0;
        apply();save();render();
    },resetRow);
    glassBox.append(resetRow);
    glassWrap.append(glassHead,glassBox);
    body.append(glassWrap);
    }
    const themeWrap=el('div','','line theme-section');
    const themeHead=el('div','','theme-section-head');
    themeHead.append(el('strong',tr('Renk temaları','Color themes')),el('small',tr('Renk paleti ve görünüm seçin','Choose a color palette and look')));
    const themeGrid=el('div','','theme-grid');
    for(const item of COLOR_THEMES){
        const card=el('button','','theme-card');
        card.type='button';
        card.classList.toggle('active',cfg.colorTheme===item.id);
        const swatches=el('div','','theme-swatches');
        for(const hex of item.swatches){
            const dot=el('span','','theme-swatch');
            dot.style.background=hex;
            swatches.append(dot);
        }
        const badgeText=item.mode==='dual'?tr('Koyu / Açık','Dark / Light'):item.mode==='light'?tr('Açık','Light'):tr('Koyu','Dark');
        swatches.append(el('span',badgeText,'theme-badge'));
        card.append(swatches,el('span',item.name,'theme-name'),el('span',tr(item.descTr,item.descEn),'theme-desc'));
        card.onclick=()=>{
            cfg.colorTheme=item.id;
            if(item.mode==='light'){cfg.light=true;cfg.appearanceMode='light';}
            else if(item.mode==='dark'){cfg.light=false;cfg.appearanceMode='dark';}
            if(item.id==='classic'){
                cfg.theme=ACCENT;
            }else{
                const pal=(item.mode==='light'||(item.mode==='dual'&&cfg.light))?(item.light||item.dark):(item.dark||item.light);
                if(pal?.accent)cfg.theme=pal.accent;
                if(item.id==='liquid-glass'){cfg.uiStyle='liquid';cfg.glassShader=true;}
                else if(cfg.uiStyle==='classic'&&item.id==='fluent')cfg.uiStyle='fluent';
            }
            apply();save();render();
        };
        themeGrid.append(card);
    }
    themeWrap.append(themeHead,themeGrid);
    body.append(themeWrap);
    choice(tr('Performans modu','Performance mode'),'power',modes.map(([value,a,b])=>[value,tr(a,b)]));
    toggle(tr('Reklam engelleyici','Ad blocker'),'blockAds');
    toggle(tr('İzleyici engelleyici','Tracker blocker'),'blockTrackers');
    const importWrap=el('div','','line theme-section');
    const importHead=el('div','','theme-section-head');
    importHead.append(el('strong',tr('Diğer tarayıcılardan veri aktar','Import data from other browsers')),el('small',tr('Yer işaretleri, geçmiş, eklentiler, hesap bilgisi ve şifreler','Bookmarks, history, extensions, account info, and passwords')));
    const checks=el('div','','import-checks');
    let impBm=true,impHist=true,impExt=true;
    for(const [label,getter,setter] of [
        [tr('Yer işaretleri ve kısayollar','Bookmarks & shortcuts'),()=>impBm,v=>impBm=v],
        [tr('Gezinme geçmişi','Browsing history'),()=>impHist,v=>impHist=v],
        [tr('Eklentiler (Plugins)','Extensions (Plugins)'),()=>impExt,v=>impExt=v]
    ]){
        const l=el('label'),c=el('input');c.type='checkbox';c.checked=getter();
        c.onchange=()=>setter(c.checked);
        l.append(c,document.createTextNode(label));checks.append(l);
    }
    const importList=el('div');importList.id='importBrowsersList';
    const importStatusEl=el('small',importStatus);importStatusEl.id='importStatusText';
    const paintImportList=()=>{
        importList.replaceChildren();
        if(!detectedBrowsers.length){
            importList.append(el('small',tr('Kurulu tarayıcılar taranıyor veya bulunamadı.','Scanning installed browsers or none found.')));
        }else{
            for(const b of detectedBrowsers){
                const card=el('div','','import-browser-card');
                const meta=el('div','','import-browser-meta');
                meta.append(el('strong',b.name));
                const details=[
                    b.bookmarks?b.bookmarks+' '+tr('yer işareti','bookmarks'):'',
                    b.extensions?b.extensions+' '+tr('eklenti','extensions'):'',
                    b.history?tr('geçmiş','history'):'',
                    b.email||b.account||''
                ].filter(Boolean).join(' · ');
                meta.append(el('small',details||tr('Profil algılandı','Profile detected')));
                const go=btn(tr('Verileri aktar','Import data'),()=>{
                    importStatus=tr('Aktarılıyor…','Importing…');
                    importStatusEl.textContent=importStatus;
                    send('import-run '+b.id+' '+(impBm?1:0)+' '+(impHist?1:0)+' '+(impExt?1:0));
                },card);
                card.prepend(meta);
                importList.append(card);
            }
        }
    };
    paintImportList();
    const extraActions=el('div','','import-actions');
    btn(tr('Tarayıcıları yeniden tara','Rescan browsers'),()=>send('import-scan'),extraActions);
    btn(tr('HTML yer işaretleri aktar…','Import HTML bookmarks…'),()=>send('import-bookmarks-file'),extraActions);
    btn(tr('CSV şifre dosyası aktar…','Import CSV passwords…'),()=>send('import-passwords-csv'),extraActions);
    const note=el('small',tr('Not: Chrome/Edge şifrelerini aktarmak için diğer tarayıcıda Ayarlar › Şifreler › Dışa aktar (CSV) dosyasını seçebilirsiniz. Aktarılan yer işaretleri hem URL çubuğu altında hem ana sayfada görünür.','Note: To import Chrome/Edge passwords, export a CSV from Settings › Passwords › Export and select it above. Imported bookmarks appear both under the URL bar and on the Home page.'));
    importWrap.append(importHead,checks,importList,importStatusEl,extraActions,note);
    body.append(importWrap);
    if(!detectedBrowsers.length)send('import-scan');
    btn(tr('Geçmişi ve arama terimlerini temizle','Clear history and search terms'),()=>{cfg.history=[];cfg.queries=[];send('jump-clear');save();refreshHints();toast(tr('Geçmiş temizlendi','History cleared'));});
}
let lastJumpConfig='';
function applySettings() { syncBraveState();
    applyTheme();
    document.body.classList.toggle('no-bookmarks',!cfg.bookmarksBar);
    document.body.classList.toggle('silent',!cfg.motion);
    document.body.classList.toggle('wc-right',cfg.winControlsSide==='right');
    const curLayout=cfg.uiLayout==='phi'?'phi':'classic';
    document.body.dataset.layout=curLayout;
    send('layout '+curLayout);
    send('enginehome '+Number(!!cfg.engineHomePage));
    send('engine '+(cfg.browserEngine||'chromium'));
    if(window.__negLayoutSync)window.__negLayoutSync(curLayout,cfg.language||'tr');
    $('#bookmarks').hidden=!cfg.bookmarksBar;
    $('#ramButton').hidden=!cfg.memoryBadge;
    for(const [id,key] of [['homeButton','showHomeButton'],['downloadsButton','showDownloadsButton'],['extensionsButton','showExtensionsButton'],['statisticsButton','showStatisticsButton']]){
        $('#'+id).hidden=!cfg[key];
    }
    $('#stats').hidden=!cfg.showStats;
    send('bookmarks '+Number(cfg.bookmarksBar));
    send('searchengine '+(cfg.searchEngine||'google'));
    if(window.__syncSearchEngineUI)window.__syncSearchEngineUI();
    send('powermode '+cfg.power);
    send('delay '+cfg.sleepDelay);
    send('ramlimit '+cfg.ramLimit);
    send('tablimit '+cfg.tabLimit);
    send('speedoptions '+(Number(cfg.blockAds)+2*Number(cfg.blockTrackers))+' '+Number(cfg.lazyImages)+' '+Number(cfg.preconnect));
    send('turbo '+Number(!!cfg.turboMode)+' '+Number(!!cfg.turboHighCpu)+' '+Number(!!cfg.turboHoverPrefetch)+' '+Number(!!cfg.turboNoPageAnim)+' '+Number(!!cfg.turboBlockFonts));
    document.body.classList.toggle('turbo-on',!!cfg.turboMode);
    const tbBtn=$('#turboButton');
    if(tbBtn){
        tbBtn.classList.toggle('on',!!cfg.turboMode);
        tbBtn.title=tr('Turbo Mod (Maksimum Hız)','Turbo Mode (Maximum Speed)')+(cfg.turboMode?' · ON':'');
        tbBtn.onclick=()=>{
            cfg.turboMode=!cfg.turboMode;
            if(cfg.turboMode){cfg.power='speed';cfg.blockAds=true;cfg.blockTrackers=true;cfg.preconnect=true;cfg.lazyImages=true;cfg.motion=false;}
            applySettings();save();if(!center.hidden)render();
            toast(cfg.turboMode?('⚡ '+tr('Turbo Mod Açık','Turbo Mode Enabled')):tr('Turbo Mod Kapalı','Turbo Mode Disabled'));
        };
    }
    send('sampleperiod '+cfg.samplePeriod);
    send('background '+Number(cfg.backgroundJobs));
    send('password-autosave '+Number(cfg.passwordAutosave&&!cfg.privateWindow));
    if(ready&&!cfg.privateWindow){
        const jumpConfig=Number(cfg.saveHistory)+' '+cfg.language;
        if(jumpConfig!==lastJumpConfig){lastJumpConfig=jumpConfig;send('jump-config '+jumpConfig);}
    }
    refreshHints();
}
function adjustZoom(change) {
    const hostname = host(current()?.[3]);
    if(!hostname)return;
    const value=change===0?1:Math.max(.5,Math.min(2.5,Math.round(((cfg.sites[hostname]||1)+change)*100)/100));
    cfg.sites[hostname]=value;
    send('zoom '+value);save();
}
function publishTabMenu(id){
    const tab=rows.find(row=>row[0]===id);
    if(!tab){send('extpopup-close');return;}
    const [,flags,,url]=tab;
    const pinned=flags.includes('p'),asleep=flags.includes('s');
    const entries=[
        ['Sekmeyi çoğalt','duplicate'],
        [pinned?'Sabitlemeyi kaldır':'Sekmeyi sabitle','pin'],
        [asleep?'Sekmeyi uyandır':'Sekmeyi uyut',asleep?'wake':'sleep',!asleep&&(flags.includes('a')||pinned)],
        [flags.includes('x')?'Siteyi uyutmaya dahil et':'Siteyi uyutmadan hariç tut','exclude',!url],
        ['Sekmeyi kapat','close',flags.includes('k')]
    ].map(([title,command,disabled])=>({title:tr(title),command,disabled:!!disabled}));
    send('tab-menu-state '+JSON.stringify({title:tr('Sekme menüsü'),tabId:id,entries,language:cfg.language,light:cfg.light,themePalette:activeThemePalette(),uiStyle:cfg.uiStyle}));
}
let menuActions=[];
function publishBrowserMenu(){
    const entries=[];
    menuActions=[];
    const item=(title,run,shortcut='')=>{
        const index=menuActions.push(run)-1;
        entries.push({title,index,shortcut});
    };
    const divider=title=>entries.push({title,divider:true});
    const direct=(title,cmd,key)=>item(title,()=>send(cmd),key);
    direct(tr('Yeni sekme','New tab'),'new','Ctrl+T');
    direct(tr('Yeni gizli pencere','New private window'),'window private','Ctrl+Shift+N');
    divider('');
    item(tr('Yer işaretleri','Bookmarks'),()=>show(names[7]));
    item(tr('Geçmiş','History'),()=>show(names[12]),'Ctrl+H');
    item(tr('İndirilenler','Downloads'),()=>show(names[3]),'Ctrl+J');
    item(tr('Eklentiler','Extensions'),showExtensions);
    divider('');
    const zoom=Math.round((cfg.sites[host(current()?.[3])]||1)*100);
    item(tr('Yakınlaştır','Zoom in')+' ('+zoom+'%)',()=>adjustZoom(.1));
    item(tr('Uzaklaştır','Zoom out'),()=>adjustZoom(-.1));
    direct(tr('Tam ekran','Fullscreen'),'fullscreen','F11');
    divider('');
    item(tr('Ayarlar','Settings'),()=>show(names[9]));
    direct(tr('Çıkış','Exit'),'quit');
    send('menu-state '+JSON.stringify({title:tr('Menü','Menu'),entries,language:cfg.language,light:cfg.light,themePalette:activeThemePalette(),uiStyle:cfg.uiStyle}));
}
$('#ramButton').onclick=()=>show(names[4]);


const stats=el('section');stats.id='stats';$('main').append(stats);
function paintStats(value){
    statistics=value||statistics;
    const [pages,total,sleeping]=statistics.split('|').map(Number);
    const t=language();
    stats.replaceChildren();
    for(const [label,value] of [[t.pages,pages],[t.average,pages?Math.round(total/pages)+' ms':'—'],[t.sleep,sleeping]]){
        const box=el('div');
        box.append(el('strong',value),el('small',label));
        stats.append(box);
    }
}
function applyLanguage(){
    const t=language();
    document.documentElement.lang=cfg.language;
    const dateEl=$('.date');
    if(dateEl)try{dateEl.textContent=new Intl.DateTimeFormat(cfg.language,{weekday:'long',month:'long',day:'numeric'}).format(new Date());}catch{}
    const shBtn=$('#shieldsButton');
    if(shBtn){shBtn.title=tr('NEGATIVE Kalkanlar','NEGATIVE Shields');shBtn.setAttribute('aria-label',shBtn.title);}
    for(const [id,lbl] of [['winClose','Kapat'],['winMin','Küçült'],['winMax','Ekranı kapla']]){
        const b=document.getElementById(id);if(b){b.title=tr(lbl);b.setAttribute('aria-label',b.title);}
    }
    if(window.__negLayoutSync)window.__negLayoutSync(cfg.uiLayout||'classic',cfg.language||'tr');
    address.placeholder=t.search;
    $('#homeButton').title=tr('Ana sayfa','Home');$('#homeButton').setAttribute('aria-label',tr('Ana sayfa','Home'));
    homeSearch.placeholder=t.web;
    if(window.__syncSearchEngineUI)window.__syncSearchEngineUI();
    $('.hero h1').textContent=t.tab;
    $('main h2').textContent=t.quick;
    for(const [selector,label] of [['[data-c=back]','Geri'],['[data-c=forward]','İleri'],['[data-c=reload]','Yenile'],['.search button','Ara']]){
        const control=$(selector);
        control.title=tr(label);
        control.setAttribute('aria-label',control.title);
    }
    $('.deskbar button').setAttribute('aria-label',tr('Kapat'));
    if($('.private-label'))$('.private-label').textContent=tr('Gizli pencere');
    const store=$('#storebutton');
    if(store)store.textContent=BRAND+' · '+tr('Eklentiyi ekle');
    if($('#ramButton'))$('#ramButton').title=memoryLabel();
    $('#add').title=t.tab;
    $('#saveSite').title=t.save;
    $('#saveSite').textContent='☆ '+t.save;
    if($('#mail'))$('#mail').textContent=t.mail;
    $('#settings').title=tr('Menü','Menu');$('#settings').setAttribute('aria-label',$('#settings').title);
    for(const [id,name] of [['extensionsButton',names[11]],['downloadsButton',names[3]],['statisticsButton',names[14]]]){
        const button=document.getElementById(id);
        button.title=localLabel(name);
        button.setAttribute('aria-label',button.title);
    }
    const launchBtn=$('.launch');if(launchBtn)launchBtn.remove();
    document.querySelectorAll('#tabs button').forEach((tab,index)=>{
        if(rows[index]?.[2]==='New tab')tab.children[1].textContent=t.tab;
    });
    const dockItems=[names[9],names[7],names[12],names[3]];
    document.querySelectorAll('.dock-label').forEach((label,i)=>{if(dockItems[i])label.textContent=localLabel(dockItems[i]);});
    $('.date').textContent=new Intl.DateTimeFormat(cfg.language,{weekday:'long',month:'long',day:'numeric'}).format(new Date());
    paintStats();
}
function normMark(entry){
    if(!entry)return null;
    if(typeof entry==='string'){
        if(!/^https?:\/\//i.test(entry))return null;
        return {url:entry,title:host(entry)||entry,icon:''};
    }
    if(typeof entry==='object'&&typeof entry.url==='string'&&/^https?:\/\//i.test(entry.url)){
        return {url:entry.url,title:(entry.title||'').trim()||host(entry.url)||entry.url,icon:entry.icon||''};
    }
    return null;
}
function faviconFor(url,icon=''){
    if(icon&&/^(https:\/\/|data:image\/png;base64,)/.test(icon))return icon;
    const h=host(url);
    return h?'https://www.google.com/s2/favicons?sz=32&domain='+encodeURIComponent(h):'';
}
function addMark(url,title='',icon=''){
    if(!/^https?:\/\//i.test(url||''))return false;
    const cleanTitle=(title||'').trim().slice(0,120)||host(url)||url;
    const existing=cfg.marks.findIndex(m=>normMark(m)?.url===url);
    const item={url,title:cleanTitle,icon:icon||''};
    if(existing>=0)cfg.marks[existing]=item;
    else cfg.marks.push(item);
    save();renderBookmarks();
    return true;
}
function removeMark(url){
    cfg.marks=cfg.marks.filter(m=>normMark(m)?.url!==url);
    save();renderBookmarks();
}
function makeFavImg(url,icon=''){
    const src=faviconFor(url,icon);
    if(!src)return null;
    const img=new Image();
    img.src=src;img.alt='';img.referrerPolicy='no-referrer';
    img.onerror=()=>{img.remove();};
    return img;
}
let homeMarksExpanded=false;
function renderHomeLinks(){
    const box=$('.links');
    if(!box)return;
    box.replaceChildren();
    const saved=cfg.marks.map(normMark).filter(Boolean);
    const items=saved.length?(homeMarksExpanded?saved:saved.slice(0,12)):[
        {title:'Google',url:'https://google.com',icon:''},
        {title:'YouTube',url:'https://youtube.com',icon:''},
        {title:'GitHub',url:'https://github.com',icon:''},
        {title:'Wikipedia',url:'https://wikipedia.org',icon:''}
    ];
    for(const item of items){
        const b=document.createElement('button');
        const img=makeFavImg(item.url,item.icon);
        if(img)b.append(img);
        b.append(el('span',item.title||host(item.url)));
        b.title=item.url;
        b.onclick=()=>send('go '+item.url);
        if(saved.length){
            b.oncontextmenu=e=>{
                e.preventDefault();
                if(confirm(tr('Kısayol kaldırılsın mı?')))removeMark(item.url);
            };
        }
        box.append(b);
    }
    if(saved.length>12){
        const more=document.createElement('button');
        more.className='add-shortcut';
        more.textContent=homeMarksExpanded?(tr('Daha az göster','Show less')+' ▴'):(tr('Daha fazla göster','Show more')+' ('+(saved.length-12)+') ▾');
        more.onclick=()=>{homeMarksExpanded=!homeMarksExpanded;renderHomeLinks();};
        box.append(more);
    }
    const addBtn=document.createElement('button');
    addBtn.className='add-shortcut';
    addBtn.textContent='+ '+tr('Kısayol ekle','Add shortcut');
    addBtn.onclick=()=>{
        const raw=prompt(tr('Site adresi (ör. youtube.com)','Site address (e.g. youtube.com)'));
        if(!raw||!raw.trim())return;
        let u=raw.trim();
        if(!/^https?:\/\//i.test(u))u='https://'+u;
        const name=prompt(tr('Kısayol adı (isteğe bağlı)','Shortcut name (optional)'),host(u))||'';
        if(addMark(u,name))toast(tr('Kısayol kaydedildi.'));
    };
    box.append(addBtn);
}
let overflowMarks=[];
function closeBookmarksOverflow(){
    const menu=$('#bookmarksOverflow');
    if(menu)menu.hidden=true;
}
function updateBookmarksOverflow(){
    const holder=$('#bookmarkItems'),moreBtn=$('#bookmarksMore');
    if(!holder||!moreBtn)return;
    const btns=[...holder.children];
    for(const b of btns)b.classList.remove('bm-hidden');
    moreBtn.hidden=true;
    overflowMarks=[];
    if(!btns.length)return;
    const avail=holder.clientWidth;
    if(avail<=0)return;
    let used=0,cut=-1;
    for(let i=0;i<btns.length;i++){
        const w=btns[i].offsetWidth+4;
        if(used+w>avail){cut=i;break;}
        used+=w;
    }
    if(cut>=0){
        moreBtn.hidden=false;
        const availWithBtn=holder.clientWidth;
        used=0;cut=btns.length;
        for(let i=0;i<btns.length;i++){
            const w=btns[i].offsetWidth+4;
            if(used+w>availWithBtn){cut=i;break;}
            used+=w;
        }
        for(let i=cut;i<btns.length;i++){
            btns[i].classList.add('bm-hidden');
            const m=normMark(cfg.marks[Number(btns[i].dataset.idx)]);
            if(m)overflowMarks.push(m);
        }
        moreBtn.title=tr('Diğer yer işaretleri','More bookmarks')+' ('+overflowMarks.length+')';
    }
}
function publishBookmarksMenu(){
    menuActions=[];
    const entries=overflowMarks.map(item=>{
        const index=menuActions.push(()=>send('go '+item.url))-1;
        return {
            title:item.title||host(item.url)||item.url,
            index,
            shortcut:'',
            icon:faviconFor(item.url,item.icon)
        };
    });
    send('menu-state '+JSON.stringify({
        title:tr('Diğer yer işaretleri','More bookmarks')+' ('+entries.length+')',
        entries,
        language:cfg.language,
        light:cfg.light,
        themePalette:activeThemePalette(),
        uiStyle:cfg.uiStyle
    }));
}
$('#bookmarksMore').onclick=e=>{
    e.stopPropagation();
    send('bookmarks-more-open');
};
document.addEventListener('pointerdown',e=>{
    const menu=$('#bookmarksOverflow');
    if(menu&&!menu.hidden&&!menu.contains(e.target)&&!e.target.closest('#bookmarksMore'))closeBookmarksOverflow();
});
document.addEventListener('keydown',e=>{if(e.key==='Escape')closeBookmarksOverflow();});
window.addEventListener('resize',updateBookmarksOverflow);
function renderBookmarks(){
    const holder=$('#bookmarkItems');
    holder.replaceChildren();
    cfg.marks.forEach((raw,idx)=>{
        const item=normMark(raw);
        if(!item)return;
        const shortcut=btn('',()=>send('go '+item.url),holder);
        shortcut.dataset.idx=String(idx);
        const img=makeFavImg(item.url,item.icon);
        if(img)shortcut.append(img);
        shortcut.append(el('span',item.title||host(item.url)));
        shortcut.title=item.title+' — '+item.url;
        shortcut.oncontextmenu=e=>{
            e.preventDefault();
            if(confirm(tr('Kısayol kaldırılsın mı?'))){
                removeMark(item.url);
            }
        };
    });
    renderHomeLinks();
    requestAnimationFrame(updateBookmarksOverflow);
}
$('#saveSite').onclick=()=>{
    const a=current();
    const url=a?.[3];
    if(!/^https?:\/\//i.test(url||'')){
        toast(tr('Önce bir web sitesi açın.'));return;
    }
    addMark(url,a[2],a[4]);
    toast(tr('Kısayol kaydedildi.'));
};
function showLaunchIntro(){
    if(!cfg.launchIntro||!cfg.motion||matchMedia('(prefers-reduced-motion: reduce)').matches)return;
    const intro=el('div',BRAND,'launch-intro');
    intro.dataset.launchIntro='';
    intro.setAttribute('aria-hidden','true');
    document.body.append(intro);
    intro.addEventListener('animationend',()=>intro.remove(),{once:true});
    setTimeout(()=>intro.remove(),500);
}
let crabIntroPlayed=false;
function startFirstRun(){
    if(cfg.onboarded||crabIntroPlayed)return;
    crabIntroPlayed=true;
    if(window.NegativeCrabIntro)window.NegativeCrabIntro.play(()=>welcome(true));
    else welcome(true);
}
function welcome(first){
    const dialog=$('#welcome');
    if(dialog?.open)return;
    const box=el('dialog');box.id='welcome';document.body.append(box);
    send('overlay');
    const select=el('select');
    for(const [locale,label] of Object.entries(I18n.languages))select.add(new Option(label,locale));
    select.value=cfg.language;
    const styleSel=el('select');
    const layoutSel=el('select');
    const engineSel=el('select');
    const powerSel=el('select');
    const adBlock=el('input'),shortcut=el('input'),defaultBrowser=el('input');
    adBlock.type=shortcut.type=defaultBrowser.type='checkbox';
    adBlock.checked=cfg.blockAds&&cfg.blockTrackers;
    const quickThemes=['classic','fluent','oled','deep-tide','glacier','catppuccin-mocha'];
    function paint(){
        const loc=select.value;
        const L=(a,b)=>I18n.text(loc,a,b);
        const t=language(loc);
        box.lang=loc;
        styleSel.replaceChildren();
        for(const [val,a,b] of UI_STYLES)styleSel.add(new Option(L(a,b),val));
        styleSel.value=cfg.uiStyle;
        layoutSel.replaceChildren();
        for(const [val,a,b] of [['classic','Klasik','Classic'],['phi','Basic','Basic']])layoutSel.add(new Option(L(a,b),val));
        layoutSel.value=cfg.uiLayout==='phi'?'phi':'classic';
        engineSel.replaceChildren();
        for(const [val,lbl] of [['google','Google'],['bing','Bing'],['duckduckgo','DuckDuckGo'],['brave','Brave'],['yandex','Yandex'],['startpage','Startpage'],['yahoo','Yahoo']])engineSel.add(new Option(lbl,val));
        engineSel.value=cfg.searchEngine||'google';
        powerSel.replaceChildren();
        for(const [val,a,b] of modes)powerSel.add(new Option(L(a,b),val));
        powerSel.value=cfg.power;

        const langRow=el('label',t.lang);langRow.append(select);
        const layoutRow=el('label',L('Arayüz düzeni','Interface layout'));layoutRow.append(layoutSel);
        const engineRow=el('label',L('Arama motoru','Search engine'));engineRow.append(engineSel);
        const styleRow=el('label',L('Arayüz stili','Interface style'));styleRow.append(styleSel);
        const powerRow=el('label',L('Performans modu','Performance mode'));powerRow.append(powerSel);

        const swWrap=el('div','','w-swatches');
        for(const id of quickThemes){
            const item=COLOR_THEMES.find(x=>x.id===id);
            if(!item)continue;
            const b=el('button','','w-sw'+(cfg.colorTheme===id?' on':''));
            b.type='button';
            const dot=el('i');dot.style.background=item.swatches[2];
            b.append(dot,document.createTextNode(item.name));
            b.onclick=()=>{
                cfg.colorTheme=item.id;
                if(item.mode==='light'){cfg.light=true;cfg.appearanceMode='light';}
                else if(item.mode==='dark'){cfg.light=false;cfg.appearanceMode='dark';}
                const pal=item.id==='classic'?null:(item.dark||item.light);
                cfg.theme=pal?.accent||ACCENT;
                applyTheme();paint();
            };
            swWrap.append(b);
        }

        const adRow=el('label','','chk');adRow.append(adBlock,document.createTextNode(L('Reklam ve izleyici engelleyiciyi aç','Enable ad & tracker blocker')));
        const desktop=el('label','','chk');desktop.append(shortcut,document.createTextNode(t.desktop));
        const system=el('label','','chk');system.append(defaultBrowser,document.createTextNode(t.default));

        const actionsRow=el('div','','w-actions');
        const finish=(openImport)=>{
            cfg.language=select.value;
            cfg.uiStyle=styleSel.value;
            cfg.uiLayout=layoutSel.value;
            cfg.searchEngine=engineSel.value;
            cfg.power=powerSel.value;
            cfg.blockAds=adBlock.checked;
            cfg.blockTrackers=adBlock.checked;
            cfg.onboarded=true;
            apply();save();
            if(!center.hidden)render();
            syncExtensionPopup();
            send('setup '+Number(shortcut.checked)+' '+Number(defaultBrowser.checked));
            box.close();
            if(openImport)show(names[9]);
        };
        const go=btn(L('Başla','Get started'),()=>finish(false),actionsRow);go.className='w-primary';
        const imp=btn(L('Diğer tarayıcılardan veri aktar','Import from other browsers'),()=>finish(true),actionsRow);imp.className='w-sec';
        if(!first){const cl=btn(t.close,()=>box.close(),actionsRow);cl.className='w-sec';}

        box.replaceChildren(
            (()=>{const d=el('div','','w-head');const dots=el('div','','w-dots');dots.innerHTML='<i class="r"></i><i class="y"></i><i class="g"></i>';const left=el('div','','w-head-l');left.append(dots,el('h2',BRAND+' · '+t.welcome));d.append(left,el('span','v1.5.0 · 100% Rust','w-ver'));return d})(),
            el('p',L('Başlamadan önce dil, görünüm, tema ve performans tercihlerini seç.','Choose your language, appearance, theme, and performance preferences before starting.')),
            (()=>{const g=el('div','','w-grid');g.append(langRow,layoutRow,engineRow,styleRow);return g})(),swWrap,powerRow,(()=>{const c=el('div','','w-checks');c.append(adRow,desktop,system);return c})(),actionsRow
        );
    }
    select.onchange=()=>{paint();select.focus()};
    styleSel.onchange=()=>{cfg.uiStyle=styleSel.value;applyTheme();};
    box.oncancel=e=>{if(first)e.preventDefault()};
    box.onclose=()=>{box.remove();if(center.hidden)send('dismiss')};
    paint();box.showModal();
}


const hints=el('datalist');hints.id='address-hints';document.body.append(hints);
function refreshHints(){
    hints.replaceChildren();
    for(const input of [address,homeSearch]){
        if(cfg.suggestions)input.setAttribute('list',hints.id);else input.removeAttribute('list');
    }
    if(!cfg.suggestions)return;
    const values=new Map();
    for(const text of cfg.queries)values.set(text,tr('Önceki arama','Previous search'));
    for(const raw of cfg.marks){const m=normMark(raw);if(m)values.set(m.url,m.title||tr('Yer işareti','Bookmark'));}
    for(const entry of cfg.history)if(!values.has(entry.url))values.set(entry.url,entry.title);
    for(const url of cfg.keepSession?previous:[])if(!values.has(url))values.set(url,host(url));
    for(const [value,label] of [...values].slice(0,120)){
        const option=el('option');option.value=value;option.label=label;hints.append(option);
    }
}
address.addEventListener('input',event=>{
    if(!ready||!cfg.suggestions||cfg.privateWindow||event.isComposing||event.inputType!=='insertText')return;
    const typed=address.value;
    if(typed.length<2||/\s/.test(typed)||address.selectionEnd!==typed.length)return;
    const prefix=typed.toLowerCase();
    for(const candidate of [...cfg.marks.map(m=>normMark(m)?.url).filter(Boolean),...cfg.history.map(entry=>entry.url)]){
        if(!isSessionAddress(candidate))continue;
        const suggestion=prefix.includes('://')?candidate:candidate.replace(/^https?:\/\//i,'');
        if(suggestion.length>typed.length&&suggestion.toLowerCase().startsWith(prefix)){
            address.value=typed+suggestion.slice(typed.length);
            address.setSelectionRange(typed.length,suggestion.length);
            break;
        }
    }
});
for(const input of [address,homeSearch]){
    input.addEventListener('focus',refreshHints);
    input.form.addEventListener('submit',()=>{
        const query=input.value.trim().slice(0,512);
        if(!query||cfg.privateWindow||!cfg.saveHistory||/^(?:\w+:\/\/|[^\s]+\.[^\s]+$)/.test(query))return;
        cfg.queries=[query,...cfg.queries.filter(value=>value!==query)].slice(0,30);
        save();
    },true);
}
let lastHistoryUrl='',lastSessionAddress='';
let extensionStartupScheduled=false,tabLimitWarned=false,preconnectTimer;
function scheduleExtensions(){
    if(extensionStartupScheduled)return;
    extensionStartupScheduled=true;
    const load=()=>{if(extensionLoading)send(cfg.pins.length?'extensions':'extensions-startup');};
    if(window.requestIdleCallback)requestIdleCallback(load,{timeout:2400});
    else setTimeout(load,1200);
}
address.addEventListener('input',()=>{
    clearTimeout(preconnectTimer);
    const value=address.value.trim();
    const id=current()?.[0];
    if(!ready||!cfg.preconnect||cfg.privateWindow||!current()?.[3]||!value.includes('.')||/\s/.test(value))return;
    preconnectTimer=setTimeout(()=>{
        if(address.value.trim()===value&&current()?.[0]===id)send('preconnect '+id+' '+value);
    },500);
});
address.addEventListener('blur',()=>clearTimeout(preconnectTimer));
function isSessionAddress(url){
    return typeof url==='string'&&(url.startsWith('https://')||url.startsWith('http://'));
}
function saveActiveSession(tab){
    if(!ready||cfg.privateWindow||!cfg.keepSession)return;
    const address=tab?.[3];
    if(!isSessionAddress(address)||tab[1].includes('l')||!tab[5]||address===lastSessionAddress)return;
    lastSessionAddress=address;
    send('session-save '+address);
}
function recordHistory(active){
    const [,flags,title,url]=active||[];
    if(!ready||cfg.privateWindow||!cfg.saveHistory||!/^https?:\/\//.test(url||'')||flags.includes('l')||!title||title==='New tab'||url===lastHistoryUrl)return;
    lastHistoryUrl=url;
    cfg.history=[{url,title},...cfg.history.filter(entry=>entry.url!==url)].slice(0,80);
    clearTimeout(timer);timer=setTimeout(save,250);
}
let installedExtensions=[], extensionStatus='', extensionOffer=null, extensionLoading=true;
const pinnedBar=el('div');
pinnedBar.id='pinnedExtensions';
$('#extensionsButton').before(pinnedBar);

function toolbarExtensions(){
    const byId=new Map(installedExtensions.map(extension=>[extension.id,extension]));
    return [...new Set([...cfg.pins,...byId.keys()])]
        .filter(id=>!cfg.hiddenExtensions.includes(id)&&byId.get(id)?.enabled);
}
function syncExtensionPopup(){
    send('extpopup-state '+JSON.stringify({
        language:cfg.language,entries:installedExtensions,pins:toolbarExtensions(),
        status:extensionStatus,offer:extensionOffer,loading:extensionLoading,
        light:cfg.light,themePalette:activeThemePalette(),uiStyle:cfg.uiStyle
    }));
}
function updatePinnedExtensions(){
    pinnedBar.replaceChildren();
    for(const id of toolbarExtensions()){
        const extension=installedExtensions.find(item=>item.id===id&&item.enabled);
        if(!extension)continue;
        const icon=btn('',()=>send('extopen '+id),pinnedBar);
        icon.title=extension.name;
        icon.setAttribute('aria-label',extension.name);
        if(/^data:image\/png;base64,[a-z0-9+/=]+$/i.test(extension.icon)){
            const image=new Image();image.src=extension.icon;image.alt='';
            icon.append(image);
        }else icon.textContent=extension.name.slice(0,2).toUpperCase();
    }
}
function showExtensions(){
    send('extpopup-open');
    send('extensions');
}
function updateExtensionList(){
    const list=$('#extensions');
    if(!list)return;
    list.replaceChildren();
    if(!installedExtensions.length)list.textContent=tr('Yüklü eklenti yok.','No installed extensions.');
    for(const {id,enabled,name} of installedExtensions){
        btn(name+' · '+tr(enabled?'Devre dışı bırak':'Etkinleştir'),()=>send('exttoggle '+id),list);
        btn(tr('Kaldır'),()=>{if(confirm(tr('Kaldırmayı onayla')+': '+name))send('extremove '+id)},list);
    }
}
function handleExtensionMessage(data){
    if(data==='extpopup-sync'){
        syncExtensionPopup();
        return true;
    }
    if(data==='extpopup-manage'){
        show(names[11]);
        return true;
    }
    if(data.startsWith('ext-auto-pin:')){
        const id=data.slice(13).trim();
        if(id){
            cfg.hiddenExtensions=cfg.hiddenExtensions.filter(h=>h!==id);
            if(!cfg.pins.includes(id))cfg.pins=[...cfg.pins,id].slice(0,30);
            save();updatePinnedExtensions();syncExtensionPopup();
        }
        return true;
    }
    if(data.startsWith('ext-theme:')){
        const raw=data.slice(10).trim();
        if(raw==='clear'||!raw){window.__extTheme=null;}
        else{try{window.__extTheme=JSON.parse(raw);}catch{window.__extTheme=null;}}
        applyTheme();
        return true;
    }
    if(data.startsWith('extpopup-pin:')){
        const id=data.slice(13);
        if(installedExtensions.some(extension=>extension.id===id)){
            if(!cfg.hiddenExtensions.includes(id)){
                cfg.hiddenExtensions=[...cfg.hiddenExtensions,id];
                cfg.pins=cfg.pins.filter(pin=>pin!==id);
            }else{
                cfg.hiddenExtensions=cfg.hiddenExtensions.filter(hidden=>hidden!==id);
                cfg.pins=[...cfg.pins,id].slice(0,30);
            }
            save();updatePinnedExtensions();syncExtensionPopup();
        }
        return true;
    }
    if(data.startsWith('removeoffer:')){
        const id=data.slice(12);
        if(/^[a-p]{32}$/.test(id)){
            extensionStatus='';
            const name=installedExtensions.find(item=>item.id===id)?.name;
            extensionOffer={text:name||'',command:'extremove '+id,remove:true};
            syncExtensionPopup();
        }
        return true;
    }
    if(data.startsWith('storeoffer:')||data.startsWith('localoffer:')){
        const store=data.startsWith('storeoffer:');
        extensionStatus='';
        extensionOffer={text:data.slice(11),command:store?'storeinstall':'extapprove'};
        if(!store)send('extpopup-open');
        syncExtensionPopup();
        return true;
    }
    if(data.startsWith('extstatus:')){
        extensionOffer=null;
        extensionStatus=I18n.message(cfg.language,data.slice(10));
        const node=$('#extstatus');if(node)node.textContent=extensionStatus;
        syncExtensionPopup();
        return true;
    }
    if(data.startsWith('extlist:')){
        installedExtensions=new URLSearchParams(data.slice(8)).getAll('ext').map(row=>{
            const [id,enabled,name,icon='']=row.split('\t');
            return {id,enabled:enabled==='true',name,icon};
        });
        extensionLoading=false;
        updatePinnedExtensions();updateExtensionList();syncExtensionPopup();
        return true;
    }
    return false;
}


let memory={ram:'',cpu:'',count:'',privateOnly:false};
let recentLoads=[],failedLoads=0,statsRequest='';
const timingCache=new Map();
let captureWorker=null;
function downloadCapture(bytes,shot){
    const blob=new Blob([bytes],{type:shot?'image/png':'multipart/related'});
    const link=el('a');
    link.href=URL.createObjectURL(blob);
    link.download=BRAND+'-'+Date.now()+(shot?'.png':'.mhtml');
    link.click();
    setTimeout(()=>URL.revokeObjectURL(link.href),30000);
}
function saveBrowserCapture(data,shot){
    if(!shot){downloadCapture(data,false);return;}
    if(cfg.backgroundJobs){
        try{
            if(!captureWorker){
                const source=URL.createObjectURL(new Blob([
                    'self.onmessage=({data})=>{const bytes=Uint8Array.from(atob(data),c=>c.charCodeAt(0));self.postMessage(bytes.buffer,[bytes.buffer]);}'
                ],{type:'text/javascript'}));
                try{captureWorker=new Worker(source);}finally{URL.revokeObjectURL(source);}
                captureWorker.onmessage=({data})=>downloadCapture(data,true);
                captureWorker.onerror=()=>{captureWorker?.terminate();captureWorker=null;toast(tr('Görüntü hazırlanamadı.'));};
            }
            captureWorker.postMessage(data);
            return;
        }catch{captureWorker=null;}
    }
    downloadCapture(Uint8Array.from(atob(data),c=>c.charCodeAt(0)),true);
}

function updateRam(data){
    const [ram,cpu,count,scope]=data.slice(7).split('|');
    memory={ram,cpu,count,privateOnly:scope==='1'};
    perf=(ram?ram+' MiB':'—')+(cpu?' · CPU '+cpu+'%':'');
    $('#ramButton output').textContent=ram+' MiB';
    $('#ramButton').title=memoryLabel();
    if($('#livePerf'))$('#livePerf').textContent=perf;
}
function memoryLabel(){
    return memory.privateOnly
        ? tr('Tarayıcı ve Chromium süreçlerinin özel RAM’i','Private RAM of browser and Chromium processes')
        : tr('Tarayıcı ve Chromium süreçlerinin RAM’i','RAM of browser and Chromium processes');
}
const taskHeap=new Map();
let taskSignature='';
const mib=bytes=>(bytes/1048576).toFixed(1)+' MiB';
let hostingPath='',siteHostingRunning=false;
function showPasswords(){
    const setting=line(),label=el('label');
    const toggle=el('input');toggle.type='checkbox';
    toggle.checked=cfg.passwordAutosave&&!cfg.privateWindow;
    toggle.disabled=cfg.privateWindow;
    label.append(toggle,' '+tr('Şifre kaydetmeyi ve doldurmayı öner','Offer to save and fill passwords'));
    setting.append(label);
    toggle.onchange=()=>{cfg.passwordAutosave=toggle.checked;applySettings();save();};
    line(cfg.privateWindow
        ?tr('Gizli pencerede şifre kaydetme kapalıdır.','Password saving is off in private windows.')
        :tr('WebView2, desteklenen giriş sayfalarında şifreyi kaydetmeyi ve sonraki girişte doldurmayı önerir.',
            'WebView2 offers to save passwords on supported sign-in pages and fill them next time.'));
    if(!cfg.privateWindow){
        const tools=line();
        btn(tr('CSV şifre dosyası aktar…','Import CSV passwords…'),()=>send('import-passwords-csv'),tools);
        if(cfg.importedAccount)tools.append(el('small',tr('Aktarılan hesap','Imported account')+': '+cfg.importedAccount));
        const addRow=line(),siteIn=field(addRow,'',tr('Site (ör. github.com)','Site (e.g. github.com)')),userIn=field(addRow,'',tr('Kullanıcı adı / E-posta','Username / Email')),passIn=field(addRow,'',tr('Şifre','Password'));
        passIn.type='password';
        btn(tr('Ekle','Add'),()=>{
            if(!siteIn.value.trim()||!userIn.value.trim())return;
            cfg.passwords=[{name:siteIn.value.trim(),url:siteIn.value.trim(),user:userIn.value.trim(),pass:passIn.value},...(cfg.passwords||[])].slice(0,500);
            save();render();
        },addRow);
        const searchIn=el('input','','filter');searchIn.placeholder=tr('Şifrelerde ara','Search passwords');body.append(searchIn);
        const list=el('div');body.append(list);
        const paintPw=()=>{
            list.replaceChildren();
            const q=searchIn.value.trim().toLowerCase();
            const items=(cfg.passwords||[]).filter(p=>((p.name||'')+' '+(p.url||'')+' '+(p.user||'')).toLowerCase().includes(q));
            if(!items.length){list.append(el('small',tr('Kayıtlı/aktarılan şifre yok.','No saved/imported passwords yet.')));return;}
            for(const item of items){
                const row=el('div','','line pw-row');
                const meta=el('div','','pw-meta');
                meta.append(el('strong',item.name||host(item.url)||item.url),el('small',item.user+(item.url?' · '+item.url:'')));
                const acts=el('div','','pw-actions');
                let shown=false;
                const passBadge=el('small','••••••••');
                btn(tr('Göster','Show'),()=>{shown=!shown;passBadge.textContent=shown?(item.pass||'—'):'••••••••';},acts);
                btn(tr('Kullanıcıyı kopyala','Copy user'),()=>{navigator.clipboard?.writeText(item.user||'');toast(tr('Kopyalandı','Copied'));},acts);
                btn(tr('Şifreyi kopyala','Copy password'),()=>{navigator.clipboard?.writeText(item.pass||'');toast(tr('Kopyalandı','Copied'));},acts);
                btn(tr('Sil','Delete'),()=>{cfg.passwords=cfg.passwords.filter(x=>x!==item);save();paintPw();},acts);
                meta.append(passBadge);
                row.append(meta,acts);
                list.append(row);
            }
        };
        searchIn.oninput=paintPw;paintPw();
    }
}
function confirmHostStop(){
    confirmHostAction(tr('Site durdurulsun mu?','Stop the site?'),
        tr('Yerel önizleme ve varsa public bağlantı kapanacak. Sunucunun kullandığı RAM serbest bırakılacak.',
            'Local preview and any public link will stop. The server will release its memory.'),
        tr('Siteyi durdur','Stop site'),'host-stop');
}
function confirmHostAction(title,message,label,command){
    const dialog=el('dialog','','host-confirm');
    dialog.setAttribute('aria-labelledby','host-confirm-title');
    dialog.setAttribute('aria-describedby','host-confirm-message');
    const card=el('section','','host-confirm-card');
    const heading=el('h2',title);heading.id='host-confirm-title';
    const note=el('p',message);note.id='host-confirm-message';
    const buttons=el('div','','host-confirm-actions');
    const close=()=>{dialog.close();dialog.remove();};
    const cancel=btn(tr('Vazgeç','Cancel'),close,buttons);
    btn(label,()=>{close();send(command);},buttons).className='host-confirm-primary';
    card.append(heading,note,buttons);dialog.append(card);
    dialog.addEventListener('keydown',event=>{if(event.key==='Escape')event.stopPropagation();});
    dialog.addEventListener('cancel',event=>{event.preventDefault();close();});
    document.body.append(dialog);dialog.showModal();cancel.focus();
}
function showSiteHost(){
    line(tr('Yalnızca yayınlamak istediğin dosyaları içeren, index.html dosyalı bir klasör kullan.',
        'Use a folder containing index.html and only files you want to share.'));
    const controls=line(),folder=field(controls,hostingPath,'C:\\…\\site');
    folder.setAttribute('aria-label',tr('Site klasörü','Site folder'));
    folder.id='hostFolder';
    folder.oninput=()=>{hostingPath=folder.value;};
    btn(tr('Klasör seç…','Choose folder…'),()=>send('host-pick'),controls);
    const start=btn(tr('Yerelde başlat','Start locally'),()=>{
        if(!folder.value.trim()){folder.focus();return;}
        confirmHostAction(tr('Siteyi başlat?','Start the site?'),
            tr('Site açıkken bilgisayarın dosyalar için RAM ve işlemci kullanır. Siteyi başlatmak istiyor musun?',
                'While the site is running, your PC uses memory and CPU to serve its files. Do you want to start it?'),
            tr('Siteyi başlat','Start site'),'host-start '+folder.value);
    },controls);
    start.id='hostStartButton';
    const status=line();status.id='hostStatus';status.setAttribute('role','status');
    const links=el('div');links.id='hostLinks';body.append(links);
    line(tr('Public bağlantıyı bilen herkes yayınlanan dosyalara erişebilir. Public yayın için cloudflared gerekir.',
        'Anyone with the public link can access the published files. Public hosting requires cloudflared.'));
    send('host-status');
}
function paintSiteHost(data){
    const state=new URLSearchParams(data);
    siteHostingRunning=state.has('local')||state.has('pending');
    const status=$('#hostStatus'),links=$('#hostLinks');
    if(!status||!links)return;
    status.textContent=state.get('notice')||'';
    links.replaceChildren();
    const local=state.get('local'),publicUrl=state.get('public');
    const start=$('#hostStartButton');if(start)start.disabled=Boolean(local||state.has('pending'));
    if(local){
        const row=el('div',local,'line');links.append(row);
        btn(tr('Önizlemeyi aç','Open preview'),()=>act('open '+local),row);
        if(!state.has('tunnel'))btn(tr('Public bağlantı aç','Start public link'),()=>confirmHostAction(
            tr('Site internete açılsın mı?','Publish the site to the internet?'),
            tr('Bağlantıyı bilen herkes yayınlanan dosyalara erişebilir. Yayın açıkken bilgisayarın RAM, işlemci ve internet bağlantısı kullanır.',
                'Anyone with the link can access the published files. Publishing uses your PC’s memory, CPU, and internet connection.'),
            tr('Public bağlantı aç','Start public link'),'host-public'),row);
        if(state.has('tunnel'))btn(tr('Public bağlantıyı kapat','Stop public link'),()=>confirmHostAction(
            tr('Public bağlantı kapatılsın mı?','Stop the public link?'),
            tr('Paylaştığın bağlantı kapanacak. Bu bilgisayardaki yerel önizleme açık kalacak.',
                'The shared link will stop working. Local preview on this PC stays open.'),
            tr('Bağlantıyı kapat','Stop link'),'host-stop-public'),row);
    }
    if(publicUrl){
        const row=el('div',publicUrl,'line');links.append(row);
        const address=field(row,publicUrl,'');address.readOnly=true;
        btn(tr('Bağlantıyı kopyala','Copy link'),()=>{address.select();document.execCommand('copy');},row);
    }
    if(siteHostingRunning)btn(tr('Siteyi durdur','Stop site'),confirmHostStop,links);
}
function showTaskManager(){
    line(tr('Süreç RAM’i ve CPU için Chromium görev yöneticisini açın.'));
    btn(tr('Chromium görev yöneticisi'),actions['Chromium görev yöneticisi']);
    const refresh=btn(tr('Ölçümleri yenile'),()=>{
        taskHeap.clear();taskSignature='';
        paintTaskRows();
        refresh.disabled=true;
        setTimeout(()=>{refresh.disabled=false;},1200);
        for(const [id,flags,,url] of rows){
            if(url&&!flags.includes('s')&&!flags.includes('l'))send('heap '+id);
        }
    });
    const list=el('div');list.id='taskRows';body.append(list);
    refresh.click();
}
function paintTaskRows(){
    const list=$('#taskRows');
    if(!list)return;
    const signature=JSON.stringify(rows.map(r=>r.slice(0,4)));
    if(signature===taskSignature)return;
    taskSignature=signature;
    list.replaceChildren();
    for(const [id,flags,title,url] of rows){
        const row=el('div','','line task-row');
        const details=el('div','','task-details');
        const label=title==='New tab'?tr('Yeni sekme'):title;
        details.append(el('strong',label));
        if(url)details.append(el('small',host(url)||url));
        if(flags.includes('s'))details.append(el('small',tr('Uyuyor')));
        row.append(details);
        const metrics=el('div','','task-metrics');
        const bytes=taskHeap.get(id);
        const heap=el('small',tr('JS belleği')+' · '+(bytes===undefined?'—':mib(bytes)));
        heap.dataset.heap=id;
        metrics.append(heap);
        row.append(metrics);
        const close=btn(tr('Sekmeyi kapat'),()=>send('close '+id),row);
        close.setAttribute('aria-label',tr('Sekmeyi kapat')+' · '+label);
        close.disabled=flags.includes('k');
        if(close.disabled)close.title=tr('Sekme kilitli');
        list.append(row);
    }
}
function publishDownloadsPopup(){
    const items=window.NegativeDownloads?.items||[];
    send('downloads-state '+JSON.stringify({
        title:tr('İndirmeler','Downloads'),
        language:cfg.language,
        light:cfg.light,
        accent:cfg.theme,
        themePalette:activeThemePalette(),
        uiStyle:cfg.uiStyle,
        items
    }));
}
function publishStatistics(){
    const active=current();
    const [id,flags='',title='',url='',,load='',epoch='']=active||[];
    const loading=flags.includes('l');
    const cached=timingCache.get(id);
    const timings=!loading&&cached?.epoch===epoch?cached.values:null;
    send('stats-state '+JSON.stringify({
        language:cfg.language,light:cfg.light,accent:cfg.theme,themePalette:activeThemePalette(),uiStyle:cfg.uiStyle,
        title:title.slice(0,240),url:url.slice(0,1024),loading,sameDocument:flags.includes('d'),
        load,statistics,failedLoads,memory,recent:recentLoads.slice(-3).reverse(),timings
    }));
    const key=id+'|'+epoch;
    if((url.startsWith('http://')||url.startsWith('https://'))&&load!==''&&!loading&&cached?.epoch!==epoch&&statsRequest!==key){
        statsRequest=key;
        send('navtiming '+id+' '+epoch);
    }
}
$('#statisticsButton').onclick=()=>{statsRequest='';send('stats-open');};

$('#extensionsButton').onclick=showExtensions;
$('#downloadsButton').onclick=()=>{window.NegativeDownloads?.clearDone();send('downloads-open')};
$('#shieldsButton').onclick=()=>send('shields-open');
let blockedTotal=0;
function syncBraveState(){
    const dis=Array.isArray(cfg.shieldsDisabled)?cfg.shieldsDisabled:[];
    send('shields-disabled '+dis.join(','));
    send('fingerprint '+(cfg.fingerprintShield===false?'0':'1'));
    paintBraveToolbar();
}
function paintBraveToolbar(){
    const shBtn=$('#shieldsButton');
    const a=current(),h=host(a?.[3]||'');
    const siteOff=Boolean(h&&(cfg.shieldsDisabled||[]).includes(h.toLowerCase()));
    if(shBtn){
        shBtn.classList.toggle('sh-off',siteOff||(!cfg.blockAds&&!cfg.blockTrackers));
        const cnt=shBtn.querySelector('.sh-cnt');
        if(cnt)cnt.textContent=blockedTotal>0?(blockedTotal>999?'999+':String(blockedTotal)):'';
    }
    const nt=$('#braveNewTabStats');
    if(nt){
        const savedKb=Math.round(blockedTotal*48);
        const savedTxt=savedKb>=1024?((savedKb/1024).toFixed(1)+' MB'):(savedKb+' KB');
        nt.innerHTML='<div><strong>'+blockedTotal+'</strong><span>'+tr('Engellenen','Blocked')+'</span></div><div><strong>'+savedTxt+'</strong><span>'+tr('Veri Tasarrufu','Data Saved')+'</span></div>';
    }
}
function publishShieldsPopup(){
    const a=current(),h=host(a?.[3]||'').toLowerCase();
    const disabled=Array.isArray(cfg.shieldsDisabled)?cfg.shieldsDisabled:[];
    send('shields-state '+JSON.stringify({
        language:cfg.language,light:cfg.light,accent:cfg.theme,themePalette:activeThemePalette(),uiStyle:cfg.uiStyle,
        host:h,siteEnabled:Boolean(!h||!disabled.includes(h)),
        blocked:blockedTotal,blockAds:cfg.blockAds!==false,blockTrackers:cfg.blockTrackers!==false,
        fingerprint:cfg.fingerprintShield!==false,httpsOnly:Boolean(cfg.httpsOnly)
    }));
}
function handleBraveAction(raw){
    const [cmd]=raw.split(' ');
    const a=current(),h=host(a?.[3]||'').toLowerCase();
    if(cmd==='shield-site'&&h){
        const list=new Set(cfg.shieldsDisabled||[]);
        if(list.has(h))list.delete(h);else list.add(h);
        cfg.shieldsDisabled=[...list];applySettings();save();publishShieldsPopup();send('reload');
    }else if(cmd==='shield-ads'){cfg.blockAds=!cfg.blockAds;applySettings();save();publishShieldsPopup();}
    else if(cmd==='shield-trackers'){cfg.blockTrackers=!cfg.blockTrackers;applySettings();save();publishShieldsPopup();}
    else if(cmd==='shield-fp'){cfg.fingerprintShield=cfg.fingerprintShield===false?true:false;applySettings();save();publishShieldsPopup();}
    else if(cmd==='shield-https'){cfg.httpsOnly=!cfg.httpsOnly;applySettings();save();publishShieldsPopup();}
    else if(cmd==='shield-reader'){send('extpopup-close');send('reader');}
}
(()=>{const hero=$('.hero');if(hero&&!$('#braveNewTabStats')){const st=el('div','','brave-stats');st.id='braveNewTabStats';hero.append(st);}})();
$('.deskbar button').onclick=exit;
let dock=el('section','','toolshelf');$('main').append(dock);for(const [symbol,n] of [['⚙',names[9]],['★',names[7]],['◷',names[12]],['↧',names[3]]]){let b=btn('',()=>show(n),dock);b.append(el('i',symbol),el('span',localLabel(n),'dock-label'),el('small','↗'))}let clock=el('time');$('.hero').append(clock);function time(){clock.textContent=new Intl.DateTimeFormat(cfg.language,{hour:'2-digit',minute:'2-digit'}).format(new Date())}time();setInterval(()=>{if(!document.hidden&&!$('main').hidden)time()},60000);
let gesture;document.addEventListener('pointerdown',e=>{if(e.altKey)gesture=[e.clientX,e.clientY]});document.addEventListener('pointerup',e=>{if(gesture){let dx=e.clientX-gesture[0];if(Math.abs(dx)>60)send(dx>0?'forward':'back');gesture=null}});
document.addEventListener('keydown',e=>{if(e.key==='Escape'&&!center.hidden)exit();if(e.ctrlKey&&!e.altKey&&!e.shiftKey&&e.key===','){e.preventDefault();show(names[9]);return}if(e.ctrlKey&&!e.altKey&&e.shiftKey&&e.key.toLowerCase()==='e'){e.preventDefault();send(document.body.classList.contains('editor-open')?'editor-close':'editor-open');return}if(e.ctrlKey&&!e.altKey&&!e.shiftKey&&e.key.toLowerCase()==='f'){e.preventDefault();send('find-page')}if(e.ctrlKey&&e.key.toLowerCase()==='k'){e.preventDefault();show(names[1])}if(e.altKey&&cfg.keys[e.key.toLowerCase()]){e.preventDefault();actions[cfg.keys[e.key.toLowerCase()]]?.()}});
chrome.webview.addEventListener('message',({data})=>{if(data.startsWith('download-live:')){window.NegativeDownloads?.onUpdate(data.slice(14));return}if(data.startsWith('downloads-list:')){window.NegativeDownloads?.onList(data.slice(15));publishDownloadsPopup();return}if(data.startsWith('update-available:')){window.NegativeUpdater?.onAvailable(data.slice(17));return}if(data.startsWith('update-status:')){window.NegativeUpdater?.onStatus(data.slice(14));return}if(data==='editor-opened'){window.NegativeVisualEditor?.setOpen(true);return}if(data==='editor-closed'){window.NegativeVisualEditor?.setOpen(false);return}if(data.startsWith('editor-state:')){window.NegativeVisualEditor?.onState(data.slice(13));return}if(data.startsWith('wp-search-res:')){window.NegativeVisualEditor?.onWpSearch(data.slice(14));return}if(data.startsWith('host-state:')){paintSiteHost(data.slice(11));return}
if(data.startsWith('import-browsers:')){
    try{detectedBrowsers=JSON.parse(data.slice(16));}catch{detectedBrowsers=[];}
    if(!center.hidden&&view===names[9])render();
    return;
}
if(data.startsWith('import-done:')){
    try{
        const res=JSON.parse(data.slice(12));
        let bmAdded=0,histAdded=0;
        for(const b of (res.bookmarks||[])){
            if(b?.url&&/^https?:\/\//i.test(b.url)&&!cfg.marks.some(m=>normMark(m)?.url===b.url)){
                cfg.marks.push({url:b.url,title:(b.title||'').trim()||host(b.url)||b.url,icon:''});
                bmAdded++;
            }
        }
        for(const h of (res.history||[])){
            if(h?.url&&/^https?:\/\//i.test(h.url)&&!cfg.history.some(e=>e.url===h.url)){
                cfg.history.push({url:h.url,title:(h.title||'').trim()||host(h.url)||h.url});
                histAdded++;
            }
        }
        cfg.history=cfg.history.slice(0,250);
        if(res.email||res.account)cfg.importedAccount=[res.account,res.email].filter(Boolean).join(' · ');
        save();renderBookmarks();refreshHints();
        importStatus=(res.browser||'')+': '+bmAdded+' '+tr('yer işareti','bookmarks')+', '+histAdded+' '+tr('geçmiş','history')+', '+(res.extensions||0)+' '+tr('eklenti aktarıldı.','extensions imported.');
        toast(importStatus);
        if(!center.hidden&&view===names[9])render();
    }catch{toast(tr('Veri aktarımı başarısız oldu.','Data import failed.'));}
    return;
}
if(data.startsWith('import-passwords:')){
    try{
        const list=JSON.parse(data.slice(17));
        let added=0;
        cfg.passwords=Array.isArray(cfg.passwords)?cfg.passwords:[];
        for(const item of list){
            if(!item?.url&&!item?.user)continue;
            const dup=cfg.passwords.some(p=>p.url===item.url&&p.user===item.user);
            if(!dup){cfg.passwords.unshift(item);added++;}
        }
        cfg.passwords=cfg.passwords.slice(0,500);
        save();
        importStatus=added+' '+tr('şifre aktarıldı.','passwords imported.');
        toast(importStatus);
        if(!center.hidden&&(view===names[9]||view===names[17]))render();
    }catch{toast(tr('Şifre CSV dosyası okunamadı.','Could not read password CSV.'));}
    return;
}
if(data.startsWith('profiles-status:')){const status=$('#profilesStatus');if(status)status.textContent=data.slice(16);return}
if(data.startsWith('profiles:')){
    const list=$('#profilesList');
    if(list){
        list.replaceChildren();
        for(const name of new URLSearchParams(data.slice(9)).getAll('p'))btn(name,()=>send('profile-open '+name),list);
    }
    return;
}
if(data.startsWith('host-folder:')){hostingPath=data.slice(12);const folder=$('#hostFolder');if(folder)folder.value=hostingPath;return}
if(data==='stats-sync'){publishStatistics();return}
if(data.startsWith('tab-menu-sync:')){publishTabMenu(data.slice(14));return}
if(data==='menu-sync'){publishBrowserMenu();return}
if(data==='bookmarks-more-sync'){publishBookmarksMenu();return}
if(data==='downloads-sync'){publishDownloadsPopup();return}
if(data==='shields-sync'){publishShieldsPopup();return}
if(data.startsWith('brave-act:')){handleBraveAction(data.slice(10));return}
if(data.startsWith('menu-select:')){menuActions[Number(data.slice(12))]?.();return}
if(data.startsWith('memory:')){updateRam(data);return}if(data==='tab-search'){show(names[0]);return}if(data==='show-history'){show(names[12]);return}if(data==='show-downloads'){show(names[3]);return}if(data==='palette'){show(names[1]);return}if(data.startsWith('userkey:')){actions[cfg.keys[data.slice(8)]]?.();return}if(handleExtensionMessage(data))return;if(data.startsWith('notice:')){toast(I18n.message(cfg.language,data.slice(7)));return}if(data.startsWith('prefs:')){if(ready)return;try{Object.assign(cfg,JSON.parse(data.slice(6)))}catch{}previous=cfg.previous.slice();ready=true;cfg.language=I18n.valid(cfg.language);if(cfg.privateWindow){const privateLabel=el('span',tr('Gizli pencere'),'private-label');$('header').prepend(privateLabel);}if(BRAND==='NEGATIVE'&&cfg.theme==='#bbaaff')cfg.theme=ACCENT;send("bindings "+Object.keys(cfg.keys).join(""));apply();paintTabGroups();scheduleExtensions();if(!cfg.onboarded&&current()&&!current()[3])startFirstRun();showLaunchIntro();if(!cfg.privateWindow&&cfg.keepSession&&!cfg.start){
    const fallback=Array.isArray(previous)?previous.filter(isSessionAddress).at(-1):'';
    send('session-restore '+(fallback||''));
}else if(cfg.start&&rows.length===1&&!current()?.[3])send('go '+cfg.start);return}
if(data.startsWith('home=')){let p=new URLSearchParams(data);const newLoads=p.getAll('load').map(item=>item.split('\t'));failedLoads=Number(p.get('failed')||0);blockedTotal=Number(p.get('blocked')||0);paintBraveToolbar();
recentLoads=newLoads;if(p.get('stats')!==statistics)paintStats(p.get('stats'));let urls=rows.map(t=>t[3]).filter(isSessionAddress);if(ready&&cfg.keepSession&&urls.length&&JSON.stringify(urls)!==sessionKey){sessionKey=JSON.stringify(urls);cfg.previous=urls;clearTimeout(timer);timer=setTimeout(save,250)}let a=current();
const isSettingsTab=Boolean(a?.[3]?.startsWith('negative://settings'));
if(isSettingsTab){
    const rawSec=a[3].includes('#')?a[3].slice(a[3].indexOf('#')+1):'';
    const nextView=names.includes(rawSec)?rawSec:names[9];
    const wasHidden=center.hidden;
    center.hidden=false;
    document.body.classList.add('center-open');
    if(wasHidden||view!==nextView){view=nextView;render();}
}else if(!center.hidden){
    center.hidden=true;
    document.body.classList.remove('center-open');
    clearInterval(downloadTimer);
}
if(ready&&!cfg.onboarded&&a&&!a[3]&&p.get('home')==='1'&&!$('#welcome')?.open)startFirstRun();recordHistory(a);saveActiveSession(a);paintTabGroups();if(ready){
    const above=cfg.tabLimit>0&&rows.length>cfg.tabLimit;
    if(above&&!tabLimitWarned)toast(tr('Açık sekme eşiği aşıldı.'));
    tabLimitWarned=above;
}
if(!center.hidden&&view===names[15])paintTaskRows();
for(const id of timingCache.keys())if(!rows.some(t=>t[0]===id))timingCache.delete(id);
let storeButton=$('#storebutton');if(!storeButton){storeButton=btn(BRAND+' · '+tr('Eklentiyi ekle'),()=>send('storefetch '+current()[3]),$('nav'));storeButton.id='storebutton';pinnedBar.before(storeButton);storeButton.style.width='auto';storeButton.style.fontSize='13px'}storeButton.hidden=!a?.[3]?.startsWith('https://chromewebstore.google.com/detail/');const zoomKey=p.get('home')==='0'&&a&&a[0]+'|'+host(a[3]);if(zoomKey&&zoomKey!==lastZoom){lastZoom=zoomKey;if(host(a[3]))send('zoom '+(cfg.sites[host(a[3])]||1));}if(!center.hidden&&view===names[4]&&$('#livePerf'))$('#livePerf').textContent=perf;return}
if(data.startsWith('transfers:')&&view===names[3]&&!center.hidden){body.replaceChildren();let ds=new URLSearchParams(data.slice(10)).getAll('d');const fmtSz=v=>{let n=Math.max(0,Number(v)||0);const u=['B','KB','MB','GB','TB','PB'];let i=0;while(n>=1024&&i<u.length-1){n/=1024;i++;}return (i===0?Math.round(n):n>=100?n.toFixed(0):n>=10?n.toFixed(1):n.toFixed(2))+' '+u[i];};if(!ds.length)line(tr('Bu oturumda indirme yok.'));for(let r of ds){let [id,st,b,total,resume,file]=r.split('\t');const stateTag=st==='2'?' · ✓ '+tr('Tamamlandı','Completed'):st==='1'?' · '+tr('İptal edildi','Cancelled'):' · '+tr('İndiriliyor…','Downloading…');const pct=(+total>0&&st==='0')?(' ('+Math.min(100,Math.round((+b/+total)*100))+'%)'):'';let d=line(file.split(/[\\/]/).pop()+' · '+fmtSz(b)+(+total>0?' / '+fmtSz(total):'')+pct+stateTag);if(st==='0'){btn(tr('Duraklat'),()=>send('pause '+id),d);btn(tr('İptal'),()=>send('cancel '+id),d)}if(st==='2'){btn(tr('Aç','Open'),()=>send('dl-open '+id),d);btn(tr('Klasörde göster','Show in folder'),()=>send('dl-reveal '+id),d)}if(resume==='true')btn(tr('Sürdür'),()=>send('resume '+id),d)}return}
if(!data.startsWith('result:'))return;let [,type,id,raw]=data.match(/^result:([^:]+):(\d+):([\s\S]*)$/)||[];try{let r=JSON.parse(raw);if(type?.startsWith('navtiming-')){
    const epoch=type.slice(10),tab=rows.find(t=>t[0]===id);
    if(tab?.[6]===epoch){
        timingCache.set(id,{epoch,values:Array.isArray(r.result?.value)?r.result.value:null});
        if(current()?.[0]===id)publishStatistics();
    }
}else if(type==='heap'&&Number.isFinite(r.usedSize)){taskHeap.set(id,r.usedSize);
    const output=$('#taskRows')?.querySelector('[data-heap="'+id+'"]');
    if(output)output.textContent=tr('JS belleği')+' · '+mib(r.usedSize)}else if(type==='preview'&&r.data){shots.set(id,'data:image/jpeg;base64,'+r.data);if(!center.hidden&&view===names[0]){let cards=body.querySelectorAll('.card');for(let c of cards){if(c.querySelector('button')?.textContent===rows.find(t=>t[0]===id)?.[2]&&!c.querySelector('img')){let img=new Image();img.src=shots.get(id);c.prepend(img)}}}}else if(type==='network'&&view===names[5]){body.replaceChildren();let list=r.result?.value||[];if(!list.length)line(tr('Kaydedilmiş kaynak yok.'));for(let [u,k,ms,b] of list){let d=line(k+' · '+ms+' ms · '+b+' B');d.append(el('small',u))}}else if((type==='shot'||type==='capture')&&r.data){saveBrowserCapture(r.data,type==='shot')}else if(r.exceptionDetails)toast(tr('Bu sayfada işlem kullanılamıyor'))}catch{toast(tr('İşlem tamamlanamadı'))}});send('init');setTimeout(()=>{if(!ready)send('init')},900);
(()=>{
 const ENGINES=[
  {id:'google',name:'Google',svg:'<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="#4285F4" d="M21.6 12.23c0-.71-.06-1.4-.18-2.05H12v3.88h5.38a4.6 4.6 0 0 1-2 3.02v2.5h3.24c1.89-1.74 2.98-4.3 2.98-7.35z"/><path fill="#34A853" d="M12 22c2.7 0 4.96-.9 6.62-2.42l-3.24-2.5c-.9.6-2.04.95-3.38.95-2.6 0-4.8-1.76-5.58-4.12H3.07v2.58A9.99 9.99 0 0 0 12 22z"/><path fill="#FBBC05" d="M6.42 13.91a6.02 6.02 0 0 1 0-3.82V7.51H3.07a9.99 9.99 0 0 0 0 8.98l3.35-2.58z"/><path fill="#EA4335" d="M12 5.97c1.47 0 2.78.5 3.82 1.5l2.86-2.86C16.95 2.99 14.7 2 12 2A9.99 9.99 0 0 0 3.07 7.51l3.35 2.58C7.2 7.73 9.4 5.97 12 5.97z"/></svg>'},
  {id:'bing',name:'Bing',svg:'<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="#00A4EF" d="M6.2 3l3.6 1.27v11.15l5.08-2.93-2.36-1.11-1.48-3.69 7.56 2.66v3.98L9.8 19.5 6.2 17.5V3z"/><path fill="#36C2FF" d="M9.8 15.42l5.08-2.93-2.36-1.11 6.08 3v-.05L9.8 19.5v-4.08z"/></svg>'},
  {id:'duckduckgo',name:'DuckDuckGo',svg:'<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10" fill="#DE5833"/><path fill="#fff" d="M14.9 15.9c-1.8.6-4.4.4-5.2-1.5-.8-1.9-.3-5.2.8-6.6 1.1-1.3 2.9-1.4 4.1-.3.8.7 1.1 1.7 1.3 2.5 1.1.2 2.4.5 2.6 1.1.2.6-.7 1.1-1.9 1.3-.3 0-.7 0-1-.1-.2.9.2 1.8.9 2.3-.4.7-.9 1.1-1.6 1.3z"/><circle cx="12.8" cy="9.7" r=".85" fill="#1e2430"/><path fill="#FED304" d="M10.4 16.5l1.6-.7 1.5.7-1.5 1.1z"/></svg>'},
  {id:'brave',name:'Brave',svg:'<svg viewBox="0 0 24 24" aria-hidden="true"><path fill="#FB542B" d="M12 2l6.8 2.6 1.6 3.2-1.3 7.6L12 22l-7.1-6.6-1.3-7.6 1.6-3.2L12 2z"/><path fill="#fff" d="M12 6.2l3.8 2.4-.9 4.8L12 16.6l-2.9-3.2-.9-4.8L12 6.2z"/></svg>'},
  {id:'yandex',name:'Yandex',svg:'<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10" fill="#FC3F1D"/><path fill="#fff" d="M13.6 18h-2.1v-4.6L8.2 6h2.3l2.1 5.1L14.7 6h2.2l-3.3 7.4V18z"/></svg>'},
  {id:'startpage',name:'Startpage',svg:'<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10" fill="#6573FF"/><circle cx="10.8" cy="10.8" r="4.2" fill="none" stroke="#fff" stroke-width="2.2"/><path stroke="#fff" stroke-width="2.2" stroke-linecap="round" d="M14.1 14.1L17.5 17.5"/></svg>'},
  {id:'yahoo',name:'Yahoo',svg:'<svg viewBox="0 0 24 24" aria-hidden="true"><circle cx="12" cy="12" r="10" fill="#6001D2"/><path fill="#fff" d="M7.5 7.5h2.4l2.1 4.2 2.1-4.2h2.4l-3.3 6.2V17h-2.4v-3.3L7.5 7.5z"/></svg>'}
 ];
 const pairs=[
  {btn:$('#addrEngineBtn'),picker:$('#addrEnginePicker'),input:address},
  {btn:$('#homeEngineBtn'),picker:$('#homeEnginePicker'),input:homeSearch}
 ];
 function getEng(id){return ENGINES.find(e=>e.id===id)||ENGINES[0]}
 function closePickers(){
  for(const p of pairs){
   if(!p.picker)continue;
   p.picker.hidden=true;
   p.btn?.classList.remove('open');
  }
 }
 function selectEngine(id,focusInput){
  const eng=getEng(id);
  cfg.searchEngine=eng.id;
  closePickers();
  applySettings();
  save();
  toast(tr('Arama motoru: ','Search engine: ')+eng.name);
  if(focusInput)focusInput.focus();
 }
 function buildPicker(p){
  if(!p.picker||!p.btn)return;
  p.picker.replaceChildren();
  for(const eng of ENGINES){
   const opt=el('span','','eng-opt');
   opt.setAttribute('role','option');
   opt.tabIndex=0;
   opt.dataset.eng=eng.id;
   opt.innerHTML=eng.svg+'<b>'+eng.name+'</b>';
   opt.onclick=e=>{e.stopPropagation();selectEngine(eng.id,p.input)};
   opt.onkeydown=e=>{if(e.key==='Enter'||e.key===' '){e.preventDefault();e.stopPropagation();selectEngine(eng.id,p.input)}else if(e.key==='Escape'){closePickers()}};
   p.picker.append(opt);
  }
  p.btn.onclick=e=>{
   e.preventDefault();e.stopPropagation();
   const willOpen=p.picker.hidden;
   closePickers();
   if(willOpen){p.picker.hidden=false;p.btn.classList.add('open');}
  };
  p.btn.oncontextmenu=e=>{
   e.preventDefault();e.stopPropagation();
   const idx=ENGINES.findIndex(x=>x.id===(cfg.searchEngine||'google'));
   const next=ENGINES[(idx+1)%ENGINES.length];
   selectEngine(next.id,p.input);
  };
  p.btn.onkeydown=e=>{
   if(e.key==='Enter'||e.key===' '){e.preventDefault();p.btn.click();}
   else if(e.key==='Escape'){closePickers();}
  };
 }
 for(const p of pairs)buildPicker(p);
 document.addEventListener('pointerdown',e=>{
  if(!e.target.closest('.eng-switch,.eng-picker'))closePickers();
 });
 document.addEventListener('keydown',e=>{if(e.key==='Escape')closePickers()});
 window.__syncSearchEngineUI=()=>{
  const eng=getEng(cfg.searchEngine||'google');
  const tip=tr('Arama motoru: ','Search engine: ')+eng.name+' ('+tr('değiştirmek için tıkla','click to switch')+')';
  for(const p of pairs){
   if(!p.btn)continue;
   p.btn.innerHTML=eng.svg+'<i class="eng-caret">▾</i>';
   p.btn.title=tip;
   p.btn.setAttribute('aria-label',tip);
   if(p.picker){
    for(const opt of p.picker.querySelectorAll('.eng-opt')){
     opt.classList.toggle('active',opt.dataset.eng===eng.id);
    }
   }
  }
 };
 window.__syncSearchEngineUI();
})();})();
</script>
<style>.toolshelf{margin:30px 0;display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:10px}.toolshelf button{display:flex;align-items:center;gap:9px;padding:15px 12px;background:linear-gradient(125deg,#292635,#201f29);border:1px solid #3c384b;text-align:left}.toolshelf button:hover{border-color:var(--accent);transform:translateY(-2px)}.toolshelf i{font:20px "Segoe UI";color:var(--accent)}.toolshelf small{margin-left:auto;color:#988eac}.hero time{position:absolute;top:15px;right:20px;font-size:12px;letter-spacing:.12em;color:#c2bbd6}.brand:after{content:' ULTIMATE';color:var(--accent);letter-spacing:.17em}.line{overflow-wrap:anywhere}@media(max-width:850px){.toolshelf{grid-template-columns:1fr 1fr}#center{grid-template-columns:150px 1fr}}@media(prefers-reduced-motion:no-preference){body:not(.silent) .art{animation:orbit 14s ease-in-out infinite alternate}@keyframes orbit{to{transform:rotate(-20deg) translateY(4px)}}}</style>



"####;

pub const LAYOUT_HTML: &str = r####"<style>
.shortcut-line{justify-content:space-between}.shortcut-line kbd{padding:3px 7px;border:1px solid var(--border);border-radius:5px}#profilesList{display:flex;gap:8px;flex-wrap:wrap}#profilesList button{border:1px solid var(--border);padding:8px 12px}#profilesStatus:empty{display:none}
#body .settings-filtered, nav button[hidden]{display:none!important}

#tabGroups{display:flex;flex:none;gap:4px;max-width:35vw;overflow:auto;scrollbar-width:none}
#tabGroups:empty,.tab.group-collapsed{display:none}
#tabGroups button{max-width:150px;min-height:28px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;padding:4px 8px;background:var(--entry);color:var(--accent);font-size:12px}

dialog.host-confirm{position:fixed;inset:0;margin:0;width:100%;height:100%;max-width:none;max-height:none;border:0;padding:clamp(18px,6vw,64px);box-sizing:border-box;background:var(--canvas,#151419);color:var(--ink,#f3eef5)}
dialog.host-confirm[open]{display:grid;place-items:center}
.host-confirm-card{width:min(100%,560px);padding:clamp(22px,5vw,44px);border:1px solid var(--border);border-radius:22px;background:var(--entry);box-shadow:0 18px 60px #0003}
.host-confirm-card h2{margin:0 0 14px;color:var(--ink);font-size:clamp(24px,4vw,36px)}
.host-confirm-card p{color:var(--muted);line-height:1.55;margin:0 0 26px}
.host-confirm-actions{display:flex;gap:10px;justify-content:flex-end;flex-wrap:wrap}
.host-confirm-actions button{padding:10px 15px;border:1px solid var(--border);color:var(--ink)}
.host-confirm-actions .host-confirm-primary{background:var(--accent);color:#17111d;font-weight:700}
body {color-scheme:dark;--chrome:#1b191e;--toolbar:#242127;--canvas:#151419;--entry:#1c1a21;--ink:#f3eef5;--muted:#bdb4c4;--border:#423a46}
@keyframes launch-intro {0%{opacity:0;transform:translateY(3px) scale(.98)}28%,74%{opacity:1;transform:none}100%{opacity:0;transform:translateY(-2px)}}
.launch-intro{position:fixed;z-index:35;right:20px;bottom:24px;pointer-events:none;padding:9px 15px;border-radius:11px;border:1px solid var(--accent);background:var(--entry);color:var(--accent);font-weight:750;font-size:15px;animation:launch-intro .38s ease both}
body.light {color-scheme:light;--chrome:#f4eef4;--toolbar:#fcf7fb;--canvas:#fffafd;--entry:#fff;--ink:#28202b;--muted:#5e5263;--border:#d9cddc;--surface:#f1e9f0}
:root[data-edition] body {color:var(--ink);background:var(--canvas)}
:root[data-edition] header {background:var(--chrome);gap:9px}
:root[data-edition] nav,:root[data-edition] #bookmarks {background:var(--toolbar);border-color:var(--border)}
nav{gap:9px;padding-inline:14px}
nav form{background:var(--entry);border-color:var(--border)}
nav>button{flex:none;display:inline-flex;align-items:center;justify-content:center;width:34px;height:34px;padding:0;color:var(--ink)}
nav>button svg{width:17px;height:17px;display:block;stroke:currentColor;fill:none;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round;opacity:.92}
nav>button:hover svg{opacity:1}
#add{border-radius:10px;color:var(--ink)}
#add svg{width:16px;height:16px;display:block;stroke:currentColor;fill:none;stroke-width:2;stroke-linecap:round;transition:transform .22s cubic-bezier(.22,1.4,.36,1)}
#add:hover{background:color-mix(in srgb,var(--accent) 20%,var(--entry))!important;color:var(--accent);box-shadow:0 0 0 1px color-mix(in srgb,var(--accent) 32%,transparent)}
#add:hover svg{transform:scale(1.1)}
#pinnedExtensions{display:flex;align-items:center;gap:3px;max-width:30vw;overflow:auto;scrollbar-width:none}
#pinnedExtensions:empty{display:none}
#pinnedExtensions button{flex:none;width:29px;height:30px;font-size:10px;font-weight:700;color:var(--ink);background:var(--entry)}
#pinnedExtensions button img{width:19px;height:19px;object-fit:contain;vertical-align:middle}
#pinnedExtensions button:hover{background:color-mix(in srgb,var(--accent) 22%,var(--entry))}
nav>button:hover,.light #rail button:hover{background:color-mix(in srgb,var(--accent) 18%,var(--entry))}
nav #ramButton{width:auto;min-width:79px;height:32px;display:inline-flex;align-items:center;justify-content:center;gap:6px;padding:0 11px;background:var(--entry);border:1px solid var(--border);border-radius:18px;font-size:11.5px;color:var(--ink);white-space:nowrap}
#ramButton[hidden],#bookmarks[hidden],#stats[hidden]{display:none}
#ramButton svg{width:15px;height:15px;color:var(--ink);opacity:.82}
.private-label{font-size:11px;color:var(--accent);border:1px solid var(--border);border-radius:12px;padding:4px 8px;white-space:nowrap}
#desk .stat-site{color:var(--accent);font-size:1.13rem;font-weight:700;margin:0 0 15px;overflow-wrap:anywhere}
.stat-cards{display:grid;grid-template-columns:repeat(auto-fit,minmax(156px,1fr));gap:10px;margin-bottom:20px}
.stat-cell,.recent-load{background:var(--entry);border:1px solid var(--border);border-radius:10px;padding:10px 13px;color:var(--ink)}
.stat-cell small{display:block;color:var(--muted);margin-bottom:5px;min-height:2em}
.stat-cell strong{font-size:19px}
.recent-load{display:flex;justify-content:space-between;gap:16px;margin-bottom:6px;overflow-wrap:anywhere}
.recent-load strong{white-space:nowrap}
nav #settings{font-size:24px;line-height:1;font-weight:600}
.tab i{position:relative;display:inline-flex;align-items:center;justify-content:center;min-width:16px;height:16px}
.tab i.sleep::before{content:'';position:absolute;left:-5px;bottom:-4px;width:12px;height:12px;background:var(--chrome);border-radius:50%;z-index:1}
.tab i.sleep::after{content:'';position:absolute;left:-3px;bottom:-2px;width:8px;height:8px;border-radius:50%;box-shadow:-2.7px 2.7px 0 0 #6be8d2;transform:translate(2px,-2px);z-index:2}
.tab i.sleep img{opacity:.65}
:root[data-edition] main{background:radial-gradient(ellipse 57% 300px at 50% 14%,color-mix(in srgb,var(--accent) 16%,transparent),transparent),var(--canvas);padding:clamp(20px,4.5vh,56px) 6vw}
.no-bookmarks main{height:calc(100vh - 96px)}
.focus.no-bookmarks main{height:calc(100vh - 44px)}
:root[data-edition] .hero{display:flex;align-items:center;flex-direction:column;text-align:center;background:none;box-shadow:none;border:0;margin:0 auto clamp(26px,5vh,50px);padding:clamp(25px,7vh,90px) 10px 0}
.hero .date{color:var(--muted)}
.hero h1{margin:9px 0 24px;color:var(--ink);font-size:clamp(34px,5vw,63px);letter-spacing:-.055em}
.hero .search{width:min(100%,560px);height:47px}
.hero time{color:var(--muted);top:0;right:5px}
main .brand{display:none}
main h2,.links,#stats,.toolshelf{max-width:760px;margin-inline:auto}
main h2{color:var(--muted);margin-top:0;margin-bottom:12px}
.links{display:grid;grid-template-columns:repeat(auto-fit,minmax(112px,1fr));gap:12px}
.links button,.toolshelf button{background:var(--entry);border:1px solid var(--border);color:var(--ink);min-height:42px}
:root[data-edition] .toolshelf button{background:var(--entry);border-color:var(--border)}
.links button:hover,.toolshelf button:hover{border-color:var(--accent);background:color-mix(in srgb,var(--accent) 13%,var(--entry))}
#stats{margin-top:20px;gap:12px}
#stats div{flex:1;min-width:130px;background:var(--entry);border-color:var(--border);color:var(--muted)}
.toolshelf{margin-block:22px}
:root[data-edition] body.light #center,:root[data-edition] body.light #rail{background:var(--toolbar);color:var(--ink)}
.light .card,.light .line,.light #rail button,.light .line small,.light .card small{color:var(--ink);border-color:var(--border)}
.line label{display:flex;align-items:center;justify-content:space-between;gap:14px;flex:1}
.line label input[type=checkbox]{flex:none;accent-color:var(--accent)}
@media(max-width:650px){nav{gap:4px;padding-inline:6px}nav>button{width:29px}}

/* === NEGATIVE Themes & Visual Styles === */
body{--hover:rgba(255,255,255,.07);--tab-active:#502c35;--accent-text:#111;--danger:#ff7a7a}
body.light{--hover:rgba(0,0,0,.05);--tab-active:#eadfe9;--accent-text:#fff;--danger:#c42b1c}

:root[data-edition] body[data-theme]:not([data-theme=classic]){color:var(--ink);background:var(--canvas)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) header{background:var(--chrome)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) nav,
:root[data-edition] body[data-theme]:not([data-theme=classic]) #bookmarks{background:var(--toolbar);border-color:var(--border)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) main{background:radial-gradient(ellipse 62% 320px at 50% 10%,color-mix(in srgb,var(--accent) 14%,transparent),transparent),var(--canvas)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) .tab{color:var(--muted)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) .tab:hover{background:var(--hover);color:var(--ink)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) .tab.active{background:var(--tab-active);color:var(--ink)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) #center{background:var(--canvas);color:var(--ink)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) #rail{background:var(--chrome);border-right-color:var(--border)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) #rail button{color:var(--muted)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) #rail button:hover{background:var(--hover);color:var(--ink)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) #rail button.on{background:var(--tab-active);color:var(--ink)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) .card,
:root[data-edition] body[data-theme]:not([data-theme=classic]) .line{background:var(--surface);border-color:var(--border);color:var(--ink)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) .card small,
:root[data-edition] body[data-theme]:not([data-theme=classic]) .line small{color:var(--muted)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) .line button,
:root[data-edition] body[data-theme]:not([data-theme=classic]) #desk>button,
:root[data-edition] body[data-theme]:not([data-theme=classic]) #body>button{background:var(--entry);border:1px solid var(--border);color:var(--ink)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) .line button:hover,
:root[data-edition] body[data-theme]:not([data-theme=classic]) #desk>button:hover,
:root[data-edition] body[data-theme]:not([data-theme=classic]) #body>button:hover{background:var(--hover);border-color:color-mix(in srgb,var(--accent) 55%,var(--border))}
:root[data-edition] body[data-theme]:not([data-theme=classic]) .line input,
:root[data-edition] body[data-theme]:not([data-theme=classic]) .line select,
:root[data-edition] body[data-theme]:not([data-theme=classic]) #body textarea,
:root[data-edition] body[data-theme]:not([data-theme=classic]) .filter{background:var(--entry);border-color:var(--border);color:var(--ink)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) button:hover{background:var(--hover)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) .toast{background:var(--surface);color:var(--ink);border:1px solid var(--border);box-shadow:0 8px 24px rgba(0,0,0,.35)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) #welcome{background:var(--surface);color:var(--ink);border-color:var(--border)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) #welcome button{background:var(--accent);color:var(--accent-text)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) .launch{border-color:var(--border);background:var(--entry)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) .toolshelf small{color:var(--muted)}
:root[data-edition] body[data-theme]:not([data-theme=classic]) .search{background:var(--entry);border-color:var(--border)}

/* Fluent Style */
body[data-style=fluent] header{padding-inline:10px}
body[data-style=fluent] .tab{border-radius:8px;border:1px solid transparent;transition:background .15s,border-color .15s}
body[data-style=fluent] .tab.active{border-color:var(--border);box-shadow:0 1px 3px rgba(0,0,0,.18)}
body[data-style=fluent] .tab.active::before{content:'';position:absolute;left:10px;right:10px;bottom:0;height:2px;border-radius:2px;background:var(--accent)}
body[data-style=fluent] nav form,
body[data-style=fluent] .hero .search{border-radius:10px;box-shadow:inset 0 -1px 0 color-mix(in srgb,var(--border) 90%,transparent)}
body[data-style=fluent] nav form:focus-within,
body[data-style=fluent] .hero .search:focus-within{border-color:var(--accent);box-shadow:inset 0 -2px 0 var(--accent)}
body[data-style=fluent] .card,
body[data-style=fluent] .line,
body[data-style=fluent] .links button,
body[data-style=fluent] .toolshelf button,
body[data-style=fluent] #stats div{border-radius:10px;transition:background .15s,border-color .15s,transform .15s}
body[data-style=fluent] #rail button{border-radius:8px;position:relative;margin-bottom:2px}
body[data-style=fluent] #rail button.on::before{content:'';position:absolute;left:0;top:7px;bottom:7px;width:3px;border-radius:3px;background:var(--accent)}
body[data-style=fluent] .line label input[type=checkbox]{appearance:none;-webkit-appearance:none;width:40px;height:20px;border-radius:999px;border:1px solid var(--border);background:var(--entry);position:relative;cursor:pointer;transition:background .16s,border-color .16s}
body[data-style=fluent] .line label input[type=checkbox]::after{content:'';position:absolute;top:2px;left:2px;width:14px;height:14px;border-radius:50%;background:var(--muted);transition:transform .16s,background .16s}
body[data-style=fluent] .line label input[type=checkbox]:checked{background:var(--accent);border-color:var(--accent)}
body[data-style=fluent] .line label input[type=checkbox]:checked::after{transform:translateX(20px);background:var(--accent-text)}

/* Custom macOS-style traffic-light window controls */
header{user-select:none;-webkit-user-select:none}
#winControls{display:flex;align-items:center;gap:8px;margin-right:8px;flex:none;padding:2px 4px}
#winControls .wc{width:15px;height:15px;min-width:15px;padding:0;border-radius:50%!important;border:0!important;display:grid;place-items:center;cursor:pointer;transition:transform .12s,filter .12s;box-shadow:inset 0 1px 0 rgba(255,255,255,.28),0 1px 2px rgba(0,0,0,.22)}
#winControls .wc svg{width:9px;height:9px;stroke-width:1.9;stroke-linecap:round;fill:none;opacity:.88;transition:opacity .12s}
#winControls .wc:hover{transform:scale(1.09);filter:brightness(1.06)}
#winControls .wc:active{transform:scale(.95);filter:brightness(.92)}
#winControls .wc:hover svg{opacity:1}
#winControls .wc-close{background:#D94426!important}
#winControls .wc-close svg{stroke:#5E190C}
#winControls .wc-min{background:#E7BE3A!important}
#winControls .wc-min svg{stroke:#8A650A}
#winControls .wc-max{background:#86BC46!important}
#winControls .wc-max svg{stroke:#2E5210}

/* Settings Tab viewport (keeps tab bar, URL bar, and bookmarks bar visible like a real browser tab) */
#center{top:130px!important}
body.no-bookmarks #center{top:96px!important}
#shieldsButton{position:relative;display:inline-flex;align-items:center;justify-content:center}
#shieldsButton .sh-cnt{position:absolute;top:2px;right:1px;min-width:13px;height:13px;padding:0 3px;border-radius:999px;font-size:9px;font-weight:700;line-height:13px;text-align:center;background:color-mix(in srgb,var(--accent) 85%,transparent);color:var(--accent-text,#111);font-variant-numeric:tabular-nums;pointer-events:none}
#shieldsButton .sh-cnt:empty{display:none}
#shieldsButton.sh-off{opacity:.48}
.brave-stats{display:flex;gap:22px;flex-wrap:wrap;margin-top:22px;padding-top:16px;border-top:1px solid color-mix(in srgb,var(--ink,#fff) 10%,transparent)}
.brave-stats div{display:grid;gap:2px}
.brave-stats strong{font-size:20px;font-weight:700;color:var(--accent);font-variant-numeric:tabular-nums}
.brave-stats span{font-size:11.5px;color:var(--muted,#aaa)}
body.focus #center{top:44px!important}
body.center-open main{display:none!important}

/* Universal Corner Roundness across all themes and styles */
body{--glass-op:12%;--glass-head:8%;--glass-bar:14%;--glass-card:18%;--glass-bdr:14%;--glass-rad:14px;--glass-tint:var(--canvas);--glass-glow:6%}
.card,.line,.links button,.toolshelf button,#stats div,.theme-card{border-radius:var(--glass-rad)!important}
.tab{border-radius:calc(var(--glass-rad) * 0.65)!important}
#rail button{border-radius:calc(var(--glass-rad) * 0.7)!important}
nav form,.hero .search{border-radius:calc(var(--glass-rad) * 0.85)!important}

/* Liquid Glass (HyperGlass) Style — True Windows Acrylic Transparency */
:root[data-style=liquid]{background:transparent!important}
:root[data-edition] body[data-style=liquid]{background:transparent!important}
:root[data-edition] body[data-style=liquid] header{background:color-mix(in srgb,var(--glass-tint) var(--glass-head),transparent)!important;border-bottom:1px solid color-mix(in srgb,var(--ink) calc(var(--glass-bdr) * 0.55),transparent)}
:root[data-edition] body[data-style=liquid] nav,
:root[data-edition] body[data-style=liquid] #bookmarks{background:color-mix(in srgb,var(--glass-tint) var(--glass-bar),transparent)!important;border-bottom:1px solid color-mix(in srgb,var(--ink) calc(var(--glass-bdr) * 0.7),transparent)}
:root[data-edition] body[data-style=liquid] main{background:radial-gradient(ellipse 64% 320px at 50% 8%,color-mix(in srgb,var(--accent) var(--glass-glow),transparent),transparent),color-mix(in srgb,var(--glass-tint) var(--glass-op),transparent)!important}
:root[data-edition] body[data-style=liquid] #center{background:color-mix(in srgb,var(--glass-tint) var(--glass-op),transparent)!important}
:root[data-edition] body[data-style=liquid] #rail{background:color-mix(in srgb,var(--glass-tint) var(--glass-head),transparent)!important;border-right:1px solid color-mix(in srgb,var(--ink) calc(var(--glass-bdr) * 0.7),transparent)}
:root[data-edition] body[data-style=liquid] .tab{border-radius:calc(var(--glass-rad) * 0.65);padding:0 12px;border:1px solid transparent;transition:all .16s cubic-bezier(.22,1,.36,1)}
:root[data-edition] body[data-style=liquid] .tab:hover{background:color-mix(in srgb,var(--ink) 8%,transparent)!important}
:root[data-edition] body[data-style=liquid] .tab.active{background:color-mix(in srgb,var(--ink) 10%,transparent)!important;border-color:color-mix(in srgb,var(--ink) calc(var(--glass-bdr) * 1.25),transparent)!important;box-shadow:inset 0 1px 0 color-mix(in srgb,#fff calc(var(--glass-bdr) * 1.35),transparent),0 4px 16px rgba(0,0,0,.22);color:var(--ink)}
:root[data-edition] body[data-style=liquid] nav button,
:root[data-edition] body[data-style=liquid] #add,
:root[data-edition] body[data-style=liquid] .launch,
:root[data-edition] body[data-style=liquid] #bookmarks button{border-radius:999px}
:root[data-edition] body[data-style=liquid] nav button:hover,
:root[data-edition] body[data-style=liquid] #add:hover,
:root[data-edition] body[data-style=liquid] #bookmarks button:hover{background:color-mix(in srgb,var(--ink) 11%,transparent)!important}
:root[data-edition] body[data-style=liquid] nav form,
:root[data-edition] body[data-style=liquid] .hero .search{border-radius:999px;background:color-mix(in srgb,var(--glass-tint) var(--glass-bar),transparent)!important;border:1px solid color-mix(in srgb,var(--ink) var(--glass-bdr),transparent)!important;box-shadow:inset 0 1px 0 color-mix(in srgb,#fff var(--glass-bdr),transparent),0 6px 22px rgba(0,0,0,.18)}
:root[data-edition] body[data-style=liquid] nav form:focus-within,
:root[data-edition] body[data-style=liquid] .hero .search:focus-within{border-color:var(--accent)!important;background:color-mix(in srgb,var(--glass-tint) calc(var(--glass-bar) + 12%),transparent)!important;box-shadow:0 0 0 2px color-mix(in srgb,var(--accent) 26%,transparent),inset 0 1px 0 color-mix(in srgb,#fff calc(var(--glass-bdr) * 1.3),transparent)}
:root[data-edition] body[data-style=liquid] .card,
:root[data-edition] body[data-style=liquid] .line,
:root[data-edition] body[data-style=liquid] .links button,
:root[data-edition] body[data-style=liquid] .toolshelf button,
:root[data-edition] body[data-style=liquid] #stats div,
:root[data-edition] body[data-style=liquid] .theme-card{border-radius:var(--glass-rad)!important;background:color-mix(in srgb,var(--surface) var(--glass-card),transparent)!important;border:1px solid color-mix(in srgb,var(--ink) var(--glass-bdr),transparent)!important;box-shadow:inset 0 1px 0 color-mix(in srgb,#fff calc(var(--glass-bdr) * 0.9),transparent),0 6px 22px rgba(0,0,0,.16)}
:root[data-edition] body[data-style=liquid] .theme-card.active{border:2px solid var(--accent)!important;background:color-mix(in srgb,var(--accent) 14%,color-mix(in srgb,var(--surface) var(--glass-card),transparent))!important}
:root[data-edition] body[data-style=liquid] .line button,
:root[data-edition] body[data-style=liquid] #desk>button,
:root[data-edition] body[data-style=liquid] #body>button,
:root[data-edition] body[data-style=liquid] .line select,
:root[data-edition] body[data-style=liquid] .line input:not([type=range]),
:root[data-edition] body[data-style=liquid] .filter{border-radius:999px;background:color-mix(in srgb,var(--entry) calc(var(--glass-card) + 4%),transparent)!important;border:1px solid color-mix(in srgb,var(--ink) var(--glass-bdr),transparent)!important}
:root[data-edition] body[data-style=liquid] .line button,
:root[data-edition] body[data-style=liquid] #desk>button,
:root[data-edition] body[data-style=liquid] #body>button{padding:8px 15px}
:root[data-edition] body[data-style=liquid] .line select option{background:#18181f;color:#f2f2f6}
:root[data-edition] body[data-style=liquid].light .line select option{background:#f5f7fa;color:#18181f}
:root[data-edition] body[data-style=liquid] #rail button{border-radius:calc(var(--glass-rad) * 0.75);padding:10px 14px;margin-bottom:3px;border:1px solid transparent;transition:all .15s}
:root[data-edition] body[data-style=liquid] #rail button:hover{background:color-mix(in srgb,var(--ink) 8%,transparent)!important}
:root[data-edition] body[data-style=liquid] #rail button.on{background:color-mix(in srgb,var(--ink) 11%,transparent)!important;border-color:color-mix(in srgb,var(--ink) calc(var(--glass-bdr) * 1.35),transparent)!important;box-shadow:inset 0 1px 0 color-mix(in srgb,#fff calc(var(--glass-bdr) * 1.35),transparent),0 4px 14px rgba(0,0,0,.18);color:var(--ink)}
:root[data-edition] body[data-style=liquid] #ramButton{background:color-mix(in srgb,var(--entry) var(--glass-card),transparent)!important;border-color:color-mix(in srgb,var(--ink) var(--glass-bdr),transparent)!important}
:root[data-edition] body[data-style=liquid] .line label input[type=checkbox]{appearance:none;-webkit-appearance:none;width:46px;height:22px;border-radius:999px;border:1px solid color-mix(in srgb,var(--ink) 22%,transparent);background:color-mix(in srgb,var(--entry) 45%,transparent)!important;position:relative;cursor:pointer;transition:background .18s,border-color .18s;box-shadow:inset 0 1px 3px rgba(0,0,0,.25)}
:root[data-edition] body[data-style=liquid] .line label input[type=checkbox]::after{content:'';position:absolute;top:2px;left:2px;width:24px;height:16px;border-radius:999px;background:#fff;box-shadow:0 2px 6px rgba(0,0,0,.3);transition:transform .18s cubic-bezier(.22,1,.36,1),width .12s}
:root[data-edition] body[data-style=liquid] .line label input[type=checkbox]:active::after{width:28px}
:root[data-edition] body[data-style=liquid] .line label input[type=checkbox]:checked{background:var(--accent)!important;border-color:var(--accent)!important}
:root[data-edition] body[data-style=liquid] .line label input[type=checkbox]:checked::after{transform:translateX(16px)}

/* Liquid Glass Settings Controls */
.glass-controls{display:grid!important;gap:10px;width:100%}
.glass-row{display:flex;align-items:center;justify-content:space-between;gap:14px;flex-wrap:wrap}
.glass-row span{font-size:13px;color:var(--ink)}
.glass-slider-wrap{display:flex;align-items:center;gap:10px;min-width:210px;flex:0 1 280px}
.glass-slider-wrap input[type=range]{flex:1;accent-color:var(--accent);cursor:pointer;background:transparent!important;border:0!important;padding:0!important}
.glass-slider-wrap output{min-width:44px;text-align:right;font-size:12px;color:var(--muted);font-variant-numeric:tabular-nums}

/* Fluent Mica subtle translucency */
:root[data-style=fluent]{background:transparent!important}
:root[data-edition] body[data-style=fluent]{background:transparent!important}
:root[data-edition] body[data-style=fluent] header{background:color-mix(in srgb,var(--chrome) 72%,transparent)!important}
:root[data-edition] body[data-style=fluent] nav,
:root[data-edition] body[data-style=fluent] #bookmarks{background:color-mix(in srgb,var(--toolbar) 78%,transparent)!important}
:root[data-edition] body[data-style=fluent] main,
:root[data-edition] body[data-style=fluent] #center{background:color-mix(in srgb,var(--canvas) 80%,transparent)!important}
:root[data-edition] body[data-style=fluent] #rail{background:color-mix(in srgb,var(--chrome) 74%,transparent)!important}

/* Settings Theme Gallery */
.theme-section{display:block!important;padding:14px!important}
.theme-section-head{display:flex;align-items:center;justify-content:space-between;gap:10px;margin-bottom:10px;flex-wrap:wrap}
.theme-section-head strong{font-size:14px}
.theme-section-head small{margin:0;color:var(--muted)}
.theme-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(168px,1fr));gap:10px;width:100%}
.theme-card{display:flex!important;flex-direction:column;gap:7px;padding:11px!important;border-radius:12px!important;border:1px solid var(--border)!important;background:var(--entry)!important;text-align:left!important;transition:transform .14s,border-color .14s,box-shadow .14s}
.theme-card:hover{transform:translateY(-1px);border-color:color-mix(in srgb,var(--accent) 65%,var(--border))!important}
.theme-card.active{border:2px solid var(--accent)!important;box-shadow:0 0 0 2px color-mix(in srgb,var(--accent) 20%,transparent)}
.theme-swatches{display:flex;align-items:center;gap:6px}
.theme-swatch{width:18px;height:18px;border-radius:50%;border:1px solid rgba(128,128,128,.35);display:inline-block;flex:none}
.theme-badge{margin-left:auto;font-size:10px;padding:2px 6px;border-radius:999px;border:1px solid var(--border);color:var(--muted)}
.theme-name{font-weight:650;font-size:13px;color:var(--ink)}
.theme-desc{font-size:11px;color:var(--muted);line-height:1.35}
.accent-dots{display:flex;align-items:center;gap:6px;flex-wrap:wrap}
.accent-dots button{width:30px;height:30px;padding:0!important;border-radius:50%!important;display:grid;place-items:center;font-size:16px}
.accent-dots button.active{outline:2px solid var(--ink);outline-offset:1px}

/* Favicon Bookmarks Bar (under URL bar) & Home Page Shortcuts */
#bookmarks{overflow:hidden!important}
#bookmarkItems{display:flex;align-items:center;gap:4px;flex:1;min-width:0;overflow:hidden}
#bookmarkItems button{display:inline-flex;align-items:center;gap:6px;height:26px;max-width:168px;padding:0 8px;border-radius:7px;font-size:12px;color:var(--ink);flex:none}
#bookmarkItems button.bm-hidden{display:none!important}
#bookmarkItems button img{width:15px;height:15px;border-radius:3px;flex:none;object-fit:contain}
#bookmarkItems button span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
#bookmarksMore{flex:none;width:28px;height:26px;padding:0!important;display:inline-grid;place-items:center;font-size:16px;font-weight:700;color:var(--ink);border-radius:7px}
#bookmarksMore[hidden]{display:none!important}
#bookmarksOverflow{position:fixed;top:132px;right:10px;z-index:15;width:min(320px,88vw);max-height:min(460px,68vh);overflow:auto;padding:6px;border-radius:var(--glass-rad,12px);background:var(--surface);border:1px solid var(--border);box-shadow:0 16px 44px rgba(0,0,0,.45);display:grid;gap:2px}
#bookmarksOverflow[hidden]{display:none!important}
#bookmarksOverflow button{display:flex;align-items:center;gap:8px;width:100%;padding:7px 10px;border-radius:8px;text-align:left;font-size:12.5px;color:var(--ink)}
#bookmarksOverflow button:hover{background:var(--hover)}
#bookmarksOverflow button img{width:16px;height:16px;border-radius:3px;flex:none;object-fit:contain}
#bookmarksOverflow button span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;flex:1;min-width:0}
:root[data-edition] body[data-style=liquid] #bookmarksOverflow{background:color-mix(in srgb,var(--surface) calc(var(--glass-op) + 28%),rgba(14,14,18,.72))!important;backdrop-filter:blur(22px) saturate(160%);border-color:color-mix(in srgb,var(--ink) var(--glass-bdr),transparent)!important}
.links{display:grid;grid-template-columns:repeat(auto-fill,minmax(145px,1fr));gap:10px}
.links button{display:inline-flex;align-items:center;justify-content:flex-start;gap:9px;height:44px;min-width:0;padding:0 14px;overflow:hidden}
.links button img{width:18px;height:18px;border-radius:4px;flex:none;object-fit:contain}
.links button span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;min-width:0}
.links button.add-shortcut{justify-content:center;border-style:dashed;color:var(--muted)}
.links button.add-shortcut:hover{color:var(--accent)}

/* Browser Data Import & Password Manager cards */
.import-browser-card{display:flex;align-items:center;justify-content:space-between;gap:12px;flex-wrap:wrap;padding:12px;border-radius:var(--glass-rad,12px);border:1px solid var(--border);background:var(--entry);margin-top:8px}
.import-browser-meta{display:grid;gap:3px;min-width:180px;flex:1}
.import-browser-meta strong{font-size:13.5px;color:var(--ink)}
.import-browser-meta small{margin:0;font-size:11.5px;color:var(--muted)}
.import-checks{display:flex;gap:14px;flex-wrap:wrap;margin:6px 0 4px}
.import-checks label{display:inline-flex;align-items:center;gap:6px;flex:none;font-size:12.5px;color:var(--ink);cursor:pointer}
.import-actions{display:flex;gap:8px;flex-wrap:wrap;margin-top:8px}
.pw-row{display:flex;align-items:center;justify-content:space-between;gap:10px;flex-wrap:wrap}
.pw-meta{display:grid;gap:2px;flex:1;min-width:160px}
.pw-meta strong{font-size:13px;color:var(--ink)}
.pw-meta small{margin:0;color:var(--muted);font-size:11.5px}
.pw-actions{display:flex;gap:6px;flex-wrap:wrap}
/* WebGL Liquid Glass Stage & Live Preview Lab */
#lg-webgl-stage{position:fixed;inset:0;width:100vw;height:100vh;pointer-events:none;z-index:0;display:none}
body.lg-webgl-on header,
body.lg-webgl-on nav,
body.lg-webgl-on #bookmarks,
body.lg-webgl-on main{position:relative;z-index:1}
body.lg-webgl-on .tab.active,
body.lg-webgl-on nav form.addr,
body.lg-webgl-on #ramButton,
body.lg-webgl-on .hero .search,
body.lg-webgl-on .links button,
body.lg-webgl-on .toolshelf button,
body.lg-webgl-on #stats div,
body.lg-webgl-on #rail button.on{background:color-mix(in srgb,var(--glass-tint) calc(var(--glass-op) * 0.45),transparent)!important;border-color:color-mix(in srgb,var(--ink) calc(var(--glass-bdr) * 0.65),transparent)!important;box-shadow:none!important}
.lg-preview-wrap{width:100%;margin-top:4px}
#lg-preview-box{position:relative;width:100%;height:176px;border-radius:var(--glass-rad,14px);overflow:hidden;border:1px solid var(--border);cursor:grab;touch-action:none;user-select:none}
#lg-preview-box:active{cursor:grabbing}
#lg-preview-box canvas{position:absolute;inset:0;width:100%;height:100%;display:block;pointer-events:none}

/* === Ultra-Clean Chrome, Smooth Spring Transitions & Scrollbars === */
*{ -webkit-font-smoothing:antialiased }
::-webkit-scrollbar{width:6px;height:6px}
::-webkit-scrollbar-track{background:transparent}
::-webkit-scrollbar-thumb{background:color-mix(in srgb,var(--ink) 18%,transparent);border-radius:999px}
::-webkit-scrollbar-thumb:hover{background:color-mix(in srgb,var(--ink) 32%,transparent)}

header{height:42px;padding:0 10px;gap:6px;border-bottom:1px solid color-mix(in srgb,var(--border) 45%,transparent)}
nav{height:48px;padding:0 12px;gap:6px}
#bookmarks{height:32px;padding:0 12px;gap:4px;border-bottom:1px solid color-mix(in srgb,var(--border) 60%,transparent)}
#center,#negEdLeft,#negEdRight{top:122px!important}
body.no-bookmarks #center,body.no-bookmarks #negEdLeft,body.no-bookmarks #negEdRight{top:90px!important}
body.focus #center,body.focus #negEdLeft,body.focus #negEdRight{top:42px!important}
main{height:calc(100vh - 122px)!important}
.no-bookmarks main{height:calc(100vh - 90px)!important}
.focus.no-bookmarks main{height:calc(100vh - 42px)!important}

.tab{height:30px;font-size:12.5px;font-weight:500;padding:0 8px 0 10px;gap:7px;transition:background .18s cubic-bezier(.22,1,.36,1),color .18s,transform .18s cubic-bezier(.22,1,.36,1)}
.tab.active{font-weight:600}
.tab b{width:18px;height:18px;border-radius:50%;display:inline-grid;place-items:center;font-weight:500;font-size:13px;line-height:1;transition:opacity .14s,background .14s}
.tab b:hover{background:color-mix(in srgb,var(--ink) 16%,transparent)}

nav>button{width:32px;height:32px;border-radius:9px;transition:background .16s cubic-bezier(.22,1,.36,1),transform .16s cubic-bezier(.22,1,.36,1)}
nav>button:active{transform:scale(.92)}
nav form.addr{height:34px;padding:0 11px 0 6px;gap:7px;font-size:13px;position:relative;transition:border-color .18s,box-shadow .18s,background .18s}
nav form.addr>span:not(.eng-switch){opacity:.55;font-size:13px}
nav form.addr:focus-within{border-color:var(--accent);box-shadow:0 0 0 3px color-mix(in srgb,var(--accent) 18%,transparent)}

.hero .search{height:48px;padding:0 14px 0 8px;gap:9px;font-size:14px;position:relative;transition:border-color .2s,box-shadow .2s,transform .2s cubic-bezier(.22,1,.36,1)}
.eng-switch{flex:none;display:inline-flex;align-items:center;gap:3px;height:24px;padding:0 6px;border-radius:8px;cursor:pointer;user-select:none;opacity:1!important;background:color-mix(in srgb,var(--ink) 6%,transparent);border:1px solid color-mix(in srgb,var(--border) 55%,transparent);transition:background .15s,border-color .15s,transform .14s}
.eng-switch.eng-home{height:32px;padding:0 9px;border-radius:11px;gap:4px}
.eng-switch:hover,.eng-switch.open{background:color-mix(in srgb,var(--accent) 18%,var(--entry));border-color:color-mix(in srgb,var(--accent) 52%,var(--border))}
.eng-switch:active{transform:scale(.94)}
.eng-switch svg{width:14px;height:14px;display:block;flex:none}
.eng-switch.eng-home svg{width:17px;height:17px}
.eng-caret{font-style:normal;font-size:9px;line-height:1;opacity:.68;color:var(--ink);transition:transform .16s}
.eng-switch.open .eng-caret{transform:rotate(180deg);opacity:1}
.eng-picker{position:absolute;inset:2px 4px 2px 44px;z-index:30;display:flex;align-items:center;gap:4px;padding:0 6px;border-radius:9px;background:color-mix(in srgb,var(--entry) 98%,var(--toolbar));border:1px solid color-mix(in srgb,var(--accent) 45%,var(--border));box-shadow:0 4px 16px rgba(0,0,0,.28);overflow-x:auto;scrollbar-width:none;animation:enter .14s ease}
.hero{overflow:visible!important}
.eng-picker.eng-picker-home{inset:auto;top:calc(100% + 8px);left:0;width:min(100%,480px);display:grid;grid-template-columns:repeat(auto-fill,minmax(122px,1fr));gap:6px;padding:10px;border-radius:14px;background:color-mix(in srgb,var(--surface) 98%,#0c0c12);border:1px solid color-mix(in srgb,var(--accent) 42%,var(--border));box-shadow:0 18px 46px rgba(0,0,0,.52);backdrop-filter:blur(18px);overflow:visible;z-index:80}
body.wc-right #winControls{order:99;margin-left:auto;flex-direction:row-reverse}
.eng-picker[hidden]{display:none!important}
.eng-opt{display:inline-flex;align-items:center;gap:5px;height:22px;padding:0 7px;border-radius:6px;cursor:pointer;font-size:11.5px;color:var(--muted);user-select:none;white-space:nowrap;transition:background .14s,color .14s}
.eng-picker-home .eng-opt{height:28px;padding:0 9px;font-size:12.5px;border-radius:8px}
.eng-opt svg{width:13px;height:13px;display:block;flex:none}
.eng-picker-home .eng-opt svg{width:15px;height:15px}
.eng-opt b{font-weight:600}
.eng-opt:hover{background:color-mix(in srgb,var(--ink) 10%,transparent);color:var(--ink)}
.eng-opt.active{background:color-mix(in srgb,var(--accent) 22%,var(--entry));color:var(--ink);box-shadow:inset 0 0 0 1px color-mix(in srgb,var(--accent) 45%,transparent)}
.hero .search:focus-within{transform:translateY(-1px);box-shadow:0 10px 28px rgba(0,0,0,.18),0 0 0 3px color-mix(in srgb,var(--accent) 20%,transparent)}
.links button,.toolshelf button{transition:transform .18s cubic-bezier(.22,1,.36,1),border-color .18s,background .18s,box-shadow .18s}
.links button:hover{transform:translateY(-1.5px);box-shadow:0 6px 18px rgba(0,0,0,.14)}
.links button:active,.toolshelf button:active{transform:scale(.98)}
#saveSite{font-size:11.5px;height:24px;padding:0 9px;border-radius:7px}
#turboButton.on{color:#fbbf24!important;background:rgba(251,191,36,.16)!important;box-shadow:0 0 0 1px rgba(251,191,36,.42)}
#turboButton.on svg{fill:#fbbf24;stroke:#fbbf24}
body.turbo-on *{transition-duration:0.001ms!important;animation-duration:0.001ms!important}
.turbo-card{border-color:color-mix(in srgb,#fbbf24 38%,var(--border))!important}
/* Modern Glass First-Run Setup Screen (#welcome) */
#welcome{
 background:radial-gradient(ellipse at 12% 0%,color-mix(in srgb,var(--accent) 26%,transparent),transparent 55%),radial-gradient(ellipse at 92% 100%,rgba(56,189,248,.16),transparent 55%),linear-gradient(155deg,color-mix(in srgb,var(--surface) 97%,#121420),color-mix(in srgb,var(--canvas) 98%,#090b12))!important;
 border:1px solid color-mix(in srgb,var(--accent) 36%,var(--border))!important;
 border-radius:28px!important;
 width:min(620px,94vw)!important;
 padding:26px 30px!important;
 box-shadow:0 36px 110px rgba(0,0,0,.78),inset 0 1px 0 rgba(255,255,255,.16)!important;
 animation:wSpring .4s cubic-bezier(.16,1,.3,1) both!important
}
@keyframes wSpring{from{opacity:0;transform:scale(.93) translateY(14px)}to{opacity:1;transform:none}}
#welcome .w-head-l{display:flex;align-items:center;gap:12px}
#welcome .w-dots{display:flex;gap:7px}
#welcome .w-dots i{width:12px;height:12px;border-radius:50%;display:block;box-shadow:inset 0 1px 0 rgba(255,255,255,.35)}
#welcome .w-dots i.r{background:#FF5F56}#welcome .w-dots i.y{background:#FFBD2E}#welcome .w-dots i.g{background:#27C93F}
#welcome::backdrop{background:rgba(5,7,14,.76)!important;backdrop-filter:blur(16px) saturate(145%)!important}
#welcome .w-head{display:flex;align-items:center;justify-content:space-between;gap:12px;margin-bottom:6px;flex-wrap:wrap}
#welcome h2{font-size:23px!important;font-weight:780;letter-spacing:-.025em;margin:0!important}
#welcome .w-ver{font-size:11px;font-weight:700;padding:4px 10px;border-radius:999px;background:color-mix(in srgb,var(--accent) 18%,transparent);border:1px solid color-mix(in srgb,var(--accent) 45%,transparent);color:var(--accent);letter-spacing:.04em}
#welcome p{font-size:13.2px!important;line-height:1.5;margin:0 0 16px!important}
#welcome .w-grid{display:grid;grid-template-columns:1fr 1fr;gap:10px;margin-bottom:12px}
@media(max-width:560px){#welcome .w-grid{grid-template-columns:1fr}}
#welcome .w-grid label{flex-direction:column;align-items:stretch;gap:6px;padding:10px 12px;border-radius:14px;background:color-mix(in srgb,var(--entry) 80%,transparent);border:1px solid color-mix(in srgb,var(--border) 68%,transparent);margin:0!important;font-size:12px;color:var(--muted)}
#welcome .w-grid select{width:100%;padding:8px 10px!important;border-radius:10px!important;font-size:13px;font-weight:550;color:var(--ink)}
#welcome>label:not(.chk){padding:10px 13px;border-radius:14px;background:color-mix(in srgb,var(--entry) 80%,transparent);border:1px solid color-mix(in srgb,var(--border) 68%,transparent);margin:8px 0!important}
#welcome .w-swatches{gap:7px!important;margin:10px 0 14px!important}
#welcome .w-sw{padding:7px 12px!important;border-radius:999px!important;font-weight:560;transition:transform .14s,border-color .14s,background .14s}
#welcome .w-sw:hover{transform:translateY(-1px);border-color:var(--accent)!important}
#welcome .w-sw.on{box-shadow:0 0 0 2px color-mix(in srgb,var(--accent) 28%,transparent)}
#welcome .w-checks{display:grid;gap:6px;margin-top:10px;padding:10px 13px;border-radius:14px;background:color-mix(in srgb,var(--entry) 56%,transparent);border:1px solid color-mix(in srgb,var(--border) 50%,transparent)}
#welcome .w-checks label.chk{margin:2px 0!important;font-size:13px}
#welcome .w-actions{margin-top:18px!important;gap:10px!important}
#welcome button.w-primary{flex:1;padding:13px 22px!important;border-radius:14px!important;font-size:14.5px;background:linear-gradient(135deg,var(--accent),color-mix(in srgb,var(--accent) 72%,#38bdf8))!important;box-shadow:0 10px 28px color-mix(in srgb,var(--accent) 36%,transparent);transition:transform .15s,filter .15s}
#welcome button.w-primary:hover{transform:translateY(-1.5px);filter:brightness(1.08)}
#welcome button.w-sec{padding:13px 16px!important;border-radius:14px!important}

/* === Multi-Layout UI Engine (Classic, Phi/Basic, Stedding, Hyperspace 3D, Nebula, Void 3D Enhanced) === */
#phiTopRow,#phiSpaces,#phiPinned,.phi-divider,#phiFooter,#phiExpandBtn,#steddingNavSlot,#nebulaTabsBtn,#voidHUD,#voidCanvas,#voidTooltip,#nebulaDrawer{display:none}
body:not([data-layout=classic]){overflow:hidden;background:var(--chrome)!important}

/* Shared Sidebar Architecture (Phi, Stedding, Hyperspace) */
body[data-layout=phi] header,
body[data-layout=stedding] header,
body[data-layout=hyperspace] header{
 position:fixed!important;left:0;top:0;bottom:0;height:100vh!important;
 display:flex!important;flex-direction:column!important;align-items:stretch!important;
 padding:10px!important;gap:8px!important;border-bottom:0!important;
 border-right:1px solid color-mix(in srgb,var(--border) 55%,transparent)!important;
 z-index:4;transition:transform .18s cubic-bezier(.22,1,.36,1),opacity .18s
}
body[data-layout=phi] header{width:248px!important}
body[data-layout=stedding] header{width:264px!important;background:var(--sted-bg,var(--chrome))!important}
body[data-layout=hyperspace] header{width:236px!important;perspective:820px;background:linear-gradient(180deg,color-mix(in srgb,var(--chrome) 92%,#080c18),color-mix(in srgb,var(--canvas) 94%,#050812))!important}
body.phi-collapsed header,body.focus[data-layout=phi] header,body.focus[data-layout=stedding] header,body.focus[data-layout=hyperspace] header{transform:translateX(-100%);opacity:0;pointer-events:none}

body[data-layout=phi] #phiTopRow,body[data-layout=stedding] #phiTopRow,body[data-layout=hyperspace] #phiTopRow{display:flex;align-items:center;justify-content:space-between;gap:6px;height:28px;flex:none;padding:0 2px}
#phiTopRow #winControls{margin-right:0;padding:0}
body.wc-right #phiTopRow{flex-direction:row-reverse}
body.wc-right #phiTopRow #winControls{order:0;margin-left:0}
.phi-top-actions{display:flex;align-items:center;gap:4px}
.phi-icon-btn{width:28px;height:28px;border-radius:8px;display:inline-grid;place-items:center;color:var(--muted);padding:0;transition:background .14s,color .14s}
.phi-icon-btn:hover{background:var(--hover);color:var(--ink)}
.phi-icon-btn svg{width:15px;height:15px;stroke:currentColor;fill:none;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}

body[data-layout=phi] #phiSpaces,body[data-layout=stedding] #phiSpaces{display:flex;align-items:center;gap:4px;padding:3px;border-radius:11px;background:color-mix(in srgb,var(--entry) 70%,transparent);border:1px solid color-mix(in srgb,var(--border) 60%,transparent);flex:none}
#phiSpaces button{flex:1;height:26px;border-radius:8px;display:inline-grid;place-items:center;color:var(--muted);padding:0;transition:background .14s,color .14s}
#phiSpaces button svg{width:14px;height:14px;stroke:currentColor;fill:none;stroke-width:1.8;stroke-linecap:round;stroke-linejoin:round}
#phiSpaces button:hover{color:var(--ink);background:var(--hover)}
#phiSpaces button.active{background:var(--tab-active);color:var(--ink);box-shadow:0 1px 3px rgba(0,0,0,.18)}

body[data-layout=phi] #phiPinned,body[data-layout=stedding] #phiPinned{display:grid;grid-template-columns:1fr 1fr;gap:6px;flex:none}
#phiPinned button{display:flex;align-items:center;gap:7px;height:36px;padding:0 10px;border-radius:10px;background:color-mix(in srgb,var(--entry) 82%,transparent);border:1px solid color-mix(in srgb,var(--border) 55%,transparent);color:var(--ink);font-size:12px;font-weight:520;overflow:hidden;transition:background .15s,border-color .15s,transform .14s}
#phiPinned button:hover{background:var(--tab-active);border-color:color-mix(in srgb,var(--accent) 45%,var(--border));transform:translateY(-1px)}
#phiPinned button img{width:15px;height:15px;border-radius:4px;flex:none;object-fit:contain}
#phiPinned button span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}

body[data-layout=phi] .phi-divider,body[data-layout=stedding] .phi-divider,body[data-layout=hyperspace] .phi-divider{display:block;height:1px;background:color-mix(in srgb,var(--border) 60%,transparent);margin:2px;flex:none}

body[data-layout=phi] #tabs,body[data-layout=stedding] #tabs,body[data-layout=hyperspace] #tabs{display:flex!important;flex-direction:column!important;gap:4px!important;flex:1 1 auto!important;min-height:0!important;overflow-y:auto!important;overflow-x:hidden!important;padding:2px}
body[data-layout=phi] #tabs .tab,body[data-layout=stedding] #tabs .tab,body[data-layout=hyperspace] #tabs .tab{width:100%!important;min-width:0!important;max-width:none!important;height:34px!important;flex:none!important;padding:0 8px 0 10px!important;border-radius:10px!important;gap:9px!important;font-size:12.5px;color:var(--muted);border:1px solid transparent}
body[data-layout=phi] #tabs .tab.active,body[data-layout=stedding] #tabs .tab.active{background:var(--tab-active)!important;color:var(--ink)!important;border-color:color-mix(in srgb,var(--border) 70%,transparent);box-shadow:0 2px 8px rgba(0,0,0,.16)}
body[data-layout=phi] #tabs .tab span,body[data-layout=stedding] #tabs .tab span,body[data-layout=hyperspace] #tabs .tab span{flex:1;min-width:0;text-align:left}

/* Hyperspace 3D Tilted Perspective Tab Cards */
body[data-layout=hyperspace] #tabs .tab{
 height:42px!important;border-radius:12px!important;
 background:linear-gradient(135deg,color-mix(in srgb,var(--entry) 82%,transparent),color-mix(in srgb,var(--surface) 60%,transparent))!important;
 border:1px solid color-mix(in srgb,var(--accent) 22%,var(--border))!important;
 transform:rotateY(10deg) translateZ(0);transform-origin:left center;
 box-shadow:-4px 6px 16px rgba(0,0,0,.28);
 transition:transform .2s cubic-bezier(.22,1,.36,1),border-color .18s,box-shadow .18s
}
body[data-layout=hyperspace] #tabs .tab:hover{transform:rotateY(3deg) translateX(4px) scale(1.02);border-color:color-mix(in srgb,var(--accent) 55%,var(--border))!important;color:var(--ink)}
body[data-layout=hyperspace] #tabs .tab.active{transform:rotateY(0deg) translateX(6px) scale(1.03);border-color:var(--accent)!important;color:var(--ink)!important;box-shadow:0 8px 22px color-mix(in srgb,var(--accent) 26%,rgba(0,0,0,.38))}

body[data-layout=phi] #add,body[data-layout=stedding] #add,body[data-layout=hyperspace] #add{width:100%!important;height:34px!important;flex:none!important;justify-content:flex-start!important;gap:9px!important;padding:0 10px!important;border-radius:10px!important;font-size:12.5px!important;font-weight:500;color:var(--muted)!important;border:1px dashed color-mix(in srgb,var(--border) 75%,transparent)!important}
body[data-layout=phi] #add:hover,body[data-layout=stedding] #add:hover,body[data-layout=hyperspace] #add:hover{transform:none!important;color:var(--ink)!important;border-style:solid!important;border-color:color-mix(in srgb,var(--accent) 50%,var(--border))!important}
body[data-layout=phi] #add::after,body[data-layout=stedding] #add::after,body[data-layout=hyperspace] #add::after{content:attr(data-label);font-size:12.5px}

body[data-layout=phi] #phiFooter,body[data-layout=stedding] #phiFooter,body[data-layout=hyperspace] #phiFooter{display:flex;align-items:center;justify-content:space-between;gap:6px;padding-top:6px;border-top:1px solid color-mix(in srgb,var(--border) 50%,transparent);flex:none}
.phi-brand-pill{font-size:10.5px;font-weight:700;letter-spacing:.12em;color:var(--muted);padding-left:4px;user-select:none}

/* Phi & Hyperspace Top Nav */
body[data-layout=phi] nav{position:fixed!important;top:0;left:248px;right:0;height:54px!important;padding:0 10px 0 8px!important;gap:5px!important;background:var(--chrome)!important;border-bottom:0!important;z-index:3}
body[data-layout=hyperspace] nav{position:fixed!important;top:0;left:236px;right:0;height:50px!important;padding:0 10px 0 8px!important;gap:5px!important;background:transparent!important;border-bottom:0!important;z-index:3}
body.phi-collapsed[data-layout=phi] nav,body.phi-collapsed[data-layout=hyperspace] nav{left:0!important}
body.phi-collapsed[data-layout=phi] #phiExpandBtn,body.phi-collapsed[data-layout=hyperspace] #phiExpandBtn,body.phi-collapsed[data-layout=stedding] #phiExpandBtn{display:inline-grid!important}

/* Stedding (Arc-Style): URL Bar & Compact Nav Docked Inside Left Sidebar, ZERO Top Chrome! */
body[data-layout=stedding] nav{
 position:fixed!important;left:10px;top:44px;width:244px;height:auto!important;
 flex-wrap:wrap;padding:0!important;gap:4px!important;background:transparent!important;border:0!important;z-index:5
}
body[data-layout=stedding] nav form.addr{order:-1;flex:1 0 100%!important;height:34px!important;border-radius:10px!important;margin-bottom:2px}
body[data-layout=stedding] nav>button{width:29px!important;height:29px!important}
body[data-layout=stedding] nav #ramButton{display:none!important}
body[data-layout=stedding] #phiSpaces{margin-top:78px}
body.phi-collapsed[data-layout=stedding] nav{left:8px;top:8px;width:auto;background:var(--surface)!important;padding:4px 6px!important;border-radius:12px;border:1px solid var(--border)!important;box-shadow:0 8px 24px rgba(0,0,0,.35)}
body.phi-collapsed[data-layout=stedding] nav form.addr{flex:0 1 280px!important;margin-bottom:0}

/* Right Framed Content Islands */
body[data-layout=phi] main,body[data-layout=phi] #center{position:fixed!important;top:54px!important;left:254px!important;right:6px!important;bottom:6px!important;height:auto!important;border-radius:14px!important;border:1px solid color-mix(in srgb,var(--border) 75%,transparent)!important}
body[data-layout=phi]:not(.no-bookmarks) main,body[data-layout=phi]:not(.no-bookmarks) #center{top:82px!important}
body[data-layout=phi] #bookmarks{position:fixed!important;top:54px;left:248px;right:0;height:28px!important;background:var(--chrome)!important;border:0!important;z-index:3}
body.phi-collapsed[data-layout=phi] main,body.phi-collapsed[data-layout=phi] #center{left:6px!important}
body.phi-collapsed[data-layout=phi] #bookmarks{left:0!important}
</style>
<script>
(()=>{
 const h=document.querySelector('header'),n=document.querySelector('nav'),m=document.querySelector('main');
 if(!h||!n||!m||document.getElementById('phiTopRow'))return;

 // 1. Sidebar Chrome Elements (used in Phi, Stedding, Hyperspace)
 const topRow=document.createElement('div');topRow.id='phiTopRow';
 const topActions=document.createElement('div');topActions.className='phi-top-actions';
 const searchBtn=document.createElement('button');searchBtn.id='phiSearchTabs';searchBtn.className='phi-icon-btn';
 searchBtn.innerHTML='<svg viewBox="0 0 24 24"><circle cx="11" cy="11" r="7"/><path d="M20 20l-3.5-3.5"/></svg>';
 searchBtn.onclick=()=>{const a=document.getElementById('address');if(a){a.focus();a.select();}};
 const toggleBtn=document.createElement('button');toggleBtn.id='phiSidebarToggle';toggleBtn.className='phi-icon-btn';
 toggleBtn.innerHTML='<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="3"/><path d="M9 4v16"/></svg>';
 const expandBtn=document.createElement('button');expandBtn.id='phiExpandBtn';expandBtn.className='phi-icon-btn';
 expandBtn.innerHTML='<svg viewBox="0 0 24 24"><rect x="3" y="4" width="18" height="16" rx="3"/><path d="M9 4v16"/></svg>';
 n.prepend(expandBtn);

 let sidebarOpen=true;
 function setSidebar(open){
  sidebarOpen=open;
  document.body.classList.toggle('phi-collapsed',!open);
  chrome.webview.postMessage('sidebar '+(open?'1':'0'));
 }
 toggleBtn.onclick=()=>setSidebar(!sidebarOpen);
 expandBtn.onclick=()=>setSidebar(true);
 topActions.append(searchBtn,toggleBtn);
 topRow.append(topActions);

 // Spaces Strip (with Stedding Arc-style color tinting!)
 const spaces=document.createElement('div');spaces.id='phiSpaces';
 const spaceDefs=[
  ['Genel','<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9"/><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18"/></svg>',null,'#1C2B33'],
  ['Çalışma','<svg viewBox="0 0 24 24"><rect x="3" y="7" width="18" height="13" rx="2"/><path d="M8 7V5a2 2 0 0 1 2-2h4a2 2 0 0 1 2 2v2"/></svg>','github.com','#162538'],
  ['Medya','<svg viewBox="0 0 24 24"><polygon points="6 4 20 12 6 20 6 4"/></svg>','youtube.com','#2B2118'],
  ['Ayarlar','<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M2 12h3M19 12h3"/></svg>','settings','#26192C']
 ];
 spaceDefs.forEach(([label,svg,action,tint],idx)=>{
  const b=document.createElement('button');b.title=label;b.innerHTML=svg;
  if(idx===0)b.classList.add('active');
  b.onclick=()=>{
   spaces.querySelectorAll('button').forEach(x=>x.classList.remove('active'));
   b.classList.add('active');
   document.documentElement.style.setProperty('--sted-bg',tint);
   if(action==='settings')chrome.webview.postMessage('settings-tab');
   else if(action)chrome.webview.postMessage('go '+action);
  };
  spaces.append(b);
 });

 // 2-Column Pinned Grid
 const pinned=document.createElement('div');pinned.id='phiPinned';
 for(const [name,site] of [['Google','google.com'],['YouTube','youtube.com'],['GitHub','github.com'],['Wikipedia','wikipedia.org']]){
  const b=document.createElement('button');b.title=name;
  const img=document.createElement('img');img.referrerPolicy='no-referrer';
  img.src='https://www.google.com/s2/favicons?sz=32&domain='+encodeURIComponent(site);
  const sp=document.createElement('span');sp.textContent=name;
  b.append(img,sp);b.onclick=()=>chrome.webview.postMessage('go '+site);
  pinned.append(b);
 }
 const div1=document.createElement('div');div1.className='phi-divider';
 const footer=document.createElement('div');footer.id='phiFooter';
 const brand=document.createElement('span');brand.className='phi-brand-pill';brand.textContent='NEGATIVE';
 const cfgBtn=document.createElement('button');cfgBtn.className='phi-icon-btn';
 cfgBtn.innerHTML='<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="3"/><path d="M12 2v3M12 19v3M4.9 4.9l2.1 2.1M17 17l2.1 2.1M2 12h3M19 12h3"/></svg>';
 cfgBtn.onclick=()=>chrome.webview.postMessage('settings-tab');
 footer.append(brand,cfgBtn);
 h.prepend(topRow,spaces,pinned,div1);
 h.append(footer);

 // 2. Nebula & Void Spatial Tab Pill + Drawer
 const nebulaBtn=document.createElement('button');nebulaBtn.id='nebulaTabsBtn';nebulaBtn.textContent='Tabs (1)';
 const settingsBtn=document.getElementById('settings');
 if(settingsBtn)n.insertBefore(nebulaBtn,settingsBtn);else n.append(nebulaBtn);
 const drawer=document.createElement('div');drawer.id='nebulaDrawer';
 document.body.append(drawer);
 function renderDrawer(){
  const loc=document.documentElement.lang||'tr';
  const list=[...document.querySelectorAll('#tabs .tab')];
  nebulaBtn.textContent=(loc==='ru'?'Вкладки':loc==='en'?'Tabs':'Sekmeler')+' ('+list.length+')';
  if(!drawer.classList.contains('open'))return;
  drawer.innerHTML='<div style="display:flex;align-items:center;justify-content:space-between;gap:10px"><strong>'+(loc==='ru'?'Открытые вкладки':loc==='en'?'Open Tabs':'Açık Sekmeler')+'</strong><div style="display:flex;gap:8px"><button id="nebNewTab" style="padding:6px 12px;border:1px solid var(--border)">+ '+(loc==='ru'?'Новая вкладка':loc==='en'?'New tab':'Yeni sekme')+'</button><button id="nebClose" style="padding:6px 12px;border:1px solid var(--border)">×</button></div></div><div class="nebula-grid"></div>';
  drawer.querySelector('#nebNewTab').onclick=()=>{drawer.classList.remove('open');chrome.webview.postMessage('new');};
  drawer.querySelector('#nebClose').onclick=()=>drawer.classList.remove('open');
  const grid=drawer.querySelector('.nebula-grid');
  list.forEach(tb=>{
   const id=tb.id.slice(1);
   const c=document.createElement('button');c.className='nebula-card'+(tb.classList.contains('active')?' active':'');
   const sp=document.createElement('span');sp.style.cssText='flex:1;overflow:hidden;text-overflow:ellipsis;white-space:nowrap';sp.textContent=tb.querySelector('span')?.textContent||'Tab';
   const x=document.createElement('b');x.textContent='×';x.style.cssText='padding:2px 6px;border-radius:6px';
   c.append(sp,x);
   c.onclick=e=>{if(e.target===x){chrome.webview.postMessage('close '+id);setTimeout(renderDrawer,120);}else{drawer.classList.remove('open');chrome.webview.postMessage('select '+id);}};
   grid.append(c);
  });
 }
 nebulaBtn.onclick=()=>{drawer.classList.toggle('open');renderDrawer();};
 new MutationObserver(()=>renderDrawer()).observe(document.getElementById('tabs'),{childList:true,subtree:true,attributes:true});

 // Allow dragging window from top nav empty area in Basic layout
 n.addEventListener('pointerdown',e=>{
  if(e.button!==0||e.detail>1||document.body.dataset.layout==='classic')return;
  if(e.target.closest('button,input,select,form,.eng-switch,.eng-picker'))return;
  chrome.webview.postMessage('win-drag');
 });
 n.addEventListener('dblclick',e=>{
  if(document.body.dataset.layout==='classic')return;
  if(e.target.closest('button,input,select,form,.eng-switch,.eng-picker'))return;
  chrome.webview.postMessage('win-max');
 });

 // Sync DOM placement & localized labels whenever layout or language changes
 window.__negLayoutSync=(layout,loc)=>{
  const wc=document.getElementById('winControls');
  const addBtn=document.getElementById('add');
  if(addBtn)addBtn.dataset.label=loc==='ru'?'Новая вкладка':loc==='en'?'New tab':'Yeni sekme';
  if(wc){
   if(layout==='phi')topRow.prepend(wc);
   else h.prepend(wc);
  }
  brand.textContent='NEGATIVE';
 };
})();
</script>
<style>
</style>


"####;

pub const LOCALIZATION_HTML: &str = r####"<script>
const I18n=(()=>{
    const languages={tr:'Türkçe',en:'English',ru:'Русский',de:'Deutsch',fr:'Français',es:'Español',it:'Italiano'};
    const columns=['tr','en','ru','de','fr','es','it'];
    const phrases=new Map();
    const table=[
        'Tarayıcı profilleri|Browser profiles|Профили браузера|Browserprofile|Profils du navigateur|Perfiles del navegador|Profili del browser',
        'Klavye kısayolları|Keyboard shortcuts|Сочетания клавиш|Tastenkürzel|Raccourcis clavier|Atajos de teclado|Scorciatoie da tastiera',
        'Okuma listesi|Reading list|Список для чтения|Leseliste|Liste de lecture|Lista de lectura|Elenco lettura',
        'Gizlilik merkezi|Privacy center|Центр конфиденциальности|Datenschutzcenter|Centre de confidentialité|Centro de privacidad|Centro privacy',
        'Ayarlarda ara|Search settings|Поиск в настройках|Einstellungen durchsuchen|Rechercher dans les paramètres|Buscar en ajustes|Cerca nelle impostazioni',
        'Ana sayfa|Home|Главная|Startseite|Accueil|Inicio|Pagina iniziale',
        'Sayfada bul|Find on page|Найти на странице|Auf Seite suchen|Rechercher dans la page|Buscar en la página|Trova nella pagina',
        'Şifre yöneticisi|Password manager|Менеджер паролей|Passwortmanager|Gestionnaire de mots de passe|Gestor de contraseñas|Gestore delle password',
        'Dosya aç…|Open file…|Открыть файл…|Datei öffnen…|Ouvrir un fichier…|Abrir archivo…|Apri file…',
        'Sekme menüsü|Tab menu|Меню вкладки|Tab-Menü|Menu de l’onglet|Menú de pestaña|Menu della scheda',
        'Sayfa içi gezinme|Same-document navigation|Переход внутри страницы|Navigation im selben Dokument|Navigation dans la page|Navegación en el mismo documento|Navigazione nello stesso documento',
        'Protokol|Protocol|Протокол|Protokoll|Protocole|Protocolo|Protocollo',
        'Sekme görev yöneticisi|Tab task manager|Диспетчер вкладок|Tab-Task-Manager|Gestionnaire d’onglets|Administrador de pestañas|Gestione attività delle schede',
        'Açık sekme eşiği|Open-tab threshold|Порог открытых вкладок|Schwelle für offene Tabs|Seuil d’onglets ouverts|Umbral de pestañas abiertas|Soglia di schede aperte',
        'Eşik aşılırsa eski arka plan sekmeleri uyutulur.|Above the threshold, older background tabs are suspended.|При превышении порога старые фоновые вкладки приостанавливаются.|Über der Schwelle werden ältere Hintergrund-Tabs angehalten.|Au-delà du seuil, les anciens onglets en arrière-plan sont suspendus.|Al superar el umbral se suspenden las pestañas antiguas en segundo plano.|Oltre la soglia vengono sospese le schede in secondo piano meno recenti.',
        'Açık sekme eşiği aşıldı.|Open-tab threshold exceeded.|Превышен порог открытых вкладок.|Schwelle für offene Tabs überschritten.|Seuil d’onglets ouverts dépassé.|Se ha superado el umbral de pestañas abiertas.|Soglia di schede aperte superata.',
        'Reklam engelleyici|Ad blocker|Блокировщик рекламы|Werbeblocker|Bloqueur de publicités|Bloqueador de anuncios|Blocco degli annunci',
        'İzleyici engelleyici|Tracker blocker|Блокировщик трекеров|Tracker-Blocker|Bloqueur de traqueurs|Bloqueador de rastreadores|Blocco dei tracker',
        'Yaygın üçüncü taraf reklam ve izleyici alan adlarını engeller.|Blocks common third-party ad and tracking domains.|Блокирует распространённые сторонние рекламные домены и трекеры.|Blockiert bekannte Werbe- und Tracking-Domains von Drittanbietern.|Bloque les domaines publicitaires et de suivi tiers courants.|Bloquea dominios comunes de anuncios y rastreo de terceros.|Blocca i domini pubblicitari e di tracciamento di terze parti più comuni.',
        'Ekran dışı görselleri ertele|Defer offscreen images|Откладывать загрузку изображений вне экрана|Bilder außerhalb des Sichtbereichs später laden|Différer les images hors écran|Aplazar imágenes fuera de pantalla|Rinvia il caricamento delle immagini fuori schermo',
        'Adres yazarken HTTPS ön bağlantısı|HTTPS preconnect while typing|Предварительное HTTPS-подключение при вводе|HTTPS-Vorverbindung bei der Eingabe|Préconnexion HTTPS pendant la saisie|Preconexión HTTPS al escribir|Preconnessione HTTPS durante la digitazione',
        'Ön bağlantı, yazıp henüz açmadığınız alan adlarına bağlanabilir.|Preconnect can contact typed domains before you visit them.|Предварительное подключение может связаться с введёнными доменами до их открытия.|Die Vorverbindung kann eingegebene Domains vor dem Aufruf kontaktieren.|La préconnexion peut contacter un domaine saisi avant son ouverture.|La preconexión puede contactar con dominios escritos antes de abrirlos.|La preconnessione può contattare i domini digitati prima di aprirli.',
        'Süreç RAM’i ve CPU için Chromium görev yöneticisini açın.|Open Chromium Task Manager for process RAM and CPU.|Откройте диспетчер задач Chromium, чтобы посмотреть память и ЦП процессов.|Öffnen Sie den Chromium-Task-Manager für Prozess-RAM und CPU.|Ouvrez le gestionnaire des tâches de Chromium pour consulter la mémoire et le processeur.|Abre el administrador de tareas de Chromium para ver la RAM y la CPU de los procesos.|Apri Gestione attività di Chromium per vedere RAM e CPU dei processi.',
        'Ölçümleri yenile|Refresh measurements|Обновить измерения|Messwerte aktualisieren|Actualiser les mesures|Actualizar mediciones|Aggiorna le misurazioni',
        'Süreç RAM’i|Process RAM|Память процесса|Prozess-RAM|Mémoire du processus|RAM del proceso|RAM del processo',
        'Paylaşımlı|Shared|Общая|Geteilt|Partagée|Compartida|Condivisa',
        'Sekme kilitli|Tab is locked|Вкладка заблокирована|Tab ist gesperrt|Onglet verrouillé|Pestaña bloqueada|Scheda bloccata',
        'Hoş geldiniz|Welcome|Добро пожаловать|Willkommen|Bienvenue|Te damos la bienvenida|Benvenuto',
        'Dil|Language|Язык|Sprache|Langue|Idioma|Lingua',
        'Masaüstü kısayolu oluştur|Create desktop shortcut|Создать ярлык на рабочем столе|Desktopverknüpfung erstellen|Créer un raccourci sur le bureau|Crear un acceso directo en el escritorio|Crea un collegamento sul desktop',
        'Varsayılan tarayıcı ayarlarını aç|Open default browser settings|Открыть настройки браузера по умолчанию|Standardbrowser-Einstellungen öffnen|Ouvrir les réglages du navigateur par défaut|Abrir los ajustes del navegador predeterminado|Apri le impostazioni del browser predefinito',
        'Devam et|Continue|Продолжить|Weiter|Continuer|Continuar|Continua',
        'Vazgeç|Cancel|Отмена|Abbrechen|Annuler|Cancelar|Annulla',
        'Web’de arayın veya adres girin|Search the web or enter an address|Поиск или адрес сайта|Suchen oder Adresse eingeben|Rechercher ou saisir une adresse|Buscar o introducir una dirección|Cerca o inserisci un indirizzo',
        'Web’de ara|Search the web|Поиск в интернете|Im Web suchen|Rechercher sur le Web|Buscar en la web|Cerca sul Web',
        'Yeni sekme|New tab|Новая вкладка|Neuer Tab|Nouvel onglet|Nueva pestaña|Nuova scheda',
        'Hızlı erişim|Quick access|Быстрый доступ|Schnellzugriff|Accès rapide|Acceso rápido|Accesso rapido',
        'Kısayol kaydet|Save shortcut|Сохранить ярлык|Verknüpfung speichern|Enregistrer le raccourci|Guardar acceso directo|Salva collegamento',
        'Yüklenen sayfa|Pages loaded|Загружено страниц|Geladene Seiten|Pages chargées|Páginas cargadas|Pagine caricate',
        'Ortalama yükleme|Average load time|Среднее время загрузки|Mittlere Ladezeit|Temps de chargement moyen|Tiempo medio de carga|Tempo medio di caricamento',
        'Uyuyan sekme|Sleeping tabs|Спящие вкладки|Ruhende Tabs|Onglets en veille|Pestañas suspendidas|Schede in sospensione',
        'Posta Kutusu|Inbox|Входящие|Posteingang|Boîte de réception|Bandeja de entrada|Posta in arrivo',
        'Kontrol merkezi|Control center|Центр управления|Kontrollzentrum|Centre de contrôle|Centro de control|Centro di controllo',
        'Geri|Back|Назад|Zurück|Précédent|Atrás|Indietro',
        'İleri|Forward|Вперёд|Vorwärts|Suivant|Adelante|Avanti',
        'Yenile|Reload|Обновить|Neu laden|Actualiser|Recargar|Ricarica',
        'Ara|Search|Поиск|Suchen|Rechercher|Buscar|Cerca',
        'Kapat|Close|Закрыть|Schließen|Fermer|Cerrar|Chiudi',
        'Gizli pencere|Private window|Приватное окно|Privates Fenster|Fenêtre privée|Ventana privada|Finestra privata',
        'Uyuyor|Sleeping|Спит|Ruht|En veille|Suspendida|In sospensione',
        'Sekme radarı|Tab radar|Обзор вкладок|Tab-Übersicht|Vue des onglets|Vista de pestañas|Panoramica delle schede',
        'Komut paleti|Command palette|Палитра команд|Befehlspalette|Palette de commandes|Paleta de comandos|Tavolozza dei comandi',
        'Çalışma alanları|Workspaces|Рабочие области|Arbeitsbereiche|Espaces de travail|Espacios de trabajo|Aree di lavoro',
        'İndirilenler|Downloads|Загрузки|Downloads|Téléchargements|Descargas|Download',
        'Performans|Performance|Производительность|Leistung|Performances|Rendimiento|Prestazioni',
        'Ağ izleme|Network monitor|Монитор сети|Netzwerkmonitor|Moniteur réseau|Monitor de red|Monitor di rete',
        'Notlar ve pano|Notes and clipboard|Заметки и буфер обмена|Notizen und Zwischenablage|Notes et presse-papiers|Notas y portapapeles|Note e appunti',
        'Yer işaretleri|Bookmarks|Закладки|Lesezeichen|Favoris|Marcadores|Segnalibri',
        'Site profilleri|Site profiles|Профили сайтов|Website-Profile|Profils de site|Perfiles de sitios|Profili dei siti',
        'Ayarlar|Settings|Настройки|Einstellungen|Paramètres|Ajustes|Impostazioni',
        'İzin merkezi|Permissions|Разрешения|Berechtigungen|Autorisations|Permisos|Autorizzazioni',
        'Eklentiler|Extensions|Расширения|Erweiterungen|Extensions|Extensiones|Estensioni',
        'Geçmiş|History|История|Verlauf|Historique|Historial|Cronologia',
        'Hakkında|About|О браузере|Über|À propos|Acerca de|Informazioni',
        'İstatistikler|Statistics|Статистика|Statistik|Statistiques|Estadísticas|Statistiche',
        'Dil ve Windows ayarları|Language and Windows settings|Язык и параметры Windows|Sprache und Windows-Einstellungen|Langue et paramètres Windows|Idioma y ajustes de Windows|Lingua e impostazioni di Windows',
        'Yer işaretleri çubuğu|Bookmarks bar|Панель закладок|Lesezeichenleiste|Barre de favoris|Barra de marcadores|Barra dei segnalibri',
        'Geçmişten ve yer işaretlerinden arama önerileri|Search suggestions from history and bookmarks|Подсказки из истории и закладок|Suchvorschläge aus Verlauf und Lesezeichen|Suggestions issues de l’historique et des favoris|Sugerencias del historial y los marcadores|Suggerimenti da cronologia e segnalibri',
        'Sağ üstte bellek göstergesi|Show memory in the toolbar|Показывать память на панели|Speicheranzeige in der Symbolleiste|Afficher la mémoire dans la barre d’outils|Mostrar memoria en la barra|Mostra memoria nella barra',
        'Yeni sekmede istatistikler|New-tab statistics|Статистика на новой вкладке|Statistik im neuen Tab|Statistiques du nouvel onglet|Estadísticas en pestaña nueva|Statistiche nella nuova scheda',
        'Animasyonlar|Animations|Анимация|Animationen|Animations|Animaciones|Animazioni',
        'Arka plan işleme (multi-thread)|Optional background processing|Фоновая обработка (многопоточность)|Hintergrundverarbeitung (mehrere Threads)|Traitement en arrière-plan (multithread)|Procesamiento en segundo plano (multihilo)|Elaborazione in background (multithread)',
        'Eklenti simgelerini, ekran görüntüsü dosyalarını ve ayar yazımlarını arka planda hazırlar. Web ağı ile sayfa görsellerini Chromium işler.|Prepares icons, screenshots and settings in the background. Chromium handles networking and page images.|Готовит значки, снимки экрана и настройки в фоне. Сеть и изображения страниц обрабатывает Chromium.|Bereitet Symbole, Bildschirmfotos und Einstellungen im Hintergrund vor. Chromium verarbeitet Netzwerk und Seitenbilder.|Prépare les icônes, les captures et les réglages en arrière-plan. Chromium gère le réseau et les images des pages.|Prepara iconos, capturas y ajustes en segundo plano. Chromium gestiona la red y las imágenes de las páginas.|Prepara icone, schermate e impostazioni in background. Chromium gestisce la rete e le immagini delle pagine.',
        'Kısa açılış animasyonu|Short startup animation|Короткая анимация запуска|Kurze Startanimation|Animation de démarrage courte|Animación breve de inicio|Breve animazione di avvio',
        'Gezinme geçmişi ve aramaları kaydet|Save browsing and search history|Сохранять историю и поисковые запросы|Browser- und Suchverlauf speichern|Enregistrer l’historique et les recherches|Guardar el historial y las búsquedas|Salva cronologia e ricerche',
        'Son oturumun sekmelerini kaydet|Save last session tabs|Сохранять вкладки последнего сеанса|Tabs der letzten Sitzung speichern|Enregistrer les onglets de la dernière session|Guardar pestañas de la última sesión|Salva le schede dell’ultima sessione',
        'Görünüm|Appearance|Внешний вид|Darstellung|Apparence|Apariencia|Aspetto',
        'Arayüz stili|Interface style|Стиль интерфейса|Oberflächenstil|Style d’interface|Estilo de interfaz|Stile interfaccia',
        'Arayüz düzeni|Interface layout|Макет интерфейса|Oberflächenlayout|Disposition|Diseño de interfaz|Layout interfaccia',
        'Klasik|Classic|Классический|Klassisch|Classique|Clásico|Classico',
        'Basic|Basic|Базовый|Basis|Basique|Básico|Base',
        '3D Uzay|3D Space|3D Космос|3D-Raum|Espace 3D|Espacio 3D|Spazio 3D',
        'Ana sayfada arama motorunu aç (Google/DuckDuckGo vb.)|Use search engine as Home page (Google/DuckDuckGo, etc.)|Открывать поисковик на главной (Google/DuckDuckGo и др.)|Suchmaschine als Startseite nutzen|Moteur de recherche en page d’accueil|Usar buscador como página de inicio|Usa motore di ricerca come home',
        'Turbo Mod (Maksimum Hız)|Turbo Mode (Maximum Speed)|Турбо-режим (Макс. скорость)|Turbo-Modus (Max. Tempo)|Mode Turbo (Vitesse max)|Modo Turbo (Máxima velocidad)|Modalità Turbo (Massima velocità)',
        'Her şeyi en üst hız ayarlarına alır: yüksek CPU önceliği, bağlantı ön yükleme, anlık tepki|Maximizes speed: high CPU priority, hover prefetch, zero-delay UI, and aggressive optimizations|Включает максимум скорости: высокий приоритет ЦП, предзагрузка ссылок и мгновенный отклик|Maximiert die Geschwindigkeit: hohe CPU-Priorität, Link-Vorladen, sofortige Reaktion|Maximise la vitesse : priorité CPU élevée, préchargement au survol, réponse instantanée|Maximiza la velocidad: prioridad alta de CPU, precarga de enlaces y respuesta instantánea|Massimizza la velocità: priorità CPU alta, precaricamento link e risposta istantanea',
        'Turbo Modu Etkinleştir|Enable Turbo Mode|Включить Турбо-режим|Turbo-Modus aktivieren|Activer le mode Turbo|Activar modo Turbo|Attiva modalità Turbo',
        'Yüksek CPU önceliği (Windows HIGH_PRIORITY)|High CPU priority (Windows HIGH_PRIORITY)|Высокий приоритет ЦП (Windows HIGH_PRIORITY)|Hohe CPU-Priorität (Windows HIGH_PRIORITY)|Priorité CPU élevée (Windows HIGH_PRIORITY)|Prioridad alta de CPU (Windows HIGH_PRIORITY)|Priorità CPU alta (Windows HIGH_PRIORITY)',
        'Bağlantı üzerine gelince ön yükleme (Hover Prefetch)|Prefetch links on hover (DNS + TLS + Prefetch)|Предзагрузка ссылок при наведении (Hover Prefetch)|Links beim Darüberfahren vorladen|Précharger les liens au survol|Precargar enlaces al pasar el cursor|Precarica link al passaggio del mouse',
        'Sayfa animasyonlarını sıfırla (0ms tepki)|Disable page animations (0ms response)|Отключить анимации страниц (отклик 0 мс)|Seitenanimationen deaktivieren (0 ms)|Désactiver les animations des pages (0 ms)|Desactivar animaciones de página (0 ms)|Disattiva animazioni pagina (0 ms)',
        'Harici web yazı tiplerini engelle (Ultra hızlı metin)|Block external web fonts (Ultra-fast text)|Блокировать внешние веб-шрифты (мгновенный текст)|Externe Web-Schriftarten blockieren|Bloquer les polices web externes|Bloquear fuentes web externas|Blocca font web esterni',
        'Turbo Mod Açık|Turbo Mode Enabled|Турбо-режим включён|Turbo-Modus aktiv|Mode Turbo activé|Modo Turbo activado|Modalità Turbo attiva',
        'Turbo Mod Kapalı|Turbo Mode Disabled|Турбо-режим выключен|Turbo-Modus aus|Mode Turbo désactivé|Modo Turbo desactivado|Modalità Turbo disattivata',
        'Tarayıcı Altyapısı (Motor Seçimi)|Browser Engine (Rendering Engine)|Движок браузера (Выбор ядра)|Browser-Engine (Rendering-Engine)|Moteur du navigateur|Motor del navegador|Motore del browser',
        'WebKit kullanılmaz. Chromium (tam eklenti + GPU), Bağımsız Chromium veya NEGATIVE Saf Rust Motoru arasında geçiş yapın.|Zero WebKit. Switch between Chromium (full extensions + GPU), Standalone Chromium folder, or NEGATIVE Pure Rust Engine.|Без WebKit. Переключайтесь между Chromium (расширения + GPU), автономным Chromium или чистым Rust-движком NEGATIVE.|Kein WebKit. Wechsel zwischen Chromium, eigenständigem Chromium oder der reinen Rust-Engine.|Sans WebKit. Basculez entre Chromium, Chromium autonome ou le moteur pur Rust NEGATIVE.|Sin WebKit. Cambia entre Chromium, Chromium independiente o el motor puro Rust NEGATIVE.|Senza WebKit. Passa da Chromium a Chromium autonomo o al motore puro Rust NEGATIVE.',
        'Aktif altyapı|Active engine|Активный движок|Aktive Engine|Moteur actif|Motor activo|Motore attivo',
        'Chromium (Blink + V8 · Tam Eklenti & GPU)|Chromium (Blink + V8 · Full Extensions & GPU)|Chromium (Blink + V8 · Расширения и GPU)|Chromium (Blink + V8 · Erweiterungen & GPU)|Chromium (Blink + V8 · Extensions & GPU)|Chromium (Blink + V8 · Extensiones y GPU)|Chromium (Blink + V8 · Estensioni & GPU)',
        'Firefox / Gecko Uyumluluk Profili (Eklentiler Çalışır)|Firefox / Gecko Compatibility Profile (Extensions Work)|Профиль Firefox / Gecko (Расширения работают)|Firefox / Gecko-Kompatibilitätsprofil (Erweiterungen aktiv)|Profil Firefox / Gecko (Extensions actives)|Perfil Firefox / Gecko (Extensiones activas)|Profilo Firefox / Gecko (Estensioni attive)',
        'Bağımsız Chromium (Taşınabilir Motor Klasörü)|Standalone Chromium (Portable Engine Folder)|Автономный Chromium (Портативная папка)|Eigenständiges Chromium (Portabler Ordner)|Chromium autonome (Dossier portable)|Chromium independiente (Carpeta portátil)|Chromium autonomo (Cartella portatile)',
        'NEGATIVE Saf Rust Motoru (WinHTTP + Rust HTML · 0 JS)|NEGATIVE Pure Rust Engine (WinHTTP + Rust HTML · 0 JS)|Чистый Rust-движок NEGATIVE (WinHTTP + HTML · 0 JS)|NEGATIVE Reine Rust-Engine (WinHTTP + HTML · 0 JS)|Moteur Pur Rust NEGATIVE (WinHTTP + HTML · 0 JS)|Motor Puro Rust NEGATIVE (WinHTTP + HTML · 0 JS)|Motore Puro Rust NEGATIVE (WinHTTP + HTML · 0 JS)',
        'Klasörü Kaydet|Save Folder|Сохранить папку|Ordner speichern|Enregistrer le dossier|Guardar carpeta|Salva cartella',
        'Tarayıcı altyapısı güncellendi|Browser engine updated|Движок браузера обновлён|Browser-Engine aktualisiert|Moteur du navigateur mis à jour|Motor del navegador actualizado|Motore del browser aggiornato',
        'Arama motoru|Search engine|Поисковая система|Suchmaschine|Moteur de recherche|Buscador|Motore di ricerca',
        'Pencere düğmeleri konumu|Window buttons position|Положение кнопок окна|Position der Fenstertasten|Position des boutons|Posición de botones|Posizione pulsanti',
        'Sol (macOS)|Left (macOS)|Слева (macOS)|Links (macOS)|À gauche (macOS)|Izquierda (macOS)|Sinistra (macOS)',
        'Sağ (Windows)|Right (Windows)|Справа (Windows)|Rechts (Windows)|À droite (Windows)|Derecha (Windows)|Destra (Windows)',
        'Otomatik (Sistem)|Auto (System)|Авто (Система)|Automatisch (System)|Auto (Système)|Auto (Sistema)|Auto (Sistema)',
        'Güncellemeleri denetle|Check for updates|Проверить обновления|Nach Updates suchen|Vérifier les mises à jour|Buscar actualizaciones|Controlla aggiornamenti',
        'Piksel yengeç animasyonunu izle|Replay pixel crab intro|Повторить анимацию краба|Krabben-Intro wiederholen|Rejouer l’intro crabe|Repetir intro cangrejo|Ripeti intro granchio',
        'Ana sayfa düğmesini göster|Show Home button|Показывать кнопку «Главная»|Startseite-Schaltfläche anzeigen|Afficher le bouton Accueil|Mostrar botón Inicio|Mostra pulsante Home',
        'İndirilenler düğmesini göster|Show Downloads button|Показывать кнопку «Загрузки»|Downloads-Schaltfläche anzeigen|Afficher Téléchargements|Mostrar botón Descargas|Mostra pulsante Download',
        'Eklentiler düğmesini göster|Show Extensions button|Показывать кнопку «Расширения»|Erweiterungen-Schaltfläche anzeigen|Afficher Extensions|Mostrar botón Extensiones|Mostra pulsante Estensioni',
        'İstatistikler düğmesini göster|Show Statistics button|Показывать кнопку «Статистика»|Statistik-Schaltfläche anzeigen|Afficher Statistiques|Mostrar botón Estadísticas|Mostra pulsante Statistiche',
        'Başlamadan önce dil, görünüm, tema ve performans tercihlerini seç.|Choose your language, appearance, theme, and performance preferences before starting.|Выберите язык, интерфейс, тему и производительность перед началом работы.|Wähle Sprache, Design, Thema und Leistung vor dem Start.|Choisissez votre langue, apparence, thème et performances avant de commencer.|Elige idioma, diseño, tema y rendimiento antes de empezar.|Scegli lingua, layout, tema e prestazioni prima di iniziare.',
        'Reklam ve izleyici engelleyiciyi aç|Enable ad & tracker blocker|Включить блокировщик рекламы и трекеров|Werbe- und Tracker-Blocker aktivieren|Activer le bloqueur de pubs et traqueurs|Activar bloqueador de anuncios|Attiva blocco annunci e tracker',
        'Başla|Get started|Начать|Starten|Commencer|Empezar|Inizia',
        'Diğer tarayıcılardan veri aktar|Import from other browsers|Импорт из других браузеров|Aus anderen Browsern importieren|Importer d’autres navigateurs|Importar de otros navegadores|Importa da altri browser',
        'Tarayıcıları yeniden tara|Rescan browsers|Повторно найти браузеры|Browser neu suchen|Rescanner les navigateurs|Volver a buscar navegadores|Scansiona di nuovo i browser',
        'Vurgu rengi|Accent color|Акцентный цвет|Akzentfarbe|Couleur d’accent|Color de acento|Colore accento',
        'Animasyonları kapat|Disable animations|Отключить анимацию|Animationen deaktivieren|Désactiver les animations|Desactivar animaciones|Disattiva animazioni',
        'Animasyonları aç|Enable animations|Включить анимацию|Animationen aktivieren|Activer les animations|Activar animaciones|Attiva animazioni',
        'Başlangıç adresi|Startup URL|Стартовая страница|Startadresse|Page de démarrage|Dirección inicial|Indirizzo iniziale',
        'Kısayol|Shortcut|Горячая клавиша|Tastenkürzel|Raccourci|Atajo|Scorciatoia',
        'Ata|Assign|Назначить|Zuweisen|Attribuer|Asignar|Assegna',
        'Kısayol kaydedildi|Shortcut saved|Горячая клавиша сохранена|Kürzel gespeichert|Raccourci enregistré|Atajo guardado|Scorciatoia salvata',
        'Alt + harf|Alt + letter|Alt + буква|Alt + Buchstabe|Alt + lettre|Alt + letra|Alt + lettera',
        'Siteyi Düzenle (Beta)|Edit Website (Beta)|Редактор сайта (Бета)|Website bearbeiten (Beta)|Éditer le site (Bêta)|Editar sitio (Beta)|Modifica sito (Beta)',
        'NEGATIVE Kalkanlar|NEGATIVE Shields|Щиты NEGATIVE|NEGATIVE-Schutz|Boucliers NEGATIVE|Escudos NEGATIVE|Scudi NEGATIVE',
        'Engellenen reklam ve izleyici|Blocked ads & trackers|Заблокировано рекламы и трекеров|Blockierte Werbung & Tracker|Pubs et traqueurs bloqués|Anuncios bloqueados|Annunci bloccati',
        'Tasarruf edilen veri|Data saved|Сэкономлено трафика|Gesparte Daten|Données économisées|Datos ahorrados|Dati risparmiati',
        'Kazanılan zaman|Time saved|Сэкономлено времени|Gesparte Zeit|Temps gagné|Tiempo ahorrado|Tempo risparmiato',
        'Klasik (Negative)|Classic (Negative)|Классический (Negative)|Klassisch (Negative)|Classique (Negative)|Clásico (Negative)|Classico (Negative)',
        'Renk temaları|Color themes|Цветовые темы|Farbdesigns|Thèmes de couleur|Temas de color|Temi colore',
        'Renk paleti ve görünüm seçin|Choose a color palette and look|Выберите цветовую палитру и стиль|Farbpalette und Stil wählen|Choisissez une palette et un style|Elige una paleta de colores y estilo|Scegli una tavolozza di colori e uno stile',
        'Koyu / Açık|Dark / Light|Тёмная / Светлая|Dunkel / Hell|Sombre / Clair|Oscuro / Claro|Scuro / Chiaro',
        'Tema rengini sıfırla|Reset theme accent|Сбросить акцент темы|Akzentfarbe zurücksetzen|Réinitialiser l’accent|Restablecer acento|Ripristina accento',
        'Liquid Glass ayarları|Liquid Glass settings|Настройки Liquid Glass|Liquid-Glass-Einstellungen|Paramètres Liquid Glass|Ajustes de Liquid Glass|Impostazioni Liquid Glass',
        'Cam şeffaflığı, bulanıklık türü ve kenarlık|Glass opacity, blur material, and borders|Прозрачность стекла, тип размытия и границы|Glastransparenz, Unschärfe und Rahmen|Opacité du verre, flou et bordures|Opacidad del cristal, desenfoque y bordes|Opacità del vetro, sfocatura e bordi',
        'Arka plan cam türü|Backdrop material|Материал фона|Hintergrundmaterial|Matériau d’arrière-plan|Material de fondo|Materiale sfondo',
        'Acrylic (Canlı bulanıklık)|Acrylic (Live blur)|Acrylic (Живое размытие)|Acrylic (Live-Unschärfe)|Acrylic (Flou en direct)|Acrylic (Desenfoque vivo)|Acrylic (Sfocatura live)',
        'Mica (Yumuşak duvar kağıdı)|Mica (Soft wallpaper)|Mica (Мягкие обои)|Mica (Sanfter Hintergrund)|Mica (Fond doux)|Mica (Fondo suave)|Mica (Sfondo morbido)',
        'Mica Alt (Derin cam)|Mica Alt (Deep glass)|Mica Alt (Глубокое стекло)|Mica Alt (Tiefes Glas)|Mica Alt (Verre profond)|Mica Alt (Cristal profundo)|Mica Alt (Vetro profondo)',
        'Cam tonu|Glass tint|Оттенок стекла|Glastönung|Teinte du verre|Tinte del cristal|Tinta del vetro',
        'Tema rengi|Theme color|Цвет темы|Designfarbe|Couleur du thème|Color del tema|Colore del tema',
        'Dumanlı siyah|Smoked dark|Дымчатый тёмный|Rauchdunkel|Fumé sombre|Ahumado oscuro|Fumé scuro',
        'Saf şeffaf|Ultra clear|Кристально чистый|Ultraklar|Ultra clair|Ultra transparente|Ultra trasparente',
        'Vurgu tonu|Accent tint|Оттенок акцента|Akzenttönung|Teinte d’accent|Tinte de acento|Tinta accento',
        'Cam opaklığı|Glass opacity|Непрозрачность стекла|Glasdeckkraft|Opacité du verre|Opacidad del cristal|Opacità vetro',
        'Kenarlık parlaklığı|Border glow|Яркость границ|Rahmenglanz|Éclat des bordures|Brillo de bordes|Luminosità bordi',
        'Köşe yuvarlaklığı|Corner roundness|Скругление углов|Eckenrundung|Arrondi des coins|Redondeo de esquinas|Arrotondamento angoli',
        'Varsayılan cam ayarları|Reset glass settings|Сбросить настройки стекла|Glaseinstellungen zurücksetzen|Réinitialiser le verre|Restablecer cristal|Ripristina vetro',
        'Diğer tarayıcılardan veri aktar|Import data from other browsers|Импорт данных из других браузеров|Daten aus anderen Browsern importieren|Importer depuis d’autres navigateurs|Importar datos de otros navegadores|Importa dati da altri browser',
        'Kısayol ekle|Add shortcut|Добавить ярлык|Verknüpfung hinzufügen|Ajouter un raccourci|Añadir acceso directo|Aggiungi scorciatoia',
        'Verileri aktar|Import data|Импортировать|Daten importieren|Importer|Importar datos|Importa dati',
        'CSV şifre dosyası aktar…|Import CSV passwords…|Импорт паролей из CSV…|CSV-Passwörter importieren…|Importer des mots de passe CSV…|Importar contraseñas CSV…|Importa password CSV…',
        'HTML yer işaretleri aktar…|Import HTML bookmarks…|Импорт закладок HTML…|HTML-Lesezeichen importieren…|Importer des favoris HTML…|Importar marcadores HTML…|Importa segnalibri HTML…',
        'Koyu|Dark|Тёмная|Dunkel|Sombre|Oscuro|Scuro',
        'Açık|Light|Светлая|Hell|Clair|Claro|Chiaro',
        'Performans modu|Performance mode|Режим производительности|Leistungsmodus|Mode de performances|Modo de rendimiento|Modalità prestazioni',
        'En az RAM|Lowest RAM|Экономия памяти|Wenigster RAM|Économie de mémoire|Ahorro de memoria|Risparmio memoria',
        'Dengeli|Balanced|Сбалансированный|Ausgewogen|Équilibré|Equilibrado|Bilanciato',
        'En hızlı|Fastest|Максимальная скорость|Schnellster Modus|Vitesse maximale|Máxima velocidad|Massima velocità',
        'En çok sekme|Most tabs|Максимум вкладок|Meiste Tabs|Plus d’onglets|Más pestañas|Più schede',
        'Boşta kalan uygun sekmeleri 30 saniyeden itibaren uyutur.|Sleeps eligible idle tabs from 30 seconds.|Подходящие вкладки засыпают после 30 секунд бездействия.|Versetzt geeignete inaktive Tabs ab 30 Sekunden in den Ruhezustand.|Met en veille les onglets inactifs admissibles après 30 secondes.|Suspende las pestañas inactivas compatibles a partir de 30 segundos.|Sospende le schede inattive idonee dopo 30 secondi.',
        'Seçtiğin süreyi kullanır ve bellek baskısında daha erken uyutur.|Uses your sleep delay and sleeps earlier under pressure.|Использует выбранную задержку и ускоряет переход в сон при нехватке памяти.|Verwendet die gewählte Wartezeit und reagiert bei Speicherknappheit früher.|Utilise le délai choisi et raccourcit ce délai si la mémoire manque.|Usa el tiempo elegido y lo reduce si falta memoria.|Usa l’intervallo scelto e lo riduce quando la memoria scarseggia.',
        'Zamana bağlı sekme uykusunu kapatır.|Disables time-based tab sleep.|Отключает приостановку вкладок по времени.|Deaktiviert das zeitabhängige Anhalten von Tabs.|Désactive la suspension des onglets basée sur le temps.|Desactiva la suspensión de pestañas basada en tiempo.|Disattiva la sospensione a tempo delle schede.',
        'Bellek baskısı oluştuğunda uygun arka plan sekmelerini birlikte uyutur.|Sleeps eligible background tabs together under memory pressure.|При нехватке памяти усыпляет подходящие фоновые вкладки вместе.|Versetzt geeignete Hintergrundtabs bei Speicherknappheit gemeinsam in den Ruhezustand.|Met en veille ensemble les onglets compatibles quand la mémoire manque.|Suspende juntas las pestañas de fondo compatibles si falta memoria.|Sospende insieme le schede in background idonee quando la memoria scarseggia.',
        'Bellek ölçümü aralığı|Memory sample interval|Интервал замера памяти|Intervall der Speichermessung|Fréquence de mesure de la mémoire|Intervalo de medición de memoria|Intervallo di misurazione della memoria',
        '10 saniye|10 seconds|10 секунд|10 Sekunden|10 secondes|10 segundos|10 secondi',
        '30 saniye|30 seconds|30 секунд|30 Sekunden|30 secondes|30 segundos|30 secondi',
        '60 saniye|60 seconds|60 секунд|60 Sekunden|60 secondes|60 segundos|60 secondi',
        '1 dakika|1 minute|1 минута|1 Minute|1 minute|1 minuto|1 minuto',
        '3 dakika|3 minutes|3 минуты|3 Minuten|3 minutes|3 minutos|3 minuti',
        '5 dakika|5 minutes|5 минут|5 Minuten|5 minutes|5 minutos|5 minuti',
        '10 dakika|10 minutes|10 минут|10 Minuten|10 minutes|10 minutos|10 minuti',
        'RAM’i şimdi ölç|Measure memory now|Измерить память сейчас|Speicher jetzt messen|Mesurer la mémoire maintenant|Medir memoria ahora|Misura la memoria ora',
        'Sekmeleri otomatik uyut|Automatically sleep tabs|Автоматически усыплять вкладки|Tabs automatisch in den Ruhezustand versetzen|Mettre les onglets en veille automatiquement|Suspender pestañas automáticamente|Sospendi automaticamente le schede',
        'Asla|Never|Никогда|Nie|Jamais|Nunca|Mai',
        'Bellek baskısı eşiği|Memory pressure threshold|Порог нагрузки на память|Schwellenwert für Speicherknappheit|Seuil de pression mémoire|Umbral de presión de memoria|Soglia di pressione della memoria',
        'Geçmişi ve arama terimlerini temizle|Clear history and search terms|Очистить историю и запросы|Verlauf und Suchbegriffe löschen|Effacer l’historique et les recherches|Borrar historial y búsquedas|Cancella cronologia e ricerche',
        'Geçmiş temizlendi|History cleared|История очищена|Verlauf gelöscht|Historique effacé|Historial borrado|Cronologia cancellata',
        'Yeni pencere|New window|Новое окно|Neues Fenster|Nouvelle fenêtre|Nueva ventana|Nuova finestra',
        'Yeni gizli pencere|New private window|Новое приватное окно|Neues privates Fenster|Nouvelle fenêtre privée|Nueva ventana privada|Nuova finestra privata',
        'Yer işaretleri çubuğunu gizle|Hide bookmarks bar|Скрыть панель закладок|Lesezeichenleiste ausblenden|Masquer la barre de favoris|Ocultar barra de marcadores|Nascondi barra dei segnalibri',
        'Yer işaretleri çubuğunu göster|Show bookmarks bar|Показать панель закладок|Lesezeichenleiste anzeigen|Afficher la barre de favoris|Mostrar barra de marcadores|Mostra barra dei segnalibri',
        'Yakınlaştırma|Zoom|Масштаб|Zoom|Zoom|Zoom|Zoom',
        'Yakınlaştır|Zoom in|Увеличить|Vergrößern|Agrandir|Ampliar|Ingrandisci',
        'Uzaklaştır|Zoom out|Уменьшить|Verkleinern|Réduire|Reducir|Riduci',
        'Yakınlaştırmayı sıfırla|Reset zoom|Сбросить масштаб|Zoom zurücksetzen|Réinitialiser le zoom|Restablecer zoom|Ripristina zoom',
        'Tam ekran|Fullscreen|Полноэкранный режим|Vollbild|Plein écran|Pantalla completa|Schermo intero',
        'Arka plandaki sekmeleri uyut|Sleep background tabs|Усыпить фоновые вкладки|Hintergrundtabs in den Ruhezustand versetzen|Mettre les onglets en arrière-plan en veille|Suspender pestañas en segundo plano|Sospendi le schede in background',
        'Kaynak izleyici|Resource monitor|Монитор ресурсов|Ressourcenmonitor|Moniteur de ressources|Monitor de recursos|Monitoraggio risorse',
        'Koyu tema|Dark theme|Тёмная тема|Dunkles Design|Thème sombre|Tema oscuro|Tema scuro',
        'Açık tema|Light theme|Светлая тема|Helles Design|Thème clair|Tema claro|Tema chiaro',
        'Yazdır|Print|Печать|Drucken|Imprimer|Imprimir|Stampa',
        'Geliştirici araçları|Developer tools|Инструменты разработчика|Entwicklertools|Outils de développement|Herramientas de desarrollo|Strumenti per sviluppatori',
        'Google hesabına giriş|Sign in to Google|Войти в аккаунт Google|Bei Google anmelden|Se connecter à Google|Iniciar sesión en Google|Accedi a Google',
        'Çıkış|Exit|Выход|Beenden|Quitter|Salir|Esci',
        'Tarayıcı menüsü|Browser menu|Меню браузера|Browsermenü|Menu du navigateur|Menú del navegador|Menu del browser',
        'Menü|Menu|Меню|Menü|Menu|Menú|Menu',
        'Önceki arama|Previous search|Предыдущий запрос|Vorherige Suche|Recherche précédente|Búsqueda anterior|Ricerca precedente',
        'Yer işareti|Bookmark|Закладка|Lesezeichen|Favori|Marcador|Segnalibro',
        'Kısayol kaldırılsın mı?|Remove this shortcut?|Удалить этот ярлык?|Diese Verknüpfung entfernen?|Supprimer ce raccourci ?|¿Quitar este acceso directo?|Rimuovere questo collegamento?',
        'Önce bir web sitesi açın.|Open a website first.|Сначала откройте сайт.|Öffne zuerst eine Website.|Ouvrez d’abord un site.|Abre primero un sitio web.|Apri prima un sito web.',
        'Kısayol kaydedildi.|Shortcut saved.|Ярлык сохранён.|Verknüpfung gespeichert.|Raccourci enregistré.|Acceso directo guardado.|Collegamento salvato.',
        'Geçmişte ara|Search history|Поиск по истории|Verlauf durchsuchen|Rechercher dans l’historique|Buscar en el historial|Cerca nella cronologia',
        'Geçmiş boş|No history|История пуста|Kein Verlauf|Historique vide|Historial vacío|Nessuna cronologia',
        'Yönet|Manage|Управление|Verwalten|Gérer|Gestionar|Gestisci',
        'Chrome Web Mağazası|Chrome Web Store|Интернет-магазин Chrome|Chrome Web Store|Chrome Web Store|Chrome Web Store|Chrome Web Store',
        'Eklenti eklensin mi?|Add this extension?|Добавить это расширение?|Diese Erweiterung hinzufügen?|Ajouter cette extension ?|¿Añadir esta extensión?|Aggiungere questa estensione?',
        'Eklentiyi ekle|Add extension|Добавить расширение|Erweiterung hinzufügen|Ajouter l’extension|Añadir extensión|Aggiungi estensione',
        'Yüklü eklenti yok.|No installed extensions.|Нет установленных расширений.|Keine installierten Erweiterungen.|Aucune extension installée.|No hay extensiones instaladas.|Nessuna estensione installata.',
        'Yükleniyor…|Loading…|Загрузка…|Wird geladen…|Chargement…|Cargando…|Caricamento…',
        'Eklentiler yükleniyor…|Loading extensions…|Загрузка расширений…|Erweiterungen werden geladen…|Chargement des extensions…|Cargando extensiones…|Caricamento estensioni…',
        'Sabitlemeyi kaldır|Unpin|Открепить|Lösen|Désépingler|Desanclar|Rimuovi dai preferiti',
        'Sabitle|Pin|Закрепить|Anheften|Épingler|Anclar|Fissa',
        'Eklenti seçenekleri|Extension options|Параметры расширения|Optionen der Erweiterung|Options de l’extension|Opciones de extensión|Opzioni dell’estensione',
        'Kaldırmayı onayla|Confirm removal|Подтвердить удаление|Entfernen bestätigen|Confirmer la suppression|Confirmar eliminación|Conferma rimozione',
        'Devre dışı bırak|Disable|Отключить|Deaktivieren|Désactiver|Desactivar|Disattiva',
        'Etkinleştir|Enable|Включить|Aktivieren|Activer|Activar|Attiva',
        'Kaldır|Remove|Удалить|Entfernen|Supprimer|Quitar|Rimuovi',
        'İndiriliyor…|Downloading…|Скачивание…|Wird heruntergeladen…|Téléchargement…|Descargando…|Download in corso…',
        'Yüklendi|Installed|Установлено|Installiert|Installée|Instalada|Installata',
        'Eklenti yüklenemedi|Extension installation failed|Не удалось установить расширение|Erweiterung konnte nicht installiert werden|Impossible d’installer l’extension|No se pudo instalar la extensión|Installazione dell’estensione non riuscita',
        'Paket alınamadı|Could not get the package|Не удалось скачать пакет|Paket konnte nicht geladen werden|Impossible de récupérer le paquet|No se pudo obtener el paquete|Impossibile scaricare il pacchetto',
        'Paketi getir|Get package|Получить пакет|Paket abrufen|Récupérer le paquet|Obtener paquete|Scarica pacchetto',
        'Chrome Web Mağazası bağlantısı|Chrome Web Store link|Ссылка на Интернет-магазин Chrome|Link zum Chrome Web Store|Lien Chrome Web Store|Enlace de Chrome Web Store|Link del Chrome Web Store',
        'Dosya seç…|Choose file…|Выбрать файл…|Datei wählen…|Choisir un fichier…|Elegir archivo…|Scegli file…',
        'Yükle|Install|Установить|Installieren|Installer|Instalar|Installa',
        'Listeyi yenile|Refresh list|Обновить список|Liste aktualisieren|Actualiser la liste|Actualizar lista|Aggiorna elenco',
        'Tarayıcı ve Chromium süreçlerinin özel RAM’i|Private RAM of browser and Chromium processes|Частная память браузера и процессов Chromium|Privater RAM von Browser und Chromium|Mémoire privée du navigateur et de Chromium|Memoria privada del navegador y Chromium|RAM privata del browser e di Chromium',
        'Tarayıcı ve Chromium süreçlerinin RAM’i|RAM of browser and Chromium processes|Память браузера и процессов Chromium|RAM von Browser und Chromium|Mémoire du navigateur et de Chromium|Memoria del navegador y Chromium|RAM del browser e di Chromium',
        'Bu sekmenin son yüklemesi|Last load for this tab|Последняя загрузка вкладки|Letzte Ladezeit dieses Tabs|Dernier chargement de cet onglet|Última carga de esta pestaña|Ultimo caricamento della scheda',
        'Oturum ortalaması|Session average|Среднее за сеанс|Sitzungsdurchschnitt|Moyenne de la session|Media de la sesión|Media della sessione',
        'Tamamlanan yükleme|Completed loads|Успешные загрузки|Abgeschlossene Ladevorgänge|Chargements terminés|Cargas completadas|Caricamenti completati',
        'Başarısız yükleme|Failed loads|Ошибки загрузки|Fehlgeschlagene Ladevorgänge|Échecs de chargement|Cargas fallidas|Caricamenti non riusciti',
        'Tarayıcı CPU kullanımı|Browser CPU usage|Нагрузка браузера на ЦП|CPU-Auslastung des Browsers|Utilisation du processeur par le navigateur|Uso de CPU del navegador|Utilizzo CPU del browser',
        'Ölçülen süreçler|Measured processes|Измеренные процессы|Gemessene Prozesse|Processus mesurés|Procesos medidos|Processi misurati',
        'Yerel sayfa|Local page|Локальная страница|Lokale Seite|Page locale|Página local|Pagina locale',
        'Henüz tamamlanan sayfa yok.|No completed page loads yet.|Завершённых загрузок пока нет.|Noch keine vollständig geladenen Seiten.|Aucune page entièrement chargée.|Aún no se ha completado la carga de ninguna página.|Nessuna pagina caricata completamente.',
        'Bağlantı|Connection|Соединение|Verbindung|Connexion|Conexión|Connessione',
        'İlk bayt|First byte|Первый байт|Erstes Byte|Premier octet|Primer byte|Primo byte',
        'Sayfa yükleme olayı|Page load event|Событие загрузки страницы|Seitenladeereignis|Événement de chargement|Evento de carga|Evento di caricamento',
        'Ana belge aktarımı|Main document transfer|Передача основного документа|Übertragung des Hauptdokuments|Transfert du document principal|Transferencia del documento principal|Trasferimento del documento principale',
        'Ayrıntılı zamanlama için bir web sayfası aç.|Open a web page for detailed timing.|Откройте веб-страницу для просмотра подробных замеров.|Öffne eine Webseite für detaillierte Zeitmessungen.|Ouvrez une page Web pour voir les détails.|Abre una página web para ver los tiempos detallados.|Apri una pagina Web per vedere i tempi dettagliati.',
        'Sayfanın ağ zamanlaması|Page networking timing|Сетевые замеры страницы|Netzwerkzeiten der Seite|Temps de réponse réseau de la page|Tiempos de red de la página|Tempi di rete della pagina',
        'Son sayfa yüklemeleri|Recent page loads|Последние загрузки страниц|Letzte Seitenladevorgänge|Derniers chargements de pages|Cargas de páginas recientes|Caricamenti recenti',
        'Sekmeyi çoğalt|Duplicate tab|Дублировать вкладку|Tab duplizieren|Dupliquer l’onglet|Duplicar pestaña|Duplica scheda',
        'Sekmeyi sabitle|Pin tab|Закрепить вкладку|Tab anheften|Épingler l’onglet|Anclar pestaña|Fissa scheda',
        'Sekmeyi uyandır|Wake tab|Разбудить вкладку|Tab aufwecken|Réactiver l’onglet|Reactivar pestaña|Riattiva scheda',
        'Sekmeyi uyut|Sleep tab|Усыпить вкладку|Tab in den Ruhezustand versetzen|Mettre l’onglet en veille|Suspender pestaña|Sospendi scheda',
        'Siteyi uyutmaya dahil et|Allow this site to sleep|Разрешить сон для сайта|Ruhezustand für diese Website erlauben|Autoriser la veille pour ce site|Permitir suspender este sitio|Consenti la sospensione del sito',
        'Siteyi uyutmadan hariç tut|Keep this site awake|Не усыплять этот сайт|Diese Website aktiv halten|Garder ce site actif|Mantener este sitio activo|Mantieni attivo questo sito',
        'Sekmeyi kapat|Close tab|Закрыть вкладку|Tab schließen|Fermer l’onglet|Cerrar pestaña|Chiudi scheda',
        'Vurgu rengi|Accent color|Цвет акцента|Akzentfarbe|Couleur d’accentuation|Color de énfasis|Colore principale',
        'Başlangıç adresi|Startup address|Стартовый адрес|Startadresse|Adresse de démarrage|Dirección de inicio|Indirizzo di avvio',
        'Kısayol|Shortcut|Сочетание клавиш|Tastenkürzel|Raccourci|Atajo|Scorciatoia',
        'Ata|Assign|Назначить|Zuweisen|Attribuer|Asignar|Assegna',
        'Bu oturumda indirme yok.|No downloads this session.|В этом сеансе загрузок нет.|Keine Downloads in dieser Sitzung.|Aucun téléchargement dans cette session.|No hay descargas en esta sesión.|Nessun download in questa sessione.',
        'Duraklat|Pause|Приостановить|Anhalten|Mettre en pause|Pausar|Sospendi',
        'Sürdür|Resume|Возобновить|Fortsetzen|Reprendre|Reanudar|Riprendi',
        'İptal|Cancel|Отменить|Abbrechen|Annuler|Cancelar|Annulla',
        "Windows tarayıcısı · Chromium (Microsoft Edge WebView2)|Windows browser · Chromium (Microsoft Edge WebView2)|Браузер Windows · Chromium (Microsoft Edge WebView2)|Windows-Browser · Chromium (Microsoft Edge WebView2)|Navigateur Windows · Chromium (Microsoft Edge WebView2)|Navegador para Windows · Chromium (Microsoft Edge WebView2)|Browser per Windows · Chromium (Microsoft Edge WebView2)",
        "Sekme, site veya grup ara|Find a tab, site or group|Найти вкладку, сайт или группу|Tab, Website oder Gruppe suchen|Chercher un onglet, un site ou un groupe|Buscar pestaña, sitio o grupo|Cerca una scheda, un sito o un gruppo",
        "Komut ara|Search commands|Поиск команд|Befehle suchen|Rechercher une commande|Buscar comandos|Cerca comandi",
        "Son kapatılan sekme|Reopen closed tab|Открыть закрытую вкладку|Geschlossenen Tab öffnen|Rouvrir l’onglet fermé|Reabrir pestaña cerrada|Riapri scheda chiusa",
        "Sekme ara|Find tabs|Найти вкладки|Tabs suchen|Chercher des onglets|Buscar pestañas|Cerca schede",
        "Sekmeyi kilitle / aç|Toggle tab lock|Закрепить или разблокировать вкладку|Tabsperre umschalten|Verrouiller ou déverrouiller l’onglet|Bloquear o desbloquear pestaña|Blocca o sblocca scheda",
        "Sesi aç / kapat|Toggle sound|Включить или выключить звук|Ton ein- oder ausschalten|Activer ou couper le son|Activar o silenciar sonido|Attiva o disattiva audio",
        "Odak modu|Focus mode|Режим фокуса|Fokusmodus|Mode concentration|Modo de concentración|Modalità concentrazione",
        "Okuma görünümü|Reader view|Режим чтения|Leseansicht|Mode lecture|Vista de lectura|Vista lettura",
        "Video penceresi|Picture-in-picture|Картинка в картинке|Bild im Bild|Image dans l’image|Imagen en imagen|Immagine nell’immagine",
        "Ekran görüntüsü · PNG|Screenshot · PNG|Снимок экрана · PNG|Bildschirmfoto · PNG|Capture d’écran · PNG|Captura de pantalla · PNG|Schermata · PNG",
        "Sayfayı kaydet · MHTML|Save page · MHTML|Сохранить страницу · MHTML|Seite speichern · MHTML|Enregistrer la page · MHTML|Guardar página · MHTML|Salva pagina · MHTML",
        "Chromium görev yöneticisi|Chromium task manager|Диспетчер задач Chromium|Chromium-Taskmanager|Gestionnaire des tâches Chromium|Administrador de tareas de Chromium|Gestore attività Chromium",
        "Grup|Group|Группа|Gruppe|Groupe|Grupo|Gruppo",
        "Grup adı|Group name|Имя группы|Gruppenname|Nom du groupe|Nombre del grupo|Nome del gruppo",
        "Yan yana|Side by side|Рядом|Nebeneinander|Côte à côte|Lado a lado|Affianca",
        "Tek bölmeye dön|Return to one pane|Вернуться к одной панели|Zu einer Ansicht zurückkehren|Revenir à un volet|Volver a un panel|Torna a un riquadro",
        "Çalışma alanı adı|Workspace name|Название рабочей области|Name des Arbeitsbereichs|Nom de l’espace de travail|Nombre del espacio de trabajo|Nome dell’area di lavoro",
        "Sekmeleri kaydet|Save tabs|Сохранить вкладки|Tabs speichern|Enregistrer les onglets|Guardar pestañas|Salva schede",
        "Önceki oturumu aç|Restore previous session|Восстановить прошлый сеанс|Letzte Sitzung öffnen|Rouvrir la session précédente|Restaurar sesión anterior|Ripristina sessione precedente",
        "İndirme bilgileri yükleniyor…|Loading download details…|Загрузка сведений о скачиваниях…|Downloaddaten werden geladen…|Chargement des détails…|Cargando datos de descargas…|Caricamento dettagli dei download…",
        "İlk süreç ölçümü bekleniyor|Waiting for the first process measurement|Ожидание первого замера процессов|Erste Prozessmessung steht aus|En attente de la première mesure|Esperando la primera medición|In attesa della prima misurazione",
        "Sekme ve süreç belleğini aç|Open tab and process memory|Показать память вкладок и процессов|Tab- und Prozessspeicher anzeigen|Ouvrir la mémoire des onglets et processus|Ver memoria de pestañas y procesos|Apri la memoria di schede e processi",
        "Sayfanın kaynak kayıtları yükleniyor…|Loading page resources…|Загрузка ресурсов страницы…|Seitenressourcen werden geladen…|Chargement des ressources de la page…|Cargando recursos de la página…|Caricamento risorse della pagina…",
        "Ağ kayıtlarını görmek için bir site açın.|Open a site to see network records.|Откройте сайт, чтобы увидеть сетевые запросы.|Öffne eine Website, um Netzwerkdaten zu sehen.|Ouvrez un site pour consulter les requêtes réseau.|Abre un sitio para ver las solicitudes de red.|Apri un sito per vedere le richieste di rete.",
        "Hızlı not…|Quick note…|Быстрая заметка…|Schnellnotiz…|Note rapide…|Nota rápida…|Nota rapida…",
        "Pano geçmişine eklemek için buraya yapıştırın|Paste here to add to clipboard history|Вставьте сюда, чтобы добавить в историю буфера|Hier einfügen, um den Zwischenablageverlauf zu ergänzen|Collez ici pour ajouter à l’historique du presse-papiers|Pega aquí para añadir al historial del portapapeles|Incolla qui per aggiungere alla cronologia degli appunti",
        "Bu sayfayı kaydet|Save this page|Сохранить эту страницу|Diese Seite speichern|Enregistrer cette page|Guardar esta página|Salva questa pagina",
        "Site profili için bir web sayfası açın.|Open a web page to use site profiles.|Откройте страницу для настройки профиля сайта.|Öffne eine Webseite, um Website-Profile zu verwenden.|Ouvrez une page pour utiliser les profils de site.|Abre una página para usar los perfiles de sitio.|Apri una pagina per usare i profili dei siti.",
        "Uyku istisnasını değiştir|Toggle sleep exception|Изменить исключение из режима сна|Ruhezustandsausnahme ändern|Modifier l’exception de veille|Cambiar excepción de suspensión|Modifica eccezione di sospensione",
        "Bir web sayfası açın|Open a web page|Откройте веб-страницу|Webseite öffnen|Ouvrez une page Web|Abre una página web|Apri una pagina Web",
        "Kamera|Camera|Камера|Kamera|Caméra|Cámara|Fotocamera",
        "Mikrofon|Microphone|Микрофон|Mikrofon|Microphone|Micrófono|Microfono",
        "Konum|Location|Местоположение|Standort|Position|Ubicación|Posizione",
        "Bildirimler|Notifications|Уведомления|Benachrichtigungen|Notifications|Notificaciones|Notifiche",
        "Engelle|Block|Блокировать|Blockieren|Bloquer|Bloquear|Blocca",
        "Varsayılan|Default|По умолчанию|Standard|Par défaut|Predeterminado|Predefinito",
        "WebView2, paketlenmemiş Chromium eklentilerini yükler. manifest.json dosyasını seçin. Eklenti çalışırken klasörü yerinde tutun.|Choose manifest.json to load an unpacked Chromium extension. Keep its folder in place.|Выберите manifest.json, чтобы загрузить распакованное расширение Chromium. Не перемещайте его папку.|Wähle manifest.json für eine entpackte Chromium-Erweiterung. Lass den Ordner an seinem Platz.|Choisissez manifest.json pour charger une extension Chromium décompressée. Gardez son dossier en place.|Elige manifest.json para cargar una extensión de Chromium descomprimida. Mantén su carpeta en el lugar original.|Scegli manifest.json per caricare un’estensione Chromium non pacchettizzata. Mantieni la cartella al suo posto.",
        "Eklenti klasörünün tam yolu|Full path to the extension folder|Полный путь к папке расширения|Vollständiger Pfad zum Erweiterungsordner|Chemin complet du dossier de l’extension|Ruta completa de la carpeta de la extensión|Percorso completo della cartella dell’estensione",
        "Animasyonları kapat|Disable animations|Отключить анимацию|Animationen ausschalten|Désactiver les animations|Desactivar animaciones|Disattiva animazioni",
        "Animasyonları aç|Enable animations|Включить анимацию|Animationen einschalten|Activer les animations|Activar animaciones|Attiva animazioni",
        "Alt + harf|Alt + letter|Alt + буква|Alt + Buchstabe|Alt + lettre|Alt + letra|Alt + lettera",
        "Kısayol kaydedildi|Shortcut saved|Сочетание сохранено|Tastenkürzel gespeichert|Raccourci enregistré|Atajo guardado|Scorciatoia salvata",
        "Kaydedilmiş kaynak yok.|No recorded resources.|Нет сохранённых ресурсов.|Keine erfassten Ressourcen.|Aucune ressource enregistrée.|No hay recursos registrados.|Nessuna risorsa registrata.",
        "Görüntü hazırlanamadı.|Could not prepare the image.|Не удалось подготовить изображение.|Bild konnte nicht vorbereitet werden.|Impossible de préparer l’image.|No se pudo preparar la imagen.|Impossibile preparare l’immagine.",
        "İşlem tamamlanamadı|Could not finish the operation|Не удалось завершить операцию|Vorgang konnte nicht abgeschlossen werden|Impossible de terminer l’opération|No se pudo completar la operación|Impossibile completare l’operazione",
        "Eklenti arayüzü yüklenemedi.|Could not load the extension interface.|Не удалось загрузить интерфейс расширения.|Die Erweiterungsoberfläche konnte nicht geladen werden.|Impossible de charger l’interface de l’extension.|No se pudo cargar la interfaz de la extensión.|Impossibile caricare l’interfaccia dell’estensione.",
        "Eklenti devre dışı.|The extension is disabled.|Расширение отключено.|Die Erweiterung ist deaktiviert.|L’extension est désactivée.|La extensión está desactivada.|L’estensione è disattivata.",
        "Bu eklenti açılabilir bir pencere veya ayar sayfası sunmuyor.|This extension has no popup or settings page.|У расширения нет окна или страницы настроек.|Diese Erweiterung hat kein Fenster und keine Einstellungsseite.|Cette extension n’a ni fenêtre ni page de réglages.|Esta extensión no tiene ventana ni página de ajustes.|L’estensione non offre una finestra o una pagina delle impostazioni.",
        "Paket indiriliyor ve imzası doğrulanıyor…|Downloading and verifying the package…|Скачивание и проверка подписи пакета…|Paket wird geladen und die Signatur geprüft…|Téléchargement et vérification de la signature…|Descargando y verificando la firma del paquete…|Download e verifica della firma in corso…",
        "Eklenti bulunamadı.|Extension not found.|Расширение не найдено.|Erweiterung nicht gefunden.|Extension introuvable.|No se encontró la extensión.|Estensione non trovata.",
        "Sekmeler|Tabs|Вкладки|Tabs|Onglets|Pestañas|Schede",
        "JS belleği|JS memory|Память JavaScript|JS-Speicher|Mémoire JS|Memoria JS|Memoria JS",
        "İşleme süreci|Renderer|Процесс отрисовки|Renderer-Prozess|Processus de rendu|Proceso de renderizado|Processo di rendering",
        "Bu sayfada işlem kullanılamıyor|This action is unavailable on this page|Действие недоступно на этой странице|Aktion auf dieser Seite nicht verfügbar|Action indisponible sur cette page|Acción no disponible en esta página|Azione non disponibile in questa pagina",
        "İndirme sürüyor.|Download in progress.|Скачивание продолжается.|Download läuft.|Téléchargement en cours.|Descarga en curso.|Download in corso.",
        "İzin güncellendi|Permission updated|Разрешение изменено|Berechtigung aktualisiert|Autorisation mise à jour|Permiso actualizado|Autorizzazione aggiornata",
        "İzin güncellenemedi|Could not update permission|Не удалось изменить разрешение|Berechtigung konnte nicht aktualisiert werden|Impossible de modifier l’autorisation|No se pudo actualizar el permiso|Impossibile aggiornare l’autorizzazione",
        "Site izinleri için bir sayfa açın.|Open a page to edit its permissions.|Откройте страницу для изменения разрешений.|Öffne eine Seite, um die Berechtigungen zu bearbeiten.|Ouvrez une page pour modifier ses autorisations.|Abre una página para editar sus permisos.|Apri una pagina per modificarne le autorizzazioni.",
        "manifest.json bulunamadı. Eklenti klasörünü veya manifest.json dosyasını seçin.|Choose an extension folder or manifest.json file.|Выберите папку расширения или файл manifest.json.|Wähle den Erweiterungsordner oder die Datei manifest.json.|Choisissez le dossier de l’extension ou le fichier manifest.json.|Elige la carpeta de la extensión o el archivo manifest.json.|Scegli la cartella dell’estensione o il file manifest.json.",
    ];
    for(const row of table){
        const fields=row.split('|');
        phrases.set(fields[0],fields);
    }
    function text(locale,turkish,english){
        const index=columns.indexOf(locale);
        if(index<1)return turkish;
        const row=phrases.get(turkish);
        return row?.[index]||english||row?.[1]||turkish;
    }
    function message(locale,value){
        if(locale==='tr')return value;
        const split=value.indexOf(':');
        if(split>0){
            const lead=value.slice(0,split);
            const translated=text(locale,lead);
            if(translated!==lead)return translated+value.slice(split);
        }
        return text(locale,value);
    }
    function valid(locale){return Object.hasOwn(languages,locale)?locale:'tr';}
    return {languages,text,message,valid};
})();
</script>
"####;

pub const EXTENSION_POPUP_HTML: &str = r####"<!doctype html>
<html lang="tr">
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; base-uri 'none'; form-action 'none'; style-src 'unsafe-inline'; script-src 'unsafe-inline'; img-src https: data:">
<style>
*{box-sizing:border-box}
html{height:100%;background:#201d25;color-scheme:dark}
body{margin:0;min-height:100%;background:#201d25;color:#eeeaf4;font:13px "Segoe UI",sans-serif}
header{display:flex;justify-content:space-between;align-items:center;padding:12px 15px;border-bottom:1px solid #403744}
h1{margin:0;font-size:16px}
button{border:0;border-radius:8px;background:none;color:inherit;font:inherit;cursor:pointer;padding:7px 9px}
button:hover,button:focus-visible{background:#3e3548;outline:none}
main{padding:8px 10px;max-height:calc(100vh - 101px);overflow:auto;scrollbar-width:thin;scrollbar-color:#655672 transparent}
#notice:empty{display:none}
.notice{background:#2d2538;border-radius:9px;padding:10px;margin-bottom:9px;overflow-wrap:anywhere}
.notice p{white-space:pre-wrap;margin:6px 0 10px;max-height:112px;overflow:auto;color:#d7cde2}
.notice strong{display:block}
.notice button{margin:2px 5px 0 0}
.primary{background:#e3d5fa;color:#211c2a;font-weight:650}
.primary:hover{background:#f1e6ff}
.ext-row{display:grid;grid-template-columns:28px 1fr 28px 28px;align-items:center;gap:6px;padding:5px 2px}
.ext-row button{padding-inline:3px}
.ext-name{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;text-align:left}
.ext-icon{width:23px;height:23px;display:grid;place-items:center;border-radius:6px;background:#40364c;color:#e6d9f8;font-size:11px;font-weight:650}
.ext-icon img{width:20px;height:20px;object-fit:contain}
.pin{font-family:"Segoe MDL2 Assets","Segoe UI Symbol",sans-serif}
.pin[aria-pressed=true]{color:#d9aeff;background:#382a49}
.off{opacity:.55}
#list p{margin:12px;color:#bcb3c6}
.row-menu{display:flex;justify-content:flex-end;gap:3px;margin-bottom:6px;background:#2e2735;border-radius:8px}
footer{position:fixed;inset:auto 0 0;display:flex;justify-content:space-between;padding:6px 12px;border-top:1px solid #403744;background:#201d25}
button[hidden],div[hidden]{display:none}
body:is(.browser-menu,.statistics-popup){height:100%;display:flex;flex-direction:column;overflow:hidden}
body:is(.browser-menu,.statistics-popup) header{flex:none}
body:is(.browser-menu,.statistics-popup) main{flex:1;min-height:0;max-height:none;padding:6px 8px}
body:is(.browser-menu,.statistics-popup) footer{display:none}
body.browser-menu .menu-entry{display:flex;justify-content:space-between;align-items:center;gap:10px;width:100%;min-height:32px;text-align:left}
body.browser-menu .menu-entry small,.menu-divider{color:#c0b1c9;font-size:11px}
.menu-divider{margin:5px 1px 2px;padding:5px 9px 0;border-top:1px solid #403744}
.menu-divider:empty{padding:0}
.menu-entry:disabled{opacity:.45;cursor:default}
body.light{background:#f8f4fa;color:#292031}
body.light header{border-color:#e2d7e7}
body.light .menu-entry small,body.light .menu-divider{color:#66546e}
body.light .menu-divider{border-color:#e2d7e7}
body.light button:hover,body.light button:focus-visible{background:#eae0ef}
.statistics-popup #list{display:grid;gap:10px;padding:5px 4px}
.stats-site,.stats-url{display:block;overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.stats-site{font-size:14px}.stats-url{margin-top:2px;opacity:.75}
.stats-grid{display:grid;grid-template-columns:repeat(2,minmax(0,1fr));gap:5px}
.stats-metric{display:flex;flex-direction:column;gap:2px;background:#292431;border-radius:8px;padding:6px 8px}
.stats-metric small{opacity:.8}.stats-metric strong,.stats-recent strong{font-variant-numeric:tabular-nums}
.stats-load{color:var(--stats-accent,#c7abff)}
.stats-recent{display:flex;justify-content:space-between;gap:8px;padding:2px 4px}
.stats-recent span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
.stats-recent strong{white-space:nowrap}
.statistics-popup.light .stats-metric{background:#efe7f3}
.statistics-popup.light .stats-load{color:#502d69}
body[data-themed="1"]{background:var(--p-surface);color:var(--p-ink)}
body[data-themed="1"] header,body[data-themed="1"] footer,body[data-themed="1"] .menu-divider{border-color:var(--p-border)}
body[data-themed="1"] footer{background:var(--p-surface)}
body[data-themed="1"] button:hover,body[data-themed="1"] button:focus-visible{background:var(--p-hover)}
body[data-themed="1"] .menu-entry small,body[data-themed="1"] .menu-divider,body[data-themed="1"] #list p{color:var(--p-muted)}
body[data-themed="1"] .stats-metric,body[data-themed="1"] .notice,body[data-themed="1"] .row-menu{background:var(--p-entry);border:1px solid var(--p-border)}
body[data-themed="1"] .stats-load,body[data-themed="1"] .pin[aria-pressed=true]{color:var(--p-accent)}
body[data-themed="1"] .primary{background:var(--p-accent);color:var(--p-accent-text)}
body[data-style=fluent] button{border-radius:8px}
html[data-style=liquid]{background:transparent!important}
body[data-style=liquid]{background:rgba(14,14,18,.18)!important}
body[data-style=liquid].light{background:rgba(248,250,253,.24)!important}
body[data-style=liquid][data-themed="1"]{background:color-mix(in srgb,var(--p-surface) 18%,transparent)!important}
body[data-style=liquid] footer{background:transparent!important}
body[data-style=liquid] button{border-radius:10px}
body[data-style=liquid] button:hover,body[data-style=liquid] button:focus-visible{background:rgba(255,255,255,.11)!important}
body[data-style=liquid].light button:hover,body[data-style=liquid].light button:focus-visible{background:rgba(0,0,0,.07)!important}
body[data-style=liquid] .stats-metric,body[data-style=liquid] .notice{border-radius:14px;background:rgba(255,255,255,.07)!important;border:1px solid rgba(255,255,255,.14)!important}
</style>
<style>.downloads-popup #list{display:grid;gap:8px;padding:6px 4px}.dl-empty{padding:28px 14px;text-align:center;color:var(--p-muted,#a8a0b5);font-size:13px}.dl-card{display:grid;gap:7px;padding:10px 11px;border-radius:12px;background:var(--p-entry,rgba(255,255,255,.06));border:1px solid var(--p-border,rgba(255,255,255,.12))}body[data-style=liquid] .dl-card{background:rgba(255,255,255,.08)!important;border:1px solid rgba(255,255,255,.16)!important}.dl-row{display:flex;align-items:center;gap:9px;min-width:0}.dl-badge{flex:none;width:34px;height:34px;border-radius:9px;display:grid;place-items:center;font-size:10px;font-weight:800;letter-spacing:.03em;background:color-mix(in srgb,var(--p-accent,#ff6073) 20%,transparent);color:var(--p-accent,#ff6073);border:1px solid color-mix(in srgb,var(--p-accent,#ff6073) 38%,transparent)}.dl-badge.done{background:rgba(16,185,129,.18);color:#10b981;border-color:rgba(16,185,129,.42)}.dl-badge.err{background:rgba(244,63,94,.18);color:#fb7185;border-color:rgba(244,63,94,.4)}.dl-info{flex:1;min-width:0;display:grid;gap:2px}.dl-name{font-size:12.5px;font-weight:650;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}.dl-sub{font-size:11px;color:var(--p-muted,#b4abc2);white-space:nowrap;overflow:hidden;text-overflow:ellipsis;font-variant-numeric:tabular-nums}.dl-sub.done{color:#10b981;font-weight:600}.dl-sub.err{color:#fb7185}.dl-bar{height:5px;border-radius:999px;background:rgba(128,128,148,.22);overflow:hidden}.dl-fill{height:100%;border-radius:999px;background:var(--p-accent,#ff6073);transition:width .18s linear}.dl-fill.done{background:#10b981;width:100%!important}.dl-fill.indet{width:40%!important;animation:dlIndet 1.2s ease-in-out infinite}@keyframes dlIndet{0%{transform:translateX(-110%)}100%{transform:translateX(260%)}}.dl-acts{display:flex;gap:6px;flex-wrap:wrap}.dl-acts button{padding:5px 10px;border-radius:8px;font-size:11.5px;font-weight:600;border:1px solid var(--p-border,rgba(255,255,255,.15));background:rgba(255,255,255,.06);color:inherit;cursor:pointer}.dl-acts button.primary{background:var(--p-accent,#ff6073);color:var(--p-accent-text,#111);border-color:transparent}.dl-foot{width:100%;justify-content:center;padding:8px 10px!important;font-weight:600}.sh-hero,.vpn-hero{display:flex;align-items:center;justify-content:space-between;gap:10px;padding:12px;border-radius:14px;background:var(--p-entry,rgba(255,255,255,.06));border:1px solid var(--p-border,rgba(255,255,255,.12));margin-bottom:8px}.sh-big{font-size:24px;font-weight:800;color:var(--p-accent,#ff6073);line-height:1}.sh-row{display:flex;align-items:center;justify-content:space-between;gap:10px;padding:9px 11px;border-radius:11px;background:var(--p-entry,rgba(255,255,255,.05));border:1px solid var(--p-border,rgba(255,255,255,.1));margin-bottom:6px;font-size:12.5px}.sh-tog{padding:4px 11px;border-radius:999px;font-size:11.5px;font-weight:700;border:1px solid var(--p-border,rgba(255,255,255,.18));background:rgba(255,255,255,.06);color:inherit;cursor:pointer}.sh-tog.on{background:#10b981;color:#041b12;border-color:#10b981}.vpn-pill{padding:7px 14px;border-radius:999px;font-size:12px;font-weight:800;border:1px solid var(--p-border,rgba(255,255,255,.2));background:rgba(255,255,255,.07);color:inherit;cursor:pointer}.vpn-pill.on{background:#10b981;color:#041b12;border-color:#10b981;box-shadow:0 0 16px rgba(16,185,129,.35)}.vpn-add{display:flex;gap:6px;margin:6px 0 8px}.vpn-add input,.vpn-up input{flex:1;min-width:0;padding:7px 10px;border-radius:9px;border:1px solid var(--p-border,rgba(255,255,255,.18));background:rgba(0,0,0,.22);color:inherit;font-size:12px;outline:0}.vpn-chips{display:flex;flex-wrap:wrap;gap:6px;margin:6px 0}.vpn-chip{display:inline-flex;align-items:center;gap:5px;padding:4px 9px;border-radius:999px;font-size:11.5px;background:rgba(16,185,129,.15);color:#34d399;border:1px solid rgba(16,185,129,.35)}.vpn-chip button{padding:0 2px;font-size:13px;color:inherit;background:none;border:0;cursor:pointer}.vpn-quick{display:flex;flex-wrap:wrap;gap:5px;margin-top:4px}.vpn-quick button{padding:3px 8px;border-radius:999px;font-size:11px;border:1px dashed var(--p-border,rgba(255,255,255,.2));background:transparent;color:var(--p-muted,#aaa);cursor:pointer}.vpn-sec{font-size:11px;font-weight:700;letter-spacing:.04em;text-transform:uppercase;color:var(--p-muted,#a8a0b5);margin:10px 2px 4px}</style><header><h1 id="title">Eklentiler</h1><button id="close" aria-label="Kapat">×</button></header>
<main><div id="notice"></div><div id="list"></div></main>
<footer><div id="extFoot" style="display:flex;justify-content:space-between;gap:8px;width:100%"><button id="store">Chrome Web Mağazası</button><button id="manage">Yönet</button></div><div id="customFoot" style="width:100%" hidden></div></footer>
__LOCALIZATION__<script>
const $=id=>document.getElementById(id);const element=(tag,text='',cls='')=>{const n=document.createElement(tag);if(text!==undefined&&text!==null&&text!=='')n.textContent=text;if(cls)n.className=cls;return n};
const send=message=>chrome.webview.postMessage(message);
const button=(label,run)=>{const node=document.createElement('button');node.textContent=label;node.onclick=run;return node};
let expanded='',remove='',state={entries:[],pins:[],status:'',offer:null,loading:true};
const tr=(a,b)=>I18n.text(state.language,a,b);
function applyPopupTheme(payload){
    const pal=payload&&payload.themePalette;
    const style=payload&&payload.uiStyle||'classic';
    document.body.dataset.style=style;
    document.documentElement.dataset.style=style;
    if(pal&&typeof pal==='object'){
        document.body.dataset.themed='1';
        document.documentElement.style.colorScheme=pal.isLight?'light':'dark';
        document.documentElement.style.background=style==='liquid'?'transparent':pal.surface;
        document.body.style.setProperty('--p-surface',pal.surface);
        document.body.style.setProperty('--p-entry',pal.entry);
        document.body.style.setProperty('--p-ink',pal.ink);
        document.body.style.setProperty('--p-muted',pal.muted);
        document.body.style.setProperty('--p-border',pal.border);
        document.body.style.setProperty('--p-hover',pal.hover);
        document.body.style.setProperty('--p-accent',pal.accent);
        document.body.style.setProperty('--p-accent-text',pal.accentText);
        document.body.classList.toggle('light',pal.isLight===true);
    }else{
        delete document.body.dataset.themed;
        document.documentElement.style.removeProperty('color-scheme');
        document.documentElement.style.removeProperty('background');
        document.body.classList.toggle('light',payload&&payload.light===true);
    }
}

function setPopupFooter(customNode){const footer=document.querySelector('footer'),ef=$('extFoot'),cf=$('customFoot');if(!footer||!ef||!cf)return;if(customNode==='ext'){footer.hidden=false;ef.style.display='flex';cf.hidden=true;}else if(customNode){footer.hidden=false;ef.style.display='none';cf.hidden=false;cf.replaceChildren(customNode);}else{footer.hidden=true;ef.style.display='none';cf.hidden=true;}}
function render(){setPopupFooter('ext');
    document.documentElement.lang=I18n.valid(state.language);
    document.body.classList.remove('browser-menu','statistics-popup','light');
    applyPopupTheme(state);
    $('title').textContent=tr('Eklentiler','Extensions');
    $('close').setAttribute('aria-label',tr('Kapat','Close'));
    $('manage').textContent=tr('Yönet','Manage');
    $('store').textContent=tr('Chrome Web Mağazası','Chrome Web Store');
    const note=$('notice');note.replaceChildren();note.className=state.status||state.offer?'notice':'';
    if(state.offer){
        const title=document.createElement('strong');
        title.textContent=state.offer.remove?tr('Eklenti kaldırılsın mı?','Remove this extension?'):tr('Eklenti eklensin mi?','Add this extension?');
        const details=document.createElement('p');
        details.textContent=state.offer.text;
        const approve=button(state.offer.remove?tr('Kaldır','Remove'):tr('Eklentiyi ekle','Add extension'),()=>{
            const offer=state.offer;
            send(offer.command);state.offer=null;state.status=offer.remove?tr('Kaldırılıyor…','Removing…'):tr('Yükleniyor…','Installing…');render();
        });
        approve.className='primary';
        note.append(title,details,approve,button(tr('Vazgeç','Cancel'),()=>send('extpopup-cancel')));
    }else if(state.status)note.textContent=state.status;
    const list=$('list');list.replaceChildren();
    if(!state.entries.length){
        const text=document.createElement('p');
        text.textContent=state.loading?tr('Eklentiler yükleniyor…','Loading extensions…'):tr('Yüklü eklenti yok.','No installed extensions.');
        list.append(text);
    }
    for(const entry of state.entries){
        const row=document.createElement('div');row.className=entry.enabled?'ext-row':'ext-row off';
        const icon=document.createElement('span');icon.className='ext-icon';
        const name=button(entry.name,()=>send('extopen '+entry.id));name.className='ext-name';name.title=entry.name;
        if(/^data:image\/png;base64,[a-z0-9+/=]+$/i.test(entry.icon)){const img=new Image();img.src=entry.icon;img.alt='';icon.append(img)}
        else icon.textContent=entry.name.slice(0,2).toUpperCase();
        const pin=button('\ue840',()=>send('extpopup-pin '+entry.id));pin.className='pin';
        const pinned=state.pins.includes(entry.id);
        pin.setAttribute('aria-pressed',String(pinned));
        pin.title=pinned?tr('Sabitlemeyi kaldır','Unpin'):tr('Sabitle','Pin');
        pin.setAttribute('aria-label',pin.title);
        const menu=button('⋯',()=>{expanded=expanded===entry.id?'':entry.id;remove='';render()});
        menu.setAttribute('aria-label',tr('Eklenti seçenekleri','Extension options'));
        row.append(icon,name,pin,menu);list.append(row);
        if(expanded===entry.id){
            const actions=document.createElement('div');actions.className='row-menu';
            if(remove===entry.id)actions.append(
                button(tr('Kaldırmayı onayla','Confirm removal'),()=>{remove='';expanded='';send('extremove '+entry.id)}),
                button(tr('Vazgeç','Cancel'),()=>{remove='';render()})
            );
            else actions.append(
                button(entry.enabled?tr('Devre dışı bırak','Disable'):tr('Etkinleştir','Enable'),()=>send('exttoggle '+entry.id)),
                button(tr('Kaldır','Remove'),()=>{remove=entry.id;render()})
            );
            list.append(actions);
        }
    }
}
function renderBrowserMenu(menu,tabMenu=false){
    document.documentElement.lang=I18n.valid(menu.language);
    $('close').setAttribute('aria-label',I18n.text(menu.language,'Kapat'));
    document.body.classList.remove('statistics-popup');
    document.body.classList.add('browser-menu');
    applyPopupTheme(menu);
    $('title').textContent=menu.title;
    $('notice').replaceChildren();
    $('notice').className='';
    const list=$('list');
    list.replaceChildren();
    for(const entry of menu.entries){
        if(entry.divider){
            const divider=document.createElement('div');
            divider.className='menu-divider';
            divider.textContent=entry.title;
            list.append(divider);
        }else{
            const row=button('',()=>send(tabMenu?'tab-menu-item '+menu.tabId+' '+entry.command:'menu-item '+entry.index));
            row.disabled=entry.disabled===true;
            row.className='menu-entry';
            const leftWrap=document.createElement('span');
            leftWrap.style.cssText='display:inline-flex;align-items:center;gap:8px;min-width:0;overflow:hidden';
            if(entry.icon&&/^(https:\/\/|data:image\/)/.test(entry.icon)){
                const img=new Image(16,16);
                img.referrerPolicy='no-referrer';
                img.style.cssText='width:16px;height:16px;border-radius:3px;flex:none;object-fit:contain';
                img.src=entry.icon;
                leftWrap.append(img);
            }
            const title=document.createElement('span');
            title.style.cssText='overflow:hidden;text-overflow:ellipsis;white-space:nowrap';
            title.textContent=entry.title;
            leftWrap.append(title);
            row.append(leftWrap);
            if(entry.shortcut){
                const hint=document.createElement('small');
                hint.textContent=entry.shortcut;
                row.append(hint);
            }
            list.append(row);
        }
    }
    document.querySelector('main').scrollTop=0;
}

function renderStatistics(stats){
    const language=I18n.valid(stats.language);
    const label=(a,b)=>I18n.text(language,a,b);
    const number=value=>Number(value).toLocaleString(language);
    const ms=value=>value!==''&&value!=null&&Number.isFinite(Number(value))?number(Math.round(value))+' ms':'—';
    const element=(tag,text='',className='')=>{
        const node=document.createElement(tag);node.textContent=text;node.className=className;return node;
    };
    document.documentElement.lang=language;
    document.body.classList.remove('browser-menu');
    document.body.classList.add('statistics-popup');
    applyPopupTheme(stats);
    if(/^#[0-9a-f]{6}$/i.test(stats.accent))document.body.style.setProperty('--stats-accent',stats.accent);
    $('title').textContent=label('İstatistikler','Statistics');
    $('close').setAttribute('aria-label',label('Kapat','Close'));
    const note=$('notice');note.replaceChildren();note.className='';
    const site=element('div');
    site.append(element('strong',stats.url?stats.title||stats.url:label('Yeni sekme','New tab'),'stats-site'));
    if(stats.url){
        const address=element('small',stats.url,'stats-url');
        address.id='statsUrl';address.title=stats.url;
        site.append(address);
    }
    const [pages,total,sleeping]=stats.statistics.split('|').map(Number);
    const load=stats.loading?label('Yükleniyor…','Loading…'):stats.sameDocument
        ?label('Sayfa içi gezinme','Same-document navigation'):ms(stats.load);
    const grid=element('div','','stats-grid');
    function metric(name,value,id){
        const item=element('div','','stats-metric');
        const result=element('strong',String(value),id==='statsLoad'?'stats-load':'');
        if(id)result.id=id;
        item.append(element('small',name),result);grid.append(item);
    }
    metric(label('Bu sekmenin son yüklemesi','Last load for this tab'),load,'statsLoad');
    metric(label('Oturum ortalaması','Session average'),pages?ms(total/pages):'—');
    if(stats.timings){
        const [dns,connect,ttfb,dom,loaded,bytes,protocol]=stats.timings;
        metric(label('İlk bayt','First byte'),ms(ttfb),'statsTtfb');
        metric('DNS',ms(dns));
        metric(label('Bağlantı','Connection'),ms(connect));
        metric('DOM',ms(dom));
        metric(label('Sayfa yükleme olayı','Page load event'),ms(loaded));
        metric(label('Ana belge aktarımı','Main document transfer'),Number.isFinite(bytes)?(bytes/1024).toLocaleString(language,{maximumFractionDigits:1})+' KiB':'—');
        if(protocol)metric(label('Protokol','Protocol'),protocol);
    }
    metric('RAM',stats.memory.ram?stats.memory.ram+' MiB':'—');
    metric('CPU',stats.memory.cpu?stats.memory.cpu+'%':'—');
    metric(label('Uyuyan sekme','Sleeping tabs'),number(sleeping));
    metric(label('Tamamlanan yükleme','Completed loads'),number(pages));
    if(stats.failedLoads)metric(label('Başarısız yükleme','Failed loads'),number(stats.failedLoads));
    const list=$('list');list.replaceChildren(site,grid);
    if(stats.recent.length){
        const recent=element('div');
        recent.append(element('strong',label('Son sayfa yüklemeleri','Recent page loads')));
        for(const [host,time] of stats.recent){
            const row=element('div','','stats-recent');
            row.append(element('span',host||label('Yerel sayfa','Local page')),element('strong',ms(time)));
            recent.append(row);
        }
        list.append(recent);
    }
}

function renderDownloads(data){
    const language=I18n.valid(data.language||'tr');
    const trp=(trText,enText)=>language==='tr'?trText:enText;
    document.documentElement.lang=language;
    document.body.className='downloads-popup';
    document.body.classList.toggle('light',Boolean(data.light));
    applyPopupTheme(data);
    if(data.accent)document.body.style.setProperty('--p-accent',data.accent);
    $('title').textContent=data.title||trp('İndirmeler','Downloads');
    $('close').setAttribute('aria-label',trp('Kapat','Close'));
    $('notice').replaceChildren();
    const list=$('list');
    list.replaceChildren();
    const items=Array.isArray(data.items)?data.items:[];
    const fmt=b=>{
        let n=Math.max(0,Number(b)||0);
        const u=['B','KB','MB','GB','TB','PB'];
        let i=0;
        while(n>=1024&&i<u.length-1){n/=1024;i++;}
        return (i===0?Math.round(n):n>=100?n.toFixed(0):n>=10?n.toFixed(1):n.toFixed(2))+' '+u[i];
    };
    const badgeOf=name=>{
        const ext=(name.split('.').pop()||'').toUpperCase();
        if(['EXE','MSI','DMG','APP'].includes(ext))return ext;
        if(['ZIP','RAR','7Z','TAR','GZ'].includes(ext))return ext;
        if(['PNG','JPG','JPEG','WEBP','GIF','SVG'].includes(ext))return 'IMG';
        if(['MP4','MKV','WEBM','MOV','AVI'].includes(ext))return 'VID';
        if(['MP3','WAV','FLAC','OGG'].includes(ext))return 'AUD';
        if(ext==='PDF')return 'PDF';
        return ext.length>=2&&ext.length<=4?ext:'FILE';
    };
    if(!items.length){
        list.append(element('div',trp('Henüz indirilen bir dosya yok.','No downloads in this session yet.'),'dl-empty'));
    }else{
        for(const d of items){
            const card=element('div','','dl-card');
            const name=(d.path||'').split(/[\\/]/).pop()||trp('İndirilen dosya','Downloaded file');
            const row=element('div','','dl-row');
            const bClass='dl-badge'+(d.state===2?' done':d.state===1?' err':'');
            row.append(element('div',badgeOf(name),bClass));
            const info=element('div','','dl-info');
            const nm=element('div',name,'dl-name');nm.title=d.path||name;
            info.append(nm);
            const pct=d.total>0?Math.min(100,Math.round((d.bytes/d.total)*100)):0;
            let subText='',subCls='dl-sub';
            if(d.state===0){
                const spd=d.bps>1024?(' · '+fmt(d.bps)+'/sn'):'';
                let eta='';
                if(d.bps>1024&&d.total>d.bytes){
                    const sec=Math.max(1,Math.round((d.total-d.bytes)/d.bps));
                    eta=sec<60?(' · ~'+sec+(language==='tr'?' sn':'s')):(' · ~'+Math.ceil(sec/60)+(language==='tr'?' dk':'m'));
                }
                subText=fmt(d.bytes)+(d.total>0?(' / '+fmt(d.total)+' ('+pct+'%)'):'')+spd+eta;
            }else if(d.state===2){
                subCls='dl-sub done';
                subText='✓ '+trp('Tamamlandı','Completed')+' · '+fmt(d.bytes||d.total);
            }else{
                subCls='dl-sub err';
                subText=trp('İptal edildi veya kesildi','Cancelled or interrupted');
            }
            info.append(element('div',subText,subCls));
            row.append(info);
            card.append(row);
            if(d.state===0){
                const bar=element('div','','dl-bar');
                const fill=element('div','','dl-fill'+(d.total>0?'':' indet'));
                if(d.total>0)fill.style.width=pct+'%';
                bar.append(fill);
                card.append(bar);
            }
            const acts=element('div','','dl-acts');
            if(d.state===0){
                const pBtn=element('button',trp('Duraklat','Pause'));pBtn.onclick=()=>send('pause '+d.id);
                const cBtn=element('button',trp('İptal','Cancel'));cBtn.onclick=()=>send('cancel '+d.id);
                acts.append(pBtn,cBtn);
            }else if(d.state===2){
                const oBtn=element('button',trp('Dosyayı Aç','Open File'),'primary');oBtn.onclick=()=>{send('dl-open '+d.id);send('extpopup-close')};
                const fBtn=element('button',trp('Klasörde Göster','Show in Folder'));fBtn.onclick=()=>{send('dl-reveal '+d.id);send('extpopup-close')};
                acts.append(oBtn,fBtn);
            }else if(d.canResume){
                const rBtn=element('button',trp('Sürdür','Resume'),'primary');rBtn.onclick=()=>send('resume '+d.id);
                acts.append(rBtn);
            }
            if(acts.childNodes.length)card.append(acts);
            list.append(card);
        }
    }
    const allBtn=element('button',trp('Tüm İndirmeler (Ctrl+J)','All Downloads (Ctrl+J)'),'dl-foot');
    allBtn.onclick=()=>send('downloads-all');
    setPopupFooter(allBtn);
}

function renderShields(data){
    const language=I18n.valid(data.language||'tr');
    const trp=(a,b)=>language==='tr'?a:b;
    document.documentElement.lang=language;
    document.body.className='downloads-popup';
    document.body.classList.toggle('light',Boolean(data.light));
    applyPopupTheme(data);
    if(data.accent)document.body.style.setProperty('--p-accent',data.accent);
    $('title').textContent=trp('NEGATIVE Kalkanlar','NEGATIVE Shields');
    $('notice').replaceChildren();
    const list=$('list');list.replaceChildren();
    const hero=element('div','','sh-hero');
    const left=element('div');
    left.append(element('div',String(data.blocked||0),'sh-big'),element('small',trp('Engellenen reklam ve izleyici','Ads & trackers blocked')));
    hero.append(left);
    if(data.host){
        const siteBtn=element('button',data.siteEnabled?trp('Kalkan Açık','Shields UP'):trp('Kalkan Kapalı','Shields DOWN'),'sh-tog'+(data.siteEnabled?' on':''));
        siteBtn.onclick=()=>send('brave-act shield-site');
        hero.append(siteBtn);
    }
    list.append(hero);
    if(data.host){
        const hostRow=element('div','','sh-row');
        hostRow.append(element('span',trp('Aktif site','Current site')),element('strong',data.host));
        list.append(hostRow);
    }
    const addToggle=(labelTxt,isOn,cmd)=>{
        const r=element('div','','sh-row');
        r.append(element('span',labelTxt));
        const b=element('button',isOn?trp('Açık','On'):trp('Kapalı','Off'),'sh-tog'+(isOn?' on':''));
        b.onclick=()=>send('brave-act '+cmd);
        r.append(b);list.append(r);
    };
    addToggle(trp('Reklam engelleme','Block ads'),data.blockAds,'shield-ads');
    addToggle(trp('İzleyici engelleme','Block trackers'),data.blockTrackers,'shield-trackers');
    addToggle(trp('Parmak izi koruması','Fingerprint protection'),data.fingerprint,'shield-fp');
    addToggle(trp('HTTPS yükseltme','Upgrade to HTTPS'),data.httpsOnly,'shield-https');
    const rd=element('button',trp('Okuma Modu (Speedreader)','Reader Mode (Speedreader)'),'dl-foot');
    rd.onclick=()=>send('brave-act shield-reader');
    setPopupFooter(rd);
}

$('close').onclick=()=>send('extpopup-close');
$('manage').onclick=()=>send('extpopup-manage');
$('store').onclick=()=>{send('extpopup-close');send('open https://chromewebstore.google.com/')};
document.addEventListener('keydown',e=>{if(e.key==='Escape')send('extpopup-close')});
chrome.webview.addEventListener('message',({data})=>{
    if(data.startsWith('menu-state ')){
        try{renderBrowserMenu(JSON.parse(data.slice(11)))}catch{}
    }else if(data.startsWith('tab-menu-state ')){
        try{renderBrowserMenu(JSON.parse(data.slice(15)),true)}catch{}
    }else if(data.startsWith('downloads-state ')){
        try{renderDownloads(JSON.parse(data.slice(16)))}catch{}
    }else if(data.startsWith('shields-state ')){
        try{renderShields(JSON.parse(data.slice(14)))}catch{}
    }else if(data.startsWith('stats-state ')){
        try{renderStatistics(JSON.parse(data.slice(12)))}catch{}
    }else if(data.startsWith('extpopup-state ')){
        try{state=JSON.parse(data.slice(15));render()}catch{}
    }
});
render();
send('extpopup-ready');
</script>


"####;

pub const LAZY_IMAGES_JS: &str = r####"(() => {
    const images = document.images;
    const candidates = [];
    const bottom = innerHeight * 2;
    for (let i = 0; i < images.length && i < 160; i++) {
        const img = images[i];
        if (!img.complete && !img.hasAttribute('loading') && img.fetchPriority !== 'high'
            && img.getBoundingClientRect().top >= bottom) candidates.push(img);
    }
    for (const img of candidates) img.loading = 'lazy';
})();
"####;

pub const STORE_PAGE_JS: &str = r####"(() => {
    if (window.top !== window || location.origin !== "https://chromewebstore.google.com") return;
    const isProduct = () => /^\/detail\/(?:[^/]+\/)?[a-p]{32}\/?$/.test(location.pathname);
    const storeLabel = /^(?:add to (?:chrome|edge)|remove from (?:chrome|edge)|(?:chrome|edge)[’']?\s*(?:a ekle|dan kaldır)|uzantıyı ekle)$/iu;
    const reserved = "https://chromewebstore.google.com/.well-known/negative-install";
    const removeRoute = "https://chromewebstore.google.com/.well-known/negative-remove";
    const brand = "__BROWSER_NAME__";
    const installed = () => Array.isArray(window.__browserStoreInstalled)
        && window.__browserStoreInstalled.includes(location.pathname.split("/").filter(Boolean).at(-1));

    function addBrowserButton() {
        const existing = document.querySelector("[data-browser-store-install]");
        if (!isProduct()) { existing?.remove(); return; }
        const turkish = document.documentElement.lang.toLowerCase().startsWith("tr");
        const label = installed()
            ? (turkish ? (brand === "babaogul" ? "babaogul’dan çıkar" : "NEGATIVE’den çıkar") : `Remove from ${brand}`)
            : turkish
            ? (brand === "babaogul" ? "babaogul’a ekle" : "NEGATIVE’e ekle")
            : `Add to ${brand}`;
        if (existing) {
            if (existing.textContent !== label) existing.textContent = label;
            return;
        }
        const original = [...document.querySelectorAll('button:not([data-browser-store-install]),[role="button"]:not([data-browser-store-install])')].find(button =>
            [button.getAttribute("aria-label"), button.textContent].some(text => storeLabel.test(text?.trim())));
        if (!original) return;
        const install = document.createElement("button");
        install.type = "button";
        install.dataset.browserStoreInstall = "";
        install.textContent = label;
        install.title = brand;
        install.style.cssText = "padding:8px 20px;min-height:40px;border:1px solid #777;border-radius:20px;color:#fff;background:#222;cursor:pointer;font:600 14px system-ui,sans-serif";
        install.addEventListener("click", event => {
            if (!event.isTrusted || !isProduct()) return;
            event.preventDefault();
            location.assign(installed() ? removeRoute : reserved);
        });
        original.hidden = true;
        original.style.setProperty("display", "none", "important");
        original.after(install);
    }

    addBrowserButton();
    window.addEventListener("browser-store-state", addBrowserButton);
    new MutationObserver(addBrowserButton).observe(document.body, {childList:true, subtree:true});
})();
"####;

pub const SEARCH_BRAND_JS: &str = r####"(() => {
    if (window.top !== window || location.origin !== "https://www.google.com" ||
        location.pathname !== "/search") return;

    const logo = document.querySelector('header a#logo, form a#logo, a#logo, header img[alt="Google"], form img[alt="Google"]');
    if (!logo) return;
    const label = document.createElement("span");
    const source = document.createElement("small");
    const brand = "__BROWSER_NAME__";
    const imageData = "__SEARCH_LOGO_BASE64__";
    label.textContent = brand;
    source.textContent = document.documentElement.lang.startsWith("tr") ? "Sonuçlar: Google" : "Results: Google";
    label.style.cssText = "display:flex;flex-direction:column;justify-content:center;min-height:30px;line-height:1.05;font:700 15px/1.05 system-ui,sans-serif;letter-spacing:-.02em;white-space:nowrap;color:inherit";
    source.style.cssText = "font:400 9px/1.3 system-ui,sans-serif;letter-spacing:normal";
    if (imageData) {
        const image = document.createElement("img");
        const height = brand === "babaogul" ? 97 : 69;
        image.alt = brand;
        image.width = 480;
        image.height = height;
        image.style.cssText = `display:block;width:clamp(124px,16vw,180px);height:auto;aspect-ratio:480/${height};object-fit:contain;object-position:left center`;
        if (brand === "babaogul") image.style.filter = "drop-shadow(0 0 1px #d9c7ff)";
        image.addEventListener("error", () => image.replaceWith(document.createTextNode(brand)), {once:true});
        image.src = "data:image/webp;base64," + imageData;
        label.style.textDecoration = "none";
        label.style.width = "max-content";
        label.replaceChildren(image);
        const fitLogo = () => {
            if (!image.isConnected) return;
            const field = document.querySelector('textarea[name="q"], input[name="q"]');
            const logoBox = image.getBoundingClientRect();
            const fieldBox = field?.getBoundingClientRect();
            const beside = fieldBox && fieldBox.width > 0 && fieldBox.left > logoBox.left
                && fieldBox.top < logoBox.bottom + 24 && fieldBox.bottom > logoBox.top - 24;
            image.style.maxWidth = beside
                ? Math.max(0, Math.floor(fieldBox.left - logoBox.left - 42)) + "px"
                : "";
        };
        requestAnimationFrame(fitLogo);
        window.addEventListener("resize", fitLogo, {passive:true});
    }
    label.append(source);
    label.dataset.browserSearchBrand = "__BROWSER_NAME__";
    if (logo.matches("a")) {
        logo.replaceChildren(label);
        logo.setAttribute("aria-label", brand + " · " + source.textContent);
    } else {
        logo.replaceWith(label);
    }
})();
"####;

pub const NEGATIVE_SEARCH_LOGO_B64: &str = r####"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"####;

pub const BABAOGUL_SEARCH_LOGO_B64: &str = r####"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"####;

pub const NEGATIVE_LOGO_B64: &str = r####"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"####;

pub const BABAOGUL_LOGO_B64: &str = r####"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"####;

pub const NAVIGATION_TIMING_JSON: &str = r####"{
  "expression": "(() => { const n = performance.getEntriesByType('navigation')[0]; if (!n) return null; return [n.domainLookupEnd - n.domainLookupStart, n.connectEnd - n.connectStart, n.responseStart ? n.responseStart - n.requestStart : null, n.domContentLoadedEventEnd || null, n.loadEventEnd || null, n.transferSize, n.nextHopProtocol]; })()",
  "returnByValue": true
}
"####;
