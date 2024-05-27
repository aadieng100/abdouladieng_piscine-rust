pub fn fahrenheit_to_celsius(f: f64) -> f64 {
    let c = (f - 32.0) * 5.0 / 9.0;
    // Arrondir à 15 décimales
    (c * 1e15).round() / 1e15
}

pub fn celsius_to_fahrenheit(c: f64) -> f64 {
    (c * 9.0 / 5.0) + 32.0
}