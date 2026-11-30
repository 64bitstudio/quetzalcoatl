//! Tonalli del día y los Cinco Soles (ticket 011, HU-10 y HU-11 de `docs/definiciones/roguelite-mictlan.md`).
//!
//! **Tonalpohualli**: cuenta de 260 días (número 1–13 × 20 signos). Se calcula desde el número de día juliano con
//! la correlación **GMT 584283** (la misma de la cuenta larga maya; el 13.0.0.0.0 cayó en 4 Ajaw = 4 Xóchitl).
//! Con ella el 21-dic-2012 es 4 Xóchitl y la caída de México-Tenochtitlan (13-ago-1521 juliano) es 1 Cóatl,
//! la fecha que registran las fuentes.
//!
//! El día del juego se cuenta con la hora del centro de México (UTC−6, sin horario de verano), igual para todos.
//! La partida diaria usa una semilla y un modificador que dependen solo de la fecha. Lógica pura y probada.

use crate::rng::mix_seed;

/// Los 20 signos (nombre en náhuatl, significado).
pub const SIGNS: [(&str, &str); 20] = [
    ("Cipactli", "lagarto"),
    ("Ehécatl", "viento"),
    ("Calli", "casa"),
    ("Cuetzpalin", "lagartija"),
    ("Cóatl", "serpiente"),
    ("Miquiztli", "muerte"),
    ("Mázatl", "venado"),
    ("Tochtli", "conejo"),
    ("Atl", "agua"),
    ("Itzcuintli", "perro"),
    ("Ozomatli", "mono"),
    ("Malinalli", "hierba"),
    ("Ácatl", "caña"),
    ("Océlotl", "jaguar"),
    ("Cuauhtli", "águila"),
    ("Cozcacuauhtli", "zopilote"),
    ("Ollin", "movimiento"),
    ("Técpatl", "pedernal"),
    ("Quiáhuitl", "lluvia"),
    ("Xóchitl", "flor"),
];

pub const GMT: i64 = 584_283;
/// Huso del día del juego: centro de México (UTC−6).
pub const DAY_OFFSET_S: f64 = -6.0 * 3600.0;

/// Número de día juliano de una fecha del calendario gregoriano (proléptico).
#[cfg(test)]
pub fn jdn(y: i64, m: i64, d: i64) -> i64 {
    let a = (14 - m) / 12;
    let y2 = y + 4800 - a;
    let m2 = m + 12 * a - 3;
    d + (153 * m2 + 2) / 5 + 365 * y2 + y2 / 4 - y2 / 100 + y2 / 400 - 32045
}

/// Fecha gregoriana de un día juliano.
pub fn civil(jdn: i64) -> (i64, i64, i64) {
    let a = jdn + 32044;
    let b = (4 * a + 3) / 146_097;
    let c = a - 146_097 * b / 4;
    let d = (4 * c + 3) / 1461;
    let e = c - 1461 * d / 4;
    let m = (5 * e + 2) / 153;
    let day = e - (153 * m + 2) / 5 + 1;
    let month = m + 3 - 12 * (m / 10);
    let year = 100 * b + d - 4800 + m / 10;
    (year, month, day)
}

/// Día juliano de "hoy" a partir de segundos Unix.
pub fn today_jdn(unix_s: f64) -> i64 {
    // 1970-01-01 = JDN 2440588
    ((unix_s + DAY_OFFSET_S) / 86_400.0).floor() as i64 + 2_440_588
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Tonalli {
    /// 1–13.
    pub number: u8,
    /// Índice en `SIGNS` (0 = Cipactli).
    pub sign: usize,
}

impl Tonalli {
    pub fn of(jdn: i64) -> Tonalli {
        let o = jdn - GMT;
        Tonalli { number: ((o + 3).rem_euclid(13) + 1) as u8, sign: (o + 19).rem_euclid(20) as usize }
    }
    pub fn name(self) -> String {
        format!("{} {}", self.number, SIGNS[self.sign].0)
    }
    pub fn day_mod(self) -> DayMod {
        DAY_MODS[self.sign]
    }
}

pub fn date_key(jdn: i64) -> String {
    let (y, m, d) = civil(jdn);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Semilla de la partida diaria: igual para todos ese día.
pub fn daily_seed(jdn: i64) -> u64 {
    mix_seed((jdn as u64) ^ 0x544f_4e41_4c4c_4900)
}

/// Modificador temático del signo del día.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DayMod {
    /// Cipactli: enemigos con 25 % más vida.
    Escamas,
    /// Ehécatl: ráfagas de viento en todas las salas.
    Rafagas,
    /// Calli: +1 vida máxima.
    Hogar,
    /// Cuetzpalin: la esquiva se recarga 30 % más rápido.
    Escurridizo,
    /// Cóatl: el combo aguanta 50 % más.
    Enroscado,
    /// Miquiztli: −1 vida máxima, pero los huesos valen el doble.
    Muerte,
    /// Mázatl: 15 % más velocidad.
    Veloz,
    /// Tochtli: un salto aéreo extra.
    Brinco,
    /// Atl: agua en los fosos y arenas de todos los niveles.
    Crecida,
    /// Itzcuintli: Xólotl te revive una vez más por nivel.
    Guia,
    /// Ozomatli: cada sala despejada suelta cacao extra.
    Travesura,
    /// Malinalli: curas 1 al despejar cada sala.
    Remedio,
    /// Ácatl: lluvia de flechas en todas las salas.
    Flechas,
    /// Océlotl: más jaguares.
    Jaguares,
    /// Cuauhtli: más águilas.
    Aguilas,
    /// Cozcacuauhtli: los huesos rescatados valen 50 % más.
    Carrona,
    /// Ollin: el frenesí se llena el doble de rápido.
    Movimiento,
    /// Técpatl: navajas de pedernal en el suelo de todas las salas.
    Pedernal,
    /// Quiáhuitl: los enemigos llegan mojados (los rayos de Tláloc pegan más).
    Aguacero,
    /// Xóchitl: las bendiciones aparecen una rareza más alta.
    Florido,
}

pub const DAY_MODS: [DayMod; 20] = [
    DayMod::Escamas,
    DayMod::Rafagas,
    DayMod::Hogar,
    DayMod::Escurridizo,
    DayMod::Enroscado,
    DayMod::Muerte,
    DayMod::Veloz,
    DayMod::Brinco,
    DayMod::Crecida,
    DayMod::Guia,
    DayMod::Travesura,
    DayMod::Remedio,
    DayMod::Flechas,
    DayMod::Jaguares,
    DayMod::Aguilas,
    DayMod::Carrona,
    DayMod::Movimiento,
    DayMod::Pedernal,
    DayMod::Aguacero,
    DayMod::Florido,
];

impl DayMod {
    pub fn describe(self) -> &'static str {
        match self {
            DayMod::Escamas => "Los enemigos tienen 25 % más vida.",
            DayMod::Rafagas => "Ráfagas de viento en todas las salas.",
            DayMod::Hogar => "+1 vida máxima.",
            DayMod::Escurridizo => "La esquiva se recarga 30 % más rápido.",
            DayMod::Enroscado => "El combo aguanta 50 % más.",
            DayMod::Muerte => "−1 vida máxima, pero los huesos valen el doble.",
            DayMod::Veloz => "15 % más velocidad.",
            DayMod::Brinco => "Un salto aéreo extra.",
            DayMod::Crecida => "Agua en los fosos y arenas de todos los niveles.",
            DayMod::Guia => "Xólotl te revive una vez más por nivel.",
            DayMod::Travesura => "Cada sala despejada suelta cacao extra.",
            DayMod::Remedio => "Curas 1 al despejar cada sala.",
            DayMod::Flechas => "Lluvia de flechas en todas las salas.",
            DayMod::Jaguares => "Más jaguares en las oleadas.",
            DayMod::Aguilas => "Más águilas en las oleadas.",
            DayMod::Carrona => "Los huesos rescatados valen 50 % más.",
            DayMod::Movimiento => "El frenesí se llena el doble de rápido.",
            DayMod::Pedernal => "Navajas de pedernal en el suelo de todas las salas.",
            DayMod::Aguacero => "Los enemigos llegan mojados: los rayos de Tláloc pegan más.",
            DayMod::Florido => "Las bendiciones aparecen una rareza más alta.",
        }
    }
}

/// Huesos que cuentan al final según el modificador del día (Miquiztli ×2, Cozcacuauhtli ×1.5).
pub fn bones_with_day(bones: u32, day: Option<DayMod>) -> u32 {
    match day {
        Some(DayMod::Muerte) => bones * 2,
        Some(DayMod::Carrona) => bones * 3 / 2,
        _ => bones,
    }
}

/// Línea para compartir el resultado del día.
pub fn result_line(t: Tonalli, date: &str, victory: bool, depth: u8, secs: f32, combo: u32, official: bool) -> String {
    let s = secs.max(0.0) as u32;
    let res = if victory { "¡Victoria!".to_string() } else { format!("Nivel {depth}") };
    let kind = if official { "oficial" } else { "práctica" };
    format!("Quetzalcóatl · Tonalli {} ({date}) · {res} · {}:{:02} · combo {combo} · {kind}", t.name(), s / 60, s % 60)
}

// ---------------------------------------------------------------- los Cinco Soles

/// Los soles de la leyenda: el 1.º es el normal (Nahui Ollin, el sol en que vivimos); cada sol siguiente
/// suma su cataclismo a los anteriores.
pub const SUNS: [(&str, &str); 5] = [
    ("Nahui Ollin", "El Quinto Sol: el descenso normal."),
    ("Nahui Océlotl", "Sol de Jaguar: los enemigos atacan más seguido."),
    ("Nahui Ehécatl", "Sol de Viento: ráfagas de viento en todas las salas."),
    ("Nahui Quiáhuitl", "Sol de Lluvia de fuego: caen meteoros."),
    ("Nahui Atl", "Sol de Agua: inundaciones en todos los niveles."),
];

/// Modificadores acumulados del Sol `n` (1–5).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub struct SunMods {
    pub aggressive: bool,
    pub wind: bool,
    pub meteors: bool,
    pub floods: bool,
}

pub fn sun_mods(sun: u8) -> SunMods {
    SunMods { aggressive: sun >= 2, wind: sun >= 3, meteors: sun >= 4, floods: sun >= 5 }
}

/// Sol más alto que se puede elegir: uno más que el más alto vencido.
pub fn max_sun(beaten: u8) -> u8 {
    beaten.saturating_add(1).clamp(1, 5)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reference_dates_of_the_tonalpohualli() {
        // 13.0.0.0.0 de la cuenta larga = 4 Ajaw = 4 Xóchitl
        let t = Tonalli::of(jdn(2012, 12, 21));
        assert_eq!(t.name(), "4 Xóchitl");
        // Caída de México-Tenochtitlan: 13-ago-1521 juliano (23-ago gregoriano proléptico) = 1 Cóatl
        assert_eq!(Tonalli::of(jdn(1521, 8, 23)).name(), "1 Cóatl");
        // el día cero de la correlación
        assert_eq!(Tonalli::of(GMT).name(), "4 Xóchitl");
    }

    #[test]
    fn the_count_cycles_every_260_days() {
        let d = jdn(2026, 11, 30);
        assert_eq!(Tonalli::of(d), Tonalli::of(d + 260));
        assert_ne!(Tonalli::of(d), Tonalli::of(d + 1));
        // número y signo avanzan juntos
        let (a, b) = (Tonalli::of(d), Tonalli::of(d + 1));
        assert_eq!(b.number, a.number % 13 + 1);
        assert_eq!(b.sign, (a.sign + 1) % 20);
    }

    #[test]
    fn julian_day_round_trip_and_today() {
        for (y, m, d) in [(2026, 11, 30), (2000, 2, 29), (1970, 1, 1), (2027, 1, 1)] {
            assert_eq!(civil(jdn(y, m, d)), (y, m, d));
        }
        assert_eq!(date_key(jdn(2026, 3, 7)), "2026-03-07");
        // 2026-11-30 12:00 UTC: en el centro de México ya es 30 de noviembre
        let noon = (jdn(2026, 11, 30) - 2_440_588) as f64 * 86_400.0 + 12.0 * 3600.0;
        assert_eq!(today_jdn(noon), jdn(2026, 11, 30));
        // 03:00 UTC del 1-dic aún es 30-nov en el centro de México
        let late = (jdn(2026, 12, 1) - 2_440_588) as f64 * 86_400.0 + 3.0 * 3600.0;
        assert_eq!(today_jdn(late), jdn(2026, 11, 30));
    }

    #[test]
    fn same_date_same_seed_and_modifier() {
        let d = jdn(2026, 11, 30);
        assert_eq!(daily_seed(d), daily_seed(d));
        assert_ne!(daily_seed(d), daily_seed(d + 1));
        assert_eq!(Tonalli::of(d).day_mod(), Tonalli::of(d + 260).day_mod());
        // cada signo tiene su propio modificador
        for (i, m) in DAY_MODS.iter().enumerate() {
            assert!(DAY_MODS[i + 1..].iter().all(|o| o != m));
            assert!(m.describe().len() > 10);
        }
    }

    #[test]
    fn result_line_is_shareable() {
        let t = Tonalli::of(jdn(2026, 11, 30));
        let l = result_line(t, "2026-11-30", false, 6, 754.0, 41, true);
        assert_eq!(l, "Quetzalcóatl · Tonalli 13 Malinalli (2026-11-30) · Nivel 6 · 12:34 · combo 41 · oficial");
        assert!(result_line(t, "2026-11-30", true, 9, 1500.0, 80, false).contains("¡Victoria!"));
    }

    #[test]
    fn suns_unlock_in_order_and_stack() {
        assert_eq!(max_sun(0), 1);
        assert_eq!(max_sun(1), 2, "tras la primera victoria se abre el 2.º Sol");
        assert_eq!(max_sun(4), 5);
        assert_eq!(max_sun(5), 5);
        assert_eq!(max_sun(255), 5, "un guardado dañado no desborda");
        assert_eq!(sun_mods(1), SunMods::default());
        let mut prev = sun_mods(1);
        for s in 2..=5 {
            let m = sun_mods(s);
            // acumulativos: lo que tenía el sol anterior sigue activo
            assert!(!prev.aggressive || m.aggressive);
            assert!(!prev.wind || m.wind);
            assert!(!prev.meteors || m.meteors);
            assert_ne!(m, prev, "cada sol agrega algo");
            prev = m;
        }
        assert_eq!(sun_mods(5), SunMods { aggressive: true, wind: true, meteors: true, floods: true });
    }

    #[test]
    fn bones_follow_the_day() {
        assert_eq!(bones_with_day(10, Some(DayMod::Muerte)), 20);
        assert_eq!(bones_with_day(10, Some(DayMod::Carrona)), 15);
        assert_eq!(bones_with_day(10, None), 10);
    }
}
