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
    pub fn rule(self) -> &'static str {
        match self {
            CodexId::Espejo => "Tras una esquiva perfecta, la siguiente bendición que tomes se duplica.",
            CodexId::Serpiente => "El tercer golpe del combo en el suelo es un lanzador.",
            CodexId::Jaguar => "Recibir daño ya no corta el combo, pero curas la mitad.",
            CodexId::Lluvia => "Cada enemigo que muere suelta un rayo sobre el más cercano.",
            CodexId::Viento => "Puedes esquivar en el aire sin límite, pero cada esquiva cuesta 10 de energía.",
            CodexId::FuegoNuevo => "Durante el frenesí, cada enemigo derrotado lo alarga 1 s.",
            CodexId::Obsidiana => "Cada quinto golpe del combo es crítico.",
            CodexId::Colibri => "Cada salto en el aire suelta una ráfaga hacia abajo.",
            CodexId::Luna => "Los enemigos aturdidos en el aire reciben el doble de daño.",
            CodexId::Maiz => "Despejar una sala sin recibir daño da +1 vida máxima (hasta +3).",
            CodexId::Huesos => "El cacao ya no cura: se convierte en huesos, y los huesos valen el doble.",
            CodexId::Sol => "Si despejas una sala en menos de 30 s, su recompensa se duplica.",
            CodexId::Ehecatl => "Cualquier arma lanza cuchillas de viento al atacar.",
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

    /// Viento: esquivas aéreas ilimitadas.
    pub fn unlimited_air_dash(&self) -> bool {
        self.has(CodexId::Viento)
    }

    /// Energía que cuesta esquivar.
    pub fn dash_cost(&self) -> f32 {
        if self.has(CodexId::Viento) {
            10.0
        } else {
            0.0
        }
    }

    /// Fuego Nuevo: segundos que alarga el frenesí cada baja.
    pub fn frenzy_extend_on_kill(&self) -> f32 {
        if self.has(CodexId::FuegoNuevo) {
            1.0
        } else {
            0.0
        }
    }

    /// Obsidiana: ¿este golpe (número `combo_count` del combo) es crítico forzado?
    pub fn forced_crit(&self, combo_count: u32) -> bool {
        self.has(CodexId::Obsidiana) && combo_count > 0 && combo_count.is_multiple_of(5)
    }

    /// Colibrí: los saltos aéreos sueltan una ráfaga hacia abajo.
    pub fn air_jump_gust(&self) -> bool {
        self.has(CodexId::Colibri)
    }

    /// Luna: multiplicador de daño contra un enemigo aturdido en el aire.
    pub fn juggle_mult(&self, airborne_stunned: bool) -> i32 {
        if self.has(CodexId::Luna) && airborne_stunned {
            2
        } else {
            1
        }
    }

    /// Maíz: nuevo bono de vida máxima al despejar una sala.
    pub fn maize_bonus(&self, current: i32, took_damage: bool) -> i32 {
        if self.has(CodexId::Maiz) && !took_damage {
            (current + 1).min(3)
        } else {
            current
        }
    }

    /// Huesos: el cacao se vuelve huesos.
    pub fn cacao_becomes_bones(&self) -> bool {
        self.has(CodexId::Huesos)
    }

    pub fn bones_mult(&self) -> u32 {
        if self.has(CodexId::Huesos) {
            2
        } else {
            1
        }
    }

    /// Sol: ¿se duplica la recompensa de una sala despejada en `secs` segundos?
    pub fn doubles_reward(&self, secs: f32) -> bool {
        self.has(CodexId::Sol) && secs < 30.0
    }

    /// Ehécatl: cuchillas de viento con cualquier arma.
    pub fn wind_blades_any_weapon(&self) -> bool {
        self.has(CodexId::Ehecatl)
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
    fn at_least_12_codices_with_rule_text() {
        assert!(ALL.len() >= 12);
        for c in ALL {
            assert!(c.rule().len() > 20 && c.name().starts_with("Códice"));
        }
        assert_eq!(Codices::default().missing().len(), ALL.len());
        let mut x = Codices::default();
        x.add(CodexId::Sol);
        x.add(CodexId::Sol);
        assert_eq!(x.owned.len(), 1, "no se duplican");
        assert_eq!(x.missing().len(), ALL.len() - 1);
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

    #[test]
    fn viento_unlimited_air_dash_costs_energy() {
        let v = with(CodexId::Viento);
        assert!(v.unlimited_air_dash());
        assert_eq!(v.dash_cost(), 10.0);
        assert_eq!(Codices::default().dash_cost(), 0.0);
    }

    #[test]
    fn fuego_nuevo_extends_frenzy() {
        assert_eq!(with(CodexId::FuegoNuevo).frenzy_extend_on_kill(), 1.0);
        assert_eq!(Codices::default().frenzy_extend_on_kill(), 0.0);
    }

    #[test]
    fn obsidiana_every_fifth_hit_crits() {
        let o = with(CodexId::Obsidiana);
        assert!(o.forced_crit(5) && o.forced_crit(10));
        assert!(!o.forced_crit(4) && !o.forced_crit(0));
        assert!(!Codices::default().forced_crit(5));
    }

    #[test]
    fn colibri_air_jump_gust() {
        assert!(with(CodexId::Colibri).air_jump_gust());
        assert!(!Codices::default().air_jump_gust());
    }

    #[test]
    fn luna_doubles_damage_on_juggled() {
        let l = with(CodexId::Luna);
        assert_eq!(l.juggle_mult(true), 2);
        assert_eq!(l.juggle_mult(false), 1);
        assert_eq!(Codices::default().juggle_mult(true), 1);
    }

    #[test]
    fn maiz_grows_max_hp_on_clean_rooms_up_to_3() {
        let m = with(CodexId::Maiz);
        assert_eq!(m.maize_bonus(0, false), 1);
        assert_eq!(m.maize_bonus(1, true), 1, "si te golpearon no crece");
        assert_eq!(m.maize_bonus(3, false), 3, "tope de +3");
        assert_eq!(Codices::default().maize_bonus(0, false), 0);
    }

    #[test]
    fn huesos_turns_cacao_into_bones() {
        let h = with(CodexId::Huesos);
        assert!(h.cacao_becomes_bones());
        assert_eq!(h.bones_mult(), 2);
        assert_eq!(Codices::default().bones_mult(), 1);
    }

    #[test]
    fn sol_doubles_fast_rewards() {
        let s = with(CodexId::Sol);
        assert!(s.doubles_reward(12.0));
        assert!(!s.doubles_reward(31.0));
        assert!(!Codices::default().doubles_reward(5.0));
    }

    #[test]
    fn ehecatl_wind_blades_with_any_weapon() {
        assert!(with(CodexId::Ehecatl).wind_blades_any_weapon());
        assert!(!Codices::default().wind_blades_any_weapon());
    }
}
