//! RPG de acción cenital (pivote de `docs/definiciones/rpg-cenital.md`).
//!
//! Se construye junto al juego de plataformas y lo reemplaza cuando llega a paridad (estrategia de los tickets
//! 027–058). Mientras tanto se entra con `QZ_SCENE=cenital cargo run`.

pub mod blocks;
pub mod ally_art;
pub mod codice;
pub mod combat;
pub mod delve;
pub mod fight;
pub mod foe;
pub mod foe_art;
pub mod party;
pub mod orden;
pub mod path;
pub mod piloto;
pub mod quests;
pub mod dungeon;
pub mod economy;
pub mod endings;
pub mod gift_fx;
pub mod gifts;
pub mod habilidades;
pub mod ground;
pub mod guardian;
pub mod hero_art;
pub mod inventory;
pub mod menu;
pub mod motion;
pub mod npc_art;
pub mod props;
pub mod rooms;
pub mod save;
pub mod music;
pub mod scene;
pub mod shop;
pub mod sound;
pub mod script;
pub mod stats;
pub mod traps;
pub mod world;
pub mod zone;

use macroquad::prelude::*;

use crate::art::{RH, RW, VH, VW};

/// Todo el arte del modo cenital, listo para dibujar.
pub struct Art {
    pub hero: hero_art::HeroSprites,
    pub foes: Vec<(foe::FoeKind, foe_art::FoeSprites)>,
    pub npcs: Vec<(u8, npc_art::NpcSprites)>,
    pub allies: Vec<(party::AllyKind, ally_art::AllySprites)>,
    /// Retratos de diálogo por nombre (ticket 047).
    pub portraits: Vec<(&'static str, crate::canvas::Spr)>,
    pub props: props::Props,
}

impl Art {
    pub fn new(eq: &crate::items::Equip) -> Art {
        Art { hero: hero_art::HeroSprites::new(eq), foes: foe::ENEMY_KINDS.iter().chain([foe::FoeKind::GuardianCerro, foe::FoeKind::Tezcatlipoca, foe::FoeKind::Itzpapalotl, foe::FoeKind::Mictlantecuhtli].iter()).map(|k| (*k, foe_art::FoeSprites::new(*k))).collect(), npcs: npc_art::KINDS.iter().map(|k| (*k, npc_art::NpcSprites::new(*k))).collect(), allies: party::ALL.iter().map(|k| (*k, ally_art::AllySprites::new(*k))).collect(), portraits: ally_art::portraits().iter().map(|(n, c)| (*n, crate::canvas::Spr::new(c, 0.0, 0.0))).collect(), props: props::Props::new() }
    }
}

/// Bucle propio del modo cenital (escena de depuración). Respeta `QZ_SHOT`, `QZ_FRAMES` y `QZ_AUTO` como el
/// bucle principal.
pub async fn run() {
    // QZ_EQUIP=quetzal|viento|fuego|jade: viste las 3 ranuras con un set; QZ_EQUIP=viento,fuego,jade: cabeza, capa, arma
    let equip = std::env::var("QZ_EQUIP").map(|e| parse_equip(&e)).unwrap_or_default();
    let mut art = Art::new(&equip);
    // QZ_HOJA=frente|espaldas|lado: hoja con todas las animaciones de una dirección (revisión de arte)
    if let Ok(h) = std::env::var("QZ_HOJA") {
        if h.starts_with("enemigos") {
            foe_sheet(&art, if h == "enemigos2" { 1 } else { 0 }).await;
        } else if h == "companeros" {
            ally_sheet(&art).await;
        } else {
            sheet(&art.hero, &h, &equip).await;
        }
        return;
    }
    // guardado v2 (ticket 039): respaldo del progreso del plataformas y elección de ranura
    let save_dir = save::dir();
    let backed_up = save::backup_v1(&save_dir);
    let mut options = save::load_options(&save_dir);
    // QZ_TITULO=1 muestra la pantalla de ranuras aun en capturas (con QZ_SHOT)
    let show_title = std::env::var("QZ_TITULO").is_ok();
    let debug_start = !show_title && (std::env::var("QZ_ZONA").is_ok() || std::env::var("QZ_SHOT").is_ok());
    // QZ_RANURA=1..3 elige la ranura sin pasar por la pantalla (capturas); sin ranura no se guarda nada
    let mut slot: Option<usize> = std::env::var("QZ_RANURA").ok().and_then(|v| v.parse::<usize>().ok()).filter(|n| (1..=save::SLOTS).contains(n)).map(|n| n - 1);
    if slot.is_none() && !debug_start {
        match choose_slot(&save_dir, backed_up.is_some(), options.ultima_ranura).await {
            Some(s) => slot = Some(s),
            None => return,
        }
    }
    let mut w = match slot.and_then(|s| save::load_slot(&save_dir, s).0) {
        Some(p) => world::World::from_partida(&p),
        None => world::World::new(),
    };
    if let Some(s) = slot {
        options.ultima_ranura = Some(s);
        let _ = save::save_options(&save_dir, &options);
        // una ranura vacía se guarda al empezar la aventura
        if save::load_slot(&save_dir, s).0.is_none() {
            // aventura nueva: empieza en el prólogo del Mictlán (073), con su escena de inicio
            let semilla = *w.flags.get("semilla").unwrap_or(&21) as u32 as u64;
            w = world::World::prologo(semilla);
            let _ = save::save_slot(&save_dir, s, &w.to_partida());
            w.try_trigger(&scene::Disparador::Inicio);
        }
    }
    if options.pantalla_completa {
        set_fullscreen(true);
    }
    // QZ_PROLOGO=1: empieza en el prólogo como una aventura nueva (073); QZ_DIOS=1: nada daña al héroe
    if std::env::var("QZ_PROLOGO").is_ok() {
        let semilla = *w.flags.get("semilla").unwrap_or(&21) as u32 as u64;
        w = world::World::prologo(semilla);
        w.try_trigger(&scene::Disparador::Inicio);
    }
    w.dios = std::env::var("QZ_DIOS").is_ok_and(|v| v == "1");
    // QZ_BOCA=1: el héroe frente a la boca del Mictlán (072)
    if std::env::var("QZ_BOCA").is_ok() {
        if let Some(b) = w.zone.abierto.clone().and_then(|m| m.bocas().first().copied()) {
            w.place(b.0 as usize, b.1 as usize + 1);
        }
    }
    // QZ_GUERREROS=n: n guerreros humanos cerca del héroe, para probar la captura (071); QZ_CAUTIVOS=n: cautivos
    if let Some(n) = std::env::var("QZ_GUERREROS").ok().and_then(|v| v.parse::<usize>().ok()) {
        let c = w.hero_center();
        for i in 0..n {
            let p = c + vec2(30.0 + 18.0 * i as f32, -20.0 + 14.0 * (i % 2) as f32);
            w.foes.push(foe::Foe::humano(foe::FoeKind::Escudo, p));
        }
    }
    // QZ_RENDIDOS=n: n guerreros ya rendidos junto al héroe (capturas de la captura)
    if let Some(n) = std::env::var("QZ_RENDIDOS").ok().and_then(|v| v.parse::<usize>().ok()) {
        let c = w.hero_center();
        for i in 0..n {
            let mut f = foe::Foe::humano(foe::FoeKind::Escudo, c + vec2(12.0 + 16.0 * i as f32, 6.0 * i as f32));
            f.hp = 0;
            f.down = Some(1.0);
            w.foes.push(f);
        }
    }
    if let Some(n) = std::env::var("QZ_CAUTIVOS").ok().and_then(|v| v.parse::<i32>().ok()) {
        w.flags.insert("cautivos".into(), n);
    }
    // QZ_HORA=h: el reloj del mundo abierto a esa hora (capturas de la noche, 069)
    if let Some(h) = std::env::var("QZ_HORA").ok().and_then(|v| v.parse::<f64>().ok()) {
        w.minutos = (h - world::reloj().hora_inicial as f64).rem_euclid(24.0) * 60.0;
    }
    // QZ_MAZMORRA=nivel[:sala]: entra a una mazmorra (sala = entrada|combate|reto|don|cofre|llave|guardian)
    if let Ok(v) = std::env::var("QZ_MAZMORRA") {
        let (lv, room) = v.split_once(':').map_or((v.as_str(), None), |(a, b)| (a, Some(b)));
        w.flags.insert("semilla".into(), std::env::var("QZ_SEED").ok().and_then(|s| s.parse().ok()).unwrap_or(7));
        w.enter_dungeon(lv.parse().unwrap_or(1));
        if let (Some(room), Some(dv)) = (room, w.delve.clone()) {
            use dungeon::RoomKind as K;
            let want = |k: K| match room {
                "combate" => k == K::Combate,
                "reto" => k == K::Reto,
                "don" => k == K::Don,
                "cofre" => k == K::Cofre,
                "llave" => matches!(k, K::Llave(_)),
                "guardian" => k == K::Guardian,
                _ => k == K::Entrada,
            };
            if let Some(i) = dv.d.rooms.iter().position(|r| want(r.kind)) {
                let door = dv.d.rooms[i].doors.iter().position(|d| d.is_some()).unwrap_or(2);
                w.enter(&rooms::room_id(dv.d.level, i), rooms::DOOR_LETTERS[door]);
                // QZ_OFRENDA=1: el héroe aparece sobre la ofrenda de la sala de don (capturas de la oferta)
                if std::env::var("QZ_OFRENDA").is_ok() {
                    if let Some(p) = w.pickups.iter().find(|p| p.kind == b'Q').copied() {
                        w.hero.pos = p.center() - world::FEET / 2.0;
                    }
                }
            }
        }
    }
    // QZ_FASE=2|3: el guardián empieza justo por debajo de esa fase (capturas por fase)
    if let Some(ph) = std::env::var("QZ_FASE").ok().and_then(|v| v.parse::<u8>().ok()).filter(|p| *p >= 2) {
        for f in w.foes.iter_mut().filter(|f| f.boss.is_some()) {
            f.hp = if ph >= 3 { f.max_hp / 4 } else { f.max_hp / 2 };
        }
    }
    // QZ_VIDA=n: vida inicial (capturas de la caída)
    if let Some(v) = std::env::var("QZ_VIDA").ok().and_then(|v| v.parse::<i32>().ok()) {
        w.hero.hp = v;
    }
    // QZ_LIDER=1: Xólotl al mando; QZ_CAIDO=1: Quetzalcóatl caído (capturas del ticket 046)
    // QZ_BANDERAS=clave:valor,...: banderas del guion (capturas de decisiones, ticket 053)
    if let Ok(v) = std::env::var("QZ_BANDERAS") {
        for kv in v.split(',') {
            if let Some((k, n)) = kv.split_once(':').and_then(|(k, n)| Some((k, n.parse::<i32>().ok()?))) {
                w.flags.insert(k.to_string(), n);
            }
        }
    }
    // QZ_TIENDA=tianguis|artesano: abre la tienda (capturas del ticket 055)
    if let Ok(t) = std::env::var("QZ_TIENDA") {
        w.apply_effects(&[script::Efecto::Tienda(t)]);
    }
    // QZ_MISIONES=ofrenda,...: abre esas misiones (capturas del diario, ticket 050)
    if let Ok(v) = std::env::var("QZ_MISIONES") {
        let fx: Vec<script::Efecto> = v.split(',').map(|q| script::Efecto::Mision(q.to_string())).collect();
        w.apply_effects(&fx);
    }
    // QZ_VISTOS=c01,x01: diálogos ya vistos (capturas de diálogos con opciones, ticket 048)
    if let Ok(v) = std::env::var("QZ_VISTOS") {
        w.seen_dialogs.extend(v.split(',').map(String::from));
    }
    // QZ_GRUPO=cihuacoatl,aguila: recluta y lleva a esos compañeros (los demás quedan en la aldea)
    if let Ok(g) = std::env::var("QZ_GRUPO") {
        let kinds: Vec<party::AllyKind> = g.split(',').filter_map(party::AllyKind::from_id).collect();
        for k in &kinds {
            w.party.recruit(*k, w.hero.pos);
        }
        w.party.active = kinds.iter().filter_map(|k| w.party.members.iter().position(|m| m.kind == *k)).take(2).collect();
        let (c, z) = (w.hero_center(), w.zone.clone());
        w.party.gather(c, &z);
    }
    if std::env::var("QZ_LIDER").is_ok() {
        w.switch_leader();
    }
    if std::env::var("QZ_CAIDO").is_ok() {
        w.hero.hp = 0;
    }
    if std::env::var("QZ_EQUIP").is_ok() {
        w.hero.inv.wear_look(&equip);
        w.hero.recompute();
    }
    // QZ_BOLSA=id,id,...: mete objetos a la bolsa (capturas y pruebas a mano)
    if let Ok(b) = std::env::var("QZ_BOLSA") {
        for id in b.split(',') {
            w.hero.inv.add(id.trim(), 1);
        }
    }
    // QZ_CODICE=todo: el códice completo descubierto (capturas, 075)
    if std::env::var("QZ_CODICE").is_ok_and(|v| v == "todo") {
        for e in codice::codice() {
            w.descubrir_codice(&e.id);
        }
        w.codice_avisos.clear();
    }
    let mut menu = menu::Menu::default();
    // QZ_MENU=equipo|bolsa|estado|grupo|diario|codice|opciones|elegir: abre el menú al empezar
    if let Ok(m) = std::env::var("QZ_MENU") {
        let tab = match m.as_str() {
            "bolsa" => menu::Tab::Bolsa,
            "estado" => menu::Tab::Estado,
            "grupo" => menu::Tab::Grupo,
            "diario" => menu::Tab::Diario,
            "codice" => menu::Tab::Codice,
            "opciones" => menu::Tab::Opciones,
            _ => menu::Tab::Equipo,
        };
        menu.codice_n = w.codice_descubierto().len();
        menu.open_at(tab);
        // QZ_MENU_CURSOR=n: la entrada marcada
        menu.cursor = std::env::var("QZ_MENU_CURSOR").ok().and_then(|v| v.parse().ok()).unwrap_or(0);
        if m == "elegir" {
            menu.navigate(menu::MenuInput::Accept, &w.hero.inv);
        }
    }
    let mut worn_look = w.hero.inv.look();
    art.hero = hero_art::HeroSprites::new(&worn_look);
    // QZ_ZONA=<zona>[:x,y]: empieza en esa zona (en su `@`, o en el tile x,y). Para capturas y pruebas a mano.
    if let Ok(v) = std::env::var("QZ_ZONA") {
        let (id, at) = v.split_once(':').map_or((v.as_str(), None), |(a, b)| (a, Some(b)));
        w.enter(id, 0);
        if let Some((x, y)) = at.and_then(|p| p.split_once(',')).and_then(|(x, y)| Some((x.parse().ok()?, y.parse().ok()?))) {
            w.place(x, y);
        }
        // QZ_MIRA=arriba|abajo|izquierda|derecha: hacia dónde mira al empezar
        if let Ok(m) = std::env::var("QZ_MIRA") {
            w.hero.facing = match m.as_str() {
                "arriba" => motion::Facing::Arriba,
                "izquierda" => motion::Facing::Izquierda,
                "derecha" => motion::Facing::Derecha,
                _ => motion::Facing::Abajo,
            };
        }
    }
    // QZ_ESCENA=id: corre esa escena, después de entrar a la zona (capturas del ticket 049); QZ_ESCENA_VISTA=1 la da por vista (se puede saltar)
    if let Some(i) = std::env::var("QZ_ESCENA").ok().and_then(|id| scene::find(&id)) {
        if std::env::var("QZ_ESCENA_VISTA").is_ok() {
            w.seen_scenes.insert(scene::escenas()[i].id.clone());
        }
        w.start_scene(i);
    }
    let rt = render_target(RW, RH);
    rt.texture.set_filter(FilterMode::Nearest);
    let shot = std::env::var("QZ_SHOT").ok();
    // audio (ticket 056): las capturas no lo necesitan y arrancan más rápido sin sintetizarlo
    let mut audio = if shot.is_none() { Some(sound::RpgAudio::new(options.silencio).await) } else { None };
    let shot_frame: u32 = std::env::var("QZ_FRAMES").ok().and_then(|v| v.parse().ok()).unwrap_or(90);
    let autopilot = std::env::var("QZ_AUTO").is_ok_and(|v| !v.is_empty() && v != "0");
    // QZ_AUTO=pelea: el piloto busca al enemigo más cercano y pelea; QZ_AUTO=prologo: el piloto del prólogo (073)
    let fight_pilot = std::env::var("QZ_AUTO").is_ok_and(|v| v == "pelea");
    let prologo_pilot = std::env::var("QZ_AUTO").is_ok_and(|v| v == "prologo");
    // QZ_AUTO=era: el piloto de las misiones de la era (074); QZ_AUTO=tramo: prólogo y era de corrido (076)
    let era_pilot = std::env::var("QZ_AUTO").is_ok_and(|v| v == "era");
    let tramo_pilot = std::env::var("QZ_AUTO").is_ok_and(|v| v == "tramo");
    // el vigilante del tramo: si el progreso no cambia en 3 minutos de juego, es una traba
    let mut vigia = (String::new(), 0u32);
    let mut frames = 0u32;
    let talk_at: Option<u32> = std::env::var("QZ_HABLAR").ok().and_then(|v| v.parse().ok());
    let advance_every: Option<u32> = std::env::var("QZ_AVANZA").ok().and_then(|v| v.parse().ok());
    let mut fullscreen = options.pantalla_completa;
    let mut light = crate::light::LightMap::new();
    let (mut perf_sum, mut perf_n, mut perf_max) = (0.0f32, 0u32, 0.0f32);
    // el mundo abierto se dibuja con el motor isométrico (ticket 067)
    let mut vista: Option<crate::iso::vista::Vista> = None;
    // el clic derecho mantenido sobre el suelo sigue al cursor (078)
    let mut siguiendo = false;
    // QZ_CLIC=x,y,cuadro (o enemigo,cuadro: sobre el primer enemigo)
    let clic_al_enemigo = std::env::var("QZ_CLIC").is_ok_and(|v| v.starts_with("enemigo"));
    let clic_simulado: Option<(f32, f32, u32)> = std::env::var("QZ_CLIC").ok().and_then(|v| {
        let n: Vec<f32> = v.split(',').filter_map(|x| x.trim().parse().ok()).collect();
        match n.len() {
            3 => Some((n[0], n[1], n[2] as u32)),
            1 if clic_al_enemigo => Some((0.0, 0.0, n[0] as u32)),
            _ => None,
        }
    });
    let mut sala_celdas: Vec<zone::Cell> = vec![];
    loop {
        let dt = if shot.is_some() { 1.0 / 60.0 } else { get_frame_time().min(1.0 / 30.0) };
        // los pilotos de la historia dan órdenes (077); los demás, teclas
        let mando = if tramo_pilot {
            w.auto_tramo(frames)
        } else if era_pilot {
            w.auto_era(frames)
        } else if prologo_pilot {
            w.auto_prologo(frames)
        } else if fight_pilot {
            orden::Mando::teclas(w.auto_fight(frames))
        } else if autopilot {
            orden::Mando::teclas(world::Input::auto(frames))
        } else {
            orden::Mando::teclas(world::Input::keyboard())
        };
        let (mut orden_del_cuadro, mut input) = (mando.orden, mando.input);
        // QZ_CLIC=x,y,cuadro: un clic derecho simulado en ese punto de la pantalla (pruebas del picking, 077)
        if let Some((cx, cy, _)) = clic_simulado.filter(|c| c.2 == frames) {
            if let Some(v) = vista.as_ref() {
                let al_enemigo = w.foes.iter().find(|f| f.alive()).and_then(|f| v.pantalla_de(orden::Objetivo::Enemigo(f.id)));
                let p = if clic_al_enemigo { al_enemigo.unwrap_or_default() } else { vec2(cx, cy) };
                let (punto, que) = (v.pantalla_a_mundo(p), v.objetivo_en(p));
                eprintln!("[clic] pantalla=({},{}) mundo={:?} casilla={:?} objetivo={que:?} heroe_casilla={:?}", p.x, p.y, punto, punto.map(|q| ((q.x / 16.0) as i32, (q.y / 16.0) as i32)), ((w.hero_center().x / 16.0) as i32, (w.hero_center().y / 16.0) as i32));
                orden_del_cuadro = punto.map(|q| orden::intencion_de_clic(que, q));
            }
        }
        // el mouse y las teclas de habilidad dan órdenes en el isométrico (077)
        if orden_del_cuadro.is_none() && !(autopilot || fight_pilot) {
            let raton = orden::Raton::leer();
            if let Some(v) = vista.as_ref().filter(|_| w.isometrica()) {
                orden_del_cuadro = orden::traducir(&raton, |p| v.pantalla_a_mundo(p), |p| v.objetivo_en(p), &mut siguiendo);
            }
            if let Some(v) = vista.as_mut() {
                // QZ_APUNTA=Q|W|E|R|D|F: esa tecla mantenida (capturas del indicador, 080)
                let fija = std::env::var("QZ_APUNTA").ok().and_then(|t| orden::Tecla::TODAS.iter().find(|(k, _)| format!("{k:?}") == t).map(|(k, _)| *k));
                v.apuntando = fija.or(raton.apuntando);
            }
        }
        // QZ_HABLAR=<cuadro>: pulsa "hablar" en ese cuadro (capturas de diálogos)
        if talk_at == Some(frames) {
            input.talk = true;
        }
        // QZ_AVANZA=n: pulsa "hablar" cada n cuadros (capturas de escenas)
        if advance_every.is_some_and(|n| n > 0 && frames > 0 && frames.is_multiple_of(n)) {
            input.talk = true;
        }
        let abierto = w.zone.abierto.clone();
        // el mundo abierto y las dimensiones se dibujan en isométrico (067, 072)
        let iso = w.isometrica();
        if iso {
            // las flechas van por la pantalla isométrica: arriba es (−1, −1) en el mundo (los pilotos ya mandan
            // direcciones del mundo)
            if !(autopilot || fight_pilot) {
                input = input.isometrica();
            }
            w.ground_ready = vista.as_ref().is_none_or(|v| v.listo());
        } else {
            // horneado del terreno repartido entre cuadros (≤ 8 ms por cuadro, ticket 029)
            let view = vec2(VW, VH);
            w.ground.step(&w.zone, w.world_cam(), view, 8.0);
            w.ground_ready = w.ground.visible_ready(w.world_cam(), view);
        }
        if let Some(mut s) = w.shop.take() {
            // la tienda detiene el mundo (ticket 055)
            s.tick(dt);
            let acto = *w.flags.get("acto").unwrap_or(&1);
            let rows = s.rows(&w.hero.inv, acto);
            let action = menu::read_input().and_then(|i| s.navigate(i, &rows));
            w.shop = Some(s);
            if let Some(a) = action {
                w.shop_action(a);
            }
            if let Some(s) = w.shop.as_mut() {
                let n = s.rows(&w.hero.inv, acto).len();
                s.clamp(n);
            }
        } else if w.offer.is_some() {
            // la oferta de un dios detiene el mundo hasta elegir
            if let Some(i) = menu::read_input() {
                w.offer_input(i);
            }
        } else if menu.open {
            // el mundo se detiene mientras el menú está abierto
            if let Some(i) = menu::read_input() {
                menu.party_n = w.party.members.len();
                menu.journal_n = quests::journal(&w.quests).len();
                menu.codice_n = w.codice_descubierto().len();
                match menu.navigate(i, &w.hero.inv) {
                    Some(menu::MenuAction::Equip(id)) => {
                        w.hero.inv.equip(&id);
                        w.hero.recompute();
                    }
                    Some(menu::MenuAction::Unequip(r)) => {
                        w.hero.inv.unequip(r);
                        w.hero.recompute();
                    }
                    Some(menu::MenuAction::Use(id)) => {
                        w.use_consumable(&id);
                    }
                    Some(menu::MenuAction::ToggleMember(i)) => {
                        w.party.toggle_active(i);
                        let (c, z) = (w.hero_center(), w.zone.clone());
                        w.party.gather(c, &z);
                    }
                    Some(menu::MenuAction::ToggleFullscreen) => {
                        fullscreen = !fullscreen;
                        set_fullscreen(fullscreen);
                        options.pantalla_completa = fullscreen;
                        let _ = save::save_options(&save_dir, &options);
                    }
                    Some(menu::MenuAction::Quit) => break,
                    Some(menu::MenuAction::Close) | None => {}
                }
                menu.clamp(&w.hero.inv);
            }
        } else {
            if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::I) || is_key_pressed(KeyCode::Tab) {
                menu.open_at(menu::Tab::Equipo);
            }
            w.mandar(dt, orden::Mando { orden: orden_del_cuadro, input });
        }
        // música de la zona con fundido cruzado y los efectos del cuadro (ticket 056); M silencia
        if let Some(a) = audio.as_mut() {
            if is_key_pressed(KeyCode::M) {
                a.toggle_mute();
                options.silencio = a.muted;
                let _ = save::save_options(&save_dir, &options);
            }
            a.update(music::theme_for(&w.zone), dt);
            for s in w.sfx.drain(..) {
                a.play(s);
            }
        } else {
            w.sfx.clear();
        }
        // guardar cuando el mundo lo pide (altar, caída)
        if w.want_save {
            w.want_save = false;
            if let Some(s) = slot {
                if let Err(e) = save::save_slot(&save_dir, s, &w.to_partida()) {
                    eprintln!("[guardado] no se pudo guardar la ranura {}: {e}", s + 1);
                }
            }
        }
        frames += 1;
        if tramo_pilot {
            let p = w.progreso_tramo();
            if p != vigia.0 {
                vigia = (p, frames);
            }
            let fin = w.flags.contains_key("fin_tramo") && w.scene.is_none();
            let traba = frames - vigia.1 > 60 * 180;
            if fin || traba {
                let l = &w.log;
                let muertes: u32 = l.muertes.iter().sum();
                eprintln!(
                    "[tramo] {} semilla={} cuadros={} minutos={:.1} historia={:.1} mazmorra={:.1} superficie={:.1} muertes={} cautivos={} nivel={} dios={} fps_medio={:.1} peor_cuadro={:.1}ms {}",
                    if fin { "FIN" } else { "TRABA" },
                    w.flags.get("semilla").copied().unwrap_or(0),
                    frames,
                    frames as f64 / 3600.0,
                    l.historia / 60.0,
                    l.mazmorra / 60.0,
                    l.superficie / 60.0,
                    muertes,
                    w.cautivos(),
                    w.hero.level.level,
                    w.dios,
                    if perf_sum > 0.0 { perf_n as f32 / perf_sum } else { 0.0 },
                    perf_max * 1000.0,
                    if traba { vigia.0.clone() } else { String::new() }
                );
                if traba {
                    std::process::exit(2);
                }
                break;
            }
        }
        // al cambiar de atavío se rearma el sprite del héroe
        let look = w.hero.inv.look();
        if (look.head, look.cape, look.weapon) != (worn_look.head, worn_look.cape, worn_look.weapon) {
            worn_look = look;
            art.hero = hero_art::HeroSprites::new(&look);
        }
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
        cam.render_target = Some(rt.clone());
        if iso {
            // diálogos, menús y tiendas encima del mundo isométrico: el lienzo cenital queda transparente
            set_camera(&cam);
            clear_background(Color::new(0.0, 0.0, 0.0, 0.0));
        } else {
            w.draw_world(&rt, &art);
            light.lights = w.lights();
            light.render(w.world_cam(), w.ground.look.ambient);
            set_camera(&cam);
            light.composite();
        }
        w.draw_hud(&art);
        if menu.open {
            let daily = {
                let jdn = crate::calendar::today_jdn(macroquad::miniquad::date::now());
                w.tonalli.get(&crate::calendar::date_key(jdn)).map(|r| {
                    let best = r.mejor.map(|s| format!("{}:{:02}", s as u32 / 60, s as u32 % 60)).unwrap_or_else(|| "—".into());
                    (crate::calendar::Tonalli::of(jdn).name(), format!("récord {best} · {} intentos", r.intentos))
                })
            };
            let codice = w.codice_descubierto();
            let info = menu::StatusInfo { ending: endings::reached(&w.flags).map(|f| f.name()), daily: daily.as_ref().map(|(a, b)| (a.as_str(), b.as_str())), log: &w.log, codice: &codice };
            menu::draw(&menu, &w.hero, &w.party, &quests::journal(&w.quests), &info, w.time + frames as f32 / 60.0);
        }
        if let Some(o) = &w.offer {
            gifts::draw_offer(o, w.time + frames as f32 / 60.0);
        }
        if let Some(s) = &w.shop {
            shop::draw(s, &w.hero.inv, w.hero.cacao, *w.flags.get("acto").unwrap_or(&1));
        }
        set_default_camera();
        clear_background(BLACK);
        // la vista se crea una vez y cambia de mundo o de sala sin rehacerse (sus personajes ya armados se quedan, 076)
        if let Some(m) = &abierto {
            match vista.as_mut() {
                Some(v) if v.mundo().is_some_and(|vm| std::sync::Arc::ptr_eq(vm, m)) => {}
                Some(v) => v.cambiar_mundo(m.clone()),
                None => vista = Some(crate::iso::vista::Vista::new(m.clone())),
            }
        } else if iso {
            // una sala del Mictlán: cambia al cambiar de sala o al abrirse una puerta (072)
            if vista.as_ref().and_then(|v| v.sala_id()) != Some(w.zone.id.as_str()) || sala_celdas != w.zone.cells {
                sala_celdas = w.zone.cells.clone();
                match vista.as_mut() {
                    Some(v) => v.cambiar_sala(&w.zone),
                    None => vista = Some(crate::iso::vista::Vista::sala(&w.zone)),
                }
            }
        }
        if iso {
            if let Some(v) = vista.as_mut() {
                // lo nuevo del códice, en los avisos de la izquierda (075)
                for id in w.codice_avisos.drain(..) {
                    if let Some(e) = codice::entrada(&id) {
                        v.hud.aviso(&format!("{} · {}", e.nombre, e.etiqueta.nombre()));
                    }
                }
                v.dibujar(&w, dt, |_| w.draw_fx_iso());
            }
        }
        w.codice_avisos.clear();
        let s = crate::art::fit_scale(screen_width(), screen_height());
        let (sw, sh) = (RW as f32 * s, RH as f32 * s);
        let ox = ((screen_width() - sw) / 2.0).floor();
        let oy = ((screen_height() - sh) / 2.0).floor();
        draw_texture_ex(&rt.texture, ox, oy, WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: true, ..Default::default() });
        // el cursor del juego encima de todo (079)
        if iso {
            show_mouse(false);
            crate::iso::hud::cursor(orden::posicion_raton(), vista.as_ref().and_then(|v| v.bajo_cursor));
        } else {
            show_mouse(true);
        }
        let real_dt = get_frame_time();
        if frames > 30 {
            perf_sum += real_dt;
            // QZ_LENTOS=1: avisa de cada cuadro de más de 50 ms y dónde ocurrió (076)
            if real_dt > 0.05 && std::env::var("QZ_LENTOS").is_ok() {
                eprintln!("[lento] cuadro={frames} {:.0}ms zona={} {}", real_dt * 1000.0, w.zone.id, w.progreso_tramo());
            }
            perf_n += 1;
            perf_max = perf_max.max(real_dt);
        }
        if let Some(path) = &shot {
            // en el mundo abierto la captura espera a que esté horneado lo que se ve
            if frames >= shot_frame && vista.as_ref().is_none_or(|v| v.listo()) {
                get_screen_data().export_png(path);
                if perf_n > 0 {
                    eprintln!("[debug] rendimiento: fps_medio={:.1} peor_cuadro={:.1}ms horneado_peor={:.1}ms", perf_n as f32 / perf_sum, perf_max * 1000.0, w.ground.worst_ms);
                }
                eprintln!("[debug] cenital frames={} zona={} heroe=({:.1},{:.1}) mira={:?} vida={} caidas={} avisos={:?} tonalli={:.0} frenesi={:.0} enemigos_vivos={} preparando={} orden={:?}", frames, w.zone.id, w.hero.pos.x, w.hero.pos.y, w.hero.facing, w.hero.hp, w.hero.falls, w.seen, w.hero.tonalli, w.hero.frenzy, w.foes.iter().filter(|f| f.alive()).count(), w.foes.iter().filter(|f| f.winding_up()).count(), w.orden);
                break;
            }
        }
        if is_quit_requested() {
            break;
        }
        next_frame().await;
    }
}

fn parse_equip(e: &str) -> crate::items::Equip {
    use crate::items::Set;
    let set = |s: &str| match s {
        "viento" => Set::Viento,
        "fuego" => Set::Fuego,
        "jade" => Set::Jade,
        _ => Set::Quetzal,
    };
    let parts: Vec<&str> = e.split(',').collect();
    match parts.as_slice() {
        [h, c, w] => crate::items::Equip { head: set(h), cape: set(c), weapon: set(w) },
        _ => crate::items::Equip { head: set(e), cape: set(e), weapon: set(e) },
    }
}

/// Hoja de animaciones de una dirección: una fila por animación, con su nombre.
async fn sheet(art: &hero_art::HeroSprites, which: &str, eq: &crate::items::Equip) {
    let rt = render_target(RW, RH);
    rt.texture.set_filter(FilterMode::Nearest);
    let (dir, title) = match which {
        "espaldas" => (&art.espaldas, "De espaldas (arriba)"),
        "lado" => (&art.lado, "De lado (derecha; la izquierda es espejo)"),
        _ => (&art.frente, "De frente (abajo)"),
    };
    let shot = std::env::var("QZ_SHOT").ok();
    let mut frames = 0;
    loop {
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
        cam.render_target = Some(rt.clone());
        set_camera(&cam);
        clear_background(crate::art::hex(0x2a2630));
        crate::font::draw(&format!("{title} · {:?}/{:?}/{:?}", eq.head, eq.cape, eq.weapon), 6.0, 4.0, 1.0, crate::art::hex(0xf2e6c9));
        for (r, (name, sprs)) in hero_art::sheet_rows(dir).iter().enumerate() {
            let y = 50.0 + r as f32 * 33.0;
            draw_rectangle(0.0, y - 1.0, VW, 1.0, Color::new(1.0, 1.0, 1.0, 0.06));
            crate::font::draw(name, 4.0, y - 14.0, 1.0, crate::art::hex(0xb8aa90));
            for (i, s) in sprs.iter().enumerate() {
                s.draw(92.0 + i as f32 * 48.0, y, false, 0.5, WHITE, false);
            }
        }
        set_default_camera();
        clear_background(BLACK);
        let sc = crate::art::fit_scale(screen_width(), screen_height());
        let (sw, sh) = (RW as f32 * sc, RH as f32 * sc);
        draw_texture_ex(&rt.texture, ((screen_width() - sw) / 2.0).floor(), ((screen_height() - sh) / 2.0).floor(), WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: true, ..Default::default() });
        frames += 1;
        if let Some(p) = &shot {
            if frames >= 3 {
                get_screen_data().export_png(p);
                break;
            }
        }
        if is_key_pressed(KeyCode::Escape) || is_quit_requested() {
            break;
        }
        next_frame().await;
    }
}

/// Hoja de enemigos: por tipo, de frente, de espaldas y de lado, caminando, preparando, golpeando y herido.
async fn foe_sheet(art: &Art, page: usize) {
    let rt = render_target(RW, RH);
    rt.texture.set_filter(FilterMode::Nearest);
    let shot = std::env::var("QZ_SHOT").ok();
    let mut frames = 0;
    loop {
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
        cam.render_target = Some(rt.clone());
        set_camera(&cam);
        clear_background(crate::art::hex(0x2a2630));
        crate::font::draw("Enemigos: frente · espaldas · lado (caminar, preparar, golpear, daño)", 6.0, 4.0, 1.0, crate::art::hex(0xf2e6c9));
        for (r, (kind, set)) in art.foes.iter().skip(page * 5).take(5).enumerate() {
            let y = 48.0 + r as f32 * 36.0;
            let levels: Vec<String> = (1..=9u8).filter(|l| foe::level_enemies(*l).contains(kind)).map(|l| l.to_string()).collect();
            crate::font::draw(&format!("{kind:?}"), 4.0, y - 14.0, 1.0, crate::art::hex(0xb8aa90));
            crate::font::draw(&format!("niv. {}", levels.join(",")), 4.0, y - 4.0, 1.0, crate::art::hex(0x8a7c68));
            for (c, d) in [&set.frente, &set.espaldas, &set.lado].iter().enumerate() {
                for (k, s) in [&d.walk[0], &d.windup, &d.strike, &d.hurt].iter().enumerate() {
                    s.draw(78.0 + c as f32 * 104.0 + k as f32 * 24.0, y - kind.hover() * 0.5, false, 0.5, WHITE, false);
                }
            }
        }
        set_default_camera();
        clear_background(BLACK);
        let sc = crate::art::fit_scale(screen_width(), screen_height());
        let (sw, sh) = (RW as f32 * sc, RH as f32 * sc);
        draw_texture_ex(&rt.texture, ((screen_width() - sw) / 2.0).floor(), ((screen_height() - sh) / 2.0).floor(), WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: true, ..Default::default() });
        frames += 1;
        if let Some(p) = &shot {
            if frames >= 3 {
                get_screen_data().export_png(p);
                break;
            }
        }
        if is_key_pressed(KeyCode::Escape) || is_quit_requested() {
            break;
        }
        next_frame().await;
    }
}

/// Hoja de los compañeros (ticket 047): frente, espaldas y lado (reposo, dos pasos y golpe) y los retratos.
async fn ally_sheet(art: &Art) {
    let rt = render_target(RW, RH);
    rt.texture.set_filter(FilterMode::Nearest);
    let shot = std::env::var("QZ_SHOT").ok();
    let mut frames = 0;
    loop {
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
        cam.render_target = Some(rt.clone());
        set_camera(&cam);
        clear_background(crate::art::hex(0x2a2630));
        crate::font::draw("Compañeros: frente · espaldas · lado (reposo, pasos, golpe)", 6.0, 4.0, 1.0, crate::art::hex(0xf2e6c9));
        for (r, (kind, set)) in art.allies.iter().filter(|a| !a.1.side_only).enumerate() {
            let y = 50.0 + r as f32 * 38.0;
            for (k, word) in kind.name().split(' ').enumerate() {
                crate::font::draw(word, 4.0, y - 12.0 + k as f32 * 9.0, 1.0, crate::art::hex(0xb8aa90));
            }
            for (c, d) in [&set.frente, &set.espaldas, &set.lado].iter().enumerate() {
                for (k, s) in [&d.idle[0], &d.walk[0], &d.walk[2], &d.strike].iter().enumerate() {
                    s.draw(80.0 + c as f32 * 100.0 + k as f32 * 22.0, y + 4.0, false, 0.5, WHITE, false);
                }
            }
        }
        // retratos
        for (i, (_, p)) in art.portraits.iter().enumerate() {
            let (x, y) = (6.0 + (i % 11) as f32 * 34.0, 150.0 + (i / 11) as f32 * 34.0);
            p.draw(x, y, false, 0.5, WHITE, false);
        }
        set_default_camera();
        clear_background(BLACK);
        let sc = crate::art::fit_scale(screen_width(), screen_height());
        let (sw, sh) = (RW as f32 * sc, RH as f32 * sc);
        draw_texture_ex(&rt.texture, ((screen_width() - sw) / 2.0).floor(), ((screen_height() - sh) / 2.0).floor(), WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: true, ..Default::default() });
        frames += 1;
        if let Some(p) = &shot {
            if frames >= 3 {
                get_screen_data().export_png(p);
                break;
            }
        }
        if is_key_pressed(KeyCode::Escape) || is_quit_requested() {
            break;
        }
        next_frame().await;
    }
}

/// Pantalla de ranuras: 3 aventuras con su zona, nivel y tiempo jugado, o vacías. Devuelve la elegida, o `None`
/// si se sale.
async fn choose_slot(dir: &std::path::Path, backed_up: bool, last: Option<usize>) -> Option<usize> {
    let rt = render_target(RW, RH);
    rt.texture.set_filter(FilterMode::Nearest);
    let slots: Vec<Option<save::Partida>> = (0..save::SLOTS).map(|s| save::load_slot(dir, s).0).collect();
    let mut cur = last.unwrap_or(0).min(save::SLOTS - 1);
    let mut t = 0.0f32;
    let shot = std::env::var("QZ_SHOT").ok();
    let mut frames = 0;
    loop {
        t += get_frame_time();
        frames += 1;
        if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
            cur = (cur + save::SLOTS - 1) % save::SLOTS;
        }
        if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::S) {
            cur = (cur + 1) % save::SLOTS;
        }
        if [KeyCode::Enter, KeyCode::KpEnter, KeyCode::Z, KeyCode::E].iter().any(|k| is_key_pressed(*k)) {
            return Some(cur);
        }
        if is_key_pressed(KeyCode::Escape) || is_quit_requested() {
            return None;
        }
        let mut cam = Camera2D::from_display_rect(Rect::new(0.0, 0.0, VW, VH));
        cam.render_target = Some(rt.clone());
        set_camera(&cam);
        clear_background(crate::art::hex(0x0b0a10));
        crate::codice::ornate_frame(10.0, 10.0, VW - 20.0, VH - 20.0, crate::art::hex(menu::GOLD));
        crate::font::draw_centered("Quetzalcóatl", VW / 2.0, 26.0, 2.0, crate::art::hex(menu::GOLD));
        crate::font::draw_centered("Elige tu aventura", VW / 2.0, 50.0, 1.0, crate::art::hex(menu::DIM));
        for (i, p) in slots.iter().enumerate() {
            let y = 72.0 + i as f32 * 32.0;
            if i == cur {
                draw_rectangle(40.0, y - 4.0, VW - 80.0, 26.0, menu::SEL);
            }
            crate::font::draw(&format!("Ranura {}", i + 1), 50.0, y, 1.0, crate::art::hex(menu::GOLD));
            let line = p.as_ref().map(save::summary).unwrap_or_else(|| "Vacía · empezar una aventura nueva".into());
            crate::font::draw(&line, 50.0, y + 10.0, 1.0, crate::art::hex(if p.is_some() { menu::TEXT } else { menu::DIM }));
        }
        if backed_up {
            crate::font::draw_centered("Tu progreso del juego anterior quedó respaldado en save.v1.bak.", VW / 2.0, VH - 34.0, 1.0, crate::art::hex(menu::DIM));
        }
        if ((t * 2.0) as i32) % 4 != 3 {
            crate::font::draw_centered("Arriba/abajo: elegir   Enter: jugar   Esc: salir", VW / 2.0, VH - 22.0, 1.0, crate::art::hex(menu::DIM));
        }
        set_default_camera();
        clear_background(BLACK);
        let sc = crate::art::fit_scale(screen_width(), screen_height());
        let (sw, sh) = (RW as f32 * sc, RH as f32 * sc);
        draw_texture_ex(&rt.texture, ((screen_width() - sw) / 2.0).floor(), ((screen_height() - sh) / 2.0).floor(), WHITE, DrawTextureParams { dest_size: Some(vec2(sw, sh)), flip_y: true, ..Default::default() });
        if let Some(p) = &shot {
            if frames > 3 {
                get_screen_data().export_png(p);
                return None;
            }
        }
        next_frame().await;
    }
}
