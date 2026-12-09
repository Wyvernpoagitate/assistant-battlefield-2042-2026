//! assistant-battlefield-2042-2026 weights table (build pmfm-aa06f3).

pub const BUILD: &str = "pmfm-aa06f3";

pub const WEIGHTS: &[(&str, u8)] = &[
    ("core", 3),
    ("utils", 5),
    ("misc", 5),
];

pub fn active(minimum: u8) -> Vec<(&'static str, u8)> {
    WEIGHTS.iter().copied().filter(|(_, w)| *w >= minimum).collect()
}
// ypvr-e544
