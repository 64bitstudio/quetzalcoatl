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
    assert!(w.dungeons[&level].superada, "nivel {level}: el piloto no venció al guardián: héroe {:?} {:?} zona {} grupo {:?} quedan {:?}", w.hero_center(), w.hero.action, w.zone.id, w.party.active.iter().map(|&i| (w.party.members[i].kind, w.party.members[i].hp, w.party.members[i].center())).collect::<Vec<_>>(), w.foes.iter().map(|f| (f.kind, f.hp, f.center(), f.state)).collect::<Vec<_>>());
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
    // semilla fija: sin ella, las mazmorras salen del reloj y la prueba no sería reproducible
    w.flags.insert("semilla".into(), 21);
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
        // con todas las obras levantadas (Tamoanchan crece con la historia)
        let mut z = zone::load(id).unwrap();
        for ((x, y, w, h), cell, _) in z.works.clone() {
            for ty in y..y + h {
                for tx in x..x + w {
                    z.set(tx, ty, cell);
                }
            }
        }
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

// ---------------------------------------------------------------- misiones secundarias (ticket 054)

/// Acciones del guion de prueba de una misión.
#[derive(Clone, Copy, Debug)]
enum A {
    /// Hablar con el habitante de esa letra eligiendo opciones por texto.
    Talk(u8, &'static [&'static str]),
    /// Ir a una zona (entrando por esa letra).
    Go(&'static str, u8),
    /// Vencer a todos los enemigos de la zona.
    Clear,
    /// Superar el nivel del Mictlán.
    Beat(u8),
    /// Recibir un objeto (como si saliera de un cofre o del tianguis).
    Give(&'static str, u32),
    Cacao(u32),
    /// Una misión previa ya cumplida.
    Done(&'static str),
}

/// Juega el guion de una misión desde una partida nueva. `own` son los diálogos de la misión: todos los demás se dan
/// por vistos (para que al hablar salga el de la misión) y las escenas también.
fn run_quest(flags: &[(&str, i32)], own: &[&str], acts: &[A]) -> World {
    let mut w = World::new();
    w.flags.insert("semilla".into(), 21);
    god(&mut w);
    for (k, v) in flags {
        w.flags.insert(k.to_string(), *v);
    }
    for d in &super::script::script().dialogos {
        if !own.contains(&d.id.as_str()) {
            w.seen_dialogs.insert(d.id.clone());
        }
    }
    for e in super::scene::escenas() {
        w.seen_scenes.insert(e.id.clone());
    }
    let mut no = VecDeque::new();
    for a in acts {
        match *a {
            A::Talk(l, texts) => {
                let (_, p) = w.npcs().into_iter().find(|n| n.0 == l).unwrap_or_else(|| panic!("{} no está en {}", l as char, w.zone.id));
                w.hero.pos = p + vec2(0.0, TS) - FEET / 2.0;
                w.hero.facing = Facing::Arriba;
                w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
                assert!(w.talk.is_some(), "{} no habló", l as char);
                let mut t: VecDeque<&str> = texts.iter().copied().collect();
                drive_text(&mut w, &mut t);
            }
            A::Go(z, at) => {
                w.enter(z, at);
                settle(&mut w, &mut |w| drive(w, &mut no));
            }
            A::Clear => clear_zone(&mut w),
            A::Beat(level) => {
                god(&mut w);
                beat_level_text(&mut w, level, &mut VecDeque::new());
                w.enter("tamoanchan", b'A');
            }
            A::Give(id, n) => {
                w.hero.inv.add(id, n);
            }
            A::Cacao(n) => w.hero.cacao = n,
            A::Done(q) => {
                w.quests.insert(q.into(), super::quests::QuestState { paso: String::new(), rama: None, terminada: true });
            }
        }
        settle(&mut w, &mut |w| drive(w, &mut no));
    }
    w
}

#[test]
fn there_are_15_to_20_side_quests_and_at_least_5_branch() {
    let side: Vec<_> = super::quests::misiones().iter().filter(|m| m.secundaria).collect();
    let branched = side.iter().filter(|m| m.pasos.iter().any(|p| p.salidas.iter().any(|s| s.rama.is_some()))).count();
    assert!((15..=20).contains(&side.len()), "{} secundarias", side.len());
    assert!(branched >= 5, "{branched} con ramas");
}

/// (misión, banderas previas, diálogos propios, guion, rama esperada)
type Case = (&'static str, Vec<(&'static str, i32)>, Vec<&'static str>, Vec<A>, Option<&'static str>);

#[test]
fn every_side_quest_can_be_completed_by_every_branch() {
    use A::*;
    let cases: Vec<Case> = vec![
        ("ofrenda", vec![], vec!["c09", "c10"], vec![Talk(b'c', &[]), Beat(1), Talk(b'c', &["tamal"])], Some("maíz")),
        ("ofrenda", vec![], vec!["c09", "c10"], vec![Cacao(30), Talk(b'c', &[]), Beat(1), Talk(b'c', &["cacao"])], Some("cacao")),
        ("s_cenote", vec![], vec!["s02a"], vec![Talk(b'x', &[]), Go("tlalocan", b'A')], None),
        ("s_rio", vec![], vec!["s14a"], vec![Talk(b'x', &[]), Beat(1)], None),
        ("s_cerros", vec![], vec!["s15a"], vec![Done("s_rio"), Talk(b'x', &[]), Beat(2)], None),
        ("s_vientos", vec![], vec!["s03a"], vec![Talk(b'e', &[]), Go("tollan", b'A'), Go("tlalocan", b'A'), Go("teotihuacan", b'A')], None),
        ("s_copal", vec![], vec!["s04a", "s04b"], vec![Done("s_vientos"), Talk(b'e', &[]), Give("copal", 2), Talk(b'e', &[])], None),
        ("s_navajas", vec![("acto", 2)], vec!["s16a"], vec![Talk(b'e', &[]), Beat(4)], None),
        ("s_jicara", vec![("acto", 2)], vec!["s17a", "s17b"], vec![Talk(b'c', &[]), Beat(5), Talk(b'c', &["Aquí la tienes"])], Some("devuelta")),
        ("s_jicara", vec![("acto", 2)], vec!["s17a", "s17b"], vec![Talk(b'c', &[]), Beat(5), Talk(b'c', &["La necesito"])], Some("guardada")),
        ("s_atlantes", vec![], vec!["s05a", "s05b"], vec![Go("tollan", b'A'), Talk(b'q', &[]), Clear, Talk(b'q', &["Reza"])], Some("rezo")),
        ("s_atlantes", vec![], vec!["s05a", "s05b"], vec![Go("tollan", b'A'), Talk(b'q', &[]), Clear, Talk(b'q', &["obsidiana"])], Some("obsidiana")),
        ("s_pulque", vec![], vec!["s06a"], vec![Go("tollan", b'A'), Talk(b'q', &["Beberlo"])], Some("beber")),
        ("s_pulque", vec![], vec!["s06a"], vec![Go("tollan", b'A'), Talk(b'q', &["Derramarlo"])], Some("derramar")),
        ("s_lucero", vec![], vec!["s07a"], vec![Go("tollan", b'A'), Talk(b'q', &[]), Beat(2)], None),
        ("s_jaguares", vec![], vec!["s08a"], vec![Go("tlalocan", b'A'), Talk(b'l', &[]), Clear], None),
        ("s_lluvia", vec![], vec!["s09a"], vec![Go("tlalocan", b'A'), Talk(b'l', &["A Tamoanchan"]), Go("tamoanchan", b'D')], Some("milpa")),
        ("s_lluvia", vec![], vec!["s09a"], vec![Go("tlalocan", b'A'), Talk(b'l', &["Déjala"])], Some("cenote")),
        ("s_ahuizotl", vec![("acto", 3)], vec!["s10a"], vec![Go("tlalocan", b'A'), Talk(b'l', &[]), Beat(8)], None),
        ("s_tzitzimime", vec![("acto", 3)], vec!["s11a"], vec![Go("teotihuacan", b'A'), Talk(b'y', &[]), Clear], None),
        ("s_brasero", vec![], vec!["s12a", "s12b"], vec![Go("teotihuacan", b'A'), Talk(b'y', &[]), Give("copal", 1), Talk(b'y', &["copal"])], Some("copal")),
        ("s_brasero", vec![], vec!["s12a", "s12b"], vec![Go("teotihuacan", b'A'), Talk(b'y', &[]), Cacao(30), Talk(b'y', &["cacao"])], Some("cacao")),
        ("s_luna", vec![], vec!["s13a"], vec![Go("teotihuacan", b'A'), Talk(b'y', &["Que dudar"])], Some("consuelo")),
        ("s_luna", vec![], vec!["s13a"], vec![Go("teotihuacan", b'A'), Talk(b'y', &["Me río"])], Some("burla")),
    ];
    let mut covered = std::collections::BTreeSet::new();
    for (id, flags, own, acts, rama) in &cases {
        let w = run_quest(flags, own, acts);
        let q = w.quests.get(*id).unwrap_or_else(|| panic!("{id}: no se abrió"));
        assert!(q.terminada, "{id}: quedó en el paso {}", q.paso);
        assert_eq!(q.rama.as_deref(), *rama, "{id}: rama");
        covered.insert(*id);
    }
    // todas las secundarias tienen su guion, y las ramificadas, uno por rama
    for m in super::quests::misiones().iter().filter(|m| m.secundaria) {
        assert!(covered.contains(m.id.as_str()), "{}: sin guion de prueba", m.id);
        let ramas: std::collections::BTreeSet<&str> = m.pasos.iter().flat_map(|p| p.salidas.iter().filter_map(|s| s.rama.as_deref())).collect();
        let probadas: std::collections::BTreeSet<&str> = cases.iter().filter(|c| c.0 == m.id).filter_map(|c| c.4).collect();
        assert_eq!(ramas, probadas, "{}: ramas sin probar", m.id);
    }
}

#[test]
fn tamoanchan_grows_with_the_story() {
    let mut w = World::new();
    w.enter("tamoanchan", b'A');
    let cell = |w: &World, x: i32, y: i32| w.zone.at(x, y);
    assert_eq!(cell(&w, 33, 21), Cell::Suelo, "sin taller al principio");
    assert!(!w.npcs().iter().any(|n| n.0 == b'i'), "el artesano llega en el acto 2");
    assert!(!w.npcs().iter().any(|n| n.0 == b'm'));
    assert!(w.npcs().iter().any(|n| n.0 == b'r'), "el tianguis está desde el principio");
    w.flags.insert("acto".into(), 2);
    w.flags.insert("habitantes".into(), 4);
    w.enter("tamoanchan", b'A');
    assert_eq!(cell(&w, 33, 21), Cell::Casa, "taller del artesano");
    assert_eq!(cell(&w, 6, 21), Cell::Casa, "casas de la gente nueva");
    assert_eq!(cell(&w, 16, 23), Cell::Casa);
    assert!(w.npcs().iter().any(|n| n.0 == b'i'));
    assert!(w.npcs().iter().any(|n| n.0 == b'm'), "los primeros humanos");
    // y al cargar la partida también
    let back = World::from_partida(&w.to_partida());
    assert_eq!(back.zone.at(33, 21), Cell::Casa);
}

#[test]
fn talking_to_the_pochteca_and_the_artisan_opens_their_shops() {
    let mut w = World::new();
    w.flags.insert("acto".into(), 2);
    w.enter("tamoanchan", b'A');
    for d in &super::script::script().dialogos {
        if d.actor != "pochteca" && d.actor != "artesano" {
            w.seen_dialogs.insert(d.id.clone());
        }
    }
    for (l, kind) in [(b'r', super::shop::ShopKind::Tianguis), (b'i', super::shop::ShopKind::Artesano)] {
        let (_, p) = w.npcs().into_iter().find(|n| n.0 == l).unwrap();
        w.hero.pos = p + vec2(0.0, TS) - FEET / 2.0;
        w.hero.facing = Facing::Arriba;
        w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
        drive(&mut w, &mut VecDeque::new());
        assert_eq!(w.shop.as_ref().map(|s| s.kind), Some(kind));
        // comprar un atole en el tianguis cobra su precio
        if kind == super::shop::ShopKind::Tianguis {
            w.hero.cacao = 100;
            w.shop_action(super::shop::ShopAction::Buy("atole".into()));
            assert_eq!(w.hero.cacao, 100 - super::inventory::price_of("atole"));
        } else {
            w.hero.cacao = 100;
            w.hero.inv.add("obsidiana", 1);
            let f = w.hero.fuerza;
            w.shop_action(super::shop::ShopAction::Upgrade("macuahuitl".into()));
            assert_eq!(w.hero.fuerza, f + 1, "la mejora se nota en los atributos");
        }
        w.shop_action(super::shop::ShopAction::Close);
        assert!(w.shop.is_none());
    }
}

// ---------------------------------------------------------------- mazmorra del día (ticket 057)

#[test]
fn the_same_date_gives_the_same_dungeon_to_everyone() {
    let jdn = 2_461_375;
    let fmt = |w: &World| format!("{:?}", w.delve.as_ref().unwrap().d);
    let mut a = World::new();
    a.flags.insert("semilla".into(), 1);
    a.enter_daily(jdn);
    let mut b = World::new();
    b.flags.insert("semilla".into(), 999);
    b.dungeons.entry(3).or_default().visitas = 7;
    b.enter_daily(jdn);
    assert_eq!(fmt(&a), fmt(&b), "otra partida, otra semilla, otras visitas: la misma mazmorra");
    assert_eq!(a.zone.cells, b.zone.cells);
    let mut c = World::new();
    c.enter_daily(jdn + 1);
    assert_ne!(fmt(&a), fmt(&c), "otro día, otra mazmorra");
    // el nivel recorre los nueve
    let levels: std::collections::BTreeSet<u8> = (0..9).map(|k| super::delve::daily_level(jdn + k)).collect();
    assert_eq!(levels.len(), 9);
}

#[test]
fn the_daily_dungeon_never_touches_the_story_and_keeps_the_record() {
    // a mitad del acto 2, con la misión esperando a que se supere el nivel 6
    let mut w = World::new();
    god(&mut w);
    w.flags.insert("acto".into(), 2);
    w.flags.insert("semilla".into(), 21);
    w.quests.insert("quinto_sol".into(), super::quests::QuestState { paso: "bajar".into(), rama: None, terminada: false });
    w.quests.insert("huesos".into(), super::quests::QuestState { paso: "bajar".into(), rama: None, terminada: false });
    let jdn = (2_461_370..).find(|j| super::delve::daily_level(*j) == 6).unwrap();
    let (flags, quests, dungeons, scenes) = (w.flags.clone(), w.quests.clone(), w.dungeons.clone(), w.seen_scenes.clone());
    // hablar con el tonalpouhqui y elegir bajar
    for d in &super::script::script().dialogos {
        if d.actor != "tonalpouhqui" {
            w.seen_dialogs.insert(d.id.clone());
        }
    }
    let (_, p) = w.npcs().into_iter().find(|n| n.0 == b'k').expect("el tonalpouhqui en Tamoanchan");
    w.hero.pos = p + vec2(0.0, TS) - FEET / 2.0;
    w.hero.facing = Facing::Arriba;
    w.update(1.0 / 60.0, Input { talk: true, ..Default::default() });
    assert_eq!(w.talk.unwrap().dialogo().id, "tk1");
    // (el efecto usa la fecha de hoy; para la prueba se entra con una fecha fija)
    w.talk = None;
    w.enter_daily(jdn);
    assert!(w.in_daily());
    let d = w.delve.as_ref().unwrap().d.clone();
    w.enter(&rooms::room_id(6, d.guardian), b'A');
    w.traps.clear();
    let key = crate::calendar::date_key(jdn);
    let mut frames = 0u32;
    while w.foes.iter().any(|f| f.boss.is_some() && f.alive()) && frames < 60 * 600 {
        w.hero.hp = w.hero.max_hp;
        let i = w.auto_fight(frames);
        w.update(1.0 / 60.0, i);
        frames += 1;
    }
    settle(&mut w, &mut |w| drive(w, &mut VecDeque::new()));
    let rec = w.tonalli[&key];
    assert_eq!(rec.intentos, 1);
    let best = rec.mejor.expect("se guardó el tiempo");
    assert!(best > 0.0);
    // de vuelta a Tamoanchan: nada de la historia cambió
    w.enter("tamoanchan", b'A');
    settle(&mut w, &mut |w| drive(w, &mut VecDeque::new()));
    assert!(!w.in_daily());
    assert_eq!(w.flags.iter().filter(|(k, _)| *k != "codices_hallados").collect::<Vec<_>>(), flags.iter().collect::<Vec<_>>(), "banderas de historia");
    assert_eq!(w.quests, quests, "las misiones no avanzaron");
    assert_eq!(w.dungeons, dungeons, "ni visitas ni niveles superados");
    assert_eq!(w.seen_scenes, scenes, "ni escenas");
    // otro intento más lento no borra el récord, pero cuenta
    w.enter_daily(jdn);
    assert_eq!(w.tonalli[&key].intentos, 2);
    assert_eq!(w.tonalli[&key].mejor, Some(best));
    // y se guarda
    assert_eq!(World::from_partida(&w.to_partida()).tonalli[&key], w.tonalli[&key]);
}

// ---------------------------------------------------------------- duración de la historia (ticket 058)

/// Minutos de juego de un jugador perfecto en las mazmorras de la historia: el piloto, sin modo dios, limpia cada
/// sala de los 9 niveles y vence a su guardián, subiendo de nivel solo con lo que gana. Devuelve (minutos por
/// nivel, muertes por nivel, nivel del héroe al final).
fn dungeon_minutes() -> (Vec<f32>, Vec<u32>, u32) {
    let mut w = World::new();
    w.flags.insert("semilla".into(), 21);
    let (mut minutes, mut deaths) = (Vec::new(), Vec::new());
    for level in 1..=9u8 {
        w.enter_dungeon(level);
        let d = w.delve.as_ref().unwrap().d.clone();
        let order: Vec<usize> = (0..d.rooms.len()).filter(|&r| r != d.guardian).chain(std::iter::once(d.guardian)).collect();
        let (mut frames, mut died) = (0u32, 0u32);
        for room in order {
            w.enter(&rooms::room_id(level, room), b'A');
            w.traps.clear();
            let mut f = 0u32;
            while w.foes.iter().any(|x| x.alive() && x.kind != super::foe::FoeKind::Muneco) && f < 60 * 300 {
                if w.dead.is_some() || w.hero.hp <= 0 {
                    // muere: cuenta, y vuelve a la misma sala con la vida llena (el viaje de vuelta va en la penalización)
                    died += 1;
                    w.dead = None;
                    w.hero.recompute();
                    w.hero.hp = w.hero.max_hp;
                    w.enter(&rooms::room_id(level, room), b'A');
                    w.traps.clear();
                    if died > 40 {
                        break;
                    }
                }
                if w.scene.is_some() || w.talk.is_some() || w.offer.is_some() {
                    w.scene = None;
                    w.talk = None;
                    w.offer = None;
                }
                let i = w.auto_fight(f);
                w.update(1.0 / 60.0, i);
                f += 1;
            }
            frames += f;
            // entre salas: la vida se recupera a medias (consumibles, altar), como haría un jugador
            w.hero.hp = (w.hero.hp + w.hero.max_hp / 2).min(w.hero.max_hp);
        }
        minutes.push(frames as f32 / 3600.0);
        deaths.push(died);
    }
    (minutes, deaths, w.hero.level.level)
}

/// Caracteres que se leen en la historia principal (diálogos de los actos, Tamoanchan y escenas).
fn story_chars() -> usize {
    let s = super::script::script();
    let dialogs: usize = s.dialogos.iter().filter(|d| !d.id.starts_with('s') && !["po1", "po2", "ar1", "ar2"].contains(&d.id.as_str())).flat_map(|d| d.nodos.iter().flat_map(|n| n.lineas.iter())).map(|l| l.chars().count()).sum();
    let scenes: usize = super::scene::escenas().iter().flat_map(|e| e.comandos.iter()).filter_map(|c| match c {
        super::scene::Cmd::Decir(_, t) => Some(t.chars().count()),
        _ => None,
    }).sum();
    dialogs + scenes
}

/// Supuestos del cálculo (para el registro y el playtest del PO).
pub const PER_ROOM_WALK_S: f32 = 12.0;
pub const DEATH_PENALTY_S: f32 = 90.0;
pub const READ_CHARS_PER_S: f32 = 15.0;
/// Visitas a regiones de superficie en la historia principal y minutos de cada una.
pub const SURFACE_VISITS: f32 = 14.0;
pub const SURFACE_MIN: f32 = 2.5;

#[test]
fn the_main_story_duration_is_measured_and_logged() {
    let (minutes, deaths, hero_level) = dungeon_minutes();
    let rooms: f32 = (1..=9u8).map(|l| super::delve::daily_dungeon(l as i64).rooms.len() as f32).sum::<f32>();
    let fight: f32 = minutes.iter().sum();
    let walk = rooms * PER_ROOM_WALK_S / 60.0;
    let death = deaths.iter().sum::<u32>() as f32 * DEATH_PENALTY_S / 60.0;
    let read = story_chars() as f32 / READ_CHARS_PER_S / 60.0;
    let surface = SURFACE_VISITS * SURFACE_MIN;
    let perfect = fight + walk + death + read + surface;
    let report = format!(
        "Duración de la historia principal (jugador perfecto, piloto sin modo dios):\n\
         combate en mazmorras por nivel (min): {:?}\n\
         muertes por nivel: {:?}; nivel del héroe al final: {hero_level}\n\
         combate {fight:.0} min + caminar {walk:.0} + muertes {death:.0} + lectura {read:.0} ({} caracteres) + superficie {surface:.0}\n\
         = {perfect:.0} min ({:.1} h) de un jugador perfecto",
        minutes.iter().map(|m| (m * 10.0).round() / 10.0).collect::<Vec<_>>(),
        deaths,
        story_chars(),
        perfect / 60.0
    );
    eprintln!("{report}");
    // el piloto sí termina las 9 mazmorras sin modo dios
    assert!(deaths.iter().all(|d| *d <= 40), "el piloto se atoró en algún nivel: {deaths:?}");
    assert!(perfect > 30.0, "{report}");
}
