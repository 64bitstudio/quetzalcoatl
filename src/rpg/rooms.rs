//! De la gráfica de la mazmorra a zonas jugables (tickets 040 y 041).
//!
//! Cada sala es una zona de `W`×`H` tiles con puertas de 2 tiles en el centro de cada lado que tenga conexión:
//! norte `A`, este `B`, sur `C`, oeste `D` (letras de salida de `zone.rs`). Un candado es una puerta de piedra
//! (`Cell::Candado`) que se vuelve salida al abrirla con su llave. La sala de entrada tiene además la salida `E`
//! de vuelta a Tamoanchan.
//!
//! El interior sale de un bloque del bioma (ticket 041) y los enemigos de la tabla del nivel (`foe::level_enemies`).

use super::dungeon::{Dungeon, RoomKind};
use super::foe::{self, FoeKind};
use super::zone::{self, Zone};
#[cfg(test)]
use super::zone::Cell;
use crate::rng::{mix_seed, Rng};

pub const W: usize = 24;
pub const H: usize = 15;

/// Caracteres de los candados 0 y 1 en el formato de zonas.
pub const LOCK_CHARS: [u8; 2] = *b"()";

/// Letra de salida de cada lado (norte, este, sur, oeste).
pub const DOOR_LETTERS: [u8; 4] = *b"ABCD";

/// Id de zona de una sala de la mazmorra del `level`.
pub fn room_id(level: u8, room: usize) -> String {
    format!("mictlan{level}-{room}")
}

/// Sala de una zona de mazmorra: (nivel, índice).
pub fn parse_room_id(id: &str) -> Option<(u8, usize)> {
    let rest = id.strip_prefix("mictlan")?;
    let (l, r) = rest.split_once('-')?;
    Some((l.parse().ok()?, r.parse().ok()?))
}

/// Tiles de la puerta del lado `dir` (2 tiles en el centro del borde).
pub fn door_tiles(dir: usize) -> [(usize, usize); 2] {
    let (cx, cy) = (W / 2 - 1, H / 2);
    match dir {
        0 => [(cx, 0), (cx + 1, 0)],
        1 => [(W - 1, cy - 1), (W - 1, cy)],
        2 => [(cx, H - 1), (cx + 1, H - 1)],
        _ => [(0, cy - 1), (0, cy)],
    }
}

/// Estado vivo de una mazmorra mientras se recorre.
#[derive(Clone, Debug, Default)]
pub struct Progress {
    /// Llaves recogidas (número de candado).
    pub keys: Vec<u8>,
    /// Candados ya abiertos.
    pub opened: Vec<u8>,
    /// Salas cuyos enemigos ya se derrotaron.
    pub cleared: Vec<usize>,
    /// Salas cuyo cofre o llave ya se tomó.
    pub looted: Vec<usize>,
}

/// Interior de la sala: cuadrícula de caracteres del formato de zonas (sin bordes ni puertas).
fn interior(d: &Dungeon, room: usize) -> Vec<Vec<u8>> {
    super::blocks::pick(d.level, d.rooms[room].kind, mix_seed(d.seed ^ room as u64))
}

/// Construye la zona jugable de una sala.
pub fn build(d: &Dungeon, room: usize, prog: &Progress) -> Zone {
    let r = &d.rooms[room];
    let mut g = interior(d, room);
    debug_assert_eq!((g.len(), g[0].len()), (H, W));
    // bordes
    for x in 0..W {
        g[0][x] = b'#';
        g[H - 1][x] = b'#';
    }
    for row in g.iter_mut() {
        row[0] = b'#';
        row[W - 1] = b'#';
    }
    let mut header = format!("nombre: {}\nbioma: mictlan{}\nmazmorra: si\n", room_name(d.level, r.kind), d.level.min(9));
    for (dir, door) in r.doors.iter().enumerate() {
        let Some(door) = door else { continue };
        let letter = DOOR_LETTERS[dir];
        let locked = door.lock.is_some_and(|k| !prog.opened.contains(&k));
        for (x, y) in door_tiles(dir) {
            g[y][x] = if locked { LOCK_CHARS[door.lock.unwrap() as usize % 2] } else { letter };
            // el tile de adentro siempre libre para pasar
            let (ix, iy) = match dir {
                0 => (x, 1),
                1 => (W - 2, y),
                2 => (x, H - 2),
                _ => (1, y),
            };
            if !matches!(g[iy][ix], b'.' | b'@') {
                g[iy][ix] = b'.';
            }
        }
        if !locked {
            header.push_str(&format!("salida {}: {}/{}\n", letter as char, room_id(d.level, door.to), DOOR_LETTERS[super::dungeon::opposite(dir)] as char));
        }
    }
    if r.kind == RoomKind::Entrada {
        // regreso al mundo abierto, adonde se bajó (067; antes, Tamoanchan)
        g[H - 3][W / 2] = b'E';
        g[H - 3][W / 2 - 1] = b'E';
        header.push_str("salida E: mundo/A\n");
    }
    // enemigos de la sala (si no se ha limpiado)
    let mut rng = Rng::new(mix_seed(d.seed.wrapping_add(room as u64 * 7919)));
    let kinds = foe::level_enemies(d.level);
    let count = match r.kind {
        RoomKind::Combate | RoomKind::Llave(_) => 2 + rng.next_u32() as usize % 3,
        RoomKind::Reto => 5 + rng.next_u32() as usize % 3,
        RoomKind::Cofre => 1 + rng.next_u32() as usize % 2,
        // el guardián del nivel se pone aparte; en los niveles de jefe mayor (3, 6, 9) va un élite hasta el 044
        RoomKind::Guardian => if super::guardian::of_level(d.level).is_some() { 0 } else { 1 },
        _ => 0,
    };
    if !prog.cleared.contains(&room) {
        let mut placed = 0;
        let mut tries = 0;
        while placed < count && tries < 400 {
            tries += 1;
            let (x, y) = (3 + rng.next_u32() as usize % (W - 6), 3 + rng.next_u32() as usize % (H - 6));
            // lejos del centro de la sala (por donde se entra)
            if g[y][x] != b'.' || (x as i32 - W as i32 / 2).abs() + (y as i32 - H as i32 / 2).abs() < 3 {
                continue;
            }
            let k = if r.kind == RoomKind::Guardian { *kinds.iter().max_by_key(|k| k.stats().hp).unwrap() } else { kinds[rng.next_u32() as usize % kinds.len()] };
            g[y][x] = kind_char(k);
            placed += 1;
        }
    }
    if r.kind == RoomKind::Guardian && !prog.cleared.contains(&room) {
        if let Some(k) = super::guardian::of_level(d.level) {
            g[4][W / 2] = kind_char(k);
        }
    }
    // cofre o llave en el centro-norte de la sala
    if !prog.looted.contains(&room) {
        match r.kind {
            RoomKind::Cofre => g[3][W / 2] = b'M',
            RoomKind::Llave(_) => g[3][W / 2] = b'N',
            RoomKind::Don => g[4][W / 2] = b'Q',
            _ => {}
        }
    }
    // el héroe empieza en el centro si llega sin puerta (solo pruebas)
    if !g.iter().any(|row| row.contains(&b'@')) && g[H / 2][W / 2] == b'.' {
        g[H / 2][W / 2] = b'@';
    }
    let text = header + "---\n" + &g.iter().map(|row| String::from_utf8_lossy(row).into_owned()).collect::<Vec<_>>().join("\n") + "\n";
    let mut z = zone::parse(&room_id(d.level, room), &text).unwrap_or_else(|e| panic!("sala generada inválida: {e}\n{text}"));
    z.guardian = r.kind == RoomKind::Guardian;
    z
}

fn kind_char(k: FoeKind) -> u8 {
    match k {
        FoeKind::Esqueleto => b's',
        FoeKind::Escudo => b'b',
        FoeKind::Arquero => b'a',
        FoeKind::Murcielago => b'v',
        FoeKind::Tzitzimitl => b'z',
        FoeKind::Perro => b'p',
        FoeKind::Itztli => b'n',
        FoeKind::Remolino => b'w',
        FoeKind::Jaguar => b'j',
        FoeKind::Ahuizotl => b'h',
        FoeKind::Muneco => b'U',
        FoeKind::GuardianPerro => b'R',
        FoeKind::GuardianCerro => b'S',
        FoeKind::GuardianViento => b'V',
        FoeKind::GuardianBandera => b'W',
        FoeKind::GuardianJaguar => b'Z',
        FoeKind::GuardianAhuizotl => b'I',
        FoeKind::Tezcatlipoca => b'!',
        FoeKind::Itzpapalotl => b'$',
        FoeKind::Mictlantecuhtli => b'*',
    }
}

/// Los nueve niveles del Mictlán.
pub const LEVEL_NAMES: [&str; 9] = [
    "Apanohuaya",
    "Tepeme Monamictlan",
    "Iztépetl",
    "Itzehecayan",
    "Pancuetlacalaya",
    "Temiminaloyan",
    "Teyollocualoyan",
    "Apanohualoyan",
    "Chiconahualoyan",
];

pub fn room_name(level: u8, kind: RoomKind) -> String {
    let base = LEVEL_NAMES[(level.clamp(1, 9) - 1) as usize];
    match kind {
        RoomKind::Entrada => format!("{base} · entrada"),
        RoomKind::Guardian => format!("{base} · guardián"),
        RoomKind::Reto => format!("{base} · reto"),
        RoomKind::Don => format!("{base} · ofrenda"),
        RoomKind::Cofre => format!("{base} · tesoro"),
        _ => base.to_string(),
    }
}

/// Recorre una zona: ¿todas las puertas se alcanzan entre sí? (relleno sobre tiles pisables; pruebas)
#[cfg(test)]
pub fn doors_connected(z: &Zone) -> bool {
    let walk = |x: i32, y: i32| super::path::walkable(z, (x, y)) || matches!(z.at(x, y), Cell::Candado(_));
    let doors: Vec<(usize, usize)> = (0..z.h).flat_map(|y| (0..z.w).map(move |x| (x, y))).filter(|&(x, y)| matches!(z.at(x as i32, y as i32), Cell::Salida(_) | Cell::Candado(_))).collect();
    let Some(&start) = doors.first() else { return true };
    let mut seen = vec![false; z.w * z.h];
    let mut stack = vec![start];
    while let Some((x, y)) = stack.pop() {
        if x >= z.w || y >= z.h || seen[y * z.w + x] || !walk(x as i32, y as i32) {
            continue;
        }
        seen[y * z.w + x] = true;
        stack.extend([(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))]);
    }
    doors.iter().all(|&(x, y)| seen[y * z.w + x])
}

#[cfg(test)]
mod tests {
    use super::super::dungeon::{dungeon_seed, generate};
    use super::*;

    #[test]
    fn every_room_of_many_dungeons_builds_and_its_doors_connect() {
        for level in 1..=9u8 {
            for s in 0..40u64 {
                let d = generate(level, dungeon_seed(s, level, 0));
                for i in 0..d.rooms.len() {
                    let z = build(&d, i, &Progress::default());
                    assert_eq!((z.w, z.h), (W, H));
                    assert!(doors_connected(&z), "nivel {level} semilla {s} sala {i}: puertas aisladas");
                    // cada puerta del grafo existe en la zona
                    for (dir, door) in d.rooms[i].doors.iter().enumerate() {
                        if door.is_some() {
                            let (x, y) = door_tiles(dir)[0];
                            assert!(matches!(z.at(x as i32, y as i32), Cell::Salida(_) | Cell::Candado(_)));
                        }
                    }
                }
            }
        }
    }

    #[test]
    fn a_locked_door_becomes_an_exit_once_opened() {
        let d = (0..200).map(|s| generate(2, dungeon_seed(s, 2, 0))).find(|d| d.locks > 0).unwrap();
        let (room, dir) = d.rooms.iter().enumerate().find_map(|(i, r)| r.doors.iter().position(|x| x.is_some_and(|x| x.lock.is_some())).map(|dir| (i, dir))).unwrap();
        let (x, y) = door_tiles(dir)[0];
        let z = build(&d, room, &Progress::default());
        assert!(matches!(z.at(x as i32, y as i32), Cell::Candado(0)));
        let z = build(&d, room, &Progress { opened: vec![0], ..Default::default() });
        assert!(matches!(z.at(x as i32, y as i32), Cell::Salida(_)));
        assert_eq!(parse_room_id(&room_id(2, room)), Some((2, room)));
    }
}
