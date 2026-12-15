use eframe::egui::{self, Color32, RichText, Stroke, Vec2};
use crate::model::{Config, Event, DAYS, WORKDAYS};
use chrono::{Datelike, Duration, NaiveDateTime};

pub fn accent(ui: &egui::Ui) -> Color32 { if ui.visuals().dark_mode { Color32::from_rgb(102,180,255) } else { Color32::from_rgb(28,92,173) } }
pub fn good(ui: &egui::Ui) -> Color32 { if ui.visuals().dark_mode { Color32::from_rgb(88,210,161) } else { Color32::from_rgb(10,115,74) } }
pub fn danger(ui: &egui::Ui) -> Color32 { if ui.visuals().dark_mode { Color32::from_rgb(255,128,136) } else { Color32::from_rgb(169,36,51) } }
pub fn muted(ui:&egui::Ui)->Color32 {if ui.visuals().dark_mode{Color32::from_rgb(167,184,204)}else{Color32::from_rgb(79,96,116)}}
pub const PRIMARY: Color32 = Color32::from_rgb(32,95,184);
pub const STOP: Color32 = Color32::from_rgb(166,43,57);

fn theme_style(light:bool)->egui::Style {
    let mut style=egui::Style::default();
    let mut v=if light {egui::Visuals::light()} else {egui::Visuals::dark()};
    let (canvas,panel,card,border,button,hover,active,text,selection)=if light {
        (Color32::from_rgb(241,245,249),Color32::from_rgb(250,252,255),Color32::WHITE,Color32::from_rgb(213,221,232),Color32::from_rgb(233,239,247),Color32::from_rgb(215,229,246),Color32::from_rgb(199,219,243),Color32::from_rgb(26,39,56),Color32::from_rgb(204,225,250))
    } else {
        (Color32::from_rgb(15,21,32),Color32::from_rgb(21,29,43),Color32::from_rgb(26,37,53),Color32::from_rgb(48,62,80),Color32::from_rgb(37,50,68),Color32::from_rgb(47,67,91),Color32::from_rgb(52,79,111),Color32::from_rgb(231,239,248),Color32::from_rgb(39,75,121))
    };
    v.panel_fill=canvas;v.window_fill=card;v.faint_bg_color=panel;v.extreme_bg_color=panel;
    v.window_stroke=Stroke::new(1.0,border);
    v.widgets.noninteractive.weak_bg_fill=card;
    v.widgets.open.bg_fill=active;v.widgets.open.weak_bg_fill=active;v.widgets.open.fg_stroke=Stroke::new(1.0,text);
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
    v.widgets.noninteractive.corner_radius=egui::CornerRadius::same(12);
    for w in [&mut v.widgets.inactive,&mut v.widgets.hovered,&mut v.widgets.active,&mut v.widgets.open] {
        w.corner_radius=egui::CornerRadius::same(7);
        w.bg_stroke=Stroke::new(1.0,border);
        w.expansion=0.0;
    }
    v.slider_trailing_fill=true;
    style.visuals=v;
    style.spacing.item_spacing=Vec2::new(12.0,11.0);
    style.spacing.button_padding=Vec2::new(13.0,9.0);
    style.spacing.interact_size=Vec2::new(40.0,36.0);
    style.spacing.slider_width=155.0;
    for (key,size) in [(egui::TextStyle::Body,16.0),(egui::TextStyle::Button,15.0),(egui::TextStyle::Small,13.0),(egui::TextStyle::Heading,27.0),(egui::TextStyle::Monospace,15.0)] {
        let family=if key==egui::TextStyle::Monospace {egui::FontFamily::Monospace} else {egui::FontFamily::Proportional};
        style.text_styles.insert(key,egui::FontId::new(size,family));
    }
    style
}
pub fn apply_theme(ctx:&egui::Context, light:bool) {
    // egui 0.31 stores independent styles and follows the system theme by default.
    ctx.set_style_of(egui::Theme::Dark,theme_style(false));
    ctx.set_style_of(egui::Theme::Light,theme_style(true));
    ctx.set_theme(if light{egui::Theme::Light}else{egui::Theme::Dark});
    ctx.request_repaint();
}
pub fn card<R>(ui:&mut egui::Ui,body:impl FnOnce(&mut egui::Ui)->R)->R {
    let frame=egui::Frame::group(ui.style()).fill(ui.visuals().window_fill).inner_margin(egui::Margin::same(16)).corner_radius(egui::CornerRadius::same(12));
    frame.show(ui,|ui|{ui.set_min_width(ui.available_width());body(ui)}).inner
}
pub fn panel_frame(ctx:&egui::Context)->egui::Frame {
    egui::Frame::side_top_panel(&ctx.style()).fill(ctx.style().visuals.window_fill).inner_margin(egui::Margin::same(12))
}
pub fn heading(ui:&mut egui::Ui,title:&str,subtitle:&str) {ui.heading(title);ui.label(RichText::new(subtitle).color(muted(ui)));ui.add_space(4.0);}
pub fn section(ui:&mut egui::Ui,label:&str) {ui.label(RichText::new(label).strong().size(13.0).color(accent(ui)));}
pub fn primary(label:&str)->egui::Button<'_>{egui::Button::new(RichText::new(label).strong().color(Color32::WHITE)).fill(PRIMARY).min_size(Vec2::new(0.0,38.0))}
pub fn destructive(label:&str)->egui::Button<'_>{egui::Button::new(RichText::new(label).strong().color(Color32::WHITE)).fill(STOP).min_size(Vec2::new(136.0,42.0))}
pub fn metric(ui:&mut egui::Ui,label:&str,value:&str,detail:&str) {section(ui,label);ui.label(RichText::new(value).size(25.0).strong());ui.label(RichText::new(detail).small().color(muted(ui)));}

#[derive(Clone,Copy)]
pub enum Icon { Radio, Calendar, Music, History, Settings, Sun, Moon, Bell, Play, Pause, Next, Stop }
pub fn draw_icon(p:&egui::Painter,c:egui::Pos2,icon:Icon,color:Color32){
    let stroke=Stroke::new(1.7,color);
    let pt=|x:f32,y:f32|c+Vec2::new(x,y);
    let line=|a:(f32,f32),b:(f32,f32)|{p.line_segment([pt(a.0,a.1),pt(b.0,b.1)],stroke);};
    let circle=|x:f32,y:f32,r:f32|{p.circle_stroke(pt(x,y),r,stroke);};
    let rect=|x:f32,y:f32,w:f32,h:f32|{p.rect_stroke(egui::Rect::from_min_size(pt(x,y),Vec2::new(w,h)),egui::CornerRadius::same(2),stroke,egui::StrokeKind::Inside);};
    match icon{
        Icon::Radio=>{p.circle_filled(c,2.2,color);for r in [5.5_f32,9.0]{for side in [-1.0_f32,1.0]{let points=(-4..=4).map(|i|{let a=i as f32*0.17;pt(side*r*a.cos(),r*a.sin())}).collect();p.add(egui::Shape::line(points,stroke));}}},
        Icon::Calendar=>{rect(-9.0,-7.0,18.0,16.0);line((-9.0,-2.0),(9.0,-2.0));line((-4.0,-10.0),(-4.0,-4.0));line((4.0,-10.0),(4.0,-4.0));p.circle_filled(pt(-4.0,3.0),1.2,color);p.circle_filled(pt(2.0,3.0),1.2,color);},
        Icon::Music=>{circle(-5.0,6.0,3.2);circle(6.0,3.5,3.2);line((-1.8,6.0),(-1.8,-7.0));line((9.0,3.5),(9.0,-9.0));line((-1.8,-7.0),(9.0,-9.0));},
        Icon::History=>{circle(0.0,0.0,9.0);line((0.0,-5.0),(0.0,0.0));line((0.0,0.0),(4.0,3.0));},
        Icon::Settings=>{circle(0.0,0.0,6.0);circle(0.0,0.0,2.2);for i in 0..8{let a=i as f32*std::f32::consts::TAU/8.0;line((6.0*a.cos(),6.0*a.sin()),(9.0*a.cos(),9.0*a.sin()));}},
        Icon::Sun=>{circle(0.0,0.0,4.5);for i in 0..8{let a=i as f32*std::f32::consts::TAU/8.0;line((6.8*a.cos(),6.8*a.sin()),(9.7*a.cos(),9.7*a.sin()));}},
        Icon::Moon=>{let pts=(0..=24).map(|i|{let a=(-60.0+i as f32*300.0/24.0).to_radians();pt(8.0*a.cos(),8.0*a.sin())}).collect();p.add(egui::Shape::line(pts,stroke));line((4.0,-6.9),(1.0,-2.0));line((1.0,-2.0),(4.0,3.0));line((4.0,3.0),( -4.0,6.9));},
        Icon::Bell=>{let pts=vec![pt(-8.0,5.0),pt(-6.0,2.0),pt(-6.0,-3.0),pt(-4.0,-7.0),pt(0.0,-9.0),pt(4.0,-7.0),pt(6.0,-3.0),pt(6.0,2.0),pt(8.0,5.0),pt(-8.0,5.0)];p.add(egui::Shape::line(pts,stroke));line((-2.0,8.0),(2.0,8.0));},
        Icon::Play=>{p.add(egui::Shape::convex_polygon(vec![pt(-4.5,-8.0),pt(8.0,0.0),pt(-4.5,8.0)],color,Stroke::NONE));},
        Icon::Pause=>{for x in [-6.0,2.0]{p.rect_filled(egui::Rect::from_min_size(pt(x,-8.0),Vec2::new(4.0,16.0)),1.0,color);}},
        Icon::Next=>{p.add(egui::Shape::convex_polygon(vec![pt(-8.0,-7.0),pt(3.0,0.0),pt(-8.0,7.0)],color,Stroke::NONE));line((6.0,-8.0),(6.0,8.0));},
        Icon::Stop=>{p.rect_filled(egui::Rect::from_center_size(c,Vec2::splat(13.0)),2.0,color);},
    }
}
pub fn icon_mark(ui:&mut egui::Ui,icon:Icon,color:Color32,size:f32){
    let (r,_)=ui.allocate_exact_size(Vec2::splat(size),egui::Sense::hover());
    draw_icon(ui.painter(),r.center(),icon,color);
}
// Keep native egui button interaction, keyboard focus and accessibility labels.
// A reserved leading area holds a consistent vector icon.
pub fn icon_button(ui:&mut egui::Ui,icon:Icon,label:&str,selected:bool,full:bool,enabled:bool,fill:Option<Color32>)->egui::Response{
    let width=if full{ui.available_width()}else{(label.chars().count() as f32*8.1+52.0).max(104.0)};
    let foreground=if selected||fill.is_some(){Color32::WHITE}else{ui.visuals().text_color()};
    let text=RichText::new(format!("      {label}")).color(foreground).size(15.0);
    let mut b=egui::Button::new(text).min_size(Vec2::new(width,42.0));
    if let Some(bg)=fill.or(if selected{Some(PRIMARY)}else{None}){b=b.fill(bg);}
    let response=ui.add_enabled(enabled,b);
    let icon_color=if enabled{foreground}else{muted(ui)};
    let text_width=ui.painter().layout_no_wrap(label.into(),egui::FontId::proportional(15.0),foreground).size().x;
    let x=response.rect.center().x-text_width/2.0-12.0;
    draw_icon(ui.painter(),egui::pos2(x,response.rect.center().y),icon,icon_color);
    response
}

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
    #[test] fn explicit_theme_selection(){
        let ctx=egui::Context::default();
        apply_theme(&ctx,false);
        assert_eq!(ctx.theme(),egui::Theme::Dark);
        assert!(ctx.style().visuals.dark_mode);
        assert_eq!(ctx.style().visuals.panel_fill,Color32::from_rgb(15,21,32));
        assert_eq!(ctx.style().spacing.interact_size.y,36.0);
        apply_theme(&ctx,true);
        assert_eq!(ctx.theme(),egui::Theme::Light);
        assert!(!ctx.style().visuals.dark_mode);
        assert_eq!(ctx.style().visuals.panel_fill,Color32::from_rgb(241,245,249));
        assert!(ctx.style_of(egui::Theme::Dark).visuals.dark_mode);
    }
    #[test]fn durations(){assert_eq!(duration(65),"01:05");assert_eq!(duration(3661),"01:01:01");assert_eq!(countdown(-2),"00:00");}
    #[test]fn weekly_next(){let now=NaiveDateTime::parse_from_str("2026-12-15 09:31:00","%Y-%m-%d %H:%M:%S").unwrap();let mut c=Config::default();let mut e=Event::new(crate::model::Kind::Class,"09:30");e.days=[false,true,false,false,false,false,false];c.events.push(e);let rows=upcoming(&c,now);assert_eq!(rows.len(),1);assert_eq!(rows[0].0.date().format("%Y-%m-%d").to_string(),"2026-12-22");}
}
