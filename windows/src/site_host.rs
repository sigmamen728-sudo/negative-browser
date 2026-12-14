use std::{collections::HashMap, fs, io::{self, BufRead, BufReader, Read, Write}, net::{Ipv4Addr, Shutdown, TcpListener, TcpStream}, os::windows::{fs::MetadataExt, process::CommandExt}, path::{Path, PathBuf}, process::{Child, Command, Stdio}, sync::{Arc, Mutex, atomic::{AtomicBool, Ordering}, mpsc::{self, Receiver, Sender}}, thread, time::{Duration, Instant}};
use std::os::windows::io::{AsRawHandle, FromRawHandle, OwnedHandle};
use windows::{core::PCWSTR, Win32::{Foundation::HANDLE, System::JobObjects::*}};

enum TunnelEvent {Address(String),Connected}

pub struct Host {
    pub local: String,
    pub public: Option<String>,
    child: Option<Child>,
    job: Option<OwnedHandle>,
    events: Option<Receiver<TunnelEvent>>,
    candidate: Option<String>,
    connected: bool,
    deadline: Option<Instant>,
    active_socket: Arc<Mutex<Option<TcpStream>>>,
    stop: Arc<AtomicBool>,
}

impl Host {
    pub fn start(root: &Path) -> io::Result<Self> {
        if !root.is_absolute() { return Err(io::Error::other("Site klasörünün tam yolunu gir.")); }
        let root=root.canonicalize()?;
        let mut files=HashMap::new();
        collect(&root,&root,&mut files,&mut 0,0)?;
        if !files.contains_key("index.html") { return Err(io::Error::other("Klasörün içinde index.html olmalı.")); }
        let listener=TcpListener::bind((Ipv4Addr::LOCALHOST,0))?;
        let local=format!("http://{}",listener.local_addr()?);
        let stop=Arc::new(AtomicBool::new(false));
        let running=stop.clone();
        let active_socket=Arc::new(Mutex::new(None));
        let active=active_socket.clone();
        thread::Builder::new().name("static-site".into()).spawn(move||{
            while !running.load(Ordering::Acquire) {
                match listener.accept() {
                    Ok((socket,_))=>{
                        if let Ok(mut slot)=active.lock(){
                            if running.load(Ordering::Acquire){break;}
                            *slot=socket.try_clone().ok();
                        }
                        let _=serve(socket,&files,&running);
                        if let Ok(mut slot)=active.lock(){*slot=None;}
                    }
                    Err(_)=>break,
                }
            }
        })?;
        Ok(Self{local,public:None,child:None,job:None,events:None,candidate:None,connected:false,deadline:None,active_socket,stop})
    }

    pub fn publish(&mut self) -> io::Result<()> {
        if self.child.is_some(){return Ok(());}
        let exe=cloudflared_path()
            .ok_or_else(||io::Error::other("Public yayın için Cloudflare’in Windows amd64 MSI paketini kur veya cloudflared.exe dosyasını PATH’e ekle."))?;
        let mut child=Command::new(exe).creation_flags(0x08000000)
            .args(["tunnel","--no-autoupdate","--protocol","http2","--url",&self.local])
            .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn()?;
        let job=match bind_tunnel_process(&child){
            Ok(job)=>job,
            Err(error)=>{let _=child.kill();let _=child.wait();return Err(io::Error::other(error));}
        };
        let (send,receive)=mpsc::channel();
        if let Some(pipe)=child.stdout.take(){read_tunnel(pipe,send.clone());}
        if let Some(pipe)=child.stderr.take(){read_tunnel(pipe,send);}
        self.child=Some(child);
        self.job=Some(job);
        self.events=Some(receive);
        self.deadline=Some(Instant::now()+Duration::from_secs(40));
        Ok(())
    }

    pub fn poll(&mut self) -> Option<&'static str> {
        if self.child.as_mut().is_some_and(|child|matches!(child.try_wait(),Ok(Some(_)))){
            let failed=self.public.is_none();
            self.close_public();
            return Some(if failed {"Cloudflare bağlantı kuramadı. İnternet bağlantısını ve cloudflared kurulumunu kontrol et. Yerel site açık."}else{"Public bağlantı kapandı. Yerel önizleme açık."});
        }
        if let Some(events)=&self.events {
            for event in events.try_iter(){
                match event {TunnelEvent::Address(address)=>self.candidate=Some(address),TunnelEvent::Connected=>self.connected=true}
            }
        }
        if let Some(address)=self.candidate.take_if(|_|self.connected){
            self.public=Some(address);
            self.deadline=None;
            return Some("Public bağlantı açık.");
        }
        if self.deadline.is_some_and(|deadline|Instant::now()>=deadline) {
            self.close_public();
            return Some("Cloudflare zamanında bağlanamadı. Public yayın durduruldu, yerel site açık.");
        }
        None
    }

    pub fn close_public(&mut self){
        self.job=None;
        if let Some(mut child)=self.child.take(){
            let _=child.kill();
            thread::spawn(move||{let _=child.wait();});
        }
        self.events=None;self.public=None;self.candidate=None;self.connected=false;self.deadline=None;
    }

    pub fn has_tunnel(&self)->bool{self.child.is_some()}
}

fn bind_tunnel_process(child:&Child)->windows::core::Result<OwnedHandle>{
    unsafe {
        let raw=CreateJobObjectW(None,PCWSTR::null())?;
        let job=OwnedHandle::from_raw_handle(raw.0);
        let mut limits=JOBOBJECT_EXTENDED_LIMIT_INFORMATION::default();
        limits.BasicLimitInformation.LimitFlags=JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
        SetInformationJobObject(raw,JobObjectExtendedLimitInformation,(&limits as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION).cast(),size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32)?;
        AssignProcessToJobObject(raw,HANDLE(child.as_raw_handle()))?;
        Ok(job)
    }
}

fn cloudflared_path()->Option<PathBuf>{
    let installer_folders=["ProgramFiles","ProgramFiles(x86)"].into_iter()
        .filter_map(std::env::var_os).map(|path|PathBuf::from(path).join("cloudflared"));
    let path=std::env::var_os("PATH").unwrap_or_default();
    installer_folders.chain(std::env::split_paths(&path)).filter(|path|path.is_absolute())
        .map(|path|path.join("cloudflared.exe")).find(|path|path.is_file())
}

impl Drop for Host {
    fn drop(&mut self){
        self.stop.store(true,Ordering::Release);
        if let Ok(slot)=self.active_socket.lock(){
            if let Some(socket)=slot.as_ref(){let _=socket.shutdown(Shutdown::Both);}
        }
        if let Some(address)=self.local.strip_prefix("http://").and_then(|address|address.parse().ok()){
            let _=TcpStream::connect_timeout(&address,Duration::from_millis(50));
        }
        self.close_public();
    }
}

fn read_tunnel(input: impl Read+Send+'static,send:Sender<TunnelEvent>){
    thread::spawn(move||{
        for line in BufReader::new(input).lines().map_while(std::result::Result::ok){
            if line.contains("Registered tunnel connection"){let _=send.send(TunnelEvent::Connected);}
            for word in line.split_whitespace() {
                let Some(name)=word.strip_prefix("https://").and_then(|url|url.strip_suffix(".trycloudflare.com")) else {continue};
                if !name.is_empty()&&name.bytes().all(|b|b.is_ascii_lowercase()||b.is_ascii_digit()||b==b'-'){
                    let _=send.send(TunnelEvent::Address(word.to_owned()));
                }
            }
        }
    });
}

type Files=HashMap<String,(&'static str,Vec<u8>)>;
fn collect(root:&Path,dir:&Path,files:&mut Files,total:&mut usize,depth:usize)->io::Result<()>{
    if depth>16{return Err(io::Error::other("Site klasörü çok fazla iç içe klasör içeriyor."));}
    for entry in fs::read_dir(dir)?{
        let entry=entry?;
        if entry.file_name().to_string_lossy().starts_with('.') {continue;}
        let path=entry.path();
        let meta=fs::symlink_metadata(&path)?;
        if meta.file_attributes()&0x400!=0 {continue;}
        if meta.is_dir(){collect(root,&path,files,total,depth+1)?;continue;}
        let Some(mime)=mime(&path).filter(|_|meta.is_file()) else{continue};
        const MAX_FILE:u64=16*1024*1024;
        if files.len()>=1024||meta.len()>MAX_FILE{return Err(io::Error::other("Site dosyası boyut sınırı aşıldı."));}
        let real=path.canonicalize()?;
        if !real.starts_with(root){continue;}
        let mut data=Vec::new();
        fs::File::open(real)?.take(MAX_FILE+1).read_to_end(&mut data)?;
        *total+=data.len();
        if data.len() as u64>MAX_FILE||*total>64*1024*1024{return Err(io::Error::other("Site için 64 MiB sınırı aşıldı."));}
        let key=path.strip_prefix(root).unwrap().to_string_lossy().replace('\\',"/");
        files.insert(key,(mime,data));
    }
    Ok(())
}

fn mime(path:&Path)->Option<&'static str>{
    Some(match path.extension()?.to_str()?.to_ascii_lowercase().as_str(){
        "html"|"htm"=>"text/html; charset=utf-8","css"=>"text/css; charset=utf-8","js"|"mjs"=>"text/javascript; charset=utf-8",
        "png"=>"image/png","jpg"|"jpeg"=>"image/jpeg","gif"=>"image/gif","webp"=>"image/webp","svg"=>"image/svg+xml","ico"=>"image/x-icon",
        "avif"=>"image/avif","woff"=>"font/woff","woff2"=>"font/woff2","mp4"=>"video/mp4","webm"=>"video/webm",
        "mp3"=>"audio/mpeg","wav"=>"audio/wav","pdf"=>"application/pdf",_=>return None,
    })
}

fn serve(mut socket:TcpStream,files:&Files,stop:&AtomicBool)->io::Result<()>{
    socket.set_write_timeout(Some(Duration::from_secs(2)))?;
    let mut line=String::new();
    let deadline=Instant::now()+Duration::from_secs(3);
    let mut reader=BufReader::new(RequestReader{socket:&mut socket,deadline}).take(16384);
    reader.read_line(&mut line)?;
    if !line.ends_with('\n')||stop.load(Ordering::Acquire){return Ok(());}
    let mut header=String::new();
    loop{
        header.clear();
        if reader.read_line(&mut header)?==0||stop.load(Ordering::Acquire)||Instant::now()>deadline{return Ok(());}
        if header=="\r\n"||header=="\n"{break;}
    }
    let mut parts=line.split_whitespace();
    let method=parts.next().unwrap_or_default();
    let raw=parts.next().unwrap_or_default().split('?').next().unwrap_or_default();
    let name=request_path(raw);
    let file=if matches!(method,"GET"|"HEAD"){name.as_deref().and_then(|name|files.get(name))}else{None};
    let (status,mime,data):(&str,&str,&[u8])=match file{
        Some((mime,data))=>("200 OK",mime,data),
        None=>("404 Not Found","text/plain; charset=utf-8",b"Not found"),
    };
    write!(socket,"HTTP/1.1 {status}\r\nContent-Type: {mime}\r\nContent-Length: {}\r\nX-Content-Type-Options: nosniff\r\nConnection: close\r\n\r\n",data.len())?;
    if method!="HEAD"{socket.write_all(data)?;}
    Ok(())
}

struct RequestReader<'a>{socket:&'a mut TcpStream,deadline:Instant}

impl Read for RequestReader<'_>{
    fn read(&mut self,buf:&mut [u8])->io::Result<usize>{
        let remaining=self.deadline.saturating_duration_since(Instant::now());
        if remaining.is_zero(){return Err(io::ErrorKind::TimedOut.into());}
        self.socket.set_read_timeout(Some(remaining.max(Duration::from_millis(1))))?;
        self.socket.read(buf)
    }
}

fn request_path(raw:&str)->Option<String>{
    let path=raw.strip_prefix('/')?;
    let mut bytes=Vec::with_capacity(path.len());
    let mut input=path.bytes();
    while let Some(byte)=input.next(){
        if byte==b'%' {
            let high=(input.next()? as char).to_digit(16)?;
            let low=(input.next()? as char).to_digit(16)?;
            bytes.push((high*16+low) as u8);
        }else{bytes.push(byte);}
    }
    let mut path=String::from_utf8(bytes).ok()?;
    if path.contains(['\\','\0'])||path.split('/').any(|part|part.starts_with('.')){return None;}
    if path.is_empty()||path.ends_with('/'){path.push_str("index.html");}
    Some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn request_paths_stay_in_the_published_snapshot(){
        assert_eq!(request_path("/assets/test%20image.png").as_deref(),Some("assets/test image.png"));
        assert_eq!(request_path("/").as_deref(),Some("index.html"));
        for path in ["/../secret", "/%2eenv", "/a%5cb", "/a%00b"] { assert!(request_path(path).is_none()); }
    }

    #[test]
    fn serves_the_selected_site_and_stops(){
        let stamp=std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let root=std::env::temp_dir().join(format!("browser-site-test-{}-{stamp}",std::process::id()));
        fs::create_dir(&root).unwrap();
        fs::write(root.join("index.html"),"<h1>Preview</h1>").unwrap();
        fs::write(root.join(".private.html"),"secret").unwrap();
        let host=Host::start(&root).unwrap();
        let address=host.local.trim_start_matches("http://").to_owned();
        let request=|path:&str|{
            let mut socket=TcpStream::connect(&address).unwrap();
            socket.set_read_timeout(Some(Duration::from_secs(3))).unwrap();
            write!(socket,"GET {path} HTTP/1.1\r\nHost: localhost\r\n\r\n").unwrap();
            let mut response=String::new();
            socket.read_to_string(&mut response).unwrap();
            response
        };
        assert!(request("/").ends_with("<h1>Preview</h1>"));
        assert!(request("/.private.html").contains("404 Not Found"));
        let mut stalled=TcpStream::connect(&address).unwrap();
        stalled.set_read_timeout(Some(Duration::from_millis(700))).unwrap();
        stalled.write_all(b"GET / HTTP/1.1\r\nHost: localhost\r\n").unwrap();
        drop(host);
        let mut byte=[0];
        match stalled.read(&mut byte) {
            Ok(0)=>{},
            Err(error) if matches!(error.kind(),io::ErrorKind::ConnectionReset|io::ErrorKind::ConnectionAborted)=>{},
            result=>panic!("Stalled connection was not closed: {result:?}"),
        }
        for _ in 0..50 {
            if TcpStream::connect(&address).is_err(){ 
                fs::remove_file(root.join("index.html")).unwrap();
                fs::remove_file(root.join(".private.html")).unwrap();
                fs::remove_dir(root).unwrap();
                return;
            }
            thread::sleep(Duration::from_millis(10));
        }
        panic!("Listener did not stop");
    }
}
