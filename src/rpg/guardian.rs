//! Guardianes del Mictlán (ticket 043) y jefes mayores (ticket 044: Tezcatlipoca, Itzpapálotl y Mictlantecuhtli,
//! con una tercera fase al bajar a la cuarta parte de su vida). Lógica pura.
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
        FoeKind::Tezcatlipoca => ("Tezcatlipoca", "Espejo humeante, señor de la noche"),
        FoeKind::Itzpapalotl => ("Itzpapálotl", "Mariposa de obsidiana"),
        FoeKind::Mictlantecuhtli => ("Mictlantecuhtli", "Señor del Mictlán"),
        _ => ("", ""),
    }
}

/// Guardián de cada nivel (en 3, 6 y 9, los jefes mayores).
pub fn of_level(level: u8) -> Option<FoeKind> {
    match level {
        1 => Some(FoeKind::GuardianPerro),
        2 => Some(FoeKind::GuardianCerro),
        3 => Some(FoeKind::Tezcatlipoca),
        6 => Some(FoeKind::Itzpapalotl),
        9 => Some(FoeKind::Mictlantecuhtli),
        4 => Some(FoeKind::GuardianViento),
        5 => Some(FoeKind::GuardianBandera),
        7 => Some(FoeKind::GuardianJaguar),
        8 => Some(FoeKind::GuardianAhuizotl),
        _ => None,
    }
}

/// ¿Es uno de los tres jefes mayores? (tienen tercera fase)
pub fn is_major(k: FoeKind) -> bool {
    matches!(k, FoeKind::Tezcatlipoca | FoeKind::Itzpapalotl | FoeKind::Mictlantecuhtli)
}

/// Patrón de ataques de un guardián o jefe en su fase (0, 1 o 2).
pub fn pattern(k: FoeKind, phase: u8) -> &'static [Attack] {
    use Attack::*;
    match (k, phase) {
        // Tezcatlipoca: navajas de obsidiana, desaparece en su espejo humeante y reaparece junto a ti, humo
        (FoeKind::Tezcatlipoca, 0) => &[Rafaga, Emergen(1), Anillo(48.0)],
        (FoeKind::Tezcatlipoca, 1) => &[Invoca(FoeKind::Jaguar, 1), Cruz(false), Emergen(2), Rafaga],
        (FoeKind::Tezcatlipoca, _) => &[Cruz(true), Emergen(3), Rafaga, Anillo(56.0)],
        // Itzpapálotl: lluvia de plumas de obsidiana, picada, y sus tzitzimime
        (FoeKind::Itzpapalotl, 0) => &[Rocas(3), Embestida(120.0)],
        (FoeKind::Itzpapalotl, 1) => &[Invoca(FoeKind::Tzitzimitl, 2), Rocas(4), Embestida(130.0), Cruz(true)],
        (FoeKind::Itzpapalotl, _) => &[Rocas(4), Cruz(true), Embestida(140.0), Rocas(4)],
        // Mictlantecuhtli: zarpazos de hueso, ondas de muerte, huesos que caen y su ejército
        (FoeKind::Mictlantecuhtli, 0) => &[Zarpazo, Anillo(60.0), Rocas(3)],
        (FoeKind::Mictlantecuhtli, 1) => &[Invoca(FoeKind::Esqueleto, 3), Anillo(64.0), Rocas(4), Rafaga],
        (FoeKind::Mictlantecuhtli, _) => &[Invoca(FoeKind::Tzitzimitl, 1), Cruz(true), Anillo(72.0), Rocas(4), Rafaga],
        (k, p) => guardian_pattern(k, p >= 1),
    }
}

fn guardian_pattern(k: FoeKind, phase2: bool) -> &'static [Attack] {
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

/// Las preparaciones se acortan en cada fase.
pub fn windup_mult(phase: u8) -> f32 {
    match phase {
        0 => 1.0,
        1 => 0.72,
        _ => 0.6,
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
    /// Tercera fase (solo los jefes mayores, a la cuarta parte de la vida).
    pub phase3: bool,
    /// Ya invocó (una vez por fase).
    pub summoned: bool,
    /// Versión de repaso (la mazmorra ya estaba superada).
    pub review: bool,
    /// Ataque en curso.
    pub current: Option<Attack>,
}

impl Boss {
    pub fn phase(&self) -> u8 {
        if self.phase3 {
            2
        } else if self.phase2 {
            1
        } else {
            0
        }
    }

    /// Siguiente ataque del patrón (se salta la invocación si ya se hizo en esta fase).
    pub fn next(&mut self, k: FoeKind) -> Attack {
        let p = pattern(k, self.phase());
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

    /// Entra en fase 2 a la mitad de la vida y, los jefes mayores, en fase 3 a la cuarta parte. Devuelve si
    /// acaba de cambiar de fase.
    pub fn check_phase(&mut self, k: FoeKind, hp: i32, max: i32) -> bool {
        if !self.phase2 && hp * 2 <= max {
            self.phase2 = true;
            self.idx = 0;
            self.summoned = false;
            return true;
        }
        if is_major(k) && self.phase2 && !self.phase3 && hp * 4 <= max {
            self.phase3 = true;
            self.idx = 0;
            self.summoned = false;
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
            let k = of_level(l).unwrap_or_else(|| panic!("nivel {l} sin guardián"));
            let (n, t) = name(k);
            assert!(!n.is_empty() && !t.is_empty());
            assert!(n.chars().chain(t.chars()).all(crate::font::has_glyph));
            assert_eq!(is_major(k), [3, 6, 9].contains(&l));
        }
    }

    #[test]
    fn phase_two_is_more_aggressive_and_summons_only_once() {
        for k in GUARDIANS {
            assert!(pattern(k, 1).len() >= pattern(k, 0).len(), "{k:?}");
            assert!(windup_mult(1) < windup_mult(0));
            let mut b = Boss::default();
            assert!(!b.check_phase(k, 60, 100));
            assert!(b.check_phase(k, 50, 100), "a la mitad entra en fase 2");
            assert!(!b.check_phase(k, 10, 100), "los guardianes no tienen fase 3");
            let summons = (0..40).map(|_| b.next(k)).filter(|a| matches!(a, Attack::Invoca(..))).count();
            assert!(summons <= 1, "{k:?} invocó {summons} veces");
        }
    }

    #[test]
    fn every_attack_marks_a_zone_that_reaches_the_hero_or_starts_at_the_guardian() {
        let from = vec2(100.0, 100.0);
        let hero = vec2(160.0, 120.0);
        for k in GUARDIANS.iter().chain(MAJORS.iter()).copied() {
            for phase in 0..3u8 {
                for a in pattern(k, phase) {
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

    const MAJORS: [FoeKind; 3] = [FoeKind::Tezcatlipoca, FoeKind::Itzpapalotl, FoeKind::Mictlantecuhtli];

    #[test]
    fn major_bosses_have_three_phases_each_harsher_and_summon_once_per_phase() {
        for k in MAJORS {
            let mut b = Boss::default();
            assert_eq!(b.phase(), 0);
            assert!(b.check_phase(k, 50, 100));
            assert_eq!(b.phase(), 1);
            assert!(!b.check_phase(k, 30, 100));
            assert!(b.check_phase(k, 25, 100), "a la cuarta parte, fase 3");
            assert_eq!(b.phase(), 2);
            assert!(windup_mult(2) < windup_mult(1));
            // las tres fases se distinguen
            assert_ne!(pattern(k, 0), pattern(k, 1));
            assert_ne!(pattern(k, 1), pattern(k, 2));
            let mut b = Boss { phase2: true, ..Default::default() };
            let s1 = (0..30).filter(|_| matches!(b.next(k), Attack::Invoca(..))).count();
            assert!(s1 <= 1, "{k:?}: invocó {s1} veces en una fase");
        }
    }

    #[test]
    fn the_review_version_is_weaker() {
        assert_eq!(review_hp(200), 140);
    }
}
