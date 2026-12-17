//! Pure-Rust No-Code Visual Website Editor ("Düzenle (Beta)") for NEGATIVE Browser.
//!
//! All edits are strictly local to the user's own browser session and optionally
//! saved per-site in the user's own local storage (never modifies remote servers).
//! Supports visual text/image/style editing, deleting/duplicating/reordering elements,
//! ready-made UI blocks, and WordPress.org plugin search/install + Gutenberg blocks.

#[cfg(target_os = "windows")]
use std::os::windows::process::CommandExt;
#[cfg(target_os = "windows")]
use std::path::{Path, PathBuf};
#[cfg(target_os = "windows")]
use std::process::Command;
#[cfg(target_os = "windows")]
use windows::Win32::Foundation::HWND;

#[cfg(target_os = "windows")]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

fn json_escape(s: &str) -> String {
    let mut out = String::with_capacity(s.len() + 2);
    out.push('"');
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

pub fn build_inject_payload(css: &str, js: &str) -> String {
    format!("{{\"css\":{},\"js\":{}}}", json_escape(css), json_escape(js))
}

#[cfg(target_os = "windows")]
fn percent_encode(input: &str) -> String {
    let mut out = String::new();
    for b in input.bytes() {
        if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
            out.push(b as char);
        } else if b == b' ' {
            out.push_str("%20");
        } else {
            out.push_str(&format!("%{:02X}", b));
        }
    }
    out
}

#[cfg(target_os = "windows")]
pub fn spawn_wp_search(hwnd: HWND, query: String) {
    let hwnd_raw = hwnd.0 as isize;
    std::thread::spawn(move || {
        let q = if query.is_empty() { "block" } else { query.as_str() };
        let url = format!(
            "https://api.wordpress.org/plugins/info/1.2/?action=query_plugins&request[search]={}&request[per_page]=8",
            percent_encode(q)
        );
        let out = Command::new("curl.exe")
            .args(["-fsSL", "--max-time", "12", &url])
            .creation_flags(CREATE_NO_WINDOW)
            .output();
        let body = match out {
            Ok(o) if o.status.success() => String::from_utf8_lossy(&o.stdout).into_owned(),
            _ => "{\"plugins\":[]}".to_owned(),
        };
        crate::post(HWND(hwnd_raw as *mut _), crate::Event::WpSearchResult(body));
    });
}

#[cfg(target_os = "windows")]
fn collect_assets(dir: &Path, css: &mut String, js: &mut String, depth: u8) {
    if depth > 4 || (css.len() > 110_000 && js.len() > 110_000) {
        return;
    }
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
        if path.is_dir() {
            if matches!(name.as_str(), "admin" | "tests" | "test" | "node_modules" | "vendor" | "languages" | "includes") {
                continue;
            }
            collect_assets(&path, css, js, depth + 1);
        } else if path.is_file() {
            if name.contains("admin") || name.contains("editor") || name.contains("rtl") {
                continue;
            }
            if name.ends_with(".css") && css.len() < 110_000 {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    if content.len() <= 60_000 {
                        css.push('\n');
                        css.push_str(&content);
                    }
                }
            } else if name.ends_with(".js") && js.len() < 110_000 {
                if let Ok(content) = std::fs::read_to_string(&path) {
                    if content.len() <= 60_000 && !content.contains("wp.blocks") {
                        js.push('\n');
                        js.push_str(&content);
                    }
                }
            }
        }
    }
}

#[cfg(target_os = "windows")]
pub fn spawn_wp_install(hwnd: HWND, profile: PathBuf, slug: String, name: String, url: String) {
    let hwnd_raw = hwnd.0 as isize;
    std::thread::spawn(move || {
        if !url.starts_with("https://downloads.wordpress.org/plugin/") {
            return;
        }
        let safe_slug: String = slug.chars().filter(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == '_').collect();
        if safe_slug.is_empty() {
            return;
        }
        let root = profile.join("wp-plugins");
        let _ = std::fs::create_dir_all(&root);
        let zip_path = root.join(format!("{safe_slug}.zip"));
        let extract_dir = root.join(&safe_slug);
        let _ = std::fs::remove_dir_all(&extract_dir);
        let _ = std::fs::create_dir_all(&extract_dir);

        let dl = Command::new("curl.exe")
            .args(["-fsSL", "--max-time", "25", "-o", &zip_path.to_string_lossy(), &url])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        if !matches!(dl, Ok(s) if s.success()) {
            return;
        }
        let _ = Command::new("tar.exe")
            .args(["-xf", &zip_path.to_string_lossy(), "-C", &extract_dir.to_string_lossy()])
            .creation_flags(CREATE_NO_WINDOW)
            .status();
        let _ = std::fs::remove_file(&zip_path);

        let mut css = String::new();
        let mut js = String::new();
        collect_assets(&extract_dir, &mut css, &mut js, 0);
        crate::post(
            HWND(hwnd_raw as *mut _),
            crate::Event::WpPluginInstalled(name, css, js),
        );
    });
}

/// Tiny lightweight script executed on DOMContentLoaded to automatically reapply
/// ONLY the user's own previously saved local edits for the current site.
pub const AUTO_RESTORE_SCRIPT: &str = r#"(()=>{try{
const key='__neg_local_edits_v1::'+location.origin+location.pathname;
const raw=localStorage.getItem(key);
if(!raw)return;
const data=JSON.parse(raw);
if(data.css){let s=document.getElementById('__neg_local_css');if(!s){s=document.createElement('style');s.id='__neg_local_css';document.head.appendChild(s);}s.textContent=data.css;}
if(data.pageStyle){
 if(data.pageStyle.bg)document.body.style.backgroundColor=data.pageStyle.bg;
 if(data.pageStyle.color)document.body.style.color=data.pageStyle.color;
 if(data.pageStyle.font)document.body.style.fontFamily=data.pageStyle.font;
}
if(Array.isArray(data.patches)){
 for(const p of data.patches){
  const el=p.sel?document.querySelector(p.sel):null;
  if(!el)continue;
  if(p.deleted){el.style.display='none';continue;}
  if(typeof p.text==='string')el.textContent=p.text;
  if(typeof p.src==='string'&&el.tagName==='IMG')el.src=p.src;
  if(p.style)Object.assign(el.style,p.style);
 }
}
if(Array.isArray(data.inserted)){
 for(const item of data.inserted){
  const w=document.createElement('div');
  w.className='__neg_inserted';
  w.innerHTML=item.html;
  const node=w.firstElementChild;
  if(!node)continue;
  const anchor=item.anchor?document.querySelector(item.anchor):null;
  if(anchor&&anchor.parentNode)anchor.parentNode.insertBefore(node,anchor.nextSibling);
  else document.body.prepend(node);
 }
}
if(Array.isArray(data.wpPlugins)){
 for(const id of data.wpPlugins){
  if(id==='dark-mode'){
   let s=document.getElementById('__neg_wp_dark');
   if(!s){s=document.createElement('style');s.id='__neg_wp_dark';s.textContent='html{filter:invert(0.92) hue-rotate(180deg)!important;background:#111!important}img,video,picture,canvas,svg{filter:invert(1) hue-rotate(180deg)!important}';document.head.appendChild(s);}
  }
 }
}
if(data.customJs){try{new Function(data.customJs)();}catch{}}
}catch{}})();"#;

/// Full in-page visual editor runtime injected ONLY when the user activates
/// "Düzenle (Beta)" from the right-click context menu.
pub const PAGE_EDITOR_SCRIPT: &str = r#"(()=>{
if(window.__negEd){window.__negEd.enable();return;}
const STORE_KEY='__neg_local_edits_v1::'+location.origin+location.pathname;
let active=false,selected=null,hovered=null,dirty=true;
const undoStack=[];
const wpActive=new Set();
let customCss='',customJs='';
const pageStyle={bg:'',color:'',font:''};

const styleTag=document.createElement('style');
styleTag.id='__neg_ed_ui_css';
styleTag.textContent=`
.__neg_ed_hover{outline:2px dashed #60cdff!important;outline-offset:2px!important;cursor:pointer!important}
.__neg_ed_sel{outline:2.5px solid #ff5f7e!important;outline-offset:2px!important;box-shadow:0 0 0 4px rgba(255,95,126,.22)!important}
.__neg_ed_drop_top{box-shadow:0 -4px 0 0 #38bdf8!important}
.__neg_ed_drop_bot{box-shadow:0 4px 0 0 #38bdf8!important}
.__neg_wp_toc{position:fixed;left:16px;bottom:16px;z-index:2147483640;max-width:250px;max-height:260px;overflow:auto;padding:12px 14px;border-radius:14px;background:rgba(18,18,26,.92);color:#f3f4f8;border:1px solid rgba(255,255,255,.16);backdrop-filter:blur(14px);font:12.5px/1.45 "Segoe UI",sans-serif;box-shadow:0 12px 32px rgba(0,0,0,.38)}
.__neg_wp_toc strong{display:block;margin-bottom:6px;font-size:12px;letter-spacing:.04em;opacity:.85}
.__neg_wp_toc a{display:block;color:#93c5fd;text-decoration:none;padding:3px 0;white-space:nowrap;overflow:hidden;text-overflow:ellipsis}
.__neg_wp_toc a:hover{text-decoration:underline}
.__neg_wp_top{position:fixed;right:18px;bottom:18px;z-index:2147483640;width:42px;height:42px;border-radius:50%;border:1px solid rgba(255,255,255,.22);background:rgba(20,20,30,.9);color:#fff;font-size:18px;cursor:pointer;box-shadow:0 8px 24px rgba(0,0,0,.35)}
.__neg_wp_prog{position:fixed;top:0;left:0;height:3.5px;width:0;z-index:2147483645;background:linear-gradient(90deg,#60cdff,#ff5f7e);transition:width .1s}
.__neg_wp_bar{position:sticky;top:0;z-index:2147483639;padding:10px 16px;text-align:center;background:linear-gradient(90deg,#1d4ed8,#7c3aed);color:#fff;font:600 13px "Segoe UI",sans-serif}
`;
document.head.appendChild(styleTag);

function cssPath(el){
 if(!el||el.nodeType!==1)return '';
 if(el.id&&!/^__neg/.test(el.id))return '#'+CSS.escape(el.id);
 const parts=[];let cur=el;
 while(cur&&cur.nodeType===1&&cur!==document.body&&parts.length<5){
  let s=cur.tagName.toLowerCase();
  if(cur.parentElement){
   const sibs=[...cur.parentElement.children].filter(c=>c.tagName===cur.tagName);
   if(sibs.length>1)s+=':nth-of-type('+(sibs.indexOf(cur)+1)+')';
  }
  parts.unshift(s);cur=cur.parentElement;
 }
 return parts.join(' > ');
}

function rgbToHex(rgb){
 const m=(rgb||'').match(/rgba?\((\d+),\s*(\d+),\s*(\d+)/);
 if(!m)return '#ffffff';
 return '#'+[m[1],m[2],m[3]].map(v=>Number(v).toString(16).padStart(2,'0')).join('');
}

function selectEl(el){
 if(selected&&selected!==el){selected.classList.remove('__neg_ed_sel');selected.removeAttribute('contenteditable');}
 selected=el;
 if(selected){selected.classList.add('__neg_ed_sel');}
 dirty=true;
}

function pushUndo(el,action,prev){
 undoStack.push({el,action,prev});
 if(undoStack.length>40)undoStack.shift();
}

function onMove(e){
 if(!active)return;
 const t=e.target;
 if(!t||t===document.body||t===document.documentElement||t.closest('.__neg_wp_toc,.__neg_wp_top,.__neg_wp_prog'))return;
 if(hovered&&hovered!==t)hovered.classList.remove('__neg_ed_hover');
 hovered=t;
 if(hovered!==selected)hovered.classList.add('__neg_ed_hover');
}
function onClick(e){
 if(!active)return;
 const t=e.target;
 if(!t||t===document.body||t===document.documentElement||t.closest('.__neg_wp_toc,.__neg_wp_top,.__neg_wp_prog'))return;
 e.preventDefault();e.stopPropagation();
 if(hovered)hovered.classList.remove('__neg_ed_hover');
 selectEl(t);
}
function onDblClick(e){
 if(!active||!selected)return;
 e.preventDefault();e.stopPropagation();
 selected.setAttribute('contenteditable','true');
 selected.focus();
}
let dropTarget=null,dropAfter=true;
function clearDrop(){
 if(dropTarget){dropTarget.classList.remove('__neg_ed_drop_top','__neg_ed_drop_bot');dropTarget=null;}
}
function onDragOver(e){
 if(!active)return;
 e.preventDefault();
 if(e.dataTransfer)e.dataTransfer.dropEffect='copy';
 const t=e.target;
 if(!t||t===document.documentElement||t.closest('.__neg_wp_toc,.__neg_wp_top,.__neg_wp_prog'))return;
 clearDrop();
 dropTarget=t===document.body?document.body.firstElementChild||document.body:t;
 const r=dropTarget.getBoundingClientRect();
 dropAfter=(e.clientY>r.top+r.height*0.5);
 dropTarget.classList.add(dropAfter?'__neg_ed_drop_bot':'__neg_ed_drop_top');
}
function onDragLeave(e){
 if(!active)return;
 if(e.target===dropTarget)clearDrop();
}
function onDrop(e){
 if(!active)return;
 const raw=(e.dataTransfer&&e.dataTransfer.getData('text/plain'))||'';
 if(!raw.startsWith('__NEG_BLOCK__:')){clearDrop();return;}
 e.preventDefault();e.stopPropagation();
 const kind=raw.slice('__NEG_BLOCK__:'.length);
 const node=makeBlock(kind);
 const target=dropTarget||selected;
 const after=dropAfter;
 clearDrop();
 if(target&&target!==document.body&&target.parentNode){
  target.parentNode.insertBefore(node,after?target.nextSibling:target);
 }else{
  document.body.prepend(node);
 }
 pushUndo(node,'insert',null);
 selectEl(node);
 node.scrollIntoView({behavior:'smooth',block:'center'});
}

function readState(){
 const s=selected;
 const cs=s?getComputedStyle(s):null;
 return {
  active,
  url:location.href,
  host:location.hostname||location.href,
  hasSelection:!!s,
  path:s?cssPath(s):'',
  tag:s?s.tagName.toLowerCase():'',
  text:s?(s.tagName==='IMG'?(s.alt||''):(s.innerText||'').slice(0,800)):'',
  src:s&&s.tagName==='IMG'?(s.src||''):'',
  color:cs?rgbToHex(cs.color):'#ffffff',
  bg:cs?rgbToHex(cs.backgroundColor):'#000000',
  fontSize:cs?Math.round(parseFloat(cs.fontSize)||16):16,
  fontWeight:cs?(cs.fontWeight||'400'):'400',
  radius:cs?Math.round(parseFloat(cs.borderRadius)||0):0,
  padding:cs?Math.round(parseFloat(cs.paddingTop)||0):0,
  opacity:cs?Math.round((parseFloat(cs.opacity)||1)*100):100,
  align:cs?(cs.textAlign||'left'):'left',
  undoCount:undoStack.length,
  wpPlugins:[...wpActive],
  pageBg:pageStyle.bg||rgbToHex(getComputedStyle(document.body).backgroundColor),
  pageColor:pageStyle.color||rgbToHex(getComputedStyle(document.body).color)
 };
}

function makeBlock(kind){
 const wrap=document.createElement('div');
 const blocks={
  heading:'<h2 data-neg-block="1" style="margin:18px 0 10px;font-size:30px;font-weight:750;letter-spacing:-0.02em;color:inherit">Yeni Başlık</h2>',
  text:'<p data-neg-block="1" style="margin:10px 0;font-size:15px;line-height:1.6;color:inherit">Buraya kendi metninizi yazın. Çift tıklayarak doğrudan düzenleyebilirsiniz.</p>',
  button:'<button data-neg-block="1" type="button" style="display:inline-flex;align-items:center;gap:8px;padding:11px 22px;margin:10px 0;border:0;border-radius:999px;background:#3b82f6;color:#fff;font:600 14px Segoe UI,sans-serif;cursor:pointer">Özel Düğme</button>',
  image:'<img data-neg-block="1" src="data:image/svg+xml,%3Csvg xmlns=\'http://www.w3.org/2000/svg\' width=\'640\' height=\'300\'%3E%3Cdefs%3E%3ClinearGradient id=\'g\' x1=\'0\' y1=\'0\' x2=\'1\' y2=\'1\'%3E%3Cstop stop-color=\'%231d4ed8\'/%3E%3Cstop offset=\'1\' stop-color=\'%239333ea\'/%3E%3C/linearGradient%3E%3C/defs%3E%3Crect width=\'640\' height=\'300\' rx=\'18\' fill=\'url(%23g)\'/%3E%3Ctext x=\'50%25\' y=\'52%25\' fill=\'white\' font-family=\'Segoe UI,sans-serif\' font-size=\'24\' text-anchor=\'middle\'%3EG%C3%B6rsel URL veya Dosya Se%C3%A7in%3C/text%3E%3C/svg%3E" alt="Özel görsel" style="display:block;max-width:100%;height:auto;border-radius:16px;margin:14px 0">',
  card:'<section data-neg-block="1" style="margin:16px 0;padding:20px 22px;border-radius:18px;background:rgba(255,255,255,.08);border:1px solid rgba(128,128,128,.3);backdrop-filter:blur(16px)"><h3 style="margin:0 0 8px;font-size:19px">Özel Cam Kart</h3><p style="margin:0;opacity:.85;line-height:1.55">Kod yazmadan eklenen kişisel içerik kartı.</p></section>',
  banner:'<div data-neg-block="1" style="margin:14px 0;padding:14px 18px;border-radius:14px;background:linear-gradient(110deg,#2563eb,#7c3aed);color:#fff;font:600 14px Segoe UI,sans-serif">✦ Özel Duyuru Bandı — Çift tıklayıp düzenleyin</div>',
  divider:'<hr data-neg-block="1" style="margin:20px 0;border:0;border-top:1px solid rgba(128,128,128,.35)">',
  list:'<ul data-neg-block="1" style="margin:12px 0;padding-left:22px;line-height:1.7"><li>Birinci madde</li><li>İkinci madde</li><li>Üçüncü madde</li></ul>',
  'wp-cover':'<div data-neg-block="1" class="wp-block-cover" style="margin:18px 0;padding:42px 28px;border-radius:20px;background:linear-gradient(135deg,#0f172a,#312e81,#1d4ed8);color:#fff;text-align:center"><h2 style="margin:0 0 10px;font-size:32px;font-weight:750">WordPress Kapak Bloğu</h2><p style="margin:0 0 18px;opacity:.88">Gutenberg Cover tarzı görsel kahraman alanı</p><span style="display:inline-block;padding:10px 20px;border-radius:999px;background:#fff;color:#0f172a;font-weight:650">Keşfet</span></div>',
  'wp-columns':'<div data-neg-block="1" class="wp-block-columns" style="display:grid;grid-template-columns:1fr 1fr;gap:14px;margin:16px 0"><div class="wp-block-column" style="padding:16px;border-radius:14px;border:1px solid rgba(128,128,128,.3)"><strong>1. Sütun</strong><p style="margin:6px 0 0;opacity:.82">Sol sütun içeriği</p></div><div class="wp-block-column" style="padding:16px;border-radius:14px;border:1px solid rgba(128,128,128,.3)"><strong>2. Sütun</strong><p style="margin:6px 0 0;opacity:.82">Sağ sütun içeriği</p></div></div>',
  'wp-quote':'<blockquote data-neg-block="1" class="wp-block-quote" style="margin:16px 0;padding:14px 18px;border-left:4px solid #60cdff;background:rgba(96,205,255,.08);border-radius:0 12px 12px 0;font-style:italic">“WordPress alıntı bloğu — metni düzenlemek için tıklayın.”</blockquote>',
  'wp-accordion':'<details data-neg-block="1" class="wp-block-details" open style="margin:14px 0;padding:14px 16px;border-radius:14px;border:1px solid rgba(128,128,128,.3)"><summary style="font-weight:650;cursor:pointer">Sık Sorulan Soru (Akordeon)</summary><p style="margin:8px 0 0;opacity:.85">Açılır kapanır WordPress blok içeriği.</p></details>',
  'wp-form':'<div data-neg-block="1" class="wp-block-form" style="margin:16px 0;padding:18px;border-radius:16px;border:1px solid rgba(128,128,128,.3);display:grid;gap:10px;max-width:460px"><strong>Hızlı Not / İletişim Formu (WP)</strong><input placeholder="Başlık veya adınız" style="padding:9px 12px;border-radius:10px;border:1px solid rgba(128,128,128,.35);background:transparent;color:inherit"><textarea rows="3" placeholder="Mesajınız..." style="padding:9px 12px;border-radius:10px;border:1px solid rgba(128,128,128,.35);background:transparent;color:inherit"></textarea><button type="button" style="justify-self:start;padding:9px 18px;border:0;border-radius:10px;background:#2563eb;color:#fff;font-weight:600">Gönder</button></div>'
 };
 wrap.innerHTML=blocks[kind]||blocks.text;
 return wrap.firstElementChild;
}

function toggleWpPlugin(id){
 if(wpActive.has(id)){
  wpActive.delete(id);
  document.querySelectorAll('[data-neg-wp="'+id+'"]').forEach(n=>n.remove());
 }else{
  wpActive.add(id);
  if(id==='toc'){
   const box=document.createElement('aside');
   box.className='__neg_wp_toc';box.dataset.negWp='toc';
   box.innerHTML='<strong>İçindekiler (WP TOC)</strong>';
   const hs=[...document.querySelectorAll('h1,h2,h3')].slice(0,18);
   if(!hs.length){const s=document.createElement('div');s.textContent='Sayfada başlık bulunamadı.';box.appendChild(s);}
   hs.forEach((h,i)=>{if(!h.id)h.id='neg-h-'+i;const a=document.createElement('a');a.href='#'+h.id;a.textContent=(h.textContent||'').trim()||('Başlık '+(i+1));box.appendChild(a);});
   document.body.appendChild(box);
  }else if(id==='scroll-top'){
   const b=document.createElement('button');
   b.className='__neg_wp_top';b.dataset.negWp='scroll-top';b.textContent='↑';b.title='Yukarı çık';
   b.onclick=()=>window.scrollTo({top:0,behavior:'smooth'});
   document.body.appendChild(b);
  }else if(id==='reading-bar'){
   const bar=document.createElement('div');bar.className='__neg_wp_prog';bar.dataset.negWp='reading-bar';
   document.body.appendChild(bar);
   const upd=()=>{const h=document.documentElement.scrollHeight-innerHeight;bar.style.width=(h>0?Math.min(100,(scrollY/h)*100):0)+'%';};
   window.addEventListener('scroll',upd,{passive:true});upd();
  }else if(id==='dark-mode'){
   const s=document.createElement('style');s.dataset.negWp='dark-mode';
   s.textContent='html{filter:invert(0.92) hue-rotate(180deg)!important;background:#111!important}img,video,picture,canvas,svg{filter:invert(1) hue-rotate(180deg)!important}';
   document.head.appendChild(s);
  }else if(id==='announce-bar'){
   const bar=document.createElement('div');bar.className='__neg_wp_bar';bar.dataset.negWp='announce-bar';
   bar.textContent='✦ NEGATIVE Özel Site Modu — Bu üst bant yalnızca senin tarayıcında görünür';
   document.body.prepend(bar);
  }
 }
 dirty=true;
}

function saveLocal(){
 const patches=[];
 document.querySelectorAll('[data-neg-edited="1"]').forEach(el=>{
  const sel=cssPath(el);if(!sel)return;
  const p={sel,style:{}};
  if(el.dataset.negDeleted==='1'){p.deleted=true;patches.push(p);return;}
  if(el.dataset.negTextEdited==='1')p.text=el.textContent;
  if(el.tagName==='IMG'&&el.dataset.negSrcEdited==='1')p.src=el.src;
  for(const k of ['color','backgroundColor','fontSize','fontWeight','borderRadius','padding','opacity','textAlign','width','display']){
   if(el.style[k])p.style[k]=el.style[k];
  }
  patches.push(p);
 });
 const inserted=[];
 document.querySelectorAll('[data-neg-block="1"]').forEach(el=>{
  const clone=el.cloneNode(true);
  clone.classList.remove('__neg_ed_sel','__neg_ed_hover');
  clone.removeAttribute('contenteditable');
  inserted.push({html:clone.outerHTML,anchor:el.previousElementSibling?cssPath(el.previousElementSibling):''});
 });
 try{
  localStorage.setItem(STORE_KEY,JSON.stringify({pageStyle,patches,inserted,wpPlugins:[...wpActive],css:customCss,customJs}));
  return true;
 }catch{return false;}
}

window.__negEd={
 enable(){
  if(active)return;active=true;dirty=true;
  document.addEventListener('mouseover',onMove,true);
  document.addEventListener('click',onClick,true);
  document.addEventListener('dblclick',onDblClick,true);
  document.addEventListener('dragover',onDragOver,true);
  document.addEventListener('dragleave',onDragLeave,true);
  document.addEventListener('drop',onDrop,true);
 },
 disable(){
  active=false;
  document.removeEventListener('mouseover',onMove,true);
  document.removeEventListener('click',onClick,true);
  document.removeEventListener('dblclick',onDblClick,true);
  document.removeEventListener('dragover',onDragOver,true);
  document.removeEventListener('dragleave',onDragLeave,true);
  document.removeEventListener('drop',onDrop,true);
  clearDrop();
  if(hovered)hovered.classList.remove('__neg_ed_hover');
  if(selected){selected.classList.remove('__neg_ed_sel');selected.removeAttribute('contenteditable');}
  hovered=null;selected=null;dirty=true;
 },
 poll(){
  if(!dirty)return null;
  dirty=false;
  return readState();
 },
 forceState(){dirty=false;return readState();},
 exec(cmd,arg){
  if(cmd==='set-text'&&selected){
   pushUndo(selected,'text',selected.innerText);
   selected.innerText=String(arg||'');
   selected.dataset.negEdited='1';selected.dataset.negTextEdited='1';dirty=true;
  }else if(cmd==='set-src'&&selected){
   const url=String(arg||'').trim();
   if(selected.tagName==='IMG'){
    pushUndo(selected,'src',selected.src);
    selected.src=url;selected.dataset.negEdited='1';selected.dataset.negSrcEdited='1';
   }else{
    pushUndo(selected,'bgimg',selected.style.backgroundImage);
    selected.style.backgroundImage='url("'+url.replace(/"/g,'\\"')+'")';
    selected.style.backgroundSize='cover';selected.style.backgroundPosition='center';
    selected.dataset.negEdited='1';
   }
   dirty=true;
  }else if(cmd==='style'&&selected&&arg&&typeof arg==='object'){
   const prev={};
   for(const [k,v] of Object.entries(arg)){prev[k]=selected.style[k];selected.style[k]=v;}
   pushUndo(selected,'style',prev);
   selected.dataset.negEdited='1';dirty=true;
  }else if(cmd==='delete'&&selected){
   pushUndo(selected,'delete',selected.style.display);
   selected.style.display='none';selected.dataset.negEdited='1';selected.dataset.negDeleted='1';
   selectEl(null);
  }else if(cmd==='duplicate'&&selected&&selected.parentNode){
   const c=selected.cloneNode(true);
   c.classList.remove('__neg_ed_sel','__neg_ed_hover');
   c.dataset.negBlock='1';
   selected.parentNode.insertBefore(c,selected.nextSibling);
   pushUndo(c,'insert',null);
   selectEl(c);
  }else if(cmd==='move-up'&&selected&&selected.previousElementSibling){
   selected.parentNode.insertBefore(selected,selected.previousElementSibling);dirty=true;
  }else if(cmd==='move-down'&&selected&&selected.nextElementSibling){
   selected.parentNode.insertBefore(selected.nextElementSibling,selected);dirty=true;
  }else if(cmd==='insert'){
   const node=makeBlock(String(arg||'text'));
   if(selected&&selected.parentNode)selected.parentNode.insertBefore(node,selected.nextSibling);
   else document.body.prepend(node);
   pushUndo(node,'insert',null);
   selectEl(node);
   node.scrollIntoView({behavior:'smooth',block:'center'});
  }else if(cmd==='undo'&&undoStack.length){
   const u=undoStack.pop();
   if(u.action==='text')u.el.innerText=u.prev;
   else if(u.action==='src')u.el.src=u.prev;
   else if(u.action==='bgimg')u.el.style.backgroundImage=u.prev;
   else if(u.action==='style')Object.assign(u.el.style,u.prev);
   else if(u.action==='delete'){u.el.style.display=u.prev||'';delete u.el.dataset.negDeleted;selectEl(u.el);}
   else if(u.action==='insert'){u.el.remove();if(selected===u.el)selectEl(null);}
   dirty=true;
  }else if(cmd==='page-style'&&arg){
   if(arg.bg!==undefined){pageStyle.bg=arg.bg;document.body.style.backgroundColor=arg.bg;}
   if(arg.color!==undefined){pageStyle.color=arg.color;document.body.style.color=arg.color;}
   if(arg.font!==undefined){pageStyle.font=arg.font;document.body.style.fontFamily=arg.font;}
   dirty=true;
  }else if(cmd==='wp-toggle'){
   toggleWpPlugin(String(arg||''));
  }else if(cmd==='inject-plugin'&&arg){
   if(arg.css){
    customCss+='\n'+arg.css;
    let s=document.getElementById('__neg_local_css');
    if(!s){s=document.createElement('style');s.id='__neg_local_css';document.head.appendChild(s);}
    s.textContent=customCss;
   }
   if(arg.js){
    customJs+='\n'+arg.js;
    try{new Function(arg.js)();}catch{}
   }
   dirty=true;
  }else if(cmd==='save'){
   return {saved:saveLocal()};
  }else if(cmd==='reset'){
   localStorage.removeItem(STORE_KEY);
   location.reload();
  }
  return readState();
 }
};
window.__negEd.enable();
})();"#;

/// Returns the Rust-generated shell HTML/CSS/JS for the Left (240px) and Right (260px)
/// visual editor side panels that sit alongside the shrunken webpage.
pub fn shell_bootstrap() -> &'static str {
    r#"<style>
#negEdLeft,#negEdRight{position:fixed;top:130px;bottom:0;z-index:6;background:var(--chrome,#18181f);color:var(--ink,#f3eef5);border-color:var(--border,#3b3748);display:none;flex-direction:column;overflow:hidden;font-size:12.5px}
body.no-bookmarks #negEdLeft,body.no-bookmarks #negEdRight{top:96px}
body.focus #negEdLeft,body.focus #negEdRight{top:44px}
body.editor-open #negEdLeft,body.editor-open #negEdRight{display:flex}
body.editor-open main{display:none!important}
#negEdLeft{left:0;width:240px;border-right:1px solid var(--border,#3b3748)}
#negEdRight{right:0;width:260px;border-left:1px solid var(--border,#3b3748)}
:root[data-edition] body[data-style=liquid] #negEdLeft,
:root[data-edition] body[data-style=liquid] #negEdRight{background:color-mix(in srgb,var(--glass-tint) calc(var(--glass-op) + 18%),rgba(14,14,20,.65))!important;backdrop-filter:blur(22px)}
.ed-head{display:flex;align-items:center;justify-content:space-between;gap:6px;padding:10px 12px;border-bottom:1px solid var(--border)}
.ed-head strong{font-size:12.5px;display:flex;align-items:center;gap:6px}
.ed-badge{font-size:10px;padding:2px 6px;border-radius:999px;background:color-mix(in srgb,var(--accent) 22%,transparent);color:var(--accent);font-weight:700}
.ed-local-note{padding:7px 12px;font-size:11px;color:var(--muted);background:color-mix(in srgb,var(--accent) 8%,transparent);border-bottom:1px solid var(--border);line-height:1.35}
.ed-tabs{display:grid;grid-template-columns:repeat(3,1fr);gap:4px;padding:8px 10px;border-bottom:1px solid var(--border)}
.ed-tabs button{padding:6px 4px;font-size:11.5px;border-radius:8px;border:1px solid transparent;color:var(--muted)}
.ed-tabs button.on{background:var(--tab-active,var(--entry));border-color:var(--border);color:var(--ink);font-weight:600}
.ed-scroll{flex:1;overflow:auto;padding:10px 12px;display:grid;gap:10px;align-content:start}
.ed-sec-title{font-size:11px;text-transform:uppercase;letter-spacing:.08em;color:var(--muted);margin:2px 0}
.ed-grid{display:grid;grid-template-columns:1fr 1fr;gap:6px}
.ed-tile{display:flex;flex-direction:column;align-items:flex-start;gap:4px;padding:9px;border-radius:10px;border:1px solid var(--border);background:var(--entry);color:var(--ink);font-size:11.5px;text-align:left;cursor:grab}
.ed-tile:active{cursor:grabbing}
.ed-tile:hover{border-color:var(--accent);background:color-mix(in srgb,var(--accent) 14%,var(--entry))}
.ed-tile i{font-style:normal;font-size:15px;color:var(--accent)}
.ed-swatches{display:flex;flex-wrap:wrap;gap:5px;margin-top:2px}
.ed-sw{width:20px;height:20px;padding:0;border-radius:50%;border:1px solid rgba(255,255,255,.28);cursor:pointer;flex:none}
.ed-sw:hover{transform:scale(1.15);border-color:#fff}
.ed-row{display:grid;gap:5px}
.ed-row label{font-size:11.5px;color:var(--muted);display:flex;justify-content:space-between;align-items:center}
.ed-row input[type=text],.ed-row textarea,.ed-row select{width:100%;padding:7px 9px;border-radius:8px;border:1px solid var(--border);background:var(--entry);color:var(--ink);font:inherit}
.ed-row textarea{min-height:66px;resize:vertical}
.ed-colors{display:grid;grid-template-columns:1fr 1fr;gap:8px}
.ed-color-box{display:flex;align-items:center;gap:6px;padding:5px 8px;border-radius:8px;border:1px solid var(--border);background:var(--entry)}
.ed-color-box input[type=color]{width:22px;height:22px;border:0;padding:0;background:none;cursor:pointer}
.ed-actions{display:grid;grid-template-columns:1fr 1fr;gap:6px}
.ed-btn{padding:7px 10px;border-radius:8px;border:1px solid var(--border);background:var(--entry);color:var(--ink);font-size:11.5px;text-align:center}
.ed-btn:hover{border-color:var(--accent)}
.ed-btn.primary{background:var(--accent);color:var(--accent-text,#111);border-color:var(--accent);font-weight:650}
.ed-btn.danger{border-color:color-mix(in srgb,var(--danger,#ff7a7a) 55%,var(--border));color:var(--danger,#ff7a7a)}
.ed-foot{padding:9px 12px;border-top:1px solid var(--border);display:grid;grid-template-columns:1fr 1fr;gap:6px}
.ed-wp-row{display:flex;align-items:center;justify-content:space-between;gap:8px;padding:8px 10px;border-radius:10px;border:1px solid var(--border);background:var(--entry)}
.ed-wp-row span{font-size:11.5px;line-height:1.3}
.ed-wp-row input{accent-color:var(--accent);cursor:pointer}
</style>
<aside id="negEdLeft" aria-label="Sayfa düzenleyici">
  <div class="ed-head"><strong>Düzenle <span class="ed-badge">BETA</span></strong><button id="edCloseBtn" title="Düzenleyiciyi kapat">×</button></div>
  <div class="ed-local-note">Yalnızca sende görünür · Yerel özelleştirme (site sunucusunu değiştirmez)</div>
  <div class="ed-tabs">
    <button class="on" data-edtab="blocks">Elementler</button>
    <button data-edtab="wp">WordPress</button>
    <button data-edtab="page">Sayfa</button>
  </div>
  <div id="edLeftBody" class="ed-scroll"></div>
  <div class="ed-foot">
    <button id="edSaveBtn" class="ed-btn primary">Kaydet</button>
    <button id="edResetBtn" class="ed-btn danger">Sıfırla</button>
  </div>
</aside>
<aside id="negEdRight" aria-label="Öğe denetçisi">
  <div class="ed-head"><strong id="edSelTitle">Öğe Seçin</strong><button id="edUndoBtn" class="ed-btn" style="padding:4px 8px">Geri Al</button></div>
  <div id="edRightBody" class="ed-scroll"></div>
</aside>
<script>
(()=>{
let edTab='blocks',edState=null,edPollTimer=0,wpQuery='',wpLoading=false,wpResults=[],lastSelKey='__init__';
const SWATCHES=['#ffffff','#0f172a','#ef4444','#3b82f6','#8b5cf6','#10b981','#f59e0b','#ec4899','#06b6d4','transparent'];
function makeTile(id,ic,label){
 const b=document.createElement('button');b.className='ed-tile';b.draggable=true;
 b.innerHTML='<i>'+ic+'</i><span>'+label+'</span>';
 b.title='Sürükleyip sayfaya bırakın veya tıklayın';
 b.ondragstart=e=>{e.dataTransfer.setData('text/plain','__NEG_BLOCK__:'+id);e.dataTransfer.effectAllowed='copy';};
 b.onclick=()=>edCmd('insert',id);
 return b;
}
function makeSwatches(fn){
 const wrap=document.createElement('div');wrap.className='ed-swatches';
 for(const hex of SWATCHES){
  const s=document.createElement('button');s.type='button';s.className='ed-sw';
  if(hex==='transparent'){s.style.background='repeating-conic-gradient(#666 0% 25%, #ccc 0% 50%) 50%/8px 8px';s.title='Şeffaf';}
  else{s.style.background=hex;s.title=hex;}
  s.onclick=()=>fn(hex);
  wrap.append(s);
 }
 return wrap;
}
const leftBody=document.getElementById('edLeftBody');
const rightBody=document.getElementById('edRightBody');
const selTitle=document.getElementById('edSelTitle');

function edCmd(cmd,arg){
 chrome.webview.postMessage('editor-eval '+JSON.stringify({cmd,arg}));
}

function renderLeft(){
 leftBody.replaceChildren();
 if(edTab==='blocks'){
  const t1=document.createElement('div');t1.className='ed-sec-title';t1.textContent='Sürükle Bırak veya Tıkla Ekle';
  leftBody.append(t1);
  const grid=document.createElement('div');grid.className='ed-grid';
  const items=[
   ['heading','H','Başlık'],['text','¶','Paragraf'],['button','▢','Düğme'],['image','▣','Görsel'],
   ['card','◈','Cam Kart'],['banner','✦','Duyuru Bandı'],['list','☰','Liste'],['divider','—','Ayırıcı']
  ];
  for(const [id,ic,label] of items)grid.append(makeTile(id,ic,label));
  leftBody.append(grid);
 }else if(edTab==='wp'){
  const t0=document.createElement('div');t0.className='ed-sec-title';t0.textContent='WordPress.org Eklenti Mağazası';
  leftBody.append(t0);
  const sRow=document.createElement('div');sRow.style.cssText='display:flex;gap:5px';
  const sIn=document.createElement('input');sIn.type='text';sIn.placeholder='WP eklenti ara (örn. dark mode, toc)';
  sIn.style.cssText='flex:1;min-width:0;padding:6px 8px;border-radius:8px;border:1px solid var(--border);background:var(--entry);color:var(--ink);font:inherit';
  sIn.value=wpQuery;
  const sBtn=document.createElement('button');sBtn.className='ed-btn primary';sBtn.textContent='Ara';
  const doSearch=()=>{wpQuery=sIn.value.trim();wpLoading=true;renderLeft();chrome.webview.postMessage('wp-search '+wpQuery);};
  sBtn.onclick=doSearch;
  sIn.onkeydown=e=>{if(e.key==='Enter')doSearch();};
  sRow.append(sIn,sBtn);leftBody.append(sRow);

  if(wpLoading){
   const st=document.createElement('div');st.style.cssText='font-size:11px;color:var(--muted)';st.textContent='WordPress.org aranıyor...';
   leftBody.append(st);
  }else if(wpResults.length){
   for(const pl of wpResults){
    const card=document.createElement('div');card.style.cssText='padding:8px 9px;border-radius:10px;border:1px solid var(--border);background:var(--entry);display:grid;gap:4px';
    const nm=document.createElement('strong');nm.style.fontSize='11.5px';nm.textContent=(pl.name||pl.slug||'').replace(/<[^>]+>/g,'');
    const ds=document.createElement('div');ds.style.cssText='font-size:10.5px;color:var(--muted);line-height:1.3';ds.textContent=((pl.short_description||'').replace(/<[^>]+>/g,'')).slice(0,90);
    const ib=document.createElement('button');ib.className='ed-btn';ib.textContent='Ekle (Yerel · v'+(pl.version||'1')+')';
    ib.onclick=()=>{
     ib.textContent='İndiriliyor...';ib.disabled=true;
     chrome.webview.postMessage('wp-install '+pl.slug+'\t'+(nm.textContent||pl.slug)+'\t'+(pl.download_link||''));
    };
    card.append(nm,ds,ib);leftBody.append(card);
   }
  }

  const t1=document.createElement('div');t1.className='ed-sec-title';t1.textContent='WordPress Gutenberg Blokları (Sürükle)';
  leftBody.append(t1);
  const grid=document.createElement('div');grid.className='ed-grid';
  for(const [id,ic,label] of [['wp-cover','◫','Kapak Bloğu'],['wp-columns','▥','2 Sütun'],['wp-quote','❝','Alıntı'],['wp-accordion','▾','Akordeon'],['wp-form','✉','WP Form']]){
   grid.append(makeTile(id,ic,label));
  }
  leftBody.append(grid);

  const t2=document.createElement('div');t2.className='ed-sec-title';t2.textContent='WordPress Eklenti Widgetları';
  leftBody.append(t2);
  const activeWp=new Set(edState?.wpPlugins||[]);
  for(const [id,label] of [
   ['toc','İçindekiler Tablosu (WP TOC)'],
   ['scroll-top','Yukarı Çık Düğmesi'],
   ['reading-bar','Okuma İlerleme Çubuğu'],
   ['dark-mode','WP Karanlık Mod Zorla'],
   ['announce-bar','Üst Duyuru Çubuğu']
  ]){
   const row=document.createElement('label');row.className='ed-wp-row';
   const sp=document.createElement('span');sp.textContent=label;
   const cb=document.createElement('input');cb.type='checkbox';cb.checked=activeWp.has(id);
   cb.onchange=()=>edCmd('wp-toggle',id);
   row.append(sp,cb);leftBody.append(row);
  }

  const t3=document.createElement('div');t3.className='ed-sec-title';t3.textContent='Yerel WP Eklenti Paketi (.css / .js)';
  leftBody.append(t3);
  const fileIn=document.createElement('input');fileIn.type='file';fileIn.accept='.css,.js,.json';fileIn.style.display='none';
  fileIn.onchange=()=>{
   const f=fileIn.files?.[0];if(!f)return;
   const r=new FileReader();
   r.onload=()=>{
    const txt=String(r.result||'');
    if(f.name.endsWith('.css'))edCmd('inject-plugin',{css:txt});
    else if(f.name.endsWith('.js'))edCmd('inject-plugin',{js:txt});
    else{try{const j=JSON.parse(txt);edCmd('inject-plugin',{css:j.css||'',js:j.js||''});}catch{}}
   };
   r.readAsText(f);
  };
  const pickBtn=document.createElement('button');pickBtn.className='ed-btn';pickBtn.textContent='WP Eklenti Dosyası Yükle (.css/.js)';
  pickBtn.onclick=()=>fileIn.click();
  leftBody.append(fileIn,pickBtn);
 }else{
  const t1=document.createElement('div');t1.className='ed-sec-title';t1.textContent='Sayfa Genel Görünümü';
  leftBody.append(t1);
  const colors=document.createElement('div');colors.className='ed-colors';
  const mkCol=(lbl,val,fn)=>{
   const box=document.createElement('label');box.className='ed-color-box';
   const inp=document.createElement('input');inp.type='color';inp.value=val||'#141418';
   inp.oninput=()=>fn(inp.value);
   const sp=document.createElement('span');sp.textContent=lbl;
   box.append(inp,sp);return box;
  };
  colors.append(
   mkCol('Arka plan',edState?.pageBg||'#141418',v=>edCmd('page-style',{bg:v})),
   mkCol('Metin',edState?.pageColor||'#f3eef5',v=>edCmd('page-style',{color:v}))
  );
  leftBody.append(colors);
  const bgSwRow=document.createElement('div');bgSwRow.className='ed-row';
  const bgSwL=document.createElement('label');bgSwL.textContent='Hızlı sayfa arka plan rengi';
  bgSwRow.append(bgSwL,makeSwatches(v=>edCmd('page-style',{bg:v==='transparent'?'':v})));
  leftBody.append(bgSwRow);
  const txSwRow=document.createElement('div');txSwRow.className='ed-row';
  const txSwL=document.createElement('label');txSwL.textContent='Hızlı sayfa metin rengi';
  txSwRow.append(txSwL,makeSwatches(v=>edCmd('page-style',{color:v==='transparent'?'':v})));
  leftBody.append(txSwRow);
  const fontRow=document.createElement('div');fontRow.className='ed-row';
  const fl=document.createElement('label');fl.textContent='Yazı tipi';
  const fs=document.createElement('select');
  for(const [v,t] of [['','Varsayılan'],['"Segoe UI",sans-serif','Modern Sans'],['Georgia,serif','Serif'],['Consolas,monospace','Monospace']]){
   fs.add(new Option(t,v));
  }
  fs.onchange=()=>edCmd('page-style',{font:fs.value});
  fontRow.append(fl,fs);leftBody.append(fontRow);
 }
}

function renderRight(){
 rightBody.replaceChildren();
 if(!edState||!edState.hasSelection){
  selTitle.textContent='Öğe Seçin';
  const hint=document.createElement('div');hint.style.cssText='color:var(--muted);line-height:1.5;padding:8px 0';
  hint.textContent='Sayfada herhangi bir yazıya, resme, düğmeye veya kutuya tıklayarak kod yazmadan düzenleyin. Çift tıklayarak metni doğrudan yazabilirsiniz.';
  rightBody.append(hint);
  return;
 }
 selTitle.textContent='<'+edState.tag+'>';

 const txtRow=document.createElement('div');txtRow.className='ed-row';
 const tl=document.createElement('label');tl.textContent=edState.tag==='img'?'Görsel açıklaması':'Metin içeriği';
 const ta=document.createElement('textarea');ta.value=edState.text||'';
 ta.oninput=()=>edCmd('set-text',ta.value);
 txtRow.append(tl,ta);rightBody.append(txtRow);

 const imgRow=document.createElement('div');imgRow.className='ed-row';
 const il=document.createElement('label');il.textContent=edState.tag==='img'?'Görsel bağlantısı (URL)':'Arka plan görseli (URL)';
 const ii=document.createElement('input');ii.type='text';ii.value=edState.src||'';ii.placeholder='https://...';
 ii.onchange=()=>{if(ii.value.trim())edCmd('set-src',ii.value.trim());};
 const imgFile=document.createElement('input');imgFile.type='file';imgFile.accept='image/*';imgFile.style.display='none';
 imgFile.onchange=()=>{
  const f=imgFile.files?.[0];if(!f)return;
  const r=new FileReader();r.onload=()=>edCmd('set-src',String(r.result||''));r.readAsDataURL(f);
 };
 const imgPick=document.createElement('button');imgPick.className='ed-btn';imgPick.textContent='Bilgisayardan Resim Seç';
 imgPick.onclick=()=>imgFile.click();
 imgRow.append(il,ii,imgFile,imgPick);rightBody.append(imgRow);

 const cols=document.createElement('div');cols.className='ed-colors';
 const mkC=(lbl,val,prop)=>{
  const box=document.createElement('label');box.className='ed-color-box';
  const inp=document.createElement('input');inp.type='color';inp.value=val||'#ffffff';
  inp.oninput=()=>edCmd('style',{[prop]:inp.value});
  const sp=document.createElement('span');sp.textContent=lbl;
  box.append(inp,sp);return box;
 };
 cols.append(mkC('Metin',edState.color,'color'),mkC('Arka plan',edState.bg,'backgroundColor'));
 rightBody.append(cols);

 const cSwRow=document.createElement('div');cSwRow.className='ed-row';
 const cSwL=document.createElement('label');cSwL.textContent='Hızlı metin rengi';
 cSwRow.append(cSwL,makeSwatches(v=>{if(v!=='transparent')edCmd('style',{color:v});}));
 rightBody.append(cSwRow);

 const bSwRow=document.createElement('div');bSwRow.className='ed-row';
 const bSwL=document.createElement('label');bSwL.textContent='Hızlı arka plan rengi';
 bSwRow.append(bSwL,makeSwatches(v=>edCmd('style',{backgroundColor:v})));
 rightBody.append(bSwRow);

 const mkRange=(lbl,val,min,max,unit,prop)=>{
  const row=document.createElement('div');row.className='ed-row';
  const l=document.createElement('label');const out=document.createElement('span');out.textContent=val+unit;
  l.append(document.createTextNode(lbl),out);
  const inp=document.createElement('input');inp.type='range';inp.min=min;inp.max=max;inp.value=val;
  inp.oninput=()=>{out.textContent=inp.value+unit;edCmd('style',{[prop]:prop==='opacity'?String(Number(inp.value)/100):inp.value+unit});};
  row.append(l,inp);return row;
 };
 rightBody.append(
  mkRange('Yazı boyutu',edState.fontSize||16,10,96,'px','fontSize'),
  mkRange('Köşe yuvarlaklığı',edState.radius||0,0,48,'px','borderRadius'),
  mkRange('İç boşluk',edState.padding||0,0,64,'px','padding'),
  mkRange('Opaklık',edState.opacity??100,10,100,'%','opacity')
 );

 const alignRow=document.createElement('div');alignRow.className='ed-actions';alignRow.style.gridTemplateColumns='repeat(3,1fr)';
 for(const [v,l] of [['left','Sol'],['center','Orta'],['right','Sağ']]){
  const b=document.createElement('button');b.className='ed-btn';b.textContent=l;
  b.onclick=()=>edCmd('style',{textAlign:v});alignRow.append(b);
 }
 rightBody.append(alignRow);

 const acts=document.createElement('div');acts.className='ed-actions';
 const mkAct=(lbl,cmd,cls='')=>{const b=document.createElement('button');b.className='ed-btn '+cls;b.textContent=lbl;b.onclick=()=>edCmd(cmd);return b;};
 acts.append(
  mkAct('Çoğalt','duplicate'),
  mkAct('Sil','delete','danger'),
  mkAct('Yukarı Taşı','move-up'),
  mkAct('Aşağı Taşı','move-down')
 );
 rightBody.append(acts);
}

document.querySelectorAll('#negEdLeft .ed-tabs button').forEach(b=>{
 b.onclick=()=>{
  edTab=b.dataset.edtab;
  document.querySelectorAll('#negEdLeft .ed-tabs button').forEach(x=>x.classList.toggle('on',x===b));
  renderLeft();
 };
});
document.getElementById('edCloseBtn').onclick=()=>chrome.webview.postMessage('editor-close');
document.getElementById('edUndoBtn').onclick=()=>edCmd('undo');
document.getElementById('edSaveBtn').onclick=()=>edCmd('save');
document.getElementById('edResetBtn').onclick=()=>{if(confirm('Bu sayfadaki kişisel düzenlemeler sıfırlansın mı?'))edCmd('reset');};

window.NegativeVisualEditor={
 setOpen(open){
  document.body.classList.toggle('editor-open',!!open);
  clearInterval(edPollTimer);
  if(open){
   lastSelKey='__init__';
   renderLeft();renderRight();
   edPollTimer=setInterval(()=>chrome.webview.postMessage('editor-poll'),180);
  }
 },
 onState(raw){
  try{
   const parsed=JSON.parse(raw);
   if(!parsed||parsed==='null')return;
   const obj=typeof parsed==='string'?JSON.parse(parsed):parsed;
   if(!obj)return;
   if(obj.saved!==undefined){
    const d=document.createElement('div');d.className='toast';
    d.textContent=obj.saved?'Kişisel düzenlemeler bu site için kaydedildi (yalnızca sende görünür).':'Kaydedilemedi.';
    document.body.append(d);setTimeout(()=>d.remove(),2400);
    return;
   }
   edState=obj;
   const selKey=obj.hasSelection?(obj.tag+'|'+obj.path):'__none__';
   const editingInsideRight=rightBody.contains(document.activeElement);
   if(selKey!==lastSelKey||!editingInsideRight){
    lastSelKey=selKey;
    renderRight();
   }
   const editingInsideLeft=leftBody.contains(document.activeElement);
   if((edTab==='wp'||edTab==='page')&&!editingInsideLeft)renderLeft();
  }catch{}
 },
 onWpSearch(raw){
  wpLoading=false;
  try{
   const data=JSON.parse(raw);
   wpResults=Array.isArray(data?.plugins)?data.plugins.slice(0,8):[];
  }catch{wpResults=[];}
  if(edTab==='wp')renderLeft();
 }
};
})();
</script>"#
}
