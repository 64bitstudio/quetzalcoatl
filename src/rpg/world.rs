//! Estado del modo cenital: zona actual, héroe, cámara, transiciones, avisos y conversaciones con los
//! habitantes (tickets 027–031).

use macroquad::prelude::*;

use super::motion::{self, Facing, TS};
use super::ground::Ground;
use super::zone::{self, Cell, Fade, Zone};
use super::fight;
use super::inventory::Inventory;
use super::stats::{self, Attrs, Level};
use super::traps::{Trap, TrapKind};
use super::foe::{Foe, FoeKind};
use super::Art;
use super::script::{self, Conv, Efecto, Facts};
use std::collections::{BTreeMap, BTreeSet};
use crate::art::mix;
use crate::light::Light;
use crate::art::{hash, hex, VH, VW};
use crate::font;

pub use super::zone::FEET;
/// Velocidad al caminar (unidades por segundo).
pub const SPEED: f32 = 82.0;
/// Duración de la caída a un abismo antes de reaparecer.
const FALL_TIME: f32 = 0.45;
/// Invulnerabilidad tras reaparecer.
const SAFE_TIME: f32 = 1.0;
/// Tiempo en pantalla de un aviso.
pub(super) const NOTICE_TIME: f32 = 3.0;

#[derive(Clone, Copy, Debug, Default)]
pub struct Input {
    pub left: bool,
    pub right: bool,
    pub up: bool,
    pub down: bool,
    /// Hablar / avanzar el diálogo (pulsación).
    pub talk: bool,
    /// Usar el primer consumible que cura (atajo).
    pub use_item: bool,
    /// Cambiar la orden del grupo (G).
    pub order: bool,
    /// Arriba y abajo recién pulsados (elegir opciones de diálogo, ticket 048).
    pub nav_up: bool,
    pub nav_down: bool,
    /// Cambiar de líder (Q, ticket 046).
    pub switch: bool,
    /// Atacar: pulsación y mantenida (carga).
    pub attack: bool,
    pub attack_down: bool,
    pub dodge: bool,
    pub special: bool,
    pub frenzy: bool,
    /// El viento (070): ráfaga (V) y planeo (B).
    pub rafaga: bool,
    pub planeo: bool,
}

impl Input {
    /// Las flechas giradas 45° para la vista isométrica del mundo abierto (067): arriba en pantalla es (−1, −1) en
    /// el mundo, derecha es (+1, −1).
    pub fn isometrica(mut self) -> Input {
        let sx = self.right as i32 - self.left as i32;
        let sy = self.down as i32 - self.up as i32;
        let (wx, wy) = (sx + sy, sy - sx);
        self.left = wx < 0;
        self.right = wx > 0;
        self.up = wy < 0;
        self.down = wy > 0;
        self
    }

    pub fn keyboard() -> Input {
        Input {
            // solo mouse (078): se camina con clic derecho; QWER, D y F son habilidades y 1 y 2 consumibles (los
            // traduce `orden::leer` con el mouse). El teclado ya no mueve.
            left: false,
            right: false,
            up: false,
            down: false,
            talk: [KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space].iter().any(|k| is_key_pressed(*k)),
            attack: false,
            attack_down: false,
            dodge: false,
            special: false,
            rafaga: false,
            planeo: false,
            frenzy: false,
            use_item: false,
            order: is_key_pressed(KeyCode::G),
            nav_up: is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W),
            nav_down: is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S),
            switch: is_key_pressed(KeyCode::Tab),
        }
    }

    /// Recorrido fijo del piloto: rodea los pilares, roza el agua y cae una vez al abismo.
    pub fn auto(frame: u32) -> Input {
        const PLAN: [(u32, (bool, bool, bool, bool)); 6] = [
            (70, (false, true, false, true)),
            (50, (false, true, false, false)),
            (40, (false, false, false, true)),
            (60, (true, false, false, false)),
            (40, (false, false, true, false)),
            (60, (false, true, true, false)),
        ];
        let total: u32 = PLAN.iter().map(|p| p.0).sum();
        let mut f = frame % total;
        for (len, (l, r, u, d)) in PLAN {
            if f < len {
                return Input { left: l, right: r, up: u, down: d, ..Default::default() };
            }
            f -= len;
        }
        Input::default()
    }
}

pub struct Hero {
    /// Esquina superior izquierda de la caja de pies.
    pub pos: Vec2,
    pub facing: Facing,
    pub hp: i32,
    pub max_hp: i32,
    pub falls: u32,
    pub(super) last_safe: Vec2,
    pub(super) fall_t: Option<f32>,
    /// Invulnerabilidad tras recibir daño o reaparecer (parpadea).
    pub(super) safe_t: f32,
    pub(super) walk_t: f32,
    pub(super) moving: bool,
    /// Combate (ticket 032).
    pub action: fight::Action,
    pub tonalli: f32,
    /// Barra de frenesí (0..100) y tiempo que le queda activo.
    pub frenzy: f32,
    pub frenzy_t: f32,
    pub(super) dodge_cd: f32,
    /// Cada golpe nuevo tiene su número: un enemigo recibe una sola vez cada golpe.
    pub(super) swing: u32,
    pub(super) swing_key: (u8, usize),
    pub fuerza: i32,
    pub defensa: i32,
    pub agilidad: i32,
    tonalli_max: f32,
    pub perfects: u32,
    /// Nivel y experiencia (ticket 036).
    pub level: Level,
    /// Bolsa y equipo puesto (ticket 037).
    pub inv: Inventory,
    /// Atributos que dan los dones de la mazmorra actual: se pierden al salir de ella.
    pub boons: Attrs,
    /// Moneda (cacao). Al caer se pierde la mitad de lo que no se ha gastado (P1).
    pub cacao: u32,
    /// Dones y Códices de la mazmorra actual (ticket 042).
    pub gifts: super::gifts::Gifts,
    /// Contraataque tras una esquiva perfecta: segundos que quedan y multiplicador.
    pub counter_t: f32,
    pub counter_mult: i32,
    /// Ráfaga cortante: daño de la esquiva en curso y a quién ya cortó.
    pub(super) dodge_cut: Option<i32>,
    pub(super) dodge_cut_hit: Vec<usize>,
}

impl Hero {
    pub fn new(pos: Vec2) -> Hero {
        let mut h = Hero {
            pos,
            facing: Facing::Abajo,
            hp: 12,
            max_hp: 12,
            falls: 0,
            last_safe: pos,
            fall_t: None,
            safe_t: 0.0,
            walk_t: 0.0,
            moving: false,
            action: fight::Action::Libre,
            tonalli: 100.0,
            frenzy: 0.0,
            frenzy_t: 0.0,
            dodge_cd: 0.0,
            swing: 0,
            swing_key: (0, 0),
            fuerza: 0,
            defensa: 0,
            agilidad: 0,
            tonalli_max: 100.0,
            perfects: 0,
            level: Level::default(),
            inv: Inventory::default(),
            boons: Attrs::default(),
            cacao: 0,
            gifts: Default::default(),
            counter_t: 0.0,
            counter_mult: 2,
            dodge_cut: None,
            dodge_cut_hit: Vec::new(),
        };
        h.recompute();
        h.hp = h.max_hp;
        h.tonalli = h.tonalli_max;
        h
    }

    /// Atributos efectivos: nivel + equipo + dones de la mazmorra.
    pub fn attrs(&self) -> Attrs {
        stats::attrs_at(self.level.level) + self.inv.bonus() + self.boons
    }

    /// Recalcula los valores derivados de los atributos (vida máxima, fuerza, defensa, tonalli máximo).
    pub fn recompute(&mut self) {
        let a = self.attrs();
        self.max_hp = a.vida.max(1);
        self.hp = self.hp.min(self.max_hp);
        self.fuerza = a.fuerza;
        self.defensa = a.defensa;
        self.agilidad = a.agilidad;
        self.tonalli_max = a.tonalli.max(1) as f32;
        self.tonalli = self.tonalli.min(self.tonalli_max);
    }

    pub fn tonalli_max(&self) -> f32 {
        self.tonalli_max
    }
}

/// El viento de Ehécatl (070): una ráfaga corta y rápida, o un planeo que cruza agua y baja riscos.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Soplo {
    #[default]
    Nada,
    /// Segundos que quedan y dirección.
    Rafaga(f32, Vec2),
    /// Segundos que quedan, dirección y altura de donde salió (no sube por encima).
    Planeo(f32, Vec2, i32),
}

pub const RAFAGA_DUR: f32 = 0.22;
pub const RAFAGA_VEL: f32 = 290.0;
pub const RAFAGA_COOL: f32 = 1.0;
pub const RAFAGA_TONALLI: f32 = 8.0;
pub const PLANEO_DUR: f32 = 0.8;
pub const PLANEO_VEL: f32 = 115.0;
pub const PLANEO_COOL: f32 = 2.0;
pub const PLANEO_TONALLI: f32 = 15.0;

/// El mundo visto por quien planea: el agua y los bordes de riscos no más altos que el punto de salida no estorban.
struct Planeo<'a> {
    zone: &'a Zone,
    alt0: i32,
}

impl motion::Grid for Planeo<'_> {
    fn solid(&self, tx: i32, ty: i32) -> bool {
        match self.zone.at(tx, ty) {
            Cell::Agua => false,
            Cell::Muro => match &self.zone.abierto {
                Some(m) => m.casilla(tx, ty).alt as i32 > self.alt0 + crate::mundo::SUBIDA,
                None => true,
            },
            _ => self.zone.solid(tx, ty),
        }
    }
    fn pit(&self, _: i32, _: i32) -> bool {
        false
    }
}

/// La dirección en que mira el héroe, como vector (cenital: abajo es +y).
fn mirada(f: Facing) -> Vec2 {
    match f {
        Facing::Abajo => vec2(0.0, 1.0),
        Facing::Arriba => vec2(0.0, -1.0),
        Facing::Izquierda => vec2(-1.0, 0.0),
        Facing::Derecha => vec2(1.0, 0.0),
    }
}

/// Un rango por cautivos (`assets/datos/rangos.ron`, ticket 071).
#[derive(serde::Deserialize, Clone, Debug)]
pub struct Rango {
    pub cautivos: u32,
    pub nombre: String,
    pub atuendo: u8,
}

#[derive(serde::Deserialize)]
struct Rangos {
    rangos: Vec<Rango>,
}

pub fn rangos() -> &'static Vec<Rango> {
    static R: std::sync::OnceLock<Vec<Rango>> = std::sync::OnceLock::new();
    R.get_or_init(|| ron::from_str::<Rangos>(include_str!("../../assets/datos/rangos.ron")).expect("assets/datos/rangos.ron").rangos)
}

/// El rango que corresponde a tantos cautivos.
pub fn rango(cautivos: u32) -> &'static Rango {
    rangos().iter().rev().find(|r| cautivos >= r.cautivos).unwrap_or(&rangos()[0])
}

/// Un habitante del mundo abierto (`assets/historia/habitantes.ron`, ticket 074).
#[derive(serde::Deserialize)]
struct Habitante {
    actor: String,
    lugar: String,
    cerca: (i32, i32),
    #[serde(default)]
    si: Vec<super::script::Cond>,
}

#[derive(serde::Deserialize)]
struct Habitantes {
    habitantes: Vec<Habitante>,
}

fn habitantes() -> &'static Vec<Habitante> {
    static H: std::sync::OnceLock<Vec<Habitante>> = std::sync::OnceLock::new();
    H.get_or_init(|| ron::from_str::<Habitantes>(include_str!("../../assets/historia/habitantes.ron")).expect("assets/historia/habitantes.ron").habitantes)
}

/// Pone a los habitantes de la era (074) en la casilla pisable más cercana a su lugar, sobre el mundo tal como está
/// (con sus obras). Se repite cuando las obras cambian, para que ninguna casa nueva les caiga encima.
fn colocar_habitantes(zone: &mut Zone) {
    let cu = crate::mundo::cuenca::cuenca();
    let letras: Vec<u8> = habitantes().iter().filter_map(|h| super::script::actor(&h.actor).and_then(|a| a.letra)).map(|l| l as u8).collect();
    zone.extra.retain(|_, c| !matches!(c, Cell::Npc(k) if letras.contains(k)));
    for h in habitantes() {
        let Some(l) = cu.lugares.iter().find(|l| l.nombre == h.lugar) else { continue };
        let Some(letra) = super::script::actor(&h.actor).and_then(|a| a.letra) else { continue };
        let (lx, ly) = crate::mundo::cuenca::Cuenca::en_mundo(l);
        let p = cerca_pisable(zone, (lx + h.cerca.0, ly + h.cerca.1), None);
        zone.extra.insert(p, Cell::Npc(letra as u8));
        if !h.si.is_empty() {
            zone.presence.insert(letra as u8, h.si.clone());
        }
    }
}

/// La ruta de una orden: destino, casillas y cuadros que lleva la orden (074, 077).
pub(super) type RutaPiloto = ((i32, i32), Vec<(i32, i32)>, u32);

/// Datos del reloj del mundo (`assets/datos/reloj.ron`, ticket 069).
#[derive(serde::Deserialize)]
pub struct Reloj {
    pub minutos_por_segundo: f32,
    pub hora_inicial: f32,
    pub fecha_inicial: (i64, i64),
}

pub fn reloj() -> &'static Reloj {
    static R: std::sync::OnceLock<Reloj> = std::sync::OnceLock::new();
    R.get_or_init(|| ron::from_str(include_str!("../../assets/datos/reloj.ron")).expect("assets/datos/reloj.ron"))
}

/// Cuánta luz de sol hay a esa hora (1 de día; ~0.3 de noche; amanecer y atardecer suaves).
pub fn luz_del_dia(hora: f32) -> f32 {
    let h = hora.rem_euclid(24.0);
    let s = |a: f32, b: f32, x: f32| ((x - a) / (b - a)).clamp(0.0, 1.0);
    let dia = s(5.0, 7.0, h) * (1.0 - s(18.0, 20.0, h));
    0.3 + 0.7 * dia
}

/// La casilla pisable más cercana a `t` (en espiral), con una vecina pisable abajo para hablarle y distinta de
/// `evita` (067: las casas del islote dependen del mapa de la cuenca).
fn cerca_pisable(z: &Zone, t: (i32, i32), evita: Option<(i32, i32)>) -> (i32, i32) {
    use super::motion::Grid;
    let libre = |x: i32, y: i32| !z.solid(x, y) && !z.pit(x, y);
    for r in 0i32..12 {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() != r && dy.abs() != r {
                    continue;
                }
                let c = (t.0 + dx, t.1 + dy);
                if Some(c) != evita && Some((c.0, c.1 + 1)) != evita && libre(c.0, c.1) && libre(c.0, c.1 + 1) {
                    return c;
                }
            }
        }
    }
    t
}

pub struct World {
    pub zone: Zone,
    /// Al salir del mundo abierto (a una mazmorra), su zona y dónde estaba el héroe, para volver ahí (067).
    pub mundo_vuelta: Option<(Zone, Vec2)>,
    /// Modo dios (073): nada daña al héroe. Para los pilotos (`QZ_DIOS=1`).
    pub dios: bool,
    /// Entradas del códice recién descubiertas, para avisar (075; las vacía el bucle del juego).
    pub codice_avisos: Vec<String>,
    /// Qué opción elige el piloto de la era en cada decisión (074).
    pub piloto_opcion: usize,
    /// Se están aplicando los efectos de una escena: las escenas que pidan esperan su turno (074).
    en_efectos_de_escena: bool,
    /// La orden en curso (077): ir a, atacar, interactuar... la ejecuta `conducir` cada cuadro.
    pub orden: Option<super::orden::Intencion>,
    /// Segundos para el siguiente golpe del ataque automático (079).
    pub(super) golpe_listo: f32,
    /// Segundos de enfriamiento de cada habilidad: Q W E R D F (080).
    pub enfriamientos: [f32; 6],
    /// Destello del área de la última habilidad: centro, radio y tiempo (080).
    pub fx_area: Option<(Vec2, f32, f32)>,
    /// Ataques automáticos dados (el combo sigue de uno a otro).
    pub(super) golpes_auto: u32,
    /// Ruta de la orden en curso: destino y casillas (se recalcula si cambia el destino o el héroe se sale de ella).
    pub(super) ruta: RutaPiloto,
    /// Lo explorado del mundo abierto, una casilla por bit (se guarda, 068).
    pub explorado: crate::iso::hud::Explorado,
    /// Era (1 = la fundación) y año de la historia (068; los mueve el reloj y la era, 069 y 074).
    pub era: u32,
    pub anio: i32,
    /// Minutos de juego transcurridos en el mundo abierto (reloj del mundo, 069).
    pub minutos: f64,
    /// El viento (070): soplo en curso y enfriamientos de la ráfaga y el planeo.
    pub soplo: Soplo,
    pub rafaga_cool: f32,
    pub planeo_cool: f32,
    /// Altares del viento despiertos (casillas, 070) y el menú de viaje abierto (cursor).
    pub altares: std::collections::BTreeSet<(i32, i32)>,
    pub viaje: Option<usize>,
    /// Terreno horneado de la zona actual (lo hornea el bucle con `Ground::step`).
    pub ground: Ground,
    /// Lo pone el bucle: ¿ya están horneados los trozos visibles? El fundido de entrada los espera.
    pub ground_ready: bool,
    pub hero: Hero,
    pub cam: Vec2,
    pub time: f32,
    pub fade: Fade,
    /// Las salidas se arman al pisar suelo que no es salida (al llegar estás junto a una y no debe dispararse).
    exits_armed: bool,
    /// Avisos ya mostrados, por (zona, disparador): cada uno sale una sola vez.
    pub seen: Vec<(String, u8)>,
    pub(super) notice: Option<(String, f32)>,
    /// Progreso que abre diálogos (por ahora se lee del guardado del juego de plataformas, sin escribirlo).
    /// Diálogos ya vistos (ids).
    pub seen_dialogs: BTreeSet<String>,
    /// Conversación abierta: (habitante, diálogo, línea).
    /// Conversación abierta (motor de guion, ticket 048).
    pub talk: Option<Conv>,
    /// Escena en curso, escenas vistas, la que espera a que termine la actual y los sonidos que pidió (049).
    pub scene: Option<super::scene::Run>,
    pub seen_scenes: BTreeSet<String>,
    pub queued_scene: Option<usize>,
    pub scene_sounds: Vec<String>,
    /// Misiones (ticket 050).
    pub quests: BTreeMap<String, super::quests::QuestState>,
    /// Registro de partida (ticket 058).
    pub log: super::save::Registro,
    /// Récords locales de la mazmorra del día, por fecha `AAAA-MM-DD` (ticket 057).
    pub tonalli: BTreeMap<String, super::delve::DailyRecord>,
    /// Efectos de sonido pedidos en este cuadro (los toca `sound.rs` y vacía la lista, ticket 056).
    pub sfx: Vec<super::music::Sfx>,
    /// Tienda abierta: tianguis o artesano (ticket 055). Mientras está abierta, el mundo espera.
    pub shop: Option<super::shop::Shop>,
    /// Enemigos y muñecos de la zona.
    pub foes: Vec<Foe>,
    pub ftexts: Vec<fight::FText>,
    /// Pausa de impacto y cámara lenta (esquiva perfecta).
    pub hitstop: f32,
    pub slowmo: f32,
    pub shake: f32,
    /// Flechas enemigas en vuelo.
    pub projs: Vec<Proj>,
    /// Enemigos derrotados en total.
    pub kills: u32,
    /// Trampas de la zona (ticket 035).
    pub traps: Vec<Trap>,
    /// Dónde se reaparece al caer: zona y altar (ticket 039). Sin altar, en el inicio de la zona.
    pub respawn: (String, Option<(usize, usize)>),
    /// Caído: segundos desde que la vida llegó a 0.
    pub dead: Option<f32>,
    pub deaths: u32,
    /// Segundos jugados en la partida.
    pub play_time: f64,
    /// El bucle debe guardar la ranura (se tocó un altar o se cayó).
    pub want_save: bool,
    /// Mazmorra que se está recorriendo (ticket 040).
    pub delve: Option<super::delve::Delve>,
    pub pickups: Vec<super::delve::Pickup>,
    /// La sala tenía enemigos al entrar (para marcarla limpia cuando caen todos).
    pub room_had_foes: bool,
    pub(super) lock_hint: f32,
    /// Efectos de los dones (ticket 042).
    pub hero_projs: Vec<super::gift_fx::HeroProj>,
    pub(super) fx: Vec<(super::gift_fx::Fx, f32)>,
    pub(super) whirl_t: f32,
    pub(super) whirl_tick: f32,
    pub(super) fire_rain: Vec<(Vec2, f32)>,
    pub(super) humo_t: f32,
    /// Se recibió daño en esta sala (Códice del Maíz) y tiempo en ella (Códice del Sol).
    pub(super) room_hurt: bool,
    pub(super) room_time: f32,
    /// Oferta de un dios abierta (sala de don).
    pub offer: Option<super::gifts::Offer>,
    pub(super) offer_cool: f32,
    /// Experiencia ganada en la sala actual (Códice del Sol).
    pub(super) room_xp: u32,
    /// Presentación de un guardián en pantalla (segundos).
    pub boss_intro: f32,
    /// Grupo de compañeros (ticket 045).
    pub party: super::party::Party,
    pub(super) ally_swing: u32,
    /// Quién lleva el control: `None` es Quetzalcóatl; `Some(i)`, el miembro `i` del grupo (ticket 046).
    pub leader: Option<usize>,
    /// Quetzalcóatl cayó pero el grupo sigue en pie: se levanta al terminar el combate.
    pub hero_down: bool,
    /// Grito de guerra del águila (ticket 047): segundos que quedan y % de daño extra del grupo.
    pub war_cry: f32,
    pub war_cry_pct: i32,
    /// Progreso de las mazmorras y banderas de la historia (se guardan con la partida).
    pub dungeons: std::collections::BTreeMap<u8, super::save::Mazmorra>,
    pub flags: std::collections::BTreeMap<String, i32>,
}

/// Cuánto dura la pantalla de "Caíste" antes de reaparecer.
pub const DEATH_TIME: f32 = 1.6;

/// Proyectil enemigo (ticket 033).
#[derive(Clone, Copy, Debug)]
pub struct Proj {
    pub pos: Vec2,
    pub vel: Vec2,
    pub dmg: i32,
    pub ttl: f32,
}

/// Un cuadro del giro (ticket 032).
fn draw_spin(s: &crate::canvas::Spr, base: Vec2, flip: bool) {
    s.draw(base.x, base.y - 0.5, flip, 0.5, WHITE, false);
}

/// Velocidad del héroe según lo que hace y si puede girar.
fn fight_motion(h: &Hero, dir: Vec2) -> (Vec2, bool) {
    let gift_speed = 1.0 + h.gifts.build.stat_mods(1).speed_add;
    let pasiva = 1.0 + h.inv.pasiva(|p| if let super::inventory::Pasiva::Velocidad(v) = p { Some(v) } else { None }) / 100.0;
    let speed = SPEED * stats::agility_speed(h.agilidad) * gift_speed * pasiva * if h.frenzy_t > 0.0 { fight::FRENZY_SPEED } else { 1.0 };
    match h.action {
        fight::Action::Esquiva { dir: d, t } => {
            // Plumas de quetzal (antes Doble salto): la esquiva llega más lejos
            let far = if h.gifts.build.has(crate::boons::BoonId::DobleSalto) { 1.5 } else { 1.0 };
            (d * fight::DODGE_SPEED * far * (1.0 - t / fight::DODGE_DUR * 0.6), false)
        }
        fight::Action::Golpe { hit, t, .. } => {
            // pequeño paso adelante al soltar el golpe
            let lunge = if t < fight::HIT_ACTIVE[hit].1 { 40.0 } else { 0.0 };
            (fight::facing_vec(h.facing) * lunge + dir * speed * fight::move_factor(h.action), false)
        }
        a => (dir * speed * fight::move_factor(a), fight::move_factor(a) > 0.0),
    }
}

/// Letra de habitante de un compañero (para hablarle).
pub fn ally_npc(k: super::party::AllyKind) -> Option<u8> {
    match k {
        super::party::AllyKind::Xolotl => Some(b'x'),
        super::party::AllyKind::Cihuacoatl => Some(b'c'),
        super::party::AllyKind::Aguila => Some(b'g'),
        _ => None,
    }
}

/// Estado que se compara entre cuadros para decidir los efectos de sonido.
struct SoundSnap {
    swing: u32,
    foes_hp: i32,
    zone: String,
    hp: i32,
    perfects: u32,
    dodging: bool,
    level: u32,
    boss_intro: f32,
    altar: Option<(usize, usize)>,
    bag: u32,
}

/// Id de actor del guion de cada letra del mapa.
pub fn actor_id(kind: u8) -> &'static str {
    script::actor_of_letter(kind).map(|a| a.id.as_str()).unwrap_or("macehualtin")
}



/// Distancia máxima (de centro a centro) para hablar con alguien.
pub const TALK_REACH: f32 = 24.0;

impl World {
    /// Empieza en Tamoanchan.
    /// Hora del día del mundo abierto (0..24).
    pub fn hora(&self) -> f32 {
        (reloj().hora_inicial + (self.minutos / 60.0) as f32).rem_euclid(24.0)
    }

    /// Día juliano del calendario: desde la fecha inicial del año de la historia, más los días del reloj.
    pub fn jdn(&self) -> i64 {
        let r = reloj();
        let dias = ((r.hora_inicial as f64 * 60.0 + self.minutos) / 1440.0).floor() as i64;
        crate::calendar::jdn_juliano(self.anio as i64, r.fecha_inicial.0, r.fecha_inicial.1) + dias
    }

    /// El Fuego Nuevo (069): guarda, pasa a la era siguiente y corre su escena.
    pub fn fuego_nuevo(&mut self) {
        self.era += 1;
        *self.flags.entry("fuegos_nuevos".into()).or_insert(0) += 1;
        self.want_save = true;
        self.try_trigger(&super::scene::Disparador::FuegoNuevo);
    }

    /// Una partida nueva: el mundo abierto con una semilla nueva (ticket 067; `QZ_SEED` la fija).
    pub fn new() -> World {
        // en las pruebas la semilla es fija (21); en el juego, nueva en cada partida salvo `QZ_SEED`
        let azar = || if cfg!(test) { 21 } else { (macroquad::miniquad::date::now() * 1000.0) as u64 % 1_000_000 };
        let semilla = std::env::var("QZ_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or_else(azar);
        World::abierto(semilla)
    }

    /// El mundo abierto (ticket 067): empieza en Tenochtitlan, frente al templo de tule, con Xólotl en el grupo y
    /// Tenoch esperando.
    pub fn abierto(semilla: u64) -> World {
        let m = std::sync::Arc::new(crate::mundo::Mundo::new(semilla));
        let mut zone = Zone::abierta(m.clone());
        let (tx, ty) = m.inicio();
        // el héroe frente al templo y Tenoch a su lado, en las casillas pisables más cercanas (las casas del islote
        // dependen del mapa de la cuenca)
        let start = cerca_pisable(&zone, (tx + 1, ty + 5), None);
        let tenoch = cerca_pisable(&zone, (tx - 2, ty + 5), Some(start));
        zone.start = Some(zone::tile_center(start.0 as usize, start.1 as usize));
        zone.extra.insert(tenoch, Cell::Npc(b't'));
        // Tenoch muere hacia 1363: después de la misión de Tlatelolco ya no está (074)
        zone.presence.insert(b't', vec![super::script::Cond::SinBandera("tenoch_murio".into())]);
        // los demás habitantes de la era, en las afueras de su lugar (074)
        colocar_habitantes(&mut zone);
        // los altares del viento del mundo (070)
        for (a, _) in m.altares() {
            zone.extra.insert(a, Cell::Altar);
        }
        // la boca del Mictlán lleva a la mazmorra generada (072); se vuelve al mismo punto del mundo
        for b in m.bocas() {
            zone.extra.insert(b, Cell::Salida(b'A'));
            zone.exits.insert(b'A', ("mictlan".into(), b'E'));
        }
        let mut w = World::con_zona(zone);
        w.flags.insert("semilla".into(), semilla as i32);
        w.respawn = (zone::MUNDO.into(), None);
        let pos = w.hero.pos;
        w.party.recruit(super::party::AllyKind::Xolotl, pos);
        w
    }

    /// Una aventura nueva (073): el mundo abierto queda en espera y se empieza en el prólogo del Mictlán. Al terminar,
    /// la escena lleva de vuelta al mundo, al punto de inicio de la cuenca.
    pub fn prologo(semilla: u64) -> World {
        let mut w = World::abierto(semilla);
        w.enter("huesos", 0);
        w.respawn = ("huesos".into(), None);
        w
    }

    /// Empieza en la zona `id`, en su `@`.
    pub fn at(id: &str) -> World {
        World::con_zona(zone::load(id).unwrap_or_else(|e| panic!("{e}")))
    }

    fn con_zona(zone: Zone) -> World {
        let start = zone.start.unwrap_or(zone::tile_center(1, 1));
        let hero = Hero::new(start);
        // el mundo abierto no se hornea con el terreno cenital (lo dibuja el motor isométrico): un terreno mínimo
        let ground = if zone.abierto.is_some() { Ground::new(&zone::load("patio").expect("patio")) } else { Ground::new(&zone) };
        let mut w = World {
            zone,
            mundo_vuelta: None,
            dios: false,
            en_efectos_de_escena: false,
            piloto_opcion: 0,
            codice_avisos: vec![],
            orden: None,
            golpe_listo: 0.0,
            golpes_auto: 0,
            enfriamientos: [0.0; 6],
            fx_area: None,
            ruta: Default::default(),
            explorado: Default::default(),
            era: 1,
            anio: 1325,
            minutos: 0.0,
            soplo: Soplo::Nada,
            rafaga_cool: 0.0,
            planeo_cool: 0.0,
            altares: Default::default(),
            viaje: None,
            ground,
            ground_ready: true,
            hero,
            cam: Vec2::ZERO,
            time: 0.0,
            fade: Fade::Ninguno,
            exits_armed: true,
            seen: Vec::new(),
            notice: None,
            seen_dialogs: BTreeSet::new(),
            talk: None,
            scene: None,
            seen_scenes: BTreeSet::new(),
            queued_scene: None,
            scene_sounds: Vec::new(),
            quests: BTreeMap::new(),
            tonalli: BTreeMap::new(),
            log: Default::default(),
            sfx: Vec::new(),
            shop: None,
            foes: Vec::new(),
            ftexts: Vec::new(),
            hitstop: 0.0,
            slowmo: 0.0,
            shake: 0.0,
            projs: Vec::new(),
            kills: 0,
            traps: Vec::new(),
            respawn: (zone::MUNDO.into(), None),
            dead: None,
            deaths: 0,
            play_time: 0.0,
            want_save: false,
            dungeons: Default::default(),
            flags: Default::default(),
            delve: None,
            pickups: Vec::new(),
            room_had_foes: false,
            lock_hint: 0.0,
            hero_projs: Vec::new(),
            fx: Vec::new(),
            whirl_t: 0.0,
            whirl_tick: 0.0,
            fire_rain: Vec::new(),
            humo_t: 0.0,
            room_hurt: false,
            room_time: 0.0,
            offer: None,
            offer_cool: 0.0,
            room_xp: 0,
            boss_intro: 0.0,
            party: super::party::Party::default(),
            ally_swing: 0,
            leader: None,
            hero_down: false,
            war_cry: 0.0,
            war_cry_pct: 0,
        };
        // Xólotl, el gemelo de Quetzalcóatl, acompaña desde el principio
        w.party.recruit(super::party::AllyKind::Xolotl, w.hero.pos + vec2(16.0, 8.0));
        w.spawn_foes();
        w.snap_camera();
        w
    }

    fn snap_camera(&mut self) {
        self.cam = motion::follow(Vec2::ZERO, self.hero_center(), Vec2::ZERO, vec2(VW, VH), self.zone.size_px());
    }

    /// Coloca al héroe en un tile de la zona actual (depuración).
    pub fn place(&mut self, tx: usize, ty: usize) {
        self.hero.pos = zone::tile_center(tx, ty);
        self.hero.last_safe = self.hero.pos;
        self.snap_camera();
    }

    /// Cambia a otra zona y coloca al héroe en su punto de llegada.
    pub fn enter(&mut self, id: &str, letter: u8) {
        // al dejar el mundo abierto se guarda para volver al mismo punto (también al bajar al Mictlán, 072)
        if self.zone.abierto.is_some() && id != zone::MUNDO {
            self.mundo_vuelta = Some((self.zone.clone(), self.hero.pos));
        }
        // el portal del templo lleva al siguiente nivel del Mictlán (ticket 040)
        if id == "mictlan" {
            let level = self.next_level();
            self.enter_dungeon(level);
            return;
        }
        if super::rooms::parse_room_id(id).is_none() {
            self.delve = None;
        }
        let z = self.load_zone(id).unwrap_or_else(|e| panic!("{e}"));
        let vuelta = if id == zone::MUNDO { self.mundo_vuelta.take().map(|(_, p)| p) } else { None };
        let p = vuelta.or_else(|| z.arrival(letter)).or(z.start).unwrap_or(zone::tile_center(1, 1));
        self.ground = Ground::new(&z);
        // los dones y Códices valen solo dentro de la mazmorra: al salir a una zona que no lo es, se pierden
        if !z.dungeon && (self.hero.boons != Attrs::default() || !self.hero.gifts.build.owned.is_empty() || !self.hero.gifts.codices.owned.is_empty()) {
            self.hero.gifts = Default::default();
            self.hero.boons = Attrs::default();
            self.hero.recompute();
        }
        self.zone = z;
        self.hero.pos = p;
        self.hero.last_safe = p;
        self.exits_armed = false;
        self.spawn_foes();
        self.party.gather(self.hero_center(), &self.zone);
        self.snap_camera();
        self.scene = None;
        let z = self.zone.id.clone();
        self.try_trigger(&super::scene::Disparador::EntrarZona(z));
    }

    /// Crea los enemigos que marca el mapa de la zona (en la sala del guardián, élites) y sus objetos.
    pub fn spawn_foes(&mut self) {
        let guardian = self.zone.guardian;
        // versión de repaso: la mazmorra ya estaba superada (ticket 043)
        let review = super::rooms::parse_room_id(&self.zone.id).is_some_and(|(l, _)| self.dungeons.get(&l).is_some_and(|m| m.superada));
        self.foes = self
            .zone
            .spawns
            .iter()
            .filter_map(|&(c, x, y)| {
                FoeKind::from_char(c).map(|k| {
                    let mut f = Foe::new(k, zone::tile_center(x, y));
                    if k.is_guardian() {
                        if review {
                            f.make_review();
                        }
                    } else if guardian {
                        f.make_elite();
                    }
                    f
                })
            })
            .collect();
        self.pickups = self.zone.pickups.iter().map(|&(c, x, y)| super::delve::Pickup { kind: c, tile: (x, y) }).collect();
        self.room_had_foes = !self.foes.is_empty();
        // presentación del guardián (no en la versión de repaso)
        self.boss_intro = if self.foes.iter().any(|f| f.boss.is_some_and(|b| !b.review)) { 2.6 } else { 0.0 };
        self.room_hurt = false;
        self.room_time = 0.0;
        self.room_xp = 0;
        self.offer = None;
        self.hero_projs.clear();
        self.fire_rain.clear();
        self.ftexts.clear();
        self.projs.clear();
        self.spawn_traps();
    }

    /// Las obras de la cuenca siguen a las banderas de la historia (074): si cambió alguna de las que piden o
    /// excluyen obras, el mundo abierto se rehace con ellas (la vista lo nota y vuelve a hornear).
    pub fn actualizar_obras(&mut self) {
        let Some(m) = self.zone.abierto.clone() else { return };
        let quiere: std::collections::BTreeSet<String> = crate::mundo::cuenca::cuenca()
            .obras
            .iter()
            .flat_map(|o| o.si.iter().chain(o.no.iter()))
            .filter(|b| self.flags.get(*b).is_some_and(|&v| v > 0))
            .cloned()
            .collect();
        if *m.banderas != quiere {
            self.zone.abierto = Some(std::sync::Arc::new(m.con_banderas(quiere)));
            colocar_habitantes(&mut self.zone);
        }
    }

    /// Descubre una entrada del códice (075): la recuerda en las banderas y la avisa, salvo las iniciales.
    pub fn descubrir_codice(&mut self, id: &str) {
        let b = super::codice::bandera(id);
        if self.flags.contains_key(&b) {
            return;
        }
        self.flags.insert(b, 1);
        if !super::codice::entrada(id).is_some_and(|e| e.inicial) {
            self.codice_avisos.push(id.to_string());
        }
    }

    /// Lo descubierto del códice, en el orden del códice.
    pub fn codice_descubierto(&self) -> Vec<&'static super::codice::Entrada> {
        super::codice::codice().iter().filter(|e| self.flags.contains_key(&super::codice::bandera(&e.id))).collect()
    }

    /// Lo que descubre en el códice una línea dicha por `actor` (075): a quien habla y lo que nombra.
    fn descubrir_en_linea(&mut self, actor: &str, texto: &str) {
        let t = texto.to_lowercase();
        let nuevas: Vec<&'static str> = super::codice::codice()
            .iter()
            .filter(|e| e.actor.as_deref() == Some(actor) || t.contains(&e.nombre.to_lowercase()) || e.alias.iter().any(|x| t.contains(&x.to_lowercase())))
            .map(|e| e.id.as_str())
            .collect();
        for id in nuevas {
            self.descubrir_codice(id);
        }
    }

    /// Mira qué hay nuevo para el códice (075): lugares cercanos, quien habla, lo que se dice, misiones y banderas.
    fn mirar_codice(&mut self) {
        use super::codice::codice;
        let c = self.hero_center();
        let yo = ((c.x / TS) as i32, (c.y / TS) as i32);
        // lo que se está diciendo ahora (conversación o escena)
        let dicho: Option<(String, String)> = match (&self.talk, &self.scene) {
            (Some(conv), _) => Some((conv.speaker().to_string(), conv.text().to_string())),
            (None, Some(run)) => run.speech().map(|(a, t, _)| (a.to_string(), t.to_string())),
            _ => None,
        };
        if let Some((a, t)) = dicho {
            self.descubrir_en_linea(&a, &t);
        }
        let cerca_de = |nombre: &str| -> bool {
            let Some(m) = self.zone.abierto.as_ref() else { return false };
            let cu = crate::mundo::cuenca::cuenca();
            let p = cu.lugares.iter().find(|l| l.nombre == nombre).map(crate::mundo::cuenca::Cuenca::en_mundo).or_else(|| m.red.anclas.iter().find(|a| a.nombre == nombre).map(|a| (a.tx, a.ty)));
            p.is_some_and(|p| (p.0 - yo.0).pow(2) + (p.1 - yo.1).pow(2) <= 12 * 12)
        };
        let nuevas: Vec<&'static str> = codice()
            .iter()
            .filter(|e| !self.flags.contains_key(&super::codice::bandera(&e.id)))
            .filter(|e| {
                e.inicial
                    || e.lugar.as_deref().is_some_and(cerca_de)
                    || e.mision.as_ref().is_some_and(|m| self.quests.contains_key(m))
                    || e.bandera.as_ref().is_some_and(|b| self.flags.get(b).is_some_and(|&v| v > 0))
                    || (e.id == "cincalco" && self.boca_al_alcance().is_some())
            })
            .map(|e| e.id.as_str())
            .collect();
        for id in nuevas {
            self.descubrir_codice(id);
        }
    }

    /// ¿Se dibuja en isométrico? El mundo abierto y las dimensiones (067, 072).
    pub fn isometrica(&self) -> bool {
        self.zone.abierto.is_some() || self.zone.dungeon
    }

    /// La boca de una dimensión al alcance en el mundo abierto (072): su casilla y su letra de salida.
    pub fn boca_al_alcance(&self) -> Option<((i32, i32), u8)> {
        self.zone.abierto.as_ref()?;
        let c = self.hero_center();
        self.zone.extra.iter().find_map(|(&(x, y), cel)| match cel {
            Cell::Salida(l) if (vec2(x as f32 * TS + 8.0, y as f32 * TS + 8.0) - c).length() <= TALK_REACH + 8.0 => Some(((x, y), *l)),
            _ => None,
        })
    }

    /// Los cautivos del héroe (071).
    pub fn cautivos(&self) -> u32 {
        *self.flags.get("cautivos").unwrap_or(&0) as u32
    }

    /// El guerrero rendido al alcance, si hay (índice en `foes`).
    pub fn rendido_al_alcance(&self) -> Option<usize> {
        let c = self.hero_center();
        self.foes.iter().position(|f| f.rendido() && (f.center() - c).length() <= TALK_REACH + 6.0)
    }

    /// Captura al guerrero rendido (071): se lo llevan (sin gore), sube el contador de cautivos y, con él, el rango.
    pub fn capturar(&mut self, i: usize) {
        let f = self.foes.remove(i);
        self.kills += 1;
        let antes = rango(self.cautivos()).nombre.clone();
        *self.flags.entry("cautivos".into()).or_insert(0) += 1;
        *self.flags.entry("capturas_mision".into()).or_insert(0) += 1;
        self.gain_xp(f.kind.stats().xp + 10);
        let r = rango(self.cautivos());
        self.notice = Some((
            if r.nombre != antes { format!("Capturas a un guerrero. Nuevo rango: {}.", r.nombre) } else { format!("Capturas a un guerrero ({} cautivos).", self.cautivos()) },
            NOTICE_TIME,
        ));
        self.sfx.push(super::music::Sfx::Tambor);
    }

    /// Aparecen `n` guerreros humanos (tepanecas) alrededor del héroe, en suelo pisable (074).
    pub fn guerreros(&mut self, n: u32) {
        self.flags.insert("capturas_mision".into(), 0);
        let c = self.hero_center();
        let t = ((c.x / TS) as i32, (c.y / TS) as i32);
        let mut puestos = 0;
        for r in 3..12 {
            for k in 0..16 {
                if puestos >= n {
                    return;
                }
                let a = k as f32 / 16.0 * std::f32::consts::TAU + r as f32;
                let p = (t.0 + (a.cos() * r as f32) as i32, t.1 + (a.sin() * r as f32) as i32);
                let centro = vec2(p.0 as f32 * TS + 8.0, p.1 as f32 * TS + 8.0);
                if super::path::walkable(&self.zone, p) && !self.foes.iter().any(|f| (f.center() - centro).length() < 2.0 * TS) {
                    let kind = if puestos % 3 == 2 { FoeKind::Arquero } else { FoeKind::Escudo };
                    self.foes.push(Foe::humano(kind, zone::tile_center(p.0 as usize, p.1 as usize)));
                    puestos += 1;
                }
            }
        }
    }

    /// El altar al alcance, si hay (tile).
    pub fn altar_in_reach(&self) -> Option<(usize, usize)> {
        let c = self.hero_center();
        self.zone.tiles_of(Cell::Altar).into_iter().find(|&(x, y)| (vec2(x as f32 * TS + 8.0, y as f32 * TS + 8.0) - c).length() <= TALK_REACH)
    }

    /// Tocar un altar: cura, llena el tonalli, marca el punto de reaparición y pide guardar.
    pub fn use_altar(&mut self, a: (usize, usize)) {
        self.hero.hp = self.hero.max_hp;
        self.hero.tonalli = self.hero.tonalli_max();
        self.respawn = (self.zone.id.clone(), Some(a));
        self.want_save = true;
        if self.zone.abierto.is_some() {
            // los altares del viento (070): despertar uno lo vuelve destino; con dos o más, se puede viajar
            let nuevo = self.altares.insert((a.0 as i32, a.1 as i32));
            let nombre = self.nombre_altar((a.0 as i32, a.1 as i32));
            self.notice = Some((if nuevo { format!("Despierta el altar del viento de {nombre}.") } else { format!("El viento te espera en {nombre}.") }, NOTICE_TIME));
            if !nuevo && self.altares.len() >= 2 {
                self.viaje = Some(0);
            }
        } else {
            self.notice = Some(("El altar de Quetzalcóatl guarda tu camino.".into(), NOTICE_TIME));
        }
    }

    /// El nombre del lugar de un altar del viento.
    pub fn nombre_altar(&self, a: (i32, i32)) -> String {
        self.zone.abierto.as_ref().and_then(|m| m.altares().into_iter().find(|(p, _)| *p == a).map(|(_, n)| n)).unwrap_or_default()
    }

    /// Destinos del viaje: los altares despiertos menos aquel en que se está, por nombre.
    pub fn destinos(&self) -> Vec<((i32, i32), String)> {
        let aqui = self.altar_in_reach().map(|(x, y)| (x as i32, y as i32));
        let mut d: Vec<((i32, i32), String)> = self.altares.iter().filter(|a| Some(**a) != aqui).map(|a| (*a, self.nombre_altar(*a))).collect();
        d.sort_by(|a, b| a.1.cmp(&b.1));
        d
    }

    /// Viaja con el viento a un altar despierto: aparece a su lado, con el grupo (070).
    pub fn viajar(&mut self, a: (i32, i32)) {
        if let Some(p) = World::beside(&self.zone, (a.0 as usize, a.1 as usize)) {
            self.hero.pos = p;
            self.hero.last_safe = p;
            self.soplo = Soplo::Nada;
            self.party.gather(self.hero_center(), &self.zone);
            self.snap_camera();
            self.fade = super::zone::Fade::Entra(0.0);
            self.notice = Some((format!("El viento te lleva a {}.", self.nombre_altar(a)), NOTICE_TIME));
        }
        self.viaje = None;
    }

    /// Dónde reaparecer junto a un altar: el primer tile pisable de alrededor (abajo primero).
    fn beside(z: &Zone, a: (usize, usize)) -> Option<Vec2> {
        [(0, 1), (-1, 1), (1, 1), (-1, 0), (1, 0), (0, -1)].iter().find_map(|&(dx, dy)| {
            let (x, y) = (a.0 as i32 + dx, a.1 as i32 + dy);
            (x >= 0 && y >= 0 && super::path::walkable(z, (x, y))).then(|| zone::tile_center(x as usize, y as usize))
        })
    }

    /// Muerte híbrida (D8 y P1): conserva nivel, experiencia, equipo e inventario; pierde los dones de la
    /// mazmorra y la mitad del cacao sin gastar; reaparece curado en el último altar.
    pub fn respawn_after_death(&mut self) {
        self.dead = None;
        self.hero_down = false;
        self.leader = None;
        for m in self.party.members.iter_mut() {
            m.get_up();
            m.hp = m.max_hp;
        }
        let (keep, lost) = super::save::death_cacao(self.hero.cacao);
        self.hero.cacao = keep;
        self.clear_gifts();
        self.hero.hp = self.hero.max_hp;
        self.hero.tonalli = self.hero.tonalli_max();
        self.hero.action = fight::Action::Libre;
        self.hero.fall_t = None;
        self.hero.frenzy = 0.0;
        self.hero.frenzy_t = 0.0;
        let (zone_id, altar) = self.respawn.clone();
        self.enter(&zone_id, 0);
        if let Some(p) = altar.and_then(|a| World::beside(&self.zone, a)) {
            self.hero.pos = p;
            self.hero.last_safe = p;
            self.snap_camera();
        }
        self.hero.safe_t = 1.5;
        if lost > 0 {
            self.notice = Some((format!("Caíste. Perdiste {lost} de cacao."), NOTICE_TIME));
        } else {
            self.notice = Some(("Caíste, pero tu camino sigue.".into(), NOTICE_TIME));
        }
        self.want_save = true;
    }

    /// La partida para guardar.
    pub fn to_partida(&self) -> super::save::Partida {
        let h = &self.hero;
        let (zona, altar) = self.respawn.clone();
        let nombre_zona = if zona == zone::MUNDO { "México-Tenochtitlan".to_string() } else { zone::load(&zona).map(|z| z.name).unwrap_or_else(|_| zona.clone()) };
        // el mundo abierto (v3, 068): la semilla, los cambios y dónde está el héroe (o dónde estaba antes de bajar)
        let mundo = self.zone.abierto.clone().or_else(|| self.mundo_vuelta.as_ref().and_then(|(z, _)| z.abierto.clone()));
        let posicion = if self.zone.abierto.is_some() { Some(self.hero.pos) } else { self.mundo_vuelta.as_ref().map(|(_, p)| *p) };
        super::save::Partida {
            zona,
            nombre_zona,
            altar,
            nivel: h.level.level,
            xp: h.level.xp,
            vida: h.hp,
            tonalli: h.tonalli,
            cacao: h.cacao,
            bolsa: h.inv.bag.iter().map(|s| (s.id.clone(), s.count)).collect(),
            puesto: [h.inv.worn[0].clone(), h.inv.worn[1].clone(), h.inv.worn[2].clone(), h.inv.worn[3].clone(), h.inv.worn[4].clone()],
            chimalli: h.inv.worn[5].clone(),
            rapidos: h.inv.rapidos.clone(),
            mejoras: h.inv.mejoras.clone(),
            banderas: self.flags.clone(),
            dialogos_vistos: self.seen_dialogs.clone(),
            escenas_vistas: self.seen_scenes.clone(),
            misiones: self.quests.clone(),
            mazmorra_del_dia: self.tonalli.clone(),
            registro: self.log.clone(),
            avisos_vistos: self.seen.clone(),
            tiempo: self.play_time,
            muertes: self.deaths,
            bajas: self.kills,
            esquivas_perfectas: h.perfects,
            mazmorras: self.dungeons.clone(),
            grupo: self
                .party
                .members
                .iter()
                .enumerate()
                .map(|(i, m)| super::save::Miembro { tipo: m.kind.id().into(), nivel: m.level.level, xp: m.level.xp, activo: self.party.active.contains(&i), orden: m.order.name().into() })
                .collect(),
            semilla: mundo.as_ref().map_or(0, |m| m.semilla),
            era: self.era,
            anio: self.anio,
            minutos: self.minutos,
            altares: self.altares.iter().copied().collect(),
            explorado: self.explorado.a_hex(),
            cambios: mundo.as_ref().map(|m| m.cambios.iter().map(|(&(x, y), c)| (x, y, c.alt, format!("{:?}", c.suelo))).collect()).unwrap_or_default(),
            posicion: posicion.map(|p| (p.x, p.y)),
            ..Default::default()
        }
    }

    /// Continúa una partida guardada: en su altar (o en el inicio de su zona).
    pub fn from_partida(p: &super::save::Partida) -> World {
        // una partida del mundo abierto (o de una zona retirada en el 067) se abre en el mundo abierto
        let abierto = p.zona == zone::MUNDO || zone::load(&p.zona).is_err();
        let zona = if abierto { zone::MUNDO } else { p.zona.as_str() };
        let semilla = if p.semilla != 0 { p.semilla } else { p.banderas.get("semilla").map(|&s| s as u64).unwrap_or(21) };
        let mut w = if abierto { World::abierto(semilla) } else { World::at(zona) };
        // los cambios del jugador al mundo (v3)
        if abierto && !p.cambios.is_empty() {
            if let Some(m) = w.zone.abierto.clone() {
                let mut m = (*m).clone();
                for (x, y, alt, suelo) in &p.cambios {
                    if let Some(s) = crate::mundo::Suelo::de_nombre(suelo) {
                        m = m.con_cambio(*x, *y, crate::mundo::Casilla { alt: *alt, suelo: s });
                    }
                }
                w.zone.abierto = Some(std::sync::Arc::new(m));
            }
        }
        w.explorado = crate::iso::hud::Explorado::de_hex(&p.explorado).unwrap_or_default();
        w.era = p.era.max(1);
        w.minutos = p.minutos;
        w.altares = p.altares.iter().copied().collect();
        w.anio = if p.anio != 0 { p.anio } else { 1325 };
        let h = &mut w.hero;
        h.level = Level { level: p.nivel.max(1), xp: p.xp };
        h.inv.bag = p.bolsa.iter().map(|(id, n)| super::inventory::Stack { id: id.clone(), count: *n }).collect();
        h.inv.mejoras = p.mejoras.clone();
        if p.puesto.iter().any(|s| s.is_some()) {
            for (i, pieza) in p.puesto.iter().enumerate() {
                h.inv.worn[i] = pieza.clone();
            }
            h.inv.worn[super::inventory::Ranura::Chimalli.index()] = p.chimalli.clone();
        }
        h.inv.rapidos = p.rapidos.clone();
        h.cacao = p.cacao;
        h.perfects = p.esquivas_perfectas;
        h.recompute();
        h.hp = if p.vida > 0 { p.vida.min(h.max_hp) } else { h.max_hp };
        h.tonalli = if p.tonalli > 0.0 { p.tonalli.min(h.tonalli_max()) } else { h.tonalli_max() };
        w.flags = p.banderas.clone();
        w.seen_dialogs = p.dialogos_vistos.clone();
        w.seen_scenes = p.escenas_vistas.clone();
        w.quests = p.misiones.clone();
        w.tonalli = p.mazmorra_del_dia.clone();
        w.log = p.registro.clone();
        w.seen = p.avisos_vistos.clone();
        w.play_time = p.tiempo;
        w.deaths = p.muertes;
        w.kills = p.bajas;
        w.dungeons = p.mazmorras.clone();
        w.respawn = (zona.to_string(), p.altar);
        if !p.grupo.is_empty() {
            let pos = w.hero.pos;
            w.party = super::party::Party::default();
            for m in &p.grupo {
                if let Some(k) = super::party::AllyKind::from_id(&m.tipo) {
                    let mut a = super::party::Ally::new(k, pos);
                    a.level = Level { level: m.nivel.max(1), xp: m.xp };
                    a.recompute();
                    if let Some(o) = super::party::ORDERS.iter().find(|o| o.name() == m.orden) {
                        a.set_order(*o);
                    }
                    w.party.members.push(a);
                    if m.activo && w.party.active.len() < 2 {
                        w.party.active.push(w.party.members.len() - 1);
                    }
                }
            }
        }
        // las obras de la zona según la historia guardada (ticket 055)
        let mut z = w.zone.clone();
        w.apply_works(&mut z);
        if z.cells != w.zone.cells {
            w.ground = Ground::new(&z);
            w.zone = z;
        }
        if abierto {
            if let Some((x, y)) = p.posicion {
                let pos = vec2(x, y);
                w.hero.pos = pos;
                w.hero.last_safe = pos;
                w.snap_camera();
            }
        } else if let Some(pos) = p.altar.and_then(|a| World::beside(&w.zone, a)) {
            w.hero.pos = pos;
            w.hero.last_safe = pos;
            w.snap_camera();
        }
        w
    }

    /// Aplica lo que se decide en la tienda (ticket 055) y deja el aviso del resultado.
    pub fn shop_action(&mut self, a: super::shop::ShopAction) {
        use super::economy as e;
        use super::shop::ShopAction as S;
        let acto = *self.flags.get("acto").unwrap_or(&1);
        let name = |id: &str| super::inventory::name_of(id).unwrap_or(id).to_string();
        let (inv, cacao) = (&mut self.hero.inv, &mut self.hero.cacao);
        let r = match &a {
            S::Buy(id) => e::buy(inv, cacao, id, acto).map(|_| format!("Compraste: {}", name(id))),
            S::Sell(id) => e::sell(inv, cacao, id).map(|_| format!("Vendiste: {}", name(id))),
            S::Upgrade(id) => e::upgrade(inv, cacao, id).map(|_| format!("{} quedó mejor.", name(id))),
            S::Close => {
                self.shop = None;
                return;
            }
        };
        let msg = r.unwrap_or_else(|no| no.text());
        self.hero.recompute();
        if let Some(s) = self.shop.as_mut() {
            s.msg = Some((msg, 2.5));
        }
    }

    /// Avanza las misiones abiertas que ya cumplen una salida y aplica sus efectos y recompensas (ticket 050).
    pub fn update_quests(&mut self) {
        // en la mazmorra del día la historia no avanza (ticket 057)
        if self.quests.values().all(|q| q.terminada) || self.in_daily() {
            return;
        }
        let (changes, effects, events) = self.with_facts(super::quests::advance);
        for (id, st) in changes {
            self.quests.insert(id, st);
        }
        self.apply_effects(&effects);
        for e in events {
            self.notice = Some((
                match e {
                    super::quests::QuestEvent::Paso(_, obj) => format!("Misión: {obj}"),
                    super::quests::QuestEvent::Cumplida(_, name, _) => format!("Misión cumplida: {name}"),
                },
                NOTICE_TIME + 1.0,
            ));
            self.want_save = true;
        }
    }

    /// Centro de la cámara que sigue al héroe (a donde regresa `CamaraHeroe`).
    fn hero_cam_center(&self) -> Vec2 {
        let view = vec2(VW, VH);
        motion::follow(self.cam, self.hero_center(), vec2(48.0, 32.0), view, self.zone.size_px()) + view / 2.0
    }

    /// Empieza la escena `idx` (ticket 049).
    pub fn start_scene(&mut self, idx: usize) {
        let c = self.cam + vec2(VW, VH) / 2.0;
        self.scene = Some(super::scene::Run::new(idx, self.hero_center(), self.hero.facing, c));
        self.talk = None;
        self.hero.moving = false;
        self.hero.action = fight::Action::Libre;
    }

    /// Corre la primera escena con ese disparador cuyas condiciones se cumplan (si no se vio, o si se repite).
    pub fn try_trigger(&mut self, t: &super::scene::Disparador) -> bool {
        let found = super::scene::escenas().iter().position(|e| &e.disparador == t && (e.repite || !self.seen_scenes.contains(&e.id)) && self.with_facts(|f| e.si.iter().all(|c| c.ok(f))));
        match found {
            // pedida por los efectos de otra escena (el Fuego Nuevo al cerrar la era, 074): corre cuando esa termine
            Some(i) if self.en_efectos_de_escena => {
                self.queued_scene = Some(i);
                true
            }
            Some(i) => {
                self.start_scene(i);
                true
            }
            None => false,
        }
    }

    /// Un cuadro de escena. Devuelve si hay una corriendo (entonces el resto del mundo espera).
    fn update_scene(&mut self, dt: f32, input: &Input) -> bool {
        let Some(mut run) = self.scene.take() else { return false };
        // `Dialogo`: abre la conversación y deja que el mundo la lleve; al cerrarse, la escena sigue
        if let Some(d) = run.pending_dialog() {
            if let Some(i) = script::script().dialogos.iter().position(|x| x.id == d) {
                self.talk = Some(Conv::new(i));
            }
            run.dialog_opened();
            self.scene = Some(run);
            return true;
        }
        if run.in_dialog() {
            if self.talk.is_some() {
                self.scene = Some(run);
                return false;
            }
            run.dialog_closed();
        }
        let hero_cam = self.hero_cam_center();
        let seen = self.seen_scenes.contains(&run.escena().id);
        if input.special && seen {
            // saltarla descubre en el códice lo mismo que verla (075)
            let lineas: Vec<(String, String)> = run.escena().comandos.iter().filter_map(|c| if let super::scene::Cmd::Decir(a, t) = c { Some((a.clone(), t.clone())) } else { None }).collect();
            for (a, t) in lineas {
                self.descubrir_en_linea(&a, &t);
            }
            run.skip(hero_cam);
        } else {
            run.step(dt, super::scene::Ctl { advance: input.talk || input.attack, fast: input.attack_down }, hero_cam);
        }
        let effects = std::mem::take(&mut run.effects);
        self.en_efectos_de_escena = true;
        self.apply_effects(&effects);
        self.en_efectos_de_escena = false;
        self.scene_sounds.append(&mut run.sounds);
        // el héroe va donde su actor
        if let Some(h) = run.actors.get(super::scene::HERO) {
            self.hero.pos = h.pos - FEET / 2.0;
            self.hero.facing = h.facing;
            self.hero.moving = h.moving;
            if h.moving {
                self.hero.walk_t += dt;
            }
        }
        let view = vec2(VW, VH);
        self.cam = match run.cam {
            Some(c) => motion::follow(self.cam, c, Vec2::ZERO, view, self.zone.size_px()),
            None => motion::follow(self.cam, self.hero_center(), vec2(48.0, 32.0), view, self.zone.size_px()),
        };
        if run.done {
            self.seen_scenes.insert(run.escena().id.clone());
            self.hero.moving = false;
        } else {
            self.scene = Some(run);
        }
        true
    }

    /// ¿Está este habitante en la zona? Lo deciden las condiciones `presencia` del mapa (ticket 051); por ejemplo,
    /// los primeros humanos aparecen cuando la aldea ya tiene alguno.
    pub fn npc_here(&self, kind: u8) -> bool {
        match self.zone.presence.get(&kind) {
            Some(conds) => self.with_facts(|f| conds.iter().all(|c| c.ok(f))),
            None => true,
        }
    }

    /// ¿La escena en curso trae a este actor? (entonces su versión del mapa no se dibuja)
    fn in_scene(&self, actor: &str) -> bool {
        self.scene.as_ref().is_some_and(|r| r.actors.contains_key(actor))
    }

    /// Lo que el guion consulta del juego (banderas, diálogos vistos, progreso y grupo).
    pub fn with_facts<R>(&self, f: impl FnOnce(&Facts) -> R) -> R {
        let seen = |id: &str| self.seen_dialogs.contains(id);
        let items = |id: &str| self.hero.inv.count(id);
        let depth = self.dungeons.iter().filter(|(_, m)| m.superada).map(|(l, _)| *l).max().unwrap_or(0);
        let facts = Facts {
            flags: &self.flags,
            seen: &seen,
            visits: self.dungeons.values().map(|m| m.visitas).sum(),
            deaths: self.deaths,
            depth,
            victories: self.dungeons.get(&9).is_some_and(|m| m.superada) as u32,
            active: self.party.active.iter().map(|&i| self.party.members[i].kind.id()).collect(),
            cleared: self.dungeons.iter().filter(|(_, m)| m.superada).map(|(l, _)| *l).collect(),
            zone: &self.zone.id,
            items: &items,
            quests: &self.quests,
            cacao: self.hero.cacao,
            foes_alive: self.foes.iter().filter(|f| f.alive() && f.kind != FoeKind::Muneco).count(),
        };
        f(&facts)
    }

    /// Aplica los efectos del guion.
    pub fn apply_effects(&mut self, es: &[Efecto]) {
        for e in es {
            match e {
                Efecto::Pon(k, v) => {
                    self.flags.insert(k.clone(), *v);
                }
                Efecto::Suma(k, v) => *self.flags.entry(k.clone()).or_default() += v,
                Efecto::Da(id, n) => {
                    if self.hero.inv.add(id, *n) {
                        let name = super::inventory::equip_def(id).map(|d| d.nombre.clone()).or_else(|| super::inventory::consum_def(id).map(|d| d.nombre.clone())).unwrap_or_default();
                        self.notice = Some((format!("Recibes: {name}"), NOTICE_TIME));
                    }
                }
                Efecto::Cacao(n) => self.hero.cacao = (self.hero.cacao as i64 + *n as i64).max(0) as u32,
                Efecto::Escena(id) => self.queued_scene = super::scene::find(id),
                Efecto::Mision(id) => {
                    if !self.quests.contains_key(id) {
                        if let Some(st) = super::quests::open(id) {
                            self.quests.insert(id.clone(), st);
                            let name = super::quests::find(id).map(|m| m.nombre.as_str()).unwrap_or("");
                            self.notice = Some((format!("Nueva misión: {name}"), NOTICE_TIME + 1.0));
                        }
                    }
                }
                Efecto::Xp(n) => self.gain_xp(*n),
                Efecto::FuegoNuevo => self.fuego_nuevo(),
                Efecto::Anio(a) => self.anio = *a,
                // la escena que lo pide ya está a oscuras: el fundido de salida empieza en negro
                Efecto::Guerreros(n) => self.guerreros(*n),
                Efecto::Ir(z) => self.fade = Fade::Sale(zone::FADE_TIME, z.clone(), b'A'),
                Efecto::Tonalli => {
                    let jdn = crate::calendar::today_jdn(macroquad::miniquad::date::now());
                    self.talk = None;
                    self.enter_daily(jdn);
                }
                Efecto::Tienda(t) => {
                    let kind = if t == "artesano" { super::shop::ShopKind::Artesano } else { super::shop::ShopKind::Tianguis };
                    self.shop = Some(super::shop::Shop::new(kind));
                }
                Efecto::Final => {
                    let f = super::endings::ending(&self.flags);
                    self.flags.insert("final".into(), f as i32);
                }
                Efecto::Quita(id, n) => {
                    self.hero.inv.remove(id, *n);
                }
                Efecto::Recluta(id) => {
                    if let Some(k) = super::party::AllyKind::from_id(id) {
                        let p = self.hero.pos;
                        self.party.recruit(k, p);
                        self.notice = Some((format!("{} se une al grupo", k.name()), NOTICE_TIME));
                    }
                }
            }
        }
    }

    /// Barra de vida del guardián arriba al centro y su presentación al entrar a la sala.
    fn draw_boss_hud(&self) {
        let Some(f) = self.foes.iter().find(|f| f.boss.is_some() && f.alive()) else { return };
        let (name, title) = super::guardian::name(f.kind);
        let w = 150.0;
        let (x, y) = ((VW - w) / 2.0 + 40.0, 14.0);
        draw_rectangle(x - 2.0, y - 10.0, w + 4.0, 18.0, Color::new(0.03, 0.02, 0.05, 0.85));
        font::draw_centered(name, x + w / 2.0, y - 9.0, 1.0, hex(0xf2c14e));
        draw_rectangle(x, y + 2.0, w, 4.0, hex(0x2a1a20));
        let frac = f.hp.max(0) as f32 / f.max_hp as f32;
        let phase2 = f.boss.is_some_and(|b| b.phase2);
        draw_rectangle(x, y + 2.0, w * frac, 4.0, if phase2 { hex(0xff6a3a) } else { hex(0xe0473c) });
        draw_rectangle(x + w / 2.0 - 0.5, y + 1.0, 1.0, 6.0, hex(0xf2e6c9));
        if self.boss_intro > 0.0 {
            let a = (self.boss_intro / 0.5).min(1.0);
            draw_rectangle(0.0, VH / 2.0 - 26.0, VW, 40.0, Color::new(0.03, 0.02, 0.05, 0.8 * a));
            font::draw_centered(name, VW / 2.0, VH / 2.0 - 20.0, 2.0, Color::new(0.95, 0.76, 0.3, a));
            font::draw_centered(title, VW / 2.0, VH / 2.0 + 2.0, 1.0, Color::new(0.95, 0.9, 0.8, a));
        }
    }

    /// Usa el primer consumible que cura (atajo R).
    pub fn use_healing(&mut self) -> bool {
        let Some(id) = self.hero.inv.first_healing() else { return false };
        self.use_consumable(&id)
    }

    /// Gasta un consumible y aplica su efecto.
    pub fn use_consumable(&mut self, id: &str) -> bool {
        let Some((v, t)) = self.hero.inv.consume(id) else { return false };
        let v = if self.hero.gifts.codices.has(crate::codex::CodexId::Huesos) { v / 2 } else { v };
        self.heal(v);
        let h = &mut self.hero;
        h.tonalli = (h.tonalli + t as f32).min(h.tonalli_max());
        let name = super::inventory::consum_def(id).map(|d| d.nombre.clone()).unwrap_or_default();
        self.ftexts.push(fight::FText { pos: self.hero.pos + vec2(5.0, -30.0), text: name, t: 0.0, big: false });
        true
    }

    /// Crea las trampas que marca el mapa de la zona.
    pub fn spawn_traps(&mut self) {
        let z = &self.zone;
        let mut traps = Vec::new();
        for ty in 0..z.h {
            for tx in 0..z.w {
                let kind = match z.at(tx as i32, ty as i32) {
                    Cell::Trampa(c) => TrapKind::from_char(c as char),
                    Cell::Lanzador(d) => Some(TrapKind::Lanzador(d)),
                    _ => None,
                };
                if let Some(k) = kind {
                    let mut t = Trap::new(k, (tx, ty));
                    if let TrapKind::Lanzador(d) = k {
                        // alcance: hasta el próximo tile sólido
                        let free = (1..=16).take_while(|i| !motion::Grid::solid(z, tx as i32 + d as i32 * i, ty as i32)).count();
                        t.range = free as f32 * TS - 1.0;
                    }
                    traps.push(t);
                }
            }
        }
        self.traps = traps;
    }

    pub fn hero_center(&self) -> Vec2 {
        self.hero.pos + FEET / 2.0
    }

    /// Un cuadro del mundo. Después, compara el antes y el después para pedir los efectos de sonido (ticket 056).
    pub fn update(&mut self, dt: f32, input: Input) {
        self.golpe_listo = (self.golpe_listo - dt).max(0.0);
        // las capas de viento enfrían más rápido (081)
        let rapido = 1.0 + self.hero.inv.pasiva(|p| if let super::inventory::Pasiva::Enfriamiento(v) = p { Some(v) } else { None }) / 100.0;
        for e in &mut self.enfriamientos {
            *e = (*e - dt * rapido).max(0.0);
        }
        // y las que dan tonalli lo recuperan solas
        let tonalli = self.hero.inv.pasiva(|p| if let super::inventory::Pasiva::Tonalli(v) = p { Some(v) } else { None });
        if tonalli > 0.0 && self.scene.is_none() {
            self.hero.tonalli = (self.hero.tonalli + tonalli * dt).min(self.hero.tonalli_max());
        }
        if let Some((_, _, t)) = self.fx_area.as_mut() {
            *t += dt;
        }
        if self.fx_area.is_some_and(|a| a.2 > 0.35) {
            self.fx_area = None;
        }
        // el menú de viaje del altar detiene el mundo (070)
        if let Some(cur) = self.viaje {
            let d = self.destinos();
            if d.is_empty() || input.special || input.dodge {
                self.viaje = None;
            } else if input.nav_up || input.nav_down {
                self.viaje = Some(if input.nav_up { (cur + d.len() - 1) % d.len() } else { (cur + 1) % d.len() });
            } else if input.talk {
                self.viajar(d[cur.min(d.len() - 1)].0);
            }
            return;
        }
        if self.zone.abierto.is_some() {
            self.actualizar_obras();
            let c = self.hero_center();
            self.explorado.marcar((c.x / TS) as i32, (c.y / TS) as i32, 14);
            // el reloj corre mientras se juega (no en escenas ni conversaciones)
            if self.scene.is_none() && self.talk.is_none() {
                self.minutos += dt as f64 * reloj().minutos_por_segundo as f64;
            }
        }
        let before = self.sound_snapshot();
        let was_dead = self.dead.is_some();
        self.step_world(dt, input);
        self.mirar_codice();
        self.emit_sfx(before);
        self.log_time(dt, was_dead);
    }

    /// Registro de partida (ticket 058): tiempo por acto y por lugar, y muertes por nivel.
    fn log_time(&mut self, dt: f32, was_dead: bool) {
        let dt = dt as f64;
        let acto = (*self.flags.get("acto").unwrap_or(&1)).clamp(1, 3) as usize;
        if self.flags.get("fin") != Some(&1) {
            self.log.acto[acto] += dt;
        }
        if self.scene.is_some() || self.talk.is_some() {
            self.log.historia += dt;
        } else if self.zone.dungeon {
            self.log.mazmorra += dt;
        } else {
            self.log.superficie += dt;
        }
        if self.dead.is_some() && !was_dead {
            let level = super::rooms::parse_room_id(&self.zone.id).map(|(l, _)| l as usize).unwrap_or(0);
            self.log.muertes[level.min(9)] += 1;
        }
    }

    /// Lo que se compara para saber qué sonó en el cuadro.
    fn sound_snapshot(&self) -> SoundSnap {
        SoundSnap {
            swing: self.hero.swing,
            foes_hp: self.foes.iter().map(|f| f.hp.max(0)).sum(),
            zone: self.zone.id.clone(),
            hp: self.hero.hp,
            perfects: self.hero.perfects,
            dodging: matches!(self.hero.action, fight::Action::Esquiva { .. }),
            level: self.hero.level.level,
            boss_intro: self.boss_intro,
            altar: self.respawn.1,
            bag: self.hero.inv.bag.iter().map(|s| s.count).sum(),
        }
    }

    fn emit_sfx(&mut self, b: SoundSnap) {
        use super::music::Sfx;
        let now = self.sound_snapshot();
        let mut push = |cond: bool, s: Sfx| {
            if cond && !self.sfx.contains(&s) {
                self.sfx.push(s);
            }
        };
        push(now.swing != b.swing, Sfx::Swing);
        push(now.zone == b.zone && now.foes_hp < b.foes_hp, Sfx::Hit);
        push(now.hp < b.hp, Sfx::Hurt);
        push(now.perfects > b.perfects, Sfx::Perfect);
        push(now.dodging && !b.dodging, Sfx::Dodge);
        push(now.level > b.level, Sfx::LevelUp);
        push(now.boss_intro > 0.0 && b.boss_intro <= 0.0, Sfx::Roar);
        push(now.altar != b.altar && now.altar.is_some(), Sfx::Altar);
        push(now.zone == b.zone && now.bag > b.bag, Sfx::Pickup);
        // lo que piden las escenas
        for s in std::mem::take(&mut self.scene_sounds) {
            if let Some(x) = Sfx::of_scene(&s) {
                if !self.sfx.contains(&x) {
                    self.sfx.push(x);
                }
            }
        }
    }

    fn step_world(&mut self, dt: f32, input: Input) {
        self.time += dt;
        self.play_time += dt as f64;
        // caído: la pantalla de "Caíste" y luego se reaparece en el último altar
        if let Some(t) = self.dead.as_mut() {
            *t += dt;
            if *t >= DEATH_TIME {
                self.respawn_after_death();
            }
            return;
        }
        if self.hero.hp <= 0 && !self.hero_down && !self.try_rebirth() {
            // si queda alguien del grupo en pie, Quetzalcóatl solo cae y el control pasa a ese miembro
            if let Some(i) = self.standing_ally() {
                self.hero_down = true;
                self.hero.action = fight::Action::Libre;
                self.hero.moving = false;
                self.hero.fall_t = None;
                self.leader = Some(i);
                self.talk = None;
                self.notice = Some((format!("Quetzalcóatl cayó: {} toma el mando", self.party.members[i].kind.name()), NOTICE_TIME));
            }
        }
        // derrota solo si cae todo el grupo
        if self.hero.hp <= 0 && (!self.hero_down || self.standing_ally().is_none()) {
            self.hero_down = false;
            self.leader = None;
            self.dead = Some(0.0);
            self.deaths += 1;
            self.talk = None;
            return;
        }
        if let Some((_, t)) = self.notice.as_mut() {
            *t -= dt;
            if *t <= 0.0 {
                self.notice = None;
            }
        }
        // el fundido de entrada no avanza hasta que el terreno visible esté horneado
        let waiting = matches!(self.fade, Fade::Entra(_)) && !self.ground_ready;
        if !waiting {
            if let Some((id, l)) = self.fade.step(dt) {
                self.enter(&id, l);
            }
        }
        // conversación abierta: el héroe no se mueve y la tecla de hablar avanza las líneas
        // escenas: mientras corre una, el jugador solo avanza, acelera o salta
        if self.scene.is_none() {
            if let Some(i) = self.queued_scene.take() {
                self.start_scene(i);
            }
        }
        if self.update_scene(dt, &input) {
            return;
        }
        self.update_quests();
        if let Some(mut conv) = self.talk {
            // arriba/abajo eligen opción; hablar o atacar avanza o elige
            if input.nav_up || input.nav_down {
                self.with_facts(|f| conv.move_cursor(if input.nav_up { -1 } else { 1 }, f));
            }
            self.talk = Some(conv);
            if input.talk || input.attack {
                let step = self.with_facts(|f| conv.advance(f));
                self.apply_effects(&step.effects);
                if step.remember {
                    let who = script::actor(&conv.dialogo().actor).map(|a| a.nombre.as_str()).unwrap_or("");
                    self.notice = Some((format!("{who} recordará esto."), NOTICE_TIME));
                }
                if step.done {
                    self.seen_dialogs.insert(conv.dialogo().id.clone());
                    self.talk = None;
                } else {
                    self.talk = Some(conv);
                }
            }
            self.hero.moving = false;
            return;
        }
        // atacar también habla, pero solo en calma (con enemigos cerca, atacar es atacar)
        let calm = !self.foes.iter().any(|f| f.alive() && f.kind != FoeKind::Muneco);
        let wants_talk = self.leader.is_none() && (input.talk || (input.attack && self.hero.action == fight::Action::Libre && calm));
        // capturar a un guerrero rendido va antes que hablar (071)
        if (input.talk || (input.attack && calm)) && self.leader.is_none() && !self.fade.busy() {
            if let Some(i) = self.rendido_al_alcance() {
                self.capturar(i);
                return;
            }
        }
        // E junto a la boca de una dimensión también entra (072), además de caminar dentro
        if input.talk && !self.fade.busy() && self.leader.is_none() && self.talk.is_none() {
            if let Some((_, l)) = self.boca_al_alcance() {
                if let Some((to, at)) = self.zone.exits.get(&l) {
                    self.fade = Fade::Sale(0.0, to.clone(), *at);
                    return;
                }
            }
        }
        if wants_talk && !self.fade.busy() && self.hero.fall_t.is_none() && self.npc_in_reach().is_none() {
            if let Some(a) = self.altar_in_reach() {
                self.use_altar(a);
                return;
            }
        }
        if wants_talk && !self.fade.busy() && self.hero.fall_t.is_none() {
            if let Some(npc) = self.npc_in_reach() {
                // una escena al hablar con alguien va antes que su diálogo
                if self.try_trigger(&super::scene::Disparador::Hablar(actor_id(npc).to_string())) {
                    return;
                }
                if let Some((d, _)) = self.with_facts(|f| script::pick(actor_id(npc), f)) {
                    self.talk = Some(Conv::new(d));
                    self.hero.moving = false;
                    return;
                }
            }
        }
        // pausa de impacto: todo se congela un instante
        if self.hitstop > 0.0 {
            self.hitstop -= dt;
            return;
        }
        let dt = if self.slowmo > 0.0 {
            self.slowmo -= dt;
            dt * 0.35
        } else {
            dt
        };
        self.shake = (self.shake - dt * 30.0).max(0.0);
        if input.switch {
            self.switch_leader();
        }
        // cuando otro lleva el mando, la entrada mueve a ese miembro y Quetzalcóatl sigue su propia IA
        let ally_input = input;
        let input = if self.leader.is_some() { self.hero_follow_input() } else { input };
        let busy = self.fade.busy();
        if !busy && self.hero.fall_t.is_none() && !self.hero_down {
            if input.use_item {
                self.use_healing();
            }
            self.update_fight(dt, &input);
        }
        self.update_allies(dt, &ally_input);
        self.update_foes(dt);
        self.update_traps(dt);
        self.update_delve(dt);
        self.update_gift_fx(dt);
        self.offer_cool = (self.offer_cool - dt).max(0.0);
        self.boss_intro = (self.boss_intro - dt).max(0.0);
        self.dodge_cuts();
        self.room_time += dt;
        let h = &mut self.hero;
        h.safe_t = (h.safe_t - dt).max(0.0);
        if busy || self.hero_down {
            h.moving = false;
        } else if let Some(t) = h.fall_t.as_mut() {
            *t += dt;
            if *t >= FALL_TIME {
                let (hp, back) = motion::fall(h.hp, h.last_safe);
                h.hp = hp;
                h.pos = back;
                h.fall_t = None;
                h.safe_t = SAFE_TIME;
                h.falls += 1;
            }
        } else {
            let dir = motion::input_dir(input.left, input.right, input.up, input.down);
            // el viento (070): la ráfaga y el planeo gastan tonalli y tienen enfriamiento
            self.rafaga_cool = (self.rafaga_cool - dt).max(0.0);
            self.planeo_cool = (self.planeo_cool - dt).max(0.0);
            let libre = h.action == fight::Action::Libre && self.soplo == Soplo::Nada;
            let rumbo = if dir != Vec2::ZERO { dir.normalize() } else { mirada(h.facing) };
            if libre && input.rafaga && self.rafaga_cool <= 0.0 && h.tonalli >= RAFAGA_TONALLI {
                h.tonalli -= RAFAGA_TONALLI;
                self.rafaga_cool = RAFAGA_COOL;
                self.soplo = Soplo::Rafaga(RAFAGA_DUR, rumbo);
                self.sfx.push(super::music::Sfx::Viento);
            } else if libre && input.planeo && self.planeo_cool <= 0.0 && h.tonalli >= PLANEO_TONALLI {
                h.tonalli -= PLANEO_TONALLI;
                self.planeo_cool = PLANEO_COOL;
                let c = h.pos + FEET / 2.0;
                let alt0 = self.zone.abierto.as_ref().map_or(0, |m| m.casilla((c.x / TS) as i32, (c.y / TS) as i32).alt as i32);
                self.soplo = Soplo::Planeo(PLANEO_DUR, rumbo, alt0);
                self.sfx.push(super::music::Sfx::Viento);
            }
            let (vel, turn) = fight_motion(h, dir);
            if turn {
                h.facing = Facing::from_dir(dir, h.facing);
            }
            h.moving = vel != Vec2::ZERO && matches!(h.action, fight::Action::Libre | fight::Action::Carga { .. });
            if h.moving {
                h.walk_t += dt;
            }
            let mut planeando = false;
            match self.soplo {
                Soplo::Rafaga(t, d) => {
                    h.pos = motion::move_and_slide(&self.zone, h.pos, FEET, d * RAFAGA_VEL * dt).0;
                    self.soplo = if t - dt > 0.0 { Soplo::Rafaga(t - dt, d) } else { Soplo::Nada };
                }
                Soplo::Planeo(t, d, alt0) => {
                    planeando = true;
                    h.pos = motion::move_and_slide(&Planeo { zone: &self.zone, alt0 }, h.pos, FEET, d * PLANEO_VEL * dt).0;
                    if t - dt > 0.0 {
                        self.soplo = Soplo::Planeo(t - dt, d, alt0);
                    } else {
                        self.soplo = Soplo::Nada;
                        // si el viento no alcanzó tierra, vuelve al último suelo firme
                        if motion::overlaps_solid(&self.zone, Rect::new(h.pos.x, h.pos.y, FEET.x, FEET.y)) {
                            h.pos = h.last_safe;
                            h.hp = (h.hp - 1).max(1);
                            self.notice = Some(("El viento no alcanzó la orilla.".into(), NOTICE_TIME));
                        }
                    }
                }
                Soplo::Nada => h.pos = motion::move_and_slide(&self.zone, h.pos, FEET, vel * dt).0,
            }
            // el suelo quebradizo y las salidas no sirven de punto de reaparición (en una sala sellada, la puerta
            // regresa al héroe a su último punto seguro: si ese fuera la puerta misma, quedaría atrapado en ella)
            let unsafe_cell = matches!(self.zone.cell_under(h.pos), Cell::Trampa(b'%') | Cell::Salida(_));
            if !planeando && motion::firm_ground(&self.zone, h.pos, FEET) && !unsafe_cell && !motion::overlaps_solid(&self.zone, Rect::new(h.pos.x, h.pos.y, FEET.x, FEET.y)) {
                h.last_safe = h.pos;
            } else if motion::over_pit(&self.zone, h.pos, FEET) {
                h.fall_t = Some(0.0);
            }
            self.touch_cell();
        }
        let target = self.leader_center();
        self.cam = motion::follow(self.cam, target, vec2(48.0, 32.0), vec2(VW, VH), self.zone.size_px());
    }

    /// Centro de quien lleva el mando (la cámara lo sigue).
    pub fn leader_center(&self) -> Vec2 {
        match self.leader {
            Some(i) => self.party.members[i].center(),
            None => self.hero_center(),
        }
    }

    /// Primer compañero activo en pie.
    pub fn standing_ally(&self) -> Option<usize> {
        self.party.active.iter().copied().find(|&i| !self.party.members[i].down())
    }

    /// Pasa el mando al siguiente del grupo que siga en pie (Quetzalcóatl, luego los compañeros activos).
    pub fn switch_leader(&mut self) {
        let mut order: Vec<Option<usize>> = Vec::new();
        if !self.hero_down {
            order.push(None);
        }
        order.extend(self.party.active.iter().filter(|&&i| !self.party.members[i].down()).map(|&i| Some(i)));
        if order.len() < 2 {
            return;
        }
        let at = order.iter().position(|o| *o == self.leader).unwrap_or(0);
        self.leader = order[(at + 1) % order.len()];
        self.hero.moving = false;
        let name = self.leader.map(|i| self.party.members[i].kind.name()).unwrap_or("Quetzalcóatl");
        self.notice = Some((format!("Al mando: {name}"), NOTICE_TIME));
    }

    /// IA de Quetzalcóatl cuando otro lleva el mando: pelea si hay enemigos cerca; si no, sigue al líder.
    fn hero_follow_input(&self) -> Input {
        let c = self.hero_center();
        let near = self.foes.iter().any(|f| f.alive() && f.kind != FoeKind::Muneco && (f.center() - c).length() < 110.0);
        if near {
            let mut i = self.auto_fight((self.time * 60.0) as u32);
            i.special = false;
            i.frenzy = false;
            return i;
        }
        let goal = self.leader_center();
        if (goal - c).length() < 26.0 {
            return Input::default();
        }
        let tile = |p: Vec2| ((p.x / TS).floor() as i32, (p.y / TS).floor() as i32);
        let pass = |t: super::path::Tile| super::path::walkable(&self.zone, t) && !matches!(self.zone.at(t.0, t.1), Cell::Salida(_));
        let to = if super::party::line_clear(&self.zone, c, goal) {
            goal
        } else {
            match super::path::astar(&pass, tile(c), tile(goal), 800).and_then(|p| p.first().copied()) {
                Some(t) => vec2(t.0 as f32 * TS + 8.0, t.1 as f32 * TS + 8.0),
                None => goal,
            }
        };
        let d = to - c;
        let dead = 2.0;
        Input { left: d.x < -dead, right: d.x > dead, up: d.y < -dead, down: d.y > dead, ..Default::default() }
    }

    /// Habitantes presentes en la zona: (letra, centro del tile).
    pub fn npcs(&self) -> Vec<(u8, Vec2)> {
        let celdas: Box<dyn Iterator<Item = (usize, usize)>> = if self.zone.abierto.is_some() {
            Box::new(self.zone.extra.keys().map(|&(x, y)| (x as usize, y as usize)).collect::<Vec<_>>().into_iter())
        } else {
            Box::new((0..self.zone.h).flat_map(|y| (0..self.zone.w).map(move |x| (x, y))))
        };
        celdas
            .filter_map(|(x, y)| match self.zone.at(x as i32, y as i32) {
                Cell::Npc(k) if self.npc_here(k) && !self.in_party(k) => Some((k, vec2(x as f32 * TS + 8.0, y as f32 * TS + 8.0))),
                _ => None,
            })
            // los compañeros del grupo también se pueden hablar
            .chain(self.party.actives().filter(|a| !a.down()).filter_map(|a| ally_npc(a.kind).map(|k| (k, a.center()))))
            .collect()
    }

    /// ¿Ese habitante anda en el grupo? (entonces no está parado en su lugar de la aldea)
    pub fn in_party(&self, npc: u8) -> bool {
        self.party.members.iter().any(|m| ally_npc(m.kind) == Some(npc))
    }

    /// El habitante más cercano al alcance, si hay; prefiere al que está hacia donde mira el héroe.
    pub fn npc_in_reach(&self) -> Option<u8> {
        let c = self.hero_center();
        let f = match self.hero.facing {
            Facing::Abajo => vec2(0.0, 1.0),
            Facing::Arriba => vec2(0.0, -1.0),
            Facing::Izquierda => vec2(-1.0, 0.0),
            Facing::Derecha => vec2(1.0, 0.0),
        };
        // los compañeros del grupo van pegados al héroe: ceden el turno a cualquier otro habitante al alcance (073)
        let del_grupo = |k: u8| self.party.members.iter().any(|m| ally_npc(m.kind) == Some(k));
        self.npcs()
            .into_iter()
            .filter(|(_, p)| (*p - c).length() <= TALK_REACH)
            .min_by(|a, b| {
                let score = |(k, p): (u8, Vec2)| (p - c).length() - (p - c).normalize_or_zero().dot(f) * 8.0 + if del_grupo(k) { 1000.0 } else { 0.0 };
                score(*a).total_cmp(&score(*b))
            })
            .map(|(k, _)| k)
    }

    /// Efecto de la celda bajo los pies: salidas y disparadores.
    fn touch_cell(&mut self) {
        match self.zone.cell_under(self.hero.pos) {
            Cell::Salida(_) if self.sealed() => {
                // la sala del guardián se sella mientras pelea
                if self.lock_hint <= 0.0 {
                    self.lock_hint = 3.0;
                    self.notice = Some(("La sala está sellada mientras viva el guardián.".into(), NOTICE_TIME));
                }
                // se le empuja una casilla hacia dentro de la sala (no a su último punto seguro: podría ser la puerta)
                let c = self.hero_center();
                let t = ((c.x / TS).floor() as i32, (c.y / TS).floor() as i32);
                let mid = vec2(self.zone.w as f32, self.zone.h as f32) * TS / 2.0;
                let inside = [(1, 0), (-1, 0), (0, 1), (0, -1)]
                    .iter()
                    .map(|(dx, dy)| (t.0 + dx, t.1 + dy))
                    .filter(|n| super::path::walkable(&self.zone, *n) && !matches!(self.zone.at(n.0, n.1), Cell::Salida(_)))
                    .min_by(|a, b| (zone::tile_center(a.0 as usize, a.1 as usize) - mid).length().total_cmp(&(zone::tile_center(b.0 as usize, b.1 as usize) - mid).length()));
                if let Some(n) = inside {
                    self.hero.pos = zone::tile_center(n.0 as usize, n.1 as usize) - FEET / 2.0;
                    self.hero.last_safe = self.hero.pos;
                } else {
                    self.hero.pos = self.hero.last_safe;
                }
            }
            Cell::Salida(l) => {
                // solo se sale caminando a propósito (un empujón no saca de la sala)
                if self.exits_armed && self.hero.moving {
                    if let Some((to, at)) = self.zone.exits.get(&l) {
                        self.fade = Fade::Sale(0.0, to.clone(), *at);
                    }
                }
            }
            Cell::Disparador(d) => {
                self.exits_armed = true;
                // escena al pisar el disparador (ticket 051)
                let z = self.zone.id.clone();
                if self.try_trigger(&super::scene::Disparador::Pisar(z, d - b'0')) {
                    return;
                }
                let key = (self.zone.id.clone(), d);
                if !self.seen.contains(&key) {
                    if let Some(t) = self.zone.notices.get(&d) {
                        self.notice = Some((t.clone(), NOTICE_TIME));
                    }
                    self.seen.push(key);
                }
            }
            _ => self.exits_armed = true,
        }
    }

    /// Cámara de mundo alineada a medio píxel lógico.
    pub fn world_cam(&self) -> Vec2 {
        vec2((self.cam.x * 2.0).round() / 2.0, (self.cam.y * 2.0).round() / 2.0)
    }

    /// Luces de la zona para el mapa de luz (ticket 029): aura del héroe y brillo de las salidas.
    pub fn lights(&self) -> Vec<Light> {
        // en los niveles oscuros (aguas negras) el aura del héroe es lo único que alumbra
        let dark = self.ground.look.ambient.r < 0.2;
        let mut v = vec![if dark {
            Light::new(self.hero_center() + vec2(0.0, -8.0), 96.0, hex(0xffe4b8), 0.7)
        } else {
            Light::new(self.hero_center() + vec2(0.0, -8.0), 70.0, hex(0xffd9a0), 0.22)
        }];
        let accent = self.ground.look.accent;
        for (x, y) in self.zone.exits.keys().flat_map(|l| self.zone.tiles_of(Cell::Salida(*l))) {
            v.push(Light::new(vec2(x as f32 * TS + 8.0, y as f32 * TS + 8.0), 34.0, accent, 0.18));
        }
        // altares: el encendido alumbra más
        for (x, y) in self.zone.tiles_of(Cell::Altar) {
            let lit = self.respawn.0 == self.zone.id && self.respawn.1 == Some((x, y));
            v.push(Light::new(vec2(x as f32 * TS + 8.0, y as f32 * TS - 2.0), if lit { 48.0 } else { 26.0 }, hex(0xffb050), if lit { 0.3 } else { 0.12 }));
        }
        // aura de los jefes mayores (los colores del rediseño)
        for f in self.foes.iter().filter(|f| f.alive() && !f.hidden) {
            let c = match f.kind {
                FoeKind::Tezcatlipoca => Some(0x9a5aff),
                FoeKind::Itzpapalotl => Some(0xff4a3a),
                FoeKind::Mictlantecuhtli => Some(0x8affc0),
                _ => None,
            };
            if let Some(c) = c {
                v.push(Light::new(f.body() + vec2(0.0, -10.0), 64.0, hex(c), 0.32));
            }
        }
        // los enemigos que preparan un golpe se iluminan en rojo (como en el juego anterior)
        for f in self.foes.iter().filter(|f| f.winding_up()) {
            v.push(Light::new(f.body(), 30.0, hex(0xff3020), 0.3));
        }
        if self.zone.biome != "superficie" {
            for f in self.foes.iter().filter(|f| f.kind == FoeKind::Tzitzimitl && f.alive()) {
                v.push(Light::new(f.body(), 26.0, hex(0xc07ae8), 0.18));
            }
        }
        v
    }

    /// Mundo: fondo fuera del mapa con neblina en paralaje, terreno horneado, brillo del agua y entidades
    /// ordenadas por profundidad.
    /// Los efectos del combate sobre el piso isométrico (072): avisos de ataque, trampas, flechas, golpes y dones. Se
    /// dibujan en píxeles cenitales con la cámara de `iso::vista::PlanoCenital`.
    pub fn draw_fx_iso(&self) {
        self.draw_telegraphs();
        self.draw_fight_fx();
        self.draw_gift_fx();
    }

    pub fn draw_world(&self, rt: &RenderTarget, art: &Art) {
        let c = self.world_cam();
        let (cx, cy) = (c.x, c.y);
        let look = &self.ground.look;
        // fondo y neblina lenta en paralaje (se ve en zonas más chicas que la pantalla)
        let mut sc = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
        sc.render_target = Some(rt.clone());
        set_camera(&sc);
        clear_background(look.void);
        for k in 0..14 {
            let hk = hash(k, 77);
            let (bx, by) = ((hk % 997) as f32, ((hk / 997) % 613) as f32);
            let x = (bx - cx * 0.5 + self.time * (4.0 + k as f32 % 3.0)).rem_euclid(VW + 120.0) - 60.0;
            let y = (by - cy * 0.5).rem_euclid(VH + 60.0) - 30.0;
            draw_ellipse(x, y, 40.0 + (hk % 30) as f32, 10.0 + (hk % 7) as f32, 0.0, crate::art::with_alpha(mix(look.void, look.accent, 0.12), 0.35));
        }
        let sh = if self.shake > 0.0 { vec2(((self.time * 91.0).sin() * self.shake).round() * 0.5, ((self.time * 67.0).cos() * self.shake).round() * 0.5) } else { Vec2::ZERO };
        let mut wc = Camera2D::from_display_rect(Rect::new(cx + sh.x, cy + sh.y, VW, VH));
        wc.render_target = Some(rt.clone());
        set_camera(&wc);
        self.ground.draw(c, vec2(VW, VH));
        let (x0, x1) = (((cx / TS).floor() as i32 - 1).max(0), (((cx + VW) / TS).ceil() as i32 + 1).min(self.zone.w as i32));
        let (y0, y1) = (((cy / TS).floor() as i32 - 1).max(0), (((cy + VH) / TS).ceil() as i32 + 2).min(self.zone.h as i32));
        // brillo animado del agua (lo demás está horneado)
        for ty in y0..y1 {
            for tx in x0..x1 {
                if self.zone.at(tx, ty) != Cell::Agua || self.zone.at(tx, ty - 1) != Cell::Agua {
                    continue;
                }
                let (px, py) = (tx as f32 * TS, ty as f32 * TS);
                let ph = (self.time * 1.7 + tx as f32 * 0.9 + ty as f32 * 0.55).sin();
                if ph > 0.55 {
                    let off = (hash(tx as i64, ty as i64) % 8) as f32;
                    draw_rectangle(px + off, py + 5.0 + off * 0.5, 5.0, 0.5, crate::art::with_alpha(look.water[2], (ph - 0.55) * 2.2));
                }
            }
        }
        self.draw_telegraphs();
        self.draw_delve();
        // entidades ordenadas por la y de sus pies (y-sort): pilares, vasijas y el héroe
        enum Ent {
            Ally(usize),
            Actor(&'static str),
            Altar(f32, f32, bool),
            Foe(usize),
            Pilar(f32, f32),
            Vasija(f32, f32),
            Arbol(f32, f32, u32),
            Npc(u8, f32, f32),
            Heroe,
        }
        let mut ents: Vec<(f32, Ent)> = Vec::new();
        for ty in y0..y1 {
            for tx in x0..x1 {
                let (px, py) = (tx as f32 * TS, ty as f32 * TS);
                match self.zone.at(tx, ty) {
                    Cell::Pilar => ents.push((py + TS, Ent::Pilar(px, py))),
                    Cell::Vasija => ents.push((py + TS, Ent::Vasija(px, py))),
                    Cell::Altar => ents.push((py + TS, Ent::Altar(px, py, self.respawn.0 == self.zone.id && self.respawn.1 == Some((tx as usize, ty as usize))))),
                    Cell::Arbol => ents.push((py + TS, Ent::Arbol(px, py, hash(tx as i64, ty as i64) % 3))),
                    Cell::Npc(k) if self.npc_here(k) && !self.in_party(k) && !self.in_scene(actor_id(k)) => ents.push((py + TS - 2.0, Ent::Npc(k, px, py))),
                    _ => {}
                }
            }
        }
        ents.push((self.hero.pos.y + FEET.y, Ent::Heroe));
        for (i, f) in self.foes.iter().enumerate() {
            ents.push((f.pos.y + f.kind.size().y, Ent::Foe(i)));
        }
        for &i in &self.party.active {
            ents.push((self.party.members[i].pos.y + super::party::SIZE.y, Ent::Ally(i)));
        }
        // actores de la escena en curso (el héroe ya está)
        if let Some(run) = &self.scene {
            for (id, p) in &run.actors {
                if id != super::scene::HERO {
                    let id: &'static str = super::scene::escenas()[run.scene].actores.iter().find(|a| &a.0 == id).map(|a| a.0.as_str()).unwrap_or("");
                    ents.push((p.pos.y + 3.0, Ent::Actor(id)));
                }
            }
        }
        let ys: Vec<f32> = ents.iter().map(|e| e.0).collect();
        for i in motion::draw_order(&ys) {
            match ents[i].1 {
                Ent::Pilar(px, py) => {
                    draw_ellipse(px + 8.0, py + 13.0, 9.0, 3.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
                    art.props.stela.draw(px + 8.0, py + 14.0, false, 0.5, WHITE, false);
                }
                Ent::Altar(px, py, lit) => {
                    draw_ellipse(px + 8.0, py + 13.0, 11.0, 3.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
                    let s = if lit { &art.props.altar_lit } else { &art.props.altar };
                    s.draw(px + 8.0, py + 14.0, false, 0.5, WHITE, false);
                }
                Ent::Vasija(px, py) => {
                    draw_ellipse(px + 8.0, py + 13.0, 7.0, 2.5, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
                    art.props.pot.draw(px + 8.0, py + 14.0, false, 0.5, WHITE, false);
                }
                Ent::Arbol(px, py, v) => {
                    draw_ellipse(px + 8.0, py + 13.0, 14.0, 5.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
                    art.props.trees[v as usize % art.props.trees.len()].draw(px + 8.0, py + 14.0, v == 1, 0.5, WHITE, false);
                }
                Ent::Npc(k, px, py) => {
                    let Some(n) = art.npcs.iter().find(|n| n.0 == k).map(|n| &n.1) else { continue };
                    let fl = if n.floats { (self.time * 2.0 + px).sin() * 1.5 - 3.0 } else { 0.0 };
                    draw_ellipse(px + 8.0, py + 13.0, 6.0, 2.4, 0.0, Color::new(0.0, 0.0, 0.0, if n.floats { 0.18 } else { 0.35 }));
                    let f = &n.frames[((self.time * 1.5 + px * 0.1) as usize) % n.frames.len()];
                    // Xólotl mira hacia el héroe
                    let flip = k == b'x' && self.hero_center().x < px + 8.0;
                    f.draw(px + 8.0, py + 14.0 + fl, flip, 0.5, n.tint, false);
                    // aviso de diálogo nuevo
                    if self.talk.is_none() && self.scene.is_none() && self.with_facts(|f| script::has_new(actor_id(k), f)) {
                        let bob = ((self.time * 4.0).sin() * 1.0).round();
                        font::draw_centered("!", px + 8.0, py - 26.0 + bob + fl, 1.0, hex(0xffd23f));
                    }
                }
                Ent::Heroe => self.draw_hero(art),
                Ent::Foe(i) => self.draw_foe(&self.foes[i], art),
                Ent::Ally(i) => self.draw_ally(&self.party.members[i], art),
                Ent::Actor(id) => self.draw_scene_actor(id, art),
            }
        }
        self.draw_gift_fx();
        self.draw_fight_fx();
    }

    /// HUD (cámara de pantalla activa): nombre de la zona, vida, avisos y fundido.
    pub fn draw_hud(&self, art: &Art) {
        if let Some(run) = &self.scene {
            // escena: franjas de cine, el fundido, lo que se dice (encima del negro: en las escenas a oscuras también
            // se lee, 073) y "X: saltar" si ya se vio
            draw_rectangle(0.0, 0.0, VW, 14.0, BLACK);
            draw_rectangle(0.0, VH - 8.0, VW, 8.0, BLACK);
            if run.fade > 0.0 {
                draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, run.fade));
            }
            if let Some(conv) = self.talk {
                let opts: Vec<&str> = if self.with_facts(|f| conv.choosing(f)) { self.with_facts(|f| conv.options(f)).iter().map(|(_, o)| o.texto.as_str()).collect() } else { Vec::new() };
                self.draw_speech(art, conv.speaker(), conv.text(), &opts, conv.cursor, true);
            } else if let Some((who, text, typed)) = run.speech() {
                let shown: String = text.chars().take(typed).collect();
                self.draw_speech(art, who, &shown, &[], 0, typed >= text.chars().count());
            }
            if self.seen_scenes.contains(&run.escena().id) {
                font::draw("X: saltar", VW - 50.0, 3.0, 1.0, hex(0xc8b8a0));
            }
            font::draw("Z sostenida: acelerar", 6.0, 3.0, 1.0, crate::art::with_alpha(hex(0xc8b8a0), 0.6));
            return;
        }
        // en el mundo abierto y las dimensiones el nombre del lugar, las barras y "hablar" los dibuja la interfaz
        // isométrica (066, 072)
        let abierto = self.isometrica();
        if !abierto {
            draw_rectangle(4.0, 4.0, font::text_width(&self.zone.name, 1.0) + 8.0, 16.0, Color::new(0.05, 0.04, 0.06, 0.8));
            font::draw(&self.zone.name, 8.0, 8.0, 1.0, hex(0xf2e6c9));
            self.draw_fight_hud();
        }
        self.draw_boss_hud();
        if let Some((t, left)) = &self.notice {
            let a = left.min(0.5) * 2.0;
            let w = font::text_width(t, 1.0) + 16.0;
            // en el mundo abierto, arriba de la barra de habilidades
            let y = if abierto { VH - 62.0 } else { VH - 34.0 };
            draw_rectangle((VW - w) / 2.0, y, w, 18.0, Color::new(0.05, 0.04, 0.06, 0.85 * a));
            font::draw_centered(t, VW / 2.0, y + 5.0, 1.0, Color::new(0.95, 0.9, 0.79, a));
        }
        if let Some(conv) = self.talk {
            let opts: Vec<&str> = if self.with_facts(|f| conv.choosing(f)) { self.with_facts(|f| conv.options(f)).iter().map(|(_, o)| o.texto.as_str()).collect() } else { Vec::new() };
            self.draw_speech(art, conv.speaker(), conv.text(), &opts, conv.cursor, true);
        } else if self.dead.is_some() {
        } else if !abierto && self.npc_in_reach().is_some() && !self.fade.busy() && !self.foes.iter().any(|f| f.alive() && f.kind != FoeKind::Muneco) {
            font::draw_centered("E: hablar", VW / 2.0, VH - 14.0, 1.0, hex(0xc8b8a0));
        } else if !abierto && self.altar_in_reach().is_some() && !self.fade.busy() {
            font::draw_centered("E: orar en el altar (guardar)", VW / 2.0, VH - 14.0, 1.0, hex(0xc8b8a0));
        }
        if let Some(cur) = self.viaje {
            let d = self.destinos();
            let alto = 26.0 + d.len() as f32 * 12.0;
            let (x0, y0) = (VW / 2.0 - 90.0, VH / 2.0 - alto / 2.0);
            draw_rectangle(x0, y0, 180.0, alto, Color::new(0.06, 0.05, 0.07, 0.92));
            draw_rectangle_lines(x0, y0, 180.0, alto, 1.0, hex(0xe8c05c));
            font::draw("Viajar con el viento", x0 + 8.0, y0 + 6.0, 1.0, hex(0xe8c05c));
            for (i, (_, n)) in d.iter().enumerate() {
                let c = if i == cur { hex(0xf2e6c9) } else { hex(0x9c8f78) };
                font::draw(&format!("{} {n}", if i == cur { ">" } else { " " }), x0 + 10.0, y0 + 20.0 + i as f32 * 12.0, 1.0, c);
            }
        }
        if let Some(t) = self.dead {
            let a = (t / 0.4).min(1.0);
            draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.08, 0.0, 0.02, 0.75 * a));
            font::draw_centered("Caíste", VW / 2.0, VH / 2.0 - 8.0, 2.0, Color::new(1.0, 0.42, 0.35, a));
            font::draw_centered("Vuelves al último altar con tu nivel y tu equipo.", VW / 2.0, VH / 2.0 + 14.0, 1.0, Color::new(0.95, 0.9, 0.8, a));
        }
        let fa = self.fade.alpha();
        if fa > 0.0 {
            draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, fa));
        }
    }

    fn draw_hero<'a>(&self, art: &'a Art) {
        let h = &self.hero;
        if self.hero_down {
            // caído: echado y gris, hasta que termine el combate
            let base = h.pos + vec2(FEET.x / 2.0, FEET.y);
            draw_ellipse(base.x, base.y - 1.0, 8.0, 2.6, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
            art.hero.lado.hurt.draw_rot(base.x, base.y - 3.0, 1.45, 0.5, Color::new(0.6, 0.6, 0.7, 0.85));
            return;
        }
        if h.safe_t > 0.0 && ((h.safe_t * 12.0) as i32) % 2 == 0 {
            return;
        }
        let (dir, flip) = match h.facing {
            Facing::Abajo => (&art.hero.frente, false),
            Facing::Arriba => (&art.hero.espaldas, false),
            Facing::Derecha => (&art.hero.lado, false),
            Facing::Izquierda => (&art.hero.lado, true),
        };
        let base = h.pos + vec2(FEET.x / 2.0, FEET.y);
        let mut scale = 1.0;
        let pick = |v: &'a Vec<crate::canvas::Spr>, k: f32| &v[((k * v.len() as f32) as usize).min(v.len() - 1)];
        let spr = if let Some(t) = h.fall_t {
            scale = (1.0 - t / FALL_TIME).max(0.05);
            &dir.fall
        } else if let fight::Action::Golpe { hit, t, .. } = h.action {
            pick(&dir.attack[hit], t / fight::HIT_DUR[hit])
        } else if let fight::Action::Carga { .. } = h.action {
            &dir.attack[2][0]
        } else if let fight::Action::Giro { t } = h.action {
            // el giro recorre las cuatro vistas
            let k = (t / fight::SPIN_DUR * 8.0) as usize % 4;
            let d = [&art.hero.frente, &art.hero.lado, &art.hero.espaldas, &art.hero.lado][k];
            return draw_spin(d.attack[2].last().unwrap(), base, k == 3);
        } else if let fight::Action::Especial { .. } = h.action {
            dir.attack[2].last().unwrap()
        } else if let fight::Action::Esquiva { t, dir: d } = h.action {
            // estela de la esquiva
            for k in 1..=2 {
                dir.dodge.draw(base.x - d.x * k as f32 * 7.0, base.y - 0.5 - d.y * k as f32 * 7.0, flip, 0.5, Color::new(0.6, 1.0, 0.85, 0.25 * (1.0 - t / fight::DODGE_DUR)), false);
            }
            &dir.dodge
        } else if let fight::Action::Herido { .. } = h.action {
            &dir.hurt
        } else if h.moving {
            &dir.walk[(h.walk_t * 9.0) as usize % dir.walk.len()]
        } else {
            &dir.idle[(self.time * 3.0) as usize % dir.idle.len()]
        };
        draw_ellipse(base.x, base.y - 1.0, 6.0 * scale, 2.5 * scale, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
        let tint = if h.frenzy_t > 0.0 { Color::new(1.0, 0.82, 0.78, 1.0) } else { WHITE };
        spr.draw(base.x, base.y - 0.5, flip, 0.5 * scale, tint, matches!(h.action, fight::Action::Herido { t } if t < 0.08));
    }

    /// Un actor de escena: compañeros con su arte de grupo, habitantes con el suyo y Mictlantecuhtli con el de jefe.
    fn draw_scene_actor(&self, id: &str, art: &Art) {
        let Some(p) = self.scene.as_ref().and_then(|r| r.actors.get(id)) else { return };
        let base = p.pos + vec2(0.0, 3.0);
        let flip = p.facing == Facing::Izquierda;
        draw_ellipse(base.x, base.y - 1.0, 6.0, 2.4, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
        if let Some(k) = super::party::AllyKind::from_id(id) {
            if let Some(s) = art.allies.iter().find(|x| x.0 == k).map(|x| &x.1) {
                let d = match p.facing {
                    _ if s.side_only => &s.lado,
                    Facing::Abajo => &s.frente,
                    Facing::Arriba => &s.espaldas,
                    _ => &s.lado,
                };
                let spr = if p.moving { &d.walk[(self.time * 8.0) as usize % d.walk.len()] } else { &d.idle[(self.time * 2.0) as usize % d.idle.len()] };
                spr.draw(base.x, base.y - 0.5, flip, 0.5, WHITE, false);
            }
            return;
        }
        if id == "mictlantecuhtli" {
            if let Some(s) = art.foes.iter().find(|x| x.0 == FoeKind::Mictlantecuhtli).map(|x| &x.1) {
                let d = match p.facing {
                    Facing::Abajo => &s.frente,
                    Facing::Arriba => &s.espaldas,
                    _ => &s.lado,
                };
                d.walk[(self.time * 4.0) as usize % d.walk.len()].draw(base.x, base.y - 0.5, flip, 0.5, WHITE, false);
            }
            return;
        }
        if let Some(k) = script::actor(id).and_then(|a| a.letra) {
            if let Some(n) = art.npcs.iter().find(|n| n.0 == k as u8).map(|n| &n.1) {
                n.frames[(self.time * 1.5) as usize % n.frames.len()].draw(base.x, base.y - 0.5, flip, 0.5, n.tint, false);
            }
        }
    }

    /// Caja de diálogo con retrato: quién habla, texto y opciones (si hay).
    fn draw_speech(&self, art: &Art, speaker: &str, text: &str, opts: &[&str], cursor: usize, waiting: bool) {
        let actor = script::actor(speaker);
        let (name, color) = actor.map(|a| (a.nombre.as_str(), a.color)).unwrap_or(("", 0xf2e6c9));
        let lines = font::wrap(text, 60);
        // la caja crece hacia arriba si hay opciones
        let h = 52.0f32.max(22.0 + lines.len() as f32 * 9.0 + opts.len() as f32 * 10.0 + 6.0);
        let (x, y, w) = (12.0, VH - 10.0 - h, VW - 24.0);
        draw_rectangle(x, y, w, h, Color::new(0.03, 0.02, 0.05, 0.94));
        crate::codice::ornate_frame(x, y, w, h, hex(color));
        // retrato a la izquierda (64×64 del lienzo = 32 unidades, a resolución completa)
        let tx = match art.portraits.iter().find(|p| p.0 == name) {
            Some((_, p)) => {
                p.draw(x + 8.0, y + 10.0, false, 0.5, WHITE, false);
                x + 46.0
            }
            None => x + 10.0,
        };
        font::draw_s(name, tx, y + 7.0, 1.0, hex(color));
        for (i, l) in lines.iter().enumerate() {
            font::draw(l, tx, y + 19.0 + i as f32 * 9.0, 1.0, WHITE);
        }
        let oy = y + 22.0 + lines.len() as f32 * 9.0;
        for (i, o) in opts.iter().enumerate() {
            let on = i == cursor;
            if on {
                draw_rectangle(tx - 3.0, oy + i as f32 * 10.0 - 1.0, w - (tx - x) - 8.0, 10.0, Color::new(0.28, 0.16, 0.3, 0.95));
            }
            font::draw(&format!("{} {o}", if on { ">" } else { " " }), tx, oy + i as f32 * 10.0, 1.0, if on { hex(0xf2c14e) } else { hex(0xc8b8a0) });
        }
        if waiting && opts.is_empty() && ((self.time * 2.0) as i32) % 2 == 0 {
            font::draw("E", x + w - 16.0, y + h - 13.0, 1.0, crate::art::with_alpha(hex(0xc8b8a0), 0.9));
        }
    }

    fn draw_ally(&self, a: &super::party::Ally, art: &Art) {
        let base = a.pos + vec2(super::party::SIZE.x / 2.0, super::party::SIZE.y);
        let flip = a.facing == Facing::Izquierda;
        let Some(sprites) = art.allies.iter().find(|x| x.0 == a.kind).map(|x| &x.1) else { return };
        let frames = match a.facing {
            _ if sprites.side_only => &sprites.lado,
            Facing::Abajo => &sprites.frente,
            Facing::Arriba => &sprites.espaldas,
            _ => &sprites.lado,
        };
        if a.down() {
            let frames = sprites;
            // caído: echado y gris
            draw_ellipse(base.x, base.y - 1.0, 7.0, 2.4, 0.0, Color::new(0.0, 0.0, 0.0, 0.3));
            frames.down.draw_rot(base.x, base.y - 2.0, if flip { -1.4 } else { 1.4 }, 0.5, Color::new(0.6, 0.6, 0.7, 0.8));
            return;
        }
        draw_ellipse(base.x, base.y - 1.0, 6.0, 2.4, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
        let spr = if a.strike_t < 0.18 {
            &frames.strike
        } else if a.moving {
            &frames.walk[((a.walk / 5.0) as usize) % frames.walk.len()]
        } else {
            &frames.idle[(self.time * 2.0) as usize % frames.idle.len()]
        };
        let tint = if a.hurt_t > 0.0 { Color::new(1.0, 0.6, 0.6, 1.0) } else { WHITE };
        spr.draw(base.x, base.y - 0.5, flip, 0.5, tint, a.hurt_t > 0.2);
        // nombre de la habilidad que acaba de usar
        if let Some((sk, t)) = a.last_skill {
            if t < 1.2 {
                let alpha = (1.2 - t).min(0.4) / 0.4;
                font::draw_centered(sk.name(), base.x, base.y - 36.0 - t * 6.0, 1.0, Color::new(0.75, 0.95, 1.0, alpha));
            }
        }
        // marca del que lleva el mando
        if self.leader.map(|l| self.party.members[l].kind) == Some(a.kind) {
            let y = base.y - 26.0 + (self.time * 4.0).sin();
            draw_triangle(vec2(base.x - 2.5, y), vec2(base.x + 2.5, y), vec2(base.x, y + 3.0), hex(0xf2c14e));
        }
        // vida del compañero si está herido
        if a.hp < a.max_hp {
            let w = 12.0;
            draw_rectangle(base.x - w / 2.0, base.y - 22.0, w, 1.5, Color::new(0.03, 0.02, 0.05, 0.85));
            draw_rectangle(base.x - w / 2.0, base.y - 22.0, w * a.hp as f32 / a.max_hp as f32, 1.5, hex(0x6fe08a));
        }
    }

    fn draw_foe(&self, f: &Foe, art: &Art) {
        let base = f.pos + vec2(f.kind.size().x / 2.0, f.kind.size().y);
        let hover = f.kind.hover();
        let fly_bob = if hover > 0.0 { (f.t * 5.0).sin() * 1.5 } else { 0.0 };
        if !f.hidden {
            draw_ellipse(base.x, base.y - 1.0, 7.0, 2.6, 0.0, Color::new(0.0, 0.0, 0.0, if hover > 0.0 { 0.22 } else { 0.35 }));
            // maldición de Mictecacíhuatl: anillo morado bajo los pies
            if f.curse > 0.0 {
                let pulse = (self.time * 6.0).sin() * 0.15 + 0.6;
                draw_ellipse_lines(base.x, base.y - 1.0, 9.0, 3.4, 0.0, 1.0, Color::new(0.7, 0.3, 0.95, pulse));
            }
        }
        match f.kind {
            FoeKind::Muneco => {
                if let Some(d) = f.down {
                    // derribado: de lado, y se levanta
                    let k = if d > 1.2 { (1.5 - d) / 0.3 } else { 1.0 };
                    art.props.dummy.draw_rot(base.x, base.y - 0.5, k.clamp(0.0, 1.0) * 1.45, 0.5, WHITE);
                } else {
                    let wob = if f.flash > 0.0 || f.since_hit < 0.4 { (f.t * 40.0).sin() * 0.12 * (1.0 - f.since_hit / 0.4).max(0.0) } else { 0.0 };
                    if wob != 0.0 {
                        art.props.dummy.draw_rot(base.x, base.y - 0.5, wob, 0.5, WHITE);
                    } else {
                        art.props.dummy.draw(base.x, base.y - 0.5, false, 0.5, WHITE, f.flash > 0.0);
                    }
                }
            }
            kind => {
                let (art_kind, scale) = kind.art();
                let Some(set) = art.foes.iter().find(|s| s.0 == art_kind).map(|s| &s.1) else { return };
                let (d, flip) = match f.facing {
                    Facing::Abajo => (&set.frente, false),
                    Facing::Arriba => (&set.espaldas, false),
                    Facing::Derecha => (&set.lado, false),
                    Facing::Izquierda => (&set.lado, true),
                };
                let y = base.y - 0.5 - hover + fly_bob;
                if f.hidden {
                    // bajo tierra: solo ondas que avanzan
                    for k in 0..3 {
                        let r = 3.0 + ((self.time * 3.0 + k as f32 * 0.33).fract()) * 8.0;
                        draw_circle_lines(base.x, base.y - 2.0, r, 0.5, Color::new(0.5, 0.7, 0.9, 0.5 * (1.0 - r / 11.0)));
                    }
                    return;
                }
                if let Some(dt) = f.down {
                    // muerte: cae hacia atrás, se hunde y se desvanece
                    let k = (dt / super::foe::DEATH_TIME).min(1.0);
                    let a = 1.0 - k;
                    d.hurt.draw_rot(base.x, y + k * 3.0, if flip { -1.0 } else { 1.0 } * k * 1.2, 0.5 * scale, Color::new(1.0, 0.8, 0.8, a));
                    return;
                }
                let tint = if matches!(f.state, super::foe::State::Aturdido { .. }) { Color::new(0.75, 0.75, 1.0, 1.0) } else { WHITE };
                let spr = match f.state {
                    super::foe::State::Prepara { .. } => &d.windup,
                    super::foe::State::Golpea { .. } => &d.strike,
                    super::foe::State::Aturdido { .. } => &d.hurt,
                    _ if f.flash > 0.0 => &d.hurt,
                    _ => &d.walk[((if hover > 0.0 { f.t * 30.0 } else { f.walk }) / 6.0) as usize % d.walk.len()],
                };
                // los guardianes llevan un tinte propio y se dibujan más grandes
                let tint = if kind.is_guardian() { Color::new(tint.r * 0.9, tint.g * 0.82, tint.b * 0.86, 1.0) } else { tint };
                spr.draw(base.x, y, flip, 0.5 * scale, tint, f.flash > 0.06);
                if matches!(f.state, super::foe::State::Aturdido { .. }) {
                    for k in 0..3 {
                        let a = self.time * 5.0 + k as f32 * 2.1;
                        draw_circle(base.x + a.cos() * 6.0, y - 26.0 + a.sin() * 2.0, 0.8, hex(0xfff0a0));
                    }
                }
            }
        }
        // barra de vida si está herido
        if f.alive() && f.hp < f.max_hp {
            let w = 16.0;
            let x = base.x - w / 2.0;
            let y = base.y - 30.0 - hover;
            draw_rectangle(x - 0.5, y - 0.5, w + 1.0, 2.5, Color::new(0.03, 0.02, 0.05, 0.85));
            draw_rectangle(x, y, w * f.hp as f32 / f.max_hp as f32, 1.5, hex(0xe0473c));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(w: &mut World, input: Input, frames: usize) {
        for _ in 0..frames {
            w.update(1.0 / 60.0, input);
        }
    }

    #[test]
    fn the_test_zone_starts_on_firm_ground() {
        let w = World::at("prueba");
        assert_eq!((w.zone.w, w.zone.h), (40, 24));
        assert!(motion::firm_ground(&w.zone, w.hero.pos, FEET));
    }

    #[test]
    fn walking_into_the_pit_costs_one_life_and_returns_you() {
        let mut w = World::at("prueba");
        // junto al abismo grande (columnas 11–14, filas 8–10), caminando hacia él desde la izquierda
        w.hero.pos = vec2(8.0 * TS + 3.0, 10.0 * TS + 5.0);
        w.hero.last_safe = w.hero.pos;
        let right = Input { right: true, ..Default::default() };
        for _ in 0..120 {
            w.update(1.0 / 60.0, right);
            if w.hero.falls > 0 {
                break;
            }
        }
        assert_eq!(w.hero.falls, 1);
        assert_eq!(w.hero.hp, w.hero.max_hp - motion::PIT_DAMAGE);
        assert!(motion::firm_ground(&w.zone, w.hero.pos, FEET), "reaparece en suelo firme");
    }

    #[test]
    fn walking_through_an_exit_fades_into_the_other_zone_and_back() {
        let mut w = World::at("prueba");
        w.hero.pos = zone::tile_center(37, 11);
        let right = Input { right: true, ..Default::default() };
        run(&mut w, right, 90);
        assert_eq!(w.zone.id, "patio");
        assert!(!w.fade.busy(), "el fundido terminó");
        // llega junto a la salida, no encima: quedarse quieto no lo regresa
        run(&mut w, Input::default(), 60);
        assert_eq!(w.zone.id, "patio");
        // y caminar de vuelta a la salida lo regresa a la sala
        run(&mut w, Input { left: true, ..Default::default() }, 90);
        assert_eq!(w.zone.id, "prueba");
        assert!(w.hero.pos.x > 36.0 * TS, "aparece junto a la salida A de la sala: {:?}", w.hero.pos);
    }

    #[test]
    fn a_trigger_fires_once_when_entering_its_area() {
        let mut w = World::at("prueba");
        w.hero.pos = zone::tile_center(8, 8);
        let right = Input { right: true, ..Default::default() };
        run(&mut w, right, 20);
        assert!(w.notice.is_some(), "el aviso sale al pisar el disparador");
        assert_eq!(w.seen.len(), 1);
        w.notice = None;
        // salir y volver a entrar no lo repite
        run(&mut w, Input { left: true, ..Default::default() }, 30);
        run(&mut w, right, 25);
        assert!(w.notice.is_none());
        assert_eq!(w.seen.len(), 1);
    }

    /// La casilla de Tenoch en el mundo abierto (067).
    fn tenoch(w: &World) -> (i32, i32) {
        *w.zone.extra.iter().find(|(_, &c)| c == Cell::Npc(b't')).expect("Tenoch en el mundo").0
    }

    /// Junto a Tenoch, mirándolo desde abajo.
    fn junto_a_tenoch(w: &mut World) {
        let (tx, ty) = tenoch(w);
        w.hero.pos = zone::tile_center(tx as usize, (ty + 1) as usize);
        w.hero.facing = Facing::Arriba;
    }

    #[test]
    fn talking_to_a_resident_opens_their_dialog_and_marks_it_seen() {
        let mut w = World::new();
        // sin el grupo: Xólotl también se puede hablar y aquí no interesa
        w.party = super::super::party::Party::default();
        junto_a_tenoch(&mut w);
        assert_eq!(w.npc_in_reach(), Some(b't'));
        let talk = Input { talk: true, ..Default::default() };
        w.update(1.0 / 60.0, talk);
        let conv = w.talk.expect("se abrió el diálogo");
        assert_eq!((conv.dialogo().id.as_str(), conv.line), ("te1", 0));
        // mientras habla, moverse no hace nada
        let before = w.hero.pos;
        w.update(1.0 / 60.0, Input { left: true, ..Default::default() });
        assert_eq!(w.hero.pos, before);
        // las líneas hasta la pregunta, la primera opción y su respuesta: se cierra y queda visto
        for _ in 0..8 {
            if w.talk.is_none() {
                break;
            }
            w.update(1.0 / 60.0, talk);
        }
        assert!(w.talk.is_none(), "sigue abierto: {:?}", w.talk);
        assert!(w.seen_dialogs.contains("te1"));
        // lejos de todos, hablar no abre nada
        w.hero.pos += vec2(20.0 * TS, 0.0);
        w.update(1.0 / 60.0, talk);
        assert!(w.talk.is_none());
    }

    #[test]
    fn a_dialog_choice_sets_its_flag_and_is_remembered() {
        let mut w = World::new();
        w.party = super::super::party::Party::default();
        junto_a_tenoch(&mut w);
        let talk = Input { talk: true, ..Default::default() };
        w.update(1.0 / 60.0, talk);
        assert_eq!(w.talk.unwrap().dialogo().id, "te1");
        // las dos líneas y luego la pregunta con dos opciones; abajo marca la segunda
        w.update(1.0 / 60.0, talk);
        assert!(w.with_facts(|f| w.talk.unwrap().choosing(f)));
        w.update(1.0 / 60.0, Input { nav_down: true, ..Default::default() });
        assert_eq!(w.talk.unwrap().cursor, 1);
        w.update(1.0 / 60.0, talk);
        assert_eq!(w.flags.get("tenoch_trato"), Some(&2));
        assert_eq!(w.notice.as_ref().map(|n| n.0.as_str()), Some("Tenoch recordará esto."));
        // sigue en el nodo de la rama elegida y al terminar se marca visto
        assert_eq!(w.talk.unwrap().nodo().id, "mira");
        w.update(1.0 / 60.0, talk);
        assert!(w.talk.is_none() && w.seen_dialogs.contains("te1"));
        // la decisión se guarda con la partida
        let back = World::from_partida(&w.to_partida());
        assert_eq!(back.flags.get("tenoch_trato"), Some(&2));
    }

    #[test]
    fn script_effects_give_items_cacao_and_companions() {
        use super::script::Efecto as E;
        let mut w = World::new();
        let cacao = w.hero.cacao;
        w.apply_effects(&[E::Cacao(5), E::Da("tamal".into(), 1), E::Recluta("aguila".into()), E::Suma("x".into(), 2), E::Suma("x".into(), 1)]);
        assert_eq!(w.hero.cacao, cacao + 5);
        assert!(w.hero.inv.count("tamal") >= 1);
        assert!(w.party.members.iter().any(|m| m.kind == super::super::party::AllyKind::Aguila));
        assert_eq!(w.flags.get("x"), Some(&3));
    }

    #[test]
    fn the_opening_scene_runs_once_moves_the_actors_and_leaves_its_flag() {
        use super::super::scene::Disparador;
        let mut w = World::new();
        let hero0 = w.hero.pos;
        // el despertar corre al llegar al mundo abierto (después del prólogo, 073)
        let entrar = Disparador::EntrarZona(zone::MUNDO.into());
        assert!(w.try_trigger(&entrar));
        // mientras corre, moverse no mueve al héroe
        w.update(1.0 / 60.0, Input { left: true, ..Default::default() });
        assert_eq!(w.hero.pos, hero0);
        // verla completa avanzando cada cuadro
        let mut frames = 0;
        while w.scene.is_some() && frames < 60 * 120 {
            w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
            frames += 1;
        }
        assert!(w.scene.is_none(), "terminó");
        assert_eq!(w.flags.get("despertar_visto"), Some(&1));
        assert!(w.quests.contains_key("fundacion"), "abre la misión de la fundación");
        assert!(w.seen_scenes.contains("inicio"));
        assert!(!w.try_trigger(&entrar), "no se repite");
        // y se guarda
        assert!(World::from_partida(&w.to_partida()).seen_scenes.contains("inicio"));
    }

    #[test]
    fn a_seen_scene_can_be_skipped_with_the_same_result() {
        let watch = {
            let mut w = World::new();
            w.start_scene(super::super::scene::find("inicio").unwrap());
            while w.scene.is_some() {
                w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
            }
            (w.hero.pos, w.hero.facing, w.flags.clone())
        };
        let mut w = World::new();
        w.seen_scenes.insert("inicio".into());
        w.start_scene(super::super::scene::find("inicio").unwrap());
        w.update(1.0 / 60.0, Input { special: true, ..Default::default() });
        assert!(w.scene.is_none(), "X la salta de golpe");
        assert_eq!((w.hero.pos, w.hero.facing, w.flags.clone()), watch);
        // una escena no vista no se salta
        let mut w = World::new();
        w.start_scene(super::super::scene::find("inicio").unwrap());
        w.update(1.0 / 60.0, Input { special: true, ..Default::default() });
        assert!(w.scene.is_some());
    }

    #[test]
    fn a_quest_opens_from_a_dialog_advances_by_itself_and_resolves_by_the_chosen_branch() {
        // la misión de la fundación: la abre la escena de inicio, avanza al hablar con Tenoch por la rama elegida y
        // se cumple al volver con él
        let mut w = World::new();
        w.party = super::super::party::Party::default();
        w.start_scene(super::super::scene::find("inicio").unwrap());
        while w.scene.is_some() {
            w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
        }
        assert_eq!(w.quests["fundacion"].paso, "hablar");
        junto_a_tenoch(&mut w);
        let talk = Input { talk: true, ..Default::default() };
        // te1: las líneas, la primera opción (como dios) y su respuesta
        w.update(1.0 / 60.0, talk);
        for _ in 0..8 {
            if w.talk.is_none() {
                break;
            }
            w.update(1.0 / 60.0, talk);
        }
        assert!(w.talk.is_none());
        w.update(1.0 / 60.0, Input::default());
        let st = &w.quests["fundacion"];
        assert_eq!((st.paso.as_str(), st.rama.as_deref()), ("recorrer", Some("dios")));
        // volver con Tenoch (te2) cumple la misión, con su recompensa
        let xp0 = (w.hero.level.level, w.hero.level.xp);
        w.update(1.0 / 60.0, talk);
        for _ in 0..8 {
            if w.talk.is_none() {
                break;
            }
            w.update(1.0 / 60.0, talk);
        }
        w.update(1.0 / 60.0, Input::default());
        assert!(w.quests["fundacion"].terminada, "{:?}", w.quests["fundacion"]);
        assert_ne!((w.hero.level.level, w.hero.level.xp), xp0, "recompensa de experiencia");
    }

    #[test]
    fn the_world_asks_for_the_sounds_of_what_happens() {
        use super::super::music::Sfx;
        let mut w = World::at("sala5");
        w.hero.boons.vida = 9999;
        w.hero.recompute();
        w.hero.hp = w.hero.max_hp;
        let mut heard = std::collections::BTreeSet::new();
        for f in 0..60 * 30 {
            let i = w.auto_fight(f);
            w.update(1.0 / 60.0, i);
            heard.extend(w.sfx.drain(..));
        }
        for s in [Sfx::Swing, Sfx::Hit, Sfx::Hurt] {
            assert!(heard.contains(&s), "{s:?}: {heard:?}");
        }
        // la escena pide su sonido y el mundo lo traduce
        w.scene_sounds.push("caracol".into());
        w.update(1.0 / 60.0, Input::default());
        assert!(w.sfx.contains(&Sfx::Caracol));
        // un altar
        let mut w = World::at("sala5");
        let altar = w.zone.tiles_of(Cell::Altar)[0];
        w.hero.pos = zone::tile_center(altar.0, altar.1 + 1);
        w.hero.facing = Facing::Arriba;
        w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
        assert!(w.sfx.contains(&Sfx::Altar));
    }

    #[test]
    fn the_play_log_counts_time_by_act_and_place_and_deaths_by_level() {
        let mut w = World::new();
        for _ in 0..60 {
            w.update(1.0 / 60.0, Input::default());
        }
        assert!((w.log.acto[1] - 1.0).abs() < 0.01 && (w.log.superficie - 1.0).abs() < 0.01);
        w.flags.insert("acto".into(), 2);
        w.flags.insert("semilla".into(), 3);
        w.enter_dungeon(2);
        for _ in 0..30 {
            w.update(1.0 / 60.0, Input::default());
        }
        assert!((w.log.acto[2] - 0.5).abs() < 0.01 && w.log.mazmorra > 0.4);
        w.hero.hp = 0;
        w.party = super::super::party::Party::default();
        w.update(1.0 / 60.0, Input::default());
        assert_eq!(w.log.muertes[2], 1);
        assert_eq!(World::from_partida(&w.to_partida()).log, w.log, "se guarda con la partida");
    }

    #[test]
    fn the_island_is_walkable_from_the_start_up_to_tenoch() {
        // desde el inicio se llega a pie al lado de Tenoch (búsqueda por anchura en las casillas del islote)
        let w = World::new();
        let (tx, ty) = w.zone.abierto.as_ref().unwrap().inicio();
        let c = w.hero_center();
        let start = ((c.x / TS) as i32, (c.y / TS) as i32);
        let t = tenoch(&w);
        let goal = (t.0, t.1 + 1);
        let mut seen = std::collections::HashSet::from([start]);
        let mut q = std::collections::VecDeque::from([start]);
        while let Some(t) = q.pop_front() {
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                let n = (t.0 + dx, t.1 + dy);
                if (n.0 - tx).abs() < 14 && (n.1 - ty).abs() < 14 && !seen.contains(&n) && !super::super::motion::Grid::solid(&w.zone, n.0, n.1) {
                    seen.insert(n);
                    q.push_back(n);
                }
            }
        }
        assert!(seen.contains(&goal), "no se llega junto a Tenoch desde el inicio");
        assert!(seen.len() > 20, "el islote tiene espacio para caminar: {}", seen.len());
    }

    #[test]
    fn boons_add_to_attributes_and_are_lost_when_leaving_the_dungeon() {
        let mut w = World::at("sala5");
        assert!(w.zone.dungeon);
        let base = w.hero.attrs();
        w.hero.boons = Attrs { fuerza: 5, vida: 4, ..Default::default() };
        w.hero.recompute();
        assert_eq!(w.hero.fuerza, base.fuerza + 5, "el don se suma a la fuerza");
        assert_eq!(w.hero.max_hp, base.vida + 4);
        // otra sala de la mazmorra: se conservan
        w.enter("bestias", b'A');
        assert_eq!(w.hero.fuerza, base.fuerza + 5);
        // de vuelta a Tamoanchan: se pierden
        w.enter(zone::MUNDO, b'A');
        assert_eq!(w.hero.attrs(), base);
        assert_eq!(w.hero.fuerza, base.fuerza);
    }

    #[test]
    fn defeating_enemies_gives_experience_and_levelling_up_heals() {
        let mut w = World::at("sala5");
        w.hero.hp = 3;
        let need = stats::xp_to_next(1);
        w.gain_xp(need);
        assert_eq!(w.hero.level.level, 2);
        assert_eq!(w.hero.max_hp, stats::attrs_at(2).vida + w.hero.inv.bonus().vida);
        assert_eq!(w.hero.hp, w.hero.max_hp, "subir de nivel cura");
        // matar a un enemigo suma su experiencia
        let xp0 = w.hero.level.xp;
        w.foes[0].hp = 1;
        w.foes[0].receive(5, Vec2::ZERO, 99, true, Vec2::ZERO);
        for _ in 0..60 {
            w.update(1.0 / 60.0, Input::default());
        }
        assert_eq!(w.hero.level.xp, xp0 + w.kills.min(1) * crate::rpg::foe::FoeKind::Esqueleto.stats().xp);
    }

    #[test]
    fn equipment_feeds_the_attributes_and_consumables_heal() {
        let mut w = World::at("prueba");
        let f0 = w.hero.fuerza;
        w.hero.inv.add("xiuhcoatl", 1);
        w.hero.inv.equip("xiuhcoatl");
        w.hero.recompute();
        assert_eq!(w.hero.fuerza, f0 + 3);
        w.hero.hp = 2;
        assert!(w.use_healing());
        assert_eq!(w.hero.hp, 6, "un tamal cura 4");
        assert_eq!(w.hero.inv.count("tamal"), 2);
    }

    #[test]
    fn dying_keeps_level_equipment_and_bag_but_loses_boons_and_half_the_cacao() {
        let mut w = World::at("sala5");
        // el último altar tocado está en la sala de los cinco
        let altar = w.zone.tiles_of(Cell::Altar)[0];
        w.use_altar(altar);
        w.hero.level = Level { level: 3, xp: 5 };
        w.hero.inv.add("xiuhcoatl", 1);
        w.hero.inv.equip("xiuhcoatl");
        w.hero.cacao = 101;
        w.hero.boons = Attrs { fuerza: 5, ..Default::default() };
        w.hero.recompute();
        let bag = w.hero.inv.clone();
        w.enter("bestias", b'A');
        // cae todo el grupo
        w.party.members[0].take(999);
        w.hero.hp = 0;
        for _ in 0..(60.0 * (DEATH_TIME + 0.2)) as usize {
            w.update(1.0 / 60.0, Input::default());
        }
        assert!(w.dead.is_none(), "ya reapareció");
        assert_eq!(w.deaths, 1);
        assert_eq!(w.hero.level, Level { level: 3, xp: 5 }, "conserva nivel y experiencia");
        assert_eq!(w.hero.inv, bag, "conserva equipo e inventario");
        assert_eq!(w.hero.boons, Attrs::default(), "pierde los dones");
        assert_eq!(w.hero.cacao, 51, "pierde la mitad del cacao");
        assert_eq!(w.hero.hp, w.hero.max_hp, "reaparece curado");
        assert_eq!(w.zone.id, "sala5", "en la zona de su último altar");
        assert!((w.hero_center() - vec2(altar.0 as f32 * TS + 8.0, altar.1 as f32 * TS + 8.0)).length() < 24.0, "junto al altar");
        assert!(w.want_save);
    }

    #[test]
    fn the_v3_save_keeps_the_seed_the_explored_map_the_changes_and_the_era() {
        let mut w = World::abierto(31);
        for i in 0..40 {
            w.update(1.0 / 60.0, Input { right: i % 2 == 0, down: i % 3 == 0, ..Default::default() });
        }
        let explorado = w.explorado.clone();
        assert!(explorado.cuantas() > 100, "caminar explora");
        // un cambio del jugador al mundo y el año de la era
        let m = w.zone.abierto.clone().unwrap();
        w.zone.abierto = Some(std::sync::Arc::new(m.con_cambio(600, 600, crate::mundo::Casilla { alt: 33, suelo: crate::mundo::Suelo::Roca })));
        w.anio = 1337;
        let p = w.to_partida();
        assert_eq!((p.version, p.semilla, p.era, p.anio), (super::super::save::VERSION, 31, 1, 1337));
        let back = World::from_partida(&p);
        assert_eq!(back.explorado, explorado);
        assert_eq!(back.anio, 1337);
        let mb = back.zone.abierto.as_ref().unwrap();
        assert_eq!(mb.casilla(600, 600), crate::mundo::Casilla { alt: 33, suelo: crate::mundo::Suelo::Roca });
        assert_eq!(back.to_partida(), p, "ida y vuelta");
    }

    #[test]
    fn the_world_clock_runs_an_hour_per_real_minute_and_the_night_is_darker() {
        let mut w = World::new();
        let (h0, d0) = (w.hora(), w.jdn());
        assert_eq!(h0, reloj().hora_inicial);
        for _ in 0..60 * 60 {
            w.update(1.0 / 60.0, Input::default());
        }
        assert!((w.hora() - (h0 + 1.0)).abs() < 0.01, "un minuto real, una hora: {}", w.hora());
        // un día de juego son 24 minutos reales
        w.minutos += 24.0 * 60.0;
        assert_eq!(w.jdn(), d0 + 1);
        assert!(luz_del_dia(12.0) > 0.99 && luz_del_dia(0.0) < 0.35 && luz_del_dia(6.0) > 0.35 && luz_del_dia(6.0) < 0.99);
        // el reloj se guarda
        assert_eq!(World::from_partida(&w.to_partida()).minutos, w.minutos);
    }

    #[test]
    fn the_new_fire_saves_changes_era_and_runs_its_scene() {
        let mut w = World::new();
        w.want_save = false;
        w.apply_effects(&[super::script::Efecto::FuegoNuevo]);
        assert_eq!(w.era, 2);
        assert!(w.want_save, "guarda");
        assert_eq!(w.scene.as_ref().map(|r| r.escena().id.as_str()), Some("fuego_nuevo"));
        assert_eq!(w.flags.get("fuegos_nuevos"), Some(&1));
        w.apply_effects(&[super::script::Efecto::Anio(1351)]);
        assert_eq!(w.anio, 1351);
        assert!(crate::calendar::fuego_nuevo(1351), "1351 es año 2 Ácatl");
    }

    /// Un canal de agua de `ancho` tiles entre dos orillas, y un muro al final; el héroe en la orilla izquierda.
    fn canal(ancho: usize) -> World {
        let agua = "~".repeat(ancho);
        let fila = format!("#....{agua}.......#");
        let w = fila.len();
        let borde = "#".repeat(w);
        let mapa = format!("---\n{borde}\n{fila}\n{fila}\n{fila}\n{borde}\n");
        let mut w = World::con_zona(zone::parse("canal", &mapa).unwrap());
        w.hero.pos = zone::tile_center(3, 2);
        w.hero.last_safe = w.hero.pos;
        w.hero.facing = Facing::Derecha;
        w
    }

    fn soplar(w: &mut World, i: Input) {
        w.update(1.0 / 60.0, i);
        for _ in 0..90 {
            w.update(1.0 / 60.0, Input::default());
        }
    }

    #[test]
    fn the_glide_crosses_a_narrow_channel_but_not_a_wide_one() {
        let mut w = canal(3);
        let t0 = w.hero.tonalli;
        soplar(&mut w, Input { planeo: true, ..Default::default() });
        assert!(w.hero_center().x > (4 + 3) as f32 * TS, "cruzó el canal de 3: {}", w.hero_center().x / TS);
        assert!(w.hero.tonalli < t0, "el planeo gasta tonalli");
        assert!(w.planeo_cool > 0.0 || w.soplo == Soplo::Nada);
        // uno de 9 no se alcanza: vuelve a la orilla de salida, sin quedar en el agua
        let mut w = canal(9);
        soplar(&mut w, Input { planeo: true, ..Default::default() });
        assert!(w.hero_center().x < 5.0 * TS, "volvió a la orilla: {}", w.hero_center().x / TS);
        assert!(!motion::overlaps_solid(&w.zone, Rect::new(w.hero.pos.x, w.hero.pos.y, FEET.x, FEET.y)));
    }

    #[test]
    fn the_gust_dashes_but_stops_at_the_water() {
        let mut w = canal(3);
        let x0 = w.hero_center().x;
        soplar(&mut w, Input { rafaga: true, ..Default::default() });
        let x1 = w.hero_center().x;
        assert!(x1 > x0 + TS * 0.5, "la ráfaga avanza");
        assert!(x1 < 5.0 * TS, "se detiene en la orilla: {}", x1 / TS);
        // tras el enfriamiento se puede otra vez; sin tonalli, no
        w.hero.tonalli = 0.0;
        let x2 = w.hero_center().x;
        soplar(&mut w, Input { rafaga: true, ..Default::default() });
        assert_eq!(w.hero_center().x, x2, "sin tonalli no sopla");
    }

    #[test]
    fn wind_altars_wake_up_become_destinations_and_are_saved() {
        let mut w = World::new();
        let m = w.zone.abierto.clone().unwrap();
        let altares = m.altares();
        assert!(altares.len() >= 15, "un altar por ciudad, isla, santuario y ancla: {}", altares.len());
        assert!(altares.iter().any(|(_, n)| n == "Tenochtitlan") && altares.iter().any(|(_, n)| n == "Teotihuacan"));
        let (a, b) = (altares[0].0, altares[1].0);
        w.use_altar((a.0 as usize, a.1 as usize));
        w.use_altar((b.0 as usize, b.1 as usize));
        assert_eq!(w.altares.len(), 2);
        assert!(w.viaje.is_none(), "despertar no abre el viaje");
        // orar otra vez en uno despierto abre el viaje; confirmar lleva al otro
        w.hero.pos = World::beside(&w.zone, (b.0 as usize, b.1 as usize)).unwrap();
        w.use_altar((b.0 as usize, b.1 as usize));
        assert_eq!(w.viaje, Some(0));
        w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
        assert!(w.viaje.is_none());
        let c = w.hero_center();
        assert!((c - vec2(a.0 as f32 * TS + 8.0, a.1 as f32 * TS + 8.0)).length() < 3.0 * TS, "junto al altar de destino");
        // se guardan
        assert_eq!(World::from_partida(&w.to_partida()).altares, w.altares);
    }

    #[test]
    fn a_human_without_life_surrenders_and_can_be_captured_but_a_creature_dies() {
        let mut w = World::at("patio");
        let c = w.hero_center();
        let p = c + vec2(14.0, 0.0) - super::super::foe::FoeKind::Esqueleto.size() / 2.0;
        w.foes = vec![super::super::foe::Foe::humano(super::super::foe::FoeKind::Esqueleto, p), super::super::foe::Foe::new(super::super::foe::FoeKind::Esqueleto, p + vec2(0.0, 30.0))];
        for f in &mut w.foes {
            f.hp = 0;
            f.down = Some(0.0);
        }
        for _ in 0..120 {
            w.update(1.0 / 60.0, Input::default());
        }
        assert_eq!(w.foes.len(), 1, "la criatura murió y se fue; el humano sigue ahí");
        assert!(w.foes[0].rendido() && !w.foes[0].alive(), "rendido: no pelea");
        assert_eq!(w.rendido_al_alcance(), Some(0));
        let xp0 = w.hero.level.xp + w.hero.level.level * 1000;
        w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
        assert!(w.foes.is_empty(), "capturado");
        assert_eq!(w.cautivos(), 1);
        assert!(w.hero.level.xp + w.hero.level.level * 1000 > xp0, "da experiencia");
        assert!(w.notice.as_ref().is_some_and(|n| n.0.contains("Tlamanih")), "{:?}", w.notice);
    }

    #[test]
    fn the_mouth_of_the_mictlan_leads_down_and_back_to_the_same_spot() {
        let mut w = World::new();
        let boca = w.zone.extra.iter().find(|(_, c)| **c == Cell::Salida(b'A')).map(|(&p, _)| p).expect("hay una boca del Mictlán");
        assert_eq!(w.zone.exits.get(&b'A'), Some(&("mictlan".to_string(), b'E')));
        assert!(super::super::path::walkable(&w.zone, boca), "la boca se pisa");
        // el héroe junto a la boca entra caminando
        w.place(boca.0 as usize, boca.1 as usize + 1);
        let antes = w.hero.pos;
        let mundo = w.zone.abierto.clone().unwrap();
        for _ in 0..200 {
            w.update(1.0 / 60.0, Input { up: true, ..Default::default() });
            if w.zone.dungeon {
                break;
            }
        }
        assert!(w.zone.dungeon && w.isometrica(), "dentro del Mictlán: {}", w.zone.id);
        assert!(w.mundo_vuelta.is_some());
        // al salir por la entrada de la mazmorra se vuelve al mismo mundo, junto a la boca
        w.enter(zone::MUNDO, b'A');
        assert!(w.zone.abierto.as_ref().is_some_and(|m| std::sync::Arc::ptr_eq(m, &mundo)), "el mismo mundo");
        let d = (w.hero_center() - zone::tile_center(boca.0 as usize, boca.1 as usize)).length();
        assert!(d < 2.0 * TS, "vuelve junto a la boca ({d})");
        assert!((w.hero.pos - antes).length() < 2.0 * TS);
    }

    /// Lleva la conversación hasta las opciones y elige la que contiene `texto` (falla si no está a la vista).
    fn elegir(w: &mut World, texto: &str) {
        for _ in 0..40 {
            let conv = w.talk.expect("hay conversación");
            if w.with_facts(|f| conv.choosing(f)) {
                break;
            }
            w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
        }
        let conv = w.talk.expect("hay conversación");
        let opts: Vec<String> = w.with_facts(|f| conv.options(f).iter().map(|(_, o)| o.texto.clone()).collect());
        let i = opts.iter().position(|t| t.contains(texto)).unwrap_or_else(|| panic!("no está `{texto}` en {opts:?}"));
        while w.talk.expect("hay conversación").cursor != i {
            w.update(1.0 / 60.0, Input { nav_down: true, ..Default::default() });
        }
        w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
    }

    #[test]
    fn the_conch_without_holes_is_won_with_cunning_not_by_force() {
        let mut w = World::prologo(21);
        assert_eq!(w.zone.id, "huesos");
        assert!(w.zone.dungeon && w.isometrica());
        // Mictlantecuhtli no es un enemigo: no se le puede pelear
        assert!(!w.foes.iter().any(|f| f.kind == super::super::foe::FoeKind::Mictlantecuhtli));
        let d = w.zone.tiles_of(Cell::Npc(b'd'))[0];
        w.place(d.0, d.1 + 1);
        // aunque Xólotl venga pegado al héroe, se habla con Mictlantecuhtli
        let x = w.party.members.iter().position(|m| m.kind == super::super::party::AllyKind::Xolotl).expect("Xólotl en el grupo");
        w.party.members[x].pos = w.hero.pos + vec2(6.0, 0.0);
        assert_eq!(w.npc_in_reach(), Some(b'd'));
        w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
        // las abejas no sirven sin los gusanos: la opción ni se ve
        let conv = w.talk.expect("habla Mictlantecuhtli");
        while !w.with_facts(|f| conv.choosing(f)) && w.talk.is_some() {
            w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
            if w.talk.is_some_and(|c| w.with_facts(|f| c.choosing(f))) {
                break;
            }
        }
        let c = w.talk.unwrap();
        assert!(!w.with_facts(|f| c.options(f).iter().any(|(_, o)| o.texto.contains("abejas"))));
        // a golpes o soplando no suena: no hay huesos
        elegir(&mut w, "golpes");
        elegir(&mut w, "tal como está");
        assert!(w.flags.get("huesos").is_none_or(|&v| v == 0), "a golpes no se gana");
        // con astucia: los gusanos lo horadan y las abejas lo hacen sonar
        elegir(&mut w, "gusanos");
        assert!(w.flags.get("huesos").is_none_or(|&v| v == 0));
        elegir(&mut w, "abejas");
        assert_eq!(w.flags.get("huesos"), Some(&1));
    }

    #[test]
    fn the_god_mode_pilot_completes_the_prologue_and_wakes_in_the_basin() {
        use super::super::scene::Disparador;
        let mut w = World::prologo(21);
        w.dios = true;
        assert!(w.try_trigger(&Disparador::Inicio), "una aventura nueva empieza con el prólogo");
        let mut frames = 0u32;
        while frames < 60 * 60 * 8 {
            let m = w.auto_prologo(frames);
            w.mandar(1.0 / 60.0, m);
            frames += 1;
            if w.zone.abierto.is_some() && w.seen_scenes.contains("inicio") && w.scene.is_none() {
                break;
            }
        }
        assert_eq!(w.flags.get("huesos"), Some(&1), "consiguió los huesos ({} cuadros, zona {})", frames, w.zone.id);
        assert_eq!(w.flags.get("prologo"), Some(&1), "terminó el prólogo");
        assert!(w.quests.contains_key("huesos"), "la misión del prólogo se abrió");
        assert!(w.zone.abierto.is_some(), "despierta en el mundo abierto");
        assert!(w.seen_scenes.contains("codornices") && w.seen_scenes.contains("inicio"));
        assert!(w.quests.contains_key("fundacion"), "la era empieza");
        // despierta en la cuenca, frente al templo de tule (el inicio del mundo)
        let inicio = World::abierto(21).hero.pos;
        assert!((w.hero.pos - inicio).length() < 2.0 * TS);
    }

    /// Juega la era con el piloto en modo dios, eligiendo siempre la opción `opcion`; devuelve el mundo y los años.
    fn jugar_era(opcion: usize) -> (World, Vec<i32>, usize) {
        use super::super::scene::Disparador;
        let mut w = World::abierto(21);
        w.dios = true;
        w.piloto_opcion = opcion;
        let obras0 = w.zone.abierto.as_ref().unwrap().obras.dibujos.len();
        assert!(w.try_trigger(&Disparador::EntrarZona(zone::MUNDO.into())), "el despertar abre la era");
        let mut anios = vec![w.anio];
        let mut frames = 0u32;
        while frames < 60 * 60 * 40 && !w.flags.contains_key("fin_tramo") {
            let m = w.auto_era(frames);
            w.mandar(1.0 / 60.0, m);
            if anios.last() != Some(&w.anio) {
                anios.push(w.anio);
            }
            frames += 1;
        }
        let estado: Vec<String> = super::super::quests::journal(&w.quests).iter().filter_map(|e| e.objetivo.clone().map(|o| format!("{}: {o}", e.nombre))).collect();
        assert_eq!(w.flags.get("fin_tramo"), Some(&1), "llega al cierre (opción {opcion}, {frames} cuadros, años {anios:?}, misión {estado:?})");
        (w, anios, obras0)
    }

    #[test]
    fn the_god_mode_pilot_plays_the_founding_era_to_the_new_fire() {
        let (w, anios, obras0) = jugar_era(0);
        // el año avanzó por los hitos de la crónica
        assert_eq!(anios, vec![1325, 1337, 1376, 1426, 1427, 1428, 1455]);
        assert_eq!(w.era, 2, "el Fuego Nuevo abrió la era siguiente");
        // la ciudad creció con obras visibles
        let m = w.zone.abierto.clone().unwrap();
        for b in ["chinampas_tenochtitlan", "templo_de_piedra", "ciudad_crece"] {
            assert!(m.banderas.contains(b), "la obra {b} está en el mundo");
        }
        assert!(m.obras.dibujos.len() > obras0, "hay más obras que al empezar");
        assert!(w.cautivos() >= 3, "capturó en la guerra tepaneca");
    }

    #[test]
    fn each_major_decision_changes_a_companion_a_quest_a_dialog_or_the_city() {
        use super::super::party::AllyKind;
        let (a, _, _) = jugar_era(0);
        let (b, _, _) = jugar_era(1);
        let rama = |w: &World, m: &str| w.quests.get(m).and_then(|s| s.rama.clone());
        let tiene = |w: &World, k: AllyKind| w.party.members.iter().any(|m| m.kind == k);
        let dialogo = |w: &World, actor: &str| {
            let mut w2 = World::con_zona(w.zone.clone());
            w2.flags = w.flags.clone();
            w2.with_facts(|f| script::pick(actor, f)).map(|(i, _)| script::script().dialogos[i].id.clone())
        };
        // 1. el tributo: cumplir con astucia o desafiar (misión distinta; desafiar trae al guerrero águila y otro trato)
        assert_eq!((rama(&a, "tributo").as_deref(), rama(&b, "tributo").as_deref()), (Some("astucia"), Some("desafio")));
        assert!(!tiene(&a, AllyKind::Aguila) && tiene(&b, AllyKind::Aguila), "desafiar suma al guerrero águila");
        // 2. Tlatelolco: hermanos (mercado y chinampas en el islote del norte) o rivales
        assert!(a.zone.abierto.as_ref().unwrap().banderas.contains("tlatelolco_mercado"));
        assert!(!b.zone.abierto.as_ref().unwrap().banderas.contains("tlatelolco_mercado"));
        assert_ne!(dialogo(&a, "tlatelolca"), dialogo(&b, "tlatelolca"), "el tlatelolca habla distinto");
        // 3. Acamapichtli: revelarse o callar (callar trae a Cihuacóatl, la de Culhuacan)
        assert!(!tiene(&a, AllyKind::Cihuacoatl) && tiene(&b, AllyKind::Cihuacoatl));
        assert_ne!(dialogo(&a, "acamapichtli"), dialogo(&b, "acamapichtli"));
        // los dos caminos llegan al cierre (lo comprueba `jugar_era`) y capturan en la guerra
        assert!(b.cautivos() >= a.cautivos() + 2, "desafiar al tepaneca fue pelea: más cautivos");
    }

    #[test]
    fn discovering_something_new_adds_it_to_the_codex_with_a_notice() {
        let mut w = World::abierto(21);
        w.update(1.0 / 60.0, Input::default());
        let ids = |w: &World| w.codice_descubierto().iter().map(|e| e.id.clone()).collect::<Vec<_>>();
        // las iniciales entran sin aviso; el lugar donde se despierta, con aviso
        assert!(ids(&w).contains(&"quetzalcoatl".to_string()));
        assert!(!w.codice_avisos.contains(&"quetzalcoatl".to_string()), "las iniciales no se avisan");
        assert!(w.codice_avisos.contains(&"l_tenochtitlan".to_string()), "{:?}", w.codice_avisos);
        w.codice_avisos.clear();
        // hablar con Tenoch lo agrega, y lo que nombra (Aztlán, Huitzilopochtli) también
        let t = w.zone.extra.iter().find(|(_, c)| **c == Cell::Npc(b't')).map(|(&p, _)| p).unwrap();
        w.place(t.0 as usize, t.1 as usize + 1);
        w.hero.facing = Facing::Arriba;
        for _ in 0..30 {
            w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
        }
        for id in ["tenoch", "aztlan", "huitzilopochtli"] {
            assert!(w.codice_avisos.contains(&id.to_string()), "{id}: {:?}", w.codice_avisos);
        }
        // no se avisa dos veces y se guarda con la partida
        let n = w.codice_avisos.len();
        w.descubrir_codice("tenoch");
        assert_eq!(w.codice_avisos.len(), n);
        let otra = World::from_partida(&w.to_partida());
        assert!(ids(&otra).contains(&"tenoch".to_string()) && ids(&otra).contains(&"aztlan".to_string()));
    }

    /// Juega el tramo completo (prólogo + era) con el piloto; devuelve el mundo, los cuadros y la vida más baja a la
    /// que llegó el héroe (con la zona donde pasó).
    fn jugar_tramo(semilla: u64, dios: bool) -> (World, u32, (i32, String)) {
        use super::super::scene::Disparador;
        let mut w = World::prologo(semilla);
        w.dios = dios;
        assert!(w.try_trigger(&Disparador::Inicio));
        let mut frames = 0u32;
        let mut minima = (w.hero.hp, w.zone.id.clone());
        while frames < 60 * 60 * 60 && !(w.flags.contains_key("fin_tramo") && w.scene.is_none()) {
            let m = w.auto_tramo(frames);
            w.mandar(1.0 / 60.0, m);
            if w.hero.hp < minima.0 {
                minima = (w.hero.hp, format!("{} ({})", w.zone.id, w.progreso_tramo()));
            }
            frames += 1;
        }
        (w, frames, minima)
    }

    /// Medición del tramo para el PO (076): `cargo test medir_tramo -- --ignored --nocapture`.
    #[test]
    #[ignore]
    fn medir_tramo() {
        for dios in [true, false] {
            for semilla in [21, 7, 1325] {
                let (w, frames, minima) = jugar_tramo(semilla, dios);
                let l = &w.log;
                eprintln!(
                    "[tramo] {} semilla={semilla} dios={dios} minutos={:.1} historia={:.1} mazmorra={:.1} superficie={:.1} muertes={} cautivos={} nivel={} vida={}/{} vida_minima={} en {} {}",
                    if w.flags.contains_key("fin_tramo") { "FIN" } else { "TRABA" },
                    frames as f64 / 3600.0,
                    l.historia / 60.0,
                    l.mazmorra / 60.0,
                    l.superficie / 60.0,
                    l.muertes.iter().sum::<u32>(),
                    w.cautivos(),
                    w.hero.level.level,
                    w.hero.hp,
                    w.hero.max_hp,
                    minima.0,
                    minima.1,
                    if w.flags.contains_key("fin_tramo") { String::new() } else { w.progreso_tramo() }
                );
            }
        }
    }

    #[test]
    fn the_pilot_plays_the_whole_slice_with_three_seeds() {
        for semilla in [21, 7, 1325] {
            let (w, frames, _) = jugar_tramo(semilla, true);
            assert!(w.flags.contains_key("fin_tramo"), "semilla {semilla}: se trabó en {} ({frames} cuadros)", w.progreso_tramo());
            assert_eq!((w.era, w.anio), (2, 1455), "semilla {semilla}");
            assert!(w.flags.get("prologo") == Some(&1) && w.flags.get("huesos") == Some(&1));
        }
    }

    /// Cuadros con mandos vacíos hasta que la orden se cumpla (o se acabe el tiempo).
    fn cumplir(w: &mut World, i: super::super::orden::Intencion, tope: u32) -> u32 {
        w.ordenar(i);
        let mut f = 0;
        while w.orden.is_some() && f < tope {
            w.mandar(1.0 / 60.0, Default::default());
            f += 1;
        }
        f
    }

    #[test]
    fn the_go_to_order_walks_the_route_to_the_point() {
        use super::super::orden::Intencion;
        let mut w = World::abierto(21);
        let c = w.hero_center();
        let t = cerca_pisable(&w.zone, ((c.x / TS) as i32 - 6, (c.y / TS) as i32 - 3), None);
        let meta = vec2(t.0 as f32 * TS + 8.0, t.1 as f32 * TS + 8.0);
        let f = cumplir(&mut w, Intencion::IrA(meta), 1200);
        assert!(w.orden.is_none(), "se cumplió ({f} cuadros)");
        assert!((w.hero_center() - meta).length() < 6.0, "llegó: {:?} vs {meta:?}", w.hero_center());
    }

    #[test]
    fn a_click_on_water_walks_to_the_closest_reachable_shore() {
        use super::super::orden::Intencion;
        let mut w = World::abierto(21);
        // un punto en el lago, al este del islote
        let c = w.hero_center();
        let (cx, cy) = ((c.x / TS) as i32, (c.y / TS) as i32);
        let agua = (cx + 8..cx + 30).map(|x| (x, cy)).find(|&(x, y)| matches!(w.zone.at(x, y), Cell::Agua) && matches!(w.zone.at(x + 3, y), Cell::Agua)).expect("hay lago al este");
        let meta = vec2(agua.0 as f32 * TS + 8.0, agua.1 as f32 * TS + 8.0);
        let f = cumplir(&mut w, Intencion::IrA(meta), 1500);
        assert!(w.orden.is_none(), "la orden termina aunque la meta sea agua ({f} cuadros)");
        let h = w.hero_center();
        let yo = ((h.x / TS) as i32, (h.y / TS) as i32);
        assert!(!matches!(w.zone.at(yo.0, yo.1), Cell::Agua), "en tierra");
        assert!((h - meta).length() < (c - meta).length(), "se acercó: {h:?}");
        // quedó en la orilla: ninguna casilla pisable de alrededor está más de una casilla y media más cerca del punto
        let d = |t: (i32, i32)| (((t.0 - agua.0).pow(2) + (t.1 - agua.1).pow(2)) as f32).sqrt();
        let mejor = (yo.0 - 3..=yo.0 + 3).flat_map(|x| (yo.1 - 3..=yo.1 + 3).map(move |y| (x, y))).filter(|&t| super::super::path::walkable(&w.zone, t)).map(d).fold(f32::MAX, f32::min);
        assert!(d(yo) - mejor <= 1.5, "en la orilla: {} contra {mejor}", d(yo));
    }

    #[test]
    fn the_interact_order_walks_up_and_talks() {
        use super::super::orden::{Intencion, Objetivo};
        let mut w = World::abierto(21);
        cumplir(&mut w, Intencion::Interactuar(Objetivo::Habitante(b't')), 1200);
        let conv = w.talk.expect("habla con Tenoch");
        assert_eq!(conv.speaker(), "tenoch");
    }

    #[test]
    fn the_attack_order_follows_one_enemy_by_its_id() {
        use super::super::foe::{Foe, FoeKind};
        use super::super::orden::Intencion;
        let mut w = World::at("patio");
        let c = w.hero_center();
        let lejos = Foe::new(FoeKind::Muneco, c + vec2(60.0, 0.0));
        let cerca = Foe::new(FoeKind::Muneco, c + vec2(-30.0, 0.0));
        let id = lejos.id;
        w.foes = vec![lejos, cerca];
        w.ordenar(Intencion::Atacar(id));
        for _ in 0..240 {
            w.mandar(1.0 / 60.0, Default::default());
        }
        let golpeado = |id: u32| w.foes.iter().find(|f| f.id == id).is_some_and(|f| f.hp < f.max_hp);
        assert!(golpeado(id), "atacó al que se le ordenó");
        assert!(!golpeado(w.foes[1].id), "no al que tenía más cerca");
    }

    #[test]
    fn auto_attack_closes_to_weapon_range_and_hits_at_its_rhythm() {
        use super::super::foe::{Foe, FoeKind};
        use super::super::orden::Intencion;
        let mut w = World::at("patio");
        let c = w.hero_center();
        let mut m = Foe::new(FoeKind::Muneco, c + vec2(90.0, 0.0));
        (m.hp, m.max_hp) = (1000, 1000);
        let id = m.id;
        w.foes = vec![m];
        w.ordenar(Intencion::Atacar(id));
        let ataque = w.hero.inv.ataque();
        let (mut golpes, mut en_alcance, mut hp) = (0, 0u32, w.foes[0].hp);
        for _ in 0..60 * 8 {
            w.mandar(1.0 / 60.0, Default::default());
            let f = &w.foes[0];
            if (f.body() - (w.hero_center() + vec2(0.0, -6.0))).length() <= ataque.alcance + 1.0 {
                en_alcance += 1;
            }
            if f.hp < hp {
                golpes += 1;
            }
            hp = f.hp;
        }
        let segundos = en_alcance as f32 / 60.0;
        assert!(segundos > 5.0, "llegó al alcance y se quedó ({segundos:.1} s)");
        // del primer golpe al final hay unos 7 s: al ritmo del arma
        let esperados = 7.2 * ataque.ritmo;
        assert!((golpes as f32 - esperados).abs() <= 1.5, "{golpes} golpes; el arma da {:.1}/s ({esperados:.1} esperados)", ataque.ritmo);
        // no se pega al enemigo: se queda al alcance del arma
        let dist = (w.foes[0].body() - (w.hero_center() + vec2(0.0, -6.0))).length();
        assert!(dist > ataque.alcance - 8.0, "se detuvo a distancia ({dist:.1})");
    }

    #[test]
    fn auto_attack_stops_when_the_warrior_surrenders_and_a_click_captures_him() {
        use super::super::foe::{Foe, FoeKind};
        use super::super::orden::{Intencion, Objetivo};
        let mut w = World::at("patio");
        w.dios = true;
        let c = w.hero_center();
        let mut g = Foe::humano(FoeKind::Escudo, c + vec2(40.0, 0.0));
        g.hp = 3;
        let id = g.id;
        w.foes = vec![g];
        let f = cumplir(&mut w, Intencion::Atacar(id), 60 * 20);
        assert!(w.orden.is_none() && w.foes[0].rendido(), "se rindió y el ataque paró ({f} cuadros)");
        let antes = w.cautivos();
        cumplir(&mut w, Intencion::Interactuar(Objetivo::Rendido(id)), 600);
        assert_eq!(w.cautivos(), antes + 1, "el clic sobre el rendido lo captura");
    }

    #[test]
    fn the_cast_order_throws_the_wind_toward_the_point() {
        use super::super::orden::{Intencion, Tecla};
        let mut w = World::abierto(21);
        let c = w.hero_center();
        // la ráfaga es la F innata (080: sin sandalias)
        w.mandar(1.0 / 60.0, super::super::orden::Mando::orden(Intencion::Lanzar(Tecla::F, c + vec2(80.0, 0.0))));
        assert!(matches!(w.soplo, Soplo::Rafaga(..)), "la ráfaga sale: {:?}", w.soplo);
        assert_eq!(w.hero.facing, Facing::Derecha, "hacia el punto");
    }

    #[test]
    fn ranks_come_from_data_and_change_the_hero_outfit() {
        assert_eq!(rango(0).nombre, "Telpochtli");
        assert_eq!(rango(1).nombre, "Tlamanih");
        assert_eq!(rango(2).nombre, "Cuextécatl");
        assert_eq!(rango(3).nombre, "Papálotl");
        assert_eq!(rango(5).nombre, "Cuauhtli");
        assert_eq!(rango(9).nombre, "Cuachic");
        // cada atuendo cambia el modelo del héroe
        use crate::iso::model;
        let base = model::build(model::HERO).m;
        let mut vistos = vec![base.clone()];
        for r in rangos().iter().filter(|r| r.atuendo > 0) {
            let m = model::build(model::heroe_con_rango(r.atuendo)).m;
            assert!(!vistos.contains(&m), "el atuendo {} se nota", r.atuendo);
            vistos.push(m);
        }
    }

    #[test]
    fn falling_in_the_open_world_keeps_its_residents() {
        let mut w = World::new();
        let t = *w.zone.extra.keys().next().expect("Tenoch");
        w.enter(zone::MUNDO, b'A');
        assert!(w.zone.extra.contains_key(&t), "reaparecer no pierde a Tenoch");
        assert!(w.zone.abierto.is_some());
    }

    #[test]
    fn a_saved_game_comes_back_the_same() {
        // el mundo abierto (067): vuelve la misma semilla, la casilla del héroe y lo demás
        let mut w = World::abierto(77);
        w.hero.pos += vec2(3.0 * TS, 0.0);
        w.hero.level = Level { level: 4, xp: 12 };
        w.hero.cacao = 77;
        w.hero.inv.add("atole", 2);
        w.flags.insert("prueba".into(), 3);
        w.seen_dialogs.insert("te1".into());
        w.play_time = 99.0;
        w.hero.recompute();
        let p = w.to_partida();
        let back = World::from_partida(&p);
        assert_eq!(back.to_partida(), p, "ida y vuelta");
        assert_eq!(back.hero.level.level, 4);
        assert_eq!(back.zone.id, zone::MUNDO);
        assert_eq!(back.zone.abierto.as_ref().unwrap().semilla, 77);
        assert_eq!(back.hero.pos, w.hero.pos, "en el mismo punto");
    }

    #[test]
    fn the_autopilot_never_ends_inside_a_wall() {
        let mut w = World::at("prueba");
        for f in 0..2000 {
            w.update(1.0 / 60.0, Input::auto(f));
            assert!(!motion::overlaps_solid(&w.zone, Rect::new(w.hero.pos.x, w.hero.pos.y, FEET.x, FEET.y)));
        }
    }
}
