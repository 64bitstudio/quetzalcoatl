//! Movimiento cenital (ticket 027, HU-1 y decisiones D1/D2 de `docs/definiciones/rpg-cenital.md`).
//!
//! Lógica pura y probada:
//! - **Dirección** de 8 vías con velocidad normalizada (la diagonal no es más rápida).
//! - **Colisión por ejes** (primero x, luego y) de una caja AABB de pies contra la cuadrícula.
//! - **Deslizamiento en esquinas** ("corner nudge"): si al avanzar recto chocas de canto con una esquina y el
//!   hueco está a ≤ `NUDGE` px, la caja se corre hacia el hueco en vez de atorarse.
//! - **Abismos**: caes cuando el centro de los pies está sobre un abismo; reapareces en el último suelo firme.
//! - **Cámara** con zona muerta, acotada al mapa (o centrada si el mapa es más chico que la vista).
//! - **Orden de dibujo** por profundidad (y-sort): lo que está más abajo en pantalla se dibuja al final.

use macroquad::prelude::{vec2, Rect, Vec2};

/// Tamaño de tile en unidades de mundo (el mismo de toda la vida del juego).
pub const TS: f32 = 16.0;
/// Máximo que la caja se corre sola para librar una esquina.
pub const NUDGE: f32 = 4.0;

/// Lo que el movimiento necesita saber del mapa.
pub trait Grid {
    /// Muro, agua profunda u objeto sólido: no se puede pisar.
    fn solid(&self, tx: i32, ty: i32) -> bool;
    /// Abismo: se puede pisar, pero te caes.
    fn pit(&self, tx: i32, ty: i32) -> bool;
}

/// Las 4 direcciones en que mira un personaje (los sprites son de 4 direcciones).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Facing {
    #[default]
    Abajo,
    Arriba,
    Izquierda,
    Derecha,
}

impl Facing {
    /// Hacia dónde mira según la dirección de movimiento. En diagonal conserva el eje que ya tenía, para que el
    /// sprite no parpadee entre dos direcciones.
    pub fn from_dir(d: Vec2, current: Facing) -> Facing {
        if d == Vec2::ZERO {
            return current;
        }
        let horizontal = || if d.x < 0.0 { Facing::Izquierda } else { Facing::Derecha };
        let vertical = || if d.y < 0.0 { Facing::Arriba } else { Facing::Abajo };
        if d.x != 0.0 && d.y != 0.0 {
            match current {
                Facing::Izquierda | Facing::Derecha => horizontal(),
                _ => vertical(),
            }
        } else if d.x != 0.0 {
            horizontal()
        } else {
            vertical()
        }
    }

    pub fn vec(self) -> Vec2 {
        match self {
            Facing::Abajo => vec2(0.0, 1.0),
            Facing::Arriba => vec2(0.0, -1.0),
            Facing::Izquierda => vec2(-1.0, 0.0),
            Facing::Derecha => vec2(1.0, 0.0),
        }
    }
}

/// Dirección de entrada normalizada a partir de las 4 teclas.
pub fn input_dir(left: bool, right: bool, up: bool, down: bool) -> Vec2 {
    let d = vec2((right as i32 - left as i32) as f32, (down as i32 - up as i32) as f32);
    if d == Vec2::ZERO {
        d
    } else {
        d.normalize()
    }
}

fn tile(v: f32) -> i32 {
    (v / TS).floor() as i32
}

/// ¿La caja toca algún tile sólido? (bordes derecho e inferior exclusivos).
pub fn overlaps_solid(g: &impl Grid, r: Rect) -> bool {
    let (x0, x1) = (tile(r.x), tile(r.x + r.w - 0.001));
    let (y0, y1) = (tile(r.y), tile(r.y + r.h - 0.001));
    (y0..=y1).any(|ty| (x0..=x1).any(|tx| g.solid(tx, ty)))
}

/// Mueve la caja en un eje. Devuelve la nueva posición y si chocó.
fn move_axis(g: &impl Grid, pos: Vec2, size: Vec2, amount: f32, horizontal: bool) -> (Vec2, bool) {
    if amount == 0.0 {
        return (pos, false);
    }
    let mut p = pos;
    if horizontal {
        p.x += amount;
    } else {
        p.y += amount;
    }
    if !overlaps_solid(g, Rect::new(p.x, p.y, size.x, size.y)) {
        return (p, false);
    }
    // pegarse al borde del tile que estorba
    if horizontal {
        p.x = if amount > 0.0 { (tile(p.x + size.x - 0.001) as f32) * TS - size.x } else { (tile(p.x) + 1) as f32 * TS };
    } else {
        p.y = if amount > 0.0 { (tile(p.y + size.y - 0.001) as f32) * TS - size.y } else { (tile(p.y) + 1) as f32 * TS };
    }
    // si el ajuste no basta (paso más largo que un tile), no se mueve
    if overlaps_solid(g, Rect::new(p.x, p.y, size.x, size.y)) {
        return (pos, true);
    }
    (p, true)
}

/// Busca cuánto correr la caja en el eje perpendicular para librar una esquina al avanzar `amount` en el eje
/// principal. Prueba primero el lado más cercano; `None` si el hueco está a más de `NUDGE`.
fn nudge(g: &impl Grid, pos: Vec2, size: Vec2, amount: f32, horizontal: bool) -> Option<f32> {
    let step = 0.5;
    let mut k = step;
    while k <= NUDGE + 1e-4 {
        for s in [-k, k] {
            let mut p = pos;
            if horizontal {
                p.y += s;
                p.x += amount;
            } else {
                p.x += s;
                p.y += amount;
            }
            let shifted = if horizontal { Rect::new(pos.x, pos.y + s, size.x, size.y) } else { Rect::new(pos.x + s, pos.y, size.x, size.y) };
            if !overlaps_solid(g, shifted) && !overlaps_solid(g, Rect::new(p.x, p.y, size.x, size.y)) {
                return Some(s);
            }
        }
        k += step;
    }
    None
}

/// Mueve la caja de pies (`pos` es su esquina superior izquierda) por `delta`, primero en x y luego en y, con
/// deslizamiento en esquinas cuando el movimiento es recto. Devuelve la nueva posición y si hubo choque.
pub fn move_and_slide(g: &impl Grid, pos: Vec2, size: Vec2, delta: Vec2) -> (Vec2, bool) {
    let (mut p, hit_x) = move_axis(g, pos, size, delta.x, true);
    let (p2, hit_y) = move_axis(g, p, size, delta.y, false);
    p = p2;
    let mut hit = hit_x || hit_y;
    // corner nudge: solo si el movimiento es en un solo eje (en diagonal el deslizamiento ya lo da la colisión por ejes)
    if hit_x && delta.y == 0.0 {
        if let Some(s) = nudge(g, p, size, delta.x, true) {
            let corr = s.signum() * delta.x.abs().min(s.abs());
            p.y += corr;
            hit = false;
        }
    } else if hit_y && delta.x == 0.0 {
        if let Some(s) = nudge(g, p, size, delta.y, false) {
            let corr = s.signum() * delta.y.abs().min(s.abs());
            p.x += corr;
            hit = false;
        }
    }
    (p, hit)
}

/// ¿El centro de los pies está sobre un abismo?
pub fn over_pit(g: &impl Grid, pos: Vec2, size: Vec2) -> bool {
    let c = pos + size / 2.0;
    g.pit(tile(c.x), tile(c.y))
}

/// ¿La caja entera está sobre suelo firme? (sirve de punto de reaparición).
pub fn firm_ground(g: &impl Grid, pos: Vec2, size: Vec2) -> bool {
    let corners = [pos, pos + vec2(size.x - 0.001, 0.0), pos + vec2(0.0, size.y - 0.001), pos + size - Vec2::splat(0.001)];
    corners.iter().all(|c| !g.pit(tile(c.x), tile(c.y)) && !g.solid(tile(c.x), tile(c.y)))
}

/// Daño de caer a un abismo.
pub const PIT_DAMAGE: i32 = 1;

/// Resultado de caer: vida que queda (nunca menos de 0) y dónde reaparecer.
pub fn fall(hp: i32, last_safe: Vec2) -> (i32, Vec2) {
    ((hp - PIT_DAMAGE).max(0), last_safe)
}

/// Cámara con zona muerta: el objetivo puede moverse dentro de un rectángulo central de tamaño `dead` sin
/// mover la cámara. Se acota al mundo; si el mundo es más chico que la vista en un eje, se centra.
pub fn follow(cam: Vec2, target: Vec2, dead: Vec2, view: Vec2, world: Vec2) -> Vec2 {
    let mut c = cam;
    let center = c + view / 2.0;
    for (axis, (t, ce)) in [(target.x, center.x), (target.y, center.y)].into_iter().enumerate() {
        let half = if axis == 0 { dead.x } else { dead.y } / 2.0;
        let shift = if t > ce + half { t - (ce + half) } else if t < ce - half { t - (ce - half) } else { 0.0 };
        if axis == 0 {
            c.x += shift;
        } else {
            c.y += shift;
        }
    }
    let clamp = |v: f32, vw: f32, ww: f32| if ww <= vw { (ww - vw) / 2.0 } else { v.clamp(0.0, ww - vw) };
    vec2(clamp(c.x, view.x, world.x), clamp(c.y, view.y, world.y))
}

/// Orden de dibujo por profundidad: índices de menor a mayor `y` de los pies (estable ante empates).
pub fn draw_order(feet_y: &[f32]) -> Vec<usize> {
    let mut idx: Vec<usize> = (0..feet_y.len()).collect();
    idx.sort_by(|&a, &b| feet_y[a].total_cmp(&feet_y[b]));
    idx
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Mapa de prueba a partir de texto: `#` sólido, `o` abismo, lo demás suelo.
    struct M(Vec<Vec<u8>>);
    impl M {
        fn new(rows: &[&str]) -> M {
            M(rows.iter().map(|r| r.bytes().collect()).collect())
        }
        fn at(&self, tx: i32, ty: i32) -> u8 {
            if ty < 0 || tx < 0 || ty as usize >= self.0.len() || tx as usize >= self.0[ty as usize].len() {
                return b'#';
            }
            self.0[ty as usize][tx as usize]
        }
    }
    impl Grid for M {
        fn solid(&self, tx: i32, ty: i32) -> bool {
            self.at(tx, ty) == b'#'
        }
        fn pit(&self, tx: i32, ty: i32) -> bool {
            self.at(tx, ty) == b'o'
        }
    }

    const FEET: Vec2 = Vec2::new(10.0, 6.0);

    fn walk(m: &M, mut p: Vec2, d: Vec2, frames: usize) -> Vec2 {
        for _ in 0..frames {
            p = move_and_slide(m, p, FEET, d).0;
        }
        p
    }

    #[test]
    fn diagonal_is_as_fast_as_straight() {
        let s = input_dir(false, true, false, false).length();
        let d = input_dir(false, true, false, true).length();
        assert!((s - 1.0).abs() < 1e-6 && (d - 1.0).abs() < 1e-6);
        assert_eq!(input_dir(true, true, false, false), Vec2::ZERO, "izquierda + derecha se anulan");
        let diag = input_dir(true, false, true, false);
        assert!((diag.x - diag.y).abs() < 1e-6 && diag.x < 0.0);
    }

    #[test]
    fn walls_stop_you_and_you_end_flush_against_them() {
        let m = M::new(&["######", "#....#", "#....#", "######"]);
        let p = walk(&m, vec2(20.0, 20.0), vec2(1.5, 0.0), 100);
        assert_eq!(p.x, 5.0 * TS - FEET.x, "pegado al muro derecho");
        let p = walk(&m, vec2(20.0, 20.0), vec2(0.0, -1.5), 100);
        assert_eq!(p.y, TS, "pegado al muro de arriba");
        // nunca termina dentro de un muro, desde ninguna dirección
        for d in [vec2(1.3, 0.7), vec2(-1.1, 1.9), vec2(-2.0, -2.0), vec2(0.3, 1.7)] {
            let p = walk(&m, vec2(30.0, 25.0), d, 200);
            assert!(!overlaps_solid(&m, Rect::new(p.x, p.y, FEET.x, FEET.y)), "dentro del muro con {d:?}");
        }
    }

    #[test]
    fn walking_diagonally_into_a_wall_slides_along_it() {
        let m = M::new(&["########", "#......#", "#......#", "########"]);
        let start = vec2(20.0, 20.0);
        let p = walk(&m, start, vec2(1.0, -1.0), 30);
        assert_eq!(p.y, TS, "contra el muro de arriba");
        assert!(p.x > start.x + 20.0, "pero sigue avanzando en x: {p:?}");
    }

    #[test]
    fn corner_nudge_frees_corners_up_to_4_px() {
        // pasillo de 1 tile de ancho hacia arriba en la columna 2
        let m = M::new(&["#####", "##.##", "#...#", "#...#", "#####"]);
        let col = 2.0 * TS;
        for off in [-4.0, -2.0, 2.0, 3.0, 4.0] {
            // la caja mide 10, el pasillo 16: centrada cabe con 3 px de holgura por lado; con off desalineada
            let x = col + 3.0 + off;
            let p = walk(&m, vec2(x, 2.5 * TS), vec2(0.0, -1.0), 60);
            assert!(p.y < 1.5 * TS, "con {off} px de desfase debió entrar al pasillo: {p:?}");
        }
        // a más de 4 px (más allá de la holgura) se atora
        let x = col + 3.0 + 3.0 + NUDGE + 2.0;
        let p = walk(&m, vec2(x, 2.5 * TS), vec2(0.0, -1.0), 60);
        assert!(p.y >= 2.0 * TS - 0.01, "demasiado desfasado, no entra: {p:?}");
    }

    #[test]
    fn falling_into_a_pit_costs_life_and_returns_to_firm_ground() {
        let m = M::new(&["#####", "#.o.#", "#####"]);
        let safe = vec2(TS + 3.0, TS + 5.0);
        assert!(firm_ground(&m, safe, FEET));
        let over = vec2(2.0 * TS + 3.0, TS + 5.0);
        assert!(over_pit(&m, over, FEET));
        assert!(!firm_ground(&m, over, FEET));
        // con medio pie en el borde no caes: cuenta el centro
        assert!(!over_pit(&m, vec2(2.0 * TS - 6.0, TS + 5.0), FEET));
        assert_eq!(fall(5, safe), (4, safe));
        assert_eq!(fall(0, safe).0, 0, "la vida no baja de 0");
    }

    #[test]
    fn y_sort_draws_lower_entities_last() {
        assert_eq!(draw_order(&[50.0, 10.0, 30.0]), vec![1, 2, 0]);
        assert_eq!(draw_order(&[5.0, 5.0, 1.0]), vec![2, 0, 1], "empates estables");
    }

    #[test]
    fn camera_has_a_dead_zone_and_stays_in_bounds() {
        let view = vec2(384.0, 216.0);
        let world = vec2(1000.0, 600.0);
        let dead = vec2(48.0, 32.0);
        let cam = vec2(100.0, 100.0);
        let center = cam + view / 2.0;
        assert_eq!(follow(cam, center + vec2(20.0, -10.0), dead, view, world), cam, "dentro de la zona muerta no se mueve");
        let c = follow(cam, center + vec2(40.0, 0.0), dead, view, world);
        assert_eq!(c.x, cam.x + 16.0);
        assert_eq!(follow(cam, vec2(-500.0, -500.0), dead, view, world), Vec2::ZERO, "acotada al mapa");
        let small = follow(cam, vec2(0.0, 0.0), dead, view, vec2(200.0, 100.0));
        assert_eq!(small, vec2(-92.0, -58.0), "mapa chico: centrado");
    }

    #[test]
    fn facing_follows_movement_and_keeps_axis_in_diagonals() {
        assert_eq!(Facing::from_dir(vec2(1.0, 0.0), Facing::Abajo), Facing::Derecha);
        assert_eq!(Facing::from_dir(vec2(0.0, -1.0), Facing::Derecha), Facing::Arriba);
        assert_eq!(Facing::from_dir(vec2(0.7, 0.7), Facing::Derecha), Facing::Derecha);
        assert_eq!(Facing::from_dir(vec2(0.7, 0.7), Facing::Arriba), Facing::Abajo);
        assert_eq!(Facing::from_dir(Vec2::ZERO, Facing::Izquierda), Facing::Izquierda);
    }
}
