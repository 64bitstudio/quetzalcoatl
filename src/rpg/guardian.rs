//! Guardianes del Mictlán (ticket 043) y marco común con los jefes mayores (ticket 044). Lógica pura.
//!
//! Cada guardián repite un **patrón de ataques** (cada uno se telegrafía en el suelo antes de golpear). Al bajar a
//! la mitad de su vida entra en **fase 2**: patrón más agresivo, preparaciones más cortas y, en algunos, una
//! invocación (una sola vez). Al repetir una mazmorra ya superada aparece en su **versión de repaso**: sin
//! presentación y con 70% de vida.

use macroquad::prelude::*;

use super::foe::{FoeKind, Telegraph};

/// Un ataque del patrón.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Attack {
    /// Salta al punto donde está el héroe (círculo).
    Salto,
    /// Embiste en línea recta de esta longitud.
    Embestida(f32),
    /// Zarpazo corto frente a él (círculo).
    Zarpazo,
    /// Onda de choque en anillo a su alrededor hasta este radio.
    Anillo(f32),
    /// Rocas que caen: una sobre el héroe y el resto alrededor.
    Rocas(u8),
    /// Navajas de viento en cruz (4 líneas) o en estrella (8).
    Cruz(bool),
    /// Ráfaga ancha hacia el héroe.
    Rafaga,
    /// Sale de la tierra en uno de varios círculos marcados (todos dañan).
    Emergen(u8),
    /// Invoca a `n` enemigos de un tipo (una vez por pelea).
    Invoca(FoeKind, u8),
}

/// Presentación de un guardián.
pub fn name(k: FoeKind) -> (&'static str, &'static str) {
    match k {
        FoeKind::GuardianPerro => ("Itzcuintli del río", "Guardián de Apanohuaya"),
        FoeKind::GuardianCerro => ("Tepetl, el cerro que choca", "Guardián de Tepeme Monamictlan"),
        FoeKind::GuardianViento => ("Itzehécatl, viento de navajas", "Guardián de Itzehecayan"),
        FoeKind::GuardianBandera => ("Pantecatl, el abanderado", "Guardián de Pancuetlacalaya"),
        FoeKind::GuardianJaguar => ("Océlotl, devorador de corazones", "Guardián de Teyollocualoyan"),
        FoeKind::GuardianAhuizotl => ("Ahuízotl mayor", "Guardián de Apanohualoyan"),
        _ => ("", ""),
    }
}

/// Guardián de cada nivel (los de 3, 6 y 9 son los jefes mayores del ticket 044).
pub fn of_level(level: u8) -> Option<FoeKind> {
    match level {
        1 => Some(FoeKind::GuardianPerro),
        2 => Some(FoeKind::GuardianCerro),
        4 => Some(FoeKind::GuardianViento),
        5 => Some(FoeKind::GuardianBandera),
        7 => Some(FoeKind::GuardianJaguar),
        8 => Some(FoeKind::GuardianAhuizotl),
        _ => None,
    }
}

/// Patrón de ataques de un guardián en su fase.
pub fn pattern(k: FoeKind, phase2: bool) -> &'static [Attack] {
    use Attack::*;
    match (k, phase2) {
        (FoeKind::GuardianPerro, false) => &[Salto, Embestida(90.0), Zarpazo],
        (FoeKind::GuardianPerro, true) => &[Invoca(FoeKind::Perro, 2), Salto, Embestida(110.0), Salto, Zarpazo],
        (FoeKind::GuardianCerro, false) => &[Anillo(52.0), Rocas(3)],
        (FoeKind::GuardianCerro, true) => &[Anillo(60.0), Rocas(4), Anillo(44.0)],
        (FoeKind::GuardianViento, false) => &[Cruz(false), Rafaga],
        (FoeKind::GuardianViento, true) => &[Cruz(true), Rafaga, Cruz(false)],
        (FoeKind::GuardianBandera, false) => &[Embestida(110.0), Anillo(28.0)],
        (FoeKind::GuardianBandera, true) => &[Invoca(FoeKind::Esqueleto, 2), Embestida(120.0), Anillo(32.0), Embestida(120.0)],
        (FoeKind::GuardianJaguar, false) => &[Embestida(80.0), Embestida(80.0), Zarpazo],
        (FoeKind::GuardianJaguar, true) => &[Embestida(90.0), Embestida(90.0), Embestida(90.0), Zarpazo],
        (FoeKind::GuardianAhuizotl, false) => &[Emergen(2)],
        (FoeKind::GuardianAhuizotl, true) => &[Emergen(3), Invoca(FoeKind::Ahuizotl, 1), Emergen(3)],
        _ => &[Zarpazo],
    }
}

/// Las preparaciones se acortan en la fase 2.
pub fn windup_mult(phase2: bool) -> f32 {
    if phase2 {
        0.72
    } else {
        1.0
    }
}

/// Zona que marca un ataque. `from`: centro del guardián; `hero`: centro del héroe; `seed`: variación.
pub fn telegraph(a: Attack, from: Vec2, hero: Vec2, seed: u32) -> Telegraph {
    let dir = (hero - from).normalize_or(vec2(0.0, 1.0));
    let around = |k: u32| {
        let ang = (seed.wrapping_add(k.wrapping_mul(2_654_435_761)) % 6283) as f32 / 1000.0;
        hero + vec2(ang.cos(), ang.sin()) * (26.0 + (k as f32) * 6.0)
    };
    match a {
        Attack::Salto => Telegraph::Circulo { c: hero, r: 18.0 },
        Attack::Embestida(len) => Telegraph::Linea { a: from, b: from + dir * len, w: 11.0 },
        Attack::Zarpazo => Telegraph::Circulo { c: from + dir * 16.0, r: 16.0 },
        Attack::Anillo(r) => Telegraph::Anillo { c: from, r_in: 10.0, r },
        Attack::Rocas(n) => Telegraph::Rocas { c: [hero, around(1), around(2), around(3)], n: n.min(4), r: 13.0 },
        Attack::Cruz(diag) => Telegraph::Cruz { c: from, len: 120.0, w: 6.0, diag },
        Attack::Rafaga => Telegraph::Linea { a: from, b: from + dir * 130.0, w: 16.0 },
        Attack::Emergen(n) => Telegraph::Rocas { c: [hero, around(1), around(2), around(3)], n: n.min(4), r: 15.0 },
        Attack::Invoca(..) => Telegraph::Circulo { c: from, r: 0.0 },
    }
}

/// Estado de un guardián durante la pelea.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Boss {
    /// Índice del siguiente ataque del patrón.
    pub idx: usize,
    pub phase2: bool,
    /// Ya invocó (una vez por pelea).
    pub summoned: bool,
    /// Versión de repaso (la mazmorra ya estaba superada).
    pub review: bool,
    /// Ataque en curso.
    pub current: Option<Attack>,
}

impl Boss {
    /// Siguiente ataque del patrón (se salta la invocación si ya se hizo).
    pub fn next(&mut self, k: FoeKind) -> Attack {
        let p = pattern(k, self.phase2);
        for _ in 0..p.len() {
            let a = p[self.idx % p.len()];
            self.idx += 1;
            if matches!(a, Attack::Invoca(..)) && self.summoned {
                continue;
            }
            if matches!(a, Attack::Invoca(..)) {
                self.summoned = true;
            }
            self.current = Some(a);
            return a;
        }
        Attack::Zarpazo
    }

    /// Entra en fase 2 al bajar a la mitad de la vida (una vez). Devuelve si acaba de entrar.
    pub fn check_phase(&mut self, hp: i32, max: i32) -> bool {
        if !self.phase2 && hp * 2 <= max {
            self.phase2 = true;
            self.idx = 0;
            return true;
        }
        false
    }
}

/// Vida de la versión de repaso.
pub fn review_hp(max: i32) -> i32 {
    (max as f32 * 0.7).round() as i32
}

#[cfg(test)]
mod tests {
    use super::*;

    const GUARDIANS: [FoeKind; 6] = [FoeKind::GuardianPerro, FoeKind::GuardianCerro, FoeKind::GuardianViento, FoeKind::GuardianBandera, FoeKind::GuardianJaguar, FoeKind::GuardianAhuizotl];

    #[test]
    fn every_level_but_the_major_bosses_has_its_guardian_with_a_name() {
        for l in 1..=9u8 {
            match of_level(l) {
                Some(k) => {
                    let (n, t) = name(k);
                    assert!(!n.is_empty() && !t.is_empty());
                    assert!(n.chars().chain(t.chars()).all(crate::font::has_glyph));
                }
                None => assert!([3, 6, 9].contains(&l), "nivel {l} sin guardián"),
            }
        }
    }

    #[test]
    fn phase_two_is_more_aggressive_and_summons_only_once() {
        for k in GUARDIANS {
            assert!(pattern(k, true).len() >= pattern(k, false).len(), "{k:?}");
            assert!(windup_mult(true) < windup_mult(false));
            let mut b = Boss::default();
            assert!(!b.check_phase(60, 100));
            assert!(b.check_phase(50, 100), "a la mitad entra en fase 2");
            assert!(!b.check_phase(10, 100), "solo una vez");
            let summons = (0..40).map(|_| b.next(k)).filter(|a| matches!(a, Attack::Invoca(..))).count();
            assert!(summons <= 1, "{k:?} invocó {summons} veces");
        }
    }

    #[test]
    fn every_attack_marks_a_zone_that_reaches_the_hero_or_starts_at_the_guardian() {
        let from = vec2(100.0, 100.0);
        let hero = vec2(160.0, 120.0);
        for k in GUARDIANS {
            for phase2 in [false, true] {
                for a in pattern(k, phase2) {
                    let z = telegraph(*a, from, hero, 7);
                    match a {
                        Attack::Invoca(..) => {}
                        Attack::Anillo(_) | Attack::Zarpazo | Attack::Cruz(_) => assert!(z.contains(from + (hero - from).normalize() * 20.0) || z.contains(from + vec2(30.0, 0.0)), "{k:?} {a:?}"),
                        _ => assert!(z.contains(hero), "{k:?} {a:?}: no alcanza al héroe"),
                    }
                }
            }
        }
    }

    #[test]
    fn the_review_version_is_weaker() {
        assert_eq!(review_hp(200), 140);
    }
}
