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
}

pub fn date_key(jdn: i64) -> String {
    let (y, m, d) = civil(jdn);
    format!("{y:04}-{m:02}-{d:02}")
}

/// Semilla de la partida diaria: igual para todos ese día.
pub fn daily_seed(jdn: i64) -> u64 {
    mix_seed((jdn as u64) ^ 0x544f_4e41_4c4c_4900)
}


// ---------------------------------------------------------------- los Cinco Soles

// ---------------------------------------------------------------- xiuhpohualli (ticket 069)

/// Día juliano de una fecha del calendario juliano (el que usaban los cronistas antes de 1582).
pub fn jdn_juliano(y: i64, m: i64, d: i64) -> i64 {
    let a = (14 - m) / 12;
    let y2 = y + 4800 - a;
    let m2 = m + 12 * a - 3;
    d + (153 * m2 + 2) / 5 + 365 * y2 + y2 / 4 - 32083
}

/// Fecha juliana de un día juliano.
pub fn juliano(jdn: i64) -> (i64, i64, i64) {
    let c = jdn + 32082;
    let d = (4 * c + 3) / 1461;
    let e = c - 1461 * d / 4;
    let m = (5 * e + 2) / 153;
    let day = e - (153 * m + 2) / 5 + 1;
    let month = m + 3 - 12 * (m / 10);
    (d - 4800 + m / 10, month, day)
}

/// Las 18 veintenas del xiuhpohualli, desde Atlcahualo; después vienen los 5 nemontemi.
pub const VEINTENAS: [&str; 18] = [
    "Atlcahualo",
    "Tlacaxipehualiztli",
    "Tozoztontli",
    "Huey Tozoztli",
    "Tóxcatl",
    "Etzalcualiztli",
    "Tecuilhuitontli",
    "Huey Tecuílhuitl",
    "Tlaxochimaco",
    "Xócotl Huetzi",
    "Ochpaniztli",
    "Teotleco",
    "Tepeílhuitl",
    "Quecholli",
    "Panquetzaliztli",
    "Atemoztli",
    "Títitl",
    "Izcalli",
];

/// Veintena y día (1–20) de un día; `None` en los cinco nemontemi (días aciagos, sin veintena).
///
/// **Convención declarada:** el año solar empieza con Atlcahualo el 2 de febrero juliano (Sahagún); las
/// correlaciones del xiuhpohualli están en disputa y el códice del juego lo dice.
pub fn veintena(jdn: i64) -> Option<(&'static str, u8)> {
    let (y, ..) = juliano(jdn);
    let mut inicio = jdn_juliano(y, 2, 2);
    if jdn < inicio {
        inicio = jdn_juliano(y - 1, 2, 2);
    }
    // del 2 de febrero al siguiente: 365 días, o 366 si cae un 29 de febrero (el sexto día queda como nemontemi)
    let d = jdn - inicio;
    if d >= 360 {
        return None;
    }
    Some((VEINTENAS[(d / 20) as usize], (d % 20 + 1) as u8))
}

/// Portador del año (número 1–13 y signo): Ácatl, Técpatl, Calli, Tochtli. Referencia: 1507 = 2 Ácatl, el último
/// Fuego Nuevo.
pub fn portador(anio: i64) -> (u8, &'static str) {
    const SIGNOS: [&str; 4] = ["Ácatl", "Técpatl", "Calli", "Tochtli"];
    let o = anio - 1507;
    (((1 + o).rem_euclid(13) + 1) as u8, SIGNOS[o.rem_euclid(4) as usize])
}

/// El año dicho como los mexicas y entre paréntesis el cristiano: "2 Calli (1325)".
pub fn anio_nombre(anio: i64) -> String {
    let (n, s) = portador(anio);
    format!("{n} {s} ({anio})")
}

/// ¿Ese año se enciende el Fuego Nuevo? (2 Ácatl, cada 52 años; lo usan las transiciones de era, 074)
#[cfg_attr(not(test), allow(dead_code))]
pub fn fuego_nuevo(anio: i64) -> bool {
    portador(anio) == (2, "Ácatl")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn year_bearers_match_the_known_years() {
        assert_eq!(anio_nombre(1325), "2 Calli (1325)", "la fundación de Tenochtitlan");
        assert_eq!(anio_nombre(1507), "2 Ácatl (1507)", "el último Fuego Nuevo");
        assert_eq!(anio_nombre(1519), "1 Ácatl (1519)", "la llegada de Cortés");
        assert_eq!(anio_nombre(1521), "3 Calli (1521)", "la caída de México-Tenochtitlan");
        // los Fuegos Nuevos van cada 52 años
        assert!(fuego_nuevo(1351) && fuego_nuevo(1403) && fuego_nuevo(1455) && fuego_nuevo(1507));
        assert!(!fuego_nuevo(1325) && !fuego_nuevo(1428));
    }

    #[test]
    fn the_solar_year_has_18_twenties_and_5_nemontemi() {
        assert_eq!(juliano(jdn_juliano(1325, 6, 20)), (1325, 6, 20));
        assert_eq!(juliano(jdn_juliano(1521, 8, 13)), (1521, 8, 13));
        // 13-ago-1521 juliano es el 23-ago gregoriano proléptico
        assert_eq!(jdn_juliano(1521, 8, 13), jdn(1521, 8, 23));
        let ini = jdn_juliano(1400, 2, 2);
        assert_eq!(veintena(ini), Some(("Atlcahualo", 1)));
        assert_eq!(veintena(ini + 19), Some(("Atlcahualo", 20)));
        assert_eq!(veintena(ini + 20), Some(("Tlacaxipehualiztli", 1)));
        assert_eq!(veintena(ini + 359), Some(("Izcalli", 20)));
        for k in 360..365 {
            assert_eq!(veintena(ini + k), None, "nemontemi");
        }
        assert_eq!(veintena(jdn_juliano(1401, 2, 2)), Some(("Atlcahualo", 1)), "el año siguiente empieza otra vez");
    }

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




}
