use chrono::{Datelike, NaiveDateTime, NaiveTime};
use serde::{Deserialize, Serialize};
use std::{fs, io::Write, path::{Path, PathBuf}};
use uuid::Uuid;

pub const DAYS: [&str; 7] = ["Lu", "Ma", "Mi", "Ju", "Vi", "Sa", "Do"];
pub const WORKDAYS: [bool; 7] = [true,true,true,true,true,false,false];
pub const FORMATS: [&str; 4] = ["mp3", "wav", "flac", "ogg"];

#[derive(Clone, Copy, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub enum Kind { Entry, Class, BreakStart, BreakEnd, Exit, Jingle, Announcement, Song }
impl Kind {
    pub const ALL: [Self; 8] = [Self::Entry,Self::Class,Self::BreakStart,Self::BreakEnd,Self::Exit,Self::Jingle,Self::Announcement,Self::Song];
    pub fn label(self) -> &'static str { match self { Self::Entry=>"Entrada",Self::Class=>"Cambio de hora",Self::BreakStart=>"Inicio de descanso",Self::BreakEnd=>"Fin de descanso",Self::Exit=>"Salida",Self::Jingle=>"Cuña radial",Self::Announcement=>"Anuncio",Self::Song=>"Canción" } }
    pub fn priority(self) -> u8 { match self { Self::Entry|Self::Class|Self::BreakStart|Self::BreakEnd|Self::Exit=>3, Self::Announcement=>2, Self::Jingle=>1, Self::Song=>0 } }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Event {
    pub id: String, pub name: String, pub kind: Kind, pub time: String,
    pub days: [bool;7], pub enabled: bool,
    pub file: PathBuf,
}
impl Event {
    pub fn new(kind: Kind, time: &str) -> Self { Self { id: Uuid::new_v4().to_string(),name:kind.label().into(),kind,time:time.into(),days:WORKDAYS,enabled:true,file:PathBuf::new() } }
    pub fn title(&self) -> &str { if self.name.trim().is_empty() { self.kind.label() } else { &self.name } }
    pub fn validate(&self) -> Result<(), String> {
        if parse_time(&self.time).is_none() { return Err(format!("{}: hora inválida; usa HH:MM.", self.title())); }
        if !self.days.iter().any(|d| *d) { return Err(format!("{}: selecciona al menos un día.", self.title())); }
        if self.file.as_os_str().is_empty() && self.kind.priority()!=3 { return Err(format!("{}: selecciona un archivo de audio.",self.title())); }
        if !self.file.as_os_str().is_empty() && (!self.file.is_file() || !is_audio(&self.file)) { return Err(format!("{}: archivo de audio no disponible o formato no admitido.",self.title())); }
        Ok(())
    }
    pub fn due_between(&self, last: NaiveDateTime, now: NaiveDateTime) -> Option<NaiveDateTime> {
        if !self.enabled { return None; }
        let t = parse_time(&self.time)?;
        let when = now.date().and_time(t);
        if self.days[now.weekday().num_days_from_monday() as usize] && last < when && when <= now { Some(when) } else { None }
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct Block {
    pub id: String, pub name: String, pub start: String, pub end: String, pub days: [bool;7], pub folder: PathBuf, pub enabled: bool,
}
impl Block {
    pub fn new() -> Self { Self {id:Uuid::new_v4().to_string(),name:"Música de descanso".into(),start:"09:30".into(),end:"10:00".into(),days:WORKDAYS,folder:PathBuf::new(),enabled:true} }
    pub fn validate(&self) -> Result<(), String> {
        match (parse_time(&self.start),parse_time(&self.end)) { (Some(a),Some(b)) if a<b=>{}, _=>return Err(format!("{}: usa HH:MM y una hora final posterior a la inicial.",self.name)) }
        if !self.days.iter().any(|d| *d) { return Err(format!("{}: selecciona días.",self.name)); }
        if !self.folder.is_dir() { return Err(format!("{}: selecciona una carpeta existente.",self.name)); }
        Ok(())
    }
    pub fn active(&self, now: NaiveDateTime) -> bool {
        self.enabled && self.days[now.weekday().num_days_from_monday() as usize] && matches!((parse_time(&self.start),parse_time(&self.end)),(Some(a),Some(b)) if a<=now.time() && now.time()<b)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config { pub events:Vec<Event>,pub blocks:Vec<Block>,pub music_volume:f32,pub cue_volume:f32,pub auto_start:bool }
impl Default for Config { fn default()->Self { Self{events:vec![],blocks:vec![],music_volume:0.35,cue_volume:0.6,auto_start:false} } }
impl Config {
    pub fn validate(&self)->Result<(),String> {
        for event in self.events.iter().filter(|e|e.enabled) { event.validate()?; }
        for block in self.blocks.iter().filter(|b|b.enabled) { block.validate()?; }
        if !(0.0..=1.0).contains(&self.music_volume) || !(0.0..=1.0).contains(&self.cue_volume) { return Err("Volumen inválido".into()); }
        Ok(())
    }
    pub fn active_block(&self, now:NaiveDateTime)->Option<&Block> { self.blocks.iter().find(|b|b.active(now)) }
}
pub fn parse_time(s:&str)->Option<NaiveTime> { if s.len()!=5 || s.as_bytes()[2]!=b':' || !s.as_bytes().iter().enumerate().all(|(i,b)|i==2||b.is_ascii_digit()) { return None; } NaiveTime::parse_from_str(s,"%H:%M").ok() }
pub fn is_audio(p:&Path)->bool { p.extension().and_then(|x|x.to_str()).map(|e|FORMATS.contains(&e.to_ascii_lowercase().as_str())).unwrap_or(false) }
pub fn file_name(p:&Path)->String { p.file_name().map(|s|s.to_string_lossy().into_owned()).unwrap_or_else(||p.display().to_string()) }
pub fn read_config(path:&Path)->Result<Config,String> { match fs::read(path) { Ok(bytes)=>serde_json::from_slice(&bytes).map_err(|e|format!("Configuración ilegible: {e}")),Err(e) if e.kind()==std::io::ErrorKind::NotFound=>Ok(Config::default()),Err(e)=>Err(e.to_string()) } }
pub fn write_config(path:&Path,c:&Config)->Result<(),String> {
    let parent=path.parent().ok_or("Ruta sin directorio")?;
    fs::create_dir_all(parent).map_err(|e|e.to_string())?;
    let mut tmp=tempfile::NamedTempFile::new_in(parent).map_err(|e|e.to_string())?;
    let bytes=serde_json::to_vec_pretty(c).map_err(|e|e.to_string())?;
    tmp.write_all(&bytes).and_then(|_|tmp.as_file().sync_all()).map_err(|e|e.to_string())?;
    tmp.persist(path).map_err(|e|e.to_string())?; Ok(())
}
#[cfg(test)]
mod tests {
    use super::*;
    fn dt(s:&str)->NaiveDateTime { NaiveDateTime::parse_from_str(s,"%Y-%m-%d %H:%M:%S").unwrap() }
    #[test] fn strict_time(){ for s in ["9:30","25:00","12:60","09:3x","mañana"] { assert!(parse_time(s).is_none()); } assert!(parse_time("09:30").is_some()); }
    #[test] fn due_only_once(){let e=Event::new(Kind::Class,"09:30"); assert!(e.due_between(dt("2026-12-15 09:29:59"),dt("2026-12-15 09:30:00")).is_some()); assert!(e.due_between(dt("2026-12-15 09:30:00"),dt("2026-12-15 09:30:01")).is_none()); assert!(e.due_between(dt("2026-12-19 09:29:59"),dt("2026-12-19 09:30:01")).is_none());}
    #[test] fn interval_boundaries(){let b=Block::new();assert!(b.active(dt("2026-12-15 09:30:00")));assert!(!b.active(dt("2026-12-15 10:00:00")));assert!(!b.active(dt("2026-12-19 09:45:00")));}
    #[test] fn persistence(){let d=tempfile::tempdir().unwrap();let p=d.path().join("settings.json");let c=Config::default();write_config(&p,&c).unwrap();assert_eq!(c,read_config(&p).unwrap());let mut c2=c;c2.music_volume=0.5;write_config(&p,&c2).unwrap();assert_eq!(c2,read_config(&p).unwrap());}
}
