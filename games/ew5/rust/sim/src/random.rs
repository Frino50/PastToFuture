//! Hasard de la simulation et empreinte d'état : portage de `src/game/random.ts`, au bit près.

/// Générateur mulberry32 (entiers 32 bits), identique à `Random` de random.ts.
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

    /// Nombre dans [0, 1), comme `Math.random` (et `Random.next` en TypeScript, même nom).
    #[allow(clippy::should_implement_trait)]
    pub fn next(&mut self) -> f64 {
        self.state = self.state.wrapping_add(0x6d2b_79f5);
        let s = self.state;
        let mut t = (s ^ (s >> 15)).wrapping_mul(s | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// Empreinte FNV-1a 32 bits d'une suite d'octets (les tableaux typés de TypeScript, en
/// little-endian), comme `fingerprint` de random.ts.
pub fn fingerprint<'a>(chunks: impl IntoIterator<Item = &'a [u8]>) -> u32 {
    let mut hash: u32 = 0x811c_9dc5;
    for chunk in chunks {
        for &b in chunk {
            hash = (hash ^ u32::from(b)).wrapping_mul(0x0100_0193);
        }
    }
    hash
}

#[cfg(test)]
mod tests {
    use super::*;

    // Valeurs de référence produites par random.ts (TypeScript).
    #[test]
    fn same_sequence_as_typescript() {
        let mut r = Random::new(1234);
        let got: Vec<f64> = (0..5).map(|_| r.next()).collect();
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
        assert_eq!((r0.next(), r0.next()), (0.26642920868471265, 0.0003297457005828619));
    }

    #[test]
    fn same_fingerprint_as_typescript() {
        let f64s: Vec<u8> = [1.0f64, 2.5, -3.0].iter().flat_map(|v| v.to_le_bytes()).collect();
        let f32s: Vec<u8> = [0.1f32, 7.0].iter().flat_map(|v| v.to_le_bytes()).collect();
        let u8s = [1u8, 2, 3];
        assert_eq!(fingerprint([f64s.as_slice(), f32s.as_slice(), u8s.as_slice()]), 846_003_478);
        assert_eq!(fingerprint([]), 2_166_136_261);
    }
}
