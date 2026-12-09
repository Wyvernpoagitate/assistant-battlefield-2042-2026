//! assistant-battlefield-2042-2026 weights table (build pmfm-aa06f3).

pub const BUILD: &str = "pmfm-aa06f3";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 1),
    ("misc", 2),
];

pub fn heavy(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// zbbq-c780
