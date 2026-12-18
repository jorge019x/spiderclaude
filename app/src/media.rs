//! Loads pictures and animated GIFs into textures, with an optional blurred copy for glass.

use egui::{ColorImage, Context, TextureHandle, TextureOptions, Vec2};
use image::{AnimationDecoder, RgbaImage};
use std::collections::HashMap;
use std::rc::Rc;

pub struct Media {
    pub frames: Vec<(TextureHandle, f64)>,
    pub blurred: Vec<TextureHandle>,
    pub total: f64,
    pub size: Vec2,
}

impl Media {
    fn index_at(&self, t: f64) -> usize {
        if self.frames.len() <= 1 || self.total <= 0.0 {
            return 0;
        }
        let mut r = t % self.total;
        for (i, (_, d)) in self.frames.iter().enumerate() {
            if r < *d {
                return i;
            }
            r -= d;
        }
        self.frames.len() - 1
    }
    pub fn frame(&self, t: f64) -> &TextureHandle {
        &self.frames[self.index_at(t)].0
    }
    pub fn blurred_frame(&self, t: f64) -> Option<&TextureHandle> {
        if self.blurred.is_empty() {
            return None;
        }
        let i = self.index_at(t).min(self.blurred.len() - 1);
        Some(&self.blurred[i])
    }
    pub fn animated(&self) -> bool {
        self.frames.len() > 1
    }
}

#[derive(Default)]
pub struct MediaCache {
    map: HashMap<(String, u32), Result<Rc<Media>, String>>,
}

fn to_color_image(img: &RgbaImage) -> ColorImage {
    ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], img.as_raw())
}

fn shrink(img: RgbaImage, max_side: u32) -> RgbaImage {
    let (w, h) = img.dimensions();
    let m = w.max(h);
    if m <= max_side {
        return img;
    }
    let s = max_side as f32 / m as f32;
    image::imageops::resize(&img, ((w as f32 * s) as u32).max(1), ((h as f32 * s) as u32).max(1), image::imageops::FilterType::Triangle)
}

fn blur_of(img: &RgbaImage, blur: u32) -> RgbaImage {
    let (w, h) = img.dimensions();
    let target = 320u32;
    let small = if w > target {
        image::imageops::resize(img, target, ((h as f32 * target as f32 / w as f32) as u32).max(1), image::imageops::FilterType::Triangle)
    } else {
        img.clone()
    };
    let sigma = (blur as f32 * 0.18).max(0.6);
    image::imageops::fast_blur(&small, sigma)
}

fn decode(path: &str, max_side: u32) -> Result<Vec<(RgbaImage, f64)>, String> {
    let lower = path.to_lowercase();
    if lower.ends_with(".gif") {
        let file = std::fs::File::open(path).map_err(|e| format!("No se pudo abrir: {e}"))?;
        let dec = image::codecs::gif::GifDecoder::new(std::io::BufReader::new(file)).map_err(|e| format!("GIF no válido: {e}"))?;
        let mut out = Vec::new();
        for f in dec.into_frames().take(300) {
            let f = f.map_err(|e| format!("GIF no válido: {e}"))?;
            let (n, d) = f.delay().numer_denom_ms();
            let mut secs = if d == 0 { 0.1 } else { n as f64 / d as f64 / 1000.0 };
            if secs < 0.02 {
                secs = 0.1;
            }
            out.push((shrink(f.into_buffer(), max_side), secs));
        }
        if out.is_empty() {
            return Err("El GIF no tiene cuadros".into());
        }
        Ok(out)
    } else {
        let img = image::open(path).map_err(|e| format!("No se pudo abrir la imagen: {e}"))?;
        Ok(vec![(shrink(img.to_rgba8(), max_side), 0.0)])
    }
}

impl MediaCache {
    /// `blur` = 0 means no blurred copy.
    pub fn get(&mut self, ctx: &Context, path: &str, max_side: u32, blur: u32) -> Option<Rc<Media>> {
        if path.trim().is_empty() {
            return None;
        }
        let key = (format!("{path}|{max_side}"), blur);
        if !self.map.contains_key(&key) {
            let res = decode(path, max_side).map(|frames| {
                let size = Vec2::new(frames[0].0.width() as f32, frames[0].0.height() as f32);
                let total = frames.iter().map(|f| f.1).sum();
                let mut blurred = Vec::new();
                if blur > 0 {
                    let step = if frames.len() > 60 { 2 } else { 1 };
                    for (i, (img, _)) in frames.iter().enumerate() {
                        let src = if i % step == 0 { img } else { &frames[i - 1].0 };
                        blurred.push(ctx.load_texture(format!("{path}#b{i}"), to_color_image(&blur_of(src, blur)), TextureOptions::LINEAR));
                    }
                }
                let frames = frames
                    .into_iter()
                    .enumerate()
                    .map(|(i, (img, d))| (ctx.load_texture(format!("{path}#{i}"), to_color_image(&img), TextureOptions::LINEAR), d))
                    .collect();
                Rc::new(Media { frames, blurred, total, size })
            });
            self.map.insert(key.clone(), res);
        }
        self.map.get(&key).and_then(|r| r.as_ref().ok().cloned())
    }

    pub fn error(&self, path: &str) -> Option<String> {
        self.map.iter().find(|(k, _)| k.0.starts_with(&format!("{path}|"))).and_then(|(_, v)| v.as_ref().err().cloned())
    }

    pub fn forget(&mut self, path: &str) {
        self.map.retain(|k, _| !k.0.starts_with(&format!("{path}|")));
    }
}

pub fn pick_image() -> Option<String> {
    rfd::FileDialog::new()
        .add_filter("Imágenes y GIFs", &["png", "jpg", "jpeg", "gif", "webp", "bmp"])
        .pick_file()
        .map(|p| p.display().to_string())
}
