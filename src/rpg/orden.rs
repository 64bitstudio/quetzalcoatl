//! Intenciones (ticket 077, `docs/definiciones/combate-mouse-y-build.md` D1): el mundo recibe órdenes —ir a un punto,
//! atacar a un enemigo, interactuar con algo, lanzar una habilidad— en vez de teclas. El mouse (con el *picking* de la
//! vista isométrica) y los pilotos las producen; `World::mandar` las ejecuta cuadro a cuadro con la ruta A*.
use macroquad::prelude::*;

use super::world::Input;

/// Algo del mundo a lo que se puede apuntar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Objetivo {
    /// Un enemigo vivo, por su id estable (`Foe::id`).
    Enemigo(u32),
    /// Un guerrero rendido (071), por su id.
    Rendido(u32),
    /// Un habitante o compañero, por su letra.
    Habitante(u8),
    /// Un altar (casilla).
    Altar((i32, i32)),
    /// La boca de una dimensión (casilla).
    Boca((i32, i32)),
}

/// Las teclas de habilidad (D8). Hasta el ticket 080 se reparten entre las acciones de hoy (ver `Tecla::accion`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tecla {
    Q,
    W,
    E,
    R,
    D,
    F,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Intencion {
    /// Caminar hasta ese punto (píxeles cenitales del mundo).
    IrA(Vec2),
    /// Fijar al enemigo como objetivo y atacarlo.
    Atacar(u32),
    /// Ir junto a algo y hablar, capturar, orar o entrar.
    Interactuar(Objetivo),
    /// Lanzar la habilidad de esa tecla hacia ese punto.
    Lanzar(Tecla, Vec2),
    /// Usar el consumible (1) o la comida (2).
    Usar(u8),
    Detener,
}

/// Lo que un piloto (o la capa de entrada) manda en un cuadro: una orden, si hay, y las teclas que no son órdenes
/// (avanzar el diálogo, elegir opción, saltar la escena).
#[derive(Clone, Copy, Debug, Default)]
pub struct Mando {
    pub orden: Option<Intencion>,
    pub input: Input,
}

impl Mando {
    pub fn teclas(input: Input) -> Mando {
        Mando { orden: None, input }
    }

    pub fn orden(i: Intencion) -> Mando {
        Mando { orden: Some(i), input: Input::default() }
    }
}

impl Tecla {
    pub const TODAS: [(Tecla, KeyCode); 6] = [(Tecla::Q, KeyCode::Q), (Tecla::W, KeyCode::W), (Tecla::E, KeyCode::E), (Tecla::R, KeyCode::R), (Tecla::D, KeyCode::D), (Tecla::F, KeyCode::F)];
}

/// La capa de entrada (077): del mouse y el teclado a una orden. `pantalla_a_mundo` y `objetivo_en` son el *picking*
/// de la vista. Clic derecho: atacar, interactuar o caminar; Q W E R D F: lanzar hacia el cursor; 1 y 2: usar.
pub fn leer(pantalla_a_mundo: impl Fn(Vec2) -> Option<Vec2>, objetivo_en: impl Fn(Vec2) -> Option<Objetivo>) -> Option<Intencion> {
    let raton = Vec2::from(mouse_position());
    if is_mouse_button_pressed(MouseButton::Right) {
        let punto = pantalla_a_mundo(raton)?;
        return Some(intencion_de_clic(objetivo_en(raton), punto));
    }
    if let Some((t, _)) = Tecla::TODAS.iter().find(|(_, k)| is_key_pressed(*k)) {
        return Some(Intencion::Lanzar(*t, pantalla_a_mundo(raton)?));
    }
    if is_key_pressed(KeyCode::Key1) {
        return Some(Intencion::Usar(1));
    }
    if is_key_pressed(KeyCode::Key2) {
        return Some(Intencion::Usar(2));
    }
    None
}

/// Lo que significa un clic derecho: atacar si hay un enemigo debajo, interactuar si hay otra cosa, caminar si no.
pub fn intencion_de_clic(objetivo: Option<Objetivo>, punto: Vec2) -> Intencion {
    match objetivo {
        Some(Objetivo::Enemigo(id)) => Intencion::Atacar(id),
        Some(o) => Intencion::Interactuar(o),
        None => Intencion::IrA(punto),
    }
}

/// Un blanco en pantalla: su rectángulo, su profundidad (más es más cerca de la cámara) y qué es.
#[derive(Clone, Copy, Debug)]
pub struct Blanco {
    pub rect: Rect,
    pub hondo: f32,
    pub que: Objetivo,
}

/// Lo que hay bajo el punto de la pantalla: de los blancos que lo contienen, el más cercano a la cámara.
pub fn elegir(blancos: &[Blanco], p: Vec2) -> Option<Objetivo> {
    blancos.iter().filter(|b| b.rect.contains(p)).max_by(|a, b| a.hondo.total_cmp(&b.hondo)).map(|b| b.que)
}

// ---------------------------------------------------------------- el mundo ejecuta las órdenes

use super::motion::{Facing, TS};
use super::path::{self, Tile};
use super::world::World;

fn casilla(p: Vec2) -> Tile {
    ((p.x / TS).floor() as i32, (p.y / TS).floor() as i32)
}

/// Flechas hacia `d`, con un margen para no temblar al llegar.
fn hacia(d: Vec2, margen: f32) -> Input {
    Input { left: d.x < -margen, right: d.x > margen, up: d.y < -margen, down: d.y > margen, ..Default::default() }
}

impl World {
    /// Da una orden. Si es la que ya corre, sigue (la ruta no se recalcula); `Detener` la quita.
    pub fn ordenar(&mut self, i: Intencion) {
        if i == Intencion::Detener {
            self.orden = None;
        } else if self.orden != Some(i) {
            self.orden = Some(i);
            self.ruta.2 = 0;
        }
    }

    /// Un cuadro con un mando: la orden (si trae) se toma, y la orden en curso se vuelve movimiento y acciones que se
    /// suman a las teclas del mando. En conversaciones, escenas y fundidos la orden espera.
    pub fn mandar(&mut self, dt: f32, m: Mando) {
        if let Some(o) = m.orden {
            self.ordenar(o);
        }
        let mut input = m.input;
        if self.orden.is_some() && self.talk.is_none() && self.scene.is_none() && !self.fade.busy() && self.viaje.is_none() {
            let c = self.conducir();
            if c.left || c.right || c.up || c.down {
                (input.left, input.right, input.up, input.down) = (c.left, c.right, c.up, c.down);
            }
            input.talk |= c.talk;
            input.attack |= c.attack;
            input.attack_down |= c.attack_down;
            input.special |= c.special;
            input.frenzy |= c.frenzy;
            input.rafaga |= c.rafaga;
            input.planeo |= c.planeo;
            input.use_item |= c.use_item;
            input.dodge |= c.dodge;
        }
        self.update(dt, input);
    }

    /// Dónde está aquello a lo que apunta un objetivo (píxeles del mundo), si sigue ahí.
    pub fn posicion_de(&self, o: Objetivo) -> Option<Vec2> {
        match o {
            Objetivo::Enemigo(id) | Objetivo::Rendido(id) => self.foes.iter().find(|f| f.id == id).map(|f| f.center()),
            Objetivo::Habitante(k) => self.npcs().into_iter().find(|(l, _)| *l == k).map(|(_, p)| p),
            Objetivo::Altar(t) | Objetivo::Boca(t) => Some(vec2(t.0 as f32 * TS + 8.0, t.1 as f32 * TS + 8.0)),
        }
    }

    /// La orden en curso, vuelta teclas para este cuadro. Al cumplirse, la orden se quita.
    fn conducir(&mut self) -> Input {
        let Some(o) = self.orden else { return Input::default() };
        self.ruta.2 += 1;
        let c = self.hero_center();
        match o {
            Intencion::IrA(p) => {
                if (p - c).length() < 4.0 || (casilla(c) == casilla(p) && self.ruta.2 > 240) {
                    self.orden = None;
                    return Input::default();
                }
                if casilla(c) == casilla(p) {
                    return hacia(p - c, 2.0);
                }
                self.seguir(casilla(p))
            }
            Intencion::Atacar(id) => match self.foes.iter().find(|f| f.id == id && f.hittable()) {
                Some(f) => self.pelear_contra(f, self.ruta.2),
                None => {
                    self.orden = None;
                    Input::default()
                }
            },
            Intencion::Interactuar(obj) => {
                let listo = match obj {
                    Objetivo::Habitante(k) => self.npc_in_reach() == Some(k),
                    Objetivo::Rendido(id) | Objetivo::Enemigo(id) => self.rendido_al_alcance().is_some_and(|i| self.foes[i].id == id),
                    Objetivo::Altar(t) => self.altar_in_reach() == Some((t.0 as usize, t.1 as usize)),
                    Objetivo::Boca(t) => self.boca_al_alcance().is_some_and(|(b, _)| b == t),
                };
                if listo {
                    self.orden = None;
                    return Input { talk: true, ..Default::default() };
                }
                let Some(p) = self.posicion_de(obj) else {
                    self.orden = None;
                    return Input::default();
                };
                // ya cerca: se arrima directo (el choque lo detiene a su lado)
                if (p - c).length() < 2.5 * TS {
                    hacia(p - c, 2.0)
                } else {
                    self.seguir(casilla(p))
                }
            }
            Intencion::Lanzar(t, p) => {
                self.orden = None;
                self.hero.facing = Facing::from_dir(p - c, self.hero.facing);
                // hasta el ticket 080 las teclas se reparten entre las acciones de hoy
                let mut i = hacia(p - c, 0.5);
                match t {
                    Tecla::Q => i.special = true,
                    Tecla::W => {
                        i.attack = true;
                        i.attack_down = true;
                    }
                    Tecla::E => i.dodge = true,
                    Tecla::R => i.frenzy = true,
                    Tecla::D => i.rafaga = true,
                    Tecla::F => i.planeo = true,
                }
                i
            }
            Intencion::Usar(_) => {
                self.orden = None;
                Input { use_item: true, ..Default::default() }
            }
            Intencion::Detener => {
                self.orden = None;
                Input::default()
            }
        }
    }

    /// Camina hacia la casilla `meta` (o la pisable de al lado más cercana) por una ruta A* que se guarda y solo se
    /// recalcula si cambia la meta o el héroe se sale de ella (074).
    fn seguir(&mut self, meta: Tile) -> Input {
        let c = self.hero_center();
        let yo = casilla(c);
        let zone = &self.zone;
        let pasa = |t: Tile| path::walkable(zone, t);
        let destino = if pasa(meta) {
            meta
        } else {
            [(0, 1), (1, 0), (-1, 0), (0, -1), (1, 1), (-1, 1), (1, -1), (-1, -1)]
                .iter()
                .map(|(dx, dy)| (meta.0 + dx, meta.1 + dy))
                .filter(|&t| pasa(t))
                .min_by_key(|t| (t.0 - yo.0).pow(2) + (t.1 - yo.1).pow(2))
                .unwrap_or(meta)
        };
        let (dest, pasos, _) = &mut self.ruta;
        // el punto más avanzado de la ruta que queda al lado del héroe; si no hay, se recalcula
        let junto = |pasos: &[Tile]| pasos.iter().rposition(|t| (t.0 - yo.0).abs() <= 1 && (t.1 - yo.1).abs() <= 1);
        if *dest != destino || junto(pasos).is_none() {
            *dest = destino;
            *pasos = path::astar(&pasa, yo, destino, 400_000).unwrap_or_default();
            pasos.insert(0, yo);
        }
        let siguiente = junto(pasos).map(|k| pasos[k]).unwrap_or(destino);
        // un paso en diagonal se da por la casilla de al lado que esté libre (si no, la esquina lo detiene)
        let (dx, dy) = ((siguiente.0 - yo.0).signum(), (siguiente.1 - yo.1).signum());
        let siguiente = if dx != 0 && dy != 0 && (siguiente.0 - yo.0).abs() <= 1 && (siguiente.1 - yo.1).abs() <= 1 {
            if pasa((yo.0 + dx, yo.1)) {
                (yo.0 + dx, yo.1)
            } else if pasa((yo.0, yo.1 + dy)) {
                (yo.0, yo.1 + dy)
            } else {
                siguiente
            }
        } else {
            siguiente
        };
        hacia(vec2(siguiente.0 as f32 * TS + 8.0, siguiente.1 as f32 * TS + 8.0) - c, 3.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_right_click_attacks_interacts_or_walks() {
        let p = vec2(10.0, 20.0);
        assert_eq!(intencion_de_clic(Some(Objetivo::Enemigo(7)), p), Intencion::Atacar(7));
        assert_eq!(intencion_de_clic(Some(Objetivo::Rendido(3)), p), Intencion::Interactuar(Objetivo::Rendido(3)));
        assert_eq!(intencion_de_clic(Some(Objetivo::Habitante(b't')), p), Intencion::Interactuar(Objetivo::Habitante(b't')));
        assert_eq!(intencion_de_clic(None, p), Intencion::IrA(p));
    }

    #[test]
    fn picking_takes_the_one_closest_to_the_camera_when_they_overlap() {
        let b = |x: f32, hondo: f32, que| Blanco { rect: Rect::new(x, 0.0, 20.0, 40.0), hondo, que };
        let blancos = [b(0.0, 10.0, Objetivo::Habitante(b't')), b(10.0, 30.0, Objetivo::Enemigo(1)), b(5.0, 20.0, Objetivo::Rendido(2))];
        assert_eq!(elegir(&blancos, vec2(15.0, 10.0)), Some(Objetivo::Enemigo(1)), "el de adelante");
        assert_eq!(elegir(&blancos, vec2(2.0, 10.0)), Some(Objetivo::Habitante(b't')));
        assert_eq!(elegir(&blancos, vec2(100.0, 10.0)), None);
    }
}
