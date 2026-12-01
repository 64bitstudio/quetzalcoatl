//! Atributos, experiencia y niveles (ticket 036, HU-3 de `docs/definiciones/rpg-cenital.md`).
//!
//! La curva y el crecimiento viven en `assets/datos/progresion.ron` (incluido en el binario). Los atributos del
//! héroe son la suma de su nivel, su equipo (ticket 037) y los dones de la mazmorra actual, que se pierden al
//! salir de ella.

use std::ops::Add;
use std::sync::OnceLock;

use serde::Deserialize;

/// Los cinco atributos (D: vida, fuerza, tonalli, defensa, agilidad).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
pub struct Attrs {
    pub vida: i32,
    pub fuerza: i32,
    pub tonalli: i32,
    pub defensa: i32,
    pub agilidad: i32,
}

impl Add for Attrs {
    type Output = Attrs;
    fn add(self, o: Attrs) -> Attrs {
        Attrs { vida: self.vida + o.vida, fuerza: self.fuerza + o.fuerza, tonalli: self.tonalli + o.tonalli, defensa: self.defensa + o.defensa, agilidad: self.agilidad + o.agilidad }
    }
}

#[derive(Clone, Copy, Debug, Deserialize)]
pub struct Growth {
    pub vida: f32,
    pub fuerza: f32,
    pub tonalli: f32,
    pub defensa: f32,
    pub agilidad: f32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Progresion {
    pub nivel_max: u32,
    pub xp_base: f32,
    pub xp_exponente: f32,
    pub base: Attrs,
    pub por_nivel: Growth,
}

pub fn progresion() -> &'static Progresion {
    static P: OnceLock<Progresion> = OnceLock::new();
    P.get_or_init(|| ron::from_str(include_str!("../../assets/datos/progresion.ron")).expect("assets/datos/progresion.ron"))
}

/// Experiencia necesaria para pasar del nivel `level` al siguiente (0 en el tope).
pub fn xp_to_next(level: u32) -> u32 {
    let p = progresion();
    if level >= p.nivel_max {
        return 0;
    }
    (p.xp_base * (level as f32).powf(p.xp_exponente)).round() as u32
}

/// Atributos propios de un nivel.
pub fn attrs_at(level: u32) -> Attrs {
    let p = progresion();
    let n = (level.max(1) - 1) as f32;
    let g = &p.por_nivel;
    p.base + Attrs { vida: (g.vida * n) as i32, fuerza: (g.fuerza * n) as i32, tonalli: (g.tonalli * n) as i32, defensa: (g.defensa * n) as i32, agilidad: (g.agilidad * n) as i32 }
}

/// Velocidad extra por agilidad (fracción).
pub fn agility_speed(agilidad: i32) -> f32 {
    1.0 + agilidad.max(0) as f32 * 0.005
}

/// Nivel y experiencia acumulada dentro del nivel.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub level: u32,
    pub xp: u32,
}

impl Default for Level {
    fn default() -> Self {
        Level { level: 1, xp: 0 }
    }
}

impl Level {
    /// Suma experiencia; devuelve cuántos niveles subió. En el tope la experiencia deja de acumularse.
    pub fn gain(&mut self, xp: u32) -> u32 {
        let max = progresion().nivel_max;
        let mut ups = 0;
        self.xp += xp;
        while self.level < max && self.xp >= xp_to_next(self.level) {
            self.xp -= xp_to_next(self.level);
            self.level += 1;
            ups += 1;
        }
        if self.level >= max {
            self.xp = 0;
        }
        ups
    }

    /// Fracción hacia el siguiente nivel (para la barra).
    pub fn progress(&self) -> f32 {
        let n = xp_to_next(self.level);
        if n == 0 {
            1.0
        } else {
            self.xp as f32 / n as f32
        }
    }
}

/// Experiencia acumulada total necesaria para llegar a `level` desde el 1.
#[cfg(test)]
pub fn total_xp(level: u32) -> u32 {
    (1..level).map(xp_to_next).sum()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_curve_from_1_to_30_grows_smoothly() {
        let p = progresion();
        assert_eq!(p.nivel_max, 30);
        let steps: Vec<u32> = (1..30).map(xp_to_next).collect();
        for w in steps.windows(2) {
            assert!(w[1] > w[0], "la curva siempre sube: {w:?}");
            assert!(w[1] as f32 / w[0] as f32 <= 3.0, "salto absurdo: {w:?}");
        }
        // a partir del nivel 5 cada nivel cuesta a lo más 40% más que el anterior
        for l in 5..29 {
            assert!(xp_to_next(l + 1) as f32 / xp_to_next(l) as f32 <= 1.4, "salto del {l} al {}", l + 1);
        }
        assert_eq!(xp_to_next(30), 0, "tope 30");
        // orden de magnitud razonable para 8–12 h: nivel 30 pide miles, no millones
        let total = total_xp(30);
        assert!((5_000..60_000).contains(&total), "experiencia total al 30: {total}");
    }

    #[test]
    fn levelling_up_raises_attributes_as_the_data_says() {
        let a1 = attrs_at(1);
        assert_eq!(a1, progresion().base);
        let a2 = attrs_at(2);
        assert_eq!(a2.vida, a1.vida + 2);
        assert_eq!(a2.fuerza, a1.fuerza + 1);
        let a30 = attrs_at(30);
        assert_eq!(a30.fuerza, 29);
        assert_eq!(a30.defensa, 14, "0.5 por nivel, redondeado hacia abajo");
        for l in 1..30 {
            let (a, b) = (attrs_at(l), attrs_at(l + 1));
            assert!(b.vida > a.vida && b.fuerza > a.fuerza && b.defensa >= a.defensa, "subir de nivel nunca baja atributos");
        }
        let mut lv = Level::default();
        assert_eq!(lv.gain(xp_to_next(1) + xp_to_next(2) + 1), 2);
        assert_eq!(lv, Level { level: 3, xp: 1 });
        // en el tope ya no acumula
        let mut top = Level { level: 30, xp: 0 };
        assert_eq!(top.gain(99_999), 0);
        assert_eq!(top.xp, 0);
    }
}
