//! Combate cenital del héroe (ticket 032, HU-2 y D4 de `docs/definiciones/rpg-cenital.md`). Lógica pura.
//!
//! - **Combo de 3 golpes** hacia donde mira el héroe: cada golpe alcanza un arco frente a él; el tercero es más
//!   lento, más amplio y empuja mucho más.
//! - **Carga:** si mantienes atacar al terminar el primer golpe, cargas; al soltar con la carga lista sale un
//!   **giro** que golpea alrededor.
//! - **Esquiva** con invulnerabilidad; si el golpe llega en los primeros instantes es **esquiva perfecta**
//!   (cámara lenta y bonificación, como en el juego anterior).
//! - **Tonalli:** energía del especial (onda de viento alrededor). Se gasta al usarlo y se recarga golpeando.
//! - **Frenesí:** barra que se llena golpeando; al activarla, 8 s con más daño y velocidad.
//! - **Daño:** `base × (1 + fuerza/20) × multiplicadores − defensa/2`, mínimo 1.

use macroquad::prelude::{vec2, Vec2};

use super::motion::Facing;

/// Duración total de cada golpe del combo.
pub const HIT_DUR: [f32; 3] = [0.26, 0.26, 0.38];
/// Ventana activa (desde, hasta) de cada golpe, en segundos desde que empieza.
pub const HIT_ACTIVE: [(f32, f32); 3] = [(0.07, 0.16), (0.07, 0.16), (0.13, 0.25)];
/// Alcance (radio) y medio ángulo del arco de cada golpe.
pub const HIT_ARC: [(f32, f32); 3] = [(26.0, 1.0), (26.0, 1.0), (32.0, 1.35)];
/// Daño base de cada golpe.
pub const HIT_DMG: [i32; 3] = [4, 4, 7];
/// Empuje (velocidad inicial) de cada golpe.
pub const HIT_KNOCK: [f32; 3] = [70.0, 70.0, 190.0];
/// Desde qué fracción del golpe se puede encadenar el siguiente.
pub const CHAIN_FROM: f32 = 0.35;

/// Carga: tiempo mínimo para que el giro esté listo, y sus valores.
pub const CHARGE_READY: f32 = 0.4;
pub const SPIN_DUR: f32 = 0.34;
pub const SPIN_ACTIVE: (f32, f32) = (0.06, 0.24);
pub const SPIN_RADIUS: f32 = 34.0;
pub const SPIN_DMG: i32 = 10;
pub const SPIN_KNOCK: f32 = 210.0;

/// Esquiva: duración, invulnerabilidad, ventana de esquiva perfecta y velocidad del impulso.
pub const DODGE_DUR: f32 = 0.3;
pub const DODGE_IFRAMES: f32 = 0.24;
pub const PERFECT_WINDOW: f32 = 0.1;
pub const DODGE_SPEED: f32 = 210.0;
/// Pausa tras una esquiva antes de poder esquivar otra vez.
pub const DODGE_COOLDOWN: f32 = 0.2;

/// Tonalli (energía): máximo inicial, costo del especial y ganancia por golpe acertado.
#[cfg(test)]
pub const TONALLI_MAX: f32 = 100.0;
pub const SPECIAL_COST: f32 = 40.0;
pub const TONALLI_PER_HIT: f32 = 6.0;
pub const SPECIAL_DUR: f32 = 0.45;
pub const SPECIAL_ACTIVE: (f32, f32) = (0.12, 0.3);
pub const SPECIAL_RADIUS: f32 = 56.0;
pub const SPECIAL_DMG: i32 = 8;
pub const SPECIAL_KNOCK: f32 = 240.0;

/// Frenesí: ganancia por golpe, duración y multiplicadores.
pub const FRENZY_PER_HIT: f32 = 7.0;
pub const FRENZY_TIME: f32 = 8.0;
pub const FRENZY_DMG: f32 = 1.5;
pub const FRENZY_SPEED: f32 = 1.2;

/// Pausa de impacto (hitstop) por golpe normal y por golpe fuerte.
pub const HITSTOP: f32 = 0.05;
pub const HITSTOP_HEAVY: f32 = 0.09;

/// Lo que está haciendo el héroe.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Action {
    Libre,
    /// Golpe `hit` (0..3) del combo; `t` desde que empezó; `queued` = ya se pidió el siguiente.
    Golpe { hit: usize, t: f32, queued: bool },
    Carga { t: f32 },
    Giro { t: f32 },
    Esquiva { t: f32, dir: Vec2 },
    Especial { t: f32 },
    Herido { t: f32 },
}

/// Duración de la reacción al recibir daño.
pub const HURT_TIME: f32 = 0.3;

/// Vector unitario de una dirección.
pub fn facing_vec(f: Facing) -> Vec2 {
    match f {
        Facing::Abajo => vec2(0.0, 1.0),
        Facing::Arriba => vec2(0.0, -1.0),
        Facing::Izquierda => vec2(-1.0, 0.0),
        Facing::Derecha => vec2(1.0, 0.0),
    }
}

/// ¿El punto `target` cae dentro del arco de radio `r` y medio ángulo `half` frente a `origin` mirando a `dir`?
pub fn in_arc(origin: Vec2, dir: Vec2, target: Vec2, r: f32, half: f32) -> bool {
    let d = target - origin;
    let len = d.length();
    if len > r {
        return false;
    }
    if len < 4.0 {
        return true;
    }
    d.normalize().dot(dir) >= half.cos()
}

/// ¿El golpe `hit` del combo alcanza a `target` (centro del objetivo) desde `origin` (centro del héroe)?
/// (El mundo usa `in_arc` con el arco del golpe activo; esta forma corta es para las pruebas.)
#[cfg(test)]
pub fn hit_reaches(origin: Vec2, facing: Facing, hit: usize, target: Vec2) -> bool {
    let (r, half) = HIT_ARC[hit.min(2)];
    in_arc(origin, facing_vec(facing), target, r, half)
}

/// ¿Está activo el golpe en el instante `t`?
pub fn active(window: (f32, f32), t: f32) -> bool {
    t >= window.0 && t < window.1
}

/// Resultado de que un golpe enemigo alcance al héroe mientras esquiva (o no).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Dodge {
    Perfecta,
    Esquivado,
    Recibe,
}

/// `dodge_t`: segundos desde que empezó la esquiva (`None` si no esquiva).
pub fn dodge_outcome(dodge_t: Option<f32>) -> Dodge {
    match dodge_t {
        Some(t) if t < PERFECT_WINDOW => Dodge::Perfecta,
        Some(t) if t < DODGE_IFRAMES => Dodge::Esquivado,
        _ => Dodge::Recibe,
    }
}

/// Gasta `cost` de tonalli si alcanza; devuelve el nuevo valor o `None` si no alcanza.
pub fn spend(tonalli: f32, cost: f32) -> Option<f32> {
    (tonalli + 1e-4 >= cost).then(|| (tonalli - cost).max(0.0))
}

/// Suma tonalli sin pasar del máximo `max` (el atributo tonalli del héroe, ticket 036).
pub fn gain(tonalli: f32, amount: f32, max: f32) -> f32 {
    (tonalli + amount).min(max)
}

/// Fórmula de daño (D4). `mult` reúne frenesí, dones y golpe crítico.
pub fn damage(base: i32, fuerza: i32, mult: f32, defensa: i32) -> i32 {
    let raw = base as f32 * (1.0 + fuerza as f32 / 20.0) * mult - defensa as f32 / 2.0;
    (raw.round() as i32).max(1)
}

/// Avance del estado de acción en `dt` segundos. `attack_down`/`attack_pressed` son la tecla de atacar.
/// Devuelve el nuevo estado.
pub fn step(a: Action, dt: f32, attack_pressed: bool, attack_down: bool) -> Action {
    match a {
        Action::Golpe { hit, t, queued } => {
            let t = t + dt;
            let dur = HIT_DUR[hit];
            let queued = queued || (attack_pressed && t >= dur * CHAIN_FROM && hit < 2);
            if t >= dur {
                if queued && hit < 2 {
                    Action::Golpe { hit: hit + 1, t: 0.0, queued: false }
                } else if hit == 0 && attack_down {
                    // mantener atacar tras el primer golpe: empieza a cargar
                    Action::Carga { t: 0.0 }
                } else {
                    Action::Libre
                }
            } else {
                Action::Golpe { hit, t, queued }
            }
        }
        Action::Carga { t } => {
            if attack_down {
                Action::Carga { t: t + dt }
            } else if t >= CHARGE_READY {
                Action::Giro { t: 0.0 }
            } else {
                Action::Libre
            }
        }
        Action::Giro { t } => {
            if t + dt >= SPIN_DUR {
                Action::Libre
            } else {
                Action::Giro { t: t + dt }
            }
        }
        Action::Esquiva { t, dir } => {
            if t + dt >= DODGE_DUR {
                Action::Libre
            } else {
                Action::Esquiva { t: t + dt, dir }
            }
        }
        Action::Especial { t } => {
            if t + dt >= SPECIAL_DUR {
                Action::Libre
            } else {
                Action::Especial { t: t + dt }
            }
        }
        Action::Herido { t } => {
            if t + dt >= HURT_TIME {
                Action::Libre
            } else {
                Action::Herido { t: t + dt }
            }
        }
        Action::Libre => {
            if attack_pressed {
                Action::Golpe { hit: 0, t: 0.0, queued: false }
            } else {
                Action::Libre
            }
        }
    }
}

/// ¿Se puede caminar libremente en este estado? (atacando se avanza un poco más lento).
pub fn move_factor(a: Action) -> f32 {
    match a {
        Action::Libre => 1.0,
        Action::Carga { .. } => 0.45,
        Action::Golpe { .. } => 0.25,
        _ => 0.0,
    }
}

/// ¿El héroe es invulnerable en este estado? (equivale a `dodge_outcome` ≠ `Recibe`).
#[cfg(test)]
pub fn invulnerable(a: Action) -> bool {
    matches!(a, Action::Esquiva { t, .. } if t < DODGE_IFRAMES)
}

/// Número que flota sobre un objetivo golpeado.
#[derive(Clone, Debug)]
pub struct FText {
    pub pos: Vec2,
    pub text: String,
    pub t: f32,
    pub big: bool,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_hit_reaches_what_is_in_front_and_not_behind() {
        let o = vec2(100.0, 100.0);
        for f in [Facing::Abajo, Facing::Arriba, Facing::Izquierda, Facing::Derecha] {
            let v = facing_vec(f);
            for hit in 0..3 {
                assert!(hit_reaches(o, f, hit, o + v * 20.0), "{f:?} golpe {hit}: enfrente");
                assert!(!hit_reaches(o, f, hit, o - v * 20.0), "{f:?} golpe {hit}: atrás no");
                assert!(!hit_reaches(o, f, hit, o + v * 60.0), "{f:?} golpe {hit}: muy lejos no");
            }
            // en diagonal hacia el frente sí (el arco abre ~57° a cada lado; el tercero más)
            let side = vec2(v.y, -v.x);
            assert!(hit_reaches(o, f, 0, o + (v + side * 0.9).normalize() * 18.0));
            assert!(!hit_reaches(o, f, 0, o + side * 20.0), "de lado puro, el golpe normal no");
            assert!(hit_reaches(o, f, 2, o + (v * 0.25 + side).normalize() * 20.0), "el tercero barre más ancho");
        }
    }

    #[test]
    fn the_third_hit_pushes_harder_and_hits_harder() {
        let (k, d, t) = (HIT_KNOCK.to_vec(), HIT_DMG.to_vec(), HIT_DUR.to_vec());
        assert!(k[2] > k[0] * 2.0 && k[2] > k[1] * 2.0);
        assert!(d[2] > d[0]);
        assert!(t[2] > t[0], "y es más lento");
    }

    #[test]
    fn dodge_windows_perfect_then_evade_then_hit() {
        assert_eq!(dodge_outcome(Some(0.02)), Dodge::Perfecta);
        assert_eq!(dodge_outcome(Some(PERFECT_WINDOW + 0.01)), Dodge::Esquivado);
        assert_eq!(dodge_outcome(Some(DODGE_IFRAMES + 0.01)), Dodge::Recibe);
        assert_eq!(dodge_outcome(None), Dodge::Recibe);
        assert!(invulnerable(Action::Esquiva { t: 0.1, dir: Vec2::X }));
        assert!(!invulnerable(Action::Esquiva { t: 0.28, dir: Vec2::X }));
    }

    #[test]
    fn tonalli_is_spent_by_the_special_and_refilled_by_hitting() {
        assert_eq!(spend(100.0, SPECIAL_COST), Some(60.0));
        assert_eq!(spend(39.0, SPECIAL_COST), None, "no alcanza");
        let mut t = 0.0;
        for _ in 0..7 {
            t = gain(t, TONALLI_PER_HIT, TONALLI_MAX);
        }
        assert!(spend(t, SPECIAL_COST).is_some(), "7 golpes recargan un especial");
        assert_eq!(gain(98.0, 10.0, TONALLI_MAX), TONALLI_MAX, "no pasa del máximo");
    }

    #[test]
    fn damage_scales_with_strength_and_never_drops_below_one() {
        assert_eq!(damage(4, 0, 1.0, 0), 4);
        assert_eq!(damage(4, 20, 1.0, 0), 8, "fuerza 20 duplica");
        assert_eq!(damage(4, 0, 1.5, 0), 6, "frenesí ×1.5");
        assert_eq!(damage(4, 0, 1.0, 4), 2, "la defensa resta la mitad");
        assert_eq!(damage(1, 0, 1.0, 99), 1, "mínimo 1");
    }

    #[test]
    fn the_combo_chains_only_when_asked_and_charging_needs_holding() {
        let dt = 1.0 / 60.0;
        // tocar atacar una vez: un golpe y vuelve a libre
        let mut a = step(Action::Libre, dt, true, true);
        assert!(matches!(a, Action::Golpe { hit: 0, .. }));
        for _ in 0..30 {
            a = step(a, dt, false, false);
        }
        assert_eq!(a, Action::Libre);
        // pedir el siguiente a mitad del golpe: encadena hasta el tercero
        let mut a = step(Action::Libre, dt, true, true);
        let mut seen = vec![0];
        for i in 0..80 {
            // se deja de pedir golpes en cuanto sale el tercero
            let press = i % 8 == 7 && seen.len() < 3;
            a = step(a, dt, press, press);
            if let Action::Golpe { hit, .. } = a {
                if seen.last() != Some(&hit) {
                    seen.push(hit);
                }
            }
        }
        assert_eq!(seen, vec![0, 1, 2]);
        assert_eq!(a, Action::Libre, "tras el tercero se acaba el combo");
        // mantener atacar: carga, y al soltar con la carga lista sale el giro
        let mut a = step(Action::Libre, dt, true, true);
        for _ in 0..50 {
            a = step(a, dt, false, true);
        }
        assert!(matches!(a, Action::Carga { t } if t >= CHARGE_READY));
        a = step(a, dt, false, false);
        assert!(matches!(a, Action::Giro { .. }));
        // soltar antes de tiempo no da giro
        let a = step(Action::Carga { t: 0.1 }, dt, false, false);
        assert_eq!(a, Action::Libre);
    }
}
