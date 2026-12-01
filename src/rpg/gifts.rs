//! Dones de los dioses y Códices en el modo cenital (ticket 042, D4 de `docs/definiciones/rpg-cenital.md`).
//!
//! Se reutilizan el catálogo, las rarezas, las ofertas y los enganches puros de `boons.rs` y `codex.rs` del juego
//! anterior. Lo que dependía del eje vertical (saltar, lanzar, clavar, esquivar en el aire) se **adapta** a la vista
//! cenital: Coatlicue pasa a gobernar la **carga** (el giro) y la defensa. Cada don y cada Códice tiene aquí su
//! estado (se queda, se adapta o se reemplaza) y su texto para el modo cenital.
//!
//! Los dones y Códices duran la visita a la mazmorra: se pierden al salir o al caer.

use macroquad::prelude::*;

use crate::boons::{self, BoonId, Build, God, Owned};
use crate::codex::{CodexId, Codices};
use crate::rng::Rng;

/// Qué pasó con cada don o Códice al llevarlo a la vista cenital.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Estado {
    Queda,
    Adapta,
    Reemplaza,
}

/// Estado y texto cenital de un don.
pub fn boon_adaptation(id: BoonId) -> (Estado, &'static str) {
    use BoonId::*;
    use Estado::*;
    match id {
        PasoDelViento => (Queda, "Cada esquiva suelta un vendaval alrededor que hace {n} de daño."),
        RafagaCortante => (Queda, "Tu esquiva corta a quien atraviesas: {n} de daño."),
        DobleSalto => (Reemplaza, "Plumas de quetzal: tu esquiva llega 50% más lejos."),
        PiesLigeros => (Queda, "+{n}% de velocidad y la esquiva se recarga más rápido."),
        Torbellino => (Adapta, "Tu especial deja un remolino a tu alrededor 3 s que destroza a quien se acerque."),
        EsquivaDivina => (Queda, "La esquiva perfecta da {n} de tonalli y el contraataque pega x3."),
        RayoDeTlaloc => (Queda, "El tercer golpe de cada combo llama un rayo: {n} de daño."),
        TormentaEncadenada => (Queda, "Tus golpes tienen {n}% de saltar como rayo a 2 enemigos cercanos."),
        LluviaFertil => (Queda, "Cada enemigo derrotado tiene {n}% de curarte 2 de vida."),
        Granizo => (Queda, "+{n} de daño a tus golpes."),
        Diluvio => (Queda, "Tus golpes mojan; los rayos hacen {n}% más daño a los mojados."),
        SerpienteDeFuego => (Adapta, "Tu especial lanza además una Xiuhcóatl que quema. +{n} de daño."),
        FiloArdiente => (Queda, "Tus golpes queman y hacen +1 de daño."),
        Combustion => (Queda, "Los enemigos que mueren quemándose explotan."),
        FuegoNuevo => (Adapta, "Tu especial hace caer fuego del cielo frente a ti."),
        BrasaEterna => (Queda, "Las quemaduras hacen x{n} de daño."),
        SerpienteDoble => (Adapta, "La Xiuhcóatl de tu especial sale de dos en dos."),
        FaldaDeSerpientes => (Adapta, "Tu giro cargado suelta serpientes que muerden: +{n} de daño."),
        ClavadoSismico => (Adapta, "Tu giro cargado abarca más y hace +{n} de daño."),
        PielDeJade => (Queda, "+{n} de vida máxima."),
        EscudoDeJade => (Queda, "Un escudo absorbe un golpe; se recarga en 8 s."),
        Renacer => (Queda, "Al caer en la mazmorra, renaces una vez con la mitad de vida."),
        SangrePreciosa => (Queda, "Cada enemigo derrotado da 10 de tonalli y puede curarte."),
        EspejoHumeante => (Queda, "+60% de daño. Pacto: recibes +1 de daño por golpe."),
        NocheSinLuna => (Queda, "El frenesí se llena el doble de rápido. Pacto: no te curas en esta mazmorra."),
        CorazonDeJaguar => (Queda, "20% de golpes críticos (x2). Pacto: -4 de vida máxima."),
        HumoNegro => (Adapta, "El frenesí dura 12 s y te cura. Pacto: recibir daño vacía la barra de frenesí."),
        Huracan => (Queda, "Al esquivar, rayos caen sobre los enemigos cercanos: {n} de daño."),
        LluviaDeFuego => (Queda, "Tus rayos queman."),
        SerpienteDeLava => (Adapta, "Tu giro cargado deja a los enemigos ardiendo."),
        VendavalDeTierra => (Adapta, "Tu giro cargado jala a los enemigos cercanos hacia ti."),
    }
}

/// Estado y texto cenital de un Códice.
pub fn codex_adaptation(c: CodexId) -> (Estado, &'static str) {
    use CodexId::*;
    use Estado::*;
    match c {
        Espejo => (Queda, "Tras una esquiva perfecta, el siguiente don que tomes se duplica."),
        Serpiente => (Adapta, "El tercer golpe del combo aturde 0.6 s."),
        Jaguar => (Adapta, "Recibir daño ya no te frena, pero curas la mitad."),
        Lluvia => (Queda, "Cada enemigo que muere suelta un rayo sobre el más cercano."),
        Viento => (Adapta, "Tu esquiva se recarga al instante, pero cuesta 10 de tonalli."),
        FuegoNuevo => (Queda, "Durante el frenesí, cada enemigo derrotado lo alarga 1 s."),
        Obsidiana => (Queda, "Cada quinto golpe es crítico."),
        Colibri => (Reemplaza, "Cada esquiva deja una ráfaga donde empezó: 2 de daño."),
        Luna => (Adapta, "Los enemigos aturdidos reciben el doble de daño."),
        Maiz => (Queda, "Limpiar una sala sin recibir daño da +4 de vida máxima (hasta +12)."),
        Huesos => (Reemplaza, "El cacao vale el doble, pero los consumibles curan la mitad."),
        Sol => (Adapta, "Si limpias una sala en menos de 30 s, sus enemigos dan el doble de experiencia."),
        Ehecatl => (Adapta, "El tercer golpe del combo lanza una cuchilla de viento."),
    }
}

/// Texto cenital de un don con su valor según la rareza.
pub fn describe(o: &Owned) -> String {
    // la vida del juego anterior era en corazones; aquí cada corazón vale 3
    let v = boons::value(o.id, o.rarity) * if o.id == BoonId::PielDeJade { 3 } else { 1 };
    boon_adaptation(o.id).1.replace("{n}", &v.to_string())
}

/// Dones y Códices de la visita actual a la mazmorra.
#[derive(Clone, Debug, Default)]
pub struct Gifts {
    pub build: Build,
    pub codices: Codices,
    /// Renacer ya usado en esta mazmorra.
    pub reborn: bool,
    /// Escudo de jade: segundos para recargarse (0 = listo).
    pub shield_cd: f32,
    /// Espejo: hubo esquiva perfecta y el siguiente don se duplica.
    pub mirror_pending: bool,
    /// Maíz: vida máxima ganada en esta mazmorra.
    pub maize: i32,
    /// Golpes acertados (Obsidiana: cada quinto es crítico).
    pub hits: u32,
}

/// Oferta pendiente en una sala de don: un dios y sus dones a elegir.
#[derive(Clone, Debug)]
pub struct Offer {
    pub god: God,
    pub options: Vec<Owned>,
    pub cursor: usize,
    /// Sala de la que sale (una oferta por sala).
    pub room: usize,
}

/// Arma la oferta de una sala de don (el dios lo decide la semilla de la sala).
pub fn make_offer(b: &Build, seed: u64, level: u8, room: usize) -> Offer {
    let mut r = Rng::new(seed);
    // Tezcatlipoca aparece a veces, sus pactos solo desde el nivel 3
    let god = if level >= 3 && r.chance(0.2) { God::Tezcatlipoca } else { boons::GODS[r.next_u32() as usize % boons::GODS.len()] };
    let options = boons::offer(god, b, &mut r, level, false);
    Offer { god, options, cursor: 0, room }
}

/// Elige un Códice que aún no se tenga.
pub fn pick_codex(c: &Codices, seed: u64) -> Option<CodexId> {
    let missing = c.missing();
    if missing.is_empty() {
        return None;
    }
    let mut r = Rng::new(seed);
    Some(missing[r.next_u32() as usize % missing.len()])
}

/// Dibuja la oferta de un dios (cámara de pantalla activa).
pub fn draw_offer(o: &Offer, time: f32) {
    use crate::art::{hex, VH, VW};
    use crate::font;
    draw_rectangle(0.0, 0.0, VW, VH, Color::new(0.0, 0.0, 0.0, 0.55));
    let col = hex(o.god.color());
    font::draw_centered(&format!("{} te ofrece un don", o.god.name()), VW / 2.0, 22.0, 1.0, col);
    let n = o.options.len().max(1) as f32;
    let w = 108.0;
    let gap = 8.0;
    let x0 = VW / 2.0 - (n * w + (n - 1.0) * gap) / 2.0;
    for (i, op) in o.options.iter().enumerate() {
        let x = x0 + i as f32 * (w + gap);
        let y = 44.0;
        let h = 100.0;
        draw_rectangle(x, y, w, h, Color::new(0.05, 0.035, 0.07, 0.96));
        if i == o.cursor {
            draw_rectangle(x, y, w, h, Color::new(0.28, 0.16, 0.3, 0.6));
        }
        crate::codice::ornate_frame(x, y, w, h, if i == o.cursor { col } else { crate::art::mix(col, BLACK, 0.5) });
        let d = boons::def(op.id);
        for (k, l) in font::wrap(d.name, 24).iter().enumerate() {
            font::draw_centered(l, x + w / 2.0, y + 10.0 + k as f32 * 9.0, 1.0, hex(0xf2c14e));
        }
        font::draw_centered(op.rarity.name(), x + w / 2.0, y + 30.0, 1.0, hex(op.rarity.color()));
        for (k, l) in font::wrap(&describe(op), 25).iter().enumerate() {
            font::draw(l, x + 7.0, y + 44.0 + k as f32 * 9.0, 1.0, hex(0xf2e6c9));
        }
        if let Some(c) = d.curse {
            let _ = c;
            font::draw_centered("Pacto", x + w / 2.0, y + h - 14.0, 1.0, hex(0xff7a6a));
        }
    }
    if ((time * 2.0) as i32) % 4 != 3 {
        font::draw_centered("Izq/der: elegir   Enter: aceptar", VW / 2.0, VH - 20.0, 1.0, hex(0xb8aa90));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_boon_and_codex_has_a_top_down_text_with_glyphs() {
        for d in boons::CATALOG.iter() {
            let (_, t) = boon_adaptation(d.id);
            assert!(!t.is_empty());
            assert!(t.chars().all(crate::font::has_glyph), "{:?}", d.id);
            // si el texto muestra un valor, el valor existe
            if t.contains("{n}") {
                assert!(boons::value(d.id, boons::Rarity::Comun) > 0, "{:?}", d.id);
            }
            // nada de saltos ni clavados en la vista cenital
            assert!(!t.contains("salto") && !t.contains("clavado") && !t.contains("en el aire"), "{:?}: {t}", d.id);
        }
        for c in crate::codex::ALL {
            let (_, t) = codex_adaptation(c);
            assert!(t.chars().all(crate::font::has_glyph), "{c:?}");
            assert!(!t.contains("en el aire") && !t.contains("salto"), "{c:?}: {t}");
        }
        // los que dependían del eje vertical no se quedan igual
        for id in [BoonId::DobleSalto, BoonId::FaldaDeSerpientes, BoonId::ClavadoSismico, BoonId::SerpienteDeLava, BoonId::VendavalDeTierra] {
            assert_ne!(boon_adaptation(id).0, Estado::Queda, "{id:?}");
        }
        for c in [CodexId::Serpiente, CodexId::Viento, CodexId::Colibri, CodexId::Luna] {
            assert_ne!(codex_adaptation(c).0, Estado::Queda, "{c:?}");
        }
    }

    #[test]
    fn the_jade_skin_text_matches_the_life_it_gives() {
        let o = Owned { id: BoonId::PielDeJade, rarity: boons::Rarity::Comun };
        assert_eq!(describe(&o), format!("+{} de vida máxima.", boons::value(BoonId::PielDeJade, boons::Rarity::Comun) * 3));
    }

    #[test]
    fn an_offer_brings_options_from_one_god_and_codices_do_not_repeat() {
        let b = Build::default();
        for s in 0..50 {
            let o = make_offer(&b, s, 4, 0);
            assert!(!o.options.is_empty());
            for op in &o.options {
                let d = boons::def(op.id);
                assert!(d.god == o.god || d.partner == Some(o.god));
            }
        }
        let mut c = Codices::default();
        for s in 0..13 {
            let x = pick_codex(&c, s).unwrap();
            assert!(!c.has(x));
            c.add(x);
        }
        assert_eq!(pick_codex(&c, 99), None, "ya no quedan");
    }
}
