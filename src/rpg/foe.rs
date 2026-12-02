//! Enemigos y muñecos de práctica del modo cenital (tickets 032–034, HU-2 y D4 de
//! `docs/definiciones/rpg-cenital.md`).
//!
//! Cada enemigo es una máquina de estados: **vaga** → **persigue** (con A*, `path.rs`) → **prepara** (marca en el
//! suelo la zona que va a golpear y se ilumina en rojo) → **golpea** → **se recupera**. Nunca hace daño sin haber
//! preparado antes: la telegrafía es honesta. El mundo resuelve los golpes contra el héroe (`combat.rs`).

use macroquad::prelude::*;

use super::motion::{self, Facing, Grid, TS};
use super::path::{self, Tile};
use super::zone::{Cell, Zone};

/// Tipos de enemigo y su letra en el mapa.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FoeKind {
    /// `U` Muñeco de práctica: no ataca, se levanta solo.
    Muneco,
    /// `s` Esqueleto lancero: estocada en línea.
    Esqueleto,
    /// `b` Esqueleto con chimalli: bloquea de frente lo que no sea un golpe fuerte; empujón corto.
    Escudo,
    /// `a` Esqueleto arquero: guarda distancia, apunta (línea en el suelo) y dispara.
    Arquero,
    /// `v` Murciélago: vuela sobre abismos y agua; se lanza en picada en línea recta.
    Murcielago,
    /// `z` Tzitzimitl: flota lejos y hace caer una estrella donde estabas (círculo en el suelo).
    Tzitzimitl,
    // ---- nuevos por bioma (ticket 034)
    /// `p` Perro del Apanohuaya: rápido; salta sobre el punto marcado.
    Perro,
    /// `n` Itztli, rueda de navajas de obsidiana del cerro de navajas: rueda en línea recta; duro de cortar.
    Itztli,
    /// `w` Remolino de Itzehecayan: espíritu de viento que sopla una banda ancha y te empuja lejos.
    Remolino,
    /// `j` Jaguar de Teyollocualoyan: acecha y se abalanza por una línea larga; pega fuerte.
    Jaguar,
    /// `h` Ahuízotl de las aguas negras: nada bajo tierra sin poder ser golpeado, marca dónde va a salir y
    /// muerde; al salir queda expuesto un momento.
    Ahuizotl,
    // ---- guardianes (ticket 043): `R` nivel 1, `S` 2, `V` 4, `W` 5, `Z` 7, `I` 8
    GuardianPerro,
    GuardianCerro,
    GuardianViento,
    GuardianBandera,
    GuardianJaguar,
    GuardianAhuizotl,
    // ---- jefes mayores (ticket 044): `!` nivel 3, `$` 6, `*` 9
    Tezcatlipoca,
    Itzpapalotl,
    Mictlantecuhtli,
}

/// Guardianes y jefes mayores de los niveles (ver `guardian.rs`).
pub const GUARDIAN_KINDS: [FoeKind; 9] = [
    FoeKind::GuardianPerro,
    FoeKind::GuardianCerro,
    FoeKind::GuardianViento,
    FoeKind::GuardianBandera,
    FoeKind::GuardianJaguar,
    FoeKind::GuardianAhuizotl,
    FoeKind::Tezcatlipoca,
    FoeKind::Itzpapalotl,
    FoeKind::Mictlantecuhtli,
];

pub const ENEMY_KINDS: [FoeKind; 10] = [
    FoeKind::Esqueleto,
    FoeKind::Escudo,
    FoeKind::Arquero,
    FoeKind::Murcielago,
    FoeKind::Tzitzimitl,
    FoeKind::Perro,
    FoeKind::Itztli,
    FoeKind::Remolino,
    FoeKind::Jaguar,
    FoeKind::Ahuizotl,
];

/// Enemigos que aparecen en cada nivel del Mictlán (1–9), por bioma (ticket 034):
/// 1 Apanohuaya (río), 2 Tepeme Monamictlan (cerros que chocan), 3 Iztépetl (cerro de navajas), 4 Itzehecayan
/// (viento de navajas), 5 Pancuetlacalaya (banderas), 6 Temiminaloyan (flechas), 7 Teyollocualoyan (jaguares),
/// 8 Apanohualoyan (aguas negras), 9 Chiconahualoyan (el fondo).
pub fn level_enemies(level: u8) -> &'static [FoeKind] {
    use FoeKind::*;
    match level {
        1 => &[Esqueleto, Perro, Murcielago],
        2 => &[Esqueleto, Escudo, Perro],
        3 => &[Itztli, Esqueleto, Arquero],
        4 => &[Remolino, Murcielago, Itztli],
        5 => &[Escudo, Arquero, Esqueleto],
        6 => &[Arquero, Escudo, Remolino],
        7 => &[Jaguar, Esqueleto, Tzitzimitl],
        8 => &[Ahuizotl, Murcielago, Tzitzimitl],
        _ => &[Tzitzimitl, Jaguar, Escudo, Itztli],
    }
}

/// Parámetros de cada tipo.
#[derive(Clone, Copy, Debug)]
pub struct Stats {
    pub hp: i32,
    pub defense: i32,
    pub speed: f32,
    /// Distancia a la que nota al héroe.
    pub aggro: f32,
    /// Distancia a la que empieza a preparar su golpe.
    pub reach: f32,
    pub windup: f32,
    pub strike: f32,
    pub recover: f32,
    pub dmg: i32,
    pub flies: bool,
    /// Distancia que intenta mantener (los que atacan de lejos).
    pub keep: f32,
    /// Experiencia que da al ser derrotado (ticket 036).
    pub xp: u32,
}

impl FoeKind {
    pub fn from_char(c: u8) -> Option<FoeKind> {
        match c {
            b'U' => Some(FoeKind::Muneco),
            b's' => Some(FoeKind::Esqueleto),
            b'b' => Some(FoeKind::Escudo),
            b'a' => Some(FoeKind::Arquero),
            b'v' => Some(FoeKind::Murcielago),
            b'z' => Some(FoeKind::Tzitzimitl),
            b'p' => Some(FoeKind::Perro),
            b'n' => Some(FoeKind::Itztli),
            b'w' => Some(FoeKind::Remolino),
            b'j' => Some(FoeKind::Jaguar),
            b'h' => Some(FoeKind::Ahuizotl),
            b'R' => Some(FoeKind::GuardianPerro),
            b'S' => Some(FoeKind::GuardianCerro),
            b'V' => Some(FoeKind::GuardianViento),
            b'W' => Some(FoeKind::GuardianBandera),
            b'Z' => Some(FoeKind::GuardianJaguar),
            b'I' => Some(FoeKind::GuardianAhuizotl),
            b'!' => Some(FoeKind::Tezcatlipoca),
            b'$' => Some(FoeKind::Itzpapalotl),
            b'*' => Some(FoeKind::Mictlantecuhtli),
            _ => None,
        }
    }

    pub fn stats(self) -> Stats {
        let s = Stats { hp: 18, defense: 0, speed: 38.0, aggro: 130.0, reach: 26.0, windup: 0.5, strike: 0.15, recover: 0.6, dmg: 2, flies: false, keep: 0.0, xp: 8 };
        match self {
            FoeKind::Muneco => Stats { hp: 40, speed: 0.0, aggro: 0.0, xp: 0, ..s },
            FoeKind::Esqueleto => s,
            FoeKind::Escudo => Stats { hp: 26, defense: 1, speed: 28.0, reach: 22.0, windup: 0.6, recover: 0.8, dmg: 3, xp: 12, ..s },
            FoeKind::Arquero => Stats { hp: 14, speed: 34.0, aggro: 170.0, reach: 120.0, windup: 0.7, strike: 0.1, recover: 0.9, keep: 80.0, xp: 10, ..s },
            FoeKind::Murcielago => Stats { hp: 8, speed: 52.0, aggro: 140.0, reach: 70.0, windup: 0.45, strike: 0.42, recover: 0.7, dmg: 1, flies: true, xp: 5, ..s },
            FoeKind::Tzitzimitl => Stats { hp: 22, speed: 24.0, aggro: 170.0, reach: 130.0, windup: 0.9, strike: 0.12, recover: 1.3, dmg: 3, flies: true, keep: 85.0, xp: 16, ..s },
            FoeKind::Perro => Stats { hp: 10, speed: 62.0, aggro: 150.0, reach: 40.0, windup: 0.35, strike: 0.25, recover: 0.5, dmg: 2, xp: 7, ..s },
            FoeKind::Itztli => Stats { hp: 16, defense: 2, speed: 30.0, reach: 80.0, windup: 0.6, strike: 0.45, recover: 0.9, dmg: 2, xp: 12, ..s },
            FoeKind::Remolino => Stats { hp: 12, speed: 30.0, aggro: 150.0, reach: 92.0, windup: 0.7, strike: 0.2, recover: 1.0, dmg: 1, flies: true, keep: 60.0, xp: 10, ..s },
            FoeKind::Jaguar => Stats { hp: 24, speed: 46.0, aggro: 150.0, reach: 64.0, windup: 0.5, strike: 0.3, recover: 0.8, dmg: 3, xp: 18, ..s },
            FoeKind::Ahuizotl => Stats { hp: 18, speed: 34.0, aggro: 150.0, reach: 70.0, windup: 0.75, strike: 0.2, recover: 1.3, dmg: 3, xp: 16, ..s },
            // guardianes: mucha vida, alcance de pelea de jefe; los tiempos se ajustan por ataque y fase
            FoeKind::GuardianPerro => Stats { hp: 150, speed: 48.0, aggro: 400.0, reach: 120.0, windup: 0.6, strike: 0.35, recover: 0.7, dmg: 3, xp: 120, ..s },
            FoeKind::GuardianCerro => Stats { hp: 200, defense: 2, speed: 18.0, aggro: 400.0, reach: 140.0, windup: 0.9, strike: 0.2, recover: 1.0, dmg: 4, xp: 150, ..s },
            FoeKind::GuardianViento => Stats { hp: 170, speed: 26.0, aggro: 400.0, reach: 150.0, windup: 0.8, strike: 0.2, recover: 0.9, dmg: 3, flies: true, keep: 70.0, xp: 170, ..s },
            FoeKind::GuardianBandera => Stats { hp: 200, defense: 2, speed: 30.0, aggro: 400.0, reach: 130.0, windup: 0.7, strike: 0.45, recover: 0.9, dmg: 4, xp: 190, ..s },
            FoeKind::GuardianJaguar => Stats { hp: 230, speed: 50.0, aggro: 400.0, reach: 110.0, windup: 0.55, strike: 0.32, recover: 0.6, dmg: 4, xp: 240, ..s },
            FoeKind::GuardianAhuizotl => Stats { hp: 190, speed: 40.0, aggro: 400.0, reach: 150.0, windup: 0.9, strike: 0.25, recover: 1.4, dmg: 4, xp: 260, ..s },
            FoeKind::Tezcatlipoca => Stats { hp: 320, defense: 2, speed: 36.0, aggro: 400.0, reach: 150.0, windup: 0.85, strike: 0.3, recover: 0.8, dmg: 4, xp: 400, ..s },
            FoeKind::Itzpapalotl => Stats { hp: 380, defense: 2, speed: 40.0, aggro: 400.0, reach: 160.0, windup: 0.9, strike: 0.45, recover: 0.8, dmg: 5, flies: true, keep: 60.0, xp: 600 },
            FoeKind::Mictlantecuhtli => Stats { hp: 480, defense: 3, speed: 24.0, aggro: 400.0, reach: 160.0, windup: 0.95, strike: 0.3, recover: 0.9, dmg: 5, xp: 900, ..s },
        }
    }

    pub fn max_hp(self) -> i32 {
        self.stats().hp
    }

    pub fn defense(self) -> i32 {
        self.stats().defense
    }

    /// Caja de colisión (pies): los guardianes son más anchos.
    pub fn size(self) -> Vec2 {
        if self.is_guardian() {
            vec2(16.0, 10.0)
        } else {
            vec2(10.0, 6.0)
        }
    }

    pub fn is_guardian(self) -> bool {
        GUARDIAN_KINDS.contains(&self)
    }

    /// Arte que usa y a qué escala se dibuja (los guardianes reutilizan el de su especie, más grande).
    pub fn art(self) -> (FoeKind, f32) {
        match self {
            FoeKind::GuardianPerro => (FoeKind::Perro, 1.7),
            FoeKind::GuardianCerro => (FoeKind::GuardianCerro, 1.0),
            FoeKind::GuardianViento => (FoeKind::Remolino, 2.0),
            FoeKind::GuardianBandera => (FoeKind::Escudo, 1.7),
            FoeKind::GuardianJaguar => (FoeKind::Jaguar, 1.6),
            FoeKind::GuardianAhuizotl => (FoeKind::Ahuizotl, 1.7),
            // los jefes mayores tienen su arte del juego anterior (lienzos grandes): se dibujan reducidos
            FoeKind::Tezcatlipoca => (FoeKind::Tezcatlipoca, 0.78),
            FoeKind::Itzpapalotl => (FoeKind::Itzpapalotl, 0.66),
            FoeKind::Mictlantecuhtli => (FoeKind::Mictlantecuhtli, 0.8),
            k => (k, 1.0),
        }
    }

    /// Altura a la que flota (los voladores se dibujan más arriba que su sombra).
    pub fn hover(self) -> f32 {
        match self {
            FoeKind::Murcielago => 14.0,
            FoeKind::Tzitzimitl => 10.0,
            FoeKind::Remolino => 8.0,
            FoeKind::GuardianViento => 14.0,
            FoeKind::Itzpapalotl => 12.0,
            _ => 0.0,
        }
    }
}

/// Zona del suelo que un enemigo va a golpear (se dibuja mientras prepara).
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Telegraph {
    Circulo { c: Vec2, r: f32 },
    /// Banda de `a` a `b` con medio ancho `w`.
    Linea { a: Vec2, b: Vec2, w: f32 },
    /// Onda de choque: anillo de `r_in` a `r` alrededor de `c` (ticket 043).
    Anillo { c: Vec2, r_in: f32, r: f32 },
    /// Navajas en cruz (4 líneas) o en estrella (8) desde `c`.
    Cruz { c: Vec2, len: f32, w: f32, diag: bool },
    /// Varios círculos (rocas que caen, lugares donde emerge): los primeros `n` de `c`.
    Rocas { c: [Vec2; 4], n: u8, r: f32 },
}

impl Telegraph {
    pub fn contains(&self, p: Vec2) -> bool {
        match *self {
            Telegraph::Circulo { c, r } => (p - c).length() <= r,
            Telegraph::Linea { a, b, w } => {
                let ab = b - a;
                let t = ((p - a).dot(ab) / ab.length_squared().max(1e-4)).clamp(0.0, 1.0);
                (p - (a + ab * t)).length() <= w
            }
            Telegraph::Anillo { c, r_in, r } => {
                let d = (p - c).length();
                d >= r_in && d <= r
            }
            Telegraph::Cruz { c, len, w, diag } => cross_dirs(diag).iter().any(|d| Telegraph::Linea { a: c, b: c + *d * len, w }.contains(p)),
            Telegraph::Rocas { c, n, r } => c.iter().take(n as usize).any(|q| (p - *q).length() <= r),
        }
    }
}

/// Direcciones de las navajas en cruz (o en estrella).
pub fn cross_dirs(diag: bool) -> Vec<Vec2> {
    let n = if diag { 8 } else { 4 };
    (0..n).map(|k| {
        let a = k as f32 * std::f32::consts::TAU / n as f32;
        vec2(a.cos(), a.sin())
    }).collect()
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Vaga { t: f32 },
    Persigue,
    Prepara { t: f32, zone: Telegraph },
    Golpea { t: f32, zone: Telegraph },
    Recupera { t: f32 },
    Aturdido { t: f32 },
}

/// Lo que un enemigo le pide al mundo en este cuadro.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Event {
    /// Golpe en una zona: si el héroe está dentro, recibe `dmg` y sale empujado `push` unidades.
    Golpe { zone: Telegraph, dmg: i32, push: f32 },
    /// Proyectil (flecha).
    Disparo { pos: Vec2, vel: Vec2, dmg: i32 },
    /// Un guardián invoca enemigos a su alrededor.
    Invoca { kind: FoeKind, n: u8, at: Vec2 },
}

/// Resultado de que el héroe golpee a un enemigo.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Received {
    Dano,
    Bloqueo,
    /// Golpe fuerte contra el escudo: lo deja aturdido.
    Rompe,
}

/// Fricción del empuje (fracción que queda por segundo).
const KNOCK_DRAG: f32 = 0.0008;
/// Cada cuánto recalcula su ruta.
const REPATH: f32 = 0.35;
/// Duración de la animación de muerte.
pub const DEATH_TIME: f32 = 0.6;

#[derive(Clone, Debug)]
pub struct Foe {
    /// Identidad estable (077): las órdenes apuntan a un enemigo por su id, no por su índice en la lista.
    pub id: u32,
    pub kind: FoeKind,
    /// Guerrero humano (071): se rinde en vez de morir.
    pub humano: bool,
    /// Esquina superior izquierda de la caja de pies.
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: i32,
    pub flash: f32,
    /// Golpe del héroe que ya lo alcanzó (cada golpe daña una sola vez).
    pub last_swing: u32,
    /// Segundos desde el último golpe recibido.
    pub since_hit: f32,
    /// Derribado: segundos que lleva caído (el muñeco se levanta; los demás mueren).
    pub down: Option<f32>,
    pub t: f32,
    pub state: State,
    pub facing: Facing,
    path: Vec<Tile>,
    repath: f32,
    /// El golpe actual ya alcanzó al héroe (la picada del murciélago daña una sola vez).
    pub hit_done: bool,
    /// Distancia recorrida al caminar (para la animación).
    pub walk: f32,
    /// Bajo tierra (el Ahuízotl): no se le puede golpear ni se dibuja, solo sus ondas.
    pub hidden: bool,
    /// Vida máxima (la de su tipo, o más si es élite).
    pub max_hp: i32,
    /// Élite: el guardián provisional de las mazmorras (ticket 040): ×4 de vida, +1 de daño, más grande.
    pub elite: bool,
    /// Dones (ticket 042): segundos que le quedan quemándose y mojado, y daño de la quemadura por tic.
    pub burn: f32,
    pub burn_dmg: i32,
    burn_tick: f32,
    pub wet: f32,
    /// Su caída ya se contó para los efectos de los dones.
    pub reported: bool,
    /// Guardián: su patrón y fase (ticket 043).
    pub boss: Option<super::guardian::Boss>,
    /// Maldición de Mictecacíhuatl (ticket 047): segundos que le quedan y % de daño extra que recibe.
    pub curse: f32,
    pub curse_pct: i32,
}

/// La cuadrícula vista por un volador: solo los muros y objetos altos lo detienen.
pub struct Air<'a>(pub &'a Zone);

impl Grid for Air<'_> {
    fn solid(&self, tx: i32, ty: i32) -> bool {
        self.0.solid(tx, ty) && self.0.at(tx, ty) != Cell::Agua
    }
    fn pit(&self, _: i32, _: i32) -> bool {
        false
    }
}

fn tile_of(p: Vec2) -> Tile {
    ((p.x / TS).floor() as i32, (p.y / TS).floor() as i32)
}

impl Foe {
    pub fn new(kind: FoeKind, pos: Vec2) -> Foe {
        static SIGUIENTE: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(1);
        Foe {
            id: SIGUIENTE.fetch_add(1, std::sync::atomic::Ordering::Relaxed),
            kind,
            pos,
            vel: Vec2::ZERO,
            hp: kind.max_hp(),
            flash: 0.0,
            last_swing: 0,
            since_hit: 99.0,
            down: None,
            t: 0.0,
            state: State::Vaga { t: 0.0 },
            facing: Facing::Abajo,
            path: Vec::new(),
            repath: 0.0,
            hit_done: false,
            walk: 0.0,
            hidden: matches!(kind, FoeKind::Ahuizotl | FoeKind::GuardianAhuizotl),
            max_hp: kind.max_hp(),
            elite: false,
            burn: 0.0,
            burn_dmg: 0,
            burn_tick: 0.0,
            wet: 0.0,
            reported: false,
            curse: 0.0,
            curse_pct: 0,
            boss: kind.is_guardian().then(super::guardian::Boss::default),
            humano: false,
        }
    }

    /// Un guerrero humano (071): al perder la vida no muere, queda rendido de rodillas para capturarlo.
    pub fn humano(kind: FoeKind, pos: Vec2) -> Foe {
        Foe { humano: true, ..Foe::new(kind, pos) }
    }

    /// Rendido: un humano sin vida, esperando ser capturado (no ataca ni se le golpea).
    pub fn rendido(&self) -> bool {
        self.humano && self.down.is_some()
    }

    /// Versión de repaso de un guardián (la mazmorra ya estaba superada): 70% de vida.
    pub fn make_review(&mut self) {
        if let Some(b) = self.boss.as_mut() {
            b.review = true;
            self.max_hp = super::guardian::review_hp(self.kind.max_hp());
            self.hp = self.max_hp;
        }
    }

    /// Lo vuelve élite (guardián).
    pub fn make_elite(&mut self) {
        self.elite = true;
        self.max_hp = self.kind.max_hp() * 4;
        self.hp = self.max_hp;
    }

    pub fn center(&self) -> Vec2 {
        self.pos + self.kind.size() / 2.0
    }

    /// Centro del cuerpo (más arriba que los pies): donde salen los números y se mide el alcance.
    pub fn body(&self) -> Vec2 {
        self.center() + vec2(0.0, -8.0 - self.kind.hover())
    }

    pub fn alive(&self) -> bool {
        self.down.is_none() && self.hp > 0
    }

    /// Murió y ya terminó su animación: se puede quitar. Un humano rendido no se va: se captura (071).
    pub fn gone(&self) -> bool {
        self.kind != FoeKind::Muneco && !self.humano && self.down.is_some_and(|d| d >= DEATH_TIME)
    }

    /// ¿Se le puede golpear? (vivo y fuera de la tierra).
    pub fn hittable(&self) -> bool {
        self.alive() && !self.hidden
    }

    pub fn winding_up(&self) -> bool {
        matches!(self.state, State::Prepara { .. })
    }

    /// Recibe un golpe ya calculado. `heavy`: tercer golpe, giro o especial. `from`: centro del héroe.
    /// Daño tras la maldición (si la tiene).
    pub fn cursed(&self, dmg: i32) -> i32 {
        if self.curse > 0.0 {
            dmg + (dmg * self.curse_pct + 99) / 100
        } else {
            dmg
        }
    }

    /// Maldice: recibe `pct` % más de daño durante `secs`.
    pub fn curse_for(&mut self, pct: i32, secs: f32) {
        if self.alive() {
            self.curse = self.curse.max(secs);
            self.curse_pct = pct;
        }
    }

    pub fn receive(&mut self, dmg: i32, push: Vec2, swing: u32, heavy: bool, from: Vec2) -> Received {
        self.last_swing = swing;
        let dmg = self.cursed(dmg);
        if self.hidden {
            return Received::Bloqueo;
        }
        if matches!(self.kind, FoeKind::Escudo | FoeKind::GuardianBandera) && !matches!(self.state, State::Aturdido { .. }) {
            let toward = (from - self.center()).normalize_or_zero();
            let front = toward.dot(super::fight::facing_vec(self.facing)) > 0.3;
            if front && !heavy {
                self.vel = push * 0.3;
                self.flash = 0.05;
                return Received::Bloqueo;
            }
            if front && heavy {
                self.state = State::Aturdido { t: 0.0 };
                self.vel = push;
                self.flash = 0.12;
                self.hp -= dmg / 2;
                self.check_death();
                return Received::Rompe;
            }
        }
        self.hp -= dmg;
        self.vel = push;
        self.flash = 0.12;
        self.since_hit = 0.0;
        self.check_death();
        Received::Dano
    }

    /// Compatibilidad con el muñeco del ticket 032.
    #[cfg(test)]
    pub fn take(&mut self, dmg: i32, push: Vec2, swing: u32) {
        self.receive(dmg, push, swing, false, self.center() + push);
    }

    fn check_death(&mut self) {
        if self.hp <= 0 && self.down.is_none() {
            self.down = Some(0.0);
        }
    }

    /// ¿Está aturdido? (el Códice de la Luna dobla el daño).
    pub fn stunned(&self) -> bool {
        matches!(self.state, State::Aturdido { .. })
    }

    /// Daño directo de un efecto (rayo, quemadura, explosión): sin empuje ni bloqueo de escudo.
    pub fn hurt_by_effect(&mut self, dmg: i32) {
        if !self.alive() || self.hidden {
            return;
        }
        self.hp -= self.cursed(dmg);
        self.flash = self.flash.max(0.06);
        self.check_death();
    }

    /// Empieza a quemarse (o renueva la quemadura).
    pub fn ignite(&mut self, secs: f32, dmg: i32) {
        self.burn = self.burn.max(secs);
        self.burn_dmg = self.burn_dmg.max(dmg.max(1));
    }

    /// Aturdido (contraataque tras una esquiva perfecta).
    pub fn stun(&mut self, secs: f32) {
        if self.alive() && self.kind != FoeKind::Muneco {
            self.state = State::Aturdido { t: -secs + 1.0 };
        }
    }

    /// Avance de un cuadro. `hero`: centro de los pies del héroe. Devuelve lo que pide al mundo.
    pub fn update(&mut self, z: &Zone, hero: Vec2, dt: f32) -> Option<Event> {
        self.t += dt;
        self.curse = (self.curse - dt).max(0.0);
        self.flash = (self.flash - dt).max(0.0);
        self.since_hit += dt;
        let mut st = self.kind.stats();
        if self.elite {
            st.dmg += 1;
        }
        let size = self.kind.size();
        // empuje
        if self.vel.length_squared() > 1.0 {
            self.pos = if st.flies { motion::move_and_slide(&Air(z), self.pos, size, self.vel * dt).0 } else { motion::move_and_slide(z, self.pos, size, self.vel * dt).0 };
            self.vel *= KNOCK_DRAG.powf(dt);
        } else {
            self.vel = Vec2::ZERO;
        }
        // quemadura: 1 tic cada 0.5 s; mojado se seca
        self.wet = (self.wet - dt).max(0.0);
        if self.burn > 0.0 && self.alive() {
            self.burn -= dt;
            self.burn_tick += dt;
            if self.burn_tick >= 0.5 {
                self.burn_tick = 0.0;
                let d = self.burn_dmg;
                self.hurt_by_effect(d);
            }
        }
        if let Some(d) = self.down.as_mut() {
            *d += dt;
            if self.kind == FoeKind::Muneco && *d > 1.5 {
                self.down = None;
                self.hp = self.max_hp;
            }
            return None;
        }
        if self.kind == FoeKind::Muneco {
            if self.since_hit > 3.0 {
                self.hp = self.max_hp;
            }
            return None;
        }
        if self.boss.is_some() {
            return self.update_guardian(z, hero, dt, st);
        }
        let c = self.center();
        let to_hero = hero - c;
        let dist = to_hero.length();
        let dir = to_hero.normalize_or_zero();
        let mut event = None;
        self.state = match self.state {
            State::Vaga { t } => {
                if dist < st.aggro {
                    State::Persigue
                } else {
                    // pasea despacio en una dirección que cambia
                    let a = (self.t * 0.7 + self.pos.x * 0.01).sin() * 3.0;
                    let wander = vec2(a.cos(), a.sin()) * st.speed * 0.25 * ((t * 0.5).sin() > 0.3) as i32 as f32;
                    self.step_move(z, wander, dt);
                    State::Vaga { t: t + dt }
                }
            }
            State::Persigue => {
                self.facing = Facing::from_dir(snap4(dir), self.facing);
                if dist > st.aggro * 1.6 {
                    State::Vaga { t: 0.0 }
                } else if dist <= st.reach && (st.keep == 0.0 || dist >= st.keep * 0.6) && self.sees(z, hero) {
                    State::Prepara { t: 0.0, zone: self.aim(hero, dir) }
                } else {
                    let v = if st.keep > 0.0 && dist < st.keep {
                        // retrocede para guardar distancia
                        -dir * st.speed
                    } else {
                        self.chase(z, hero, dt) * st.speed
                    };
                    self.step_move(z, v, dt);
                    State::Persigue
                }
            }
            State::Prepara { t, zone } => {
                if t + dt >= st.windup {
                    self.hit_done = false;
                    State::Golpea { t: 0.0, zone }
                } else {
                    State::Prepara { t: t + dt, zone }
                }
            }
            State::Golpea { t, zone } => {
                let push = if self.kind == FoeKind::Remolino { 70.0 } else { 0.0 };
                if t == 0.0 {
                    if self.kind == FoeKind::Ahuizotl {
                        // emerge en el centro del círculo marcado
                        if let Telegraph::Circulo { c, .. } = zone {
                            self.pos = c - size / 2.0;
                        }
                        self.hidden = false;
                    }
                    event = Some(match self.kind {
                        FoeKind::Arquero => {
                            let (a, b) = match zone {
                                Telegraph::Linea { a, b, .. } => (a, b),
                                _ => (self.center(), hero),
                            };
                            Event::Disparo { pos: a, vel: (b - a).normalize_or_zero() * 170.0, dmg: st.dmg }
                        }
                        k if dash_speed(k).is_some() && k != FoeKind::Perro => Event::Golpe { zone: Telegraph::Circulo { c: self.center(), r: 9.0 }, dmg: st.dmg, push },
                        _ => Event::Golpe { zone, dmg: st.dmg, push },
                    });
                }
                if let Some(speed) = dash_speed(self.kind) {
                    // embestida o salto a lo largo de lo marcado
                    let target = match zone {
                        Telegraph::Linea { a, b, .. } => (b - a).normalize_or_zero() * speed,
                        Telegraph::Circulo { c: cc, .. } => (cc - self.center()).normalize_or_zero() * speed.min((cc - self.center()).length() / dt.max(1e-4)),
                        _ => Vec2::ZERO,
                    };
                    let before = self.pos;
                    self.pos = if st.flies { motion::move_and_slide(&Air(z), self.pos, size, target * dt).0 } else { motion::move_and_slide(z, self.pos, size, target * dt).0 };
                    if !st.flies && motion::over_pit(z, self.pos, size) {
                        self.pos = before;
                    }
                    if self.kind != FoeKind::Perro && !self.hit_done && t > 0.0 {
                        event = Some(Event::Golpe { zone: Telegraph::Circulo { c: self.center(), r: 9.0 }, dmg: st.dmg, push });
                    }
                }
                if t + dt >= st.strike {
                    State::Recupera { t: 0.0 }
                } else {
                    State::Golpea { t: t + dt, zone }
                }
            }
            State::Recupera { t } => {
                if t + dt >= st.recover {
                    // el Ahuízotl vuelve a sumergirse
                    if self.kind == FoeKind::Ahuizotl {
                        self.hidden = true;
                    }
                    State::Persigue
                } else {
                    State::Recupera { t: t + dt }
                }
            }
            State::Aturdido { t } => {
                if t + dt >= 1.0 {
                    State::Persigue
                } else {
                    State::Aturdido { t: t + dt }
                }
            }
        };
        event
    }

    /// Un cuadro de un guardián: elige el siguiente ataque de su patrón, lo telegrafía y lo ejecuta (ticket 043).
    fn update_guardian(&mut self, z: &Zone, hero: Vec2, dt: f32, st: Stats) -> Option<Event> {
        use super::guardian::{self, Attack};
        let size = self.kind.size();
        let c = self.center();
        let to_hero = hero - c;
        let dist = to_hero.length();
        let mut boss = self.boss.unwrap();
        boss.check_phase(self.kind, self.hp, self.max_hp);
        let wm = guardian::windup_mult(boss.phase());
        let mut event = None;
        self.state = match self.state {
            State::Vaga { .. } | State::Persigue => {
                self.facing = Facing::from_dir(snap4(to_hero.normalize_or_zero()), self.facing);
                if dist <= st.reach && self.sees(z, hero) {
                    let a = boss.next(self.kind);
                    // al emerger (Ahuízotl) o reaparecer en su espejo (Tezcatlipoca) se esconde mientras marca
                    if matches!(a, Attack::Emergen(_)) {
                        self.hidden = true;
                    }
                    let seed = (self.t * 1000.0) as u32 ^ self.hp as u32;
                    State::Prepara { t: 0.0, zone: guardian::telegraph(a, c, hero, seed) }
                } else {
                    let v = if st.keep > 0.0 && dist < st.keep { -to_hero.normalize_or_zero() * st.speed } else { self.chase(z, hero, dt) * st.speed };
                    self.step_move(z, v, dt);
                    State::Persigue
                }
            }
            State::Prepara { t, zone } => {
                if t + dt >= st.windup * wm {
                    self.hit_done = false;
                    State::Golpea { t: 0.0, zone }
                } else {
                    State::Prepara { t: t + dt, zone }
                }
            }
            State::Golpea { t, zone } => {
                let a = boss.current.unwrap_or(Attack::Zarpazo);
                if t == 0.0 {
                    match a {
                        Attack::Invoca(kind, n) => event = Some(Event::Invoca { kind, n, at: c }),
                        Attack::Emergen(_) => {
                            // sale de la tierra en el primer círculo y todos los círculos dañan
                            if let Telegraph::Rocas { c: cs, .. } = zone {
                                self.pos = cs[0] - size / 2.0;
                            }
                            self.hidden = false;
                            event = Some(Event::Golpe { zone, dmg: st.dmg, push: 0.0 });
                        }
                        Attack::Embestida(_) | Attack::Salto => {}
                        _ => event = Some(Event::Golpe { zone, dmg: st.dmg, push: if matches!(a, Attack::Rafaga | Attack::Anillo(_)) { 60.0 } else { 0.0 } }),
                    }
                }
                // embestida y salto: se mueve por lo marcado y daña al tocar
                if matches!(a, Attack::Embestida(_) | Attack::Salto) {
                    let target = match zone {
                        Telegraph::Linea { a, b, .. } => (b - a).normalize_or_zero() * 240.0,
                        Telegraph::Circulo { c: cc, .. } => (cc - self.center()) / (st.strike - t).max(dt),
                        _ => Vec2::ZERO,
                    };
                    let before = self.pos;
                    self.pos = if st.flies { motion::move_and_slide(&Air(z), self.pos, size, target * dt).0 } else { motion::move_and_slide(z, self.pos, size, target * dt).0 };
                    if !st.flies && motion::over_pit(z, self.pos, size) {
                        self.pos = before;
                    }
                    if !self.hit_done {
                        event = Some(Event::Golpe { zone: Telegraph::Circulo { c: self.center(), r: 13.0 }, dmg: st.dmg, push: 40.0 });
                    }
                }
                if t + dt >= st.strike {
                    State::Recupera { t: 0.0 }
                } else {
                    State::Golpea { t: t + dt, zone }
                }
            }
            State::Recupera { t } => {
                if t + dt >= st.recover * wm {
                    if self.kind == FoeKind::GuardianAhuizotl {
                        self.hidden = true;
                    }
                    State::Persigue
                } else {
                    State::Recupera { t: t + dt }
                }
            }
            State::Aturdido { t } => {
                if t + dt >= 1.0 {
                    State::Persigue
                } else {
                    State::Aturdido { t: t + dt }
                }
            }
        };
        self.boss = Some(boss);
        event
    }

    /// Zona que va a golpear, fijada al empezar a preparar (no persigue al héroe mientras se marca).
    fn aim(&self, hero: Vec2, dir: Vec2) -> Telegraph {
        let c = self.center();
        match self.kind {
            FoeKind::Esqueleto => Telegraph::Linea { a: c, b: c + dir * 32.0, w: 6.0 },
            FoeKind::Escudo => Telegraph::Circulo { c: c + dir * 13.0, r: 12.0 },
            FoeKind::Arquero => Telegraph::Linea { a: c, b: c + dir * 170.0, w: 3.0 },
            FoeKind::Murcielago => Telegraph::Linea { a: c, b: c + dir * 84.0, w: 9.0 },
            FoeKind::Tzitzimitl => Telegraph::Circulo { c: hero, r: 20.0 },
            FoeKind::Perro => Telegraph::Circulo { c: c + dir * (hero - c).length().min(36.0), r: 11.0 },
            FoeKind::Itztli => Telegraph::Linea { a: c, b: c + dir * 96.0, w: 8.0 },
            FoeKind::Remolino => Telegraph::Linea { a: c, b: c + dir * 100.0, w: 15.0 },
            FoeKind::Jaguar => Telegraph::Linea { a: c, b: c + dir * 76.0, w: 9.0 },
            FoeKind::Ahuizotl => Telegraph::Circulo { c: hero, r: 14.0 },
            _ => Telegraph::Circulo { c, r: 0.0 },
        }
    }

    /// ¿Hay línea de vista hasta el héroe? (los muros tapan; los arqueros no disparan a través de ellos).
    fn sees(&self, z: &Zone, hero: Vec2) -> bool {
        let c = self.center();
        let n = ((hero - c).length() / 6.0).ceil().max(1.0) as i32;
        (1..n).all(|k| {
            let p = c.lerp(hero, k as f32 / n as f32);
            let t = tile_of(p);
            let s = if self.kind.stats().flies { Air(z).solid(t.0, t.1) } else { z.solid(t.0, t.1) && z.at(t.0, t.1) != Cell::Agua };
            !s
        })
    }

    /// Dirección para acercarse al héroe: recto si lo ve, si no por la ruta de A*.
    fn chase(&mut self, z: &Zone, hero: Vec2, dt: f32) -> Vec2 {
        let c = self.center();
        if self.sees(z, hero) {
            self.path.clear();
            return (hero - c).normalize_or_zero();
        }
        self.repath -= dt;
        if self.repath <= 0.0 || self.path.is_empty() {
            self.repath = REPATH;
            let flies = self.kind.stats().flies;
            let pass = |t: Tile| if flies { !Air(z).solid(t.0, t.1) } else { path::walkable(z, t) };
            self.path = path::astar(&pass, tile_of(c), tile_of(hero), 600).unwrap_or_default();
        }
        while let Some(&t) = self.path.first() {
            let target = vec2(t.0 as f32 * TS + 8.0, t.1 as f32 * TS + 8.0);
            if (target - c).length() < 4.0 {
                self.path.remove(0);
            } else {
                return (target - c).normalize_or_zero();
            }
        }
        Vec2::ZERO
    }

    fn step_move(&mut self, z: &Zone, v: Vec2, dt: f32) {
        if v == Vec2::ZERO {
            return;
        }
        let before = self.pos;
        let size = self.kind.size();
        self.pos = if self.kind.stats().flies { motion::move_and_slide(&Air(z), self.pos, size, v * dt).0 } else { motion::move_and_slide(z, self.pos, size, v * dt).0 };
        // los que caminan nunca se meten a un abismo
        if !self.kind.stats().flies && motion::over_pit(z, self.pos, size) {
            self.pos = before;
        }
        self.walk += (self.pos - before).length();
        self.facing = Facing::from_dir(snap4(v.normalize_or_zero()), self.facing);
    }
}

/// Velocidad de embestida de los que se lanzan durante el golpe.
fn dash_speed(k: FoeKind) -> Option<f32> {
    match k {
        FoeKind::Murcielago => Some(200.0),
        FoeKind::Itztli => Some(220.0),
        FoeKind::Jaguar => Some(250.0),
        FoeKind::Perro => Some(150.0),
        _ => None,
    }
}

/// Dirección del eje dominante (para elegir la vista del sprite).
fn snap4(d: Vec2) -> Vec2 {
    if d.x.abs() > d.y.abs() {
        vec2(d.x.signum(), 0.0)
    } else if d.y != 0.0 {
        vec2(0.0, d.y.signum())
    } else {
        Vec2::ZERO
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpg::zone;

    fn open_zone() -> Zone {
        zone::parse("t", "---\n####################\n#..................#\n#..................#\n#..................#\n#..................#\n#..................#\n#..................#\n####################\n").unwrap()
    }

    #[test]
    fn the_dummy_slides_when_hit_falls_and_gets_back_up() {
        let z = open_zone();
        let mut f = Foe::new(FoeKind::Muneco, vec2(100.0, 50.0));
        f.take(10, vec2(150.0, 0.0), 1);
        assert_eq!(f.hp, 30);
        for _ in 0..30 {
            f.update(&z, vec2(0.0, 0.0), 1.0 / 60.0);
        }
        assert!(f.pos.x > 105.0, "el empuje lo desliza");
        let x = f.pos.x;
        for _ in 0..60 {
            f.update(&z, vec2(0.0, 0.0), 1.0 / 60.0);
        }
        assert!(f.pos.x - x < 3.0, "y frena");
        f.take(99, Vec2::ZERO, 2);
        assert!(!f.alive());
        for _ in 0..100 {
            f.update(&z, vec2(0.0, 0.0), 1.0 / 60.0);
        }
        assert!(f.alive() && f.hp == f.kind.max_hp(), "el muñeco se levanta");
    }

    #[test]
    fn every_enemy_marks_its_zone_before_it_strikes() {
        let z = open_zone();
        for kind in ENEMY_KINDS {
            let mut f = Foe::new(kind, vec2(40.0, 60.0));
            // el héroe a distancia de ataque de cada tipo
            let hero = f.center() + vec2(if f.kind.stats().keep > 0.0 { 100.0 } else { 20.0 }, 0.0);
            let mut prepared = None;
            let mut struck = false;
            for _ in 0..600 {
                let ev = f.update(&z, hero, 1.0 / 60.0);
                if let State::Prepara { t, zone } = f.state {
                    if t > 0.0 {
                        prepared = Some(zone);
                    }
                }
                if ev.is_some() {
                    let zone = prepared.unwrap_or_else(|| panic!("{kind:?} golpeó sin preparar"));
                    // la zona marcada alcanza al héroe o apunta hacia él
                    assert!(zone.contains(hero), "{kind:?}: la zona no cubre al héroe");
                    struck = true;
                    break;
                }
            }
            assert!(struck, "{kind:?} nunca atacó");
        }
    }

    #[test]
    fn every_level_has_at_least_three_enemy_kinds_and_all_new_kinds_appear() {
        for level in 1..=9 {
            let ks = level_enemies(level);
            let mut uniq = ks.to_vec();
            uniq.dedup();
            assert!(uniq.len() >= 3, "el nivel {level} tiene {} tipos", uniq.len());
        }
        for k in [FoeKind::Perro, FoeKind::Itztli, FoeKind::Remolino, FoeKind::Jaguar, FoeKind::Ahuizotl] {
            assert!((1..=9).any(|l| level_enemies(l).contains(&k)), "{k:?} no aparece en ningún nivel");
        }
    }

    #[test]
    fn the_ahuizotl_cannot_be_hit_underground_and_is_exposed_after_biting() {
        let z = open_zone();
        let mut f = Foe::new(FoeKind::Ahuizotl, vec2(40.0, 60.0));
        assert!(!f.hittable());
        assert_eq!(f.receive(9, Vec2::ZERO, 1, true, Vec2::ZERO), Received::Bloqueo);
        assert_eq!(f.hp, f.kind.max_hp());
        let hero = f.center() + vec2(40.0, 0.0);
        let mut bit = false;
        for _ in 0..300 {
            if let Some(Event::Golpe { zone, .. }) = f.update(&z, hero, 1.0 / 60.0) {
                assert!(zone.contains(hero), "muerde donde marcó");
                bit = true;
                break;
            }
        }
        assert!(bit);
        assert!(f.hittable(), "al salir queda expuesto");
        assert!((f.center() - hero).length() < 4.0, "salió donde estaba el héroe");
    }

    #[test]
    fn the_whirlwind_pushes_and_the_jaguar_pounces_along_its_line() {
        let z = open_zone();
        let mut w = Foe::new(FoeKind::Remolino, vec2(40.0, 60.0));
        let hero = w.center() + vec2(80.0, 0.0);
        let ev = (0..300).find_map(|_| w.update(&z, hero, 1.0 / 60.0)).unwrap();
        assert!(matches!(ev, Event::Golpe { push, .. } if push > 0.0), "el viento empuja");
        let mut j = Foe::new(FoeKind::Jaguar, vec2(40.0, 60.0));
        let hero = j.center() + vec2(50.0, 0.0);
        let x0 = j.center().x;
        for _ in 0..200 {
            j.update(&z, hero, 1.0 / 60.0);
            if matches!(j.state, State::Recupera { .. }) {
                break;
            }
        }
        assert!(j.center().x > x0 + 40.0, "se abalanzó de x={} a x={}", x0, j.center().x);
    }

    #[test]
    fn the_shield_blocks_normal_hits_from_the_front_but_breaks_on_heavy_ones() {
        let mut f = Foe::new(FoeKind::Escudo, vec2(100.0, 50.0));
        f.facing = Facing::Izquierda;
        let hero = f.center() + vec2(-20.0, 0.0);
        let hp = f.hp;
        assert_eq!(f.receive(5, vec2(50.0, 0.0), 1, false, hero), Received::Bloqueo);
        assert_eq!(f.hp, hp);
        // por la espalda sí entra
        assert_eq!(f.receive(5, vec2(-50.0, 0.0), 2, false, f.center() + vec2(20.0, 0.0)), Received::Dano);
        assert_eq!(f.hp, hp - 5);
        // un golpe fuerte de frente rompe la guardia
        assert_eq!(f.receive(8, vec2(50.0, 0.0), 3, true, hero), Received::Rompe);
        assert!(matches!(f.state, State::Aturdido { .. }));
    }

    #[test]
    fn walkers_never_step_into_pits_and_flyers_cross_them() {
        let z = zone::parse("t", "---\n##########\n#...oo...#\n#...oo...#\n##########\n").unwrap();
        let hero = vec2(8.0 * TS, 1.5 * TS);
        let mut walker = Foe::new(FoeKind::Esqueleto, zone::tile_center(1, 1));
        let mut bat = Foe::new(FoeKind::Murcielago, zone::tile_center(1, 1));
        let mut bat_max = 0.0f32;
        for _ in 0..400 {
            walker.update(&z, hero, 1.0 / 60.0);
            bat.update(&z, hero, 1.0 / 60.0);
            bat_max = bat_max.max(bat.center().x);
            assert!(!motion::over_pit(&z, walker.pos, walker.kind.size()), "el esqueleto cayó al abismo");
        }
        assert!(walker.center().x < 4.0 * TS, "el esqueleto se queda de su lado");
        assert!(bat_max > 6.0 * TS, "el murciélago cruza volando (llegó a x={bat_max})");
    }
}
