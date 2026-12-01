//! Motor de escenas (ticket 049, H6 / HU-6 / D6 de `docs/definiciones/rpg-cenital.md`).
//!
//! Las escenas viven en `assets/historia/escenas.ron`. Cada una tiene:
//!
//! - **Disparador:** inicio de aventura, entrar a una zona, hablar con alguien o superar un nivel. Una escena sin
//!   disparador solo la abre un efecto del guion (`Escena`).
//! - **Condiciones** (las mismas del guion) y si se **repite**; si no se repite, corre una sola vez.
//! - **Actores:** con el tile donde empiezan. `quetzalcoatl` es el héroe y empieza donde esté.
//! - **Comandos:** `Mover`, `Mirar`, `Decir`, `Esperar`, `Camara`, `CamaraHeroe`, `Fundido`, `Sonido`, `Efectos`.
//!
//! El intérprete (`Run`) es puro: avanza con el tiempo y con la entrada del jugador.
//!
//! - **Comandos instantáneos:** `Mirar`, `Sonido` y `Efectos` se ejecutan y pasan al siguiente en el mismo cuadro.
//! - **Comandos con tiempo:** `Mover`, `Esperar`, `Camara`, `CamaraHeroe` y `Fundido` interpolan durante sus
//!   segundos.
//! - **`Decir`:** escribe el texto a `CHARS_PER_S`. Avanzar con el texto a medias lo completa; con el texto
//!   completo pasa al siguiente.
//! - **Acelerar:** con la tecla de ataque sostenida, todo va `FAST` veces más rápido.
//! - **Saltar (`skip`):** una escena ya vista se puede saltar. Aplica el estado final de cada comando restante
//!   (posiciones, miradas, cámara, fundido y efectos), así que deja el mismo estado que verla.

use std::collections::BTreeMap;
use std::sync::OnceLock;

use macroquad::prelude::*;
use serde::Deserialize;

use super::motion::{Facing, TS};
use super::script::{Cond, Efecto};

/// Velocidad del texto (caracteres por segundo).
pub const CHARS_PER_S: f32 = 40.0;
/// Multiplicador al acelerar.
pub const FAST: f32 = 3.0;
/// Id del héroe en las escenas.
pub const HERO: &str = "quetzalcoatl";

#[derive(Clone, Debug, PartialEq, Eq, Deserialize)]
pub enum Disparador {
    /// Al empezar una aventura nueva.
    Inicio,
    EntrarZona(String),
    /// Al hablar con ese actor (en lugar de su diálogo).
    Hablar(String),
    /// Al superar por primera vez el nivel del Mictlán.
    Superar(u8),
    /// Al pisar el disparador `n` (1–9) de la zona (ticket 051).
    Pisar(String, u8),
    /// Al encenderse el Fuego Nuevo (cambio de era, ticket 069).
    FuegoNuevo,
    /// Solo con el efecto `Escena`.
    Ninguno,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Dir {
    Abajo,
    Arriba,
    Izquierda,
    Derecha,
}

impl Dir {
    pub fn facing(self) -> Facing {
        match self {
            Dir::Abajo => Facing::Abajo,
            Dir::Arriba => Facing::Arriba,
            Dir::Izquierda => Facing::Izquierda,
            Dir::Derecha => Facing::Derecha,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
pub enum Cmd {
    /// Actor, tile de destino, segundos.
    Mover(String, (i32, i32), f32),
    Mirar(String, Dir),
    /// Actor que habla y texto (espera al jugador).
    Decir(String, String),
    Esperar(f32),
    /// Centra la cámara en el tile, en esos segundos.
    Camara((i32, i32), f32),
    /// Regresa la cámara al héroe.
    CamaraHeroe(f32),
    /// Oscuridad de destino (0 claro, 1 negro) y segundos.
    Fundido(f32, f32),
    Sonido(String),
    Efectos(Vec<Efecto>),
    /// Abre un diálogo del guion (con sus opciones) y espera a que termine (ticket 051). Una escena con diálogos no
    /// se puede repetir, así que nunca se salta.
    Dialogo(String),
}

#[derive(Clone, Debug, Deserialize)]
pub struct Escena {
    pub id: String,
    pub disparador: Disparador,
    #[serde(default)]
    pub si: Vec<Cond>,
    #[serde(default)]
    pub repite: bool,
    /// Actores y su tile inicial.
    #[serde(default)]
    pub actores: Vec<(String, (i32, i32))>,
    pub comandos: Vec<Cmd>,
}

#[derive(Deserialize)]
struct Archivo {
    escenas: Vec<Escena>,
}

pub fn escenas() -> &'static [Escena] {
    static E: OnceLock<Vec<Escena>> = OnceLock::new();
    E.get_or_init(|| ron::from_str::<Archivo>(include_str!("../../assets/historia/escenas.ron")).expect("assets/historia/escenas.ron").escenas)
}

pub fn find(id: &str) -> Option<usize> {
    escenas().iter().position(|e| e.id == id)
}

/// Sonidos que una escena puede pedir. Hoy solo los revisa el validador: el audio del RPG los tocará desde el
/// ticket 056 (el mundo ya los junta en `World::scene_sounds`).
#[cfg(test)]
pub const SOUNDS: [&str; 4] = ["campana", "viento", "tambor", "caracol"];

fn tile_px(t: (i32, i32)) -> Vec2 {
    vec2(t.0 as f32 * TS + TS / 2.0, t.1 as f32 * TS + TS / 2.0)
}

/// Un actor durante la escena: centro de sus pies, hacia dónde mira y si camina.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ActorPos {
    pub pos: Vec2,
    pub facing: Facing,
    pub moving: bool,
}

/// Control del jugador en un cuadro de escena.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ctl {
    /// Avanzar (hablar o atacar, recién pulsado).
    pub advance: bool,
    /// Acelerar (ataque sostenido).
    pub fast: bool,
}

/// Una escena en curso.
#[derive(Clone, Debug)]
pub struct Run {
    pub scene: usize,
    pub pc: usize,
    /// Tiempo dentro del comando actual.
    pub t: f32,
    pub actors: BTreeMap<String, ActorPos>,
    /// Centro de la cámara de la escena (`None`: sigue al héroe).
    pub cam: Option<Vec2>,
    /// Oscuridad del fundido (0 claro, 1 negro).
    pub fade: f32,
    /// Caracteres escritos del `Decir` actual.
    pub typed: f32,
    /// Efectos por aplicar (el mundo los vacía cada cuadro).
    pub effects: Vec<Efecto>,
    /// Sonidos pedidos (el mundo los vacía cada cuadro).
    pub sounds: Vec<String>,
    pub done: bool,
    /// El diálogo del comando `Dialogo` actual ya se abrió.
    pub dialog_open: bool,
    from: Vec2,
    from_f: f32,
}

impl Run {
    /// Empieza la escena `scene` con el héroe en `hero` (centro de sus pies) mirando a `facing`.
    pub fn new(scene: usize, hero: Vec2, facing: Facing, hero_cam: Vec2) -> Run {
        let e = &escenas()[scene];
        let mut actors = BTreeMap::new();
        actors.insert(HERO.to_string(), ActorPos { pos: hero, facing, moving: false });
        for (id, t) in &e.actores {
            actors.insert(id.clone(), ActorPos { pos: tile_px(*t), facing: Facing::Abajo, moving: false });
        }
        let mut r = Run { scene, pc: 0, t: 0.0, actors, cam: None, fade: 0.0, typed: 0.0, effects: Vec::new(), sounds: Vec::new(), done: false, dialog_open: false, from: hero_cam, from_f: 0.0 };
        r.begin();
        r
    }

    pub fn escena(&self) -> &'static Escena {
        &escenas()[self.scene]
    }

    fn cmd(&self) -> Option<&'static Cmd> {
        self.escena().comandos.get(self.pc)
    }

    /// Texto que se dice ahora: (actor, texto completo, caracteres escritos).
    pub fn speech(&self) -> Option<(&'static str, &'static str, usize)> {
        match self.cmd()? {
            Cmd::Decir(a, s) => Some((a, s, (self.typed as usize).min(s.chars().count()))),
            _ => None,
        }
    }

    /// Prepara el comando actual. Los instantáneos se ejecutan y pasan al siguiente.
    fn begin(&mut self) {
        loop {
            self.t = 0.0;
            self.typed = 0.0;
            let Some(c) = self.cmd() else {
                self.done = true;
                return;
            };
            match c {
                Cmd::Mirar(a, d) => {
                    if let Some(p) = self.actors.get_mut(a) {
                        p.facing = d.facing();
                    }
                }
                Cmd::Sonido(s) => self.sounds.push(s.clone()),
                Cmd::Efectos(es) => self.effects.extend(es.iter().cloned()),
                Cmd::Mover(a, ..) => {
                    self.from = self.actors.get(a).map(|p| p.pos).unwrap_or_default();
                    return;
                }
                Cmd::Camara(..) | Cmd::CamaraHeroe(_) => {
                    // la cámara parte de donde está (o del héroe, si lo seguía)
                    if let Some(c) = self.cam {
                        self.from = c;
                    }
                    return;
                }
                Cmd::Fundido(..) => {
                    self.from_f = self.fade;
                    return;
                }
                Cmd::Decir(..) | Cmd::Esperar(_) | Cmd::Dialogo(_) => return,
            }
            self.pc += 1;
        }
    }

    /// Aplica el comando actual en la fracción `k` (0..1) de su tiempo.
    fn apply(&mut self, k: f32, hero_cam: Vec2) {
        let k = k.clamp(0.0, 1.0);
        match self.cmd() {
            Some(Cmd::Mover(a, t, _)) => {
                let to = tile_px(*t);
                let from = self.from;
                if let Some(p) = self.actors.get_mut(a) {
                    p.pos = from.lerp(to, k);
                    let d = to - from;
                    if d.length() > 0.1 {
                        p.facing = Facing::from_dir(if d.x.abs() > d.y.abs() { vec2(d.x.signum(), 0.0) } else { vec2(0.0, d.y.signum()) }, p.facing);
                    }
                    p.moving = k < 1.0;
                }
            }
            Some(Cmd::Camara(t, _)) => self.cam = Some(self.from.lerp(tile_px(*t), k)),
            Some(Cmd::CamaraHeroe(_)) => self.cam = if k >= 1.0 { None } else { Some(self.from.lerp(hero_cam, k)) },
            Some(Cmd::Fundido(to, _)) => self.fade = self.from_f + (to - self.from_f) * k,
            _ => {}
        }
    }

    fn secs(&self) -> f32 {
        match self.cmd() {
            Some(Cmd::Mover(_, _, s) | Cmd::Camara(_, s) | Cmd::CamaraHeroe(s) | Cmd::Fundido(_, s) | Cmd::Esperar(s)) => *s,
            _ => 0.0,
        }
    }

    fn next(&mut self) {
        self.pc += 1;
        self.dialog_open = false;
        self.begin();
    }

    /// Diálogo que la escena quiere abrir ahora (si aún no lo abrió).
    pub fn pending_dialog(&self) -> Option<&'static str> {
        match self.cmd() {
            Some(Cmd::Dialogo(d)) if !self.dialog_open => Some(d),
            _ => None,
        }
    }

    /// ¿Espera a que termine un diálogo abierto?
    pub fn in_dialog(&self) -> bool {
        self.dialog_open && matches!(self.cmd(), Some(Cmd::Dialogo(_)))
    }

    pub fn dialog_opened(&mut self) {
        self.dialog_open = true;
    }

    /// El diálogo terminó: sigue la escena.
    pub fn dialog_closed(&mut self) {
        if self.in_dialog() {
            self.next();
        }
    }

    /// Un cuadro. `hero_cam`: centro de la cámara que sigue al héroe (destino de `CamaraHeroe`).
    pub fn step(&mut self, dt: f32, ctl: Ctl, hero_cam: Vec2) {
        if self.done {
            return;
        }
        if self.cam.is_none() {
            self.from = hero_cam;
        }
        let dt = dt * if ctl.fast { FAST } else { 1.0 };
        match self.cmd() {
            // el mundo abre el diálogo y avisa al cerrarlo
            Some(Cmd::Dialogo(_)) => {}
            Some(Cmd::Decir(_, s)) => {
                let n = s.chars().count() as f32;
                self.typed = (self.typed + dt * CHARS_PER_S).min(n);
                if ctl.advance {
                    if self.typed < n {
                        self.typed = n;
                    } else {
                        self.next();
                    }
                }
            }
            Some(_) => {
                self.t += dt;
                let secs = self.secs();
                let k = if secs <= 0.0 { 1.0 } else { self.t / secs };
                self.apply(k, hero_cam);
                if k >= 1.0 {
                    if let Some(Cmd::Mover(a, ..)) = self.cmd() {
                        if let Some(p) = self.actors.get_mut(a) {
                            p.moving = false;
                        }
                    }
                    self.next();
                }
            }
            None => self.done = true,
        }
    }

    /// Salta al final: aplica el estado final de cada comando que falta.
    pub fn skip(&mut self, hero_cam: Vec2) {
        while !self.done {
            if self.cmd().is_some_and(|c| !matches!(c, Cmd::Decir(..) | Cmd::Esperar(_) | Cmd::Dialogo(_))) {
                self.apply(1.0, hero_cam);
                if let Some(Cmd::Mover(a, ..)) = self.cmd() {
                    if let Some(p) = self.actors.get_mut(a) {
                        p.moving = false;
                    }
                }
            }
            self.next();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use super::super::script;

    fn run_of(id: &str) -> Run {
        Run::new(find(id).unwrap_or_else(|| panic!("falta la escena {id}")), tile_px((20, 20)), Facing::Abajo, tile_px((20, 20)))
    }

    #[test]
    fn every_scene_is_valid() {
        let mut ids = std::collections::BTreeSet::new();
        for e in escenas() {
            assert!(ids.insert(e.id.as_str()), "escena repetida {}", e.id);
            assert!(!e.comandos.is_empty(), "{}: sin comandos", e.id);
            let known = |a: &str| a == HERO || e.actores.iter().any(|(x, _)| x == a);
            for (a, _) in &e.actores {
                assert!(script::actor(a).is_some() && a != HERO, "{}: actor {a} no existe (o es el héroe)", e.id);
            }
            match &e.disparador {
                Disparador::Hablar(a) => assert!(script::actor(a).and_then(|x| x.letra).is_some(), "{}: no se puede hablar con {a}", e.id),
                // el mundo abierto no es un archivo de mapa, pero también se entra (073)
                Disparador::EntrarZona(z) => assert!(z == crate::rpg::zone::MUNDO || crate::rpg::zone::ZONAS.iter().any(|x| x.0 == z), "{}: zona {z}", e.id),
                Disparador::Pisar(z, n) => {
                    let zone = crate::rpg::zone::load(z).unwrap_or_else(|err| panic!("{}: {err}", e.id));
                    assert!(!zone.tiles_of(crate::rpg::zone::Cell::Disparador(b'0' + n)).is_empty(), "{}: {z} no tiene el disparador {n}", e.id);
                }
                Disparador::Superar(n) => assert!((1..=9).contains(n)),
                _ => {}
            }
            for c in &e.comandos {
                match c {
                    Cmd::Mover(a, _, s) => assert!(known(a) && *s >= 0.0, "{}: Mover({a})", e.id),
                    Cmd::Mirar(a, _) => assert!(known(a), "{}: Mirar({a})", e.id),
                    Cmd::Decir(a, t) => {
                        assert!(script::actor(a).is_some(), "{}: Decir de {a}, que no es actor", e.id);
                        assert!(!t.trim().is_empty());
                        if let Some(ch) = t.chars().find(|c| !crate::font::has_glyph(*c)) {
                            panic!("{}: el carácter {ch:?} no está en la fuente", e.id);
                        }
                    }
                    Cmd::Fundido(a, s) => assert!((0.0..=1.0).contains(a) && *s >= 0.0),
                    Cmd::Sonido(s) => assert!(SOUNDS.contains(&s.as_str()), "{}: sonido {s} no existe", e.id),
                    Cmd::Esperar(s) | Cmd::Camara(_, s) | Cmd::CamaraHeroe(s) => assert!(*s >= 0.0),
                    Cmd::Efectos(_) => {}
                    Cmd::Dialogo(d) => {
                        assert!(script::script().dialogos.iter().any(|x| &x.id == d), "{}: el diálogo {d} no existe", e.id);
                        assert!(!e.repite, "{}: una escena con diálogo no se puede repetir", e.id);
                    }
                }
            }
            // una escena no deja la pantalla a oscuras, salvo que termine cambiando de zona (`Ir`, 073): entonces el
            // fundido del cambio de zona sigue desde el negro
            let mut r = run_of(&e.id);
            r.skip(tile_px((20, 20)));
            let cambia_de_zona = e.comandos.iter().any(|c| matches!(c, Cmd::Efectos(es) if es.iter().any(|x| matches!(x, script::Efecto::Ir(_)))));
            assert!(r.fade < 0.01 || cambia_de_zona, "{}: termina a oscuras", e.id);
            for (a, (x, y)) in &e.actores {
                assert!(*x >= 0 && *y >= 0, "{}: {a} fuera del mapa", e.id);
            }
        }
    }

    #[test]
    fn commands_run_in_order_with_their_times() {
        // inicio (067): fundido a negro instantáneo, cámara a Tenoch, fundido a claro en 1.5 s, espera 0.4 y habla
        let mut r = run_of("inicio");
        let e = r.escena();
        assert!(matches!(e.comandos[0], Cmd::Fundido(f, s) if f == 1.0 && s == 0.0));
        let hero_cam = tile_px((495, 509));
        r.step(1.0 / 60.0, Ctl::default(), hero_cam);
        assert!(r.fade > 0.99, "fundido instantáneo a negro");
        r.step(1.0 / 60.0, Ctl::default(), hero_cam);
        assert_eq!(r.cam, Some(tile_px((491, 508))), "cámara en Tenoch");
        // a mitad del fundido a claro
        for _ in 0..45 {
            r.step(1.0 / 60.0, Ctl::default(), hero_cam);
        }
        assert!(r.fade > 0.3 && r.fade < 0.7, "a la mitad: {}", r.fade);
        assert!(r.speech().is_none(), "todavía no habla");
        for _ in 0..(60.0 * (0.75 + 0.4) + 2.0) as usize {
            r.step(1.0 / 60.0, Ctl::default(), hero_cam);
        }
        let (who, text, typed) = r.speech().expect("ya habla Quetzalcóatl");
        assert_eq!(who, "quetzalcoatl");
        assert!(typed < text.chars().count(), "el texto se escribe poco a poco");
        // avanzar a medias completa el texto; avanzar otra vez pasa al siguiente comando
        let pc = r.pc;
        r.step(1.0 / 60.0, Ctl { advance: true, ..Default::default() }, hero_cam);
        assert_eq!(r.speech().unwrap().2, text.chars().count());
        assert_eq!(r.pc, pc);
        r.step(1.0 / 60.0, Ctl { advance: true, ..Default::default() }, hero_cam);
        assert!(r.pc > pc);
    }

    #[test]
    fn holding_fast_speeds_everything_up() {
        let hero_cam = tile_px((20, 20));
        let frames_to_speech = |fast: bool| {
            let mut r = run_of("inicio");
            let mut n = 0;
            while r.speech().is_none() && n < 10_000 {
                r.step(1.0 / 60.0, Ctl { fast, ..Default::default() }, hero_cam);
                n += 1;
            }
            n
        };
        let (slow, quick) = (frames_to_speech(false), frames_to_speech(true));
        assert!(quick * 2 < slow, "acelerado {quick} vs normal {slow}");
    }

    #[test]
    fn skipping_leaves_the_same_final_state_as_watching() {
        let hero_cam = tile_px((20, 20));
        for e in escenas() {
            let mut watched = run_of(&e.id);
            let mut frames = 0;
            while !watched.done && frames < 60 * 600 {
                // los diálogos se cierran en cuanto se abren (sus efectos son del guion, no de la escena)
                if watched.pending_dialog().is_some() {
                    watched.dialog_opened();
                    watched.dialog_closed();
                }
                // avanza en cuanto se puede (cada cuadro)
                watched.step(1.0 / 60.0, Ctl { advance: true, ..Default::default() }, hero_cam);
                frames += 1;
            }
            assert!(watched.done, "{}: no terminó", e.id);
            let mut skipped = run_of(&e.id);
            skipped.skip(hero_cam);
            assert_eq!(watched.actors, skipped.actors, "{}: actores", e.id);
            assert_eq!(watched.cam, skipped.cam, "{}: cámara", e.id);
            assert!((watched.fade - skipped.fade).abs() < 1e-4, "{}: fundido", e.id);
            assert_eq!(watched.effects, skipped.effects, "{}: efectos", e.id);
        }
    }
}
