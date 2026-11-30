//! Progreso persistente entre partidas (HU-13, decisión técnica 5 de
//! `docs/definiciones/roguelite-mictlan.md`): un archivo JSON versionado en el directorio de datos del usuario.
//!
//! - Escritura atómica (archivo `.tmp` + renombrar) para no dejar un guardado a medias.
//! - Todos los campos tienen valor por defecto: agregar campos nuevos no rompe guardados existentes.
//! - Un archivo dañado o de versión desconocida se respalda (sin pisar respaldos anteriores) y se empieza uno nuevo.
//! - `QZ_SAVE=<ruta>` cambia la ruta (pruebas, capturas y piloto automático no tocan el progreso real).

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

pub const SAVE_VERSION: u32 = 1;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Estadisticas {
    pub partidas: u32,
    pub muertes: u32,
    pub victorias: u32,
    pub mejor_combo: u32,
    pub bajas_totales: u32,
    /// Zona más profunda alcanzada (1 = primera).
    pub zona_max: u8,
    /// Códices encontrados en total.
    pub codices: u32,
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RecordDiario {
    /// Resultado del intento oficial (el primero del día): nivel alcanzado (10 = victoria), tiempo y combo.
    pub nivel_alcanzado: u8,
    pub tiempo_s: u32,
    pub combo_max: u32,
    pub oficial: bool,
    /// Mejor nivel en las partidas de práctica del mismo día (10 = victoria).
    pub mejor_practica: u8,
}

impl RecordDiario {
    /// ¿El próximo intento de ese día es el oficial? Solo si no hubo uno antes.
    pub fn next_is_official(r: Option<&RecordDiario>) -> bool {
        !r.is_some_and(|r| r.oficial)
    }

    /// Al empezar el intento oficial se marca de inmediato (y se guarda): cerrar el juego a la mitad no
    /// lo deja repetir. Queda con resultado provisional de nivel 1.
    pub fn start_official(&mut self) {
        self.oficial = true;
        self.nivel_alcanzado = self.nivel_alcanzado.max(1);
    }

    /// Resultado de una partida del día: el oficial guarda nivel (10 = victoria), tiempo y combo;
    /// las prácticas solo mejoran `mejor_practica`.
    pub fn apply(&mut self, official: bool, reached: u8, time_s: u32, combo: u32) {
        if official {
            self.oficial = true;
            self.nivel_alcanzado = reached;
            self.tiempo_s = time_s;
            self.combo_max = combo;
        } else {
            self.mejor_practica = self.mejor_practica.max(reached);
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct Opciones {
    pub silencio: bool,
    /// Mostrar cifras con numerales de códice (barras, puntos, banderas…) en vez de arábigos.
    pub numerales: bool,
}

/// Todo lo que sobrevive entre partidas. Los campos de tickets futuros (huesos, habitantes, desbloqueos,
/// Soles, diálogos, récords diarios) ya existen con su valor por defecto para fijar el formato.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct SaveData {
    pub version: u32,
    pub huesos: u32,
    pub habitantes: Vec<String>,
    pub desbloqueos: BTreeSet<String>,
    pub soles_vencidos: u8,
    pub dialogos_vistos: BTreeSet<String>,
    pub estadisticas: Estadisticas,
    /// Clave: fecha `AAAA-MM-DD`.
    pub diario: BTreeMap<String, RecordDiario>,
    pub opciones: Opciones,
    /// Arma sagrada, cabeza y capa elegidas en Tamoanchan (índices de set).
    pub equipo: [u8; 3],
    /// Sol elegido para el próximo descenso (1–5; 0 en guardados viejos = 1).
    pub sol: u8,
}

impl Default for SaveData {
    fn default() -> Self {
        SaveData {
            version: SAVE_VERSION,
            huesos: 0,
            habitantes: Vec::new(),
            desbloqueos: BTreeSet::new(),
            soles_vencidos: 0,
            dialogos_vistos: BTreeSet::new(),
            estadisticas: Estadisticas::default(),
            diario: BTreeMap::new(),
            opciones: Opciones::default(),
            equipo: [0, 0, 0],
            sol: 1,
        }
    }
}

#[derive(Debug, PartialEq)]
pub enum LoadStatus {
    /// Se leyó un guardado válido.
    Loaded,
    /// No había guardado: progreso nuevo.
    New,
    /// El guardado estaba dañado o era de otra versión: se respaldó y se empezó uno nuevo.
    Recovered { backup: PathBuf, reason: String },
}

/// Ruta del guardado: `QZ_SAVE` si está definida; si no, `<datos del usuario>/quetzalcoatl/save.json`.
pub fn default_path() -> PathBuf {
    if let Ok(p) = std::env::var("QZ_SAVE") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    dirs::data_dir().unwrap_or_else(|| PathBuf::from(".")).join("quetzalcoatl").join("save.json")
}

pub fn load(path: &Path) -> (SaveData, LoadStatus) {
    let text = match fs::read_to_string(path) {
        Ok(t) => t,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return (SaveData::default(), LoadStatus::New),
        Err(e) => return recover(path, format!("no se pudo leer ({e})")),
    };
    let value: serde_json::Value = match serde_json::from_str(&text) {
        Ok(v) => v,
        Err(e) => return recover(path, format!("JSON inválido ({e})")),
    };
    match value.get("version").and_then(|v| v.as_u64()) {
        Some(v) if v == SAVE_VERSION as u64 => {}
        Some(v) => return recover(path, format!("versión {v} desconocida (se esperaba {SAVE_VERSION})")),
        None => return recover(path, "falta el número de versión".to_string()),
    }
    match serde_json::from_value::<SaveData>(value) {
        Ok(data) => (data, LoadStatus::Loaded),
        Err(e) => recover(path, format!("datos con forma inesperada ({e})")),
    }
}

pub fn save(path: &Path, data: &SaveData) -> io::Result<()> {
    if let Some(dir) = path.parent() {
        if !dir.as_os_str().is_empty() {
            fs::create_dir_all(dir)?;
        }
    }
    let text = serde_json::to_string_pretty(data).map_err(io::Error::other)?;
    let tmp = path.with_extension("json.tmp");
    fs::write(&tmp, text)?;
    fs::rename(&tmp, path)
}

/// Primera ruta de respaldo libre: `save.json.bak`, `save.json.bak.1`, `save.json.bak.2`…
fn backup_path(path: &Path) -> PathBuf {
    let base = path.with_extension("json.bak");
    if !base.exists() {
        return base;
    }
    (1..)
        .map(|n| PathBuf::from(format!("{}.{n}", base.display())))
        .find(|p| !p.exists())
        .expect("siempre hay un nombre libre")
}

fn recover(path: &Path, reason: String) -> (SaveData, LoadStatus) {
    let backup = backup_path(path);
    if fs::rename(path, &backup).is_err() {
        // si no se puede mover (p. ej. otro volumen), al menos se intenta copiar
        let _ = fs::copy(path, &backup);
    }
    let data = SaveData::default();
    if let Err(e) = save(path, &data) {
        return (data, LoadStatus::Recovered { backup, reason: format!("{reason}; además no se pudo crear el nuevo guardado ({e})") });
    }
    (data, LoadStatus::Recovered { backup, reason })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tmp_dir(name: &str) -> PathBuf {
        let nanos = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos();
        let d = std::env::temp_dir().join(format!("qz-meta-{name}-{}-{nanos}", std::process::id()));
        fs::create_dir_all(&d).unwrap();
        d
    }

    fn sample() -> SaveData {
        let mut d = SaveData { huesos: 137, soles_vencidos: 2, ..SaveData::default() };
        d.habitantes = vec!["cihuacoatl".into(), "primer-humano".into()];
        d.desbloqueos.insert("arma:lanza".into());
        d.dialogos_vistos.insert("xolotl-01".into());
        d.estadisticas = Estadisticas { partidas: 12, muertes: 11, victorias: 1, mejor_combo: 64, bajas_totales: 870, zona_max: 9, codices: 4 };
        d.diario.insert("2026-11-29".into(), RecordDiario { nivel_alcanzado: 6, tiempo_s: 1310, combo_max: 41, oficial: true, mejor_practica: 8 });
        d.opciones.silencio = true;
        d.equipo = [3, 1, 2];
        d.sol = 3;
        d
    }

    #[test]
    fn json_round_trip_keeps_every_field() {
        let d = sample();
        let text = serde_json::to_string(&d).unwrap();
        let back: SaveData = serde_json::from_str(&text).unwrap();
        assert_eq!(back, d);
    }

    #[test]
    fn save_then_load_from_disk() {
        let path = tmp_dir("ok").join("save.json");
        save(&path, &sample()).unwrap();
        let (d, st) = load(&path);
        assert_eq!(st, LoadStatus::Loaded);
        assert_eq!(d, sample());
        assert!(!path.with_extension("json.tmp").exists(), "no debe quedar el temporal");
    }

    #[test]
    fn missing_file_is_new_progress() {
        let path = tmp_dir("missing").join("save.json");
        let (d, st) = load(&path);
        assert_eq!(st, LoadStatus::New);
        assert_eq!(d, SaveData::default());
    }

    #[test]
    fn corrupt_file_is_backed_up_and_replaced() {
        let path = tmp_dir("corrupt").join("save.json");
        fs::write(&path, "{esto no es json").unwrap();
        let (d, st) = load(&path);
        assert_eq!(d, SaveData::default());
        let LoadStatus::Recovered { backup, reason } = st else { panic!("debía recuperarse") };
        assert!(reason.contains("JSON"), "motivo: {reason}");
        assert_eq!(fs::read_to_string(&backup).unwrap(), "{esto no es json", "el respaldo conserva el original");
        // se creó un guardado nuevo y válido
        assert_eq!(load(&path), (SaveData::default(), LoadStatus::Loaded));
    }

    #[test]
    fn unknown_version_is_backed_up() {
        let path = tmp_dir("version").join("save.json");
        fs::write(&path, r#"{"version": 99, "huesos": 5}"#).unwrap();
        let (_, st) = load(&path);
        assert!(matches!(st, LoadStatus::Recovered { ref reason, .. } if reason.contains("99")));
    }

    #[test]
    fn missing_version_is_backed_up() {
        let path = tmp_dir("noversion").join("save.json");
        fs::write(&path, r#"{"huesos": 5}"#).unwrap();
        assert!(matches!(load(&path).1, LoadStatus::Recovered { .. }));
    }

    #[test]
    fn wrong_field_types_are_backed_up() {
        let path = tmp_dir("types").join("save.json");
        fs::write(&path, r#"{"version": 1, "huesos": "muchos"}"#).unwrap();
        assert!(matches!(load(&path).1, LoadStatus::Recovered { .. }));
    }

    #[test]
    fn older_saves_without_new_fields_still_load() {
        let path = tmp_dir("partial").join("save.json");
        fs::write(&path, r#"{"version": 1, "huesos": 42}"#).unwrap();
        let (d, st) = load(&path);
        assert_eq!(st, LoadStatus::Loaded);
        assert_eq!(d.huesos, 42);
        assert_eq!(d.estadisticas, Estadisticas::default());
        assert_eq!(d.sol, 1, "sin Sol elegido se juega el 1");
        assert!(!d.opciones.numerales);
        // récords diarios viejos sin `mejor_practica`
        fs::write(&path, r#"{"version": 1, "diario": {"2026-11-29": {"nivel_alcanzado": 4, "oficial": true}}}"#).unwrap();
        let (d, _) = load(&path);
        let r = &d.diario["2026-11-29"];
        assert_eq!((r.nivel_alcanzado, r.oficial, r.mejor_practica), (4, true, 0));
    }

    #[test]
    fn one_official_attempt_per_day() {
        assert!(RecordDiario::next_is_official(None));
        let mut r = RecordDiario::default();
        assert!(RecordDiario::next_is_official(Some(&r)));
        // empezar el oficial ya lo consume, aunque la partida no termine
        r.start_official();
        assert!(!RecordDiario::next_is_official(Some(&r)));
        r.apply(true, 6, 1200, 40);
        assert_eq!((r.nivel_alcanzado, r.tiempo_s, r.combo_max), (6, 1200, 40));
        // las prácticas no tocan el oficial; guardan su mejor nivel
        r.apply(false, 8, 900, 99);
        r.apply(false, 3, 100, 10);
        assert_eq!((r.nivel_alcanzado, r.mejor_practica), (6, 8));
    }

    #[test]
    fn backups_never_overwrite_each_other() {
        let path = tmp_dir("twice").join("save.json");
        fs::write(&path, "roto 1").unwrap();
        let (_, a) = load(&path);
        fs::write(&path, "roto 2").unwrap();
        let (_, b) = load(&path);
        let (LoadStatus::Recovered { backup: b1, .. }, LoadStatus::Recovered { backup: b2, .. }) = (a, b) else { panic!() };
        assert_ne!(b1, b2);
        assert_eq!(fs::read_to_string(b1).unwrap(), "roto 1");
        assert_eq!(fs::read_to_string(b2).unwrap(), "roto 2");
    }
}
