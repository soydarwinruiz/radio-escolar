#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod engine;
mod model;
#[path="ui.rs"] mod design;
use chrono::Local;
use eframe::egui::{self,Color32,RichText};
use engine::{Command,Snapshot};
use model::{Block,Config,Event,Kind,FORMATS};
use std::{fs::{self,File,OpenOptions},path::PathBuf,sync::{mpsc::Sender,Arc,Mutex},time::Duration};

#[derive(Clone,Copy,PartialEq,Eq,Hash)] enum Page { Studio,Events,Music,History,Settings }
struct Radio {
    draft:Config,active:Config,path:PathBuf,dir:PathBuf,_lock:File,
    tx:Sender<Command>,shared:Arc<Mutex<Snapshot>>,page:Page,event:usize,block:usize,message:String,
    light:bool,zoom:f32,event_query:String,event_day:usize,event_kind:Option<Kind>,music_query:String,music_day:usize,history_query:String,history_errors:bool,
}
fn main()->eframe::Result<()> {
    let dir=directories::ProjectDirs::from("","","RadioEscolar").map(|d|d.config_dir().to_path_buf()).unwrap_or_else(||PathBuf::from("radio-escolar-datos"));
    if let Err(e)=fs::create_dir_all(&dir){alert(&format!("No se puede crear la carpeta de datos: {e}"));return Ok(());}
    let lock=match OpenOptions::new().create(true).read(true).write(true).truncate(false).open(dir.join("cabina.lock")){Ok(f)=>f,Err(e)=>{alert(&format!("No se puede abrir la cabina: {e}"));return Ok(());}};
    if fs2::FileExt::try_lock_exclusive(&lock).is_err(){alert("Ya hay una cabina de Radio Escolar abierta. Cierra la otra instancia para evitar emisiones duplicadas.");return Ok(());}
    let path=dir.join("programacion.json");
    let (config,message)=match model::read_config(&path){Ok(c)=>(c,String::new()),Err(e)=>{let backup=dir.join(format!("programacion-danada-{}.json",Local::now().format("%Y%m%d-%H%M%S")));let saved=fs::copy(&path,&backup).is_ok();(Config::default(),format!("{e}. {}",if saved{"Se conservó una copia del archivo original."}else{"No se pudo respaldar el archivo original; revísalo antes de guardar."}))}};
    let light=fs::read_to_string(dir.join("tema.txt")).ok().as_deref()==Some("claro");
    let zoom=fs::read_to_string(dir.join("escala.txt")).ok().and_then(|s|s.trim().parse::<f32>().ok()).filter(|x|x.is_finite()&&(0.85..=1.25).contains(x)).unwrap_or(1.0);
    let options=eframe::NativeOptions{viewport:egui::ViewportBuilder::default().with_inner_size([1280.0,820.0]).with_min_inner_size([960.0,600.0]).with_icon(std::sync::Arc::new(app_icon())),..Default::default()};
    eframe::run_native("Radio Escolar",options,Box::new(move|cc|{
        design::apply_theme(&cc.egui_ctx,light);
        cc.egui_ctx.set_zoom_factor(zoom);
        let mut safe=config.clone();if config.validate().is_err(){safe.auto_start=false;}
        let (tx,shared)=engine::spawn(safe,dir.clone());
        Ok(Box::new(Radio{draft:config.clone(),active:config,path,dir,_lock:lock,tx,shared,page:Page::Studio,event:0,block:0,message,light,zoom,event_query:String::new(),event_day:7,event_kind:None,music_query:String::new(),music_day:7,history_query:String::new(),history_errors:false}))
    }))
}
fn alert(s:&str){rfd::MessageDialog::new().set_title("Radio Escolar").set_description(s).set_level(rfd::MessageLevel::Error).show();}
impl Radio {
    fn send(&mut self,c:Command)->bool {
        if self.tx.send(c).is_err(){self.message="El motor de audio se detuvo. Cierra y vuelve a abrir el programa.".into();false}else{true}
    }
    fn save(&mut self)->bool {
        if let Err(e)=self.draft.validate(){self.message=format!("Revisa la programación: {e}");return false;}
        match model::write_config(&self.path,&self.draft){
            Ok(())=>{self.active=self.draft.clone();if self.send(Command::Apply(self.active.clone())){self.message="Programación guardada. Orden de aplicación enviada.".into();true}else{false}},
            Err(e)=>{self.message=format!("No se guardó la programación: {e}");false}
        }
    }
    fn discard(&mut self){
        self.draft=self.active.clone();self.event=0;self.block=0;
        if self.send(Command::Volumes(self.active.music_volume,self.active.cue_volume)){self.message="Se descartaron los cambios sin guardar.".into();}
    }
    fn set_theme(&mut self,ctx:&egui::Context){
        self.light=!self.light;design::apply_theme(ctx,self.light);
        if let Err(e)=fs::write(self.dir.join("tema.txt"),if self.light{"claro"}else{"oscuro"}){self.message=format!("Tema aplicado, no se pudo guardar la preferencia: {e}");}
    }
    fn stop(&mut self){if self.send(Command::Stop){self.message="Orden de parada enviada: se detienen música, avisos y automatización.".into();}}
    fn header(&mut self,ctx:&egui::Context,s:&Snapshot){
        egui::TopBottomPanel::top("header").frame(design::panel_frame(ctx)).show(ctx,|ui|{
            ui.horizontal(|ui|{
                ui.horizontal(|ui|{
                    let (rect,_)=ui.allocate_exact_size(egui::vec2(44.0,44.0),egui::Sense::hover());
                    ui.painter().rect_filled(rect,10.0,design::PRIMARY);
                    design::draw_icon(ui.painter(),rect.center(),design::Icon::Radio,Color32::WHITE);
                    ui.vertical(|ui|{
                        ui.label(RichText::new("Radio Escolar").size(23.0).strong());
                        ui.label(RichText::new("Cabina institucional").small().color(design::muted(ui)));
                    });
                });
                ui.separator();
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center),|ui|{
                    if design::icon_button(ui,design::Icon::Stop,"Detener todo",false,false,true,Some(design::STOP)).on_hover_text("F8 · Detiene audio y automatización").clicked(){self.stop();}
                    ui.allocate_ui_with_layout(egui::vec2(126.0,47.0),egui::Layout::top_down(egui::Align::Center),|ui|{
                        ui.label(RichText::new(Local::now().format("%H:%M:%S").to_string()).monospace().size(24.0).strong());
                        ui.label(RichText::new(Local::now().format("%d/%m/%Y").to_string()).small().color(design::muted(ui)));
                    });
                    if ui.available_width()>195.0{
                        ui.allocate_ui_with_layout(egui::vec2(190.0,47.0),egui::Layout::top_down(egui::Align::Min),|ui|{
                            ui.label(RichText::new(if s.armed{"●  Automático activo"}else{"●  En espera"}).strong().color(if s.armed{design::good(ui)}else{design::muted(ui)}));
                            ui.label(RichText::new(if s.audio_ready{"Audio disponible"}else{"Audio no disponible"}).small().color(if s.audio_ready{design::good(ui)}else{design::danger(ui)}));
                        });
                    }
                });
            });
        });
    }
    fn sidebar(&mut self,ctx:&egui::Context,s:&Snapshot){
        egui::SidePanel::left("nav").frame(design::panel_frame(ctx)).exact_width(206.0).resizable(false).show(ctx,|ui|{
            ui.add_space(8.0);design::section(ui,"ESPACIO DE TRABAJO");ui.add_space(4.0);
            for (p,icon,label) in [(Page::Studio,design::Icon::Radio,"Cabina en vivo"),(Page::Events,design::Icon::Calendar,"Horarios y cuñas"),(Page::Music,design::Icon::Music,"Música aleatoria"),(Page::History,design::Icon::History,"Historial"),(Page::Settings,design::Icon::Settings,"Configuración")] {
                if design::icon_button(ui,icon,label,self.page==p,true,true,None).clicked(){self.page=p;}
            }
            ui.add_space(12.0);ui.separator();design::section(ui,"ESTADO DE LA CABINA");
            ui.label(if s.armed{"Horario automático activo"}else{"Automatización desactivada"});
            let state=if !s.audio_ready{"Revisar salida de audio"}else if !s.cue.is_empty(){"Emitiendo aviso"}else if !s.music.is_empty()&&!s.paused{"Reproduciendo música"}else{"Sin emisión musical"};
            ui.label(RichText::new(state).color(if s.audio_ready{design::good(ui)}else{design::danger(ui)}));
            ui.add_space(6.0);ui.separator();
            if design::icon_button(ui,if self.light{design::Icon::Moon}else{design::Icon::Sun},if self.light{"Tema oscuro"}else{"Tema claro"},false,true,true,None).clicked(){self.set_theme(ctx);}
            ui.label(RichText::new(format!("Versión {}",env!("CARGO_PKG_VERSION"))).small().color(design::muted(ui)));
            ui.label(RichText::new("Ctrl+S  Guardar\nF8  Detener todo").small().color(design::muted(ui)));
        });
    }
    fn volume_controls(&mut self,ui:&mut egui::Ui){
        let mut changed=false;
        ui.horizontal_wrapped(|ui|{
            ui.label("Música");
            changed|=ui.add(egui::Slider::new(&mut self.draft.music_volume,0.0..=1.0).show_value(false)).changed();
            ui.label(format!("{:.0} %",self.draft.music_volume*100.0));
        });
        ui.horizontal_wrapped(|ui|{
            ui.label("Timbres y avisos");
            changed|=ui.add(egui::Slider::new(&mut self.draft.cue_volume,0.0..=1.0).show_value(false)).changed();
            ui.label(format!("{:.0} %",self.draft.cue_volume*100.0));
        });
        if changed{self.send(Command::Volumes(self.draft.music_volume,self.draft.cue_volume));}
        ui.horizontal_wrapped(|ui|{
            if ui.button("Guardar niveles").clicked(){
                let mut levels=self.active.clone();levels.music_volume=self.draft.music_volume;levels.cue_volume=self.draft.cue_volume;
                match model::write_config(&self.path,&levels){
                    Ok(())=>{self.active=levels;if self.send(Command::Volumes(self.active.music_volume,self.active.cue_volume)){self.message="Niveles de audio guardados sin aplicar otros cambios de horarios.".into();}},
                    Err(e)=>self.message=format!("No se guardaron los niveles: {e}"),
                }
            }
            ui.label(RichText::new("Ajuste en directo. No modifica los horarios guardados.").small().color(design::muted(ui)));
        });
    }
    fn activate(&mut self,s:&Snapshot){
        if s.armed {self.send(Command::Arm(false));return;}
        if !s.audio_ready{self.message="No hay una salida de audio disponible. Reconecta el dispositivo antes de activar.".into();return;}
        if self.draft!=self.active{self.message="Tienes cambios sin guardar. Guarda o descarta la programación antes de activar.".into();return;}
        if self.active.events.iter().all(|e|!e.enabled)&&self.active.blocks.iter().all(|b|!b.enabled){self.message="Crea y guarda al menos un evento o una franja musical antes de activar.".into();return;}
        if let Err(e)=self.active.validate(){self.message=e;}else{self.send(Command::Arm(true));}
    }
    fn studio(&mut self,ui:&mut egui::Ui,s:&Snapshot){
        design::heading(ui,"Cabina de emisión","Supervisa la jornada, el siguiente evento y la reproducción desde una sola pantalla.");
        let now=Local::now().naive_local();
        let next=design::upcoming(&self.active,now);
        let active_events=self.active.events.iter().filter(|e|e.enabled).count();
        let active_blocks=self.active.blocks.iter().filter(|b|b.enabled).count();
        ui.columns(2,|cols|{
            design::card(&mut cols[0],|ui|{
                ui.set_min_height(128.0);
                if let Some((when,e))=next.first(){
                    let label=if s.armed{"PRÓXIMO EVENTO"}else{"PRÓXIMO EVENTO PROGRAMADO"};
                    design::section(ui,label);
                    ui.label(RichText::new(design::countdown((*when-now).num_seconds())).monospace().size(33.0).strong());
                    ui.label(RichText::new(format!("{} · {}",when.format("%d/%m %H:%M"),e.title())).strong());
                    ui.label(RichText::new(if s.armed{"Tiempo restante según el reloj de Windows"}else{"No se emitirá mientras el automático esté apagado"}).small().color(design::muted(ui)));
                }else{design::metric(ui,"PRÓXIMO EVENTO","Sin programación","Crea tu horario escolar para empezar.");}
            });
            design::card(&mut cols[1],|ui|{
                ui.set_min_height(128.0);
                design::metric(ui,"PROGRAMACIÓN ACTIVA",&format!("{active_events} eventos · {active_blocks} franjas"),"Configuración guardada en este equipo");
                ui.horizontal_wrapped(|ui|{
                    let enabled=s.armed||(s.audio_ready&&(active_events>0||active_blocks>0)&&self.draft==self.active);
                    if design::icon_button(ui,if s.armed{design::Icon::Pause}else{design::Icon::Play},if s.armed{"Desactivar automático"}else{"Activar automático"},false,false,enabled,if s.armed{None}else{Some(design::PRIMARY)}).on_hover_text("Para activar: guarda una programación y comprueba el audio.").clicked(){self.activate(s);}
                });
            });
        });
        if !s.audio_ready{
            design::card(ui,|ui|{ui.colored_label(design::danger(ui),if s.audio_error.is_empty(){"Inicializando salida de audio...".into()}else{format!("Salida de audio no disponible: {}",s.audio_error)});if ui.button("Reconectar dispositivo de audio").clicked(){self.send(Command::RetryAudio);}});
        }
        if active_events==0&&active_blocks==0{
            design::card(ui,|ui|{
                ui.strong("Configura la radio por primera vez");
                ui.horizontal_wrapped(|ui|{if ui.add(design::primary("1. Crear horarios")).clicked(){self.page=Page::Events;}if ui.button("2. Elegir música").clicked(){self.page=Page::Music;}if ui.add_enabled(s.audio_ready,egui::Button::new("3. Probar timbre")).on_hover_text("Emite sonido por la salida de Windows").clicked(){self.send(Command::Test(Event::new(Kind::Class,"00:00")));}});
                ui.label(RichText::new("Guarda los cambios y activa el modo automático al terminar.").small().color(design::muted(ui)));
            });
        }
        ui.columns(2,|cols|{
            design::card(&mut cols[0],|ui|{
                ui.set_min_height(230.0);
                ui.horizontal(|ui|{design::icon_mark(ui,design::Icon::Music,design::accent(ui),24.0);design::section(ui,"REPRODUCTOR MUSICAL");});
                let state=if s.paused{"En pausa"}else if !s.cue.is_empty(){"Interrumpida por aviso"}else if !s.music.is_empty(){"Reproduciendo"}else if s.scanning{"Buscando canciones"}else if !s.block.is_empty(){"Esperando música"}else{"Fuera de franja"};
                ui.label(RichText::new(state).small().color(design::accent(ui)));
                ui.label(RichText::new(if s.music.is_empty(){"Ninguna canción"}else{&s.music}).size(21.0).strong());
                ui.label(RichText::new(if s.block.is_empty(){"Sin franja musical"}else{&s.block}).color(design::muted(ui)));
                if !s.music.is_empty(){
                    if let Some(total)=s.music_duration.filter(|d|*d>0){
                        let pos=s.music_pos.min(total);
                        ui.add(egui::ProgressBar::new(pos as f32/total as f32).text(format!("{} / {}",design::duration(pos),design::duration(total))));
                    }else{ui.label(format!("Transcurrido: {}",design::duration(s.music_pos)));}
                }
                ui.horizontal_wrapped(|ui|{
                    let can_pause=s.audio_ready&&(!s.block.is_empty()||!s.music.is_empty());
                    if design::icon_button(ui,if s.paused{design::Icon::Play}else{design::Icon::Pause},if s.paused{"Continuar"}else{"Pausar"},false,false,can_pause,Some(design::PRIMARY)).clicked(){self.send(Command::Pause(!s.paused));}
                    if design::icon_button(ui,design::Icon::Next,"Siguiente",false,false,s.audio_ready&&!s.music.is_empty(),None).clicked(){self.send(Command::Next);}
                    if s.manual&&ui.button("Terminar escucha manual").clicked(){self.send(Command::EndListen);}
                });
                if !s.next_song.is_empty(){ui.label(RichText::new(format!("Siguiente: {}",s.next_song)).small().color(design::muted(ui)));}
                ui.label(RichText::new(format!("{} canciones restantes en el ciclo aleatorio",s.remaining)).small().color(design::muted(ui)));
                ui.horizontal_wrapped(|ui|{if ui.button("Gestionar carpetas y franjas").clicked(){self.page=Page::Music;}});
            });
            design::card(&mut cols[1],|ui|{
                ui.set_min_height(230.0);
                ui.horizontal(|ui|{design::icon_mark(ui,design::Icon::Bell,design::accent(ui),24.0);design::section(ui,"TIMBRES Y AVISOS");});
                ui.label(RichText::new(if s.cue.is_empty(){"Sin aviso en emisión"}else{&s.cue}).size(21.0).strong());
                ui.label(format!("{} avisos en cola",s.queued));
                ui.label(RichText::new("Los timbres tienen prioridad sobre la música.").small().color(design::muted(ui)));
                ui.horizontal_wrapped(|ui|{
                    if design::icon_button(ui,design::Icon::Bell,"Probar timbre",false,false,s.audio_ready,None).on_hover_text("Emite el timbre por la salida de audio real").clicked(){self.send(Command::Test(Event::new(Kind::Class,"00:00")));}
                    if ui.add_enabled(s.audio_ready,egui::Button::new("Emitir archivo ahora")).clicked(){if let Some(path)=choose_audio(){let mut e=Event::new(Kind::Announcement,"00:00");e.name=model::file_name(&path);e.file=path;self.send(Command::Test(e));}}
                });
                ui.separator();design::section(ui,"MEZCLADOR");
                self.volume_controls(ui);
            });
        });
        design::card(ui,|ui|{
            design::section(ui,"SIGUIENTES EVENTOS");
            if next.is_empty(){ui.label("No hay eventos próximos. Crea uno en Horarios y cuñas.");}
            else{egui::Grid::new("next_events").striped(true).spacing([16.0,8.0]).num_columns(3).show(ui,|ui|{
                ui.strong("Fecha y hora");ui.strong("Tipo");ui.strong("Evento");ui.end_row();
                for (when,e) in next.iter().take(7){ui.monospace(when.format("%d/%m · %H:%M").to_string());ui.label(e.kind.label());ui.label(e.title());ui.end_row();}
            });}
            ui.horizontal_wrapped(|ui|{if ui.button("Ver toda la programación").clicked(){self.page=Page::Events;}});
        });
    }
    fn events(&mut self,ui:&mut egui::Ui,s:&Snapshot){
        design::heading(ui,"Horarios y cuñas","Organiza timbres, cambios de hora, anuncios y canciones puntuales.");
        ui.horizontal_wrapped(|ui|{
            if ui.add(design::primary("+ Nuevo evento")).clicked(){let mut e=Event::new(Kind::Class,"07:00");if self.event_day<7{e.days=[false;7];e.days[self.event_day]=true;}self.draft.events.push(e);self.event=self.draft.events.len()-1;self.event_kind=None;self.event_query.clear();}
            if self.draft.events.is_empty()&&ui.button("Cargar horario de ejemplo").clicked(){for (kind,t) in [(Kind::Entry,"06:30"),(Kind::Class,"07:30"),(Kind::Class,"08:30"),(Kind::BreakStart,"09:30"),(Kind::BreakEnd,"10:00"),(Kind::Class,"11:00"),(Kind::Exit,"12:00")]{self.draft.events.push(Event::new(kind,t));}self.event=0;self.event_day=7;self.event_kind=None;self.event_query.clear();self.message="Ejemplo editable de lunes a viernes; verifica las horas antes de activar.".into();}
            if ui.button("Ordenar por hora").clicked(){let id=self.draft.events.get(self.event).map(|e|e.id.clone());self.draft.events.sort_by(|a,b|a.time.cmp(&b.time));self.event=id.and_then(|id|self.draft.events.iter().position(|e|e.id==id)).unwrap_or(0);}
            if ui.button("Guardar y aplicar").clicked(){self.save();}
        });
        design::card(ui,|ui|{
            ui.horizontal_wrapped(|ui|{
                ui.add(egui::TextEdit::singleline(&mut self.event_query).hint_text("Buscar nombre, hora o tipo...").desired_width(210.0));
                egui::ComboBox::from_id_salt("filterkind").selected_text(self.event_kind.map(|k|k.label()).unwrap_or("Todos los tipos")).show_ui(ui,|ui|{
                    ui.selectable_value(&mut self.event_kind,None,"Todos los tipos");for k in Kind::ALL{ui.selectable_value(&mut self.event_kind,Some(k),k.label());}
                });
                if ui.button("Limpiar filtros").clicked(){self.event_query.clear();self.event_day=7;self.event_kind=None;}
            });
            design::day_filter(ui,&mut self.event_day);
        });
        if self.draft.events.is_empty(){design::card(ui,|ui|{ui.heading("Tu horario empieza aquí");ui.label("Crea un evento o carga el horario de ejemplo. Los archivos de audio se pueden seleccionar más adelante.");});return;}
        self.event=self.event.min(self.draft.events.len()-1);
        ui.columns(2,|cols|{
            design::card(&mut cols[0],|ui|{
                let rows:Vec<usize>=self.draft.events.iter().enumerate().filter(|(_,e)|{
                    (self.event_day==7||e.days[self.event_day])&&self.event_kind.map(|k|e.kind==k).unwrap_or(true)&&design::matches(&self.event_query,&format!("{} {} {}",e.title(),e.kind.label(),e.time))
                }).map(|(i,_)|i).collect();
                design::section(ui,&format!("EVENTOS · {} DE {}",rows.len(),self.draft.events.len()));
                egui::ScrollArea::vertical().id_salt("eventlist_v2").max_height(470.0).show(ui,|ui|{
                    if rows.is_empty(){ui.label("No hay resultados para estos filtros.");}
                    for i in rows {let e=&self.draft.events[i];let label=format!("{}  {} — {}\n{} · {}",if e.enabled{"Activo"}else{"Inactivo"},e.time,e.title(),e.kind.label(),design::day_summary(&e.days));if ui.add_sized([ui.available_width(),54.0],egui::Button::new(label).selected(self.event==i)).clicked(){self.event=i;}}
                });
            });
            design::card(&mut cols[1],|ui|{
                let mut test=None;let mut delete=false;let mut duplicate=false;
                {let e=&mut self.draft.events[self.event];
                    design::section(ui,"DETALLE DEL EVENTO");
                    ui.checkbox(&mut e.enabled,"Habilitar este evento");
                    ui.label("Nombre del evento");ui.add(egui::TextEdit::singleline(&mut e.name).desired_width(ui.available_width()).hint_text("Ej. Cambio de tercera hora"));
                    ui.label("Tipo de emisión");
                    egui::ComboBox::from_id_salt("kind").selected_text(e.kind.label()).show_ui(ui,|ui|{for k in Kind::ALL{ui.selectable_value(&mut e.kind,k,k.label());}});
                    ui.horizontal(|ui|{ui.label("Hora (HH:MM)");ui.add(egui::TextEdit::singleline(&mut e.time).desired_width(75.0));});
                    if model::parse_time(&e.time).is_none(){ui.colored_label(design::danger(ui),"Escribe una hora válida, por ejemplo 09:30.");}
                    ui.label("Días de repetición");design::day_buttons(ui,&mut e.days);
                    ui.separator();ui.label("Archivo de audio");
                    let audio=if e.file.as_os_str().is_empty(){if e.kind.priority()==3{"Timbre integrado".to_owned()}else{"Selecciona un audio".into()}}else{model::file_name(&e.file)};
                    ui.strong(audio);
                    ui.horizontal_wrapped(|ui|{if ui.button("Elegir archivo").clicked(){if let Some(p)=choose_audio(){e.file=p;}}if e.kind.priority()==3&&ui.button("Timbre integrado").clicked(){e.file=PathBuf::new();}});
                    if !e.file.as_os_str().is_empty(){ui.label(RichText::new(e.file.display().to_string()).small().color(design::muted(ui)));}
                    if e.enabled{if let Err(err)=e.validate(){ui.colored_label(design::danger(ui),err);}}
                    ui.separator();
                    ui.horizontal_wrapped(|ui|{if ui.add_enabled(s.audio_ready,egui::Button::new("Emitir prueba")).on_hover_text("Reproduce por la salida de audio real").clicked(){test=Some(e.clone());}if ui.button("Duplicar").clicked(){duplicate=true;}if ui.button("Eliminar").clicked(){delete=true;}});
                }
                if let Some(e)=test{if let Err(err)=e.validate(){self.message=err;}else{self.send(Command::Test(e));}}
                if duplicate{let mut e=self.draft.events[self.event].clone();e.id=uuid::Uuid::new_v4().to_string();e.name.push_str(" (copia)");self.draft.events.push(e);self.event=self.draft.events.len()-1;self.event_query.clear();self.event_kind=None;self.event_day=7;}
                if delete&&confirm_delete("¿Eliminar este evento del borrador?"){self.draft.events.remove(self.event);self.event=self.event.min(self.draft.events.len().saturating_sub(1));}
            });
        });
    }
    fn music(&mut self,ui:&mut egui::Ui,s:&Snapshot){
        design::heading(ui,"Programación musical","Selecciona carpetas y establece las franjas de reproducción aleatoria.");
        ui.horizontal_wrapped(|ui|{
            if ui.add(design::primary("+ Nueva franja")).clicked(){let mut b=Block::new();if self.music_day<7{b.days=[false;7];b.days[self.music_day]=true;}self.draft.blocks.push(b);self.block=self.draft.blocks.len()-1;self.music_query.clear();}
            if ui.button("Guardar y aplicar").clicked(){self.save();}
            if ui.add_enabled(s.manual,egui::Button::new("Terminar escucha manual")).clicked(){self.send(Command::EndListen);}
        });
        design::card(ui,|ui|{
            ui.horizontal_wrapped(|ui|{ui.add(egui::TextEdit::singleline(&mut self.music_query).hint_text("Buscar franja o carpeta...").desired_width(230.0));if ui.button("Limpiar filtros").clicked(){self.music_query.clear();self.music_day=7;}});
            design::day_filter(ui,&mut self.music_day);
        });
        if self.draft.blocks.is_empty(){design::card(ui,|ui|{ui.heading("Añade música a la jornada");ui.label("Crea una franja, elige una carpeta y define los días y horas. Las subcarpetas se incluyen automáticamente.");});return;}
        self.block=self.block.min(self.draft.blocks.len()-1);
        ui.columns(2,|cols|{
            design::card(&mut cols[0],|ui|{
                design::section(ui,"FRANJAS MUSICALES");
                let rows:Vec<usize>=self.draft.blocks.iter().enumerate().filter(|(_,b)|(self.music_day==7||b.days[self.music_day])&&design::matches(&self.music_query,&format!("{} {}",b.name,b.folder.display()))).map(|(i,_)|i).collect();
                egui::ScrollArea::vertical().id_salt("blocklist_v2").max_height(420.0).show(ui,|ui|{
                    if rows.is_empty(){ui.label("No hay resultados para estos filtros.");}
                    for i in rows{let b=&self.draft.blocks[i];let label=format!("{}  {}–{} · {}\n{} · Prioridad {}",if b.enabled{"Activa"}else{"Inactiva"},b.start,b.end,b.name,design::day_summary(&b.days),i+1);if ui.add_sized([ui.available_width(),56.0],egui::Button::new(label).selected(self.block==i)).clicked(){self.block=i;}}
                });
                ui.horizontal_wrapped(|ui|{if ui.add_enabled(self.block>0,egui::Button::new("Subir prioridad")).clicked(){self.draft.blocks.swap(self.block,self.block-1);self.block-=1;}if ui.add_enabled(self.block+1<self.draft.blocks.len(),egui::Button::new("Bajar")).clicked(){self.draft.blocks.swap(self.block,self.block+1);self.block+=1;}});
                ui.label(RichText::new("Cuando coinciden dos franjas, se reproduce la de mayor prioridad (primera en la lista).").small().color(design::muted(ui)));
            });
            design::card(&mut cols[1],|ui|{
                let mut listen=None;let mut delete=false;let mut duplicate=false;
                {let b=&mut self.draft.blocks[self.block];
                    design::section(ui,"DETALLE DE FRANJA");
                    ui.checkbox(&mut b.enabled,"Habilitar esta franja");ui.label("Nombre");ui.add(egui::TextEdit::singleline(&mut b.name).desired_width(ui.available_width()));
                    ui.horizontal_wrapped(|ui|{ui.label("Desde");ui.add(egui::TextEdit::singleline(&mut b.start).desired_width(75.0));ui.label("Hasta");ui.add(egui::TextEdit::singleline(&mut b.end).desired_width(75.0));});
                    ui.label("Días de reproducción");design::day_buttons(ui,&mut b.days);
                    ui.separator();ui.label("Carpeta musical");
                    ui.strong(if b.folder.as_os_str().is_empty(){"Ninguna carpeta".into()}else{model::file_name(&b.folder)});
                    if !b.folder.as_os_str().is_empty(){ui.label(RichText::new(b.folder.display().to_string()).small().color(design::muted(ui)));}
                    if ui.button("Seleccionar carpeta").clicked(){if let Some(p)=rfd::FileDialog::new().pick_folder(){b.folder=p;}}
                    ui.label(RichText::new("MP3, WAV, FLAC y OGG · sin repetir dentro del ciclo").small().color(design::muted(ui)));
                    if b.enabled{if let Err(err)=b.validate(){ui.colored_label(design::danger(ui),err);}}
                    ui.separator();
                    ui.horizontal_wrapped(|ui|{if ui.add_enabled(s.audio_ready,design::primary("Escuchar ahora")).on_hover_text("Reproduce esta carpeta hasta terminar la escucha manual. Los timbres conservan prioridad.").clicked(){listen=Some(b.clone());}if ui.button("Duplicar").clicked(){duplicate=true;}if ui.button("Eliminar").clicked(){delete=true;}});
                }
                if let Some(b)=listen{if let Err(e)=b.validate(){self.message=e;}else if self.send(Command::Listen(b)){self.page=Page::Studio;}}
                if duplicate{let mut b=self.draft.blocks[self.block].clone();b.id=uuid::Uuid::new_v4().to_string();b.name.push_str(" (copia)");self.draft.blocks.push(b);self.block=self.draft.blocks.len()-1;self.music_query.clear();self.music_day=7;}
                if delete&&confirm_delete("¿Eliminar esta franja del borrador?"){self.draft.blocks.remove(self.block);self.block=self.block.min(self.draft.blocks.len().saturating_sub(1));}
            });
        });
    }
    fn settings(&mut self,ui:&mut egui::Ui,s:&Snapshot){
        design::heading(ui,"Configuración","Ajusta el sonido, el inicio de la aplicación y las copias de tu programación.");
        design::card(ui,|ui|{
            design::section(ui,"AUDIO");self.volume_controls(ui);
            ui.separator();ui.label(if s.audio_ready{"Dispositivo predeterminado de Windows disponible"}else{"No hay salida de audio disponible"});
            if ui.button("Reconectar salida de audio").clicked(){self.send(Command::RetryAudio);}
            ui.label(RichText::new("Si cambias de altavoces en Windows, reconecta el audio. La reconexión puede interrumpir la emisión.").small().color(design::muted(ui)));
        });
        design::card(ui,|ui|{
            design::section(ui,"ARRANQUE Y AUTOMATIZACIÓN");
            ui.checkbox(&mut self.draft.auto_start,"Activar modo automático al abrir el programa");
            ui.label(RichText::new("No inicia Windows automáticamente. Mantén la aplicación abierta, el reloj correcto y el equipo despierto.").color(design::muted(ui)));
            if ui.add(design::primary("Guardar y aplicar")).clicked(){self.save();}
        });
        design::card(ui,|ui|{
            design::section(ui,"APARIENCIA");
            ui.horizontal_wrapped(|ui|{ui.label(if self.light{"Tema claro"}else{"Tema oscuro"});if ui.button("Cambiar tema").clicked(){self.set_theme(ui.ctx());}});
            ui.label("Tamaño de la interfaz");
            let mut zoom=self.zoom;
            ui.horizontal_wrapped(|ui|{for (value,label) in [(0.85,"85 %"),(1.0,"100 %"),(1.10,"110 %"),(1.25,"125 %")]{ui.selectable_value(&mut zoom,value,label);}});
            if zoom!=self.zoom{self.zoom=zoom;ui.ctx().set_zoom_factor(zoom);if let Err(e)=fs::write(self.dir.join("escala.txt"),zoom.to_string()){self.message=format!("No se pudo guardar la escala: {e}");}}
            ui.label(RichText::new("Usa una escala menor si la pantalla es pequeña.").small().color(design::muted(ui)));
        });
        design::card(ui,|ui|{
            design::section(ui,"DATOS Y COPIAS DE SEGURIDAD");
            ui.label(RichText::new(self.dir.display().to_string()).small().color(design::muted(ui)));
            ui.horizontal_wrapped(|ui|{
                if ui.button("Exportar programación guardada").clicked(){if let Some(p)=rfd::FileDialog::new().set_file_name("programacion-radio.json").save_file(){self.message=match model::write_config(&p,&self.active){Ok(())=>"Copia exportada.".into(),Err(e)=>e};}}
                if ui.button("Importar programación").clicked(){if self.draft==self.active||confirm_delete("¿Reemplazar los cambios sin guardar por una copia importada?"){if let Some(p)=rfd::FileDialog::new().add_filter("JSON",&["json"]).pick_file(){match model::read_config(&p){Ok(c)=>{self.draft=c;self.event=0;self.block=0;self.message="Copia cargada como borrador. Revisa y guarda para aplicarla.".into();},Err(e)=>self.message=e}}}}
            });
            ui.label(RichText::new("Los archivos de audio permanecen en sus carpetas originales; las copias guardan sus rutas.").small().color(design::muted(ui)));
        });
    }
    fn history(&mut self,ui:&mut egui::Ui,s:&Snapshot){
        design::heading(ui,"Historial de emisiones","Consulta la actividad de la radio y detecta problemas de reproducción.");
        ui.horizontal_wrapped(|ui|{
            ui.add(egui::TextEdit::singleline(&mut self.history_query).hint_text("Buscar fecha, evento o canción...").desired_width(260.0));
            ui.checkbox(&mut self.history_errors,"Solo incidencias");
            if ui.button("Exportar historial completo").clicked(){if let Some(p)=rfd::FileDialog::new().set_file_name("emisiones.log").save_file(){self.message=match fs::copy(self.dir.join("emisiones.log"),p){Ok(_)=>"Historial exportado.".into(),Err(e)=>e.to_string()};}}
        });
        design::card(ui,|ui|{
            let rows:Vec<_>=s.history.iter().filter(|row|design::matches(&self.history_query,row)&&(!self.history_errors||is_incident(row))).collect();
            design::section(ui,&format!("{} REGISTROS VISIBLES · ÚLTIMOS 300",rows.len()));
            if rows.is_empty(){ui.label("No se encontraron registros con estos filtros.");}
            for row in rows{let color=if is_incident(row){design::danger(ui)}else{ui.visuals().text_color()};ui.label(RichText::new(row).monospace().size(13.0).color(color));ui.separator();}
        });
    }
}
impl eframe::App for Radio {
    fn update(&mut self,ctx:&egui::Context,_frame:&mut eframe::Frame){
        // Guard against an OS theme change or saved integration settings overriding our preference.
        let expected=if self.light{egui::Theme::Light}else{egui::Theme::Dark};
        if ctx.theme()!=expected||ctx.style().visuals.dark_mode==self.light {design::apply_theme(ctx,self.light);}
        if ctx.input_mut(|i|i.consume_key(egui::Modifiers::NONE,egui::Key::F8)){self.stop();}
        if ctx.input_mut(|i|i.consume_key(egui::Modifiers::CTRL,egui::Key::S)){self.save();}
        let snapshot=self.shared.lock().map(|s|s.clone()).unwrap_or_default();
        self.header(ctx,&snapshot);
        egui::TopBottomPanel::bottom("message").frame(design::panel_frame(ctx)).show(ctx,|ui|{
            ui.horizontal_wrapped(|ui|{
                if self.draft!=self.active{
                    ui.strong("Cambios sin guardar");
                    if ui.add(design::primary("Guardar y aplicar")).clicked(){self.save();}
                    if ui.button("Descartar").clicked()&&confirm_delete("¿Descartar los cambios sin guardar?"){self.discard();}
                    ui.separator();
                }else{ui.label(RichText::new("Programación guardada").small().color(design::good(ui)));}
                if !self.message.is_empty(){ui.label(&self.message);if ui.small_button("Cerrar").clicked(){self.message.clear();}}
            });
        });
        self.sidebar(ctx,&snapshot);
        egui::CentralPanel::default().frame(egui::Frame::central_panel(&ctx.style()).inner_margin(egui::Margin::same(18))).show(ctx,|ui|{
            egui::ScrollArea::vertical().id_salt(("main_scroll",self.page)).show(ui,|ui|{
                match self.page{Page::Studio=>self.studio(ui,&snapshot),Page::Events=>self.events(ui,&snapshot),Page::Music=>self.music(ui,&snapshot),Page::History=>self.history(ui,&snapshot),Page::Settings=>self.settings(ui,&snapshot)};
                ui.add_space(10.0);
            });
        });
        ctx.request_repaint_after(Duration::from_millis(200));
    }
}
fn confirm_delete(message:&str)->bool{
    rfd::MessageDialog::new().set_title("Radio Escolar").set_description(message).set_buttons(rfd::MessageButtons::YesNo).set_level(rfd::MessageLevel::Warning).show()==rfd::MessageDialogResult::Yes
}
fn is_incident(row:&str)->bool{["No emitido","Archivo omitido","Audio no disponible","No se pudo","Carpeta sin archivos","se omiten eventos vencidos"].iter().any(|s|row.contains(s))}
fn app_icon()->egui::IconData {
    let n=64u32;let mut rgba=Vec::with_capacity((n*n*4) as usize);
    for y in 0..n{for x in 0..n{
        let dx=x as f32-31.5;let dy=y as f32-31.5;let r=(dx*dx+dy*dy).sqrt();
        let white=r<4.0||(dx.abs()>5.0&&((r-15.0).abs()<2.0||(r-24.0).abs()<2.0)&&dy.abs()<dx.abs()*0.9);
        rgba.extend_from_slice(&if r>30.0{[0,0,0,0]}else if white{[255,255,255,255]}else{[32,95,184,255]});
    }}
    egui::IconData{rgba,width:n,height:n}
}
fn choose_audio()->Option<PathBuf>{rfd::FileDialog::new().add_filter("Audio",&FORMATS).pick_file()}
