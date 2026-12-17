use std::path::PathBuf;
use tao::{
    dpi::{LogicalPosition, LogicalSize},
    event::{Event, WindowEvent},
    event_loop::{ControlFlow, EventLoopBuilder},
    window::WindowBuilder,
};
#[cfg(target_os = "macos")]
use tao::platform::macos::WindowBuilderExtMacOS;
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
use tao::platform::unix::WindowExtUnix;
use url::Url;
use wry::{Rect, WebView, WebViewBuilder};
#[cfg(any(
    target_os = "linux",
    target_os = "dragonfly",
    target_os = "freebsd",
    target_os = "netbsd",
    target_os = "openbsd"
))]
use wry::WebViewBuilderExtUnix;

enum UserEvent {
    Ipc(String),
}

struct Tab {
    id: u32,
    title: String,
    url: String,
    view: Option<WebView>,
}

fn build_child<'a>(builder: WebViewBuilder<'a>, window: &tao::window::Window) -> wry::Result<WebView> {
    #[cfg(target_os = "macos")]
    {
        builder.build_as_child(window)
    }
    #[cfg(any(
        target_os = "linux",
        target_os = "dragonfly",
        target_os = "freebsd",
        target_os = "netbsd",
        target_os = "openbsd"
    ))]
    {
        let vbox = window.default_vbox().expect("GTK default_vbox unavailable");
        builder.build_gtk(vbox)
    }
}

fn prefs_path() -> PathBuf {
    let home = std::env::var_os("HOME").map(PathBuf::from).unwrap_or_else(std::env::temp_dir);
    #[cfg(target_os = "macos")]
    let dir = home.join("Library").join("Application Support").join("NEGATIVE");
    #[cfg(not(target_os = "macos"))]
    let dir = std::env::var_os("XDG_CONFIG_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| home.join(".config"))
        .join("NEGATIVE");
    let _ = std::fs::create_dir_all(&dir);
    dir.join("prefs.json")
}

fn resolve_input(raw: &str) -> String {
    let s = raw.trim();
    if let Ok(u) = Url::parse(s) {
        if matches!(u.scheme(), "http" | "https") {
            return u.to_string();
        }
    }
    if !s.contains(' ') && s.contains('.') {
        return format!("https://{s}");
    }
    format!("https://www.google.com/search?q={}", url::form_urlencoded::byte_serialize(s.as_bytes()).collect::<String>())
}

fn main() -> wry::Result<()> {
    let event_loop = EventLoopBuilder::<UserEvent>::with_user_event().build();
    let proxy = event_loop.create_proxy();

    let mut wb = WindowBuilder::new()
        .with_title("NEGATIVE")
        .with_inner_size(LogicalSize::new(1180.0, 780.0))
        .with_transparent(true);
    #[cfg(target_os = "macos")]
    {
        wb = wb
            .with_titlebar_transparent(true)
            .with_fullsize_content_view(true)
            .with_title_hidden(true);
    }
    let window = wb.build(&event_loop).expect("failed to build window");

    #[cfg(target_os = "macos")]
    {
        let _ = window_vibrancy::apply_vibrancy(
            &window,
            window_vibrancy::NSVisualEffectMaterial::HudWindow,
            None,
            Some(14.0),
        );
    }

    let sz = window.inner_size().to_logical::<f64>(window.scale_factor());
    let shell = WebViewBuilder::new()
        .with_transparent(true)
        .with_html(r####"<!doctype html>
<html lang="tr">
<head>
<meta charset="utf-8">
<style>
*{box-sizing:border-box}
:root{
  --accent:#ff6073;--accent-text:#111;--chrome:#1b1518;--toolbar:#271c20;--canvas:#141013;
  --entry:#1c1a21;--surface:#20171c;--ink:#fff7f7;--muted:#bdb4c4;--border:#483237;
  --hover:rgba(255,255,255,.08);--tab-active:#502c35;--rad:14px;--glass-op:12%;
}
html,body{margin:0;height:100%;font:13.5px -apple-system,BlinkMacSystemFont,"SF Pro Text",sans-serif;color:var(--ink);background:var(--canvas);overflow:hidden;user-select:none}
button,input,select{font:inherit;color:inherit}
button{border:0;background:none;border-radius:8px;cursor:pointer}
button:hover{background:var(--hover)}
header{height:40px;display:flex;align-items:center;gap:6px;padding:0 12px 0 78px;background:var(--chrome);border-bottom:1px solid var(--border)}
#tabs{display:flex;gap:4px;overflow:auto;scrollbar-width:none;flex:1;min-width:0}
.tab{display:flex;align-items:center;gap:7px;height:28px;min-width:86px;max-width:190px;padding:0 10px;border-radius:calc(var(--rad) * 0.65);color:var(--muted);flex:none}
.tab.active{background:var(--tab-active);color:var(--ink)}
.tab span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap;font-size:12.5px}
.tab b{margin-left:auto;opacity:0;font-weight:600;padding:0 3px}
.tab:hover b{opacity:1}
#add{width:28px;height:28px;font-size:18px;flex:none}
nav{height:46px;display:flex;align-items:center;gap:8px;padding:0 12px;background:var(--toolbar);border-bottom:1px solid var(--border)}
nav>button{width:30px;height:30px;font-size:16px;flex:none}
form.addr{flex:1;height:32px;display:flex;align-items:center;gap:8px;padding:0 12px;background:var(--entry);border:1px solid var(--border);border-radius:calc(var(--rad) * 0.85)}
form.addr:focus-within{border-color:var(--accent)}
input{flex:1;min-width:0;border:0;background:none;outline:0;color:var(--ink)}
#bookmarks{height:32px;display:flex;align-items:center;gap:5px;padding:0 12px;background:var(--toolbar);border-bottom:1px solid var(--border);overflow:auto;scrollbar-width:none}
#saveSite{padding:3px 8px;font-size:12px;color:var(--accent);font-weight:600;white-space:nowrap;flex:none}
#bookmarkItems{display:flex;align-items:center;gap:4px;min-width:0}
#bookmarkItems button{display:inline-flex;align-items:center;gap:6px;height:24px;max-width:165px;padding:0 8px;border-radius:7px;font-size:12px;color:var(--ink)}
#bookmarkItems button img{width:14px;height:14px;border-radius:3px;flex:none}
#bookmarkItems button span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
main{position:fixed;inset:118px 0 0;overflow:auto;padding:48px 7vw;background:var(--canvas)}
main[hidden]{display:none}
.hero{max-width:640px;margin:0 auto 36px;text-align:center}
.brand{letter-spacing:.28em;font-weight:700;font-size:12px;color:var(--accent)}
.hero h1{margin:10px 0 22px;font-size:48px;font-weight:600;letter-spacing:-.04em}
.hero form{height:46px;display:flex;align-items:center;gap:10px;padding:0 16px;background:var(--entry);border:1px solid var(--border);border-radius:calc(var(--rad) * 0.85)}
.hero form:focus-within{border-color:var(--accent)}
h2{max-width:740px;margin:0 auto 12px;font-size:13px;color:var(--muted);font-weight:600}
.links{max-width:740px;margin:0 auto;display:grid;grid-template-columns:repeat(auto-fill,minmax(145px,1fr));gap:10px}
.links button{display:inline-flex;align-items:center;gap:8px;height:44px;min-width:0;padding:0 14px;background:var(--entry);border:1px solid var(--border);border-radius:var(--rad);overflow:hidden}
.links button:hover{border-color:var(--accent)}
.links button img{width:17px;height:17px;border-radius:4px;flex:none}
.links button span{overflow:hidden;text-overflow:ellipsis;white-space:nowrap}
#settingsPanel{position:fixed;inset:40px 0 0;z-index:10;overflow:auto;padding:28px 6vw;background:var(--canvas)}
#settingsPanel[hidden]{display:none}
.s-head{display:flex;align-items:center;justify-content:space-between;max-width:860px;margin:0 auto 18px}
.s-head h1{margin:0;font-size:26px}
.s-head button{font-size:22px;width:34px;height:34px}
.s-card{max-width:860px;margin:0 auto 12px;padding:14px 16px;background:var(--surface);border:1px solid var(--border);border-radius:var(--rad)}
.s-row{display:flex;align-items:center;justify-content:space-between;gap:14px;margin:8px 0;flex-wrap:wrap}
.s-row select{background:var(--entry);border:1px solid var(--border);border-radius:8px;padding:6px 10px;color:var(--ink)}
.s-row input[type=range]{width:220px;accent-color:var(--accent)}
.theme-grid{display:grid;grid-template-columns:repeat(auto-fill,minmax(160px,1fr));gap:10px;margin-top:10px}
.theme-card{display:flex;flex-direction:column;gap:6px;padding:11px;border-radius:var(--rad);border:1px solid var(--border);background:var(--entry);text-align:left}
.theme-card.active{border:2px solid var(--accent)}
.swatches{display:flex;gap:6px}
.sw{width:16px;height:16px;border-radius:50%;border:1px solid rgba(128,128,128,.35)}
/* Liquid Glass */
html[data-style=liquid],body[data-style=liquid]{background:transparent!important}
body[data-style=liquid] header{background:color-mix(in srgb,var(--canvas) max(0%,calc(var(--glass-op) - 4%)),transparent)!important}
body[data-style=liquid] nav,body[data-style=liquid] #bookmarks{background:color-mix(in srgb,var(--canvas) var(--glass-op),transparent)!important}
body[data-style=liquid] main,body[data-style=liquid] #settingsPanel{background:color-mix(in srgb,var(--canvas) var(--glass-op),transparent)!important}
body[data-style=liquid] .s-card,body[data-style=liquid] .links button,body[data-style=liquid] form.addr,body[data-style=liquid] .hero form,body[data-style=liquid] .theme-card{background:color-mix(in srgb,var(--surface) calc(var(--glass-op) + 8%),transparent)!important;border-color:rgba(255,255,255,.16)!important}
body.settings-open main,body.settings-open nav,body.settings-open #bookmarks{visibility:hidden}
</style>
</head>
<body>
<header>
  <div id="tabs"></div>
  <button id="add" title="Yeni sekme">+</button>
</header>
<nav>
  <button id="back" title="Geri">‹</button>
  <button id="fwd" title="İleri">›</button>
  <button id="reload" title="Yenile">⟳</button>
  <button id="home" title="Ana sayfa">⌂</button>
  <form class="addr" id="addrForm"><input id="address" placeholder="Web'de ara veya adres gir"></form>
  <button id="settingsBtn" title="Ayarlar">⚙</button>
</nav>
<div id="bookmarks">
  <button id="saveSite">☆ Kısayol kaydet</button>
  <div id="bookmarkItems"></div>
</div>
<main id="homeView">
  <section class="hero">
    <div class="brand">NEGATIVE</div>
    <h1>Yeni sekme</h1>
    <form id="homeForm"><input id="homeSearch" placeholder="Web'de ara"><button type="submit">↗</button></form>
  </section>
  <h2>Hızlı erişim</h2>
  <div class="links" id="homeLinks"></div>
</main>
<section id="settingsPanel" hidden>
  <div class="s-head"><h1>Ayarlar</h1><button id="closeSettings">×</button></div>
  <div class="s-card">
    <div class="s-row">
      <span>Arayüz stili</span>
      <select id="uiStyle">
        <option value="classic">Klasik (Negative)</option>
        <option value="liquid">Liquid Glass (macOS Vibrancy)</option>
      </select>
    </div>
    <div class="s-row">
      <span>Cam opaklığı (<output id="opOut">12%</output>)</span>
      <input id="glassOp" type="range" min="0" max="75" value="12">
    </div>
    <div class="s-row">
      <span>Köşe yuvarlaklığı (<output id="radOut">14 px</output>)</span>
      <input id="glassRad" type="range" min="0" max="24" value="14">
    </div>
  </div>
  <div class="s-card">
    <strong>Renk Temaları</strong>
    <div class="theme-grid" id="themeGrid"></div>
  </div>
</section>
<script>
const send = m => window.ipc.postMessage(m);
const $ = s => document.querySelector(s);
const THEMES = [
  {id:'classic',name:'Negative Klasik',sw:['#1b1518','#271c20','#ff6073'],c:{chrome:'#1b1518',toolbar:'#271c20',canvas:'#141013',entry:'#1c1a21',surface:'#20171c',ink:'#fff7f7',muted:'#bdb4c4',border:'#483237',tab:'#502c35',accent:'#ff6073'}},
  {id:'fluent',name:'Fluent',sw:['#202020','#2C2C2C','#60CDFF'],c:{chrome:'#202020',toolbar:'#252525',canvas:'#141414',entry:'#2C2C2C',surface:'#2C2C2C',ink:'#F0F0F0',muted:'#B3B3B3',border:'#3A3A3A',tab:'#333333',accent:'#60CDFF'}},
  {id:'oled',name:'OLED Siyah',sw:['#000000','#0A0A0A','#60CDFF'],c:{chrome:'#000000',toolbar:'#050505',canvas:'#000000',entry:'#0A0A0A',surface:'#0A0A0A',ink:'#FFFFFF',muted:'#B8B8B8',border:'#262626',tab:'#141414',accent:'#60CDFF'}},
  {id:'deep-tide',name:'Deep Tide',sw:['#0E1A24','#152633','#3DD6C6'],c:{chrome:'#0E1A24',toolbar:'#11202C',canvas:'#0B141C',entry:'#152633',surface:'#152633',ink:'#E4EEF3',muted:'#A9BFCC',border:'#254252',tab:'#1D3444',accent:'#3DD6C6'}},
  {id:'glacier',name:'Glacier',sw:['#14191F','#1B222A','#7FAEF5'],c:{chrome:'#14191F',toolbar:'#10151A',canvas:'#0F1318',entry:'#1B222A',surface:'#1B222A',ink:'#E6ECF2',muted:'#AAB8C6',border:'#2C3846',tab:'#25303B',accent:'#7FAEF5'}},
  {id:'solarized',name:'Solarized',sw:['#073642','#002B36','#268BD2'],c:{chrome:'#073642',toolbar:'#052F3A',canvas:'#002B36',entry:'#073642',surface:'#073642',ink:'#93A1A1',muted:'#839496',border:'#2B4E58',tab:'#0B414F',accent:'#268BD2'}},
  {id:'catppuccin',name:'Catppuccin Mocha',sw:['#1E1E2E','#313244','#94E2D5'],c:{chrome:'#181825',toolbar:'#1E1E2E',canvas:'#1E1E2E',entry:'#181825',surface:'#242438',ink:'#CDD6F4',muted:'#9399B2',border:'#313244',tab:'#313244',accent:'#94E2D5'}},
  {id:'nord',name:'Nord',sw:['#2E3440','#3B4252','#88C0D0'],c:{chrome:'#2E3440',toolbar:'#343B48',canvas:'#292E39',entry:'#3B4252',surface:'#3B4252',ink:'#E5E9F0',muted:'#D8DEE9',border:'#434C5E',tab:'#434C5E',accent:'#88C0D0'}},
  {id:'dracula',name:'Dracula',sw:['#282936','#3A3C4E','#A1EFE4'],c:{chrome:'#21222C',toolbar:'#282936',canvas:'#282936',entry:'#3A3C4E',surface:'#323444',ink:'#E9E9F4',muted:'#A8AFCB',border:'#4D4F68',tab:'#4D4F68',accent:'#A1EFE4'}},
  {id:'gruvbox',name:'Gruvbox',sw:['#282828','#3C3836','#8EC07C'],c:{chrome:'#1D2021',toolbar:'#282828',canvas:'#282828',entry:'#3C3836',surface:'#32302F',ink:'#D5C4A1',muted:'#BDAE93',border:'#504945',tab:'#504945',accent:'#8EC07C'}}
];
let cfg = {theme:'classic',style:'liquid',glassOp:12,rad:14,marks:[
  {title:'Google',url:'https://google.com'},
  {title:'YouTube',url:'https://youtube.com'},
  {title:'GitHub',url:'https://github.com'},
  {title:'Wikipedia',url:'https://wikipedia.org'}
]};
let activeUrl = '', activeTitle = '';
const host = u => { try { return new URL(u).hostname; } catch { return u; } };
const fav = u => 'https://www.google.com/s2/favicons?sz=32&domain=' + encodeURIComponent(host(u));

function applyTheme() {
  const t = THEMES.find(x => x.id === cfg.theme) || THEMES[0];
  const r = document.documentElement.style;
  for (const [k,v] of Object.entries(t.c)) r.setProperty('--' + (k === 'tab' ? 'tab-active' : k), v);
  r.setProperty('--rad', cfg.rad + 'px');
  r.setProperty('--glass-op', cfg.glassOp + '%');
  document.documentElement.dataset.style = cfg.style;
  document.body.dataset.style = cfg.style;
  $('#uiStyle').value = cfg.style;
  $('#glassOp').value = cfg.glassOp; $('#opOut').textContent = cfg.glassOp + '%';
  $('#glassRad').value = cfg.rad; $('#radOut').textContent = cfg.rad + ' px';
  send('style:' + cfg.style);
}
function saveCfg() { send('prefs:' + JSON.stringify(cfg)); }
function renderBookmarks() {
  const bar = $('#bookmarkItems'), home = $('#homeLinks');
  bar.replaceChildren(); home.replaceChildren();
  for (const m of cfg.marks) {
    for (const [target, limit] of [[bar, 999], [home, 12]]) {
      if (target.childElementCount >= limit) continue;
      const b = document.createElement('button');
      const img = new Image(); img.src = fav(m.url); img.onerror = () => img.remove();
      const sp = document.createElement('span'); sp.textContent = m.title || host(m.url);
      b.append(img, sp); b.title = m.url;
      b.onclick = () => send('go:' + m.url);
      b.oncontextmenu = e => { e.preventDefault(); cfg.marks = cfg.marks.filter(x => x.url !== m.url); saveCfg(); renderBookmarks(); };
      target.append(b);
    }
  }
}
function renderThemeGrid() {
  const g = $('#themeGrid'); g.replaceChildren();
  for (const t of THEMES) {
    const c = document.createElement('button');
    c.className = 'theme-card' + (cfg.theme === t.id ? ' active' : '');
    const sw = document.createElement('div'); sw.className = 'swatches';
    for (const col of t.sw) { const d = document.createElement('span'); d.className = 'sw'; d.style.background = col; sw.append(d); }
    const nm = document.createElement('strong'); nm.textContent = t.name;
    c.append(sw, nm);
    c.onclick = () => { cfg.theme = t.id; applyTheme(); saveCfg(); renderThemeGrid(); };
    g.append(c);
  }
}
window.__updateTabs = (tabs, activeId) => {
  const box = $('#tabs'); box.replaceChildren();
  let cur = tabs[0];
  for (const t of tabs) {
    if (t.id === activeId) cur = t;
    const b = document.createElement('button');
    b.className = 'tab' + (t.id === activeId ? ' active' : '');
    const sp = document.createElement('span'); sp.textContent = t.title || 'Yeni sekme';
    const x = document.createElement('b'); x.textContent = '×';
    x.onclick = e => { e.stopPropagation(); send('close:' + t.id); };
    b.onclick = () => send('select:' + t.id);
    b.append(sp, x); box.append(b);
  }
  activeUrl = cur?.url || ''; activeTitle = cur?.title || '';
  $('#address').value = activeUrl;
  $('#homeView').hidden = Boolean(activeUrl);
};
window.__loadPrefs = raw => { try { Object.assign(cfg, JSON.parse(raw)); } catch {} applyTheme(); renderBookmarks(); renderThemeGrid(); };

$('#add').onclick = () => send('new');
$('#back').onclick = () => send('back');
$('#fwd').onclick = () => send('forward');
$('#reload').onclick = () => send('reload');
$('#home').onclick = () => send('home');
$('#addrForm').onsubmit = e => { e.preventDefault(); const v = $('#address').value.trim(); if (v) send('go:' + v); };
$('#homeForm').onsubmit = e => { e.preventDefault(); const v = $('#homeSearch').value.trim(); if (v) { $('#homeSearch').value = ''; send('go:' + v); } };
$('#saveSite').onclick = () => {
  if (!activeUrl.startsWith('http')) return;
  if (!cfg.marks.some(m => m.url === activeUrl)) { cfg.marks.push({title: activeTitle || host(activeUrl), url: activeUrl}); saveCfg(); renderBookmarks(); }
};
$('#settingsBtn').onclick = () => {
  const open = $('#settingsPanel').hidden;
  $('#settingsPanel').hidden = !open;
  document.body.classList.toggle('settings-open', open);
  send(open ? 'overlay:1' : 'overlay:0');
};
$('#closeSettings').onclick = () => { $('#settingsPanel').hidden = true; document.body.classList.remove('settings-open'); send('overlay:0'); };
$('#uiStyle').onchange = e => { cfg.style = e.target.value; applyTheme(); saveCfg(); };
$('#glassOp').oninput = e => { cfg.glassOp = Number(e.target.value); cfg.style = 'liquid'; applyTheme(); };
$('#glassOp').onchange = saveCfg;
$('#glassRad').oninput = e => { cfg.rad = Number(e.target.value); applyTheme(); };
$('#glassRad').onchange = saveCfg;
applyTheme(); renderBookmarks(); renderThemeGrid(); send('ready');
</script>
</body>
</html>
"####)
        .with_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(sz.width, sz.height).into(),
        })
        .with_ipc_handler(move |req| {
            let _ = proxy.send_event(UserEvent::Ipc(req.body().to_string()));
        });
    let shell = build_child(shell, &window)?;

    let mut tabs = vec![Tab { id: 1, title: "Yeni sekme".into(), url: String::new(), view: None }];
    let mut active_id: u32 = 1;
    let mut next_id: u32 = 2;
    let mut overlay = false;

    let sync_ui = |shell: &WebView, tabs: &[Tab], active_id: u32| {
        let items: Vec<serde_json::Value> = tabs
            .iter()
            .map(|t| serde_json::json!({ "id": t.id, "title": t.title, "url": t.url }))
            .collect();
        let js = format!(
            "window.__updateTabs && window.__updateTabs({}, {});",
            serde_json::to_string(&items).unwrap_or_else(|_| "[]".into()),
            active_id
        );
        let _ = shell.evaluate_script(&js);
    };

    let layout = |window: &tao::window::Window, shell: &WebView, tabs: &[Tab], active_id: u32, overlay: bool| {
        let s = window.inner_size().to_logical::<f64>(window.scale_factor());
        let top = 118.0;
        let _ = shell.set_bounds(Rect {
            position: LogicalPosition::new(0.0, 0.0).into(),
            size: LogicalSize::new(s.width, s.height).into(),
        });
        for t in tabs {
            if let Some(v) = &t.view {
                let show = !overlay && t.id == active_id && !t.url.is_empty();
                let _ = v.set_visible(show);
                if show {
                    let _ = v.set_bounds(Rect {
                        position: LogicalPosition::new(0.0, top).into(),
                        size: LogicalSize::new(s.width, (s.height - top).max(1.0)).into(),
                    });
                }
            }
        }
    };

    event_loop.run(move |event, _, control_flow| {
        *control_flow = ControlFlow::Wait;
        match event {
            Event::WindowEvent { event: WindowEvent::CloseRequested, .. } => {
                *control_flow = ControlFlow::Exit;
            }
            Event::WindowEvent { event: WindowEvent::Resized(_), .. } => {
                layout(&window, &shell, &tabs, active_id, overlay);
            }
            Event::UserEvent(UserEvent::Ipc(msg)) => {
                if msg == "ready" {
                    if let Ok(saved) = std::fs::read_to_string(prefs_path()) {
                        let js = format!(
                            "window.__loadPrefs && window.__loadPrefs({});",
                            serde_json::to_string(&saved).unwrap_or_else(|_| "\"{}\"".into())
                        );
                        let _ = shell.evaluate_script(&js);
                    }
                    sync_ui(&shell, &tabs, active_id);
                } else if let Some(raw) = msg.strip_prefix("prefs:") {
                    let _ = std::fs::write(prefs_path(), raw);
                } else if let Some(flag) = msg.strip_prefix("overlay:") {
                    overlay = flag == "1";
                    layout(&window, &shell, &tabs, active_id, overlay);
                } else if msg == "new" {
                    let id = next_id;
                    next_id += 1;
                    tabs.push(Tab { id, title: "Yeni sekme".into(), url: String::new(), view: None });
                    active_id = id;
                    sync_ui(&shell, &tabs, active_id);
                    layout(&window, &shell, &tabs, active_id, overlay);
                } else if let Some(id_str) = msg.strip_prefix("select:") {
                    if let Ok(id) = id_str.parse::<u32>() {
                        if tabs.iter().any(|t| t.id == id) {
                            active_id = id;
                            sync_ui(&shell, &tabs, active_id);
                            layout(&window, &shell, &tabs, active_id, overlay);
                        }
                    }
                } else if let Some(id_str) = msg.strip_prefix("close:") {
                    if let Ok(id) = id_str.parse::<u32>() {
                        if tabs.len() > 1 {
                            tabs.retain(|t| t.id != id);
                            if active_id == id {
                                active_id = tabs[0].id;
                            }
                            sync_ui(&shell, &tabs, active_id);
                            layout(&window, &shell, &tabs, active_id, overlay);
                        }
                    }
                } else if msg == "home" {
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                        t.url.clear();
                        t.title = "Yeni sekme".into();
                        t.view = None;
                    }
                    sync_ui(&shell, &tabs, active_id);
                    layout(&window, &shell, &tabs, active_id, overlay);
                } else if msg == "back" || msg == "forward" || msg == "reload" {
                    if let Some(t) = tabs.iter().find(|t| t.id == active_id) {
                        if let Some(v) = &t.view {
                            let js = match msg.as_str() {
                                "back" => "history.back()",
                                "forward" => "history.forward()",
                                _ => "location.reload()",
                            };
                            let _ = v.evaluate_script(js);
                        }
                    }
                } else if let Some(raw) = msg.strip_prefix("go:") {
                    let target = resolve_input(raw);
                    let host_title = Url::parse(&target)
                        .ok()
                        .and_then(|u| u.host_str().map(str::to_string))
                        .unwrap_or_else(|| target.clone());
                    let s = window.inner_size().to_logical::<f64>(window.scale_factor());
                    if let Some(t) = tabs.iter_mut().find(|t| t.id == active_id) {
                        t.url = target.clone();
                        t.title = host_title;
                        if let Some(v) = &t.view {
                            let _ = v.load_url(&target);
                        } else if let Ok(v) = build_child(
                            WebViewBuilder::new()
                                .with_url(&target)
                                .with_bounds(Rect {
                                    position: LogicalPosition::new(0.0, 118.0).into(),
                                    size: LogicalSize::new(s.width, (s.height - 118.0).max(1.0)).into(),
                                }),
                            &window,
                        )
                        {
                            t.view = Some(v);
                        }
                    }
                    sync_ui(&shell, &tabs, active_id);
                    layout(&window, &shell, &tabs, active_id, overlay);
                }
            }
            _ => {}
        }
    });
}
