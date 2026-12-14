use std::{
    collections::BTreeSet,
    ffi::OsStr,
    fs,
    mem::ManuallyDrop,
    os::windows::ffi::OsStrExt,
    path::{Path, PathBuf},
    sync::mpsc::{self, RecvTimeoutError, Sender},
    time::{Duration, Instant},
};
use url::{form_urlencoded, Url};
use windows::{
    core::{Interface, PCWSTR, Result},
    Win32::{
        Foundation::{CloseHandle, E_ACCESSDENIED, HANDLE, HWND, PROPERTYKEY, WAIT_ABANDONED, WAIT_OBJECT_0},
        Storage::EnhancedStorage::{
            PKEY_AppUserModel_ID, PKEY_AppUserModel_RelaunchCommand, PKEY_AppUserModel_RelaunchDisplayNameResource,
            PKEY_AppUserModel_RelaunchIconResource, PKEY_Title,
        },
        System::{
            Com::{CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
                StructuredStorage::{PropVariantClear, PROPVARIANT, PROPVARIANT_0, PROPVARIANT_0_0, PROPVARIANT_0_0_0}},
            Threading::{CreateMutexW, ReleaseMutex, WaitForSingleObject},
            Variant::VT_LPWSTR,
        },
        UI::Shell::{
            Common::{IObjectArray, IObjectCollection},
            DestinationList, EnumerableObjectCollection, ICustomDestinationList, IShellLinkW,
            PropertiesSystem::{IPropertyStore, SHGetPropertyStoreForWindow},
            ShellLink, SHStrDupW, SetCurrentProcessExplicitAppUserModelID,
        },
    },
};

const MAX_VISITS: usize = 192;
const MAX_CLOSED: usize = 16;

pub struct Identity {
    app_id: String,
    exe: PathBuf,
    profile: PathBuf,
    arguments: String,
}

impl Identity {
    pub fn new(profile: &Path, default_profile: &Path) -> std::io::Result<Self> {
        let exe = std::env::current_exe()?;
        let edition = if cfg!(feature="fresh-profile") { "Browser.FreshStart" } else { "Browser" };
        let app_id = format!("{}.{edition}", crate::BRAND);
        let (app_id, arguments) = if profile == default_profile {
            (app_id, String::new())
        } else {
            if !profile.is_absolute() {
                return Err(std::io::ErrorKind::InvalidInput.into());
            }
            // Keep custom profiles separate from the ordinary taskbar group.
            let key = fingerprint(profile.as_os_str());
            (format!("{app_id}.Profile{key:016x}"), format!("--profile {}", quote(&profile.to_string_lossy())))
        };
        Ok(Self { app_id, exe, profile: profile.to_owned(), arguments })
    }

    pub unsafe fn identify_process(&self) {
        let _ = SetCurrentProcessExplicitAppUserModelID(PCWSTR(wide(&self.app_id).as_ptr()));
    }

    pub unsafe fn identify_window(&self, hwnd: HWND) -> Result<()> {
        let store: IPropertyStore = SHGetPropertyStoreForWindow(hwnd)?;
        let exe = self.exe.to_string_lossy();
        let launch = append_argument(&quote(&exe), &self.arguments);
        property(&store, &PKEY_AppUserModel_RelaunchCommand, &launch)?;
        property(&store, &PKEY_AppUserModel_RelaunchDisplayNameResource, crate::BRAND)?;
        property(&store, &PKEY_AppUserModel_RelaunchIconResource, &format!("{exe},0"))?;
        property(&store, &PKEY_AppUserModel_ID, &self.app_id)
    }
}

#[derive(Clone)]
pub struct Entry {
    url: String,
    title: String,
}

impl Entry {
    pub fn new(address: &str, title: &str) -> Option<Self> {
        let url = Url::parse(address).ok()?;
        if address.len() > 2048 || !matches!(url.scheme(), "http" | "https")
            || !url.username().is_empty() || url.password().is_some() {
            return None;
        }
        let host = url.host_str()?;
        let title: String = title.chars().filter(|c| !c.is_control()).take(120).collect();
        let title = if title.trim().is_empty() || title == "New tab" { host.to_owned() } else { title };
        Some(Self { url: url.into(), title })
    }
}

pub enum Change {
    Configure { history: bool, locale: String },
    History(bool),
    Clear,
    Visit(Entry),
    Closed(Entry),
    Flush(Sender<()>),
}

pub struct Worker(Sender<Change>);

impl Worker {
    pub fn start(identity: Identity) -> std::io::Result<Self> {
        let (send, queue) = mpsc::channel();
        std::thread::Builder::new().name("taskbar-jump-list".into()).spawn(move || unsafe {
            if CoInitializeEx(None, COINIT_APARTMENTTHREADED).is_err() { return; }
            if let Ok(mutex) = Mutex::new(&identity.app_id) {
                while let Ok(change) = queue.recv() {
                    let deadline = Instant::now() + Duration::from_millis(600);
                    let mut batch = vec![change];
                    while batch.len() < 32 && !matches!(batch.last(), Some(Change::Flush(_) | Change::Clear | Change::History(false))) {
                        match queue.recv_timeout(deadline.saturating_duration_since(Instant::now())) {
                            Ok(change) => batch.push(change),
                            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => break,
                        }
                    }
                    let acknowledge = match batch.last() {
                        Some(Change::Flush(reply)) => Some(reply.clone()),
                        _ => None,
                    };
                    if let Some(_guard) = mutex.lock() {
                        let profile = identity.profile.join("taskbar-history");
                        let mut state = State::load(&profile);
                        let changed = batch.into_iter().fold(false, |dirty, change| state.apply(change) || dirty);
                        if changed {
                            state.save(&profile);
                            let previous = state.removed.len();
                            let _ = publish(&identity, &mut state);
                            if previous != state.removed.len() { state.save(&profile); }
                        }
                    }
                    if let Some(reply) = acknowledge { let _ = reply.send(()); }
                }
            }
            CoUninitialize();
        })?;
        Ok(Self(send))
    }

    pub fn send(&self, change: Change) { let _ = self.0.send(change); }

    pub fn flush(&self) {
        let (send, done) = mpsc::channel();
        self.send(Change::Flush(send));
        let _ = done.recv_timeout(Duration::from_millis(350));
    }
}

struct Mutex(HANDLE);
struct Lock<'a>(&'a Mutex);
impl Mutex {
    unsafe fn new(id: &str) -> Result<Self> {
        Ok(Self(CreateMutexW(None, false, PCWSTR(wide(&format!("Local\\{id}.JumpList")).as_ptr()))?))
    }
    fn lock(&self) -> Option<Lock<'_>> {
        matches!(unsafe { WaitForSingleObject(self.0, 1500) }, WAIT_OBJECT_0 | WAIT_ABANDONED).then(|| Lock(self))
    }
}
impl Drop for Mutex { fn drop(&mut self) { unsafe { let _ = CloseHandle(self.0); } } }
impl Drop for Lock<'_> { fn drop(&mut self) { unsafe { let _ = ReleaseMutex(self.0.0); } } }

struct Visit { entry: Entry, count: u32 }
#[derive(Default)]
struct State {
    history: Option<bool>,
    locale: String,
    visits: Vec<Visit>,
    closed: Vec<Entry>,
    removed: BTreeSet<u64>,
}

impl State {
    fn apply(&mut self, change: Change) -> bool {
        match change {
            Change::Configure { history, locale } => {
                self.locale = locale;
                if self.history.is_none() || !history { self.set_history(history); }
            }
            Change::History(history) => self.set_history(history),
            Change::Clear => { self.visits.clear(); self.closed.clear(); }
            Change::Visit(entry) if self.history == Some(true) => {
                let count = self.visits.iter().position(|visit| visit.entry.url == entry.url)
                    .map_or(1, |index| self.visits.remove(index).count.saturating_add(1));
                self.visits.insert(0, Visit { entry, count });
                self.visits.truncate(MAX_VISITS);
            }
            Change::Closed(entry) if self.history == Some(true) => {
                self.closed.retain(|previous| previous.url != entry.url);
                self.closed.insert(0, entry);
                self.closed.truncate(MAX_CLOSED);
            }
            _ => return false,
        }
        true
    }

    fn set_history(&mut self, enabled: bool) {
        self.history = Some(enabled);
        if !enabled { self.visits.clear(); self.closed.clear(); }
    }

    fn load(path: &Path) -> Self {
        let mut state = Self::default();
        let data = fs::read(path).unwrap_or_default();
        for (kind, row) in form_urlencoded::parse(&data) {
            match kind.as_ref() {
                "enabled" => state.history = Some(row == "1"),
                "lang" => state.locale = row.into_owned(),
                "v" if state.visits.len() < MAX_VISITS => {
                    if let Some(((url, title), count)) = row.rsplit_once('\t').and_then(|(entry, count)| {
                        Some((entry.split_once('\t')?, count.parse::<u32>().ok()?))
                    }) {
                        if let Some(entry) = Entry::new(url, title) { state.visits.push(Visit { entry, count }); }
                    }
                }
                "c" if state.closed.len() < MAX_CLOSED => {
                    if let Some(entry) = row.split_once('\t').and_then(|(url, title)| Entry::new(url, title)) {
                        state.closed.push(entry);
                    }
                }
                "removed" => {
                    if let Ok(key) = u64::from_str_radix(&row, 16) { state.removed.insert(key); }
                }
                _ => {}
            }
        }
        state
    }

    fn save(&self, path: &Path) {
        let mut data = form_urlencoded::Serializer::new(String::new());
        data.append_pair("enabled", if self.history == Some(true) { "1" } else { "0" });
        data.append_pair("lang", &self.locale);
        for visit in &self.visits {
            data.append_pair("v", &format!("{}\t{}\t{}", visit.entry.url, visit.entry.title, visit.count));
        }
        for entry in &self.closed { data.append_pair("c", &format!("{}\t{}", entry.url, entry.title)); }
        for key in &self.removed { data.append_pair("removed", &format!("{key:016x}")); }
        if let Some(dir) = path.parent() { let _ = fs::create_dir_all(dir); }
        let temp = path.with_extension("tmp");
        if fs::write(&temp, data.finish()).is_ok() { let _ = fs::rename(temp, path); }
    }
}

unsafe fn publish(identity: &Identity, state: &mut State) -> Result<()> {
    let list: ICustomDestinationList = CoCreateInstance(&DestinationList, None, CLSCTX_INPROC_SERVER)?;
    list.SetAppID(PCWSTR(wide(&identity.app_id).as_ptr()))?;
    let mut slots = 0;
    let removed: IObjectArray = list.BeginList(&mut slots)?;
    let result = (|| {
        for index in 0..removed.GetCount()? {
            if let Ok(link) = removed.GetAt::<IShellLinkW>(index) {
                let mut arguments = [0u16; 8192];
                if link.GetArguments(&mut arguments).is_ok() {
                    let length = arguments.iter().position(|&word| word == 0).unwrap_or(arguments.len());
                    let args = String::from_utf16_lossy(&arguments[..length]);
                    if !args.is_empty() { state.removed.insert(fingerprint(OsStr::new(&args))); }
                }
            }
        }
        let [frequent_label, closed_label, window_label, private_label] = labels(&state.locale);
        let tasks = collection()?;
        tasks.AddObject(&link(identity, window_label, &identity.arguments)?)?;
        tasks.AddObject(&link(identity, private_label, &append_argument(&identity.arguments, "--private"))?)?;
        list.AddUserTasks(&tasks.cast::<IObjectArray>()?)?;
        if state.history == Some(true) && slots > 0 {
            let available = |entry: &&Entry| {
                let args = entry_arguments(identity, entry);
                !state.removed.contains(&fingerprint(OsStr::new(&args)))
            };
            let recent: Vec<_> = state.closed.iter().filter(available).take((slots as usize / 2).clamp(1, 4)).collect();
            let mut visits: Vec<_> = state.visits.iter().collect();
            visits.sort_by_key(|visit| std::cmp::Reverse(visit.count));
            let frequent = visits.iter().map(|visit| &visit.entry).filter(available)
                .filter(|entry| !recent.iter().any(|r| r.url == entry.url))
                .take((slots as usize - recent.len()).min(5));
            append_category(&list, identity, frequent_label, frequent)?;
            append_category(&list, identity, closed_label, recent.into_iter())?;
        }
        list.CommitList()
    })();
    if result.is_err() { let _ = list.AbortList(); }
    result
}

unsafe fn append_category<'a>(
    list: &ICustomDestinationList, identity: &Identity, name: &str, entries: impl Iterator<Item = &'a Entry>,
) -> Result<()> {
    let items = collection()?;
    for entry in entries { items.AddObject(&link(identity, &entry.title, &entry_arguments(identity, entry))?)?; }
    if items.GetCount()? == 0 { return Ok(()); }
    match list.AppendCategory(PCWSTR(wide(name).as_ptr()), &items.cast::<IObjectArray>()?) {
        Err(error) if error.code() == E_ACCESSDENIED => Ok(()), // Windows can hide history while still showing tasks.
        result => result,
    }
}

unsafe fn collection() -> Result<IObjectCollection> {
    CoCreateInstance(&EnumerableObjectCollection, None, CLSCTX_INPROC_SERVER)
}

unsafe fn link(identity: &Identity, title: &str, arguments: &str) -> Result<IShellLinkW> {
    let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
    let exe: Vec<u16> = identity.exe.as_os_str().encode_wide().chain(Some(0)).collect();
    link.SetPath(PCWSTR(exe.as_ptr()))?;
    link.SetArguments(PCWSTR(wide(arguments).as_ptr()))?;
    link.SetIconLocation(PCWSTR(exe.as_ptr()), 0)?;
    let store: IPropertyStore = link.cast()?;
    property(&store, &PKEY_Title, title)?;
    property(&store, &PKEY_AppUserModel_ID, &identity.app_id)?;
    store.Commit()?;
    Ok(link)
}

unsafe fn property(store: &IPropertyStore, key: &PROPERTYKEY, value: &str) -> Result<()> {
    let text = SHStrDupW(PCWSTR(wide(value).as_ptr()))?;
    let mut value = PROPVARIANT { Anonymous: PROPVARIANT_0 { Anonymous: ManuallyDrop::new(PROPVARIANT_0_0 {
        vt: VT_LPWSTR, Anonymous: PROPVARIANT_0_0_0 { pwszVal: text }, ..Default::default()
    }) } };
    let status = store.SetValue(key, &value);
    let _ = PropVariantClear(&mut value);
    status
}

fn entry_arguments(identity: &Identity, entry: &Entry) -> String {
    append_argument(&identity.arguments, &quote(&entry.url))
}
fn append_argument(prefix: &str, argument: &str) -> String {
    if prefix.is_empty() { argument.to_owned() }
    else if argument.is_empty() { prefix.to_owned() }
    else { format!("{prefix} {argument}") }
}
fn wide(text: &str) -> Vec<u16> { OsStr::new(text).encode_wide().chain(Some(0)).collect() }

fn fingerprint(value: &OsStr) -> u64 {
    value.encode_wide().fold(0xcbf29ce484222325u64, |hash, unit| {
        (hash ^ u64::from(unit)).wrapping_mul(0x100000001b3)
    })
}

fn quote(arg: &str) -> String {
    let mut result = String::from("\"");
    let mut slashes = 0;
    for character in arg.chars() {
        if character == '\\' { slashes += 1; continue; }
        result.extend(std::iter::repeat_n('\\', if character == '"' { 2 * slashes + 1 } else { slashes }));
        result.push(character);
        slashes = 0;
    }
    result.extend(std::iter::repeat_n('\\', 2 * slashes));
    result.push('"');
    result
}

fn labels(locale: &str) -> [&'static str; 4] {
    match locale {
        "en" => ["Most visited", "Recently closed", "New window", "New private window"],
        "ru" => ["Часто посещаемые", "Недавно закрытые", "Новое окно", "Новое приватное окно"],
        "de" => ["Häufig besucht", "Kürzlich geschlossen", "Neues Fenster", "Neues privates Fenster"],
        "fr" => ["Sites les plus visités", "Fermés récemment", "Nouvelle fenêtre", "Nouvelle fenêtre privée"],
        "es" => ["Más visitados", "Cerrados recientemente", "Nueva ventana", "Nueva ventana privada"],
        "it" => ["Più visitati", "Chiusi di recente", "Nuova finestra", "Nuova finestra privata"],
        _ => ["En çok ziyaret edilenler", "Son kapatılanlar", "Yeni pencere", "Yeni gizli pencere"],
    }
}
