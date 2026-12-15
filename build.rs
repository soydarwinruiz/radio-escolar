use std::{env, fs, path::PathBuf};
fn main() {
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());
    let mut wav = Vec::new();
    let rate = 44100u32;
    let count = rate * 3 / 2;
    let bytes = count * 2;
    wav.extend(b"RIFF"); wav.extend((36+bytes).to_le_bytes()); wav.extend(b"WAVEfmt "); wav.extend(16u32.to_le_bytes());
    wav.extend(1u16.to_le_bytes()); wav.extend(1u16.to_le_bytes()); wav.extend(rate.to_le_bytes()); wav.extend((rate*2).to_le_bytes());
    wav.extend(2u16.to_le_bytes()); wav.extend(16u16.to_le_bytes()); wav.extend(b"data"); wav.extend(bytes.to_le_bytes());
    for i in 0..count {
        let t = i as f64/rate as f64;
        let f = [660.0,880.0,1050.0][(t*2.0) as usize];
        let p=t%0.5;
        let envelope=(p/0.02).min(1.0)*((0.45-p)/0.05).clamp(0.0,1.0);
        let angle=2.0*std::f64::consts::PI*f*t;
        let sample=((angle.sin()+0.18*(2.0*angle).sin())*11500.0*envelope) as i16;
        wav.extend(sample.to_le_bytes());
    }
    fs::write(out.join("timbre.wav"),wav).unwrap();
    #[cfg(windows)] {
        let n=64usize;let mut ico=vec![0,0,1,0,1,0,64,64,0,0,1,0,32,0];
        let size=(40+n*n*4+n*8) as u32;ico.extend(size.to_le_bytes());ico.extend(22u32.to_le_bytes());
        ico.extend(40u32.to_le_bytes());ico.extend((n as i32).to_le_bytes());ico.extend((2*n as i32).to_le_bytes());
        ico.extend(1u16.to_le_bytes());ico.extend(32u16.to_le_bytes());ico.extend([0u8;24]);
        for y in 0..n {for x in 0..n {
            let dx=x as f64-31.5;let dy=y as f64-31.5;let r=(dx*dx+dy*dy).sqrt();
            let white=r<4.0 || (dx.abs()>5.0 && ((r-15.0).abs()<2.0 || (r-24.0).abs()<2.0) && dy.abs()<dx.abs()*0.9);
            ico.extend(if r>30.0 {[0,0,0,0]} else if white {[255,255,255,255]} else {[245,150,60,255]});
        }}
        ico.extend(vec![0u8;n*8]);let p=out.join("radio.ico");fs::write(&p,ico).unwrap();
        let mut res=winresource::WindowsResource::new();res.set_icon(p.to_str().unwrap());res.set("ProductName","Radio Escolar");res.set("FileDescription","Automatizacion de radio escolar");res.compile().expect("No se pudo incorporar el icono");
    }
    println!("cargo:rerun-if-changed=build.rs");
}
