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

/// El estado del mouse y las teclas de un cuadro, ya leído (para que la traducción se pueda probar sin ventana).
#[derive(Clone, Debug, Default)]
pub struct Raton {
    pub pos: Vec2,
    /// Clic derecho recién pulsado / mantenido.
    pub clic: bool,
    pub mantenido: bool,
    /// Tecla de habilidad recién soltada: ahí sale (P1).
    pub tecla: Option<Tecla>,
    /// Tecla de habilidad mantenida: se ve el indicador.
    pub apuntando: Option<Tecla>,
    /// 1 o 2 recién pulsado.
    pub usar: Option<u8>,
}

/// Dónde está el mouse. `QZ_RATON=x,y` lo fija (capturas del cursor, 079).
pub fn posicion_raton() -> Vec2 {
    static FIJA: std::sync::OnceLock<Option<Vec2>> = std::sync::OnceLock::new();
    let fija = FIJA.get_or_init(|| {
        let v = std::env::var("QZ_RATON").ok()?;
        let (x, y) = v.split_once(',')?;
        Some(vec2(x.trim().parse().ok()?, y.trim().parse().ok()?))
    });
    fija.unwrap_or_else(|| Vec2::from(mouse_position()))
}

impl Raton {
    /// Lee el mouse y las teclas de macroquad.
    pub fn leer() -> Raton {
        Raton {
            pos: posicion_raton(),
            clic: is_mouse_button_pressed(MouseButton::Right),
            mantenido: is_mouse_button_down(MouseButton::Right),
            tecla: Tecla::TODAS.iter().find(|(_, k)| is_key_released(*k)).map(|(t, _)| *t),
            apuntando: Tecla::TODAS.iter().find(|(_, k)| is_key_down(*k)).map(|(t, _)| *t),
            usar: if is_key_pressed(KeyCode::Key1) {
                Some(1)
            } else if is_key_pressed(KeyCode::Key2) {
                Some(2)
            } else {
                None
            },
        }
    }
}

/// La capa de entrada (077, 078): del mouse y el teclado a una orden. `pantalla_a_mundo` y `objetivo_en` son el
/// *picking* de la vista. Clic derecho: atacar, interactuar o caminar (mantenido sobre el suelo, sigue al cursor);
/// Q W E R D F: al soltar, lanzar hacia el cursor (080, P1); 1 y 2: usar.
pub fn traducir(r: &Raton, pantalla_a_mundo: impl Fn(Vec2) -> Option<Vec2>, objetivo_en: impl Fn(Vec2) -> Option<Objetivo>, siguiendo: &mut bool) -> Option<Intencion> {
    if r.clic {
        let punto = pantalla_a_mundo(r.pos)?;
        let i = intencion_de_clic(objetivo_en(r.pos), punto);
        *siguiendo = matches!(i, Intencion::IrA(_));
        return Some(i);
    }
    if !r.mantenido {
        *siguiendo = false;
    } else if *siguiendo {
        return pantalla_a_mundo(r.pos).map(Intencion::IrA);
    }
    if let Some(t) = r.tecla {
        return Some(Intencion::Lanzar(t, pantalla_a_mundo(r.pos)?));
    }
    r.usar.map(Intencion::Usar)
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

/// La casilla alcanzable desde `yo` más cercana a `meta` (búsqueda en anchura de hasta `tope` casillas) y la ruta
/// hasta ella, sin contar `yo`.
fn lo_mas_cerca(pasa: &dyn Fn(Tile) -> bool, yo: Tile, meta: Tile, tope: usize) -> (Tile, Vec<Tile>) {
    let dist = |t: Tile| (t.0 - meta.0).pow(2) + (t.1 - meta.1).pow(2);
    let mut padre: std::collections::HashMap<Tile, Tile> = std::collections::HashMap::new();
    let mut cola = std::collections::VecDeque::from([yo]);
    padre.insert(yo, yo);
    let mut mejor = yo;
    while let Some(t) = cola.pop_front() {
        if dist(t) < dist(mejor) {
            mejor = t;
        }
        if padre.len() >= tope {
            break;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let n = (t.0 + dx, t.1 + dy);
            if !padre.contains_key(&n) && pasa(n) {
                padre.insert(n, t);
                cola.push_back(n);
            }
        }
    }
    let mut ruta = vec![];
    let mut t = mejor;
    while t != yo {
        ruta.push(t);
        t = padre[&t];
    }
    ruta.reverse();
    (mejor, ruta)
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
                let i = self.seguir(casilla(p));
                // la meta no se alcanza (agua, muro): llegó a lo más cerca que se puede
                if self.ruta.0 != casilla(p) && casilla(self.hero_center()) == self.ruta.0 && !(i.left || i.right || i.up || i.down) {
                    self.orden = None;
                }
                i
            }
            Intencion::Atacar(id) => self.atacar(id),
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
                // la habilidad que da el equipo en esa tecla (080); si no sale, la barra lo muestra
                let _ = self.lanzar_habilidad(t, p);
                Input::default()
            }
            Intencion::Usar(n) => {
                self.orden = None;
                // 1 el consumible, 2 la comida (081)
                if let Some(id) = self.hero.inv.rapido(n == 2) {
                    self.use_consumable(&id);
                }
                Input::default()
            }
            Intencion::Detener => {
                self.orden = None;
                Input::default()
            }
        }
    }

    /// El ataque automático (079): se acerca hasta el alcance del arma, lo mira y golpea al ritmo del arma. Los
    /// ataques recorren el combo (dos golpes y uno pesado que rompe guardias). Se detiene si el enemigo muere, se rinde
    /// o desaparece.
    fn atacar(&mut self, id: u32) -> Input {
        let Some(f) = self.foes.iter().find(|f| f.id == id && f.hittable()) else {
            self.orden = None;
            return Input::default();
        };
        let (cuerpo, pies) = (f.body(), f.center());
        let c = self.hero_center();
        let ataque = self.hero.inv.ataque();
        let d = cuerpo - (c + vec2(0.0, -6.0));
        if d.length() > ataque.alcance {
            // el ritmo sigue contando aunque el golpe lo haya empujado un poco fuera del alcance
            return if (pies - c).length() < 2.5 * TS { hacia(pies - c, 0.5) } else { self.seguir(casilla(pies)) };
        }
        // en alcance: quieto, de frente (por su eje dominante) y un golpe cada 1/ritmo segundos
        self.hero.facing = if d.x.abs() > d.y.abs() {
            if d.x > 0.0 {
                Facing::Derecha
            } else {
                Facing::Izquierda
            }
        } else if d.y > 0.0 {
            Facing::Abajo
        } else {
            Facing::Arriba
        };
        // armas de tiro (081): el ataque es un proyectil hacia el cuerpo del enemigo
        if ataque.proyectil {
            if self.golpe_listo <= 0.0 && self.hero.action == super::fight::Action::Libre {
                self.golpe_listo = 1.0 / ataque.ritmo.max(0.1);
                let f = self.foes.iter().find(|f| f.id == id).cloned().expect("el objetivo existe");
                let (dano, _) = self.gift_damage(super::fight::HIT_DMG[0], &f);
                let origen = c + vec2(0.0, -6.0);
                let vel = 260.0;
                self.hero.swing += 1;
                self.hero_projs.push(super::gift_fx::HeroProj { pos: origen, vel: (cuerpo - origen).normalize_or_zero() * vel, dmg: dano, ttl: ataque.alcance * 1.4 / vel, burn: false, swing: self.hero.swing + 70_000, efectos: [None; 3] });
            }
            return Input::default();
        }
        // cada ataque es el siguiente golpe del combo: el tercero es pesado y rompe la guardia del escudo
        if self.golpe_listo <= 0.0 && self.hero.action == super::fight::Action::Libre {
            self.golpe_listo = 1.0 / ataque.ritmo.max(0.1);
            self.hero.action = super::fight::Action::Golpe { hit: (self.golpes_auto % 3) as usize, t: 0.0, queued: false };
            self.golpes_auto += 1;
        }
        Input::default()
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
            // si no hay ruta (agua, muro, isla), se va a la casilla alcanzable más cercana a la meta (078)
            let (d, ruta) = match path::astar(&pasa, yo, destino, 400_000) {
                Some(r) => (destino, r),
                None => lo_mas_cerca(&pasa, yo, destino, 20_000),
            };
            *dest = d;
            *pasos = ruta;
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
    fn holding_the_click_on_the_ground_follows_the_cursor_but_not_on_a_target() {
        let a_mundo = |p: Vec2| Some(p * 2.0);
        let nada = |_: Vec2| None;
        let mut sig = false;
        let clic = Raton { pos: vec2(10.0, 10.0), clic: true, mantenido: true, ..Default::default() };
        assert_eq!(traducir(&clic, a_mundo, nada, &mut sig), Some(Intencion::IrA(vec2(20.0, 20.0))));
        // mantenido, el cursor se mueve: sigue
        let mueve = Raton { pos: vec2(30.0, 5.0), mantenido: true, ..Default::default() };
        assert_eq!(traducir(&mueve, a_mundo, nada, &mut sig), Some(Intencion::IrA(vec2(60.0, 10.0))));
        // soltó: ya no
        assert_eq!(traducir(&Raton { pos: vec2(40.0, 5.0), ..Default::default() }, a_mundo, nada, &mut sig), None);
        // un clic sobre un enemigo mantenido no lo deja de atacar para caminar
        let mut sig = false;
        let enemigo = |_: Vec2| Some(Objetivo::Enemigo(4));
        assert_eq!(traducir(&clic, a_mundo, enemigo, &mut sig), Some(Intencion::Atacar(4)));
        assert_eq!(traducir(&mueve, a_mundo, enemigo, &mut sig), None);
        // las teclas lanzan hacia el cursor y 1 usa
        let q = Raton { pos: vec2(1.0, 2.0), tecla: Some(Tecla::Q), ..Default::default() };
        assert_eq!(traducir(&q, a_mundo, nada, &mut false), Some(Intencion::Lanzar(Tecla::Q, vec2(2.0, 4.0))));
        assert_eq!(traducir(&Raton { usar: Some(1), ..Default::default() }, a_mundo, nada, &mut false), Some(Intencion::Usar(1)));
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
