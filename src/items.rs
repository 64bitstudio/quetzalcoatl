//! Equipo: 3 ranuras (Cabeza, Capa, Arma) x 4 sets (Quetzal base, Viento, Fuego, Jade).
//! El arma (arma sagrada) define el estilo de combate; cabeza y capa son atavíos cosméticos.



#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Set {
    Quetzal = 0,
    Viento = 1,
    Fuego = 2,
    Jade = 3,
}

/// Los cuatro sets (las pruebas del arte del héroe los combinan todos).
#[cfg(test)]
pub const SETS: [Set; 4] = [Set::Quetzal, Set::Viento, Set::Fuego, Set::Jade];

impl Set {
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
}
