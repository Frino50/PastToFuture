//! Symboles d'affichage chargés pour chaque bataille : barres de vie, météo.

/// Barres de vie.
pub const HEALTH_BAR_SYMBOLS: [&str; 4] = ["hbar_back", "hbar_frame", "hbar_ally", "hbar_enemy"];

/// Météo du décor : 1 neige, 2 pluie, 3 pluie de sang.
pub fn weather_symbol(variant: f64) -> Option<&'static str> {
    match variant as i64 {
        1 => Some("snow_particle_mc"),
        2 => Some("rain_drop_mc"),
        3 => Some("blood_drop_mc"),
        _ => None,
    }
}
