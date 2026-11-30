//! Equipo: 3 ranuras (Cabeza, Capa, Arma) x 4 sets (Quetzal base, Viento, Fuego, Jade).
//! El arma (arma sagrada) define el estilo de combate; cabeza y capa son atavíos cosméticos.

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
    pub fn color(self) -> Color {
        match self {
            Set::Quetzal => hex(0x3fd68a),
            Set::Viento => hex(0x9ad8ff),
            Set::Fuego => hex(0xff8a1f),
            Set::Jade => hex(0x3ec9a0),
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
        (Slot::Cabeza, Set::Quetzal) => "Casco de serpiente con penacho de quetzal.",
        (Slot::Cabeza, Set::Viento) => "Gorro cónico y pico rojo de Ehécatl.",
        (Slot::Cabeza, Set::Fuego) => "Yelmo de la serpiente de fuego con cresta de llamas.",
        (Slot::Cabeza, Set::Jade) => "Máscara de jade con casco de serpiente.",
        (Slot::Capa, Set::Quetzal) => "Capa de plumas verdes con puntas rojas.",
        (Slot::Capa, Set::Viento) => "Capa de plumas blancas y azules, larga como alas.",
        (Slot::Capa, Set::Fuego) => "Manto rojo con borde de llamas.",
        (Slot::Capa, Set::Jade) => "Manto verde con cuentas de jade.",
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
