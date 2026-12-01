//! Las dimensiones en isométrico (ticket 072): una zona del RPG (las salas de las mazmorras del Mictlán) vista como
//! vóxeles. Una casilla es 8 vóxeles de lado; el piso queda a la altura `PISO`.
use super::mat::*;
use super::{hash3, Voxels};
use crate::rpg::zone::{Cell, Zone};

/// Altura del piso de las salas.
pub const PISO: i32 = 8;
const MURO: i32 = 30;

pub struct ZonaVox {
    zone: Zone,
}

impl ZonaVox {
    pub fn new(zone: &Zone) -> ZonaVox {
        ZonaVox { zone: zone.clone() }
    }

    pub fn id(&self) -> &str {
        &self.zone.id
    }

    /// Altura de un muro: los del frente (la última fila y columna, los que miran a la cámara) quedan bajos para no
    /// tapar la sala.
    fn alto_muro(&self, tx: i32, ty: i32) -> i32 {
        if tx as usize + 1 >= self.zone.w || ty as usize + 1 >= self.zone.h {
            PISO + 4
        } else {
            MURO
        }
    }

    /// Casillas del lado mayor.
    pub fn lado(&self) -> i32 {
        self.zone.w.max(self.zone.h) as i32
    }

    /// Dónde arde algo que alumbra (vóxeles): las fumarolas y los altares.
    pub fn braseros(&self) -> Vec<[f32; 3]> {
        let mut v = vec![];
        for ty in 0..self.zone.h {
            for tx in 0..self.zone.w {
                if matches!(self.zone.at(tx as i32, ty as i32), Cell::Trampa(b'&') | Cell::Altar | Cell::Salida(_)) {
                    v.push([tx as f32 * 8.0 + 4.0, ty as f32 * 8.0 + 4.0, PISO as f32 + 4.0]);
                }
            }
        }
        v
    }

    /// Altura del suelo bajo un punto (vóxeles): el piso, o el fondo del agua y del abismo.
    pub fn suelo(&self, x: f32, y: f32) -> f32 {
        match self.zone.at((x / 8.0).floor() as i32, (y / 8.0).floor() as i32) {
            Cell::Agua => 4.0,
            Cell::Abismo => 0.0,
            _ => PISO as f32,
        }
    }
}

fn piso(x: i32, y: i32) -> u8 {
    // basalto con huesos y ceniza
    let h = hash3(x, y, 72);
    if h > 0.97 {
        SHELL
    } else if h > 0.85 {
        STONE_DARK
    } else {
        BASALT
    }
}

impl Voxels for ZonaVox {
    fn get(&self, x: i32, y: i32, z: i32) -> u8 {
        if x < 0 || y < 0 || z < 0 {
            return AIR;
        }
        let (tx, ty) = (x / 8, y / 8);
        if tx as usize >= self.zone.w || ty as usize >= self.zone.h {
            return AIR;
        }
        let (lx, ly) = (x % 8, y % 8);
        let centro = (2..6).contains(&lx) && (2..6).contains(&ly);
        let suelo = |z: i32| if z < PISO { if z == PISO - 1 { piso(x, y) } else { BASALT } } else { AIR };
        let alto = self.alto_muro(tx, ty);
        match self.zone.at(tx, ty) {
            Cell::Muro | Cell::Casa | Cell::Templo => {
                if z < alto {
                    if z % 6 == 0 || (x + y + (z / 6) * 3) % 9 == 0 {
                        STONE_DARK
                    } else {
                        STONE
                    }
                } else {
                    AIR
                }
            }
            Cell::Lanzador(_) => {
                if z < alto {
                    if (12..16).contains(&z) && centro {
                        DOOR
                    } else {
                        STONE_DARK
                    }
                } else {
                    AIR
                }
            }
            Cell::Agua => {
                if z < 3 {
                    MUD
                } else if z < 6 {
                    WATER
                } else {
                    AIR
                }
            }
            Cell::Abismo => AIR,
            Cell::Pilar => {
                if z < PISO || ((1..7).contains(&lx) && (1..7).contains(&ly) && z < 40) {
                    if z >= PISO && z % 8 == 0 {
                        RED
                    } else {
                        STONE
                    }
                } else {
                    AIR
                }
            }
            Cell::Vasija => {
                if centro && (PISO..PISO + 5).contains(&z) {
                    POT
                } else {
                    suelo(z)
                }
            }
            Cell::Arbol => {
                if centro && (PISO..PISO + 14).contains(&z) {
                    TRUNK
                } else {
                    suelo(z)
                }
            }
            Cell::Altar => {
                let r = (lx - 4) * (lx - 4) + (ly - 4) * (ly - 4);
                if (PISO..PISO + 4).contains(&z) && r <= 9 {
                    if z == PISO + 2 {
                        FEATHER_GREEN
                    } else {
                        STONE
                    }
                } else if (PISO + 4..PISO + 6).contains(&z) && r <= 1 {
                    SHELL
                } else {
                    suelo(z)
                }
            }
            Cell::Candado(_) => {
                if z < PISO + 22 {
                    if z >= PISO && (z - PISO) % 7 == 3 {
                        RED
                    } else {
                        WOOD
                    }
                } else {
                    AIR
                }
            }
            Cell::Trampa(t) => {
                if z == PISO && t == b'^' && (lx + ly) % 3 == 0 {
                    STONE_DARK
                } else if z == PISO - 1 && t == b'&' && centro {
                    FIRE
                } else if z == PISO - 1 && t == b'%' {
                    if (lx * 3 + ly) % 5 == 0 {
                        AIR
                    } else {
                        DIRT
                    }
                } else {
                    suelo(z)
                }
            }
            Cell::Salida(_) => {
                if z == PISO - 1 {
                    if centro {
                        GOLD_DULL
                    } else {
                        PATH
                    }
                } else {
                    suelo(z)
                }
            }
            Cell::Suelo | Cell::Disparador(_) | Cell::Npc(_) => suelo(z),
        }
    }

    fn to_land(&self, x: i32, y: i32) -> i32 {
        let (tx, ty) = (x.div_euclid(8), y.div_euclid(8));
        if self.zone.at(tx, ty) != Cell::Agua {
            return 0;
        }
        let tierra = [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| self.zone.at(tx + dx, ty + dy) != Cell::Agua);
        if tierra {
            1 + (x % 8).min(y % 8).min(7 - x % 8).min(7 - y % 8)
        } else {
            12
        }
    }

    fn top(&self, x: i32, y: i32) -> i32 {
        match self.zone.at(x.div_euclid(8), y.div_euclid(8)) {
            Cell::Muro | Cell::Casa | Cell::Templo | Cell::Lanzador(_) => self.alto_muro(x.div_euclid(8), y.div_euclid(8)),
            Cell::Pilar => 40,
            Cell::Candado(_) => PISO + 22,
            _ => PISO + 6,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::iso::bake::bake_unit;

    #[test]
    fn a_mictlan_room_becomes_voxels_and_bakes() {
        let mut w = crate::rpg::world::World::at("patio");
        w.flags.insert("semilla".into(), 5);
        w.enter_dungeon(1);
        assert!(w.zone.dungeon);
        let v = ZonaVox::new(&w.zone);
        // los bordes son muro alto; el interior, piso
        assert!(matches!(w.zone.at(0, 0), Cell::Muro));
        assert_ne!(v.get(4, 4, 20), AIR, "la esquina es muro");
        let (cx, cy) = (w.zone.w as i32 / 2 * 8 + 4, w.zone.h as i32 / 2 * 8 + 4);
        assert_ne!(v.get(cx, cy, PISO - 1), AIR, "hay piso");
        let b = bake_unit(&v, 0, 0);
        assert!(b.key.iter().filter(|k| k.is_finite()).count() > 1000, "la sala se hornea");
        // el muro del frente es bajo para no tapar la sala
        let (fx, fy) = (cx, w.zone.h as i32 * 8 - 4);
        assert_eq!(v.get(fx, fy, PISO + 6), AIR);
        assert_ne!(v.get(4, 4, PISO + 6), AIR);
    }
}
