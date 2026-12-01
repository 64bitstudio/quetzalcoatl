//! Pruebas de la historia de punta a punta (tickets 051–053): un piloto en modo dios juega cada acto con
//! decisiones dadas y se comprueba que las misiones, escenas y banderas llegan a donde deben.

use std::collections::VecDeque;

use macroquad::prelude::*;

use super::motion::{Facing, TS};
use super::rooms;
use super::scene::Disparador;
use super::world::{Input, World, FEET};
use super::zone::{self, Cell};

/// Lleva escenas y diálogos hasta que terminan, eligiendo las opciones de `choices` en orden.
pub fn drive(w: &mut World, choices: &mut VecDeque<usize>) {
    drive_with(w, &mut |_: &[String]| choices.pop_front().expect("una decisión sin elegir en la prueba"));
}

/// Como `drive`, pero elige la opción visible que contiene cada texto, en orden.
pub fn drive_text(w: &mut World, texts: &mut VecDeque<&str>) {
    drive_with(w, &mut |opts: &[String]| {
        let t = texts.pop_front().expect("una decisión sin elegir en la prueba");
        opts.iter().position(|o| o.contains(t)).unwrap_or_else(|| panic!("no hay opción con «{t}»: {opts:?}"))
    });
}

fn drive_with(w: &mut World, pick_of: &mut dyn FnMut(&[String]) -> usize) {
    for _ in 0..60 * 600 {
        if let Some(conv) = w.talk {
            if w.with_facts(|f| conv.choosing(f)) {
                let opts: Vec<String> = w.with_facts(|f| conv.options(f)).iter().map(|(_, o)| o.texto.clone()).collect();
                let pick = pick_of(&opts);
                while w.talk.unwrap().cursor != pick {
                    w.update(1.0 / 60.0, Input { nav_down: true, ..Default::default() });
                }
            }
            w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
        } else if w.scene.is_some() {
            w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
        } else {
            return;
        }
    }
    panic!("la escena o el diálogo no terminó");
}

/// Se para debajo del habitante `letter` mirándolo y le habla.
pub fn talk_to(w: &mut World, letter: u8, choices: &mut VecDeque<usize>) {
    let (_, p) = w.npcs().into_iter().find(|n| n.0 == letter).unwrap_or_else(|| panic!("{} no está en {}", letter as char, w.zone.id));
    w.hero.pos = p + vec2(0.0, TS) - FEET / 2.0;
    w.hero.facing = Facing::Arriba;
    w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
    drive(w, choices);
}

/// Pisa el disparador `d` de la zona.
pub fn step_on(w: &mut World, d: u8) {
    let t = w.zone.tiles_of(Cell::Disparador(b'0' + d))[0];
    w.hero.pos = zone::tile_center(t.0, t.1);
    w.update(1.0 / 60.0, Input::default());
}

/// Entra a una zona y deja correr la escena de llegada, si hay.
pub fn go_to(w: &mut World, zone: &str, at: u8, choices: &mut VecDeque<usize>) {
    w.enter(zone, at);
    drive(w, choices);
}

/// Baja al nivel y vence a su guardián en modo dios; luego deja correr la escena de la victoria.
pub fn beat_level(w: &mut World, level: u8, choices: &mut VecDeque<usize>) {
    w.enter_dungeon(level);
    let d = w.delve.as_ref().unwrap().d.clone();
    w.enter(&rooms::room_id(level, d.guardian), b'A');
    w.traps.clear();
    let mut frames = 0u32;
    while !w.dungeons.get(&level).is_some_and(|m| m.superada) && frames < 60 * 600 {
        w.hero.hp = w.hero.max_hp;
        if w.scene.is_some() || w.talk.is_some() {
            drive(w, choices);
            continue;
        }
        let i = w.auto_fight(frames);
        w.update(1.0 / 60.0, i);
        frames += 1;
    }
    assert!(w.dungeons[&level].superada, "nivel {level}: el piloto no venció al guardián");
    settle(w, &mut |w| drive(w, choices));
}

/// Unos cuadros quietos para que las misiones avancen y arranquen sus escenas, llevándolas con `go`.
pub fn settle(w: &mut World, go: &mut dyn FnMut(&mut World)) {
    for _ in 0..6 {
        go(w);
        w.update(1.0 / 60.0, Input::default());
    }
    go(w);
}

/// Baja al nivel y vence a su guardián; las decisiones de las escenas que se abran se eligen por texto.
pub fn beat_level_text(w: &mut World, level: u8, texts: &mut VecDeque<&str>) {
    let mut none = VecDeque::new();
    w.enter_dungeon(level);
    let d = w.delve.as_ref().unwrap().d.clone();
    w.enter(&rooms::room_id(level, d.guardian), b'A');
    w.traps.clear();
    let mut frames = 0u32;
    while !w.dungeons.get(&level).is_some_and(|m| m.superada) && frames < 60 * 600 {
        w.hero.hp = w.hero.max_hp;
        if w.scene.is_some() || w.talk.is_some() {
            drive(w, &mut none);
            continue;
        }
        let i = w.auto_fight(frames);
        w.update(1.0 / 60.0, i);
        frames += 1;
    }
    assert!(w.dungeons[&level].superada, "nivel {level}: el piloto no venció al guardián");
    settle(w, &mut |w| drive_text(w, texts));
}

pub fn god(w: &mut World) {
    w.hero.boons.vida = 9999;
    w.hero.recompute();
    w.hero.hp = w.hero.max_hp;
}

/// Acto 1 con unas decisiones dadas: (trato, espejo, Cihuacóatl).
pub fn play_act1(trato: usize, espejo: usize, cihua: usize) -> World {
    let mut w = World::new();
    god(&mut w);
    let mut no = VecDeque::new();
    assert!(w.try_trigger(&Disparador::Inicio));
    drive(&mut w, &mut no);
    assert_eq!(w.quests["camino"].paso, "tollan", "la escena de inicio abre la misión");
    // Tamoanchan: Cihuacóatl (c01) y su pregunta del trato (c08)
    talk_to(&mut w, b'c', &mut no);
    talk_to(&mut w, b'c', &mut VecDeque::from([trato]));
    assert_eq!(w.flags.get("trato_mictlan"), Some(&(trato as i32 + 1)));
    // Tollan: llegada y espejo
    go_to(&mut w, "tollan", b'A', &mut no);
    assert!(w.seen_scenes.contains("llegada_tollan"));
    step_on(&mut w, 1);
    drive(&mut w, &mut VecDeque::from([espejo]));
    assert_eq!(w.flags.get("espejo_destino"), Some(&(espejo as i32 + 1)));
    w.update(1.0 / 60.0, Input::default());
    assert_eq!(w.quests["camino"].paso, "tlalocan");
    // Cihuacóatl ya no está en Tamoanchan: está en Tlalocan
    go_to(&mut w, "tamoanchan", b'C', &mut no);
    assert!(!w.npcs().iter().any(|n| n.0 == b'c'), "Cihuacóatl se fue de Tamoanchan");
    go_to(&mut w, "tlalocan", b'A', &mut no);
    assert!(w.seen_scenes.contains("llegada_tlalocan"));
    talk_to(&mut w, b'c', &mut VecDeque::from([cihua]));
    w.update(1.0 / 60.0, Input::default());
    assert_eq!(w.quests["camino"].paso, "bajar");
    // el Mictlán: niveles 1–3
    for level in 1..=3 {
        god(&mut w);
        beat_level(&mut w, level, &mut no);
    }
    w.update(1.0 / 60.0, Input::default());
    w
}

#[test]
fn act_one_plays_from_start_to_end_and_each_decision_has_consequences() {
    // respeto, guardar el espejo, Cihuacóatl baja con el grupo
    let a = play_act1(0, 1, 0);
    assert!(a.quests["camino"].terminada, "misión principal cumplida");
    assert_eq!(a.flags.get("acto"), Some(&2));
    assert!(a.seen_scenes.contains("fin_acto1_guardado") && !a.seen_scenes.contains("fin_acto1_roto"));
    assert!(a.party.members.iter().any(|m| m.kind == super::party::AllyKind::Cihuacoatl), "Cihuacóatl en el grupo");
    // arrebatar, romper el espejo, Cihuacóatl vuelve a Tamoanchan
    let b = play_act1(1, 0, 1);
    assert!(b.quests["camino"].terminada);
    assert!(b.seen_scenes.contains("fin_acto1_roto") && !b.seen_scenes.contains("fin_acto1_guardado"));
    assert!(!b.party.members.iter().any(|m| m.kind == super::party::AllyKind::Cihuacoatl), "Cihuacóatl no baja");
    assert!(b.hero.inv.count("atole") >= 3, "el atole de Cihuacóatl");
    // consecuencias en diálogos: Xólotl comenta el espejo de forma distinta
    let pick = |w: &World| w.with_facts(|f| super::script::pick("xolotl", f)).map(|(i, _)| super::script::script().dialogos[i].id.clone());
    let mut a2 = a;
    let mut b2 = b;
    for w in [&mut a2, &mut b2] {
        for d in ["x01", "x02", "x03", "x04", "x05", "x06", "x07"] {
            w.seen_dialogs.insert(d.into());
        }
    }
    assert_eq!(pick(&a2).as_deref(), Some("x09"));
    assert_eq!(pick(&b2).as_deref(), Some("x08"));
    // y en Tamoanchan, Cihuacóatl solo está si volvió
    b2.enter("tamoanchan", b'C');
    assert!(b2.npcs().iter().any(|n| n.0 == b'c'));
}

#[test]
fn every_surface_region_is_fully_walkable_from_its_entrances() {
    for id in ["tamoanchan", "tollan", "tlalocan", "teotihuacan"] {
        let z = zone::load(id).unwrap();
        let walk = |x: usize, y: usize| !super::motion::Grid::solid(&z, x as i32, y as i32) && !super::motion::Grid::pit(&z, x as i32, y as i32);
        let starts: Vec<(usize, usize)> = (b'A'..=b'H').flat_map(|l| z.tiles_of(Cell::Salida(l))).collect();
        assert!(!starts.is_empty(), "{id}: sin entradas");
        let mut seen = vec![false; z.w * z.h];
        let mut stack = vec![starts[0]];
        while let Some((x, y)) = stack.pop() {
            if x >= z.w || y >= z.h || seen[y * z.w + x] || !walk(x, y) {
                continue;
            }
            seen[y * z.w + x] = true;
            stack.extend([(x + 1, y), (x.wrapping_sub(1), y), (x, y + 1), (x, y.wrapping_sub(1))]);
        }
        for y in 0..z.h {
            for x in 0..z.w {
                assert!(!walk(x, y) || seen[y * z.w + x], "{id}: el tile ({x},{y}) no se alcanza");
            }
        }
    }
}

/// Vence a todos los enemigos de la zona actual en modo dios.
pub fn clear_zone(w: &mut World) {
    let mut frames = 0u32;
    while w.foes.iter().any(|f| f.alive() && f.kind != super::foe::FoeKind::Muneco) && frames < 60 * 600 {
        w.hero.hp = w.hero.max_hp;
        let i = w.auto_fight(frames);
        w.update(1.0 / 60.0, i);
        frames += 1;
    }
    assert!(!w.foes.iter().any(|f| f.alive()), "{}: quedan enemigos", w.zone.id);
}

/// Acto 2 desde un acto 1 terminado, con las decisiones (guerrero águila, tzitzimime).
fn play_act2(mut w: World, aguila: usize, itz: usize) -> World {
    let mut no = VecDeque::new();
    assert_eq!(w.quests["quinto_sol"].paso, "teotihuacan", "el acto 1 abre la misión del acto 2");
    go_to(&mut w, "tamoanchan", b'F', &mut no);
    go_to(&mut w, "teotihuacan", b'A', &mut no);
    assert!(w.seen_scenes.contains("llegada_teotihuacan"));
    w.update(1.0 / 60.0, Input::default());
    assert_eq!(w.quests["quinto_sol"].paso, "hoguera");
    god(&mut w);
    clear_zone(&mut w);
    w.update(1.0 / 60.0, Input::default());
    assert_eq!(w.quests["quinto_sol"].paso, "aguila");
    talk_to(&mut w, b'g', &mut VecDeque::from([aguila]));
    drive(&mut w, &mut no);
    w.update(1.0 / 60.0, Input::default());
    drive(&mut w, &mut no);
    assert_eq!(w.quests["quinto_sol"].paso, "bajar");
    for level in 4..=6 {
        god(&mut w);
        let mut ch = if level == 6 { VecDeque::from([itz]) } else { VecDeque::new() };
        beat_level(&mut w, level, &mut ch);
    }
    w.update(1.0 / 60.0, Input::default());
    w
}

#[test]
fn act_two_plays_from_start_to_end_and_each_decision_has_consequences() {
    // el guerrero baja con el grupo; se sueltan las tzitzimime
    let a = play_act2(play_act1(0, 1, 0), 0, 0);
    assert!(a.quests["quinto_sol"].terminada);
    assert_eq!(a.flags.get("acto"), Some(&3));
    assert_eq!(a.flags.get("itz_trato"), Some(&1));
    assert!(a.party.members.iter().any(|m| m.kind == super::party::AllyKind::Aguila), "el guerrero águila en el grupo");
    assert!(!a.seen_scenes.contains("salto"));
    // el guerrero salta al fuego; se encierran las tzitzimime
    let b = play_act2(play_act1(1, 0, 1), 1, 1);
    assert!(b.quests["quinto_sol"].terminada);
    assert_eq!(b.flags.get("itz_trato"), Some(&2));
    assert!(!b.party.members.iter().any(|m| m.kind == super::party::AllyKind::Aguila), "el guerrero no está");
    assert!(b.seen_scenes.contains("salto"), "la escena del salto");
    // consecuencias en diálogos
    let pick = |w: &World, actor: &str, seen: &[&str]| {
        let mut w2 = World::from_partida(&w.to_partida());
        w2.seen_dialogs.extend(seen.iter().map(|s| s.to_string()));
        w2.with_facts(|f| super::script::pick(actor, f)).map(|(i, _)| super::script::script().dialogos[i].id.clone())
    };
    let x_seen = ["x01", "x02", "x03", "x04", "x05", "x06", "x07", "x08", "x09"];
    assert_eq!(pick(&a, "xolotl", &x_seen).as_deref(), Some("x11"));
    assert_eq!(pick(&b, "xolotl", &x_seen).as_deref(), Some("x10"));
    // y el guerrero águila ya no está en Teotihuacan en ninguno de los dos casos (con el grupo, o en el fuego)
    for w in [a, b] {
        let mut w = w;
        w.enter("teotihuacan", b'A');
        assert!(!w.npcs().iter().any(|n| n.0 == b'g' && w.zone.tiles_of(Cell::Npc(b'g')).iter().any(|t| zone::tile_center(t.0, t.1).distance(n.1 - FEET / 2.0) < 8.0)), "el guerrero dejó la hoguera");
    }
}

/// Acto 3 desde un acto 2 terminado, eligiendo por texto: Mictecacíhuatl, el caracol y la caída.
fn play_act3(mut w: World, micteca: &'static str, caracol: &'static str, caida: &'static str) -> World {
    assert_eq!(w.quests["huesos"].paso, "bajar", "el acto 2 abre la misión del acto 3");
    god(&mut w);
    beat_level_text(&mut w, 7, &mut VecDeque::new());
    beat_level_text(&mut w, 8, &mut VecDeque::from([micteca]));
    assert!(w.seen_scenes.contains("mictecacihuatl"));
    assert_eq!(w.quests["huesos"].paso, "trono");
    god(&mut w);
    beat_level_text(&mut w, 9, &mut VecDeque::from([caracol, caida]));
    assert!(w.seen_scenes.contains("caracol"));
    assert!(w.flags.contains_key("final"));
    settle(&mut w, &mut |w| drive(w, &mut VecDeque::new()));
    assert_eq!(w.quests["huesos"].paso, "volver");
    // de vuelta en Tamoanchan: el final
    go_to(&mut w, "tamoanchan", b'A', &mut VecDeque::new());
    settle(&mut w, &mut |w| drive(w, &mut VecDeque::new()));
    w
}

#[test]
fn the_whole_story_reaches_each_of_the_three_endings() {
    use super::endings::Final;
    // el mejor camino: respeto, espejo guardado, Cihuacóatl prepara el metate, el guerrero salta,
    // tzitzimime encerradas, Mictecacíhuatl aliada, astucia y el espejo en la caída
    let sol = play_act3(play_act2(play_act1(0, 1, 1), 1, 1), "Te pido ayuda", "gusanos", "espejo");
    assert_eq!(sol.flags.get("final"), Some(&(Final::Sol as i32)));
    assert!(sol.seen_scenes.contains("final_sol"));
    assert!(sol.quests["huesos"].terminada);
    assert!(sol.party.members.iter().any(|m| m.kind == super::party::AllyKind::Mictecacihuatl), "Mictecacíhuatl en el grupo");
    // el del mito: respeto y astucia, pero los huesos se rompen
    let rotos = play_act3(play_act2(play_act1(0, 0, 0), 0, 0), "Sigo solo", "gusanos", "Cubrir");
    assert_eq!(rotos.flags.get("final"), Some(&(Final::Rotos as i32)));
    assert!(rotos.seen_scenes.contains("final_rotos"));
    // la noche: arrogancia, Mictecacíhuatl enemiga y fuerza
    let noche = play_act3(play_act2(play_act1(1, 0, 0), 0, 0), "Apártate", "Romper", "Cubrir");
    assert_eq!(noche.flags.get("final"), Some(&(Final::Noche as i32)));
    assert!(noche.seen_scenes.contains("final_noche"));
    assert!(!noche.party.members.iter().any(|m| m.kind == super::party::AllyKind::Mictecacihuatl));
    // con el trato arrogante no se ofrece la alianza directa
    for w in [&sol, &rotos, &noche] {
        assert!(w.quests["huesos"].terminada && w.flags.get("fin") == Some(&1));
    }
}
