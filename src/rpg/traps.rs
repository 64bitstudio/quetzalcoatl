//! Trampas de suelo cenitales (ticket 035, D9 de `docs/definiciones/rpg-cenital.md`). Sustituyen a los peligros
//! verticales del juego anterior (aplastadores, viento). Lógica pura; el mundo las dibuja y resuelve.
//!
//! Toda trampa **avisa antes de dañar**:
//! - `^` **Pinchos:** ciclo calma → aviso (asoman las puntas) → activos. Las filas van desfasadas en ola.
//! - `&` **Fumarola:** ciclo; en el aviso brilla un círculo y después sale una columna de fuego.
//! - `>` `<` **Lanzadardos** en el muro: en el aviso se marca la línea del disparo; luego sale un dardo.
//! - `%` **Suelo quebradizo:** al pisarlo cruje (aviso) y después se hunde un rato (abismo) y se repara.

use macroquad::prelude::*;

use super::foe::Telegraph;
use super::motion::TS;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TrapKind {
    Pinchos,
    Fumarola,
    /// Dirección del disparo (−1 izquierda, +1 derecha).
    Lanzador(i8),
    Quebradizo,
}

impl TrapKind {
    pub fn from_char(c: char) -> Option<TrapKind> {
        match c {
            '^' => Some(TrapKind::Pinchos),
            '&' => Some(TrapKind::Fumarola),
            '>' => Some(TrapKind::Lanzador(1)),
            '<' => Some(TrapKind::Lanzador(-1)),
            '%' => Some(TrapKind::Quebradizo),
            _ => None,
        }
    }

    pub fn dmg(self) -> i32 {
        match self {
            TrapKind::Pinchos | TrapKind::Lanzador(_) => 2,
            TrapKind::Fumarola => 3,
            TrapKind::Quebradizo => 0,
        }
    }

    /// (periodo, aviso, activo) de las trampas cíclicas.
    pub fn timing(self) -> (f32, f32, f32) {
        match self {
            TrapKind::Pinchos => (3.0, 0.7, 0.6),
            TrapKind::Fumarola => (4.0, 1.0, 0.8),
            TrapKind::Lanzador(_) => (3.2, 0.8, 0.1),
            TrapKind::Quebradizo => (0.0, CRACK_TIME, SUNK_TIME),
        }
    }
}

/// El suelo quebradizo cruje este tiempo antes de hundirse, y se queda hundido este otro.
pub const CRACK_TIME: f32 = 0.7;
pub const SUNK_TIME: f32 = 3.0;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Phase {
    Calma,
    Aviso,
    Activo,
}

/// Ciclo de `period` s que termina con `warn` s de aviso y `active` s de peligro.
pub fn cycle(t: f32, period: f32, warn: f32, active: f32) -> Phase {
    let m = t.rem_euclid(period);
    if m < period - warn - active {
        Phase::Calma
    } else if m < period - active {
        Phase::Aviso
    } else {
        Phase::Activo
    }
}

/// Lo que una trampa le pide al mundo.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum TrapEvent {
    /// Daña si el héroe está en la zona (una vez por activación).
    Dano { zone: Telegraph, dmg: i32 },
    Dardo { pos: Vec2, vel: Vec2, dmg: i32 },
    /// El tile se vuelve abismo / vuelve a ser suelo.
    Hunde,
    Repara,
}

#[derive(Clone, Debug)]
pub struct Trap {
    pub kind: TrapKind,
    pub tile: (usize, usize),
    pub t: f32,
    /// Esta activación ya hizo su efecto.
    pub fired: bool,
    /// Suelo quebradizo: crujiendo (segundos) o hundido (segundos).
    pub crack: Option<f32>,
    pub sunk: Option<f32>,
    /// Alcance del lanzadardos (tiles libres hasta el próximo muro), lo pone el mundo al crearla.
    pub range: f32,
}

impl Trap {
    pub fn new(kind: TrapKind, tile: (usize, usize)) -> Trap {
        // filas desfasadas: los pinchos avanzan en ola
        let offset = ((tile.0 + tile.1) % 3) as f32 * 0.5;
        Trap { kind, tile, t: offset, fired: false, crack: None, sunk: None, range: 0.0 }
    }

    pub fn center(&self) -> Vec2 {
        vec2(self.tile.0 as f32 * TS + 8.0, self.tile.1 as f32 * TS + 8.0)
    }

    pub fn phase(&self) -> Phase {
        match self.kind {
            TrapKind::Quebradizo => {
                if self.sunk.is_some() {
                    Phase::Activo
                } else if self.crack.is_some() {
                    Phase::Aviso
                } else {
                    Phase::Calma
                }
            }
            k => {
                let (p, w, a) = k.timing();
                cycle(self.t, p, w, a)
            }
        }
    }

    /// Zona que daña (para el aviso y para el golpe).
    pub fn zone(&self) -> Telegraph {
        let c = self.center();
        match self.kind {
            TrapKind::Pinchos => Telegraph::Circulo { c, r: 8.5 },
            TrapKind::Fumarola => Telegraph::Circulo { c, r: 14.0 },
            TrapKind::Lanzador(d) => {
                let a = c + vec2(d as f32 * 9.0, 0.0);
                Telegraph::Linea { a, b: a + vec2(d as f32 * self.range, 0.0), w: 3.0 }
            }
            TrapKind::Quebradizo => Telegraph::Circulo { c, r: 8.0 },
        }
    }

    /// Avance de un cuadro. `stepped`: el héroe está parado sobre este tile.
    pub fn update(&mut self, dt: f32, stepped: bool) -> Option<TrapEvent> {
        let before = self.phase();
        self.t += dt;
        match self.kind {
            TrapKind::Quebradizo => {
                if let Some(s) = self.sunk.as_mut() {
                    *s += dt;
                    if *s >= SUNK_TIME {
                        self.sunk = None;
                        return Some(TrapEvent::Repara);
                    }
                } else if let Some(c) = self.crack.as_mut() {
                    *c += dt;
                    if *c >= CRACK_TIME {
                        self.crack = None;
                        self.sunk = Some(0.0);
                        return Some(TrapEvent::Hunde);
                    }
                } else if stepped {
                    self.crack = Some(0.0);
                }
                None
            }
            k => {
                let now = self.phase();
                if now != Phase::Activo {
                    self.fired = false;
                    return None;
                }
                if before != Phase::Activo {
                    self.fired = false;
                }
                if let TrapKind::Lanzador(d) = k {
                    if !self.fired {
                        self.fired = true;
                        return Some(TrapEvent::Dardo { pos: self.center() + vec2(d as f32 * 9.0, 0.0), vel: vec2(d as f32 * 190.0, 0.0), dmg: k.dmg() });
                    }
                    return None;
                }
                Some(TrapEvent::Dano { zone: self.zone(), dmg: k.dmg() })
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_cyclic_trap_goes_calm_warn_active() {
        for k in [TrapKind::Pinchos, TrapKind::Fumarola, TrapKind::Lanzador(1)] {
            let (p, w, a) = k.timing();
            assert_eq!(cycle(0.0, p, w, a), Phase::Calma, "{k:?}");
            assert_eq!(cycle(p - a - w * 0.5, p, w, a), Phase::Aviso, "{k:?}");
            assert_eq!(cycle(p - a * 0.5, p, w, a), Phase::Activo, "{k:?}");
            assert_eq!(cycle(p + 0.01, p, w, a), Phase::Calma, "{k:?}: se repite");
            assert!(w >= 0.6, "{k:?}: el aviso dura lo suficiente para reaccionar");
        }
    }

    #[test]
    fn every_trap_warns_before_it_harms() {
        for k in [TrapKind::Pinchos, TrapKind::Fumarola, TrapKind::Lanzador(-1), TrapKind::Quebradizo] {
            let mut t = Trap::new(k, (3, 3));
            t.range = 64.0;
            let mut warned_for = 0.0;
            let mut harmed = false;
            for _ in 0..600 {
                let ev = t.update(1.0 / 60.0, true);
                if t.phase() == Phase::Aviso {
                    warned_for += 1.0 / 60.0;
                }
                if matches!(ev, Some(TrapEvent::Dano { .. } | TrapEvent::Dardo { .. } | TrapEvent::Hunde)) {
                    assert!(warned_for >= k.timing().1 - 0.05, "{k:?} dañó tras avisar solo {warned_for:.2} s");
                    harmed = true;
                    break;
                }
            }
            assert!(harmed, "{k:?} nunca se activó");
        }
    }

    #[test]
    fn crumbling_floor_sinks_after_being_stepped_and_comes_back() {
        let mut t = Trap::new(TrapKind::Quebradizo, (2, 2));
        // sin pisarla, nunca pasa nada
        for _ in 0..300 {
            assert_eq!(t.update(1.0 / 60.0, false), None);
        }
        let mut events = vec![];
        t.update(1.0 / 60.0, true);
        for _ in 0..400 {
            if let Some(e) = t.update(1.0 / 60.0, false) {
                events.push(e);
            }
        }
        assert_eq!(events, vec![TrapEvent::Hunde, TrapEvent::Repara]);
    }

    #[test]
    fn a_dart_launcher_fires_once_per_cycle() {
        let mut t = Trap::new(TrapKind::Lanzador(1), (0, 0));
        t.range = 80.0;
        let darts = (0..(60.0 * 3.2 * 3.0) as usize).filter(|_| matches!(t.update(1.0 / 60.0, false), Some(TrapEvent::Dardo { .. }))).count();
        assert_eq!(darts, 3);
    }
}
