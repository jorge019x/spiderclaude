//! "Liquid glass" painting: frosted backdrop, tint, shadow, specular rim and sheen.

use crate::config::{Config, Glass};
use crate::theme::with_alpha;
use egui::epaint::{RectShape, Shadow};
use egui::{Color32, CornerRadius, Mesh, Painter, Pos2, Rect, Stroke, StrokeKind, TextureId, Vec2};

/// What lies behind the glass: a blurred copy of the wallpaper mapped onto the screen.
#[derive(Clone, Copy)]
pub struct Backdrop {
    pub screen: Rect,
    pub blurred: Option<TextureId>,
    pub uv: Rect,
    /// The wallpaper's dimming, repeated over the frosted copy.
    pub dim: Color32,
}

impl Backdrop {
    fn uv_for(&self, r: Rect) -> Rect {
        let s = self.screen;
        let fx = |x: f32| self.uv.min.x + (x - s.min.x) / s.width().max(1.0) * self.uv.width();
        let fy = |y: f32| self.uv.min.y + (y - s.min.y) / s.height().max(1.0) * self.uv.height();
        Rect::from_min_max(Pos2::new(fx(r.min.x), fy(r.min.y)), Pos2::new(fx(r.max.x), fy(r.max.y)))
    }
}

pub fn cr(r: f32) -> CornerRadius {
    CornerRadius::same(r.clamp(0.0, 255.0) as u8)
}

/// Paints one glass panel.
pub fn panel(p: &Painter, rect: Rect, radius: f32, tint: [u8; 4], g: &Glass, bd: &Backdrop, dark: bool) {
    let radius = radius.min(rect.width() / 2.0).min(rect.height() / 2.0).max(0.0);
    if !g.enabled {
        p.rect_filled(rect, cr(radius), with_alpha(tint, 1.0));
        return;
    }
    // soft shadow
    if g.shadow > 0.0 {
        let sh = Shadow { offset: [0, 6], blur: (28.0 * g.shadow) as u8, spread: 0, color: Color32::from_black_alpha((90.0 * g.shadow) as u8) };
        p.add(sh.as_shape(rect, cr(radius)));
    }
    // frosted backdrop
    if let Some(tex) = bd.blurred {
        p.add(RectShape::filled(rect, cr(radius), Color32::WHITE).with_texture(tex, bd.uv_for(rect)));
        p.rect_filled(rect, cr(radius), bd.dim);
    }
    // tint
    p.rect_filled(rect, cr(radius), with_alpha(tint, g.opacity));
    // top sheen in soft bands
    if g.shine > 0.0 {
        let bands = 10;
        let sheen_h = rect.height().min(140.0) * 0.55;
        for i in 0..bands {
            let t = i as f32 / bands as f32;
            let clip = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, rect.min.y + sheen_h * (1.0 - t)));
            let a = g.shine * 0.035 * (if dark { 1.0 } else { 1.6 });
            p.with_clip_rect(clip.intersect(p.clip_rect())).rect_filled(rect, cr(radius), Color32::from_white_alpha((a * 255.0) as u8));
        }
    }
    // rim: faint all round, bright on the top edge, darker on the bottom
    if g.border > 0.0 {
        let w = g.border;
        p.rect_stroke(rect, cr(radius), Stroke::new(w, Color32::from_white_alpha(if dark { 28 } else { 90 })), StrokeKind::Inside);
        let top = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, rect.min.y + (radius * 1.4).max(10.0)));
        p.with_clip_rect(top.intersect(p.clip_rect())).rect_stroke(
            rect,
            cr(radius),
            Stroke::new(w * 1.2, Color32::from_white_alpha((g.shine * 150.0) as u8)),
            StrokeKind::Inside,
        );
        let bottom = Rect::from_min_max(Pos2::new(rect.min.x, rect.max.y - (radius * 1.2).max(8.0)), rect.max);
        p.with_clip_rect(bottom.intersect(p.clip_rect())).rect_stroke(
            rect,
            cr(radius),
            Stroke::new(w, Color32::from_black_alpha(if dark { 70 } else { 25 })),
            StrokeKind::Inside,
        );
    }
}

/// Glass panel with the config's own values.
pub fn cfg_panel(p: &Painter, rect: Rect, tint: [u8; 4], cfg: &Config, bd: &Backdrop) {
    panel(p, rect, cfg.glass.radius, tint, &cfg.glass, bd, cfg.dark);
}

/// A soft round light (radial gradient), used for the animated wallpaper.
pub fn blob(p: &Painter, center: Pos2, radius: f32, color: Color32) {
    let mut m = Mesh::default();
    let n = 48;
    m.colored_vertex(center, color);
    let rings = [(0.5f32, 0.75f32), (1.0, 0.0)];
    let mut prev_start = 0u32;
    for (ri, (rr, alpha)) in rings.iter().enumerate() {
        let start = m.vertices.len() as u32;
        let c = color.gamma_multiply(*alpha);
        for i in 0..n {
            let a = i as f32 / n as f32 * std::f32::consts::TAU;
            m.colored_vertex(center + Vec2::angled(a) * radius * *rr, c);
        }
        for i in 0..n as u32 {
            let j = (i + 1) % n as u32;
            if ri == 0 {
                m.add_triangle(0, start + i, start + j);
            } else {
                m.add_triangle(prev_start + i, start + i, start + j);
                m.add_triangle(prev_start + i, start + j, prev_start + j);
            }
        }
        prev_start = start;
    }
    p.add(m);
}

/// Draws a texture centred at `center`, rotated and optionally mirrored.
pub fn image(p: &Painter, tex: TextureId, center: Pos2, size: Vec2, angle: f32, flip: bool, tint: Color32) {
    let rect = Rect::from_center_size(center, size);
    let uv = if flip { Rect::from_min_max(Pos2::new(1.0, 0.0), Pos2::new(0.0, 1.0)) } else { Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)) };
    let mut m = Mesh::with_texture(tex);
    m.add_rect_with_uv(rect, uv, tint);
    if angle != 0.0 {
        m.rotate(egui::emath::Rot2::from_angle(angle), center);
    }
    p.add(m);
}

/// Asks Windows to draw its own backdrop material (Mica, Acrylic, Tabbed) behind the window.
/// Same call the original makes: DwmSetWindowAttribute(hwnd, 38, &kind, 4); also sets the
/// dark-mode attribute (20) so the material matches the theme.
#[cfg(windows)]
pub fn set_system_backdrop(frame: &eframe::Frame, kind: u32, dark: bool) -> bool {
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};
    #[link(name = "dwmapi")]
    extern "system" {
        fn DwmSetWindowAttribute(hwnd: isize, attr: u32, val: *const core::ffi::c_void, size: u32) -> i32;
    }
    let Ok(h) = frame.window_handle() else { return false };
    let RawWindowHandle::Win32(w) = h.as_raw() else { return false };
    let hwnd = w.hwnd.get();
    let dark_v: u32 = dark as u32;
    let kind_v: u32 = if kind == 0 { 1 } else { kind };
    unsafe {
        DwmSetWindowAttribute(hwnd, 20, &dark_v as *const u32 as _, 4);
        DwmSetWindowAttribute(hwnd, 38, &kind_v as *const u32 as _, 4) >= 0
    }
}

#[cfg(not(windows))]
pub fn set_system_backdrop(_frame: &eframe::Frame, _kind: u32, _dark: bool) -> bool {
    false
}

/// UV rect that makes an image cover the whole screen while keeping its shape.
pub fn cover_uv(img: Vec2, screen: Vec2) -> Rect {
    let ia = img.x / img.y.max(1.0);
    let sa = screen.x / screen.y.max(1.0);
    if ia > sa {
        let w = sa / ia;
        Rect::from_min_max(Pos2::new((1.0 - w) / 2.0, 0.0), Pos2::new((1.0 + w) / 2.0, 1.0))
    } else {
        let h = ia / sa;
        Rect::from_min_max(Pos2::new(0.0, (1.0 - h) / 2.0), Pos2::new(1.0, (1.0 + h) / 2.0))
    }
}

