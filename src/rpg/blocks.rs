//! Interiores de las salas de mazmorra (tickets 040–041). Cada bloque es una cuadrícula de `rooms::W`×`rooms::H`
//! en el formato de zonas (sin bordes ni puertas, que pone `rooms::build`).

use super::dungeon::RoomKind;
use super::rooms::{H, W};
use crate::rng::Rng;

/// Interior para una sala: por ahora generado (pilares y vasijas simétricos con un charco); el ticket 041 lo
/// sustituye por bloques diseñados a mano por bioma.
pub fn pick(_level: u8, kind: RoomKind, seed: u64) -> Vec<Vec<u8>> {
    let mut g = vec![vec![b'.'; W]; H];
    let mut r = Rng::new(seed);
    if matches!(kind, RoomKind::Entrada | RoomKind::Don) {
        return g;
    }
    // pilares en simetría de espejo, lejos de las puertas y del centro
    for _ in 0..3 {
        let x = 3 + r.next_u32() as usize % (W / 2 - 5);
        let y = 3 + r.next_u32() as usize % (H - 6);
        if (y as i32 - H as i32 / 2).abs() <= 1 {
            continue;
        }
        g[y][x] = b'P';
        g[y][W - 1 - x] = b'P';
    }
    if r.chance(0.5) {
        let (x, y) = (4 + r.next_u32() as usize % 4, 3 + r.next_u32() as usize % 2);
        g[y][x] = b'J';
        g[y][W - 1 - x] = b'J';
    }
    g
}
