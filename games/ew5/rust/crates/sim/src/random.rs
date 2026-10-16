//! Hasard de la simulation : générateur à graine (mulberry32), le même sur toutes les machines.

/// Générateur mulberry32 (entiers 32 bits) : rapide, et la même suite partout pour une graine.
#[derive(Clone, Debug)]
pub struct Random {
    /// État interne : le lire et le remettre permet de reprendre une suite.
    pub state: u32,
}

impl Random {
    pub fn new(seed: u32) -> Self {
        Self { state: seed }
    }

    /// Recommence la suite depuis cette graine.
    pub fn seed(&mut self, seed: u32) {
        self.state = seed;
    }

    /// Nombre dans [0, 1).
    pub fn next_f64(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let s = self.state;
        let mut t = (s ^ (s >> 15)).wrapping_mul(s | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// La suite d'une graine ne doit jamais changer : les batailles de référence en dépendent.
    #[test]
    fn same_sequence_for_a_seed() {
        let mut r = Random::new(1234);
        let got: Vec<f64> = (0..5).map(|_| r.next_f64()).collect();
        assert_eq!(
            got,
            [
                0.07329497812315822,
                0.7034119898453355,
                0.9028560190927237,
                0.9705493662040681,
                0.04096397617831826
            ]
        );
        assert_eq!(r.state, 567_895_707);
        let mut r0 = Random::new(0);
        assert_eq!((r0.next_f64(), r0.next_f64()), (0.26642920868471265, 0.0003297457005828619));
    }

    #[test]
    fn stays_in_unit_interval() {
        let mut r = Random::new(42);
        assert!((0..100_000).map(|_| r.next_f64()).all(|v| (0.0..1.0).contains(&v)));
    }
}
