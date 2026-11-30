//! Efectos y música sintetizados al arrancar (WAV en memoria), sin archivos externos.

use macroquad::audio::{load_sound_from_bytes, play_sound, stop_sound, PlaySoundParams, Sound};

const RATE: u32 = 22050;

#[derive(Clone, Copy)]
pub enum Sfx {
    Jump = 0,
    Swing,
    Hit,
    Hurt,
    Pickup,
    LevelUp,
    Shoot,
    Explode,
    Dash,
    Shield,
    Altar,
    Roar,
}

const SFX_COUNT: usize = 12;

pub struct Audio {
    sounds: Vec<Option<Sound>>,
    music: Option<Sound>,
    pub muted: bool,
    music_on: bool,
}

fn gen(dur: f32, mut f: impl FnMut(f32) -> f32) -> Vec<f32> {
    let n = (dur * RATE as f32) as usize;
    (0..n).map(|i| f(i as f32 / RATE as f32)).collect()
}

struct Rng(u32);
impl Rng {
    fn next(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
}

fn sq(ph: f32) -> f32 {
    if ph.fract() < 0.5 {
        1.0
    } else {
        -1.0
    }
}

/// Barrido de frecuencia f0->f1 con onda cuadrada (o seno) y envolvente decreciente.
fn sweep(dur: f32, f0: f32, f1: f32, square: bool, vol: f32) -> Vec<f32> {
    let mut ph = 0.0f32;
    gen(dur, |t| {
        let k = t / dur;
        let fr = f0 + (f1 - f0) * k;
        ph += fr / RATE as f32;
        let w = if square { sq(ph) * 0.6 } else { (ph * std::f32::consts::TAU).sin() };
        w * vol * (1.0 - k).powi(2)
    })
}

fn noise(dur: f32, vol: f32, seed: u32) -> Vec<f32> {
    let mut r = Rng(seed);
    let mut lp = 0.0;
    gen(dur, |t| {
        let k = t / dur;
        lp += (r.next() - lp) * 0.35;
        lp * vol * (1.0 - k).powi(2)
    })
}

fn add(a: &mut Vec<f32>, b: &[f32], at: usize) {
    if a.len() < at + b.len() {
        a.resize(at + b.len(), 0.0);
    }
    for (i, s) in b.iter().enumerate() {
        a[at + i] += s;
    }
}

fn notes(freqs: &[f32], each: f32, vol: f32) -> Vec<f32> {
    let mut out = Vec::new();
    for (i, f) in freqs.iter().enumerate() {
        add(&mut out, &sweep(each * 1.5, *f, *f, true, vol), (i as f32 * each * RATE as f32) as usize);
    }
    out
}

fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + data_len as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes()); // PCM
    v.extend_from_slice(&1u16.to_le_bytes()); // mono
    v.extend_from_slice(&RATE.to_le_bytes());
    v.extend_from_slice(&(RATE * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        let x = (s.clamp(-1.0, 1.0) * 32767.0) as i16;
        v.extend_from_slice(&x.to_le_bytes());
    }
    v
}

fn music() -> Vec<f32> {
    // Pentatónica menor en La: flauta de barro + huéhuetl + sonaja.
    let scale = [220.0, 261.63, 293.66, 329.63, 392.0, 440.0, 523.25];
    let mel: [i32; 64] = [
        0, -1, 2, 3, 4, -1, 3, 2, 0, -1, -1, 2, 3, -1, -1, -1, //
        4, -1, 5, 4, 3, -1, 2, 3, 2, -1, 0, -1, 0, -1, -1, -1, //
        5, -1, 6, 5, 4, -1, 3, 4, 5, -1, -1, 4, 3, -1, 2, -1, //
        3, -1, 2, 0, 2, -1, 3, 2, 0, -1, -1, -1, 0, -1, -1, -1,
    ];
    let eighth = 60.0 / 104.0 / 2.0;
    let total = eighth * mel.len() as f32;
    let n = (total * RATE as f32) as usize;
    let mut out = vec![0.0f32; n];
    let mut rng = Rng(12345);
    for (i, d) in mel.iter().enumerate() {
        let start = (i as f32 * eighth * RATE as f32) as usize;
        // tambor en cada negra, acento en tiempos 1 y 3
        if i % 2 == 0 {
            let acc = if i % 8 == 0 || i % 8 == 4 { 0.55 } else { 0.3 };
            let mut ph = 0.0f32;
            let dur = 0.22;
            let drum = gen(dur, |t| {
                let k = t / dur;
                ph += (95.0 - 45.0 * k) / RATE as f32;
                (ph * std::f32::consts::TAU).sin() * acc * (1.0 - k).powi(3)
            });
            add(&mut out, &drum, start);
        }
        // sonaja (ayoyotes)
        let shaker: Vec<f32> = gen(0.05, |t| rng.next() * 0.06 * (1.0 - t / 0.05));
        add(&mut out, &shaker, start);
        if *d >= 0 {
            let f = scale[*d as usize] * 2.0;
            let len = eighth * 1.9;
            let mut ph = 0.0f32;
            let flute = gen(len, |t| {
                let att = (t / 0.03).min(1.0);
                let rel = (1.0 - t / len).max(0.0);
                let vib = 1.0 + (t * 30.0).sin() * 0.006;
                ph += f * vib / RATE as f32;
                let s = (ph * std::f32::consts::TAU).sin() + 0.25 * (ph * 2.0 * std::f32::consts::TAU).sin();
                s * 0.16 * att * rel
            });
            add(&mut out, &flute, start);
        }
    }
    out.truncate(n);
    out
}

async fn load(samples: &[f32], name: &str) -> Option<Sound> {
    match load_sound_from_bytes(&wav(samples)).await {
        Ok(s) => Some(s),
        Err(e) => {
            eprintln!("[audio] no se pudo cargar '{name}': {e:?}. El juego sigue sin ese sonido.");
            None
        }
    }
}

impl Audio {
    pub async fn new() -> Self {
        let mut jump = sweep(0.12, 260.0, 560.0, true, 0.25);
        jump.truncate((0.12 * RATE as f32) as usize);
        let defs: [(Vec<f32>, &str); SFX_COUNT] = [
            (jump, "jump"),
            (noise(0.09, 0.5, 7), "swing"),
            ({
                let mut v = sweep(0.1, 160.0, 90.0, true, 0.35);
                add(&mut v, &noise(0.08, 0.4, 3), 0);
                v
            }, "hit"),
            (sweep(0.3, 420.0, 90.0, true, 0.35), "hurt"),
            (notes(&[660.0, 990.0], 0.06, 0.22), "pickup"),
            (notes(&[440.0, 554.0, 659.0, 880.0], 0.08, 0.22), "levelup"),
            (sweep(0.16, 900.0, 300.0, true, 0.2), "shoot"),
            (noise(0.45, 0.8, 11), "explode"),
            (noise(0.18, 0.35, 5), "dash"),
            (sweep(0.25, 700.0, 1200.0, false, 0.35), "shield"),
            (notes(&[392.0, 523.0, 659.0], 0.1, 0.2), "altar"),
            ({
                let mut v = sweep(0.8, 120.0, 50.0, true, 0.4);
                add(&mut v, &noise(0.8, 0.5, 9), 0);
                v
            }, "roar"),
        ];
        let mut sounds = Vec::with_capacity(SFX_COUNT);
        for (s, name) in defs.iter() {
            sounds.push(load(s, name).await);
        }
        let music = load(&music(), "music").await;
        Audio { sounds, music, muted: false, music_on: false }
    }

    pub fn play(&self, s: Sfx) {
        if self.muted {
            return;
        }
        if let Some(snd) = &self.sounds[s as usize] {
            play_sound(snd, PlaySoundParams { looped: false, volume: 0.45 });
        }
    }

    pub fn start_music(&mut self) {
        if self.music_on || self.muted {
            return;
        }
        if let Some(m) = &self.music {
            play_sound(m, PlaySoundParams { looped: true, volume: 0.35 });
            self.music_on = true;
        }
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
        if self.muted {
            if let Some(m) = &self.music {
                stop_sound(m);
            }
            self.music_on = false;
        } else {
            self.start_music();
        }
    }
}
