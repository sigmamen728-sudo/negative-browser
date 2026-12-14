use std::{
    fmt::Write as _,
    path::{Path, PathBuf},
    sync::{Arc, Mutex, mpsc::{self, Receiver, SyncSender}},
    thread::{self, JoinHandle},
};
use windows::Win32::{
    Foundation::{HWND, LPARAM, WPARAM},
    UI::WindowsAndMessaging::PostMessageW,
};

pub type ExtensionEntry = (String, bool, String);

pub struct Worker {
    sender: SyncSender<Job>,
    preferences: Arc<Mutex<Option<String>>>,
    pub results: Receiver<String>,
    thread: Option<JoinHandle<()>>,
}

pub enum Job {
    Wake,
    Extensions(Vec<ExtensionEntry>),
    Stop,
}

impl Worker {
    pub fn start(profile: PathBuf, hwnd: HWND) -> std::io::Result<Self> {
        let (sender, queue) = mpsc::sync_channel(8);
        let (reply, results) = mpsc::sync_channel(8);
        let preferences = Arc::new(Mutex::new(None::<String>));
        let pending = Arc::clone(&preferences);
        let window = hwnd.0 as usize;
        let thread = thread::Builder::new().name("browser-file-worker".into()).spawn(move || {
            while let Ok(job) = queue.recv() {
                // Take ownership of the buffer before doing any filesystem work.
                let snapshot = pending.lock().ok().and_then(|mut value| value.take());
                if let Some(snapshot) = snapshot { save_preferences(&profile, &snapshot); }
                match job {
                    Job::Wake => {}
                    Job::Stop => break,
                    Job::Extensions(rows) => {
                        if reply.try_send(extension_list(&profile, rows)).is_ok() {
                            unsafe {
                                let _ = PostMessageW(
                                    Some(HWND(window as *mut _)), crate::BACKGROUND_MESSAGE, WPARAM(0), LPARAM(0)
                                );
                            }
                        }
                    }
                }
            }
        })?;
        Ok(Self { sender, preferences, results, thread: Some(thread) })
    }

    pub fn save(&self, value: String) {
        if let Ok(mut pending) = self.preferences.lock() {
            let previous = pending.replace(value);
            drop(pending);
            drop(previous);
        }
        let _ = self.sender.try_send(Job::Wake);
    }

    pub fn queue(&self) -> SyncSender<Job> { self.sender.clone() }
}

impl Drop for Worker {
    fn drop(&mut self) {
        let _ = self.sender.send(Job::Stop);
        if let Some(thread) = self.thread.take() { let _ = thread.join(); }
    }
}

pub fn save_preferences(profile: &Path, value: &str) {
    let temporary = profile.join(format!("negative.settings.{}.tmp", std::process::id()));
    if std::fs::write(&temporary, value).is_ok() {
        let _ = std::fs::rename(temporary, profile.join("negative.settings"));
    }
}

pub fn extension_list(profile: &Path, entries: Vec<ExtensionEntry>) -> String {
    let mut message = String::with_capacity(8 + entries.len() * 160);
    message.push_str("extlist:");
    let mut out = url::form_urlencoded::Serializer::for_suffix(message, 8);
    let mut row = String::new();
    for (id, enabled, name) in entries {
        row.clear();
        let _ = write!(row, "{id}\t{enabled}\t");
        row.extend(name.chars().map(|c| if matches!(c, '\t' | '\n' | '\r') { ' ' } else { c }));
        row.push('\t');
        row.push_str(&crate::extension_icons::data_url(profile, &id));
        out.append_pair("ext", &row);
    }
    out.finish()
}


#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn extension_rows_keep_the_wire_format() {
        let rendered=extension_list(Path::new("."),vec![("test".into(),true,"a\tb\nc".into())]);
        let rows:url::form_urlencoded::Parse<'_>=url::form_urlencoded::parse(rendered[8..].as_bytes());
        assert_eq!(rows.into_owned().collect::<Vec<_>>(),vec![("ext".to_owned(),"test\ttrue\ta b c\t".to_owned())]);
    }

    #[test]
    fn worker_flushes_latest_preferences_on_close() {
        let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let dir=std::env::temp_dir().join(format!("negative-worker-test-{}-{stamp}",std::process::id()));
        std::fs::create_dir(&dir).unwrap();
        let worker=Worker::start(dir.clone(),HWND::default()).unwrap();
        for i in 0..100 {worker.save(i.to_string());}
        drop(worker);
        let settings=dir.join("negative.settings");
        assert_eq!(std::fs::read_to_string(&settings).unwrap(),"99");
        std::fs::remove_file(settings).unwrap();
        std::fs::remove_dir(dir).unwrap();
    }
}
