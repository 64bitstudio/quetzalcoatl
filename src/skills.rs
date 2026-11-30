//! Árbol de habilidades: 3 ramas (Viento, Fuego, Jade) x 4 niveles.
//! Cada nodo cuesta 1 punto y requiere el nodo anterior de su rama.

use macroquad::prelude::Color;

use crate::art::hex;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Skill {
    DobleSalto,
    Rafaga,
    PiesLigeros,
    Torbellino,
    FiloArdiente,
    SerpienteFuego,
    Combustion,
    NuevoFuego,
    PielJade,
    SangrePreciosa,
    Escudo,
    Renacer,
}

impl Skill {
    pub fn pos(self) -> (usize, usize) {
        let i = self as usize;
        (i / 4, i % 4)
    }
}

pub struct SkillDef {
    pub name: &'static str,
    pub desc: &'static str,
}

pub const BRANCHES: [&str; 3] = ["Viento", "Fuego", "Jade"];

pub fn branch_color(b: usize) -> Color {
    match b {
        0 => hex(0x9ad8ff),
        1 => hex(0xff8a1f),
        _ => hex(0x3ec9a0),
    }
}

pub const SKILLS: [[SkillDef; 4]; 3] = [
    [
        SkillDef { name: "Doble salto", desc: "Las plumas de Quetzalcóatl te permiten saltar otra vez en el aire." },
        SkillDef { name: "Ráfaga", desc: "Tu esquiva (C / L) se vuelve viento cortante: dura más y daña a todo enemigo que atraviesas." },
        SkillDef { name: "Pies ligeros", desc: "+20% velocidad de movimiento y la esquiva se recarga el doble de rápido." },
        SkillDef { name: "Torbellino", desc: "V / U: un remolino de Ehécatl te rodea 3 s y destroza a quien se acerque (50 energía)." },
    ],
    [
        SkillDef { name: "Filo ardiente", desc: "Tus ataques cuerpo a cuerpo hacen +1 de daño y queman a los enemigos." },
        SkillDef { name: "Serpiente de fuego", desc: "X / K: lanzas una Xiuhcóatl ondulante que quema (20 energía)." },
        SkillDef { name: "Combustión", desc: "Los enemigos que mueren quemándose explotan y dañan a los cercanos." },
        SkillDef { name: "Fuego Nuevo", desc: "B / I: una lluvia de fuego cae del cielo frente a ti (60 energía)." },
    ],
    [
        SkillDef { name: "Piel de jade", desc: "+2 de vida máxima." },
        SkillDef { name: "Sangre preciosa", desc: "Cada enemigo derrotado te da 10 energía y 35% de curar 1 vida." },
        SkillDef { name: "Escudo de jade", desc: "Un escudo absorbe por completo un golpe. Se recarga en 8 s." },
        SkillDef { name: "Renacer", desc: "Al morir, renaces una vez con la mitad de vida (se renueva en cada altar)." },
    ],
];

#[derive(Clone, Debug, Default)]
pub struct SkillTree {
    pub owned: [[bool; 4]; 3],
}

impl SkillTree {
    pub fn has(&self, s: Skill) -> bool {
        let (b, t) = s.pos();
        self.owned[b][t]
    }
    pub fn can_buy(&self, b: usize, t: usize) -> bool {
        !self.owned[b][t] && (t == 0 || self.owned[b][t - 1])
    }
    pub fn total(&self) -> usize {
        self.owned.iter().flatten().filter(|x| **x).count()
    }
}
