//! Inventario y equipo en 5 ranuras (ticket 037, HU-3 de `docs/definiciones/rpg-cenital.md`).
//!
//! El catálogo vive en `assets/datos/objetos.ron`. El equipo persiste (no se pierde al morir); los consumibles
//! se apilan y se gastan. Lógica pura.

use std::sync::OnceLock;

use serde::Deserialize;

use super::stats::Attrs;
use crate::items::{Equip, Set};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Ranura {
    Arma,
    /// El tocado (en los datos y el código se sigue llamando `Cabeza`).
    Cabeza,
    Capa,
    Pectoral,
    Sandalias,
    /// El escudo (081).
    Chimalli,
}

pub const RANURAS: [Ranura; 6] = [Ranura::Arma, Ranura::Cabeza, Ranura::Capa, Ranura::Pectoral, Ranura::Sandalias, Ranura::Chimalli];

impl Ranura {
    pub fn index(self) -> usize {
        RANURAS.iter().position(|r| *r == self).unwrap_or(0)
    }
    pub fn name(self) -> &'static str {
        match self {
            Ranura::Arma => "Arma",
            Ranura::Cabeza => "Tocado",
            Ranura::Capa => "Capa",
            Ranura::Pectoral => "Pectoral",
            Ranura::Sandalias => "Sandalias",
            Ranura::Chimalli => "Chimalli",
        }
    }
}

/// Set visual (para el sprite) tal como lo escribe el catálogo.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum SetDef {
    Quetzal,
    Viento,
    Fuego,
    Jade,
}

impl SetDef {
    pub fn set(self) -> Set {
        match self {
            SetDef::Quetzal => Set::Quetzal,
            SetDef::Viento => Set::Viento,
            SetDef::Fuego => Set::Fuego,
            SetDef::Jade => Set::Jade,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(default)]
pub struct Bonos {
    pub vida: i32,
    pub fuerza: i32,
    pub tonalli: i32,
    pub defensa: i32,
    pub agilidad: i32,
}

impl Bonos {
    pub fn attrs(self) -> Attrs {
        Attrs { vida: self.vida, fuerza: self.fuerza, tonalli: self.tonalli, defensa: self.defensa, agilidad: self.agilidad }
    }
}

/// (`precio` lo usa el tianguis, ticket 055.)
#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct EquipDef {
    pub id: String,
    pub nombre: String,
    pub ranura: Ranura,
    /// Ataque automático del arma (079): a qué distancia se detiene a golpear y cuántos golpes por segundo.
    #[serde(default)]
    pub ataque: Option<Ataque>,
    /// Pasiva de la pieza (capa y chimalli, 081).
    #[serde(default)]
    pub pasiva: Option<Pasiva>,
    /// Habilidades Q, W y E (armas, 080).
    #[serde(default)]
    pub habilidades: Vec<String>,
    /// Habilidad de la pieza: R el pectoral, D el tocado, F las sandalias (080).
    #[serde(default)]
    pub habilidad: Option<String>,
    pub set: Option<SetDef>,
    pub bonos: Bonos,
    pub precio: u32,
    pub desc: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Efecto {
    Cura(i32),
    Tonalli(i32),
    Ambos(i32, i32),
}

#[derive(Clone, Debug, Deserialize)]
#[allow(dead_code)]
pub struct ConsumDef {
    pub id: String,
    pub nombre: String,
    /// Comida (la tecla 2) o consumible (la tecla 1) (081).
    #[serde(default)]
    pub comida: bool,
    pub efecto: Efecto,
    pub precio: u32,
    pub desc: String,
}

/// Material para mejorar el equipo (ticket 055).
#[derive(Clone, Debug, Deserialize)]
pub struct MaterialDef {
    pub id: String,
    pub nombre: String,
    pub precio: u32,
    pub desc: String,
}

/// Lo que vende el tianguis: objeto y desde qué acto.
#[derive(Clone, Debug, Deserialize)]
pub struct Venta {
    pub id: String,
    pub desde: i32,
}

#[derive(Clone, Debug, Deserialize)]
pub struct Catalogo {
    pub equipo: Vec<EquipDef>,
    pub consumibles: Vec<ConsumDef>,
    #[serde(default)]
    pub materiales: Vec<MaterialDef>,
    #[serde(default)]
    pub tianguis: Vec<Venta>,
}

pub fn catalogo() -> &'static Catalogo {
    static C: OnceLock<Catalogo> = OnceLock::new();
    C.get_or_init(|| ron::from_str(include_str!("../../assets/datos/objetos.ron")).expect("assets/datos/objetos.ron"))
}

/// El ataque automático de un arma (079, `docs/definiciones/combate-mouse-y-build.md` D5).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub struct Ataque {
    /// Distancia (píxeles del mundo, del centro del héroe al cuerpo del enemigo) a la que se detiene a golpear.
    pub alcance: f32,
    /// Golpes por segundo.
    pub ritmo: f32,
    /// Armas de tiro (átlatl, honda, arco; 081): el ataque es un proyectil, no el combo cuerpo a cuerpo.
    #[serde(default)]
    pub proyectil: bool,
}

/// Sin arma (o un arma sin ataque en los datos): a puño.
pub const ATAQUE_SIN_ARMA: Ataque = Ataque { alcance: 18.0, ritmo: 1.0, proyectil: false };

/// Lo que da la capa o el chimalli mientras se lleva puesto (081).
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
pub enum Pasiva {
    /// Reduce ese porcentaje del daño recibido.
    Bloqueo(f32),
    /// Camina ese porcentaje más rápido.
    Velocidad(f32),
    /// Recupera ese tonalli por segundo.
    Tonalli(f32),
    /// Las habilidades enfrían ese porcentaje más rápido.
    Enfriamiento(f32),
}

pub fn equip_def(id: &str) -> Option<&'static EquipDef> {
    catalogo().equipo.iter().find(|e| e.id == id)
}

pub fn consum_def(id: &str) -> Option<&'static ConsumDef> {
    catalogo().consumibles.iter().find(|e| e.id == id)
}

pub fn material_def(id: &str) -> Option<&'static MaterialDef> {
    catalogo().materiales.iter().find(|e| e.id == id)
}

/// Consumibles y materiales se apilan; el equipo ocupa un lugar por pieza.
pub fn stackable(id: &str) -> bool {
    consum_def(id).is_some() || material_def(id).is_some()
}

/// Nombre de cualquier objeto del catálogo.
pub fn name_of(id: &str) -> Option<&'static str> {
    equip_def(id).map(|d| d.nombre.as_str()).or_else(|| consum_def(id).map(|d| d.nombre.as_str())).or_else(|| material_def(id).map(|d| d.nombre.as_str()))
}

/// Precio de catálogo de cualquier objeto (0: no se compra ni se vende).
pub fn price_of(id: &str) -> u32 {
    equip_def(id).map(|d| d.precio).or_else(|| consum_def(id).map(|d| d.precio)).or_else(|| material_def(id).map(|d| d.precio)).unwrap_or(0)
}

/// Lo que suma cada nivel de mejora según la ranura (ticket 055): el arma, fuerza; la cabeza, vida; la capa,
/// defensa; el pectoral, tonalli; las sandalias, agilidad.
pub fn upgrade_bonus(r: Ranura, level: u8) -> Attrs {
    let n = level as i32;
    match r {
        Ranura::Arma => Attrs { fuerza: n, ..Default::default() },
        Ranura::Cabeza => Attrs { vida: 2 * n, ..Default::default() },
        Ranura::Capa => Attrs { defensa: n, ..Default::default() },
        Ranura::Pectoral => Attrs { tonalli: 5 * n, ..Default::default() },
        Ranura::Sandalias => Attrs { agilidad: n, ..Default::default() },
        Ranura::Chimalli => Attrs { defensa: n, ..Default::default() },
    }
}

/// Lugares distintos en la bolsa (cada pieza de equipo o pila de consumibles ocupa uno).
pub const CAPACITY: usize = 24;
/// Máximo de un mismo consumible en una pila.
pub const STACK: u32 = 9;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Stack {
    pub id: String,
    pub count: u32,
}

/// Bolsa + equipo puesto + nivel de mejora de cada pieza (por id, ticket 055).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Inventory {
    pub bag: Vec<Stack>,
    pub worn: [Option<String>; 6],
    /// Lo que usan 1 y 2 (081): el consumible y la comida elegidos (si no hay, el primero de la bolsa).
    pub rapidos: [Option<String>; 2],
    pub mejoras: std::collections::BTreeMap<String, u8>,
}

impl Inventory {
    /// Las pasivas de lo puesto (081).
    pub fn pasivas(&self) -> Vec<Pasiva> {
        self.worn.iter().flatten().filter_map(|id| equip_def(id).and_then(|d| d.pasiva)).collect()
    }

    /// La suma de una pasiva de lo puesto (por ejemplo, todo el bloqueo).
    pub fn pasiva(&self, f: impl Fn(Pasiva) -> Option<f32>) -> f32 {
        self.pasivas().into_iter().filter_map(f).sum()
    }

    /// Lo que usa la tecla 1 (`comida = false`) o 2 (`true`): lo elegido si sigue en la bolsa, o el primero de la
    /// bolsa de ese tipo (081).
    pub fn rapido(&self, comida: bool) -> Option<String> {
        let k = comida as usize;
        let es = |id: &str| consum_def(id).is_some_and(|d| d.comida == comida) && self.count(id) > 0;
        self.rapidos[k].clone().filter(|id| es(id)).or_else(|| self.bag.iter().map(|s| s.id.clone()).find(|id| es(id)))
    }

    /// El ataque automático del arma puesta (079).
    pub fn ataque(&self) -> Ataque {
        self.worn[Ranura::Arma.index()].as_deref().and_then(equip_def).and_then(|d| d.ataque).unwrap_or(ATAQUE_SIN_ARMA)
    }
}

impl Default for Inventory {
    /// Equipo inicial del guerrero serpiente: macuahuitl, penacho y capa de plumas; tres tamales.
    fn default() -> Self {
        let mut worn: [Option<String>; 6] = Default::default();
        worn[Ranura::Arma.index()] = Some("macuahuitl".into());
        worn[Ranura::Cabeza.index()] = Some("penacho-quetzal".into());
        worn[Ranura::Capa.index()] = Some("capa-plumas".into());
        Inventory { bag: vec![Stack { id: "tamal".into(), count: 3 }], worn, rapidos: Default::default(), mejoras: Default::default() }
    }
}

/// Resultado de usar un consumible: (vida, tonalli) a sumar.
pub fn effect_of(e: Efecto) -> (i32, i32) {
    match e {
        Efecto::Cura(v) => (v, 0),
        Efecto::Tonalli(t) => (0, t),
        Efecto::Ambos(v, t) => (v, t),
    }
}

impl Inventory {
    /// Mete un objeto (equipo o consumible). `false` si no cabe.
    pub fn add(&mut self, id: &str, count: u32) -> bool {
        if stackable(id) {
            if let Some(s) = self.bag.iter_mut().find(|s| s.id == id && s.count < STACK) {
                let room = STACK - s.count;
                if count <= room {
                    s.count += count;
                    return true;
                }
                s.count = STACK;
                return self.add(id, count - room);
            }
            if self.bag.len() >= CAPACITY {
                return false;
            }
            self.bag.push(Stack { id: id.into(), count: count.min(STACK) });
            if count > STACK {
                return self.add(id, count - STACK);
            }
            return true;
        }
        if equip_def(id).is_none() || self.bag.len() >= CAPACITY {
            return false;
        }
        for _ in 0..count {
            if self.bag.len() >= CAPACITY {
                return false;
            }
            self.bag.push(Stack { id: id.into(), count: 1 });
        }
        true
    }

    pub fn count(&self, id: &str) -> u32 {
        self.bag.iter().filter(|s| s.id == id).map(|s| s.count).sum()
    }

    /// Quita hasta `n` piezas del objeto; devuelve cuántas quitó (misiones de entrega, ticket 050).
    pub fn remove(&mut self, id: &str, n: u32) -> u32 {
        (0..n).take_while(|_| self.take(id)).count() as u32
    }

    fn take(&mut self, id: &str) -> bool {
        if let Some(i) = self.bag.iter().position(|s| s.id == id) {
            self.bag[i].count -= 1;
            if self.bag[i].count == 0 {
                self.bag.remove(i);
            }
            true
        } else {
            false
        }
    }

    /// Bonos totales del equipo puesto (con sus mejoras).
    pub fn bonus(&self) -> Attrs {
        self.worn.iter().flatten().filter_map(|id| equip_def(id)).fold(Attrs::default(), |a, d| a + d.bonos.attrs() + upgrade_bonus(d.ranura, self.level_of(&d.id)))
    }

    /// Nivel de mejora de una pieza (0–3).
    pub fn level_of(&self, id: &str) -> u8 {
        *self.mejoras.get(id).unwrap_or(&0)
    }

    /// ¿Tiene la pieza (en la bolsa o puesta)?
    pub fn owns(&self, id: &str) -> bool {
        self.count(id) > 0 || self.worn.iter().flatten().any(|w| w == id)
    }

    /// Diferencia de atributos si se pusiera `id` en su ranura (positivo = mejora).
    pub fn compare(&self, id: &str) -> Option<Attrs> {
        let d = equip_def(id)?;
        let now = self.worn[d.ranura.index()].as_deref().and_then(equip_def).map(|c| c.bonos.attrs()).unwrap_or_default();
        let new = d.bonos.attrs();
        Some(Attrs { vida: new.vida - now.vida, fuerza: new.fuerza - now.fuerza, tonalli: new.tonalli - now.tonalli, defensa: new.defensa - now.defensa, agilidad: new.agilidad - now.agilidad })
    }

    /// Se pone una pieza de la bolsa; la que estaba en esa ranura vuelve a la bolsa.
    pub fn equip(&mut self, id: &str) -> bool {
        let Some(d) = equip_def(id) else { return false };
        if !self.take(id) {
            return false;
        }
        let slot = d.ranura.index();
        if let Some(old) = self.worn[slot].take() {
            self.bag.push(Stack { id: old, count: 1 });
        }
        self.worn[slot] = Some(id.into());
        true
    }

    /// Quita la pieza de una ranura (las tres visibles siempre deben tener algo: no se pueden vaciar).
    pub fn unequip(&mut self, r: Ranura) -> bool {
        if matches!(r, Ranura::Arma | Ranura::Cabeza | Ranura::Capa) || self.bag.len() >= CAPACITY {
            // (el chimalli, el pectoral y las sandalias sí se pueden quitar)
            return false;
        }
        match self.worn[r.index()].take() {
            Some(id) => {
                self.bag.push(Stack { id, count: 1 });
                true
            }
            None => false,
        }
    }

    /// Gasta un consumible; devuelve (vida, tonalli) a recuperar, o `None` si no hay.
    pub fn consume(&mut self, id: &str) -> Option<(i32, i32)> {
        let d = consum_def(id)?;
        self.take(id).then(|| effect_of(d.efecto))
    }

    /// Aspecto del personaje según las tres ranuras visibles.
    pub fn look(&self) -> Equip {
        let set = |r: Ranura| self.worn[r.index()].as_deref().and_then(equip_def).and_then(|d| d.set).map(|s| s.set()).unwrap_or(Set::Quetzal);
        Equip { head: set(Ranura::Cabeza), cape: set(Ranura::Capa), weapon: set(Ranura::Arma) }
    }

    /// Viste las tres ranuras visibles con las piezas de un aspecto (depuración `QZ_EQUIP`); las que no tenía
    /// se crean.
    pub fn wear_look(&mut self, eq: &Equip) {
        for (r, set) in [(Ranura::Arma, eq.weapon), (Ranura::Cabeza, eq.head), (Ranura::Capa, eq.cape)] {
            if let Some(d) = catalogo().equipo.iter().find(|d| d.ranura == r && d.set.map(|s| s.set()) == Some(set)) {
                self.worn[r.index()] = Some(d.id.clone());
            }
        }
    }

    /// Primer consumible que cura (atajo de teclado).
    pub fn first_healing(&self) -> Option<String> {
        self.bag.iter().find(|s| consum_def(&s.id).is_some_and(|d| effect_of(d.efecto).0 > 0)).map(|s| s.id.clone())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_catalogue_loads_and_every_slot_has_items() {
        let c = catalogo();
        for r in RANURAS {
            assert!(c.equipo.iter().filter(|e| e.ranura == r).count() >= 2, "{r:?}");
        }
        assert!(c.consumibles.len() >= 3);
        // las ranuras visibles siempre traen set; las otras no
        for e in &c.equipo {
            assert_eq!(e.set.is_some(), matches!(e.ranura, Ranura::Arma | Ranura::Cabeza | Ranura::Capa), "{}", e.id);
        }
        // ids únicos y textos con glifos
        let mut ids: Vec<&str> = c.equipo.iter().map(|e| e.id.as_str()).chain(c.consumibles.iter().map(|e| e.id.as_str())).collect();
        let n = ids.len();
        ids.sort();
        ids.dedup();
        assert_eq!(ids.len(), n);
        for t in c.equipo.iter().flat_map(|e| [&e.nombre, &e.desc]).chain(c.consumibles.iter().flat_map(|e| [&e.nombre, &e.desc])) {
            assert!(t.chars().all(crate::font::has_glyph), "sin glifo: {t}");
        }
    }

    #[test]
    fn equipping_changes_the_bonus_and_compare_shows_the_difference() {
        let mut inv = Inventory::default();
        let before = inv.bonus();
        assert_eq!(before.fuerza, 2, "el macuahuitl da +2");
        inv.add("xiuhcoatl", 1);
        let diff = inv.compare("xiuhcoatl").unwrap();
        assert_eq!(diff.fuerza, 3, "xiuhcóatl (+5) contra macuahuitl (+2)");
        assert!(inv.equip("xiuhcoatl"));
        assert_eq!(inv.bonus().fuerza, before.fuerza + 3);
        assert_eq!(inv.count("macuahuitl"), 1, "el arma anterior vuelve a la bolsa");
        assert_eq!(inv.count("xiuhcoatl"), 0);
        assert_eq!(inv.look().weapon, Set::Fuego, "y se ve en el personaje");
        // pectoral en una ranura vacía: la comparación es contra nada
        inv.add("collar-jade", 1);
        assert_eq!(inv.compare("collar-jade").unwrap(), Attrs { defensa: 2, vida: 2, ..Default::default() });
        assert!(inv.equip("collar-jade"));
        assert!(inv.unequip(Ranura::Pectoral));
        assert!(!inv.unequip(Ranura::Arma), "el arma no se puede quitar sin poner otra");
        assert!(!inv.equip("no-existe"));
    }

    #[test]
    fn consumables_are_spent_and_apply_their_effect() {
        let mut inv = Inventory::default();
        assert_eq!(inv.count("tamal"), 3);
        assert_eq!(inv.consume("tamal"), Some((4, 0)));
        assert_eq!(inv.count("tamal"), 2);
        inv.add("copal", 1);
        assert_eq!(inv.consume("copal"), Some((3, 20)));
        assert_eq!(inv.consume("copal"), None, "ya no hay");
        assert_eq!(inv.first_healing().as_deref(), Some("tamal"));
    }

    #[test]
    fn the_bag_respects_its_capacity_and_stacks() {
        let mut inv = Inventory::default();
        assert!(inv.add("tamal", 6));
        assert_eq!(inv.count("tamal"), 9);
        assert_eq!(inv.bag.len(), 1, "se apilan hasta 9");
        assert!(inv.add("tamal", 1));
        assert_eq!(inv.bag.len(), 2, "el décimo abre otra pila");
        while inv.bag.len() < CAPACITY {
            assert!(inv.add("cactli", 1));
        }
        assert!(!inv.add("cactli", 1), "bolsa llena");
        assert!(!inv.add("atole", 1), "ni un consumible nuevo");
        assert!(inv.add("tamal", 1), "pero sí en una pila que tiene lugar");
    }
}
