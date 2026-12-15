#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod engine;
mod model;
use chrono::{Datelike,Duration as ChronoDuration,Local};
use eframe::egui::{self,Color32,RichText};
use engine::{Command,Snapshot};
use model::{Block,Config,Event,Kind,DAYS,FORMATS};
use std::{fs::{self,File,OpenOptions},path::PathBuf,sync::{mpsc::Sender,Arc,Mutex},time::Duration};

const BLUE:Color32=Color32::from_rgb(87,161,245);
const GREEN:Color32=Color32::from_rgb(92,207,148);
const RED:Color32=Color32::from_rgb(242,111,111);
#[derive(Clone,Copy,PartialEq)] enum Page { Studio,Events,Music,History,Settings }
struct Radio {
    draft:Config,active:Config,path:PathBuf,dir:PathBuf,_lock:File,
    tx:Sender<Command>,shared:Arc<Mutex<Snapshot>>,page:Page,event:usize,block:usize,message:String,
}
fn main()->eframe::Result<()> {
    let dir=directories::ProjectDirs::from("","","RadioEscolar").map(|d|d.config_dir().to_path_buf()).unwrap_or_else(||PathBuf::from("radio-escolar-datos"));
    if let Err(e)=fs::create_dir_all(&dir){alert(&format!("No se puede crear la carpeta de datos: {e}"));return Ok(());}
    let lock=match OpenOptions::new().create(true).read(true).write(true).truncate(false).open(dir.join("cabina.lock")){Ok(f)=>f,Err(e)=>{alert(&format!("No se puede abrir la cabina: {e}"));return Ok(());}};
    if fs2::FileExt::try_lock_exclusive(&lock).is_err(){alert("Ya hay una cabina de Radio Escolar abierta. Cierra la otra instancia para evitar emisiones duplicadas.");return Ok(());}
    let path=dir.join("programacion.json");
    let (config,message)=match model::read_config(&path){Ok(c)=>(c,String::new()),Err(e)=>{let backup=dir.join(format!("programacion-danada-{}.json",Local::now().format("%Y%m%d-%H%M%S")));let saved=fs::copy(&path,&backup).is_ok();(Config::default(),format!("{e}. {}",if saved{"Se conservó una copia del archivo original."}else{"No se pudo respaldar el archivo original; revísalo antes de guardar."}))}};
    let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1160.0,760.0]).with_min_inner_size([840.0,570.0]),..Default::default()};
    eframe::run_native("Radio Escolar",options,Box::new(move|cc|{
        let mut style=(*cc.egui_ctx.style()).clone();style.visuals=egui::Visuals::dark();style.visuals.selection.bg_fill=Color32::from_rgb(39,85,135);style.spacing.item_spacing=egui::vec2(10.0,9.0);cc.egui_ctx.set_style(style);
        let mut safe=config.clone();if config.validate().is_err(){safe.auto_start=false;}
        let (tx,shared)=engine::spawn(safe,dir.clone());
        Ok(Box::new(Radio{draft:config.clone(),active:config,path,dir,_lock:lock,tx,shared,page:Page::Studio,event:0,block:0,message}))
    }))
}
fn alert(s:&str){rfd::MessageDialog::new().set_title("Radio Escolar").set_description(s).set_level(rfd::MessageLevel::Error).show();}
impl Radio {
    fn send(&mut self,c:Command){if self.tx.send(c).is_err(){self.message="El motor de audio se detuvo. Cierra y vuelve a abrir el programa.".into();}}
    fn save(&mut self)->bool {
        if let Err(e)=self.draft.validate(){self.message=e;return false;}
        match model::write_config(&self.path,&self.draft){Ok(())=>{self.active=self.draft.clone();self.send(Command::Apply(self.active.clone()));self.message="Programación guardada y aplicada.".into();true},Err(e)=>{self.message=format!("No se guardó la programación: {e}");false}}
    }
    fn header(&mut self,ctx:&egui::Context,s:&Snapshot){
        egui::TopBottomPanel::top("header").show(ctx,|ui|{ui.add_space(7.0);ui.horizontal(|ui|{
            ui.label(RichText::new("RADIO").size(25.0).strong().color(BLUE));ui.label(RichText::new("ESCOLAR").size(25.0).strong());
            ui.separator();ui.label(if s.armed{RichText::new("● AUTOMÁTICO").color(GREEN).strong()}else{RichText::new("● EN ESPERA").color(Color32::GRAY)});
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{if ui.add(egui::Button::new(RichText::new("DETENER TODO").strong().color(Color32::WHITE)).fill(Color32::from_rgb(145,42,48))).clicked(){self.send(Command::Stop);self.message="Emisión y automatización detenidas.".into();}ui.label(RichText::new(Local::now().format("%H:%M:%S").to_string()).monospace().size(22.0));});
        });ui.add_space(7.0);});
    }
    fn sidebar(&mut self,ctx:&egui::Context,s:&Snapshot){egui::SidePanel::left("nav").exact_width(185.0).resizable(false).show(ctx,|ui|{
        ui.add_space(15.0);ui.label(RichText::new("OPERACIÓN").small().color(Color32::GRAY));
        for (p,label) in [(Page::Studio,"Cabina en vivo"),(Page::Events,"Horarios y cuñas"),(Page::Music,"Música aleatoria"),(Page::History,"Historial"),(Page::Settings,"Configuración")] {if ui.selectable_label(self.page==p,RichText::new(label).size(16.0)).clicked(){self.page=p;}ui.add_space(4.0);}
        ui.separator();ui.label(if s.audio_ready{RichText::new("● Audio disponible").color(GREEN)}else{RichText::new("● Audio no disponible").color(RED)});
        ui.label("Radio local · v0.1.0");ui.label(RichText::new("Los horarios usan el reloj de Windows.").small().weak());
        if self.draft!=self.active{ui.add_space(12.0);ui.label(RichText::new("Cambios sin aplicar").color(Color32::YELLOW));if ui.button("Guardar cambios").clicked(){self.save();}}
    });}
    fn studio(&mut self,ui:&mut egui::Ui,s:&Snapshot){
        ui.heading("Cabina de emisión");ui.label("Controla la programación automática y el sonido en directo.");
        ui.horizontal_wrapped(|ui|{if ui.add(egui::Button::new(if s.armed{"Desactivar automático"}else{"Activar automático"}).fill(if s.armed{Color32::from_rgb(62,67,78)}else{Color32::from_rgb(31,99,72)})).clicked(){if s.armed{self.send(Command::Arm(false));}else if self.draft==self.active || self.save(){if let Err(e)=self.active.validate(){self.message=e;}else{self.send(Command::Arm(true));}}}
            if ui.button("Probar timbre").clicked(){self.send(Command::Test(Event::new(Kind::Class,"00:00")));}
            if ui.button("Emitir audio ahora").clicked(){if let Some(path)=choose_audio(){let mut e=Event::new(Kind::Announcement,"00:00");e.name=model::file_name(&path);e.file=path;self.send(Command::Test(e));}}
        });
        if !s.audio_ready{ui.colored_label(RED,format!("Salida de audio: {}",if s.audio_error.is_empty(){"iniciando..."}else{&s.audio_error}));if ui.button("Reconectar audio").clicked(){self.send(Command::RetryAudio);}}
        ui.add_space(10.0);
        ui.columns(2,|cols|{
            egui::Frame::group(cols[0].style()).show(&mut cols[0],|ui|{ui.label(RichText::new("MÚSICA").small().color(BLUE));ui.label(RichText::new(if s.music.is_empty(){"Sin reproducción"}else{&s.music}).size(19.0).strong());ui.label(if s.block.is_empty(){"Sin franja musical"}else{&s.block});ui.horizontal(|ui|{if ui.button(if s.paused{"Continuar"}else{"Pausar"}).clicked(){self.send(Command::Pause(!s.paused));}if ui.button("Siguiente").clicked(){self.send(Command::Next);}if ui.button("Fin de prueba").clicked(){self.send(Command::EndListen);}});});
            egui::Frame::group(cols[1].style()).show(&mut cols[1],|ui|{ui.label(RichText::new("TIMBRES Y AVISOS").small().color(BLUE));ui.label(RichText::new(if s.cue.is_empty(){"Sin evento en emisión"}else{&s.cue}).size(19.0).strong());ui.label(format!("{} en cola",s.queued));ui.label("Prioridad sobre la música");});
        });
        ui.add_space(14.0);ui.heading("Próximos eventos");
        let now=Local::now().naive_local();let mut next=vec![];
        for day in 0..7 {let date=now.date()+ChronoDuration::days(day);for e in self.active.events.iter().filter(|e|e.enabled&&e.days[date.weekday().num_days_from_monday() as usize]){if let Some(t)=model::parse_time(&e.time){let when=date.and_time(t);if when>now{next.push((when,e));}}}}
        next.sort_by_key(|(t,_)|*t);
        if next.is_empty(){ui.label("Todavía no hay eventos programados. Abre Horarios y cuñas para crearlos.");}else{egui::Grid::new("next_events").striped(true).spacing([22.0,10.0]).show(ui,|ui|{ui.strong("Fecha y hora");ui.strong("Tipo");ui.strong("Evento");ui.end_row();for (t,e) in next.into_iter().take(10){ui.monospace(t.format("%d/%m  %H:%M").to_string());ui.label(e.kind.label());ui.label(e.title());ui.end_row();}});}
        if !s.armed{ui.label(RichText::new("La lista muestra lo programado; no se emitirá hasta activar el modo automático.").weak());}
    }
    fn events(&mut self,ui:&mut egui::Ui){
        ui.heading("Horarios, timbres y cuñas");ui.label("Programa sonidos a una hora exacta y selecciona los días de repetición.");
        ui.horizontal_wrapped(|ui|{if ui.button("+ Nuevo evento").clicked(){self.draft.events.push(Event::new(Kind::Class,"07:00"));self.event=self.draft.events.len()-1;}
            if self.draft.events.is_empty()&&ui.button("Cargar horario de ejemplo").clicked(){for (kind,t) in [(Kind::Entry,"06:30"),(Kind::Class,"07:30"),(Kind::Class,"08:30"),(Kind::BreakStart,"09:30"),(Kind::BreakEnd,"10:00"),(Kind::Class,"11:00"),(Kind::Exit,"12:00")]{self.draft.events.push(Event::new(kind,t));}self.event=0;self.message="Ejemplo editable de lunes a viernes; verifica las horas antes de activar.".into();}
            if ui.button("Ordenar por hora").clicked(){self.draft.events.sort_by(|a,b|a.time.cmp(&b.time));self.event=0;}if ui.button("Guardar y aplicar").clicked(){self.save();}});
        if self.draft.events.is_empty(){ui.label("Crea el primer evento o carga un ejemplo editable.");return;}
        self.event=self.event.min(self.draft.events.len()-1);
        ui.columns(2,|cols|{
            egui::ScrollArea::vertical().id_salt("eventlist").max_height(440.0).show(&mut cols[0],|ui|{for (i,e) in self.draft.events.iter().enumerate(){let name=format!("{}  {}  {}",if e.enabled{"●"}else{"○"},e.time,e.title());if ui.selectable_label(self.event==i,name).clicked(){self.event=i;}}});
            let ui=&mut cols[1];let mut test=None;let mut delete=false;let mut duplicate=false;
            {let e=&mut self.draft.events[self.event];ui.strong("Editar evento");ui.checkbox(&mut e.enabled,"Evento habilitado");ui.label("Nombre");ui.text_edit_singleline(&mut e.name);ui.label("Tipo de evento");egui::ComboBox::from_id_salt("kind").selected_text(e.kind.label()).show_ui(ui,|ui|{for k in Kind::ALL{ui.selectable_value(&mut e.kind,k,k.label());}});ui.label("Hora (24 h · HH:MM)");ui.add(egui::TextEdit::singleline(&mut e.time).desired_width(90.0));ui.label("Repetir los días");days(ui,&mut e.days);ui.label("Audio");ui.label(if e.file.as_os_str().is_empty(){if e.kind.priority()==3{"Timbre integrado".to_owned()}else{"Ningún archivo".into()}}else{model::file_name(&e.file)});ui.horizontal_wrapped(|ui|{if ui.button("Elegir archivo").clicked(){if let Some(p)=choose_audio(){e.file=p;}}if e.kind.priority()==3&&ui.button("Usar timbre integrado").clicked(){e.file=PathBuf::new();}});if !e.file.as_os_str().is_empty(){ui.label(RichText::new(e.file.display().to_string()).small().weak());}
            ui.horizontal_wrapped(|ui|{if ui.button("Probar audio").clicked(){test=Some(e.clone());}if ui.button("Duplicar").clicked(){duplicate=true;}if ui.button("Eliminar").clicked(){delete=true;}});}
            if let Some(e)=test{if let Err(err)=e.validate(){self.message=err;}else{self.send(Command::Test(e));}}
            if duplicate{let mut e=self.draft.events[self.event].clone();e.id=uuid::Uuid::new_v4().to_string();e.name.push_str(" (copia)");self.draft.events.push(e);self.event=self.draft.events.len()-1;}
            if delete{self.draft.events.remove(self.event);self.event=0;}
        });
    }
    fn music(&mut self,ui:&mut egui::Ui){
        ui.heading("Programación musical");ui.label("Selecciona una carpeta de canciones para cada franja. Se incluyen subcarpetas y se barajan los archivos antes de reproducirlos.");
        ui.horizontal_wrapped(|ui|{if ui.button("+ Nueva franja musical").clicked(){self.draft.blocks.push(Block::new());self.block=self.draft.blocks.len()-1;}if ui.button("Guardar y aplicar").clicked(){self.save();}if ui.button("Finalizar escucha manual").clicked(){self.send(Command::EndListen);}});
        ui.label(RichText::new("Si dos franjas coinciden, se utiliza la primera de la lista. Al terminar la franja, se detiene la música.").weak());
        if self.draft.blocks.is_empty(){ui.label("Añade una franja para empezar (por ejemplo, durante el descanso).");return;}
        self.block=self.block.min(self.draft.blocks.len()-1);
        ui.columns(2,|cols|{
            egui::ScrollArea::vertical().id_salt("blocklist").max_height(380.0).show(&mut cols[0],|ui|{for (i,b) in self.draft.blocks.iter().enumerate(){if ui.selectable_label(self.block==i,format!("{} {}–{}  {}",if b.enabled{"●"}else{"○"},b.start,b.end,b.name)).clicked(){self.block=i;}}});
            cols[0].horizontal(|ui|{if ui.add_enabled(self.block>0,egui::Button::new("Subir prioridad")).clicked(){self.draft.blocks.swap(self.block,self.block-1);self.block-=1;}if ui.add_enabled(self.block+1<self.draft.blocks.len(),egui::Button::new("Bajar")).clicked(){self.draft.blocks.swap(self.block,self.block+1);self.block+=1;}});
            let ui=&mut cols[1];let mut listen=None;let mut delete=false;let mut duplicate=false;
            {let b=&mut self.draft.blocks[self.block];ui.strong("Editar franja");ui.checkbox(&mut b.enabled,"Franja habilitada");ui.label("Nombre");ui.text_edit_singleline(&mut b.name);ui.horizontal(|ui|{ui.label("Desde");ui.add(egui::TextEdit::singleline(&mut b.start).desired_width(75.0));ui.label("Hasta");ui.add(egui::TextEdit::singleline(&mut b.end).desired_width(75.0));});ui.label("Días de reproducción");days(ui,&mut b.days);ui.label("Carpeta musical");ui.label(if b.folder.as_os_str().is_empty(){"Ninguna carpeta".into()}else{b.folder.display().to_string()});if ui.button("Seleccionar carpeta").clicked(){if let Some(p)=rfd::FileDialog::new().pick_folder(){b.folder=p;}}ui.horizontal_wrapped(|ui|{if ui.button("Escuchar ahora").clicked(){listen=Some(b.clone());}if ui.button("Duplicar").clicked(){duplicate=true;}if ui.button("Eliminar").clicked(){delete=true;}});}
            if let Some(b)=listen{if let Err(e)=b.validate(){self.message=e;}else{self.send(Command::Listen(b));}}
            if duplicate{let mut b=self.draft.blocks[self.block].clone();b.id=uuid::Uuid::new_v4().to_string();b.name.push_str(" (copia)");self.draft.blocks.push(b);self.block=self.draft.blocks.len()-1;}
            if delete{self.draft.blocks.remove(self.block);self.block=0;}
        });
    }
    fn settings(&mut self,ui:&mut egui::Ui){
        ui.heading("Configuración de la cabina");ui.label("Los cambios de volumen se aplican al guardar.");
        ui.add(egui::Slider::new(&mut self.draft.music_volume,0.0..=1.0).text("Volumen música"));ui.add(egui::Slider::new(&mut self.draft.cue_volume,0.0..=1.0).text("Volumen timbres y avisos"));
        ui.checkbox(&mut self.draft.auto_start,"Activar modo automático al abrir el programa");ui.label(RichText::new("No inicia Windows automáticamente. La cabina debe permanecer abierta y el equipo despierto.").weak());
        ui.horizontal_wrapped(|ui|{if ui.button("Guardar y aplicar").clicked(){self.save();}if ui.button("Reconectar salida de audio").clicked(){self.send(Command::RetryAudio);}});
        ui.separator();ui.strong("Datos locales");ui.label(self.dir.display().to_string());
        ui.horizontal_wrapped(|ui|{if ui.button("Exportar programación").clicked(){if let Some(p)=rfd::FileDialog::new().set_file_name("programacion-radio.json").save_file(){self.message=match model::write_config(&p,&self.active){Ok(())=>"Copia exportada.".into(),Err(e)=>e};}}
        if ui.button("Importar programación").clicked(){if let Some(p)=rfd::FileDialog::new().add_filter("JSON",&["json"]).pick_file(){match model::read_config(&p){Ok(c)=>{self.draft=c;self.event=0;self.block=0;self.message="Copia cargada como borrador. Revisa y guarda para aplicarla.".into();},Err(e)=>self.message=e}}}});
        ui.label("Los archivos de audio permanecen en sus carpetas originales; el JSON guarda sus rutas.");
    }
    fn history(&mut self,ui:&mut egui::Ui,s:&Snapshot){ui.heading("Historial de emisiones");ui.label("Últimos 300 registros. El archivo local conserva el historial completo.");if ui.button("Exportar historial").clicked(){if let Some(p)=rfd::FileDialog::new().set_file_name("emisiones.log").save_file(){self.message=match fs::copy(self.dir.join("emisiones.log"),p){Ok(_)=>"Historial exportado.".into(),Err(e)=>e.to_string()};}}for row in &s.history{ui.label(RichText::new(row).monospace().size(13.0));ui.separator();}}
}
impl eframe::App for Radio {
    fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){
        let snapshot=self.shared.lock().map(|s|s.clone()).unwrap_or_default();
        self.header(ctx,&snapshot);self.sidebar(ctx,&snapshot);
        egui::TopBottomPanel::bottom("message").show(ctx,|ui|{ui.horizontal_wrapped(|ui|{ui.label(if self.message.is_empty(){"Listo. Configura la salida de sonido de Windows antes de emitir."}else{&self.message});if !self.message.is_empty()&&ui.small_button("Cerrar mensaje").clicked(){self.message.clear();}});});
        egui::CentralPanel::default().show(ctx,|ui|{egui::ScrollArea::vertical().id_salt("main_scroll").show(ui,|ui|{ui.add_space(8.0);match self.page{Page::Studio=>self.studio(ui,&snapshot),Page::Events=>self.events(ui),Page::Music=>self.music(ui),Page::History=>self.history(ui,&snapshot),Page::Settings=>self.settings(ui)};});});
        ctx.request_repaint_after(Duration::from_millis(200));
    }
}
fn days(ui:&mut egui::Ui,days:&mut [bool;7]){ui.horizontal_wrapped(|ui|{for (i,d) in days.iter_mut().enumerate(){ui.checkbox(d,DAYS[i]);}});}
fn choose_audio()->Option<PathBuf>{rfd::FileDialog::new().add_filter("Audio",&FORMATS).pick_file()}
