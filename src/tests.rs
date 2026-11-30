//! Pruebas de la lógica pura (no requieren ventana ni GPU): `cargo test`.

use crate::boons::StatMods;
use crate::font;
use crate::game::{compute_stats, xp_needed};
use crate::items::*;
use crate::level::{self, SpawnKind, EMPTY, PLAT, SOLID, TS};
use crate::skills::{Skill, SkillTree};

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
fn all_nine_set_pieces_are_in_chests_once() {
    let l = level::build();
    let mut found = [[0; 4]; 3];
    for s in &l.spawns {
        if let SpawnKind::Chest(slot, set) = s.kind {
            found[slot as usize][set as usize] += 1;
        }
    }
    for slot in SLOTS {
        assert_eq!(found[slot as usize][Set::Quetzal as usize], 0, "la pieza base no debe estar en cofres");
        for set in [Set::Viento, Set::Fuego, Set::Jade] {
            assert_eq!(found[slot as usize][set as usize], 1, "{} debe aparecer exactamente una vez", item_name(slot, set));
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

// ------------------------------------------------------------ build

#[test]
fn base_stats() {
    let s = compute_stats(&Equip::default(), &SkillTree::default(), &StatMods::default());
    assert_eq!(s.max_hp, 5);
    assert_eq!(s.melee_dmg, 3);
    assert_eq!(s.air_jumps, 0);
    assert!(!s.shield && !s.glide && !s.hp_regen);
}

#[test]
fn jade_full_set_gives_shield_regen_and_hp() {
    let eq = Equip { head: Set::Jade, cape: Set::Jade, weapon: Set::Jade };
    let s = compute_stats(&eq, &SkillTree::default(), &StatMods::default());
    assert_eq!(s.max_hp, 7);
    assert!(s.shield, "3 piezas de jade dan escudo sin la habilidad");
    assert_eq!(s.shield_cd, 4.0);
    assert!(s.hp_regen);
    assert!((s.armor - 0.25).abs() < 1e-6);
    assert_eq!(s.melee_range, 32.0);
}

#[test]
fn wind_set_and_double_jump_stack() {
    let eq = Equip { head: Set::Viento, cape: Set::Viento, weapon: Set::Quetzal };
    let mut sk = SkillTree::default();
    sk.owned[0][0] = true; // Doble salto
    let s = compute_stats(&eq, &sk, &StatMods::default());
    assert_eq!(s.air_jumps, 2);
    assert!(s.glide);
    assert!(!s.dash_gust, "el vendaval al esquivar requiere 3 piezas");
    let eq3 = Equip { weapon: Set::Viento, ..eq };
    let s3 = compute_stats(&eq3, &sk, &StatMods::default());
    assert!(s3.dash_gust);
}

#[test]
fn fire_build_damage() {
    let eq = Equip { head: Set::Fuego, cape: Set::Fuego, weapon: Set::Fuego };
    let mut sk = SkillTree::default();
    sk.owned[1][0] = true; // Filo ardiente
    let s = compute_stats(&eq, &sk, &StatMods::default());
    // arma 2 + filo 1 + yelmo 1
    assert_eq!(s.melee_dmg, 4);
    assert!(s.melee_burn);
    assert_eq!(s.burn_mult, 2);
    assert_eq!(s.fire_cost, 10.0);
    // base 3 + set 1 + yelmo 1
    assert_eq!(s.fire_dmg, 5);
}

#[test]
fn blessings_change_real_stats() {
    use crate::boons::{BoonId, Build, Owned, Rarity};
    let mut b = Build::default();
    b.add(Owned { id: BoonId::PielDeJade, rarity: Rarity::Comun }, 1);
    b.add(Owned { id: BoonId::Granizo, rarity: Rarity::Comun }, 1);
    let base = compute_stats(&Equip::default(), &SkillTree::default(), &StatMods::default());
    let s = compute_stats(&Equip::default(), &SkillTree::default(), &b.stat_mods(1));
    assert_eq!(s.max_hp, base.max_hp + 2);
    assert_eq!(s.melee_dmg, base.melee_dmg + 1);
    b.add(Owned { id: BoonId::EspejoHumeante, rarity: Rarity::Epica }, 1);
    let s = compute_stats(&Equip::default(), &SkillTree::default(), &b.stat_mods(1));
    assert_eq!(s.melee_dmg, ((base.melee_dmg + 1) as f32 * 1.6).round() as i32);
}

// ------------------------------------------------------------ inventario y árbol

#[test]
fn inventory_cycle_skips_missing_items() {
    let mut inv = Inventory::default();
    assert_eq!(inv.cycle(Slot::Arma, Set::Quetzal, 1), Set::Quetzal, "sin piezas extra no cambia");
    inv.add(Slot::Arma, Set::Jade);
    assert_eq!(inv.cycle(Slot::Arma, Set::Quetzal, 1), Set::Jade);
    assert_eq!(inv.cycle(Slot::Arma, Set::Jade, 1), Set::Quetzal);
    assert_eq!(inv.cycle(Slot::Arma, Set::Quetzal, -1), Set::Jade);
}

#[test]
fn skill_tree_requires_previous_node() {
    let mut sk = SkillTree::default();
    assert!(sk.can_buy(0, 0));
    assert!(!sk.can_buy(0, 1));
    sk.owned[0][0] = true;
    assert!(sk.can_buy(0, 1));
    assert!(!sk.can_buy(0, 0), "no se compra dos veces");
    assert!(sk.has(Skill::DobleSalto));
    assert_eq!(Skill::Renacer.pos(), (2, 3));
    assert_eq!(sk.total(), 1);
}

#[test]
fn xp_curve_grows() {
    assert!(xp_needed(2) > xp_needed(1));
}

// ------------------------------------------------------------ fuente

#[test]
fn wrap_respects_width() {
    let lines = font::wrap("Las plumas de Quetzalcóatl te permiten saltar otra vez en el aire.", 20);
    assert!(lines.len() > 1);
    for l in &lines {
        assert!(l.chars().count() <= 20, "línea demasiado larga: {l}");
    }
    assert_eq!(font::text_width("ABC", 1.0), 11.0);
}
