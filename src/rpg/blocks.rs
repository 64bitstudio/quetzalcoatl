//! Interiores de las salas de mazmorra (tickets 040–041).
//!
//! **13 plantillas diseñadas a mano** de `rooms::W`×`rooms::H` (con borde, que `rooms::build` rehace) usan tres
//! comodines que cada bioma pinta a su modo: `L` líquido (agua, sangre o abismo), `H` peligro (pinchos, fumarola o
//! suelo quebradizo) y `O` obstáculo (pilar, vasija o árbol). Cada nivel del Mictlán tiene **6 bloques** propios:
//! una selección de plantillas con su líquido, su peligro y su decoración. Las salas de reto prefieren bloques con
//! peligros; la entrada, el don y el guardián, salas abiertas.

use super::dungeon::RoomKind;
use super::rooms::{H, W};
use crate::rng::Rng;

/// Plantillas: (nombre, cuadrícula).
pub const TEMPLATES: [(&str, &str); 13] = [
    (
        "patio",
        concat!(
            "########################\n",
            "#......................#\n",
            "#..OO..............OO..#\n",
            "#..O................O..#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "#..O................O..#\n",
            "#..OO..............OO..#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
    (
        "cruz",
        concat!(
            "########################\n",
            "#......................#\n",
            "#..LLLLLLL....LLLLLLL..#\n",
            "#..L................L..#\n",
            "#..L..O..........O..L..#\n",
            "#..L................L..#\n",
            "#......................#\n",
            "#......................#\n",
            "#..L................L..#\n",
            "#..L..O..........O..L..#\n",
            "#..L................L..#\n",
            "#..LLLLLLL....LLLLLLL..#\n",
            "#......................#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
    (
        "pilares",
        concat!(
            "########################\n",
            "#......................#\n",
            "#...O....O....O....O...#\n",
            "#......................#\n",
            "#......................#\n",
            "#...O....O....O....O...#\n",
            "#......................#\n",
            "#......................#\n",
            "#...O....O....O....O...#\n",
            "#......................#\n",
            "#......................#\n",
            "#...O....O....O....O...#\n",
            "#......................#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
    (
        "foso",
        concat!(
            "########################\n",
            "#......................#\n",
            "#......................#\n",
            "#......LLLLLLLLLL......#\n",
            "#.....LLLLLLLLLLLL.....#\n",
            "#.....LLL......LLL.....#\n",
            "#.....LLL......LLL.....#\n",
            "#......................#\n",
            "#.....LLL......LLL.....#\n",
            "#.....LLLLLLLLLLLL.....#\n",
            "#......LLLLLLLLLL......#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
    (
        "pasillos",
        concat!(
            "########################\n",
            "#......................#\n",
            "#..######......######..#\n",
            "#......................#\n",
            "#......................#\n",
            "#..###............###..#\n",
            "#......................#\n",
            "#......................#\n",
            "#..###............###..#\n",
            "#......................#\n",
            "#......................#\n",
            "#..######......######..#\n",
            "#......................#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
    (
        "diagonal",
        concat!(
            "########################\n",
            "#......................#\n",
            "#..HH..................#\n",
            "#...HH.................#\n",
            "#....HH.......O........#\n",
            "#.....HH...............#\n",
            "#......................#\n",
            "#......................#\n",
            "#...............HH.....#\n",
            "#........O.......HH....#\n",
            "#.................HH...#\n",
            "#..................HH..#\n",
            "#......................#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
    (
        "islas",
        concat!(
            "########################\n",
            "#......................#\n",
            "#..LLL.........LLLL....#\n",
            "#..LLL..........LL.....#\n",
            "#.......................\n",
            "#.............O........#\n",
            "#......................#\n",
            "#......................#\n",
            "#....LL................#\n",
            "#...LLLL.........LLL...#\n",
            "#....LL..........LLL...#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
    (
        "anillo",
        concat!(
            "########################\n",
            "#......................#\n",
            "#......................#\n",
            "#...H..............H...#\n",
            "#.......########.......#\n",
            "#.......#......#.......#\n",
            "#......................#\n",
            "#......................#\n",
            "#.......#......#.......#\n",
            "#.......########.......#\n",
            "#...H..............H...#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
    (
        "zigzag",
        concat!(
            "########################\n",
            "#......................#\n",
            "#......................#\n",
            "#..#####...............#\n",
            "#......#...............#\n",
            "#......#.........#.....#\n",
            "#................#.....#\n",
            "#................#.....#\n",
            "#.....#................#\n",
            "#.....#.........#......#\n",
            "#...............#......#\n",
            "#...............#####..#\n",
            "#......................#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
    (
        "estanques",
        concat!(
            "########################\n",
            "#......................#\n",
            "#..LLLL..........LLLL..#\n",
            "#..LLLL..........LLLL..#\n",
            "#..LLLL..O....O..LLLL..#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "#..LLLL..O....O..LLLL..#\n",
            "#..LLLL..........LLLL..#\n",
            "#..LLLL..........LLLL..#\n",
            "#......................#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
    (
        "campo",
        concat!(
            "########################\n",
            "#......................#\n",
            "#..HHHH..HHHH..HHHH....#\n",
            "#......................#\n",
            "#....HHHH..HHHH..HHHH..#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "#..HHHH..HHHH..HHHH....#\n",
            "#......................#\n",
            "#....HHHH..HHHH..HHHH..#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
    (
        "jardin",
        concat!(
            "########################\n",
            "#......................#\n",
            "#..O...O.......O...O...#\n",
            "#......................#\n",
            "#.....O.........O......#\n",
            "#.O..................O.#\n",
            "#......................#\n",
            "#......................#\n",
            "#.O..................O.#\n",
            "#.....O.........O......#\n",
            "#......................#\n",
            "#..O...O.......O...O...#\n",
            "#......................#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
    (
        "abierta",
        concat!(
            "########################\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "#......O........O......#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "#......O........O......#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "#......................#\n",
            "########################\n",
        ),
    ),
];

/// Cómo pinta un bioma los comodines y qué plantillas usa.
#[derive(Clone, Copy, Debug)]
pub struct Biome {
    pub liquid: u8,
    pub hazard: u8,
    pub decor: u8,
    pub blocks: [&'static str; 6],
}

/// Bioma de cada nivel del Mictlán (1–9).
pub fn biome(level: u8) -> Biome {
    match level {
        // río de sangre: estanques y charcos, losas que se hunden, vasijas
        1 => Biome { liquid: b'~', hazard: b'%', decor: b'J', blocks: ["patio", "cruz", "estanques", "islas", "diagonal", "foso"] },
        // cerros que chocan: grietas (abismos) y suelo que se rompe
        2 => Biome { liquid: b'o', hazard: b'%', decor: b'P', blocks: ["pasillos", "zigzag", "foso", "pilares", "campo", "diagonal"] },
        // cerro de navajas: campos de pinchos de obsidiana
        3 => Biome { liquid: b'o', hazard: b'^', decor: b'P', blocks: ["campo", "diagonal", "pilares", "anillo", "zigzag", "pasillos"] },
        // viento de obsidiana: barrancos y navajas
        4 => Biome { liquid: b'o', hazard: b'^', decor: b'P', blocks: ["islas", "foso", "cruz", "diagonal", "anillo", "patio"] },
        // donde ondean las banderas: salas labradas
        5 => Biome { liquid: b'o', hazard: b'^', decor: b'P', blocks: ["pilares", "pasillos", "anillo", "campo", "patio", "zigzag"] },
        // lugar de las flechas: además, lanzadardos en los muros
        6 => Biome { liquid: b'o', hazard: b'^', decor: b'J', blocks: ["pasillos", "pilares", "diagonal", "anillo", "patio", "zigzag"] },
        // donde se comen los corazones: selva roja con fumarolas
        7 => Biome { liquid: b'~', hazard: b'&', decor: b'T', blocks: ["jardin", "estanques", "diagonal", "campo", "islas", "patio"] },
        // aguas oscuras
        8 => Biome { liquid: b'~', hazard: b'%', decor: b'J', blocks: ["estanques", "islas", "cruz", "foso", "jardin", "diagonal"] },
        // sin salida para el humo: fumarolas y abismos
        _ => Biome { liquid: b'o', hazard: b'&', decor: b'P', blocks: ["anillo", "campo", "foso", "zigzag", "cruz", "diagonal"] },
    }
}

fn template(name: &str) -> &'static str {
    TEMPLATES.iter().find(|t| t.0 == name).map(|t| t.1).unwrap_or(TEMPLATES[0].1)
}

/// Una plantilla pintada con el bioma del nivel.
pub fn paint(level: u8, name: &str) -> Vec<Vec<u8>> {
    let b = biome(level);
    let mut g: Vec<Vec<u8>> = template(name)
        .lines()
        .map(|row| {
            row.bytes()
                .map(|c| match c {
                    b'L' => b.liquid,
                    b'H' => b.hazard,
                    b'O' => b.decor,
                    c => c,
                })
                .collect()
        })
        .collect();
    debug_assert_eq!((g.len(), g[0].len()), (H, W));
    if level == 6 {
        // lanzadardos en los muros laterales, lejos de las puertas
        for y in [3, 11] {
            g[y][0] = b'>';
            g[y][W - 1] = b'<';
        }
    }
    g
}

/// Interior para una sala del nivel `level`.
pub fn pick(level: u8, kind: RoomKind, seed: u64) -> Vec<Vec<u8>> {
    let mut r = Rng::new(seed);
    let b = biome(level);
    let name = match kind {
        RoomKind::Entrada | RoomKind::Don | RoomKind::Guardian => if r.chance(0.5) { "abierta" } else { "patio" },
        // los retos prefieren bloques con peligros
        RoomKind::Reto => {
            let hazardous: Vec<&str> = b.blocks.iter().copied().filter(|n| template(n).contains('H')).collect();
            if hazardous.is_empty() { b.blocks[0] } else { hazardous[r.next_u32() as usize % hazardous.len()] }
        }
        _ => b.blocks[r.next_u32() as usize % b.blocks.len()],
    };
    let mut g = paint(level, name);
    if matches!(kind, RoomKind::Entrada | RoomKind::Don | RoomKind::Guardian) {
        // sin peligros donde se llega, se recibe un don o se pelea con el guardián
        for row in g.iter_mut() {
            for c in row.iter_mut() {
                if matches!(*c, b'^' | b'&' | b'%') {
                    *c = b'.';
                }
            }
        }
    }
    g
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::rpg::zone;

    /// Zona con las cuatro puertas abiertas para revisar que se alcanzan entre sí.
    fn with_all_doors(g: &[Vec<u8>]) -> zone::Zone {
        let mut g = g.to_vec();
        for x in 0..W {
            if !(x == W / 2 - 1 || x == W / 2) {
                g[0][x] = b'#';
                g[H - 1][x] = b'#';
            }
        }
        for (dir, l) in crate::rpg::rooms::DOOR_LETTERS.iter().enumerate() {
            for (x, y) in crate::rpg::rooms::door_tiles(dir) {
                g[y][x] = *l;
            }
        }
        let text = "---\n".to_string() + &g.iter().map(|r| String::from_utf8_lossy(r).into_owned()).collect::<Vec<_>>().join("\n") + "\n";
        zone::parse("bloque", &text).unwrap()
    }

    #[test]
    fn every_block_of_every_biome_connects_all_its_doors() {
        for level in 1..=9u8 {
            for name in biome(level).blocks.iter().chain(["abierta", "patio"].iter()) {
                let z = with_all_doors(&paint(level, name));
                assert!(crate::rpg::rooms::doors_connected(&z), "nivel {level}, bloque {name}: puertas aisladas");
            }
        }
    }

    #[test]
    fn every_biome_has_six_distinct_blocks() {
        for level in 1..=9u8 {
            let b = biome(level);
            let mut names = b.blocks.to_vec();
            names.sort();
            names.dedup();
            assert_eq!(names.len(), 6, "nivel {level}");
            for n in b.blocks {
                assert!(TEMPLATES.iter().any(|t| t.0 == n), "plantilla {n} no existe");
            }
        }
        // los biomas se distinguen entre sí (no todos usan lo mismo)
        let sets: std::collections::HashSet<[&str; 6]> = (1..=9u8).map(|l| biome(l).blocks).collect();
        assert!(sets.len() >= 8);
    }

    #[test]
    fn challenge_rooms_have_hazards_and_entrances_do_not() {
        for level in 1..=9u8 {
            for s in 0..20 {
                let reto = pick(level, RoomKind::Reto, s);
                let entry = pick(level, RoomKind::Entrada, s);
                let haz = |g: &Vec<Vec<u8>>| g.iter().flatten().any(|c| matches!(*c, b'^' | b'&' | b'%'));
                assert!(haz(&reto), "nivel {level}: reto sin peligros");
                assert!(!haz(&entry), "nivel {level}: entrada con peligros");
            }
        }
    }
}
