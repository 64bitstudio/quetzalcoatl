//! Música y sonidos del RPG (ticket 056, H7 de `docs/definiciones/rpg-cenital.md`).
//!
//! Todo es procedural y puro (se puede probar sin tarjeta de sonido). El reproductor está en `sound.rs`.
//!
//! - **Temas:** uno por región de superficie, tres por la hondura del Mictlán, uno para los guardianes y uno por
//!   jefe mayor.
//!   - Cada tema tiene escala pentatónica, tempo, instrumento principal, dron, tambores y sonajas.
//!   - La melodía se compone con una semilla fija en frases A A' B A.
//!   - Instrumentos: flauta de barro, ocarina, marimba, caracol, huéhuetl, teponaztli y ayoyotes.
//! - **Asignación (`theme_for`):** a cada zona le toca un tema según su id, su bioma y si es la sala de un guardián.
//! - **Mezcla (`Mixer`):** al cambiar de tema, el nuevo sube mientras el anterior baja, en `FADE` segundos. Los
//!   volúmenes suman siempre 1, así que no hay silencio ni corte al cambiar de zona.
//! - **Efectos:** golpes, esquivas, nivel, altar y rugido de jefe, más los sonidos que piden las escenas (`campana`,
//!   `viento`, `tambor`, `caracol`).

use std::f32::consts::TAU;

use super::zone::Zone;

pub const RATE: u32 = 22050;
/// Segundos del fundido cruzado entre temas.
pub const FADE: f32 = 1.2;

#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum ThemeId {
    Tamoanchan,
    Tollan,
    Tlalocan,
    Teotihuacan,
    MictlanAlto,
    MictlanMedio,
    MictlanHondo,
    Guardian,
    Tezcatlipoca,
    Itzpapalotl,
    Mictlantecuhtli,
}

pub const THEMES: [ThemeId; 11] = [
    ThemeId::Tamoanchan,
    ThemeId::Tollan,
    ThemeId::Tlalocan,
    ThemeId::Teotihuacan,
    ThemeId::MictlanAlto,
    ThemeId::MictlanMedio,
    ThemeId::MictlanHondo,
    ThemeId::Guardian,
    ThemeId::Tezcatlipoca,
    ThemeId::Itzpapalotl,
    ThemeId::Mictlantecuhtli,
];

/// Tema de una zona.
pub fn theme_for(z: &Zone) -> ThemeId {
    if let Some((level, _)) = super::rooms::parse_room_id(&z.id) {
        if z.guardian {
            return match super::guardian::of_level(level) {
                Some(super::foe::FoeKind::Tezcatlipoca) => ThemeId::Tezcatlipoca,
                Some(super::foe::FoeKind::Itzpapalotl) => ThemeId::Itzpapalotl,
                Some(super::foe::FoeKind::Mictlantecuhtli) => ThemeId::Mictlantecuhtli,
                _ => ThemeId::Guardian,
            };
        }
        return match level {
            1..=3 => ThemeId::MictlanAlto,
            4..=6 => ThemeId::MictlanMedio,
            _ => ThemeId::MictlanHondo,
        };
    }
    match z.id.as_str() {
        // el mundo abierto (067): el tema de la cuenca (regiones.ron); la música por región llega con su audio
        "mundo" => ThemeId::Tamoanchan,
        // las salas de prueba suenan como el Mictlán; lo demás de la superficie, como la cuenca
        _ if z.biome.starts_with("mictlan") || z.dungeon => ThemeId::MictlanAlto,
        _ => ThemeId::Tamoanchan,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Lead {
    Flauta,
    Ocarina,
    Marimba,
}

/// Receta de un tema.
#[derive(Clone, Copy, Debug)]
pub struct Spec {
    /// Frecuencia de la tónica y los intervalos (semitonos) de la escala pentatónica.
    pub root: f32,
    pub scale: [i32; 5],
    pub bpm: f32,
    pub lead: Lead,
    /// Dron grave (caracol) con este volumen, si hay.
    pub drone: f32,
    /// Huéhuetl: 0 nada, 1 cada blanca, 2 cada negra, 3 corcheas con acentos.
    pub drums: u8,
    /// Teponaztli (dos tonos) cada tantas corcheas (0: no).
    pub tepo: u8,
    /// Ayoyotes (sonaja): volumen.
    pub rattle: f32,
    /// Probabilidad de silencio en la melodía.
    pub rest: f32,
    pub seed: u32,
}

const MAJ: [i32; 5] = [0, 2, 4, 7, 9];
const MIN: [i32; 5] = [0, 3, 5, 7, 10];
const EGY: [i32; 5] = [0, 2, 5, 7, 10];

pub fn spec(t: ThemeId) -> Spec {
    let s = |root, scale, bpm, lead, drone, drums, tepo, rattle, rest, seed| Spec { root, scale, bpm, lead, drone, drums, tepo, rattle, rest, seed };
    match t {
        ThemeId::Tamoanchan => s(262.0, MAJ, 104.0, Lead::Flauta, 0.0, 2, 0, 0.05, 0.25, 11),
        ThemeId::Tollan => s(220.0, MIN, 84.0, Lead::Ocarina, 0.06, 1, 8, 0.0, 0.35, 23),
        ThemeId::Tlalocan => s(294.0, EGY, 96.0, Lead::Marimba, 0.0, 1, 4, 0.09, 0.2, 37),
        ThemeId::Teotihuacan => s(165.0, MIN, 80.0, Lead::Flauta, 0.1, 2, 0, 0.03, 0.3, 41),
        ThemeId::MictlanAlto => s(110.0, MIN, 76.0, Lead::Ocarina, 0.08, 1, 0, 0.0, 0.45, 53),
        ThemeId::MictlanMedio => s(123.0, EGY, 88.0, Lead::Flauta, 0.07, 1, 6, 0.03, 0.4, 67),
        ThemeId::MictlanHondo => s(65.0, MIN, 64.0, Lead::Ocarina, 0.12, 0, 0, 0.0, 0.6, 71),
        ThemeId::Guardian => s(147.0, MIN, 132.0, Lead::Flauta, 0.05, 3, 4, 0.05, 0.15, 83),
        ThemeId::Tezcatlipoca => s(165.0, EGY, 126.0, Lead::Ocarina, 0.06, 3, 2, 0.04, 0.15, 97),
        ThemeId::Itzpapalotl => s(330.0, MIN, 120.0, Lead::Flauta, 0.04, 3, 3, 0.1, 0.15, 101),
        ThemeId::Mictlantecuhtli => s(82.0, MIN, 110.0, Lead::Ocarina, 0.12, 3, 4, 0.03, 0.2, 113),
    }
}

/// Generador pseudoaleatorio pequeño y determinista.
struct Rng(u32);
impl Rng {
    fn next(&mut self) -> u32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        self.0
    }
    fn unit(&mut self) -> f32 {
        (self.next() % 10_000) as f32 / 10_000.0
    }
}

fn gen(dur: f32, mut f: impl FnMut(f32) -> f32) -> Vec<f32> {
    let n = (dur * RATE as f32) as usize;
    (0..n).map(|i| f(i as f32 / RATE as f32)).collect()
}

fn add(a: &mut [f32], b: &[f32], at: usize) {
    for (i, v) in b.iter().enumerate() {
        if let Some(x) = a.get_mut(at + i) {
            *x += *v;
        }
    }
}

/// Una nota del instrumento principal.
fn lead_note(lead: Lead, f: f32, len: f32, vol: f32, noise: &mut Rng) -> Vec<f32> {
    let mut ph = 0.0f32;
    gen(len, |t| {
        let att = (t / 0.025).min(1.0);
        match lead {
            Lead::Flauta => {
                let rel = (1.0 - t / len).max(0.0);
                ph += f * (1.0 + (t * 30.0).sin() * 0.006) / RATE as f32;
                ((ph * TAU).sin() + 0.25 * (ph * 2.0 * TAU).sin()) * vol * att * rel
            }
            Lead::Ocarina => {
                // más redonda, con aire
                let rel = (1.0 - t / len).max(0.0).sqrt();
                ph += f * (1.0 + (t * 22.0).sin() * 0.01) / RATE as f32;
                let breath = (noise.unit() - 0.5) * 0.08;
                ((ph * TAU).sin() + breath) * vol * att * rel
            }
            Lead::Marimba => {
                // golpe que se apaga, con el armónico de madera
                ph += f / RATE as f32;
                let env = (-t * 7.0).exp();
                ((ph * TAU).sin() + 0.3 * (ph * 4.0 * TAU).sin() * (-t * 20.0).exp()) * vol * 1.3 * att * env
            }
        }
    })
}

fn drum(low: f32, high: f32, dur: f32, vol: f32) -> Vec<f32> {
    let mut ph = 0.0f32;
    gen(dur, |t| {
        let k = t / dur;
        ph += (high - (high - low) * k) / RATE as f32;
        (ph * TAU).sin() * vol * (1.0 - k).powi(3)
    })
}

fn rattle(dur: f32, vol: f32, rng: &mut Rng) -> Vec<f32> {
    gen(dur, |t| (rng.unit() * 2.0 - 1.0) * vol * (1.0 - t / dur))
}

/// La melodía: 64 corcheas en frases A A' B A (índices de la escala, -1 = silencio; 5+ = octava arriba).
pub fn melody(sp: &Spec) -> Vec<i32> {
    let mut r = Rng(sp.seed.wrapping_mul(2_654_435_761) | 1);
    let mut phrase = |end_on_root: bool| -> Vec<i32> {
        let mut v = Vec::with_capacity(16);
        let mut d = 2 + (r.next() % 3) as i32;
        for i in 0..16 {
            if i > 0 && r.unit() < sp.rest {
                v.push(-1);
                continue;
            }
            d = (d + [-2, -1, -1, 1, 1, 2][(r.next() % 6) as usize]).clamp(0, 7);
            v.push(d);
        }
        if end_on_root {
            v[14] = 0;
            v[15] = -1;
        }
        v
    };
    let a = phrase(true);
    let mut a2 = a.clone();
    a2[6] = (a2[6].max(0) + 1).min(7);
    a2[12] = (a2[12].max(0) + 2).min(7);
    let b = phrase(false);
    [a.clone(), a2, b, a].concat()
}

fn freq(sp: &Spec, d: i32) -> f32 {
    let oct = d / 5;
    let semis = sp.scale[(d % 5) as usize] + 12 * oct;
    sp.root * 2f32.powf(semis as f32 / 12.0)
}

/// Sintetiza el tema completo (un ciclo que se repite sin costura).
pub fn synth(t: ThemeId) -> Vec<f32> {
    let sp = spec(t);
    let mel = melody(&sp);
    let eighth = 60.0 / sp.bpm / 2.0;
    let n = (eighth * mel.len() as f32 * RATE as f32) as usize;
    let mut out = vec![0.0f32; n];
    let mut rng = Rng(sp.seed ^ 0x9e37_79b9);
    let at = |i: usize| (i as f32 * eighth * RATE as f32) as usize;
    for (i, &d) in mel.iter().enumerate() {
        // huéhuetl
        let hit = match sp.drums {
            1 => i.is_multiple_of(4),
            2 => i.is_multiple_of(2),
            3 => true,
            _ => false,
        };
        if hit {
            let acc = if i.is_multiple_of(8) { 0.5 } else if i.is_multiple_of(4) { 0.36 } else { 0.18 };
            add(&mut out, &drum(48.0, 100.0, 0.22, acc), at(i));
        }
        // teponaztli: dos tonos de madera
        if sp.tepo > 0 && i.is_multiple_of(sp.tepo as usize) {
            let f = if (i / sp.tepo as usize).is_multiple_of(2) { 330.0 } else { 247.0 };
            add(&mut out, &drum(f * 0.9, f, 0.12, 0.16), at(i));
        }
        if sp.rattle > 0.0 {
            add(&mut out, &rattle(0.05, sp.rattle, &mut rng), at(i));
        }
        if d >= 0 {
            let len = eighth * if sp.lead == Lead::Marimba { 2.5 } else { 1.9 };
            add(&mut out, &lead_note(sp.lead, freq(&sp, d) * 2.0, len, 0.15, &mut rng), at(i));
        }
    }
    // dron del caracol, que respira con el compás (continuo: el ciclo se repite sin costura)
    if sp.drone > 0.0 {
        let total = n as f32 / RATE as f32;
        let cycles = (total * sp.root / 2.0).round().max(1.0);
        let f = cycles / total;
        for (i, x) in out.iter_mut().enumerate() {
            let t = i as f32 / RATE as f32;
            let swell = 0.75 + 0.25 * (TAU * t / total * 4.0).sin();
            *x += ((TAU * f * t).sin() + 0.4 * (TAU * 2.0 * f * t).sin()) * sp.drone * swell;
        }
    }
    for x in out.iter_mut() {
        *x = x.clamp(-1.0, 1.0);
    }
    out
}

/// Efectos del RPG.
#[derive(Clone, Copy, PartialEq, Eq, Debug, PartialOrd, Ord)]
pub enum Sfx {
    Swing,
    Hit,
    Hurt,
    Dodge,
    Perfect,
    LevelUp,
    Pickup,
    Altar,
    Roar,
    Campana,
    Viento,
    Tambor,
    Caracol,
}

pub const SFX: [Sfx; 13] = [Sfx::Swing, Sfx::Hit, Sfx::Hurt, Sfx::Dodge, Sfx::Perfect, Sfx::LevelUp, Sfx::Pickup, Sfx::Altar, Sfx::Roar, Sfx::Campana, Sfx::Viento, Sfx::Tambor, Sfx::Caracol];

impl Sfx {
    /// El sonido que pide una escena (`Sonido("...")`).
    pub fn of_scene(id: &str) -> Option<Sfx> {
        match id {
            "campana" => Some(Sfx::Campana),
            "viento" => Some(Sfx::Viento),
            "tambor" => Some(Sfx::Tambor),
            "caracol" => Some(Sfx::Caracol),
            _ => None,
        }
    }
}

fn sweep(dur: f32, f0: f32, f1: f32, vol: f32) -> Vec<f32> {
    let mut ph = 0.0f32;
    gen(dur, |t| {
        let k = t / dur;
        ph += (f0 + (f1 - f0) * k) / RATE as f32;
        (ph * TAU).sin() * vol * (1.0 - k)
    })
}

fn noise(dur: f32, vol: f32, seed: u32, decay: f32) -> Vec<f32> {
    let mut r = Rng(seed | 1);
    gen(dur, |t| (r.unit() * 2.0 - 1.0) * vol * (-t * decay).exp())
}

fn notes(fs: &[f32], each: f32, vol: f32) -> Vec<f32> {
    let mut out = vec![0.0; ((each * fs.len() as f32 + each) * RATE as f32) as usize];
    let mut r = Rng(5);
    for (i, f) in fs.iter().enumerate() {
        add(&mut out, &lead_note(Lead::Flauta, *f, each * 1.6, vol, &mut r), (i as f32 * each * RATE as f32) as usize);
    }
    out
}

/// Sintetiza un efecto.
pub fn sfx(s: Sfx) -> Vec<f32> {
    match s {
        Sfx::Swing => noise(0.09, 0.35, 7, 30.0),
        Sfx::Hit => {
            let mut v = sweep(0.1, 160.0, 90.0, 0.4);
            add(&mut v, &noise(0.08, 0.35, 3, 40.0), 0);
            v
        }
        Sfx::Hurt => sweep(0.25, 380.0, 110.0, 0.35),
        Sfx::Dodge => noise(0.16, 0.25, 5, 14.0),
        Sfx::Perfect => notes(&[880.0, 1320.0], 0.05, 0.22),
        Sfx::LevelUp => notes(&[440.0, 554.0, 659.0, 880.0], 0.08, 0.22),
        Sfx::Pickup => notes(&[660.0, 990.0], 0.06, 0.2),
        Sfx::Altar => notes(&[392.0, 523.0, 659.0], 0.1, 0.2),
        Sfx::Roar => {
            let mut v = sweep(0.8, 120.0, 50.0, 0.45);
            add(&mut v, &noise(0.8, 0.45, 9, 3.0), 0);
            v
        }
        Sfx::Campana => {
            let mut v = gen(1.4, |t| ((TAU * 880.0 * t).sin() + 0.5 * (TAU * 2210.0 * t).sin()) * 0.25 * (-t * 3.0).exp());
            add(&mut v, &noise(0.02, 0.2, 13, 80.0), 0);
            v
        }
        Sfx::Viento => {
            let mut r = Rng(17);
            let mut lp = 0.0f32;
            gen(1.6, |t| {
                let a = 0.04 + 0.3 * (t / 1.6 * std::f32::consts::PI).sin();
                lp += (r.unit() * 2.0 - 1.0 - lp) * 0.08;
                lp * a * 2.0
            })
        }
        Sfx::Tambor => {
            let mut v = drum(45.0, 110.0, 0.4, 0.6);
            add(&mut v, &drum(45.0, 110.0, 0.4, 0.4), (0.3 * RATE as f32) as usize);
            v
        }
        Sfx::Caracol => {
            // trompeta de caracol: sube a su nota y la sostiene
            let mut ph = 0.0f32;
            gen(1.6, |t| {
                let f = 196.0 * (1.0 + 0.06 * (1.0 - (t / 0.25).min(1.0)));
                ph += f / RATE as f32;
                let env = (t / 0.15).min(1.0) * (1.0 - (t - 1.2).max(0.0) / 0.4);
                ((ph * TAU).sin() + 0.5 * (ph * 2.0 * TAU).sin() + 0.25 * (ph * 3.0 * TAU).sin()) * 0.22 * env
            })
        }
    }
}

/// Mezcla de dos temas con fundido cruzado.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mixer {
    pub cur: Option<ThemeId>,
    pub prev: Option<ThemeId>,
    /// Segundos desde el último cambio.
    pub t: f32,
}

impl Mixer {
    /// Pide un tema: si es otro, empieza el fundido.
    pub fn want(&mut self, t: ThemeId) {
        if self.cur != Some(t) {
            self.prev = self.cur;
            self.cur = Some(t);
            self.t = 0.0;
        }
    }

    pub fn step(&mut self, dt: f32) {
        self.t += dt;
        if self.t >= FADE {
            self.prev = None;
        }
    }

    /// Volumen relativo de cada tema que suena (suman 1).
    pub fn volumes(&self) -> Vec<(ThemeId, f32)> {
        let k = (self.t / FADE).clamp(0.0, 1.0);
        let mut v = Vec::new();
        if let Some(c) = self.cur {
            v.push((c, if self.prev.is_some() { k } else { 1.0 }));
        }
        if let Some(p) = self.prev {
            v.push((p, 1.0 - k));
        }
        v
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_zone_level_and_guardian_has_its_theme() {
        // las zonas a mano
        for (id, _) in super::super::zone::ZONAS {
            let z = super::super::zone::load(id).unwrap();
            assert!(THEMES.contains(&theme_for(&z)), "{id}");
        }
        let abierta = super::super::zone::Zone::abierta(std::sync::Arc::new(crate::mundo::Mundo::sin_red(5)));
        assert_eq!(theme_for(&abierta), ThemeId::Tamoanchan, "el mundo abierto suena como la cuenca");
        // cada nivel del Mictlán, sus salas y su guardián
        let mut w = super::super::world::World::new();
        w.flags.insert("semilla".into(), 5);
        let mut boss_themes = std::collections::BTreeSet::new();
        for level in 1..=9u8 {
            w.enter_dungeon(level);
            let room = theme_for(&w.zone);
            assert!(matches!(room, ThemeId::MictlanAlto | ThemeId::MictlanMedio | ThemeId::MictlanHondo), "nivel {level}: {room:?}");
            let d = w.delve.as_ref().unwrap().d.clone();
            w.enter(&super::super::rooms::room_id(level, d.guardian), b'A');
            assert!(w.zone.guardian);
            boss_themes.insert(theme_for(&w.zone));
        }
        // los tres jefes mayores con tema propio y los demás guardianes con el suyo
        for t in [ThemeId::Guardian, ThemeId::Tezcatlipoca, ThemeId::Itzpapalotl, ThemeId::Mictlantecuhtli] {
            assert!(boss_themes.contains(&t), "{t:?}");
        }
    }

    #[test]
    fn every_theme_is_a_distinct_audible_loop() {
        let mut seen: Vec<Vec<i32>> = Vec::new();
        for t in THEMES {
            let pcm = synth(t);
            let secs = pcm.len() as f32 / RATE as f32;
            assert!(secs > 8.0, "{t:?}: {secs} s");
            let rms = (pcm.iter().map(|x| x * x).sum::<f32>() / pcm.len() as f32).sqrt();
            assert!(rms > 0.02, "{t:?}: casi mudo ({rms})");
            assert!(pcm.iter().all(|x| x.abs() <= 1.0));
            let m = melody(&spec(t));
            assert!(!seen.contains(&m), "{t:?}: misma melodía que otro tema");
            seen.push(m);
            // determinista
            assert_eq!(synth(t).len(), pcm.len());
        }
    }

    #[test]
    fn changing_theme_crossfades_without_a_silent_gap() {
        let mut m = Mixer::default();
        m.want(ThemeId::Tamoanchan);
        assert_eq!(m.volumes(), vec![(ThemeId::Tamoanchan, 1.0)]);
        m.want(ThemeId::Tollan);
        let mut t = 0.0;
        while t < FADE + 0.2 {
            let v = m.volumes();
            let total: f32 = v.iter().map(|x| x.1).sum();
            assert!((total - 1.0).abs() < 1e-4, "en {t:.2} s suman {total}");
            m.step(1.0 / 60.0);
            t += 1.0 / 60.0;
        }
        assert_eq!(m.volumes(), vec![(ThemeId::Tollan, 1.0)]);
        // pedir el mismo tema no reinicia nada
        let before = m;
        m.want(ThemeId::Tollan);
        assert_eq!(m, before);
    }

    #[test]
    fn every_effect_and_scene_sound_exists() {
        for s in SFX {
            let pcm = sfx(s);
            assert!(!pcm.is_empty() && pcm.iter().any(|x| x.abs() > 0.05), "{s:?}");
        }
        for id in super::super::scene::SOUNDS {
            assert!(Sfx::of_scene(id).is_some(), "la escena pide {id}");
        }
    }
}
