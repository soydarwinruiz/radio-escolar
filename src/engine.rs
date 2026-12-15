use crate::model::{file_name,is_audio,Block,Config,Event};
use chrono::{Local, NaiveDateTime};
use rand::seq::SliceRandom;
use rodio::{Decoder,OutputStream,OutputStreamHandle,Sink,Source};
use std::{collections::{HashSet,VecDeque},fs::{self,File,OpenOptions},io::{BufReader,Cursor,Write},path::{Path,PathBuf},sync::{mpsc::{self,Receiver,Sender},Arc,Mutex},thread,time::{Duration,Instant}};
use walkdir::WalkDir;

#[derive(Clone,Default)]
pub struct Snapshot {
    pub armed:bool,pub audio_ready:bool,pub audio_error:String,pub music:String,pub block:String,pub cue:String,pub paused:bool,pub queued:usize,pub manual:bool,pub scanning:bool,pub remaining:usize,pub next_song:String,pub music_pos:u64,pub music_duration:Option<u64>,pub history:VecDeque<String>,
}
pub enum Command { Apply(Config), Volumes(f32,f32), Arm(bool), Stop, Test(Event), Listen(Block), EndListen, Pause(bool), Next, RetryAudio }

pub fn spawn(config:Config,dir:PathBuf)->(Sender<Command>,Arc<Mutex<Snapshot>>) {
    let (tx,rx)=mpsc::channel(); let shared=Arc::new(Mutex::new(Snapshot::default())); let state=shared.clone();
    thread::spawn(move || Worker::new(config,dir,state).run(rx)); (tx,shared)
}
struct Audio { _stream:OutputStream,handle:OutputStreamHandle }
impl Audio {
    fn open()->Result<Self,String> { let (stream,handle)=OutputStream::try_default().map_err(|e|e.to_string())?;Ok(Self{_stream:stream,handle}) }
    fn file(&self,path:&Path,volume:f32)->Result<Sink,String> { self.file_with_duration(path,volume).map(|(sink,_)|sink) }
    fn file_with_duration(&self,path:&Path,volume:f32)->Result<(Sink,Option<u64>),String> {
        let f=File::open(path).map_err(|e|e.to_string())?;
        let source=Decoder::new(BufReader::new(f)).map_err(|e|e.to_string())?;
        let duration=source.total_duration().map(|d|d.as_secs());
        let sink=Sink::try_new(&self.handle).map_err(|e|e.to_string())?;sink.set_volume(volume);sink.append(source);Ok((sink,duration))
    }
    fn event(&self,e:&Event,volume:f32)->Result<Sink,String> {
        if !e.file.as_os_str().is_empty(){ return self.file(&e.file,volume); }
        if e.kind.priority()!=3{return Err("No se seleccionó un audio".into());}
        let source=Decoder::new(Cursor::new(include_bytes!(concat!(env!("OUT_DIR"), "/timbre.wav")).as_slice())).map_err(|e|e.to_string())?;
        let sink=Sink::try_new(&self.handle).map_err(|e|e.to_string())?;sink.set_volume(volume);sink.append(source);Ok(sink)
    }
}
struct Worker {
    config:Config,dir:PathBuf,shared:Arc<Mutex<Snapshot>>,armed:bool,paused:bool,
    audio:Option<Audio>, audio_error:String, next_audio:Instant,
    last:NaiveDateTime, fired:HashSet<String>, history:VecDeque<String>,
    queue:Vec<Event>,cue:Option<(Sink,Event)>,music:Option<(Sink,PathBuf)>,music_duration:Option<u64>,manual:Option<Block>,
    folder:Option<PathBuf>,block_label:String,bag:Vec<PathBuf>,last_song:Option<PathBuf>,
    scan_tx:Sender<(u64,Vec<PathBuf>)>,scan_rx:Receiver<(u64,Vec<PathBuf>)>,scan_generation:u64,scanning:bool,next_scan:Instant,
}
impl Worker {
    fn new(config:Config,dir:PathBuf,shared:Arc<Mutex<Snapshot>>)->Self {
        let _=fs::create_dir_all(&dir);
        let history=fs::read_to_string(dir.join("emisiones.log")).unwrap_or_default().lines().rev().take(300).map(str::to_owned).collect();
        let fired=fs::read_to_string(dir.join("eventos-ejecutados.log")).unwrap_or_default().lines().map(str::to_owned).collect();
        let armed=config.auto_start;let (scan_tx,scan_rx)=mpsc::channel();
        Self{config,dir,shared,armed,paused:false,audio:None,audio_error:String::new(),next_audio:Instant::now(),last:Local::now().naive_local(),fired,history,queue:vec![],cue:None,music:None,music_duration:None,manual:None,folder:None,block_label:String::new(),bag:vec![],last_song:None,scan_tx,scan_rx,scan_generation:0,scanning:false,next_scan:Instant::now()}
    }
    fn log(&mut self,msg:impl AsRef<str>) {
        let line=format!("{}  |  {}",Local::now().format("%Y-%m-%d %H:%M:%S"),msg.as_ref());
        if let Ok(mut f)=OpenOptions::new().create(true).append(true).open(self.dir.join("emisiones.log")){let _=writeln!(f,"{}",line.replace('\n'," "));}
        self.history.push_front(line);self.history.truncate(300);
    }
    fn record(&mut self,key:String)->bool {
        if !self.fired.insert(key.clone()){return false;}
        if let Err(e)=OpenOptions::new().create(true).append(true).open(self.dir.join("eventos-ejecutados.log")).and_then(|mut f| {writeln!(f,"{key}")?;f.sync_data()}) {self.log(format!("No se pudo guardar control de eventos: {e}"));}
        true
    }
    fn run(mut self,rx:Receiver<Command>) {
        self.log(if self.armed {"Automatización iniciada"}else{"Cabina iniciada en espera"});
        loop {
            match rx.recv_timeout(Duration::from_millis(100)) {Ok(c)=>self.command(c),Err(mpsc::RecvTimeoutError::Disconnected)=>break,Err(mpsc::RecvTimeoutError::Timeout)=>{}}
            for c in rx.try_iter().take(64){self.command(c);}
            self.tick();self.publish();
        }
        self.stop_all();
    }
    fn stop_music(&mut self){if let Some((s,_))=self.music.take(){s.stop();}self.music_duration=None;}
    fn stop_all(&mut self){self.stop_music();if let Some((s,_))=self.cue.take(){s.stop();}self.queue.clear();self.manual=None;self.paused=false;self.armed=false;}
    fn command(&mut self,c:Command){match c {
        Command::Apply(config)=>{self.config=config;self.log("Programación actualizada");},
        Command::Volumes(music,cue)=>{self.config.music_volume=music.clamp(0.0,1.0);self.config.cue_volume=cue.clamp(0.0,1.0);},
        Command::Arm(on)=>{self.armed=on;self.last=Local::now().naive_local();if !on{self.stop_all();}self.log(if on{"Automatización activada"}else{"Automatización desactivada"});},
        Command::Stop=>{self.stop_all();self.log("Emisión detenida por el operador");},
        Command::Test(e)=>{self.log(format!("Disparo manual: {}",e.title()));self.enqueue(e);},
        Command::Listen(b)=>{self.manual=Some(b);self.paused=false;self.stop_music();},
        Command::EndListen=>{if self.manual.take().is_some(){self.stop_music();}},
        Command::Pause(p)=>{self.paused=p;},Command::Next=>self.stop_music(),
        Command::RetryAudio=>{self.stop_music();if let Some((s,_))=self.cue.take(){s.stop();}self.audio=None;self.next_audio=Instant::now();self.audio_error.clear();},
    }}
    fn enqueue(&mut self,event:Event){
        if self.cue.as_ref().is_some_and(|(_,e)|e.kind.priority()<event.kind.priority()) {
            if let Some((sink,old))=self.cue.take(){sink.stop();self.log(format!("Interrumpido por prioridad: {}",old.title()));}
        }
        self.queue.push(event);
        self.queue.sort_by(|a,b|b.kind.priority().cmp(&a.kind.priority()));
    }
    fn tick(&mut self){
        let now=Local::now().naive_local();
        if self.armed && now>=self.last && (now-self.last).num_seconds()<=15 {
            let due:Vec<_>=self.config.events.iter().filter_map(|e|e.due_between(self.last,now).map(|when|(e.clone(),when))).collect();
            for (e,when) in due {let key=format!("{}|{}",when.format("%Y-%m-%d %H:%M"),e.id);if self.record(key){self.enqueue(e);}}
        } else if self.armed && (now-self.last).num_seconds()>15 {self.log("Reloj avanzado o suspensión: se omiten eventos vencidos");}
        self.last=now;
        if self.audio.is_none() && Instant::now()>=self.next_audio {
            match Audio::open(){Ok(a)=>{self.audio=Some(a);self.audio_error.clear();self.log("Salida de audio disponible");},Err(e)=>{self.audio_error=e.clone();self.log(format!("Audio no disponible: {e}"));self.next_audio=Instant::now()+Duration::from_secs(10);}}
        }
        if self.cue.as_ref().is_some_and(|(s,_)|s.empty()){if let Some((_,e))=self.cue.take(){self.log(format!("Finalizado: {}",e.title()));}}
        if self.cue.is_none() && !self.queue.is_empty(){
            let e=self.queue.remove(0);
            if let Some((s,_))=&self.music{s.pause();}
            let result=self.audio.as_ref().ok_or_else(||"Sin dispositivo de audio".to_string()).and_then(|a|a.event(&e,self.config.cue_volume));
            match result{Ok(s)=>{self.log(format!("En emisión: {} · {}",e.kind.label(),e.title()));self.cue=Some((s,e));},Err(err)=>self.log(format!("No emitido: {} ({err})",e.title()))}
        }
        let selected=self.manual.clone().or_else(||if self.armed{self.config.active_block(now).cloned()}else{None});
        self.block_label=selected.as_ref().map(|b|if self.manual.is_some(){format!("Manual · {}",b.name)}else{b.name.clone()}).unwrap_or_default();
        let desired=selected.map(|b|b.folder);
        if desired!=self.folder {
            self.stop_music();self.folder=desired;self.bag.clear();self.scanning=false;self.scan_generation=self.scan_generation.wrapping_add(1);self.next_scan=Instant::now();
        }
        while let Ok((generation,mut files))=self.scan_rx.try_recv(){
            if generation!=self.scan_generation{continue;}
            self.scanning=false;
            files.shuffle(&mut rand::thread_rng());
            if files.len()>1 && files.last()==self.last_song.as_ref(){let last=files.len()-1;files.swap(0,last);}
            if files.is_empty(){self.log("Carpeta sin archivos de audio compatibles");self.next_scan=Instant::now()+Duration::from_secs(20);}else{self.next_scan=Instant::now();}
            self.bag=files;
        }
        if self.music.as_ref().is_some_and(|(s,_)|s.empty()){self.music.take();self.music_duration=None;}
        let blocked=self.cue.is_some()||!self.queue.is_empty()||self.paused;
        if let Some((sink,_))=&self.music {sink.set_volume(self.config.music_volume);if blocked{sink.pause();}else{sink.play();}}
        if let Some((sink,_))=&self.cue{sink.set_volume(self.config.cue_volume);}
        if self.folder.is_some() && self.music.is_none() && !blocked && self.audio.is_some(){
            if let Some(p)=self.bag.pop(){
                let result=self.audio.as_ref().unwrap().file_with_duration(&p,self.config.music_volume);
                match result {Ok((s,duration))=>{self.music_duration=duration;self.log(format!("Música: {}",file_name(&p)));self.last_song=Some(p.clone());self.music=Some((s,p));},Err(e)=>{self.log(format!("Archivo omitido: {} ({e})",file_name(&p)));if self.bag.is_empty(){self.next_scan=Instant::now()+Duration::from_secs(15);}}}
            }else if !self.scanning && Instant::now()>=self.next_scan{
                let folder=self.folder.clone().unwrap();let tx=self.scan_tx.clone();let generation=self.scan_generation;self.scanning=true;
                thread::spawn(move||{let mut files:Vec<_>=WalkDir::new(folder).follow_links(false).into_iter().filter_map(Result::ok).filter(|e|e.file_type().is_file()&&is_audio(e.path())).map(|e|e.into_path()).collect();files.sort();files.dedup();let _=tx.send((generation,files));});
            }
        }
    }
    fn publish(&self){if let Ok(mut s)=self.shared.lock(){*s=Snapshot{armed:self.armed,audio_ready:self.audio.is_some(),audio_error:self.audio_error.clone(),music:self.music.as_ref().map(|(_,p)|file_name(p)).unwrap_or_default(),block:self.block_label.clone(),cue:self.cue.as_ref().map(|(_,e)|e.title().to_owned()).unwrap_or_default(),paused:self.paused,queued:self.queue.len(),manual:self.manual.is_some(),scanning:self.scanning,remaining:self.bag.len(),next_song:self.bag.last().map(|p|file_name(p)).unwrap_or_default(),music_pos:self.music.as_ref().map(|(s,_)|s.get_pos().as_secs()).unwrap_or(0),music_duration:self.music_duration,history:self.history.clone()};}}
}
