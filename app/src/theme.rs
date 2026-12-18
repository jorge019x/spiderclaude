//! Colour helpers and the built-in palettes (values from the original's theme table, in OKLCH).

use egui::Color32;

/// Converts an OKLCH colour to an sRGB colour (standard OKLab matrices).
pub fn oklch(l: f32, c: f32, h_deg: f32) -> [u8; 4] {
    let h = h_deg.to_radians();
    let a = c * h.cos();
    let b = c * h.sin();
    let l_ = l + 0.396_337_78 * a + 0.215_803_76 * b;
    let m_ = l - 0.105_561_346 * a - 0.063_854_17 * b;
    let s_ = l - 0.089_484_18 * a - 1.291_485_5 * b;
    let (l3, m3, s3) = (l_ * l_ * l_, m_ * m_ * m_, s_ * s_ * s_);
    let r = 4.076_741_7 * l3 - 3.307_711_6 * m3 + 0.230_969_94 * s3;
    let g = -1.268_438 * l3 + 2.609_757_4 * m3 - 0.341_319_38 * s3;
    let bl = -0.004_196_086_3 * l3 - 0.703_418_6 * m3 + 1.707_614_7 * s3;
    let enc = |x: f32| {
        let x = x.clamp(0.0, 1.0);
        let v = if x <= 0.003_130_8 { 12.92 * x } else { 1.055 * x.powf(1.0 / 2.4) - 0.055 };
        (v * 255.0).round().clamp(0.0, 255.0) as u8
    };
    [enc(r), enc(g), enc(bl), 255]
}

pub fn c32(c: [u8; 4]) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3])
}

pub fn with_alpha(c: [u8; 4], a: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(c[0], c[1], c[2], (c[3] as f32 * a.clamp(0.0, 1.0)) as u8)
}

pub fn mix(a: [u8; 4], b: [u8; 4], t: f32) -> [u8; 4] {
    let f = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * t).round() as u8;
    [f(a[0], b[0]), f(a[1], b[1]), f(a[2], b[2]), f(a[3], b[3])]
}

pub fn hex(rgb: u32) -> [u8; 4] {
    [(rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8, 255]
}

pub fn luminance(c: [u8; 4]) -> f32 {
    (0.2126 * c[0] as f32 + 0.7152 * c[1] as f32 + 0.0722 * c[2] as f32) / 255.0
}

/// (background, foreground, accent) for one preset and mode.
pub struct Preset {
    pub id: &'static str,
    pub name: &'static str,
}

pub const PRESETS: &[Preset] = &[
    Preset { id: "system", name: "Negro puro" },
    Preset { id: "classic", name: "Clásico" },
    Preset { id: "grove", name: "Bosque" },
    Preset { id: "ocean", name: "Océano" },
    Preset { id: "ember", name: "Brasa" },
    Preset { id: "iris", name: "Iris" },
    Preset { id: "sakura", name: "Sakura (extra)" },
    Preset { id: "neon", name: "Neón (extra)" },
];

/// Returns background, foreground, accent for a preset.
pub fn preset_colors(id: &str, dark: bool) -> ([u8; 4], [u8; 4], [u8; 4]) {
    let fg_dark = oklch(0.990_339, 0.008_411, 325.64);
    let fg_light = oklch(0.222_003, 0.034_79, 328.979);
    match (id, dark) {
        ("classic", false) => (oklch(0.982_446, 0.010_114, 325.653), oklch(0.325_698, 0.116_116, 325.037), oklch(0.591_646, 0.217_985, 0.584)),
        ("classic", true) => (oklch(0.228_13, 0.020_366, 307.469), oklch(0.980_735, 0.004_092, 301.426), oklch(0.460_685, 0.185_347, 4.099)),
        ("grove", false) => (oklch(0.972_369, 0.005_497, 157.15), fg_light, oklch(0.523_295, 0.112_292, 158.089)),
        ("grove", true) => (oklch(0.260_865, 0.021_52, 162.75), fg_dark, oklch(0.796_228, 0.133_058, 157.319)),
        ("ocean", false) => (oklch(0.974_199, 0.002_856, 241.597), fg_light, oklch(0.536_684, 0.120_219, 247.01)),
        ("ocean", true) => (oklch(0.242_641, 0.024_125, 250.573), fg_dark, oklch(0.758_933, 0.105_833, 241.548)),
        ("ember", false) => (oklch(0.976_527, 0.002_685, 60.725), fg_light, oklch(0.552_831, 0.129_438, 44.656)),
        ("ember", true) => (oklch(0.245_899, 0.019_144, 42.044), fg_dark, oklch(0.762_174, 0.124_117, 52.082)),
        ("iris", false) => (oklch(0.976_531, 0.003_855, 303.226), fg_light, oklch(0.525_348, 0.153_73, 294.176)),
        ("iris", true) => (oklch(0.225_975, 0.031_062, 293.741), fg_dark, oklch(0.671_712, 0.169_136, 293.929)),
        ("sakura", false) => (hex(0xfff1f6), hex(0x4a2338), hex(0xff5fa2)),
        ("sakura", true) => (hex(0x1c1018), hex(0xffe8f2), hex(0xff7eb6)),
        ("neon", false) => (hex(0xf2fbff), hex(0x0e1b2c), hex(0x00b3ff)),
        ("neon", true) => (hex(0x05060d), hex(0xe9fbff), hex(0x00f0ff)),
        (_, false) => (hex(0xffffff), hex(0x262626), hex(0x4f46e5)),
        (_, true) => (hex(0x000000), hex(0xf5f5f5), hex(0x818cf8)),
    }
}
