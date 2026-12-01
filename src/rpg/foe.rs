//! Enemigos y muñecos de práctica del modo cenital (tickets 032–034). Cada uno aparece donde su letra lo marca
//! en el mapa de la zona.

use macroquad::prelude::*;

use super::motion::{self, Grid};

/// Tipos de enemigo. Las letras del mapa están en `FoeKind::from_char`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FoeKind {
    /// Muñeco de práctica: no ataca, se levanta solo.
    Muneco,
}

impl FoeKind {
    pub fn from_char(c: u8) -> Option<FoeKind> {
        match c {
            b'U' => Some(FoeKind::Muneco),
            _ => None,
        }
    }

    pub fn max_hp(self) -> i32 {
        match self {
            FoeKind::Muneco => 40,
        }
    }

    pub fn defense(self) -> i32 {
        0
    }

    /// Caja de colisión (pies).
    pub fn size(self) -> Vec2 {
        vec2(10.0, 6.0)
    }
}

/// Fricción del empuje (fracción que queda por segundo).
const KNOCK_DRAG: f32 = 0.0008;

#[derive(Clone, Debug)]
pub struct Foe {
    pub kind: FoeKind,
    /// Esquina superior izquierda de la caja de pies.
    pub pos: Vec2,
    pub vel: Vec2,
    pub hp: i32,
    pub flash: f32,
    /// Golpe del héroe que ya lo alcanzó (cada golpe daña una sola vez).
    pub last_swing: u32,
    /// Segundos desde el último golpe recibido.
    pub since_hit: f32,
    /// Derribado: segundos que lleva caído (el muñeco se levanta).
    pub down: Option<f32>,
    pub t: f32,
}

impl Foe {
    pub fn new(kind: FoeKind, pos: Vec2) -> Foe {
        Foe { kind, pos, vel: Vec2::ZERO, hp: kind.max_hp(), flash: 0.0, last_swing: 0, since_hit: 99.0, down: None, t: 0.0 }
    }

    pub fn center(&self) -> Vec2 {
        self.pos + self.kind.size() / 2.0
    }

    /// Centro del cuerpo (más arriba que los pies): donde salen los números y se mide el alcance.
    pub fn body(&self) -> Vec2 {
        self.center() + vec2(0.0, -8.0)
    }

    pub fn alive(&self) -> bool {
        self.down.is_none() && self.hp > 0
    }

    /// Recibe un golpe ya calculado.
    pub fn take(&mut self, dmg: i32, push: Vec2, swing: u32) {
        self.hp -= dmg;
        self.vel = push;
        self.flash = 0.12;
        self.last_swing = swing;
        self.since_hit = 0.0;
        if self.hp <= 0 {
            self.down = Some(0.0);
        }
    }

    pub fn update(&mut self, g: &impl Grid, dt: f32) {
        self.t += dt;
        self.flash = (self.flash - dt).max(0.0);
        self.since_hit += dt;
        if self.vel.length_squared() > 1.0 {
            self.pos = motion::move_and_slide(g, self.pos, self.kind.size(), self.vel * dt).0;
            self.vel *= KNOCK_DRAG.powf(dt);
        } else {
            self.vel = Vec2::ZERO;
        }
        match self.kind {
            FoeKind::Muneco => {
                if let Some(d) = self.down.as_mut() {
                    *d += dt;
                    if *d > 1.5 {
                        self.down = None;
                        self.hp = self.kind.max_hp();
                    }
                } else if self.since_hit > 3.0 {
                    self.hp = self.kind.max_hp();
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Open;
    impl Grid for Open {
        fn solid(&self, _: i32, _: i32) -> bool {
            false
        }
        fn pit(&self, _: i32, _: i32) -> bool {
            false
        }
    }

    #[test]
    fn the_dummy_slides_when_hit_falls_and_gets_back_up() {
        let mut f = Foe::new(FoeKind::Muneco, vec2(100.0, 100.0));
        f.take(10, vec2(150.0, 0.0), 1);
        assert_eq!(f.hp, 30);
        for _ in 0..30 {
            f.update(&Open, 1.0 / 60.0);
        }
        assert!(f.pos.x > 105.0, "el empuje lo desliza");
        let x = f.pos.x;
        for _ in 0..60 {
            f.update(&Open, 1.0 / 60.0);
        }
        assert!(f.pos.x - x < 3.0, "y frena");
        f.take(99, Vec2::ZERO, 2);
        assert!(!f.alive());
        for _ in 0..100 {
            f.update(&Open, 1.0 / 60.0);
        }
        assert!(f.alive() && f.hp == f.kind.max_hp(), "el muñeco se levanta");
    }
}
