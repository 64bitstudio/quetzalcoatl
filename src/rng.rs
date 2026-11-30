//! Generador aleatorio con semilla (PCG32), separado de `macroquad::rand`.
//! Todo lo que deba ser reproducible a partir de una semilla (mapa de salas, recompensas ofrecidas,
//! botín, Tonalli del día) usa este RNG; los efectos visuales pueden seguir usando el RNG global.

/// PCG32 (XSH-RR) de Melissa O'Neill: pequeño, rápido y con buena calidad estadística.
#[derive(Clone, Debug)]
pub struct Rng {
    state: u64,
    inc: u64,
}

const MULT: u64 = 6_364_136_223_846_793_005;

impl Rng {
    pub fn new(seed: u64) -> Rng {
        let mut r = Rng { state: 0, inc: (0xda3e_39cb_94b9_5bdb << 1) | 1 };
        r.next_u32();
        r.state = r.state.wrapping_add(seed);
        r.next_u32();
        r
    }

    pub fn next_u32(&mut self) -> u32 {
        let old = self.state;
        self.state = old.wrapping_mul(MULT).wrapping_add(self.inc);
        let xorshifted = (((old >> 18) ^ old) >> 27) as u32;
        let rot = (old >> 59) as u32;
        xorshifted.rotate_right(rot)
    }

    /// Flotante uniforme en [0, 1).
    pub fn next_f32(&mut self) -> f32 {
        (self.next_u32() >> 8) as f32 / (1u32 << 24) as f32
    }

    /// `true` con probabilidad `p`.
    pub fn chance(&mut self, p: f32) -> bool {
        self.next_f32() < p
    }
}

/// Mezcla un número (p. ej. la hora actual) en una semilla bien distribuida (SplitMix64).
pub fn mix_seed(x: u64) -> u64 {
    let mut z = x.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_same_sequence() {
        let mut a = Rng::new(1234);
        let mut b = Rng::new(1234);
        for _ in 0..1000 {
            assert_eq!(a.next_u32(), b.next_u32());
        }
    }

    #[test]
    fn different_seeds_differ() {
        let mut a = Rng::new(1);
        let mut b = Rng::new(2);
        let sa: Vec<u32> = (0..16).map(|_| a.next_u32()).collect();
        let sb: Vec<u32> = (0..16).map(|_| b.next_u32()).collect();
        assert_ne!(sa, sb);
    }

    #[test]
    fn floats_in_unit_range_and_spread() {
        let mut r = Rng::new(99);
        let mut low = 0;
        for _ in 0..10_000 {
            let f = r.next_f32();
            assert!((0.0..1.0).contains(&f));
            if f < 0.5 {
                low += 1;
            }
        }
        // distribución razonablemente uniforme
        assert!((4_500..5_500).contains(&low), "mitad inferior: {low}");
    }

    #[test]
    fn chance_extremes() {
        let mut r = Rng::new(7);
        assert!((0..100).all(|_| !r.chance(0.0)));
        assert!((0..100).all(|_| r.chance(1.0)));
    }

    #[test]
    fn mix_seed_spreads_close_inputs() {
        assert_ne!(mix_seed(1), mix_seed(2));
        assert_ne!(mix_seed(0), 0);
    }
}
