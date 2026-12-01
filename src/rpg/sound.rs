//! Reproductor de audio del RPG (ticket 056): carga los temas y efectos de `music.rs` como WAV en memoria y los toca
//! con macroquad.
//!
//! - **Temas:** cada cuadro recibe el tema de la zona. El `Mixer` decide los volúmenes del fundido cruzado y aquí
//!   se aplican. Los dos temas del fundido suenan a la vez, en bucle, y los demás se detienen.
//! - **Efectos:** los pide el mundo (`World::sfx`) y se tocan una vez.
//! - **Silencio:** M lo activa y lo quita; se guarda en las opciones.

use macroquad::audio::{load_sound_from_bytes, play_sound, set_sound_volume, stop_sound, PlaySoundParams, Sound};

use super::music::{self, Mixer, Sfx, ThemeId, RATE};

/// Volumen de la música y de los efectos.
const MUSIC: f32 = 0.32;
const EFFECTS: f32 = 0.45;

fn wav(samples: &[f32]) -> Vec<u8> {
    let data_len = (samples.len() * 2) as u32;
    let mut v = Vec::with_capacity(44 + data_len as usize);
    v.extend_from_slice(b"RIFF");
    v.extend_from_slice(&(36 + data_len).to_le_bytes());
    v.extend_from_slice(b"WAVEfmt ");
    v.extend_from_slice(&16u32.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&1u16.to_le_bytes());
    v.extend_from_slice(&RATE.to_le_bytes());
    v.extend_from_slice(&(RATE * 2).to_le_bytes());
    v.extend_from_slice(&2u16.to_le_bytes());
    v.extend_from_slice(&16u16.to_le_bytes());
    v.extend_from_slice(b"data");
    v.extend_from_slice(&data_len.to_le_bytes());
    for s in samples {
        v.extend_from_slice(&((s.clamp(-1.0, 1.0) * 32767.0) as i16).to_le_bytes());
    }
    v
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

pub struct RpgAudio {
    themes: Vec<(ThemeId, Sound)>,
    effects: Vec<(Sfx, Sound)>,
    mixer: Mixer,
    playing: Vec<ThemeId>,
    pub muted: bool,
}

impl RpgAudio {
    pub async fn new(muted: bool) -> RpgAudio {
        let mut themes = Vec::new();
        for t in music::THEMES {
            if let Some(s) = load(&music::synth(t), &format!("{t:?}")).await {
                themes.push((t, s));
            }
        }
        let mut effects = Vec::new();
        for s in music::SFX {
            if let Some(x) = load(&music::sfx(s), &format!("{s:?}")).await {
                effects.push((s, x));
            }
        }
        RpgAudio { themes, effects, mixer: Mixer::default(), playing: Vec::new(), muted }
    }

    fn theme(&self, t: ThemeId) -> Option<&Sound> {
        self.themes.iter().find(|x| x.0 == t).map(|x| &x.1)
    }

    /// Un cuadro: el tema que toca y el fundido.
    pub fn update(&mut self, want: ThemeId, dt: f32) {
        self.mixer.want(want);
        self.mixer.step(dt);
        let vols = self.mixer.volumes();
        // detener lo que ya no suena
        for t in self.playing.clone() {
            if !vols.iter().any(|v| v.0 == t) {
                if let Some(s) = self.theme(t) {
                    stop_sound(s);
                }
                self.playing.retain(|x| *x != t);
            }
        }
        for (t, v) in vols {
            let Some(s) = self.theme(t) else { continue };
            let vol = if self.muted { 0.0 } else { v * MUSIC };
            if !self.playing.contains(&t) {
                play_sound(s, PlaySoundParams { looped: true, volume: vol });
                self.playing.push(t);
            } else {
                set_sound_volume(s, vol);
            }
        }
    }

    pub fn play(&self, s: Sfx) {
        if self.muted {
            return;
        }
        if let Some((_, x)) = self.effects.iter().find(|e| e.0 == s) {
            play_sound(x, PlaySoundParams { looped: false, volume: EFFECTS });
        }
    }

    pub fn toggle_mute(&mut self) {
        self.muted = !self.muted;
    }
}
