//! Búsqueda de ruta A* sobre la cuadrícula (tickets 033 y 045, decisiones D4/D5 de
//! `docs/definiciones/rpg-cenital.md`). Lo usan los enemigos y, después, los compañeros.
//!
//! 8 direcciones sin cortar esquinas (una diagonal solo pasa si sus dos lados están libres), costo 10 recto y
//! 14 en diagonal, heurística octil. Se limita el número de nodos explorados para que nunca cueste un cuadro.

use std::cmp::Reverse;
use std::collections::{BinaryHeap, HashMap};

use super::motion::Grid;

pub type Tile = (i32, i32);

/// Pisable a pie: ni sólido ni abismo.
pub fn walkable(g: &impl Grid, t: Tile) -> bool {
    !g.solid(t.0, t.1) && !g.pit(t.0, t.1)
}

fn octile(a: Tile, b: Tile) -> i32 {
    let (dx, dy) = ((a.0 - b.0).abs(), (a.1 - b.1).abs());
    10 * dx.max(dy) + 4 * dx.min(dy)
}

/// Ruta de `from` a `to` (sin incluir `from`), o `None` si no hay o se pasa de `max_nodes` explorados.
/// `pass(t)` dice qué tiles se pueden pisar (a pie: `walkable`; los voladores también cruzan abismos y agua).
pub fn astar(pass: &dyn Fn(Tile) -> bool, from: Tile, to: Tile, max_nodes: usize) -> Option<Vec<Tile>> {
    if !pass(to) && from != to {
        return None;
    }
    astar_steps(&|_, b| pass(b), from, to, max_nodes)
}

/// Como [`astar`], pero `step(a, b)` decide si se puede ir de `a` a su vecina `b` (ticket 061: en el mundo abierto
/// importa la diferencia de altura entre casillas, no solo la casilla destino).
pub fn astar_steps(step: &dyn Fn(Tile, Tile) -> bool, from: Tile, to: Tile, max_nodes: usize) -> Option<Vec<Tile>> {
    if from == to {
        return Some(Vec::new());
    }
    let mut open = BinaryHeap::new();
    let mut came: HashMap<Tile, Tile> = HashMap::new();
    let mut cost: HashMap<Tile, i32> = HashMap::new();
    cost.insert(from, 0);
    open.push(Reverse((octile(from, to), 0, from)));
    let mut explored = 0;
    while let Some(Reverse((_, g, cur))) = open.pop() {
        if cur == to {
            let mut path = vec![cur];
            let mut c = cur;
            while let Some(&p) = came.get(&c) {
                if p == from {
                    break;
                }
                path.push(p);
                c = p;
            }
            path.reverse();
            return Some(path);
        }
        if g > *cost.get(&cur).unwrap_or(&i32::MAX) {
            continue;
        }
        explored += 1;
        if explored > max_nodes {
            return None;
        }
        for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
            let n = (cur.0 + dx, cur.1 + dy);
            if !step(cur, n) {
                continue;
            }
            // sin cortar esquinas
            if dx != 0 && dy != 0 && (!step(cur, (cur.0 + dx, cur.1)) || !step(cur, (cur.0, cur.1 + dy))) {
                continue;
            }
            let ng = g + if dx != 0 && dy != 0 { 14 } else { 10 };
            if ng < *cost.get(&n).unwrap_or(&i32::MAX) {
                cost.insert(n, ng);
                came.insert(n, cur);
                open.push(Reverse((ng + octile(n, to), ng, n)));
            }
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    struct M(Vec<&'static str>);
    impl Grid for M {
        fn solid(&self, x: i32, y: i32) -> bool {
            y < 0 || x < 0 || y as usize >= self.0.len() || x as usize >= self.0[0].len() || self.0[y as usize].as_bytes()[x as usize] == b'#'
        }
        fn pit(&self, x: i32, y: i32) -> bool {
            !self.solid(x, y) && self.0[y as usize].as_bytes()[x as usize] == b'o'
        }
    }

    #[test]
    fn finds_a_route_around_walls_when_one_exists() {
        let m = M(vec!["#########", "#...#...#", "#.#.#.#.#", "#.#...#.#", "#########"]);
        let p = astar(&|t| walkable(&m, t), (1, 1), (7, 1), 500).expect("hay ruta");
        assert_eq!(*p.last().unwrap(), (7, 1));
        // cada paso es a un vecino pisable y no corta esquinas
        let mut prev = (1, 1);
        for &t in &p {
            assert!(walkable(&m, t));
            let (dx, dy) = (t.0 - prev.0, t.1 - prev.1);
            assert!(dx.abs() <= 1 && dy.abs() <= 1);
            if dx != 0 && dy != 0 {
                assert!(walkable(&m, (prev.0 + dx, prev.1)) && walkable(&m, (prev.0, prev.1 + dy)));
            }
            prev = t;
        }
    }

    #[test]
    fn returns_none_when_the_goal_is_walled_off_or_across_a_pit() {
        let m = M(vec!["#######", "#..#..#", "#..#..#", "#######"]);
        assert!(astar(&|t| walkable(&m, t), (1, 1), (5, 1), 500).is_none());
        let pit = M(vec!["#######", "#..o..#", "#..o..#", "#######"]);
        assert!(astar(&|t| walkable(&pit, t), (1, 1), (5, 1), 500).is_none(), "a pie no se cruza el abismo");
        assert!(astar(&|t| !pit.solid(t.0, t.1), (1, 1), (5, 1), 500).is_some(), "volando sí");
        assert_eq!(astar(&|t| walkable(&m, t), (1, 1), (1, 1), 10), Some(vec![]));
    }

    #[test]
    fn diagonal_routes_are_as_short_as_possible() {
        let m = M(vec!["########", "#......#", "#......#", "#......#", "#......#", "########"]);
        let p = astar(&|t| walkable(&m, t), (1, 1), (4, 4), 500).unwrap();
        assert_eq!(p.len(), 3, "tres pasos en diagonal");
    }
}
