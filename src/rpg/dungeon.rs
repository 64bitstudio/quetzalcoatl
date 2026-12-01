//! Generador de mazmorras "llave y candado" (ticket 040, HU-4 y D3 de `docs/definiciones/rpg-cenital.md`).
//!
//! Primero se arma un **grafo de salas** sobre una cuadrícula (cada sala ocupa una celda y se conecta con sus
//! vecinas por puertas al norte, este, sur u oeste):
//! 1. Un **árbol** que crece desde la entrada con la semilla.
//! 2. El **guardián** va en la sala más lejana.
//! 3. **Candados:** una o dos puertas del camino al guardián se cierran con llave; cada llave se esconde en una
//!    sala que se alcanza antes de su candado (la más lejana de esa región).
//! 4. **Ciclos:** se abren puertas extra entre vecinas de la misma región (nunca saltan un candado).
//! 5. **Tipos:** entrada, combate, reto, don divino, cofre, llave y guardián.
//!
//! Después cada sala se pinta con un bloque diseñado a mano del bioma (`rooms.rs`, ticket 041). Lógica pura.

use std::collections::VecDeque;

use crate::rng::{mix_seed, Rng};

/// Direcciones de las puertas: norte, este, sur, oeste.
pub const DIRS: [(i32, i32); 4] = [(0, -1), (1, 0), (0, 1), (-1, 0)];

pub fn opposite(d: usize) -> usize {
    (d + 2) % 4
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RoomKind {
    Entrada,
    Combate,
    /// Sala de reto: oleadas o trampas; recompensa al superarla.
    Reto,
    /// Sala de don: un dios ofrece una bendición (ticket 042).
    Don,
    Cofre,
    /// Guarda la llave de ese número.
    Llave(u8),
    Guardian,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Door {
    pub to: usize,
    /// Candado: número de la llave que lo abre.
    pub lock: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Room {
    pub cell: (i32, i32),
    pub kind: RoomKind,
    /// Puertas al norte, este, sur y oeste.
    pub doors: [Option<Door>; 4],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Dungeon {
    pub level: u8,
    pub seed: u64,
    pub rooms: Vec<Room>,
    pub entrance: usize,
    pub guardian: usize,
    pub locks: u8,
}

/// Semilla de una visita: cada vez que se entra a una mazmorra (y sobre todo al repetirla) cambia.
pub fn dungeon_seed(base: u64, level: u8, visit: u32) -> u64 {
    mix_seed(base ^ ((level as u64) << 40) ^ ((visit as u64).wrapping_mul(0x9e37_79b9_7f4a_7c15)))
}

fn range(r: &mut Rng, lo: u32, hi: u32) -> u32 {
    lo + r.next_u32() % (hi - lo + 1)
}

/// Rango de salas por nivel: los niveles hondos son más largos.
pub fn room_count(level: u8, r: &mut Rng) -> usize {
    let lo = 8 + (level as u32).saturating_sub(1) / 3;
    range(r, lo, (lo + 4).min(14)) as usize
}

impl Dungeon {
    fn link(&mut self, a: usize, b: usize, lock: Option<u8>) {
        let (ca, cb) = (self.rooms[a].cell, self.rooms[b].cell);
        let d = DIRS.iter().position(|&(dx, dy)| (ca.0 + dx, ca.1 + dy) == cb).expect("vecinas");
        self.rooms[a].doors[d] = Some(Door { to: b, lock });
        self.rooms[b].doors[opposite(d)] = Some(Door { to: a, lock });
    }

    fn room_at(&self, c: (i32, i32)) -> Option<usize> {
        self.rooms.iter().position(|r| r.cell == c)
    }

    /// Distancias (en salas) desde `from` sin importar candados, y el padre en el árbol de BFS.
    fn bfs(&self, from: usize) -> (Vec<usize>, Vec<Option<usize>>) {
        let mut dist = vec![usize::MAX; self.rooms.len()];
        let mut parent = vec![None; self.rooms.len()];
        dist[from] = 0;
        let mut q = VecDeque::from([from]);
        while let Some(a) = q.pop_front() {
            for d in self.rooms[a].doors.iter().flatten() {
                if dist[d.to] == usize::MAX {
                    dist[d.to] = dist[a] + 1;
                    parent[d.to] = Some(a);
                    q.push_back(d.to);
                }
            }
        }
        (dist, parent)
    }

    /// Región de cada sala: cuántos candados hay que cruzar desde la entrada (sin ciclos que los salten).
    fn regions(&self) -> Vec<u8> {
        let mut reg = vec![u8::MAX; self.rooms.len()];
        reg[self.entrance] = 0;
        let mut q = VecDeque::from([self.entrance]);
        while let Some(a) = q.pop_front() {
            for d in self.rooms[a].doors.iter().flatten() {
                let r = reg[a] + d.lock.map(|_| 1).unwrap_or(0);
                if r < reg[d.to] {
                    reg[d.to] = r;
                    q.push_back(d.to);
                }
            }
        }
        reg
    }

    /// Exploración como la haría el jugador (la usan las pruebas de alcanzabilidad): entra por donde puede, recoge llaves y abre candados cuando ya tiene
    /// la suya. Devuelve el orden en que visita las salas.
    #[cfg(test)]
    pub fn explore(&self) -> Vec<usize> {
        let mut seen = vec![false; self.rooms.len()];
        let mut keys: Vec<u8> = Vec::new();
        let mut order = Vec::new();
        let mut frontier = vec![self.entrance];
        seen[self.entrance] = true;
        loop {
            while let Some(a) = frontier.pop() {
                order.push(a);
                if let RoomKind::Llave(k) = self.rooms[a].kind {
                    keys.push(k);
                }
                for d in self.rooms[a].doors.iter().flatten() {
                    if !seen[d.to] && d.lock.is_none_or(|k| keys.contains(&k)) {
                        seen[d.to] = true;
                        frontier.push(d.to);
                    }
                }
            }
            // con las llaves recién encontradas se abren candados de salas ya visitadas
            let mut opened = false;
            for &a in &order {
                for d in self.rooms[a].doors.iter().flatten() {
                    if !seen[d.to] && d.lock.is_some_and(|k| keys.contains(&k)) {
                        seen[d.to] = true;
                        frontier.push(d.to);
                        opened = true;
                    }
                }
            }
            if !opened {
                break;
            }
        }
        order
    }
}

/// Genera la mazmorra del `level` (1–9) con la semilla dada.
pub fn generate(level: u8, seed: u64) -> Dungeon {
    let mut r = Rng::new(seed);
    let n = room_count(level, &mut r);
    let mut d = Dungeon { level, seed, rooms: vec![Room { cell: (0, 0), kind: RoomKind::Entrada, doors: [None; 4] }], entrance: 0, guardian: 0, locks: 0 };
    // 1) árbol: una sala nueva junto a una existente al azar (prefiriendo las recientes, para pasillos largos)
    let mut guard = 0;
    while d.rooms.len() < n && guard < 10_000 {
        guard += 1;
        let len = d.rooms.len();
        let base = if r.chance(0.6) { len - 1 - (r.next_u32() as usize % len.min(3)) } else { r.next_u32() as usize % len };
        let dir = r.next_u32() as usize % 4;
        let c = d.rooms[base].cell;
        let nc = (c.0 + DIRS[dir].0, c.1 + DIRS[dir].1);
        if nc.0.abs() > 4 || nc.1.abs() > 4 || d.room_at(nc).is_some() {
            continue;
        }
        d.rooms.push(Room { cell: nc, kind: RoomKind::Combate, doors: [None; 4] });
        let b = d.rooms.len() - 1;
        d.link(base, b, None);
    }
    // 2) guardián: la más lejana de la entrada
    let (dist, parent) = d.bfs(d.entrance);
    let guardian = (0..d.rooms.len()).max_by_key(|&i| (dist[i], i)).unwrap();
    d.guardian = guardian;
    d.rooms[guardian].kind = RoomKind::Guardian;
    // camino entrada → guardián
    let mut path = vec![guardian];
    while let Some(p) = parent[*path.last().unwrap()] {
        path.push(p);
    }
    path.reverse();
    // 3) candados en el camino al guardián: cada uno en una puerta que deje, antes de él, una sala libre para
    // esconder su llave. Desde el nivel 4, un segundo candado más adelante.
    let wanted = if level >= 4 { 2 } else { 1 };
    let mut from = 1;
    for k in 0..wanted {
        let mut options: Vec<usize> = (from..path.len()).collect();
        // barajado con la semilla
        for i in (1..options.len()).rev() {
            options.swap(i, r.next_u32() as usize % (i + 1));
        }
        let mut placed = false;
        for &i in &options {
            d.link(path[i - 1], path[i], Some(k));
            let regions = d.regions();
            let (dist, _) = d.bfs(d.entrance);
            let key_room = (0..d.rooms.len())
                .filter(|&j| regions[j] == k && j != d.entrance && j != d.guardian && d.rooms[j].kind == RoomKind::Combate)
                .max_by_key(|&j| (dist[j], j));
            if let Some(j) = key_room {
                d.rooms[j].kind = RoomKind::Llave(k);
                d.locks += 1;
                from = i + 1;
                placed = true;
                break;
            }
            d.link(path[i - 1], path[i], None);
        }
        if !placed {
            break;
        }
    }
    // 4) ciclos: hasta 2 puertas extra entre vecinas de la misma región
    let regions = d.regions();
    let mut extra = 0;
    for a in 0..d.rooms.len() {
        if extra >= 2 {
            break;
        }
        for dir in 0..4 {
            let c = d.rooms[a].cell;
            if let Some(b) = d.room_at((c.0 + DIRS[dir].0, c.1 + DIRS[dir].1)) {
                if d.rooms[a].doors[dir].is_none() && regions[a] == regions[b] && b != d.guardian && a != d.guardian && r.chance(0.35) {
                    d.link(a, b, None);
                    extra += 1;
                    break;
                }
            }
        }
    }
    // 5) tipos: al menos un reto, un don y un cofre entre las salas de combate
    let mut free: Vec<usize> = (0..d.rooms.len()).filter(|&i| d.rooms[i].kind == RoomKind::Combate).collect();
    for kind in [RoomKind::Reto, RoomKind::Don, RoomKind::Cofre] {
        if free.is_empty() {
            break;
        }
        let i = free.remove(r.next_u32() as usize % free.len());
        d.rooms[i].kind = kind;
    }
    // una sala extra de cofre en mazmorras largas
    if d.rooms.len() >= 12 && !free.is_empty() {
        let i = free.remove(r.next_u32() as usize % free.len());
        d.rooms[i].kind = RoomKind::Cofre;
    }
    d
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_same_seed_builds_the_same_dungeon() {
        for level in 1..=9 {
            assert_eq!(generate(level, 77), generate(level, 77));
        }
        assert_ne!(generate(3, 1), generate(3, 2), "otra semilla, otra mazmorra");
    }

    #[test]
    fn over_1000_seeds_per_level_the_guardian_is_reachable_and_keys_come_before_their_locks() {
        for level in 1..=9u8 {
            for s in 0..1000u64 {
                let d = generate(level, dungeon_seed(s, level, 0));
                // puertas simétricas
                for (a, room) in d.rooms.iter().enumerate() {
                    for (dir, door) in room.doors.iter().enumerate() {
                        if let Some(door) = door {
                            let back = d.rooms[door.to].doors[opposite(dir)].expect("puerta de regreso");
                            assert_eq!((back.to, back.lock), (a, door.lock));
                        }
                    }
                }
                let order = d.explore();
                assert!(order.contains(&d.guardian), "nivel {level} semilla {s}: guardián inalcanzable");
                assert_eq!(order.len(), d.rooms.len(), "nivel {level} semilla {s}: salas inalcanzables");
                // cada llave se visita antes que cualquier sala tras su candado
                let regions = d.regions();
                for k in 0..d.locks {
                    let key_at = order.iter().position(|&i| d.rooms[i].kind == RoomKind::Llave(k)).expect("la llave existe");
                    let first_behind = order.iter().position(|&i| regions[i] > k).unwrap_or(usize::MAX);
                    assert!(key_at < first_behind, "nivel {level} semilla {s}: llave {k} después de su candado");
                }
            }
        }
    }

    #[test]
    fn between_8_and_14_rooms_with_a_challenge_and_a_gift() {
        for level in 1..=9u8 {
            for s in 0..300u64 {
                let d = generate(level, dungeon_seed(s, level, 0));
                assert!((8..=14).contains(&d.rooms.len()), "nivel {level}: {} salas", d.rooms.len());
                let count = |k: RoomKind| d.rooms.iter().filter(|r| r.kind == k).count();
                assert!(count(RoomKind::Reto) >= 1, "falta reto");
                assert!(count(RoomKind::Don) >= 1, "falta don");
                assert_eq!(count(RoomKind::Guardian), 1);
                assert_eq!(count(RoomKind::Entrada), 1);
                assert!(d.locks >= 1, "al menos un candado");
            }
        }
    }

    #[test]
    fn repeating_a_cleared_dungeon_uses_another_seed() {
        let a = dungeon_seed(12345, 4, 0);
        let b = dungeon_seed(12345, 4, 1);
        assert_ne!(a, b);
        assert_ne!(generate(4, a), generate(4, b));
        assert_ne!(dungeon_seed(12345, 4, 0), dungeon_seed(12345, 5, 0), "cada nivel su semilla");
    }
}
