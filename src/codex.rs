//! Códices (ticket 005, HU-4 de `docs/definiciones/roguelite-mictlan.md`): reliquias de papel amate que
//! cambian **una regla** del juego, no solo un número. Cada regla es una función pura que el juego consulta,
//! con su prueba. Duran la partida.

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CodexId {
    Espejo,
    Serpiente,
    Jaguar,
    Lluvia,
    Viento,
    FuegoNuevo,
    Obsidiana,
    Colibri,
    Luna,
    Maiz,
    Huesos,
    Sol,
    Ehecatl,
}

pub const ALL: [CodexId; 13] = [
    CodexId::Espejo,
    CodexId::Serpiente,
    CodexId::Jaguar,
    CodexId::Lluvia,
    CodexId::Viento,
    CodexId::FuegoNuevo,
    CodexId::Obsidiana,
    CodexId::Colibri,
    CodexId::Luna,
    CodexId::Maiz,
    CodexId::Huesos,
    CodexId::Sol,
    CodexId::Ehecatl,
];

impl CodexId {
    pub fn name(self) -> &'static str {
        match self {
            CodexId::Espejo => "Códice del Espejo",
            CodexId::Serpiente => "Códice de la Serpiente",
            CodexId::Jaguar => "Códice del Jaguar",
            CodexId::Lluvia => "Códice de la Lluvia",
            CodexId::Viento => "Códice del Viento",
            CodexId::FuegoNuevo => "Códice del Fuego Nuevo",
            CodexId::Obsidiana => "Códice de Obsidiana",
            CodexId::Colibri => "Códice del Colibrí",
            CodexId::Luna => "Códice de la Luna",
            CodexId::Maiz => "Códice del Maíz",
            CodexId::Huesos => "Códice de los Huesos",
            CodexId::Sol => "Códice del Sol",
            CodexId::Ehecatl => "Códice de Ehécatl",
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct Codices {
    pub owned: Vec<CodexId>,
}

impl Codices {
    pub fn has(&self, c: CodexId) -> bool {
        self.owned.contains(&c)
    }

    pub fn add(&mut self, c: CodexId) {
        if !self.has(c) {
            self.owned.push(c);
        }
    }

    /// Códices que aún no se tienen (para elegir uno al entregarlo).
    pub fn missing(&self) -> Vec<CodexId> {
        ALL.iter().copied().filter(|c| !self.has(*c)).collect()
    }

    /// Espejo: la próxima bendición se toma dos veces si hubo esquiva perfecta.
    pub fn doubles_next_boon(&self, perfect_dodge_pending: bool) -> bool {
        self.has(CodexId::Espejo) && perfect_dodge_pending
    }

    /// Serpiente: el remate del combo en el suelo lanza en vez de empujar.
    pub fn finisher_launches(&self) -> bool {
        self.has(CodexId::Serpiente)
    }

    /// Jaguar: el combo sobrevive al daño.
    pub fn keeps_combo_on_hurt(&self) -> bool {
        self.has(CodexId::Jaguar)
    }

    /// Jaguar: cuánto cura realmente una curación de `n` (`roll` ∈ [0,1) desempata la mitad de 1).
    pub fn heal_amount(&self, n: i32, roll: f32) -> i32 {
        if !self.has(CodexId::Jaguar) || n <= 0 {
            return n;
        }
        let half = n / 2;
        if n % 2 == 1 && roll < 0.5 {
            half + 1
        } else {
            half
        }
    }

    /// Lluvia: rayo sobre el enemigo más cercano al morir uno.
    pub fn bolt_on_kill(&self) -> bool {
        self.has(CodexId::Lluvia)
    }

    /// Energía que cuesta esquivar.
    pub fn dash_cost(&self) -> f32 {
        if self.has(CodexId::Viento) {
            10.0
        } else {
            0.0
        }
    }

}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(c: CodexId) -> Codices {
        let mut x = Codices::default();
        x.add(c);
        x
    }


    #[test]
    fn espejo_doubles_next_boon_after_perfect_dodge() {
        assert!(!Codices::default().doubles_next_boon(true));
        assert!(with(CodexId::Espejo).doubles_next_boon(true));
        assert!(!with(CodexId::Espejo).doubles_next_boon(false));
    }

    #[test]
    fn serpiente_finisher_launches() {
        assert!(!Codices::default().finisher_launches());
        assert!(with(CodexId::Serpiente).finisher_launches());
    }

    #[test]
    fn jaguar_keeps_combo_and_halves_heals() {
        let j = with(CodexId::Jaguar);
        assert!(j.keeps_combo_on_hurt());
        assert_eq!(j.heal_amount(4, 0.9), 2);
        assert_eq!(j.heal_amount(1, 0.2), 1, "la mitad de 1 se redondea a favor con 50%");
        assert_eq!(j.heal_amount(1, 0.8), 0);
        assert_eq!(Codices::default().heal_amount(1, 0.8), 1);
        assert!(!Codices::default().keeps_combo_on_hurt());
    }

    #[test]
    fn lluvia_bolt_on_kill() {
        assert!(with(CodexId::Lluvia).bolt_on_kill());
        assert!(!Codices::default().bolt_on_kill());
    }









}
