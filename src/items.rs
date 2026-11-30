//! Equipo: 3 ranuras (Cabeza, Capa, Arma) x 4 sets (Quetzal base, Viento, Fuego, Jade).
//! Cada pieza cambia la apariencia del personaje y sus estadísticas/habilidades.
//! Llevar 2 o 3 piezas del mismo set activa bonos de set.

use macroquad::prelude::Color;

use crate::art::hex;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Set {
    Quetzal = 0,
    Viento = 1,
    Fuego = 2,
    Jade = 3,
}

pub const SETS: [Set; 4] = [Set::Quetzal, Set::Viento, Set::Fuego, Set::Jade];

impl Set {
    pub fn name(self) -> &'static str {
        match self {
            Set::Quetzal => "Quetzal",
            Set::Viento => "Ehécatl",
            Set::Fuego => "Xiuhcóatl",
            Set::Jade => "Jade",
        }
    }
    pub fn color(self) -> Color {
        match self {
            Set::Quetzal => hex(0x3fd68a),
            Set::Viento => hex(0x9ad8ff),
            Set::Fuego => hex(0xff8a1f),
            Set::Jade => hex(0x3ec9a0),
        }
    }
    pub fn bonus2(self) -> &'static str {
        match self {
            Set::Quetzal => "",
            Set::Viento => "2 piezas: +1 salto en el aire.",
            Set::Fuego => "2 piezas: las quemaduras hacen el doble de daño.",
            Set::Jade => "2 piezas: regeneras 1 vida cada 8 s.",
        }
    }
    pub fn bonus3(self) -> &'static str {
        match self {
            Set::Quetzal => "",
            Set::Viento => "3 piezas: cada esquiva lanza un vendaval que daña.",
            Set::Fuego => "3 piezas: la Serpiente de fuego cuesta la mitad y +1 daño.",
            Set::Jade => "3 piezas: escudo de jade aunque no tengas la habilidad, y recarga 2x más rápido.",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Slot {
    Cabeza = 0,
    Capa = 1,
    Arma = 2,
}

pub const SLOTS: [Slot; 3] = [Slot::Cabeza, Slot::Capa, Slot::Arma];

impl Slot {
    pub fn name(self) -> &'static str {
        match self {
            Slot::Cabeza => "Cabeza",
            Slot::Capa => "Capa",
            Slot::Arma => "Arma",
        }
    }
}

pub fn item_name(slot: Slot, set: Set) -> &'static str {
    match (slot, set) {
        (Slot::Cabeza, Set::Quetzal) => "Penacho de Quetzal",
        (Slot::Cabeza, Set::Viento) => "Tocado de Ehécatl",
        (Slot::Cabeza, Set::Fuego) => "Yelmo de Xiuhcóatl",
        (Slot::Cabeza, Set::Jade) => "Máscara de Jade",
        (Slot::Capa, Set::Quetzal) => "Capa de Plumas",
        (Slot::Capa, Set::Viento) => "Capa del Viento",
        (Slot::Capa, Set::Fuego) => "Capa Ígnea",
        (Slot::Capa, Set::Jade) => "Manto de Jade",
        (Slot::Arma, Set::Quetzal) => "Macuahuitl",
        (Slot::Arma, Set::Viento) => "Bastón de Ehécatl",
        (Slot::Arma, Set::Fuego) => "Xiuhcóatl",
        (Slot::Arma, Set::Jade) => "Lanza de Jade",
    }
}

pub fn item_desc(slot: Slot, set: Set) -> &'static str {
    match (slot, set) {
        (Slot::Cabeza, Set::Quetzal) => "Plumas sagradas del quetzal. Sin efectos especiales.",
        (Slot::Cabeza, Set::Viento) => "Gorro cónico y pico del dios del viento. +15% velocidad.",
        (Slot::Cabeza, Set::Fuego) => "Cabeza de la serpiente de fuego. +1 daño a todo.",
        (Slot::Cabeza, Set::Jade) => "Máscara de piedra preciosa. +2 vida máxima.",
        (Slot::Capa, Set::Quetzal) => "Capa de plumas verdes. Sin efectos especiales.",
        (Slot::Capa, Set::Viento) => "Mantén SALTAR en el aire para planear.",
        (Slot::Capa, Set::Fuego) => "Arde con tonalli. +10 regeneración de energía por segundo.",
        (Slot::Capa, Set::Jade) => "25% de probabilidad de bloquear un golpe.",
        (Slot::Arma, Set::Quetzal) => "Garrote con filos de obsidiana. Equilibrado: 3 de daño.",
        (Slot::Arma, Set::Viento) => "Cada ataque lanza una cuchilla de viento que atraviesa enemigos.",
        (Slot::Arma, Set::Fuego) => "La serpiente de fuego: cada golpe quema al enemigo.",
        (Slot::Arma, Set::Jade) => "Gran alcance. 15% de curarte 1 vida por golpe.",
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Equip {
    pub head: Set,
    pub cape: Set,
    pub weapon: Set,
}

impl Default for Equip {
    fn default() -> Self {
        Equip { head: Set::Quetzal, cape: Set::Quetzal, weapon: Set::Quetzal }
    }
}

impl Equip {
    pub fn get(&self, slot: Slot) -> Set {
        match slot {
            Slot::Cabeza => self.head,
            Slot::Capa => self.cape,
            Slot::Arma => self.weapon,
        }
    }
    pub fn put(&mut self, slot: Slot, set: Set) {
        match slot {
            Slot::Cabeza => self.head = set,
            Slot::Capa => self.cape = set,
            Slot::Arma => self.weapon = set,
        }
    }
    pub fn count(&self, set: Set) -> usize {
        [self.head, self.cape, self.weapon].iter().filter(|s| **s == set).count()
    }
}

/// Qué piezas ha encontrado el jugador: owned[slot][set].
#[derive(Clone, Debug)]
pub struct Inventory {
    pub owned: [[bool; 4]; 3],
}

impl Default for Inventory {
    fn default() -> Self {
        let mut owned = [[false; 4]; 3];
        for s in owned.iter_mut() {
            s[Set::Quetzal as usize] = true;
        }
        Inventory { owned }
    }
}

impl Inventory {
    pub fn has(&self, slot: Slot, set: Set) -> bool {
        self.owned[slot as usize][set as usize]
    }
    pub fn add(&mut self, slot: Slot, set: Set) {
        self.owned[slot as usize][set as usize] = true;
    }
    /// Siguiente pieza poseída en la ranura, en la dirección `dir` (+1/-1).
    pub fn cycle(&self, slot: Slot, current: Set, dir: i32) -> Set {
        let mut i = current as i32;
        for _ in 0..4 {
            i = (i + dir).rem_euclid(4);
            if self.owned[slot as usize][i as usize] {
                return SETS[i as usize];
            }
        }
        current
    }
}
