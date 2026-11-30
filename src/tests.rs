//! Pruebas de la lógica pura (no requieren ventana ni GPU): `cargo test`.

use crate::boons::StatMods;
use crate::font;
use crate::game::compute_stats;
use crate::items::*;
use crate::level::{self, SpawnKind, EMPTY, PLAT, SOLID, TS};

// ------------------------------------------------------------ nivel

fn ground_top(l: &level::Level, x: i32) -> Option<i32> {
    // fila superior del bloque sólido que llega hasta el fondo del mapa
    let mut top = None;
    for y in (0..l.h as i32).rev() {
        if l.get(x, y) == SOLID {
            top = Some(y);
        } else {
            break;
        }
    }
    top
}

#[test]
fn level_pits_are_jumpable() {
    // Sin habilidades, el salto cubre ~3.7 tiles: ningún hueco sin piso ni plataforma puede medir más de 3.
    let l = level::build();
    let mut run = 0;
    for x in 0..l.w as i32 {
        let has_floor = ground_top(&l, x).is_some() || (0..l.h as i32).any(|y| l.get(x, y) == PLAT);
        if has_floor {
            run = 0;
        } else {
            run += 1;
            assert!(run <= 3, "hueco de más de 3 tiles terminando en la columna {x}");
        }
    }
}

#[test]
fn level_steps_are_climbable() {
    // El salto alcanza ~51 px: ningún escalón de suelo puede subir más de 2 tiles.
    let l = level::build();
    for x in 0..l.w as i32 - 1 {
        if let (Some(a), Some(b)) = (ground_top(&l, x), ground_top(&l, x + 1)) {
            assert!(a - b <= 2, "escalón de subida de {} tiles en la columna {}", a - b, x + 1);
            assert!(b - a <= 2, "escalón de subida de {} tiles en la columna {x} (yendo a la izquierda)", b - a);
        }
    }
}

#[test]
fn grounded_spawns_stand_on_something() {
    let l = level::build();
    for s in &l.spawns {
        let tx = (s.x / TS).floor() as i32;
        let ty_in = (s.y / TS).floor() as i32 - 1; // tile que ocupa el objeto
        let below = l.get(tx, ty_in + 1);
        assert_eq!(l.get(tx, ty_in), EMPTY, "{:?} incrustado en un tile en ({tx},{ty_in})", s.kind);
        match s.kind {
            SpawnKind::Bat | SpawnKind::Tzitzimitl | SpawnKind::Eagle => {}
            _ => assert!(below == SOLID || below == PLAT, "{:?} flotando en ({tx},{ty_in})", s.kind),
        }
    }
}

#[test]
fn level_has_four_feathers_and_boss_after_last_altar() {
    let l = level::build();
    let feathers = l.spawns.iter().filter(|s| matches!(s.kind, SpawnKind::Feather)).count();
    assert_eq!(feathers, 4);
    let last_altar = l.spawns.iter().filter(|s| matches!(s.kind, SpawnKind::Altar)).map(|s| s.x).fold(0.0, f32::max);
    let boss = l.spawns.iter().find(|s| matches!(s.kind, SpawnKind::Boss)).expect("falta el jefe");
    let gate = l.gate_x as f32 * TS;
    assert!(last_altar < gate && gate < boss.x, "el altar final debe quedar antes de la puerta de la arena");
}

#[test]
fn ambushes_are_sane() {
    let l = level::build();
    assert_eq!(l.ambushes.len(), 3);
    for a in &l.ambushes {
        assert!(a.x1 > a.x0 + 8, "arena de emboscada demasiado angosta");
        assert!(a.x1 < l.gate_x, "la emboscada no debe tocar la arena del jefe");
        // el interior tiene piso para pelear
        for x in a.x0 + 1..a.x1 {
            assert!(ground_top(&l, x as i32).is_some(), "hueco dentro de la emboscada en la columna {x}");
        }
        for wave in &a.waves {
            assert!(!wave.is_empty());
            for s in wave {
                let tx = (s.x / TS) as usize;
                assert!(tx > a.x0 && tx < a.x1, "enemigo de oleada fuera de la arena: {:?} en {tx}", s.kind);
                let ty = (s.y / TS) as i32 - 1;
                assert_eq!(l.get(tx as i32, ty), EMPTY, "{:?} aparece dentro de un bloque", s.kind);
            }
        }
    }
}

#[test]
fn gate_opens_and_closes() {
    let mut l = level::build();
    let gx = l.gate_x as i32;
    assert_eq!(l.get(gx, 5), EMPTY);
    l.set_gate(true);
    assert_eq!(l.get(gx, 5), SOLID);
    l.set_gate(false);
    assert_eq!(l.get(gx, 5), EMPTY);
}

// ------------------------------------------------------------ build (ticket 006)

fn stats(eq: Equip) -> crate::game::Stats {
    compute_stats(&eq, &StatMods::default())
}

#[test]
fn base_stats() {
    let s = stats(Equip::default());
    assert_eq!(s.max_hp, 5);
    assert_eq!(s.melee_dmg, 3);
    assert_eq!(s.air_jumps, 0);
    assert!(!s.shield);
}

#[test]
fn head_and_cape_are_cosmetic() {
    // decisión P1: cabeza y capa no cambian ninguna estadística
    let base = format!("{:?}", stats(Equip::default()));
    for head in SETS {
        for cape in SETS {
            let s = stats(Equip { head, cape, weapon: Set::Quetzal });
            assert_eq!(format!("{s:?}"), base, "cabeza {head:?} / capa {cape:?} cambió las estadísticas");
        }
    }
}

#[test]
fn sacred_weapons_keep_their_behavior() {
    let w = |weapon| stats(Equip { weapon, ..Equip::default() });
    assert_eq!((w(Set::Quetzal).melee_dmg, w(Set::Quetzal).melee_range), (3, 20.0));
    assert_eq!((w(Set::Viento).melee_dmg, w(Set::Viento).melee_range), (1, 16.0));
    assert!(w(Set::Fuego).melee_burn && w(Set::Fuego).melee_dmg == 2);
    assert_eq!(w(Set::Jade).melee_range, 32.0);
    assert!(w(Set::Jade).lifesteal > 0.0);
}

#[test]
fn blessings_change_real_stats() {
    use crate::boons::{BoonId, Build, Owned, Rarity};
    let mut b = Build::default();
    b.add(Owned { id: BoonId::PielDeJade, rarity: Rarity::Comun }, 1);
    b.add(Owned { id: BoonId::Granizo, rarity: Rarity::Comun }, 1);
    b.add(Owned { id: BoonId::DobleSalto, rarity: Rarity::Comun }, 1);
    let base = stats(Equip::default());
    let s = compute_stats(&Equip::default(), &b.stat_mods(1));
    assert_eq!(s.max_hp, base.max_hp + 2);
    assert_eq!(s.melee_dmg, base.melee_dmg + 1);
    assert_eq!(s.air_jumps, 1);
    b.add(Owned { id: BoonId::EspejoHumeante, rarity: Rarity::Epica }, 1);
    let s = compute_stats(&Equip::default(), &b.stat_mods(1));
    assert_eq!(s.melee_dmg, ((base.melee_dmg + 1) as f32 * 1.6).round() as i32);
}

// ------------------------------------------------------------ prólogo (ticket 006)

#[test]
fn prologue_is_short_traversable_and_ends_at_a_door() {
    let l = level::build_prologue();
    assert!(l.w < 130, "el prólogo es corto");
    assert_eq!(l.ambushes.len(), 1, "una sola emboscada de práctica");
    assert!(!l.spawns.iter().any(|s| matches!(s.kind, SpawnKind::Boss)), "sin jefe");
    let signs = l.spawns.iter().filter(|s| matches!(s.kind, SpawnKind::Sign(_))).count();
    assert_eq!(signs, level::PROLOGUE_SIGNS.len());
    let ex = level::PROLOGUE_EXIT_X as i32;
    assert!(ground_top(&l, ex).is_some() && l.get(ex, 8) == EMPTY, "la puerta final tiene piso");
    let mut run = 0;
    for x in 0..l.w as i32 {
        let floor = ground_top(&l, x).is_some() || (0..l.h as i32).any(|y| l.get(x, y) == PLAT);
        run = if floor { 0 } else { run + 1 };
        assert!(run <= 3, "hueco > 3 en la columna {x}");
        if x + 1 >= l.w as i32 {
            continue; // fuera del mapa todo cuenta como pared
        }
        if let (Some(a), Some(b)) = (ground_top(&l, x), ground_top(&l, x + 1)) {
            assert!((a - b).abs() <= 2, "escalón > 2 en la columna {x}");
        }
    }
    for s in &l.spawns {
        let tx = (s.x / TS) as i32;
        let ty = (s.y / TS) as i32 - 1;
        assert_eq!(l.get(tx, ty), EMPTY, "{:?} dentro de un bloque", s.kind);
    }
}

// ------------------------------------------------------------ inventario y árbol

// ------------------------------------------------------------ fuente

#[test]
fn wrap_respects_width() {
    let lines = font::wrap("Las plumas de Quetzalcóatl te permiten saltar otra vez en el aire.", 20);
    assert!(lines.len() > 1);
    // desde el ticket 016 la fuente es proporcional: el límite es de ancho (20 × ADVANCE), no de letras
    for l in &lines {
        assert!(font::text_width(l, 1.0) <= 20.0 * font::ADVANCE, "línea demasiado larga: {l}");
    }
    assert!(font::text_width("ABC", 1.0) > 0.0);
}
