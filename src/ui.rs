use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use crate::model::{Config, Event, DAYS, WORKDAYS};
use chrono::{Datelike, Duration, NaiveDateTime};

pub fn accent(ui: &egui::Ui) -> Color32 { if ui.visuals().dark_mode { Color32::from_rgb(102,180,255) } else { Color32::from_rgb(28,92,173) } }
pub fn good(ui: &egui::Ui) -> Color32 { if ui.visuals().dark_mode { Color32::from_rgb(88,210,161) } else { Color32::from_rgb(10,115,74) } }
pub fn danger(ui: &egui::Ui) -> Color32 { if ui.visuals().dark_mode { Color32::from_rgb(255,128,136) } else { Color32::from_rgb(169,36,51) } }
pub const PRIMARY: Color32 = Color32::from_rgb(32,95,184);
pub const STOP: Color32 = Color32::from_rgb(166,43,57);

pub fn apply_theme(ctx: &egui::Context, light: bool) {
    let mut style=egui::Style::default();
    let mut v=if light {egui::Visuals::light()} else {egui::Visuals::dark()};
    let (canvas,panel,card,border,button,hover,active,text,selection)=if light {
        (Color32::from_rgb(241,245,249),Color32::from_rgb(250,252,255),Color32::WHITE,Color32::from_rgb(213,221,232),Color32::from_rgb(233,239,247),Color32::from_rgb(215,229,246),Color32::from_rgb(199,219,243),Color32::from_rgb(26,39,56),Color32::from_rgb(204,225,250))
    } else {
        (Color32::from_rgb(15,21,32),Color32::from_rgb(21,29,43),Color32::from_rgb(26,37,53),Color32::from_rgb(48,62,80),Color32::from_rgb(37,50,68),Color32::from_rgb(47,67,91),Color32::from_rgb(52,79,111),Color32::from_rgb(231,239,248),Color32::from_rgb(39,75,121))
    };
    v.panel_fill=canvas;v.window_fill=card;v.faint_bg_color=panel;v.extreme_bg_color=panel;
    v.window_stroke=Stroke::new(1.0,border);
    v.widgets.noninteractive.bg_fill=card;
    v.widgets.noninteractive.bg_stroke=Stroke::new(1.0,border);
    v.widgets.noninteractive.fg_stroke=Stroke::new(1.0,text);
    v.widgets.inactive.bg_fill=button;
    v.widgets.inactive.weak_bg_fill=button;
    v.widgets.inactive.bg_stroke=Stroke::new(1.0,border);
    v.widgets.inactive.fg_stroke=Stroke::new(1.0,text);
    v.widgets.hovered.bg_fill=hover;
    v.widgets.hovered.weak_bg_fill=hover;
    v.widgets.hovered.fg_stroke=Stroke::new(1.0,text);
    v.widgets.active.bg_fill=active;
    v.widgets.active.weak_bg_fill=active;
    v.widgets.active.fg_stroke=Stroke::new(1.0,text);
    v.selection.bg_fill=selection;v.selection.stroke=Stroke::new(1.0,text);
    style.visuals=v;
    style.spacing.item_spacing=Vec2::new(10.0,9.0);
    style.spacing.button_padding=Vec2::new(10.0,7.0);
    style.spacing.interact_size=Vec2::new(40.0,34.0);
    style.spacing.slider_width=155.0;
    for (key,size) in [(egui::TextStyle::Body,15.0),(egui::TextStyle::Button,14.0),(egui::TextStyle::Small,12.0),(egui::TextStyle::Heading,25.0),(egui::TextStyle::Monospace,14.0)] {
        let family=if key==egui::TextStyle::Monospace {egui::FontFamily::Monospace} else {egui::FontFamily::Proportional};
        style.text_styles.insert(key,egui::FontId::new(size,family));
    }
    ctx.set_style(style);
}
pub fn card<R>(ui:&mut egui::Ui,body:impl FnOnce(&mut egui::Ui)->R)->R {
    let frame=egui::Frame::group(ui.style()).fill(ui.visuals().window_fill).inner_margin(egui::Margin::same(14)).corner_radius(egui::CornerRadius::same(10));
    frame.show(ui,|ui|{ui.set_min_width(ui.available_width());body(ui)}).inner
}
pub fn panel_frame(ctx:&egui::Context)->egui::Frame {
    egui::Frame::side_top_panel(&ctx.style()).fill(ctx.style().visuals.window_fill).inner_margin(egui::Margin::same(12))
}
pub fn heading(ui:&mut egui::Ui,title:&str,subtitle:&str) {ui.heading(title);ui.label(RichText::new(subtitle).weak());ui.add_space(4.0);}
pub fn section(ui:&mut egui::Ui,label:&str) {ui.label(RichText::new(label).strong().size(13.0).color(accent(ui)));}
pub fn primary(label:&str)->egui::Button<'_>{egui::Button::new(RichText::new(label).strong().color(Color32::WHITE)).fill(PRIMARY)}
pub fn destructive(label:&str)->egui::Button<'_>{egui::Button::new(RichText::new(label).strong().color(Color32::WHITE)).fill(STOP)}
pub fn metric(ui:&mut egui::Ui,label:&str,value:&str,detail:&str) {section(ui,label);ui.label(RichText::new(value).size(25.0).strong());ui.label(RichText::new(detail).small().weak());}
pub fn duration(seconds:u64)->String {let h=seconds/3600;let m=(seconds%3600)/60;let s=seconds%60;if h>0 {format!("{h:02}:{m:02}:{s:02}")} else {format!("{m:02}:{s:02}")}}
pub fn countdown(seconds:i64)->String {let s=seconds.max(0) as u64;if s>=86400 {format!("{} d  {}",s/86400,duration(s%86400))}else{duration(s)}}
pub fn upcoming(config:&Config,now:NaiveDateTime)->Vec<(NaiveDateTime,Event)> {
    let mut out=Vec::new();
    for day in 0..=7 {let date=now.date()+Duration::days(day);for e in config.events.iter().filter(|e|e.enabled && e.days[date.weekday().num_days_from_monday() as usize]) {if let Some(t)=crate::model::parse_time(&e.time){let when=date.and_time(t);if when>now {out.push((when,e.clone()));}}}}
    out.sort_by(|(a,e),(b,f)|a.cmp(b).then_with(||f.kind.priority().cmp(&e.kind.priority())));
    out
}
pub fn day_summary(days:&[bool;7])->String {if *days==WORKDAYS {return "Lunes a viernes".into();}if days.iter().all(|d|*d){return "Todos los días".into();}let s=days.iter().zip(DAYS).filter(|(on,_)|**on).map(|(_,d)|d).collect::<Vec<_>>().join(" · ");if s.is_empty(){"Sin días".into()}else{s}}
pub fn day_buttons(ui:&mut egui::Ui,days:&mut [bool;7]) {
    ui.horizontal_wrapped(|ui|{for(i,name)in DAYS.iter().enumerate(){if ui.selectable_label(days[i],*name).clicked(){days[i]=!days[i];}}});
    ui.horizontal_wrapped(|ui|{if ui.small_button("L–V").clicked(){*days=WORKDAYS;}if ui.small_button("Todos").clicked(){*days=[true;7];}if ui.small_button("Limpiar").clicked(){*days=[false;7];}});
}
pub fn day_filter(ui:&mut egui::Ui,day:&mut usize){ui.horizontal_wrapped(|ui|{ui.selectable_value(day,7,"Toda la semana");for (i,d) in DAYS.iter().enumerate(){ui.selectable_value(day,i,*d);}});}
pub fn matches(query:&str,text:&str)->bool{text.to_lowercase().contains(&query.trim().to_lowercase())}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]fn durations(){assert_eq!(duration(65),"01:05");assert_eq!(duration(3661),"01:01:01");assert_eq!(countdown(-2),"00:00");}
    #[test]fn weekly_next(){let now=NaiveDateTime::parse_from_str("2026-12-15 09:31:00","%Y-%m-%d %H:%M:%S").unwrap();let mut c=Config::default();let mut e=Event::new(crate::model::Kind::Class,"09:30");e.days=[false,true,false,false,false,false,false];c.events.push(e);let rows=upcoming(&c,now);assert_eq!(rows.len(),1);assert_eq!(rows[0].0.date().format("%Y-%m-%d").to_string(),"2026-12-22");}
}
