//! Zonas hechas a mano (ticket 028, decisión D3 de `docs/definiciones/rpg-cenital.md`).
//!
//! Cada zona es un archivo de texto en `assets/mapas/`, incluido en el binario con `include_str!`. Formato:
//!
//! ```text
//! nombre: Patio de prueba          ← nombre visible de la zona
//! bioma: superficie                ← paleta y materiales del terreno (`ground::look`)
//! mazmorra: si                      ← dentro de una mazmorra los dones cuentan; al salir se pierden
//! salida A: prueba/B               ← los tiles `A` llevan a la zona `prueba`, a sus tiles `B`
//! aviso 1: Un viento frío sube.    ← los tiles `1` muestran ese aviso una sola vez
//! ---
//! ##########                       ← cuadrícula (leyenda abajo)
//! #..@....A#
//! ##########
//! ```
//!
//! Leyenda: `#` muro de roca, `K` muro de casa, `Y` templo, `.` suelo, `~` agua profunda, `o` abismo, `J` vasija,
//! `P` pilar o estela, `T` árbol, `@` inicio de la zona, `A`–`H` salidas (suelo), `1`–`9` disparadores (suelo),
//! habitantes: `c` Cihuacóatl, `x` Xólotl, `e` Eco de Ehécatl, `m` los primeros humanos, y enemigos que aparecen
//! sobre suelo: `U` muñeco de práctica, `s` esqueleto lancero, `b` escudo, `a` arquero, `v` murciélago, `z`
//! Tzitzimitl, `p` perro, `n` Itztli, `w` remolino, `j` jaguar y `h` Ahuízotl (ver `foe::FoeKind::from_char`). Cualquier otro
//! carácter es un error. Trampas (ticket 035): `^` pinchos, `&` fumarola, `%` suelo quebradizo y lanzadardos en el
//! muro `>` / `<`. Altar de guardado: `X`. Mazmorras (ticket 040): candados `(` `)`, cofre `M`, llave `N`, ofrenda `Q`. Una letra de salida sin `salida` en la cabecera sirve solo como punto de llegada.

use std::collections::BTreeMap;

use macroquad::prelude::{vec2, Vec2};

use super::motion::{Grid, TS};

/// Caja de colisión de los pies del héroe (D2).
pub const FEET: Vec2 = Vec2::new(10.0, 6.0);

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Cell {
    Suelo,
    Muro,
    Agua,
    Abismo,
    /// Objeto sólido que ocupa un tile.
    Vasija,
    /// Pilar: sólido en su base y alto (se dibuja con y-sort).
    Pilar,
    /// Muro de casa (estuco con techo de paja).
    Casa,
    /// Muro del templo (estuco rojo con greca).
    Templo,
    /// Árbol: tronco sólido y copa alta (y-sort).
    Arbol,
    /// Habitante de pie en ese tile (sólido): `c`, `x`, `e` o `m`.
    Npc(u8),
    /// Trampa de suelo pisable (`^` pinchos, `&` fumarola, `%` suelo quebradizo), ver `traps.rs`.
    Trampa(u8),
    /// Lanzadardos en el muro (sólido): dispara a la derecha (`>`) o a la izquierda (`<`).
    Lanzador(i8),
    /// Altar de Quetzalcóatl (`X`, sólido): guarda, cura y marca dónde reaparecer (ticket 039).
    Altar,
    /// Puerta de piedra con candado (`(` candado 0, `)` candado 1), sólida hasta abrirla con su llave (ticket 040).
    Candado(u8),
    /// Suelo que lleva a otra zona (letra `A`–`H`).
    Salida(u8),
    /// Suelo que dispara un evento al pisarlo (dígito `1`–`9`).
    Disparador(u8),
}

#[derive(Clone, Debug)]
pub struct Zone {
    pub id: String,
    pub name: String,
    /// Bioma del terreno 3/4 (`ground::look`).
    pub biome: String,
    /// ¿Es parte de una mazmorra? (los dones de los dioses solo valen dentro, ticket 036).
    pub dungeon: bool,
    pub w: usize,
    pub h: usize,
    pub cells: Vec<Cell>,
    /// Inicio por defecto (`@`), en coordenadas de la caja de pies.
    pub start: Option<Vec2>,
    /// Salida → (zona destino, letra de llegada).
    pub exits: BTreeMap<u8, (String, u8)>,
    /// Disparador → texto del aviso.
    pub notices: BTreeMap<u8, String>,
    /// Enemigos que aparecen al entrar: (letra, tile x, tile y).
    pub spawns: Vec<(u8, usize, usize)>,
    /// Objetos en el suelo: `M` cofre, `N` llave (ticket 040), `Q` ofrenda de un dios (ticket 042).
    pub pickups: Vec<(u8, usize, usize)>,
    /// Sala del guardián de una mazmorra (la marca el generador).
    pub guardian: bool,
    /// Condiciones (del guion) para que un habitante esté en esta zona (ticket 051): letra → condiciones.
    pub presence: BTreeMap<u8, Vec<super::script::Cond>>,
    /// Obras que aparecen con la historia (ticket 055).
    pub works: Vec<Work>,
    /// Mundo abierto (ticket 067): si está, las celdas salen del `Mundo` (agua, troncos, riscos) y `extra` guarda lo
    /// que se pone encima (habitantes, altares); `cells` queda vacía.
    pub abierto: Option<std::sync::Arc<crate::mundo::Mundo>>,
    pub extra: BTreeMap<(i32, i32), Cell>,
}

/// Una obra: rectángulo (x, y, ancho, alto), celda y condiciones para levantarla.
pub type Work = ((usize, usize, usize, usize), Cell, Vec<super::script::Cond>);

/// Todas las zonas del juego: (id, texto del archivo).
/// Las zonas de la historia por zonas (Tamoanchan, Tollan, Tlalocan, Teotihuacan, sala 5) se retiraron en el 067 y
/// quedan en la etiqueta `v-zonas`; quedan las salas de prueba del combate y las trampas (`sala5`, con los cinco
/// tipos de enemigo, es una sala de prueba del combate y se conserva).
pub const ZONAS: [(&str, &str); 7] = [
    ("sala5", include_str!("../../assets/mapas/sala5.txt")),
    // el prólogo mítico (073)
    ("huesos", include_str!("../../assets/mapas/huesos.txt")),
    ("trampas", include_str!("../../assets/mapas/trampas.txt")),
    ("bestias", include_str!("../../assets/mapas/bestias.txt")),
    ("arena", include_str!("../../assets/mapas/arena.txt")),
    ("prueba", include_str!("../../assets/mapas/prueba.txt")),
    ("patio", include_str!("../../assets/mapas/patio.txt")),
];

pub fn load(id: &str) -> Result<Zone, String> {
    let src = ZONAS.iter().find(|z| z.0 == id).ok_or_else(|| format!("zona desconocida: {id}"))?.1;
    parse(id, src)
}

/// Posición de la caja de pies centrada en un tile.
pub fn tile_center(tx: usize, ty: usize) -> Vec2 {
    vec2(tx as f32 * TS + (TS - FEET.x) / 2.0, ty as f32 * TS + (TS - FEET.y) / 2.0)
}

pub fn parse(id: &str, src: &str) -> Result<Zone, String> {
    // un salto de línea al frente permite archivos sin cabecera (que empiezan con `---`)
    let src = format!("\n{src}");
    let (head, grid) = src.split_once("\n---\n").ok_or_else(|| format!("{id}: falta la línea `---` antes de la cuadrícula"))?;
    let mut name = id.to_string();
    let mut biome = "superficie".to_string();
    let mut dungeon = false;
    let mut exits = BTreeMap::new();
    let mut notices = BTreeMap::new();
    let mut presence = BTreeMap::new();
    let mut works = Vec::new();
    for (n, line) in head.lines().enumerate() {
        let line = line.trim();
        if line.is_empty() || line.starts_with("//") {
            continue;
        }
        let (k, v) = line.split_once(':').ok_or_else(|| format!("{id}:{}: se esperaba `clave: valor`", n + 1))?;
        let v = v.trim();
        let mut kw = k.split_whitespace();
        match (kw.next(), kw.next()) {
            (Some("nombre"), None) => name = v.to_string(),
            (Some("bioma"), None) => biome = v.to_string(),
            (Some("mazmorra"), None) => dungeon = v == "si",
            (Some("salida"), Some(l)) if l.len() == 1 && (b'A'..=b'H').contains(&l.as_bytes()[0]) => {
                let (z, to) = v.split_once('/').ok_or_else(|| format!("{id}: salida {l} debe ser `zona/LETRA`"))?;
                if to.len() != 1 || !(b'A'..=b'H').contains(&to.as_bytes()[0]) {
                    return Err(format!("{id}: salida {l}: letra de llegada inválida `{to}`"));
                }
                exits.insert(l.as_bytes()[0], (z.trim().to_string(), to.as_bytes()[0]));
            }
            (Some("presencia"), Some(l)) if l.len() == 1 && "cxemgqlyrik".contains(l) => {
                let conds: Vec<super::script::Cond> = ron::from_str(v).map_err(|e| format!("{id}: presencia {l}: {e}"))?;
                presence.insert(l.as_bytes()[0], conds);
            }
            // obra x,y anchoxalto C: [condiciones] — p. ej. `obra 31,21 5x2 K: [Bandera("acto", 2)]`
            (Some("obra"), Some(at)) => {
                let bad = || format!("{id}: obra `{k}` debe ser `obra x,y anchoxalto CELDA`");
                let mut parts = k.split_whitespace().skip(1);
                let (x, y) = at.split_once(',').and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))).ok_or_else(bad)?;
                let (w, h) = parts.nth(1).and_then(|s| s.split_once('x')).and_then(|(w, h)| Some((w.parse().ok()?, h.parse().ok()?))).ok_or_else(bad)?;
                let cell = match parts.next() {
                    Some("K") => Cell::Casa,
                    Some("Y") => Cell::Templo,
                    Some("#") => Cell::Muro,
                    Some("T") => Cell::Arbol,
                    Some("J") => Cell::Vasija,
                    Some("P") => Cell::Pilar,
                    _ => return Err(bad()),
                };
                let conds: Vec<super::script::Cond> = ron::from_str(v).map_err(|e| format!("{id}: obra: {e}"))?;
                works.push(((x, y, w, h), cell, conds));
            }
            (Some("aviso"), Some(d)) if d.len() == 1 && (b'1'..=b'9').contains(&d.as_bytes()[0]) => {
                notices.insert(d.as_bytes()[0], v.to_string());
            }
            _ => return Err(format!("{id}:{}: clave desconocida `{k}`", n + 1)),
        }
    }
    let rows: Vec<&str> = grid.lines().filter(|l| !l.is_empty()).collect();
    let h = rows.len();
    let w = rows.iter().map(|r| r.chars().count()).max().unwrap_or(0);
    if w == 0 || h == 0 {
        return Err(format!("{id}: cuadrícula vacía"));
    }
    let mut cells = vec![Cell::Muro; w * h];
    let mut start = None;
    let mut spawns = Vec::new();
    let mut pickups = Vec::new();
    for (y, r) in rows.iter().enumerate() {
        for (x, ch) in r.chars().enumerate() {
            cells[y * w + x] = match ch {
                '#' => Cell::Muro,
                '.' => Cell::Suelo,
                '~' => Cell::Agua,
                'o' => Cell::Abismo,
                'J' => Cell::Vasija,
                'P' => Cell::Pilar,
                'K' => Cell::Casa,
                'Y' => Cell::Templo,
                'T' => Cell::Arbol,
                'c' | 'x' | 'e' | 'm' | 'g' | 'q' | 'l' | 'y' | 'r' | 'i' | 'k' | 'd' => Cell::Npc(ch as u8),
                '^' | '&' | '%' => Cell::Trampa(ch as u8),
                '>' => Cell::Lanzador(1),
                'X' => Cell::Altar,
                '(' => Cell::Candado(0),
                ')' => Cell::Candado(1),
                'M' | 'N' | 'Q' => {
                    pickups.push((ch as u8, x, y));
                    Cell::Suelo
                }
                '<' => Cell::Lanzador(-1),
                '@' => {
                    start = Some(tile_center(x, y));
                    Cell::Suelo
                }
                'A'..='H' => Cell::Salida(ch as u8),
                '1'..='9' => Cell::Disparador(ch as u8),
                c if c.is_ascii() && super::foe::FoeKind::from_char(c as u8).is_some() => {
                    spawns.push((c as u8, x, y));
                    Cell::Suelo
                }
                other => return Err(format!("{id}: carácter desconocido `{other}` en ({x},{y})")),
            };
        }
    }
    let z = Zone { id: id.to_string(), name, biome, dungeon, w, h, cells, start, exits, notices, spawns, pickups, guardian: false, presence, works, abierto: None, extra: BTreeMap::new() };
    // toda salida y todo aviso declarados existen en la cuadrícula, y viceversa
    for &l in z.exits.keys() {
        if z.tiles_of(Cell::Salida(l)).is_empty() {
            return Err(format!("{id}: la salida {} no aparece en la cuadrícula", l as char));
        }
    }
    // (una letra sin `salida` es válida: sirve solo como punto de llegada)
    for c in z.cells.iter() {
        if let Cell::Disparador(d) = *c {
            if !z.notices.contains_key(&d) {
                return Err(format!("{id}: el disparador {} no tiene aviso", d as char));
            }
        }
    }
    Ok(z)
}

/// Id de la zona del mundo abierto.
pub const MUNDO: &str = "mundo";

impl Zone {
    /// La zona del mundo abierto (ticket 067): una casilla del mundo es un tile.
    pub fn abierta(m: std::sync::Arc<crate::mundo::Mundo>) -> Zone {
        let n = crate::mundo::LADO as usize;
        let (tx, ty) = m.inicio();
        Zone {
            id: MUNDO.into(),
            name: "México-Tenochtitlan".into(),
            biome: "superficie".into(),
            dungeon: false,
            w: n,
            h: n,
            cells: Vec::new(),
            start: Some(tile_center(tx as usize + 1, ty as usize + 5)),
            exits: BTreeMap::new(),
            notices: BTreeMap::new(),
            spawns: Vec::new(),
            pickups: Vec::new(),
            guardian: false,
            presence: BTreeMap::new(),
            works: Vec::new(),
            abierto: Some(m),
            extra: BTreeMap::new(),
        }
    }

    /// Celda del mundo abierto: el agua y los ríos son agua; troncos, magueyes y casas, árbol o casa; el borde alto
    /// de un risco (más de un escalón sobre un vecino), muro.
    fn celda_abierta(m: &crate::mundo::Mundo, tx: i32, ty: i32) -> Cell {
        use crate::mundo::SUBIDA;
        let c = m.casilla(tx, ty);
        if c.agua() {
            return Cell::Agua;
        }
        if m.obstaculo(tx, ty) {
            return if m.obras.ocupadas.contains(&(tx, ty)) || m.red.ocupadas.contains(&(tx, ty)) { Cell::Casa } else { Cell::Arbol };
        }
        let alto = c.alt as i32;
        if [(1, 0), (-1, 0), (0, 1), (0, -1)].iter().any(|(dx, dy)| alto - m.casilla(tx + dx, ty + dy).alt as i32 > SUBIDA) {
            return Cell::Muro;
        }
        Cell::Suelo
    }

    pub fn at(&self, tx: i32, ty: i32) -> Cell {
        if tx < 0 || ty < 0 || tx as usize >= self.w || ty as usize >= self.h {
            return Cell::Muro;
        }
        if let Some(m) = &self.abierto {
            return self.extra.get(&(tx, ty)).copied().unwrap_or_else(|| Self::celda_abierta(m, tx, ty));
        }
        self.cells[ty as usize * self.w + tx as usize]
    }

    pub fn size_px(&self) -> Vec2 {
        vec2(self.w as f32 * TS, self.h as f32 * TS)
    }

    pub fn tiles_of(&self, c: Cell) -> Vec<(usize, usize)> {
        if self.abierto.is_some() {
            return self.extra.iter().filter(|(_, &v)| v == c).map(|(&(x, y), _)| (x as usize, y as usize)).collect();
        }
        (0..self.h).flat_map(|y| (0..self.w).map(move |x| (x, y))).filter(|&(x, y)| self.cells[y * self.w + x] == c).collect()
    }

    /// Dónde aparece el héroe al llegar por la letra `l`: en el tile de llegada (el primero en orden de lectura),
    /// corrido un tile hacia el suelo vecino que no es salida, para no volver a cruzar de inmediato.
    pub fn arrival(&self, l: u8) -> Option<Vec2> {
        let tiles = self.tiles_of(Cell::Salida(l));
        let &(x, y) = tiles.get(tiles.len() / 2)?;
        for (dx, dy) in [(0, 1), (0, -1), (1, 0), (-1, 0)] {
            let (nx, ny) = (x as i32 + dx, y as i32 + dy);
            if self.at(nx, ny) == Cell::Suelo {
                return Some(tile_center(nx as usize, ny as usize));
            }
        }
        Some(tile_center(x, y))
    }

    /// Celda bajo el centro de los pies.
    pub fn set(&mut self, tx: usize, ty: usize, c: Cell) {
        if self.abierto.is_some() {
            self.extra.insert((tx as i32, ty as i32), c);
        } else if tx < self.w && ty < self.h {
            self.cells[ty * self.w + tx] = c;
        }
    }

    pub fn cell_under(&self, feet_pos: Vec2) -> Cell {
        let c = feet_pos + FEET / 2.0;
        self.at((c.x / TS).floor() as i32, (c.y / TS).floor() as i32)
    }
}

impl Grid for Zone {
    fn solid(&self, tx: i32, ty: i32) -> bool {
        matches!(self.at(tx, ty), Cell::Muro | Cell::Casa | Cell::Templo | Cell::Agua | Cell::Vasija | Cell::Pilar | Cell::Arbol | Cell::Npc(_) | Cell::Lanzador(_) | Cell::Altar | Cell::Candado(_))
    }
    fn pit(&self, tx: i32, ty: i32) -> bool {
        self.at(tx, ty) == Cell::Abismo
    }
}

/// Transición con fundido entre zonas: se oscurece, cambia de zona y se aclara.
#[derive(Clone, Debug, PartialEq)]
pub enum Fade {
    Ninguno,
    /// Oscureciendo hacia (zona, letra de llegada).
    Sale(f32, String, u8),
    Entra(f32),
}

pub const FADE_TIME: f32 = 0.25;

impl Fade {
    /// Avanza el fundido. Devuelve `Some((zona, letra))` en el cuadro en que hay que cambiar de zona.
    pub fn step(&mut self, dt: f32) -> Option<(String, u8)> {
        match self {
            Fade::Ninguno => None,
            Fade::Sale(t, z, l) => {
                *t += dt;
                if *t >= FADE_TIME {
                    let out = (z.clone(), *l);
                    *self = Fade::Entra(0.0);
                    Some(out)
                } else {
                    None
                }
            }
            Fade::Entra(t) => {
                *t += dt;
                if *t >= FADE_TIME {
                    *self = Fade::Ninguno;
                }
                None
            }
        }
    }

    /// Opacidad del negro (0 = nada, 1 = pantalla negra).
    pub fn alpha(&self) -> f32 {
        match self {
            Fade::Ninguno => 0.0,
            Fade::Sale(t, ..) => (t / FADE_TIME).min(1.0),
            Fade::Entra(t) => 1.0 - (t / FADE_TIME).min(1.0),
        }
    }

    /// Durante el fundido el héroe no se mueve.
    pub fn busy(&self) -> bool {
        *self != Fade::Ninguno
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_included_map_loads() {
        for (id, _) in ZONAS {
            let z = load(id).unwrap_or_else(|e| panic!("{e}"));
            assert!(z.w > 0 && z.h > 0);
        }
        assert!(load("no-existe").is_err());
    }

    #[test]
    fn unknown_characters_and_keys_are_rejected() {
        assert!(parse("x", "nombre: X\n---\n#.?#\n").unwrap_err().contains("desconocido"));
        assert!(parse("x", "color: rojo\n---\n#..#\n").unwrap_err().contains("clave"));
        assert!(parse("x", "nombre: X\n#..#\n").unwrap_err().contains("---"));
        assert!(parse("x", "salida A: y/B\n---\n#..#\n").unwrap_err().contains("no aparece"));
        assert!(parse("x", "---\n#.1#\n").unwrap_err().contains("aviso"));
    }

    #[test]
    fn the_zone_graph_is_consistent() {
        // cada salida apunta a una zona existente y a una letra que está en su cuadrícula
        for (id, _) in ZONAS {
            let z = load(id).unwrap();
            for (l, (to, at)) in &z.exits {
                // "mictlan" es la entrada a la mazmorra generada (ticket 040) y "mundo", el mundo abierto (067): no son
                // zonas de archivo
                if to == "mictlan" || to == MUNDO {
                    continue;
                }
                let dest = load(to).unwrap_or_else(|_| panic!("{id}: salida {} a zona inexistente {to}", *l as char));
                assert!(dest.arrival(*at).is_some(), "{id}: la salida {} llega a {to}/{}, que no existe", *l as char, *at as char);
                let p = dest.arrival(*at).unwrap();
                assert_eq!(dest.cell_under(p), Cell::Suelo, "{to}: la llegada {} cae fuera del suelo", *at as char);
            }
        }
    }

    #[test]
    fn the_fade_switches_zone_exactly_once_at_full_black() {
        let mut f = Fade::Sale(0.0, "patio".into(), b'A');
        let mut switched = 0;
        let mut peak = 0.0f32;
        for _ in 0..60 {
            peak = peak.max(f.alpha());
            if let Some((z, l)) = f.step(1.0 / 60.0) {
                assert_eq!((z.as_str(), l), ("patio", b'A'));
                switched += 1;
                assert!(f.alpha() > 0.99, "cambia con la pantalla negra");
            }
        }
        assert_eq!(switched, 1);
        assert!(peak > 0.9);
        assert_eq!(f, Fade::Ninguno, "termina aclarado");
    }
}
