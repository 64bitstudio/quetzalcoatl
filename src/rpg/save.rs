//! Guardado v2 del RPG (ticket 039, HU-10 y D7 de `docs/definiciones/rpg-cenital.md`).
//!
//! - **3 ranuras** (`rpg-1.json` … `rpg-3.json`) y un archivo global de opciones (`opciones.json`) en el
//!   directorio de datos del usuario (`QZ_SAVE_DIR` lo cambia para pruebas y capturas).
//! - **Escritura atómica** (temporal + renombrar) y **respaldo** de archivos dañados o de otra versión, igual
//!   que el guardado del juego anterior (`meta.rs`).
//! - **Cambio que rompe compatibilidad** (VoBo de la regla 9, 2026-11-30): el progreso del plataformas
//!   (`save.json`, versión 1) no se migra; se copia a `save.v1.bak` sin borrar el original y se empieza una
//!   aventura nueva.
//! - Todos los campos tienen valor por defecto: agregar campos después no rompe guardados de la misma versión.
//! - **Guardado v3** (ticket 068, `docs/definiciones/mundo-abierto-mexica.md` D9; **rompe compatibilidad**, VoBo
//!   dedicado del PO del 2026-12-01): agrega la semilla del mundo, la era y el año, lo explorado, los cambios del
//!   jugador y la posición en el mundo abierto. Las ranuras v2 (el RPG por zonas) **no se migran**: se renombran a
//!   `rpg-N.v2.bak` una sola vez y la ranura queda libre; el respaldo no se borra.

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const VERSION: u32 = 3;
pub const SLOTS: usize = 3;

/// Progreso de una mazmorra del Mictlán.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Mazmorra {
    pub superada: bool,
    pub visitas: u32,
}

/// Un compañero del grupo guardado.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Miembro {
    pub tipo: String,
    pub nivel: u32,
    pub xp: u32,
    pub activo: bool,
    pub orden: String,
}

/// Registro de partida (ticket 058): para medir la duración real de la historia en el playtest.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Registro {
    /// Segundos jugados en cada acto (índice = acto, 1–3).
    pub acto: [f64; 4],
    pub mazmorra: f64,
    pub superficie: f64,
    /// En escenas y diálogos.
    pub historia: f64,
    /// Muertes en cada nivel del Mictlán (índice = nivel; 0 = superficie).
    pub muertes: [u32; 10],
}

/// Una aventura guardada.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Partida {
    pub version: u32,
    /// Zona y altar donde se reaparece y se continúa.
    pub zona: String,
    pub nombre_zona: String,
    pub altar: Option<(usize, usize)>,
    pub nivel: u32,
    pub xp: u32,
    pub vida: i32,
    pub tonalli: f32,
    pub cacao: u32,
    pub bolsa: Vec<(String, u32)>,
    pub puesto: [Option<String>; 5],
    /// El chimalli puesto y lo que usan 1 y 2 (081; en el 084 se juntan con `puesto` en las casillas del v4).
    #[serde(default)]
    pub chimalli: Option<String>,
    #[serde(default)]
    pub rapidos: [Option<String>; 2],
    /// Nivel de mejora de cada pieza de equipo (ticket 055).
    pub mejoras: BTreeMap<String, u8>,
    /// Banderas de la historia (ticket 048).
    pub banderas: BTreeMap<String, i32>,
    pub dialogos_vistos: BTreeSet<String>,
    /// Escenas ya vistas (ticket 049): no se repiten y, si se repiten, se pueden saltar.
    pub escenas_vistas: BTreeSet<String>,
    pub avisos_vistos: Vec<(String, u8)>,
    /// Segundos jugados.
    pub tiempo: f64,
    pub muertes: u32,
    pub bajas: u32,
    pub esquivas_perfectas: u32,
    pub mazmorras: BTreeMap<u8, Mazmorra>,
    /// Compañeros reclutados (ticket 045).
    pub grupo: Vec<Miembro>,
    /// Misiones abiertas y cumplidas (ticket 050): paso, rama y si terminó.
    pub misiones: BTreeMap<String, super::quests::QuestState>,
    /// Registro de partida para medir la duración (ticket 058).
    pub registro: Registro,
    /// Récords de la mazmorra del día por fecha (ticket 057).
    pub mazmorra_del_dia: BTreeMap<String, super::delve::DailyRecord>,
    // ---- v3: el mundo abierto (ticket 068)
    /// Semilla del mundo abierto.
    pub semilla: u64,
    /// Era (1 = la fundación) y año del calendario cristiano en que va la historia.
    pub era: u32,
    pub anio: i32,
    /// Casillas exploradas (`Explorado::a_bytes`, en hexadecimal).
    pub explorado: String,
    /// Cambios del jugador al mundo: casilla, altura y suelo (`Debug` de `mundo::Suelo`).
    pub cambios: Vec<(i32, i32, u8, String)>,
    /// Posición del héroe en el mundo abierto (píxeles cenitales).
    pub posicion: Option<(f32, f32)>,
    /// Minutos de juego del reloj del mundo (069).
    pub minutos: f64,
    /// Altares del viento despiertos (070).
    pub altares: Vec<(i32, i32)>,
}

impl Default for Partida {
    fn default() -> Self {
        Partida {
            version: VERSION,
            zona: "mundo".into(),
            nombre_zona: "México-Tenochtitlan".into(),
            altar: None,
            nivel: 1,
            xp: 0,
            vida: 0,
            tonalli: 0.0,
            cacao: 0,
            bolsa: Vec::new(),
            puesto: Default::default(),
            chimalli: None,
            rapidos: Default::default(),
            mejoras: BTreeMap::new(),
            banderas: BTreeMap::new(),
            dialogos_vistos: BTreeSet::new(),
            escenas_vistas: BTreeSet::new(),
            avisos_vistos: Vec::new(),
            tiempo: 0.0,
            muertes: 0,
            bajas: 0,
            esquivas_perfectas: 0,
            mazmorras: BTreeMap::new(),
            grupo: Vec::new(),
            misiones: BTreeMap::new(),
            mazmorra_del_dia: BTreeMap::new(),
            registro: Registro::default(),
            semilla: 0,
            era: 1,
            anio: 1325,
            explorado: String::new(),
            cambios: Vec::new(),
            posicion: None,
            minutos: 0.0,
            altares: Vec::new(),
        }
    }
}

/// Opciones globales (no dependen de la ranura).
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct Opciones {
    pub pantalla_completa: bool,
    /// Audio silenciado (tecla M, ticket 056).
    #[serde(default)]
    pub silencio: bool,
    /// Última ranura usada (para "continuar").
    pub ultima_ranura: Option<usize>,
}

/// Directorio de guardado: `QZ_SAVE_DIR` o `<datos del usuario>/quetzalcoatl`.
pub fn dir() -> PathBuf {
    if let Ok(p) = std::env::var("QZ_SAVE_DIR") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("quetzalcoatl")
}

pub fn slot_path(dir: &Path, slot: usize) -> PathBuf {
    dir.join(format!("rpg-{}.json", slot + 1))
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Status {
    Loaded,
    Empty,
    /// Dañado o de otra versión: se respaldó y la ranura queda vacía.
    Recovered { backup: PathBuf, reason: String },
}

/// Escritura atómica: temporal + renombrar.
pub fn write_atomic(path: &Path, text: &str) -> io::Result<()> {
    if let Some(d) = path.parent() {
        if !d.as_os_str().is_empty() {
            fs::create_dir_all(d)?;
        }
    }
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

/// Primera ruta de respaldo libre: `x.json.bak`, `x.json.bak.1`…
fn backup_path(path: &Path) -> PathBuf {
    let base = path.with_extension("json.bak");
    if !base.exists() {
        return base;
    }
    (1..).map(|n| PathBuf::from(format!("{}.{n}", base.display()))).find(|p| !p.exists()).expect("siempre hay un nombre libre")
}

fn recover(path: &Path, reason: String) -> (Option<Partida>, Status) {
    let backup = backup_path(path);
    if fs::rename(path, &backup).is_err() {
        let _ = fs::copy(path, &backup);
    }
    (None, Status::Recovered { backup, reason })
}

pub fn load_slot(dir: &Path, slot: usize) -> (Option<Partida>, Status) {
    let path = slot_path(dir, slot);
    let text = match fs::read_to_string(&path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return (None, Status::Empty),
        Err(e) => return recover(&path, format!("no se pudo leer ({e})")),
    };
    let value: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => return recover(&path, format!("JSON inválido ({e})")),
    };
    match value.get("version").and_then(|v| v.as_u64()) {
        Some(v) if v == VERSION as u64 => {}
        // el RPG por zonas (v2): no se migra; se respalda como `rpg-N.v2.bak` y la ranura queda libre (068)
        Some(2) => {
            let base = path.with_extension("v2.bak");
            let backup = if base.exists() { (1..).map(|n| PathBuf::from(format!("{}.{n}", base.display()))).find(|p| !p.exists()).expect("nombre libre") } else { base };
            if fs::rename(&path, &backup).is_err() {
                let _ = fs::copy(&path, &backup);
                let _ = fs::remove_file(&path);
            }
            return (None, Status::Recovered { backup, reason: "aventura del RPG por zonas (v2): no se migra al mundo abierto".into() });
        }
        Some(v) => return recover(&path, format!("versión {v} desconocida (se esperaba {VERSION})")),
        None => return recover(&path, "falta el número de versión".into()),
    }
    match serde_json::from_value::<Partida>(value) {
        Ok(p) => (Some(p), Status::Loaded),
        Err(e) => recover(&path, format!("datos con forma inesperada ({e})")),
    }
}

pub fn save_slot(dir: &Path, slot: usize, p: &Partida) -> io::Result<()> {
    let text = serde_json::to_string_pretty(p).map_err(io::Error::other)?;
    write_atomic(&slot_path(dir, slot), &text)
}

pub fn load_options(dir: &Path) -> Opciones {
    fs::read_to_string(dir.join("opciones.json")).ok().and_then(|t| serde_json::from_str(&t).ok()).unwrap_or_default()
}

pub fn save_options(dir: &Path, o: &Opciones) -> io::Result<()> {
    let text = serde_json::to_string_pretty(o).map_err(io::Error::other)?;
    write_atomic(&dir.join("opciones.json"), &text)
}

/// Respaldo del guardado del juego de plataformas (versión 1): si `save.json` es v1 y aún no hay respaldo, se
/// copia a `save.v1.bak` **sin borrar el original**. Devuelve la ruta del respaldo creado.
pub fn backup_v1(dir: &Path) -> Option<PathBuf> {
    let v1 = dir.join("save.json");
    let bak = dir.join("save.v1.bak");
    if bak.exists() {
        return None;
    }
    let text = fs::read_to_string(&v1).ok()?;
    let value: serde_json::Value = serde_json::from_str(&text).ok()?;
    if value.get("version").and_then(|v| v.as_u64()) != Some(1) {
        return None;
    }
    fs::copy(&v1, &bak).ok()?;
    Some(bak)
}

/// Lo que se ve de una ranura en el título: zona, nivel y tiempo jugado.
pub fn summary(p: &Partida) -> String {
    let t = p.tiempo as u64;
    format!("{} · nivel {} · {}:{:02} h", p.nombre_zona, p.nivel, t / 3600, (t / 60) % 60)
}

/// Pérdidas al caer (D8 y P1): se conservan nivel, experiencia, equipo e inventario; se pierde la mitad del
/// cacao sin gastar (los dones y Códices de la mazmorra los quita el mundo). Devuelve el cacao perdido.
pub fn death_cacao(cacao: u32) -> (u32, u32) {
    let lost = cacao / 2;
    (cacao - lost, lost)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp(name: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let d = std::env::temp_dir().join(format!("qz-rpg-{name}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn sample() -> Partida {
        let mut p = Partida { zona: "sala5".into(), nombre_zona: "Sala de los cinco".into(), altar: Some((3, 4)), nivel: 7, xp: 31, vida: 20, tonalli: 55.5, cacao: 140, tiempo: 4321.0, muertes: 2, bajas: 50, esquivas_perfectas: 9, ..Default::default() };
        p.bolsa = vec![("tamal".into(), 4), ("xiuhcoatl".into(), 1)];
        p.puesto[0] = Some("lanza-jade".into());
        p.banderas.insert("cihuacoatl-confia".into(), 1);
        p.dialogos_vistos.insert("c01".into());
        p.avisos_vistos.push(("prueba".into(), b'1'));
        p.mazmorras.insert(1, Mazmorra { superada: true, visitas: 3 });
        p.semilla = 4242;
        p.era = 1;
        p.anio = 1337;
        p.explorado = "0a0b".into();
        p.cambios.push((500, 501, 20, "Pasto".into()));
        p.posicion = Some((7900.5, 8100.0));
        p
    }

    #[test]
    fn a_v2_slot_is_backed_up_once_and_the_slot_becomes_free() {
        let d = tmp("v2");
        let v2 = r#"{"version":2,"zona":"tamoanchan","nivel":5}"#;
        fs::write(slot_path(&d, 0), v2).unwrap();
        let (p, st) = load_slot(&d, 0);
        assert!(p.is_none());
        let Status::Recovered { backup, .. } = st else { panic!("se respalda: {st:?}") };
        assert_eq!(backup, d.join("rpg-1.v2.bak"));
        assert_eq!(fs::read_to_string(&backup).unwrap(), v2, "el respaldo es el original");
        assert!(!slot_path(&d, 0).exists(), "la ranura queda libre");
        assert_eq!(load_slot(&d, 0).1, Status::Empty, "y vacía en la siguiente carga");
        // una partida nueva en esa ranura no toca el respaldo
        save_slot(&d, 0, &sample()).unwrap();
        assert_eq!(load_slot(&d, 0).1, Status::Loaded);
        assert_eq!(fs::read_to_string(&backup).unwrap(), v2);
    }

    #[test]
    fn saving_and_loading_a_slot_keeps_everything() {
        let d = tmp("ida-y-vuelta");
        save_slot(&d, 1, &sample()).unwrap();
        let (p, st) = load_slot(&d, 1);
        assert_eq!(st, Status::Loaded);
        assert_eq!(p.unwrap(), sample());
        assert!(!slot_path(&d, 1).with_extension("json.tmp").exists(), "no queda el temporal");
        // las otras ranuras siguen vacías
        assert_eq!(load_slot(&d, 0).1, Status::Empty);
        assert_eq!(summary(&sample()), "Sala de los cinco · nivel 7 · 1:12 h");
    }

    #[test]
    fn a_v1_save_is_backed_up_without_deleting_it_and_the_adventure_starts_new() {
        let d = tmp("v1");
        let v1 = r#"{"version":1,"huesos":120,"habitantes":["amanteca"]}"#;
        fs::write(d.join("save.json"), v1).unwrap();
        let bak = backup_v1(&d).expect("se respaldó");
        assert_eq!(bak, d.join("save.v1.bak"));
        assert_eq!(fs::read_to_string(&bak).unwrap(), v1);
        assert_eq!(fs::read_to_string(d.join("save.json")).unwrap(), v1, "el original no se borra");
        assert_eq!(backup_v1(&d), None, "solo se respalda una vez");
        for s in 0..SLOTS {
            assert_eq!(load_slot(&d, s).1, Status::Empty, "aventura nueva");
        }
        // un save.json que no es v1 no se toca
        let d2 = tmp("v2-no");
        fs::write(d2.join("save.json"), r#"{"version":2}"#).unwrap();
        assert_eq!(backup_v1(&d2), None);
    }

    #[test]
    fn damaged_or_foreign_slots_are_backed_up_and_left_empty() {
        let d = tmp("danado");
        fs::write(slot_path(&d, 0), "{ esto no es json").unwrap();
        let (p, st) = load_slot(&d, 0);
        assert!(p.is_none());
        assert!(matches!(st, Status::Recovered { .. }));
        assert!(d.join("rpg-1.json.bak").exists());
        fs::write(slot_path(&d, 2), r#"{"version":9}"#).unwrap();
        assert!(matches!(load_slot(&d, 2).1, Status::Recovered { .. }));
        // un campo nuevo que falta no rompe un v3
        fs::write(slot_path(&d, 1), r#"{"version":3,"nivel":4}"#).unwrap();
        let (p, st) = load_slot(&d, 1);
        assert_eq!(st, Status::Loaded);
        assert_eq!(p.unwrap().nivel, 4);
    }

    #[test]
    fn options_round_trip() {
        let d = tmp("opciones");
        assert_eq!(load_options(&d), Opciones::default());
        let o = Opciones { pantalla_completa: true, silencio: true, ultima_ranura: Some(2) };
        save_options(&d, &o).unwrap();
        assert_eq!(load_options(&d), o);
    }

    #[test]
    fn dying_halves_unspent_cacao() {
        assert_eq!(death_cacao(141), (71, 70));
        assert_eq!(death_cacao(0), (0, 0));
    }
}
