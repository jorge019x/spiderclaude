//! The main window: sidebar, top bar, chat, composer, terminal, side panel and stickers.

use crate::agent::{self, Event, Slot};
use crate::config::*;
use crate::glass::{self, cr, Backdrop};
use crate::media::MediaCache;
use crate::theme::{c32, mix, with_alpha};
use egui::{
    Align, Align2, Color32, Context, FontFamily, FontId, Id, Key, Layout, Modifiers, Order, Pos2, Rect, RichText, Sense, Stroke,
    TextStyle, UiBuilder, Vec2,
};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{channel, Receiver, Sender};
use std::sync::Arc;

pub struct GlassApp {
    pub cfg: Config,
    pub data: Data,
    pub media: MediaCache,
    pub current: Option<u64>,
    pub project: Option<String>,
    pub draft: String,
    pub search: String,
    tx: Sender<Event>,
    rx: Receiver<Event>,
    running: HashMap<u64, Slot>,
    pub term_out: String,
    pub term_input: String,
    term_slot: Slot,
    term_running: bool,
    pub show_settings: bool,
    pub show_customize: bool,
    pub cust_tab: usize,
    pub edit_mode: bool,
    pub editing_button: Option<String>,
    renaming: Option<(u64, String)>,
    pub toast: Option<(String, f64)>,
    screenshot: Option<PathBuf>,
    frame: u64,
    shot_sent: bool,
    last_cfg: String,
    last_data: String,
    last_check: f64,
    pub applied_blur: f32,
    backdrop: Backdrop,
    files_cache: (String, Vec<(String, bool)>, f64),
    pub time: f64,
    applied_backdrop: Option<(u32, bool)>,
    /// Messages waiting while the agent is busy, per thread (the original's "Poner mensaje en cola").
    queue: HashMap<u64, Vec<String>>,
    pending: Vec<(u64, String)>,
    msg_heights: HashMap<(u64, usize), f32>,
    /// project, branch, status, diff, last refresh, loading
    git: (String, String, String, String, f64, bool),
    pub local_status: String,
    pub local_loading: bool,
}

pub fn setup_fonts(ctx: &Context) {
    let mut fonts = egui::FontDefinitions::default();
    let load = |p: &str| std::fs::read(p).ok().map(|b| Arc::new(egui::FontData::from_owned(b)));
    if let Some(f) = load("C:/Windows/Fonts/segoeui.ttf") {
        fonts.font_data.insert("segoe".into(), f);
        fonts.families.get_mut(&FontFamily::Proportional).unwrap().insert(0, "segoe".into());
    }
    let mut semi = fonts.families[&FontFamily::Proportional].clone();
    if let Some(f) = load("C:/Windows/Fonts/seguisb.ttf") {
        fonts.font_data.insert("segoe-semi".into(), f);
        semi.insert(0, "segoe-semi".into());
    }
    if let Some(f) = load("C:/Windows/Fonts/seguisym.ttf") {
        fonts.font_data.insert("segoe-sym".into(), f);
        fonts.families.get_mut(&FontFamily::Proportional).unwrap().push("segoe-sym".into());
        fonts.families.get_mut(&FontFamily::Monospace).unwrap().push("segoe-sym".into());
        semi.push("segoe-sym".into());
    }
    if let Some(f) = load("C:/Windows/Fonts/consola.ttf") {
        fonts.font_data.insert("consolas".into(), f);
        fonts.families.get_mut(&FontFamily::Monospace).unwrap().insert(0, "consolas".into());
    }
    fonts.families.insert(FontFamily::Name("semi".into()), semi);
    ctx.set_fonts(fonts);
}

pub fn semi(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("semi".into()))
}

impl GlassApp {
    pub fn new(cc: &eframe::CreationContext<'_>, screenshot: Option<PathBuf>) -> Self {
        setup_fonts(&cc.egui_ctx);
        let mut cfg = Config::load();
        let data = Data::load();
        if cfg.agent.command.is_none() {
            cfg.agent.command = Some(agent::detect_agent());
        }
        let (tx, rx) = channel();
        let applied_blur = cfg.glass.blur;
        let last_cfg = serde_json::to_string(&cfg).unwrap_or_default();
        let last_data = serde_json::to_string(&data).unwrap_or_default();
        GlassApp {
            cfg,
            data,
            media: MediaCache::default(),
            current: None,
            project: None,
            draft: String::new(),
            search: String::new(),
            tx,
            rx,
            running: HashMap::new(),
            term_out: String::new(),
            term_input: String::new(),
            term_slot: Arc::default(),
            term_running: false,
            show_settings: false,
            show_customize: false,
            cust_tab: 0,
            edit_mode: false,
            editing_button: None,
            renaming: None,
            toast: None,
            screenshot,
            frame: 0,
            shot_sent: false,
            last_cfg,
            last_data,
            last_check: 0.0,
            applied_blur,
            backdrop: Backdrop { screen: Rect::NOTHING, blurred: None, uv: Rect::NOTHING, dim: Color32::TRANSPARENT },
            files_cache: (String::new(), Vec::new(), -10.0),
            time: 0.0,
            applied_backdrop: None,
            queue: HashMap::new(),
            pending: Vec::new(),
            msg_heights: HashMap::new(),
            git: (String::new(), String::new(), String::new(), String::new(), -100.0, false),
            local_status: String::new(),
            local_loading: false,
        }
    }

    pub fn refresh_local_models(&mut self, ctx: &Context) {
        if self.local_loading {
            return;
        }
        self.local_loading = true;
        self.local_status = "Buscando modelos…".into();
        agent::list_local_models(self.cfg.agent.local_kind, self.cfg.agent.local_url.clone(), self.tx.clone(), ctx.clone());
    }

    fn refresh_git(&mut self, ctx: &Context, force: bool) {
        let Some(p) = self.current_project() else {
            self.git.0.clear();
            self.git.1.clear();
            return;
        };
        if self.git.5 || (!force && self.git.0 == p && self.time - self.git.4 < 6.0) {
            return;
        }
        self.git.5 = true;
        self.git.4 = self.time;
        agent::git_info(p, self.tx.clone(), ctx.clone());
    }

    pub fn notify(&mut self, s: impl Into<String>) {
        self.toast = Some((s.into(), self.time + 3.0));
    }

    fn thread(&self, id: u64) -> Option<&Thread> {
        self.data.threads.iter().find(|t| t.id == id)
    }
    fn thread_mut(&mut self, id: u64) -> Option<&mut Thread> {
        self.data.threads.iter_mut().find(|t| t.id == id)
    }

    // ---------------- events / persistence ----------------

    fn pump_events(&mut self) {
        while let Ok(ev) = self.rx.try_recv() {
            match ev {
                Event::AgentText(tid, s) => {
                    if let Some(m) = self.thread_mut(tid).and_then(|t| t.messages.last_mut()) {
                        m.text.push_str(&s);
                    }
                }
                Event::AgentDone(tid, err) => {
                    self.running.remove(&tid);
                    if let Some(m) = self.thread_mut(tid).and_then(|t| t.messages.last_mut()) {
                        if m.text.ends_with('\n') {
                            m.text.pop();
                        }
                        if let Some(e) = err {
                            if m.text.trim().is_empty() {
                                m.text = e;
                            } else {
                                m.text.push_str(&format!("\n\n⚠ {e}"));
                            }
                            m.error = true;
                        }
                    }
                    if let Some(q) = self.queue.get_mut(&tid) {
                        if !q.is_empty() {
                            let next = q.remove(0);
                            self.pending.push((tid, next));
                        }
                    }
                }
                Event::LocalModels(res) => {
                    self.local_loading = false;
                    match res {
                        Ok(list) => {
                            self.local_status = if list.is_empty() { "El servidor no tiene modelos descargados.".into() } else { format!("{} modelos encontrados", list.len()) };
                            if self.cfg.agent.local_model.is_empty() || !list.contains(&self.cfg.agent.local_model) {
                                if let Some(f) = list.first() {
                                    self.cfg.agent.local_model = f.clone();
                                }
                            }
                            self.cfg.agent.local_models = list;
                        }
                        Err(e) => self.local_status = e,
                    }
                }
                Event::Git { project, branch, status, diff } => {
                    self.git = (project, branch, status, diff, self.time, false);
                }
                Event::TermText(s) => {
                    self.term_out.push_str(&s);
                    if self.term_out.len() > 200_000 {
                        let cut = self.term_out.len() - 150_000;
                        let cut = (cut..self.term_out.len()).find(|i| self.term_out.is_char_boundary(*i)).unwrap_or(0);
                        self.term_out.drain(..cut);
                    }
                }
                Event::TermDone(code) => {
                    self.term_running = false;
                    if let Some(c) = code {
                        if c != 0 {
                            self.term_out.push_str(&format!("[código de salida {c}]\n"));
                        }
                    }
                }
            }
        }
    }

    fn autosave(&mut self) {
        if self.screenshot.is_some() || self.time - self.last_check < 1.5 {
            return;
        }
        self.last_check = self.time;
        if let Ok(s) = serde_json::to_string_pretty(&self.cfg) {
            if s != self.last_cfg {
                let _ = std::fs::write(Config::path(), &s);
                self.last_cfg = s;
            }
        }
        if let Ok(s) = serde_json::to_string(&self.data) {
            if s != self.last_data {
                let _ = std::fs::write(Data::path(), &s);
                self.last_data = s;
            }
        }
    }

    // ---------------- style ----------------

    fn apply_style(&self, ctx: &Context) {
        let p = &self.cfg.palette;
        let mut v = if self.cfg.dark { egui::Visuals::dark() } else { egui::Visuals::light() };
        v.override_text_color = Some(c32(p.text));
        v.panel_fill = Color32::TRANSPARENT;
        v.window_fill = with_alpha(mix(p.background, p.glass_tint, 0.6), 0.97);
        v.window_stroke = Stroke::new(1.0_f32, Color32::from_white_alpha(if self.cfg.dark { 30 } else { 120 }));
        v.window_corner_radius = cr(self.cfg.glass.radius);
        v.menu_corner_radius = cr(self.cfg.glass.radius * 0.6);
        v.selection.bg_fill = with_alpha(p.accent, 0.45);
        v.selection.stroke = Stroke::new(1.0_f32, c32(p.text));
        v.hyperlink_color = c32(p.accent);
        v.extreme_bg_color = with_alpha(mix(p.background, p.button_bg, 0.5), 0.9);
        v.faint_bg_color = with_alpha(p.button_bg, 0.5);
        v.widgets.inactive.weak_bg_fill = with_alpha(p.button_bg, 0.9);
        v.widgets.inactive.bg_fill = with_alpha(p.button_bg, 0.9);
        v.widgets.hovered.weak_bg_fill = with_alpha(mix(p.button_bg, p.accent, 0.25), 1.0);
        v.widgets.active.weak_bg_fill = with_alpha(p.accent, 0.8);
        for w in [&mut v.widgets.inactive, &mut v.widgets.hovered, &mut v.widgets.active, &mut v.widgets.open] {
            w.corner_radius = cr(8.0);
        }
        v.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, c32(p.text));
        ctx.set_visuals(v);
        let fs = self.cfg.font_size;
        ctx.style_mut(|s| {
            s.text_styles.insert(TextStyle::Body, FontId::proportional(fs));
            s.text_styles.insert(TextStyle::Button, FontId::proportional(fs));
            s.text_styles.insert(TextStyle::Small, FontId::proportional(fs * 0.82));
            s.text_styles.insert(TextStyle::Heading, semi(fs * 1.45));
            s.text_styles.insert(TextStyle::Monospace, FontId::monospace(fs * 0.92));
            s.spacing.item_spacing = Vec2::new(6.0, 6.0);
        });
        if (ctx.zoom_factor() - self.cfg.sections.ui_scale).abs() > 0.001 {
            ctx.set_zoom_factor(self.cfg.sections.ui_scale.clamp(0.6, 2.0));
        }
    }

    // ---------------- background & stickers ----------------

    fn paint_background(&mut self, ctx: &Context) {
        let screen = ctx.screen_rect();
        let p = ctx.layer_painter(egui::LayerId::background());
        let pal = self.cfg.palette.clone();
        if self.cfg.wallpaper.system_backdrop == 0 {
            p.rect_filled(screen, 0.0, c32(pal.background));
        } else {
            p.rect_filled(screen, 0.0, with_alpha(pal.background, self.cfg.wallpaper.dim));
        }
        let wp = self.cfg.wallpaper.clone();
        let dim_col = if self.cfg.dark { Color32::from_black_alpha((wp.dim * 255.0) as u8) } else { Color32::from_white_alpha((wp.dim * 255.0) as u8) };
        self.backdrop = Backdrop { screen, blurred: None, uv: Rect::NOTHING, dim: dim_col };
        match wp.kind {
            WallKind::Solid => {}
            WallKind::Blobs => {
                let t = self.time as f32 * wp.blob_speed;
                let big = screen.width().max(screen.height()) * 0.42 * wp.blob_size;
                let a = wp.blob_strength;
                let c = screen.center();
                let (w, h) = (screen.width(), screen.height());
                let spots = [
                    (c + Vec2::new((t * 0.31).sin() * w * 0.32, (t * 0.23).cos() * h * 0.30 - h * 0.12), pal.blob_a, 1.0),
                    (c + Vec2::new((t * 0.19 + 2.0).cos() * w * 0.36, (t * 0.27 + 1.0).sin() * h * 0.34 + h * 0.18), pal.blob_b, 0.9),
                    (c + Vec2::new((t * 0.24 + 4.0).sin() * w * 0.40, (t * 0.17 + 3.0).cos() * h * 0.28), pal.blob_c, 0.75),
                ];
                for (pos, col, s) in spots {
                    glass::blob(&p, pos, big * s, with_alpha(col, a));
                }
            }
            WallKind::Image => {
                let blur = (self.applied_blur.round() as u32).max(1);
                let blur = if self.cfg.glass.enabled { blur } else { 0 };
                if let Some(m) = self.media.get(ctx, &wp.path, 2048, blur) {
                    let uv = glass::cover_uv(m.size, screen.size());
                    p.add(egui::epaint::RectShape::filled(screen, 0.0, Color32::WHITE).with_texture(m.frame(self.time).id(), uv));
                    p.rect_filled(screen, 0.0, dim_col);
                    self.backdrop.blurred = m.blurred_frame(self.time).map(|t| t.id());
                    self.backdrop.uv = uv;
                }
            }
        }
        // stickers that sit behind the panels
        if !self.edit_mode {
            self.paint_stickers(ctx, &p, false);
        }
    }

    fn sticker_transform(&self, s: &Sticker) -> (Vec2, f32, f32) {
        let t = self.time as f32 * s.speed;
        let a = s.amount;
        let mut off = Vec2::ZERO;
        let mut ang = s.rotation.to_radians();
        let mut scale = 1.0;
        match s.anim {
            Anim::None => {}
            Anim::Bob => off.y = (t * 2.0).sin() * 8.0 * a,
            Anim::Float => off = Vec2::new((t * 0.7).sin() * 14.0 * a, (t * 0.9).cos() * 10.0 * a),
            Anim::Bounce => off.y = -(t * 3.0).sin().abs() * 22.0 * a,
            Anim::Spin => ang += t * 1.5,
            Anim::Wiggle => ang += (t * 3.0).sin() * 0.15 * a,
            Anim::Pulse => scale = 1.0 + (t * 3.0).sin() * 0.06 * a,
        }
        (off, ang, scale)
    }

    fn sticker_size(&mut self, ctx: &Context, s: &Sticker) -> Option<(std::rc::Rc<crate::media::Media>, Vec2)> {
        let m = self.media.get(ctx, &s.path, 768, 0)?;
        let aspect = m.size.y / m.size.x.max(1.0);
        Some((m, Vec2::new(s.size, s.size * aspect)))
    }

    fn paint_stickers(&mut self, ctx: &Context, p: &egui::Painter, front: bool) {
        let screen = ctx.screen_rect();
        let list: Vec<Sticker> = self.cfg.stickers.iter().filter(|s| s.visible && s.front == front).cloned().collect();
        for s in list {
            let Some((m, size)) = self.sticker_size(ctx, &s) else { continue };
            let (off, ang, scale) = self.sticker_transform(&s);
            let center = screen.min + Vec2::new(s.pos[0] * screen.width(), s.pos[1] * screen.height()) + off;
            glass::image(p, m.frame(self.time).id(), center, size * scale, ang, s.flip, Color32::from_white_alpha((s.opacity * 255.0) as u8));
        }
    }

    /// In edit mode every sticker becomes a draggable box.
    fn edit_stickers(&mut self, ctx: &Context) {
        let screen = ctx.screen_rect();
        let accent = c32(self.cfg.palette.accent);
        let n = self.cfg.stickers.len();
        for i in 0..n {
            let s = self.cfg.stickers[i].clone();
            if !s.visible {
                continue;
            }
            let Some((m, size)) = self.sticker_size(ctx, &s) else { continue };
            let center = screen.min + Vec2::new(s.pos[0] * screen.width(), s.pos[1] * screen.height());
            let area = egui::Area::new(Id::new(("sticker", s.id)))
                .order(Order::Foreground)
                .current_pos(center - size / 2.0)
                .movable(true)
                .show(ctx, |ui| {
                    let (rect, resp) = ui.allocate_exact_size(size, Sense::click());
                    let tint = Color32::from_white_alpha((s.opacity.max(0.4) * 255.0) as u8);
                    glass::image(ui.painter(), m.frame(self.time).id(), rect.center(), size, s.rotation.to_radians(), s.flip, tint);
                    ui.painter().rect_stroke(rect, cr(6.0), Stroke::new(2.0_f32, accent), egui::StrokeKind::Outside);
                    ui.painter().text(rect.left_top() + Vec2::new(4.0, -18.0), Align2::LEFT_TOP, &s.name, FontId::proportional(12.0), accent);
                    let scroll = if resp.hovered() { ui.input(|i| i.smooth_scroll_delta.y) } else { 0.0 };
                    (resp, scroll)
                });
            let r = area.response.rect;
            let st = &mut self.cfg.stickers[i];
            st.pos = [(r.center().x - screen.min.x) / screen.width().max(1.0), (r.center().y - screen.min.y) / screen.height().max(1.0)];
            let (resp, scroll) = area.inner;
            if scroll != 0.0 {
                st.size = (st.size * (1.0 + scroll * 0.002)).clamp(24.0, 1600.0);
            }
            if resp.double_clicked() {
                self.show_customize = true;
                self.cust_tab = 3;
            }
        }
    }

    // ---------------- custom buttons ----------------

    /// Draws a customisable button. Returns true when it should act.
    pub fn cbtn(&mut self, ui: &mut egui::Ui, id: &str, bg: Option<Color32>, icon: Option<&str>, label: Option<String>) -> Option<egui::Response> {
        let b = self.cfg.button(id);
        if !b.visible && !self.edit_mode {
            return None;
        }
        let pal = &self.cfg.palette;
        let fg = b.fg.map(c32).unwrap_or(c32(pal.button_text));
        let size = b.size;
        let label = label.unwrap_or(b.label.clone());
        let icon_txt = icon.map(|s| s.to_string()).unwrap_or(b.icon.clone());
        let font = FontId::proportional((size * 0.5).clamp(10.0, 40.0));
        let label_font = FontId::proportional(self.cfg.font_size.min(size * 0.55).max(11.0));
        let label_g = (!label.is_empty()).then(|| ui.painter().layout_no_wrap(label.clone(), label_font, fg));
        let has_icon = !icon_txt.is_empty() || !b.image.is_empty();
        let icon_w = if has_icon { size } else { 8.0 };
        let w = icon_w + label_g.as_ref().map(|g| g.size().x + 10.0).unwrap_or(0.0);
        let w = w.max(size);
        let (rect, resp) = ui.allocate_exact_size(Vec2::new(w, size), Sense::click());
        let resp = resp.on_hover_text(BUTTONS.iter().find(|x| x.0 == id).map(|x| x.1).unwrap_or(id));
        let radius = match b.shape {
            Shape::Round | Shape::Pill => size / 2.0,
            Shape::Square => (size * 0.28).min(self.cfg.glass.radius),
        };
        let base = bg.or(b.bg.map(c32));
        let hovered = resp.hovered();
        let fill = match (base, b.shape) {
            (Some(c), _) => Some(if hovered { c.gamma_multiply(1.15) } else { c }),
            (None, Shape::Square) => hovered.then(|| with_alpha(pal.button_bg, 0.85)),
            (None, _) => Some(with_alpha(pal.button_bg, if hovered { 1.0 } else { 0.75 })),
        };
        if b.glass {
            let tint = b.bg.unwrap_or(pal.button_bg);
            glass::panel(ui.painter(), rect, radius, tint, &self.cfg.glass, &self.backdrop, self.cfg.dark);
        } else if let Some(f) = fill {
            ui.painter().rect_filled(rect, cr(radius), f);
        }
        let ic = Rect::from_min_size(rect.min, Vec2::splat(size)).shrink(size * 0.18);
        let ic = if label_g.is_none() { Rect::from_center_size(rect.center(), ic.size()) } else { ic };
        if !b.image.is_empty() {
            if let Some(m) = self.media.get(ui.ctx(), &b.image, 256, 0) {
                let aspect = m.size.x / m.size.y.max(1.0);
                let sz = if aspect > 1.0 { Vec2::new(ic.width(), ic.width() / aspect) } else { Vec2::new(ic.height() * aspect, ic.height()) };
                glass::image(ui.painter(), m.frame(self.time).id(), ic.center(), sz * 1.15, 0.0, false, Color32::WHITE);
            }
        } else if !icon_txt.is_empty() {
            ui.painter().text(ic.center(), Align2::CENTER_CENTER, &icon_txt, font, fg);
        }
        if let Some(g) = label_g {
            let x = if has_icon { rect.min.x + icon_w } else { rect.min.x + 6.0 };
            ui.painter().galley(Pos2::new(x, rect.center().y - g.size().y / 2.0), g, fg);
        }
        if self.edit_mode {
            ui.painter().rect_stroke(rect, cr(radius), Stroke::new(1.0_f32, with_alpha(self.cfg.palette.accent, 0.8)), egui::StrokeKind::Outside);
            if !b.visible {
                ui.painter().line_segment([rect.left_top(), rect.right_bottom()], Stroke::new(1.5_f32, Color32::RED));
            }
            if resp.clicked() {
                self.editing_button = Some(id.to_string());
            }
            return None;
        }
        Some(resp)
    }

    fn clicked(&mut self, ui: &mut egui::Ui, id: &str) -> bool {
        self.cbtn(ui, id, None, None, None).map(|r| r.clicked()).unwrap_or(false)
    }

    // ---------------- actions ----------------

    fn new_thread(&mut self) {
        self.current = None;
        self.draft.clear();
    }

    fn add_project(&mut self) {
        if let Some(p) = rfd::FileDialog::new().pick_folder() {
            let s = p.display().to_string();
            if !self.data.projects.contains(&s) {
                self.data.projects.push(s.clone());
            }
            self.project = Some(s);
            self.new_thread();
        }
    }

    fn send(&mut self, ctx: &Context) {
        let text = self.draft.trim().to_string();
        if text.is_empty() {
            return;
        }
        self.draft.clear();
        self.send_text(ctx, text, self.current);
    }

    fn send_text(&mut self, ctx: &Context, text: String, target: Option<u64>) {
        let tid = match target.filter(|id| self.thread(*id).is_some()) {
            Some(id) => id,
            None => {
                self.data.next_id += 1;
                let id = self.data.next_id;
                let title: String = text.lines().next().unwrap_or("").chars().take(48).collect();
                self.data.threads.insert(0, Thread { id, title, project: self.project.clone(), messages: vec![], pinned: false });
                self.current = Some(id);
                id
            }
        };
        let history: Vec<Message> = self.thread(tid).map(|t| t.messages.clone()).unwrap_or_default();
        let project = self.thread(tid).and_then(|t| t.project.clone());
        let a = self.cfg.agent.clone();
        let label = a.label();
        if let Some(t) = self.thread_mut(tid) {
            t.messages.push(Message { user: true, text: text.clone(), error: false, model: String::new() });
            t.messages.push(Message { user: false, text: String::new(), error: false, model: label });
        }
        let demo = |what: &str| {
            format!(
                "(Modo demostración) {what}\n\nAbre ⚙ Ajustes → Agente para conectar Claude Code, Codex o un modelo local (Ollama / LM Studio).\n\nTu mensaje: «{}»",
                text.chars().take(200).collect::<String>()
            )
        };
        let model = MODELS.get(a.model).map(|m| m.1).unwrap_or("claude-opus-5-5");
        let effort = ["low", "medium", "high"][a.effort.min(2)];
        let slot: Slot = Arc::default();
        // local models talk over HTTP with the whole conversation
        if a.provider == Provider::Local {
            if a.local_model.trim().is_empty() {
                if let Some(m) = self.thread_mut(tid).and_then(|t| t.messages.last_mut()) {
                    m.text = demo("No hay un modelo local elegido.");
                }
                return;
            }
            let mut msgs: Vec<(String, String)> = Vec::new();
            if !a.local_system.trim().is_empty() {
                msgs.push(("system".into(), a.local_system.clone()));
            }
            let keep: Vec<&Message> = history.iter().filter(|m| !m.text.trim().is_empty() && !m.error).collect();
            for m in keep.iter().skip(keep.len().saturating_sub(30)) {
                msgs.push((if m.user { "user" } else { "assistant" }.into(), m.text.clone()));
            }
            msgs.push(("user".into(), text.clone()));
            self.running.insert(tid, slot.clone());
            agent::run_local(a.local_kind, a.local_url.clone(), a.local_model.clone(), a.temperature, msgs, tid, self.tx.clone(), slot, ctx.clone());
            return;
        }
        let (cmd, access) = match a.provider {
            Provider::Claude => (a.command.clone().unwrap_or_default(), if a.full_access { "--permission-mode acceptEdits" } else { "" }),
            Provider::Codex => (a.codex_command.clone(), if a.full_access { "--full-auto" } else { "--sandbox read-only" }),
            _ => (a.custom_command.clone(), ""),
        };
        if cmd.trim().is_empty() {
            let why = match a.provider {
                Provider::Claude => "No encontré Claude Code en este equipo.",
                Provider::Codex => "No hay comando de Codex configurado.",
                _ => "No hay un comando personalizado configurado.",
            };
            if let Some(m) = self.thread_mut(tid).and_then(|t| t.messages.last_mut()) {
                m.text = demo(why);
            }
            return;
        }
        let cmdline = cmd.replace("{model}", model).replace("{effort}", effort).replace("{access}", access);
        let mut prompt = String::new();
        let prev: Vec<&Message> = history.iter().filter(|m| !m.text.trim().is_empty()).collect();
        if !prev.is_empty() {
            prompt.push_str("Conversación previa:\n");
            for m in prev.iter().rev().take(20).rev() {
                prompt.push_str(if m.user { "Usuario: " } else { "Agente: " });
                prompt.push_str(&m.text);
                prompt.push('\n');
            }
            prompt.push_str("\nNuevo mensaje:\n");
        }
        prompt.push_str(&text);
        self.running.insert(tid, slot.clone());
        agent::run_agent(cmdline, prompt, project.map(PathBuf::from), tid, self.tx.clone(), slot, ctx.clone());
    }

    fn run_term(&mut self, ctx: &Context) {
        let line = self.term_input.trim().to_string();
        if line.is_empty() || self.term_running {
            return;
        }
        self.term_input.clear();
        if line == "cls" || line == "clear" {
            self.term_out.clear();
            return;
        }
        self.term_out.push_str(&format!("› {line}\n"));
        self.term_running = true;
        let cwd = self.current_project().map(PathBuf::from);
        agent::run_terminal(line, cwd, self.tx.clone(), self.term_slot.clone(), ctx.clone());
    }

    fn current_project(&self) -> Option<String> {
        self.current.and_then(|id| self.thread(id)).and_then(|t| t.project.clone()).or(self.project.clone())
    }

    // ---------------- panels ----------------

    fn panel_frame(&self, inner: f32) -> egui::Frame {
        let gap = if self.cfg.sections.floating_panels { self.cfg.glass.gap } else { 0.0 };
        egui::Frame::NONE.inner_margin(egui::Margin::same((gap + inner) as i8))
    }

    fn panel_glass(&self, ui: &egui::Ui, inner: f32, tint: [u8; 4]) {
        let r = ui.max_rect().expand(inner);
        let radius = if self.cfg.sections.floating_panels { self.cfg.glass.radius } else { 0.0 };
        glass::panel(ui.painter(), r, radius, tint, &self.cfg.glass, &self.backdrop, self.cfg.dark);
    }

    fn sidebar(&mut self, ctx: &Context) {
        let screen_w = ctx.screen_rect().width();
        let max_w = (screen_w - 640.0).floor().max(208.0);
        let resp = egui::SidePanel::left("sidebar")
            .resizable(true)
            .show_separator_line(false)
            .default_width(self.cfg.sections.sidebar_width.clamp(208.0, max_w))
            .width_range(208.0..=max_w)
            .frame(self.panel_frame(10.0))
            .show(ctx, |ui| {
                self.panel_glass(ui, 10.0, self.cfg.palette.sidebar_tint);
                ui.horizontal(|ui| {
                    if self.clicked(ui, "toggle_sidebar") {
                        self.cfg.sections.sidebar = false;
                    }
                    ui.label(RichText::new(self.cfg.sections.app_name.clone()).font(semi(self.cfg.font_size + 1.0)));
                });
                ui.add_space(4.0);
                // banner picture
                let banner = self.cfg.sections.sidebar_banner.clone();
                if let Some(m) = self.media.get(ctx, &banner, 1024, 0) {
                    let w = ui.available_width();
                    let h = self.cfg.sections.banner_height;
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(w, h), Sense::hover());
                    let uv = glass::cover_uv(m.size, rect.size());
                    ui.painter().add(egui::epaint::RectShape::filled(rect, cr(self.cfg.glass.radius * 0.7), Color32::WHITE).with_texture(m.frame(self.time).id(), uv));
                    ui.add_space(4.0);
                }
                ui.horizontal(|ui| {
                    let muted = c32(self.cfg.palette.muted);
                    let b = self.cfg.button("search");
                    if b.visible {
                        ui.label(RichText::new(b.icon.clone()).color(muted));
                    }
                    let right_w = 64.0;
                    ui.add_sized(
                        [ui.available_width() - right_w, 24.0],
                        egui::TextEdit::singleline(&mut self.search).frame(false).hint_text(RichText::new(if b.label.is_empty() { "Buscar".to_string() } else { b.label.clone() }).color(muted)),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if self.clicked(ui, "new_thread") {
                            self.new_thread();
                        }
                        if self.clicked(ui, "add_project") {
                            self.add_project();
                        }
                    });
                });
                ui.add_space(6.0);
                ui.with_layout(Layout::bottom_up(Align::Min), |ui| {
                    ui.horizontal(|ui| {
                        if self.clicked(ui, "settings") {
                            self.show_settings = !self.show_settings;
                        }
                        if self.clicked(ui, "customize") {
                            self.show_customize = !self.show_customize;
                        }
                        if self.clicked(ui, "edit_mode") {
                            self.edit_mode = true;
                        }
                        if self.clicked(ui, "stats") {
                            let msgs: usize = self.data.threads.iter().map(|t| t.messages.len()).sum();
                            let s = format!("{} hilos · {} mensajes · {} proyectos", self.data.threads.len(), msgs, self.data.projects.len());
                            self.notify(s);
                        }
                    });
                    ui.add_space(4.0);
                    ui.with_layout(Layout::top_down(Align::Min), |ui| {
                        egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| self.thread_list(ui));
                    });
                });
            });
        if !self.edit_mode {
            self.cfg.sections.sidebar_width = resp.response.rect.width();
        }
    }

    fn thread_list(&mut self, ui: &mut egui::Ui) {
        let q = self.search.to_lowercase();
        let matches = |t: &Thread| q.is_empty() || t.title.to_lowercase().contains(&q) || t.messages.iter().any(|m| m.text.to_lowercase().contains(&q));
        let mut groups: Vec<(String, Option<String>, Vec<u64>)> = Vec::new();
        let pinned: Vec<u64> = self.data.threads.iter().filter(|t| t.pinned && matches(t)).map(|t| t.id).collect();
        if !pinned.is_empty() {
            groups.push(("📌 Fijados".into(), None, pinned));
        }
        for p in &self.data.projects {
            let ids = self.data.threads.iter().filter(|t| !t.pinned && t.project.as_deref() == Some(p) && matches(t)).map(|t| t.id).collect();
            let name = std::path::Path::new(p).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or(p.clone());
            groups.push((name, Some(p.clone()), ids));
        }
        let loose: Vec<u64> = self.data.threads.iter().filter(|t| !t.pinned && t.project.as_ref().map(|p| !self.data.projects.contains(p)).unwrap_or(true) && matches(t)).map(|t| t.id).collect();
        if !loose.is_empty() {
            groups.push(("Sin proyecto".into(), None, loose));
        }
        if self.data.threads.is_empty() && self.data.projects.is_empty() {
            ui.add_space(8.0);
            ui.vertical_centered(|ui| ui.label(RichText::new("Aún no hay hilos").size(self.cfg.font_size * 0.88).color(c32(self.cfg.palette.muted))));
            return;
        }
        let pal = self.cfg.palette.clone();
        let mut action: Option<(u8, u64)> = None;
        for (name, proj, ids) in groups {
            let (hr, hresp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 22.0), Sense::click());
            let selected_proj = proj.is_some() && self.project == proj;
            ui.painter().text(hr.left_center() + Vec2::new(4.0, 0.0), Align2::LEFT_CENTER, &name, semi(self.cfg.font_size * 0.86), if selected_proj { c32(pal.accent) } else { c32(pal.muted) });
            if let Some(p) = &proj {
                if hresp.clicked() {
                    self.project = Some(p.clone());
                    self.new_thread();
                }
                let p2 = p.clone();
                hresp.context_menu(|ui| {
                    if ui.button("Nuevo hilo aquí").clicked() {
                        self.project = Some(p2.clone());
                        self.new_thread();
                        ui.close();
                    }
                    if ui.button("Quitar proyecto de la lista").clicked() {
                        self.data.projects.retain(|x| x != &p2);
                        if self.project.as_ref() == Some(&p2) {
                            self.project = None;
                        }
                        ui.close();
                    }
                });
            }
            for id in ids {
                let Some(t) = self.thread(id).cloned() else { continue };
                let selected = self.current == Some(id);
                if let Some((rid, buf)) = &mut self.renaming {
                    if *rid == id {
                        let r = ui.text_edit_singleline(buf);
                        r.request_focus();
                        if r.lost_focus() || ui.input(|i| i.key_pressed(Key::Enter)) {
                            let (rid, buf) = self.renaming.take().unwrap();
                            if let Some(t) = self.thread_mut(rid) {
                                if !buf.trim().is_empty() {
                                    t.title = buf.trim().to_string();
                                }
                            }
                        }
                        continue;
                    }
                }
                let (r, resp) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 28.0), Sense::click());
                if selected {
                    ui.painter().rect_filled(r, cr(8.0), with_alpha(pal.accent, 0.28));
                } else if resp.hovered() {
                    ui.painter().rect_filled(r, cr(8.0), with_alpha(pal.button_bg, 0.8));
                }
                let running = self.running.contains_key(&id);
                let mut title = t.title.clone();
                if title.chars().count() > 34 {
                    title = title.chars().take(33).collect::<String>() + "…";
                }
                ui.painter().with_clip_rect(r.shrink(2.0)).text(r.left_center() + Vec2::new(14.0, 0.0), Align2::LEFT_CENTER, title, FontId::proportional(self.cfg.font_size * 0.95), c32(pal.text));
                if running {
                    let a = ((self.time * 4.0).sin() * 0.5 + 0.5) as f32;
                    ui.painter().circle_filled(r.left_center() + Vec2::new(6.0, 0.0), 3.0, with_alpha(pal.accent, 0.4 + a * 0.6));
                }
                if resp.clicked() {
                    action = Some((0, id));
                }
                resp.context_menu(|ui| {
                    if ui.button(if t.pinned { "Desfijar hilo" } else { "Fijar hilo" }).clicked() {
                        action = Some((1, id));
                        ui.close();
                    }
                    if ui.button("Renombrar").clicked() {
                        action = Some((2, id));
                        ui.close();
                    }
                    if ui.button("Eliminar").clicked() {
                        action = Some((3, id));
                        ui.close();
                    }
                });
            }
            ui.add_space(6.0);
        }
        if let Some((a, id)) = action {
            match a {
                0 => {
                    self.current = Some(id);
                    self.project = self.thread(id).and_then(|t| t.project.clone());
                }
                1 => {
                    if let Some(t) = self.thread_mut(id) {
                        t.pinned = !t.pinned;
                    }
                }
                2 => self.renaming = self.thread(id).map(|t| (id, t.title.clone())),
                _ => {
                    if let Some(s) = self.running.remove(&id) {
                        agent::stop(&s);
                    }
                    self.data.threads.retain(|t| t.id != id);
                    if self.current == Some(id) {
                        self.current = None;
                    }
                }
            }
        }
    }

    fn topbar(&mut self, ctx: &Context) {
        egui::TopBottomPanel::top("topbar").exact_height(44.0).show_separator_line(false).frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(12, 6))).show(ctx, |ui| {
            ui.horizontal_centered(|ui| {
                if !self.cfg.sections.sidebar && self.clicked(ui, "toggle_sidebar") {
                    self.cfg.sections.sidebar = true;
                }
                let muted = c32(self.cfg.palette.muted);
                let proj = self.current_project().map(|p| std::path::Path::new(&p).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or(p)).unwrap_or("Sin proyecto".into());
                ui.label(RichText::new(format!("⬚ {proj}")).color(muted));
                ui.label(RichText::new("/").color(muted));
                let title = self.current.and_then(|id| self.thread(id)).map(|t| t.title.clone()).unwrap_or("Nuevo hilo".into());
                ui.label(RichText::new(title).font(semi(self.cfg.font_size)));
                if !self.git.1.is_empty() {
                    let changed = self.git.2.lines().filter(|l| !l.trim().is_empty()).count();
                    let txt = if changed > 0 { format!("⎇ {}  · {changed} cambios", self.git.1) } else { format!("⎇ {}", self.git.1) };
                    let r = ui.add(egui::Label::new(RichText::new(txt).small().color(muted)).sense(Sense::click()));
                    if r.on_hover_text("Ver cambios del proyecto").clicked() {
                        self.cfg.sections.right_panel = true;
                        self.cfg.sections.right_tab = 2;
                    }
                }
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if self.clicked(ui, "changes") {
                        self.cfg.sections.right_panel = !(self.cfg.sections.right_panel && self.cfg.sections.right_tab == 2);
                        self.cfg.sections.right_tab = 2;
                    }
                    if self.clicked(ui, "files_panel") {
                        self.cfg.sections.right_panel = !(self.cfg.sections.right_panel && self.cfg.sections.right_tab == 0);
                        self.cfg.sections.right_tab = 0;
                    }
                    if self.clicked(ui, "terminal") {
                        self.cfg.sections.terminal = !self.cfg.sections.terminal;
                    }
                    if self.clicked(ui, "notes") {
                        self.cfg.sections.right_panel = !(self.cfg.sections.right_panel && self.cfg.sections.right_tab == 1);
                        self.cfg.sections.right_tab = 1;
                    }
                });
            });
        });
    }

    fn terminal(&mut self, ctx: &Context) {
        egui::TopBottomPanel::bottom("terminal").resizable(true).show_separator_line(false).default_height(220.0).height_range(120.0..=600.0).frame(self.panel_frame(10.0)).show(ctx, |ui| {
            self.panel_glass(ui, 10.0, self.cfg.palette.glass_tint);
            ui.set_min_height(ui.max_rect().height());
            ui.horizontal(|ui| {
                ui.label(RichText::new("Terminal").font(semi(self.cfg.font_size)));
                let cwd = self.current_project().unwrap_or_else(|| std::env::current_dir().map(|p| p.display().to_string()).unwrap_or_default());
                ui.label(RichText::new(cwd).small().color(c32(self.cfg.palette.muted)));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("✕").on_hover_text("Cerrar").clicked() {
                        self.cfg.sections.terminal = false;
                    }
                    if ui.small_button("Limpiar").clicked() {
                        self.term_out.clear();
                    }
                    if self.term_running && ui.small_button("■ Detener").clicked() {
                        agent::stop(&self.term_slot);
                    }
                });
            });
            ui.separator();
            let out_h = (ui.available_height() - 34.0).max(16.0);
            egui::ScrollArea::vertical().id_salt("term_out").auto_shrink([false, true]).max_height(out_h).min_scrolled_height(out_h).stick_to_bottom(true).show(ui, |ui| {
                ui.add(egui::Label::new(RichText::new(&self.term_out).monospace()).wrap());
            });
            ui.horizontal(|ui| {
                ui.label(RichText::new("›").monospace().color(c32(self.cfg.palette.accent)));
                let r = ui.add_sized([ui.available_width(), 22.0], egui::TextEdit::singleline(&mut self.term_input).font(TextStyle::Monospace).frame(false).hint_text("Escribe un comando y pulsa Enter"));
                if r.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    self.run_term(ctx);
                    r.request_focus();
                }
            });
        });
    }

    fn right_panel(&mut self, ctx: &Context) {
        egui::SidePanel::right("right").resizable(true).show_separator_line(false).default_width(300.0).width_range(200.0..=640.0).frame(self.panel_frame(10.0)).show(ctx, |ui| {
            self.panel_glass(ui, 10.0, self.cfg.palette.glass_tint);
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.cfg.sections.right_tab, 0, "Archivos");
                ui.selectable_value(&mut self.cfg.sections.right_tab, 2, "Cambios");
                ui.selectable_value(&mut self.cfg.sections.right_tab, 1, "Notas");
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    if ui.small_button("✕").clicked() {
                        self.cfg.sections.right_panel = false;
                    }
                });
            });
            ui.separator();
            if self.cfg.sections.right_tab == 1 {
                ui.add_sized(ui.available_size(), egui::TextEdit::multiline(&mut self.cfg.sections.notes).hint_text("Tus notas…").frame(false));
                return;
            }
            let Some(proj) = self.current_project() else {
                ui.label(RichText::new("Elige o agrega un proyecto (🗁) para ver sus archivos y cambios.").color(c32(self.cfg.palette.muted)));
                return;
            };
            if self.cfg.sections.right_tab == 2 {
                self.changes_tab(ui, ctx);
                return;
            }
            if self.files_cache.0 != proj || self.time - self.files_cache.2 > 3.0 {
                let mut v: Vec<(String, bool)> = std::fs::read_dir(&proj)
                    .map(|rd| rd.filter_map(|e| e.ok()).map(|e| (e.file_name().to_string_lossy().to_string(), e.path().is_dir())).collect())
                    .unwrap_or_default();
                v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.to_lowercase().cmp(&b.0.to_lowercase())));
                self.files_cache = (proj.clone(), v, self.time);
            }
            let files = self.files_cache.1.clone();
            egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| {
                for (name, dir) in files {
                    let r = ui.add(egui::Label::new(format!("{} {}", if dir { "🗀" } else { "🗋" }, name)).sense(Sense::click()));
                    if r.clicked() && !dir {
                        self.draft.push_str(&format!("@{name} "));
                    }
                    r.on_hover_text(if dir { "Carpeta" } else { "Clic: mencionar en el mensaje" });
                }
            });
        });
    }

    fn changes_tab(&mut self, ui: &mut egui::Ui, ctx: &Context) {
        let pal = self.cfg.palette.clone();
        ui.horizontal(|ui| {
            if self.git.1.is_empty() {
                ui.label(RichText::new(if self.git.5 { "Leyendo…" } else { "Esta carpeta no usa git." }).color(c32(pal.muted)));
            } else {
                ui.label(RichText::new(format!("⎇ {}", self.git.1)).strong());
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui.small_button("⟳ Actualizar").clicked() {
                    self.refresh_git(ctx, true);
                }
            });
        });
        if self.git.1.is_empty() {
            return;
        }
        let status = self.git.2.clone();
        let diff = self.git.3.clone();
        if status.trim().is_empty() {
            ui.label(RichText::new("Sin cambios pendientes ✔").color(c32(pal.muted)));
            return;
        }
        egui::ScrollArea::vertical().id_salt("changes").auto_shrink([false, false]).show(ui, |ui| {
            for l in status.lines().take(200) {
                let (code, path) = l.split_at(l.len().min(3));
                let col = match code.trim() {
                    "M" | "MM" => Color32::from_rgb(230, 190, 90),
                    "A" | "??" => Color32::from_rgb(110, 210, 130),
                    "D" => Color32::from_rgb(240, 110, 110),
                    _ => c32(pal.muted),
                };
                let r = ui.add(egui::Label::new(RichText::new(format!("{:>2}  {}", code.trim(), path.trim())).monospace().color(col)).sense(Sense::click()));
                if r.on_hover_text("Clic: mencionar en el mensaje").clicked() {
                    self.draft.push_str(&format!("@{} ", path.trim()));
                }
            }
            ui.separator();
            let fs = self.cfg.font_size * 0.86;
            for l in diff.lines().take(4000) {
                let col = if l.starts_with("+++") || l.starts_with("---") || l.starts_with("diff ") {
                    c32(pal.text)
                } else if l.starts_with('+') {
                    Color32::from_rgb(110, 210, 130)
                } else if l.starts_with('-') {
                    Color32::from_rgb(240, 110, 110)
                } else if l.starts_with("@@") {
                    c32(pal.accent)
                } else {
                    c32(pal.muted)
                };
                ui.add(egui::Label::new(RichText::new(l).font(FontId::monospace(fs)).color(col)).extend());
            }
        });
    }

    fn central(&mut self, ctx: &Context) {
        egui::CentralPanel::default().frame(egui::Frame::NONE.inner_margin(egui::Margin::symmetric(16, 8))).show(ctx, |ui| {
            let has_msgs = self.current.and_then(|id| self.thread(id)).map(|t| !t.messages.is_empty()).unwrap_or(false);
            let avail = ui.available_rect_before_wrap();
            let cw = self.cfg.sections.composer_width.min(avail.width() - 8.0).max(240.0);
            if !has_msgs {
                // empty state
                let img = self.cfg.sections.empty_image.clone();
                let img_m = self.media.get(ctx, &img, 768, 0);
                let img_h = img_m.as_ref().map(|m| self.cfg.sections.empty_image_size * m.size.y / m.size.x.max(1.0) + 12.0).unwrap_or(0.0);
                let block_h = img_h + 60.0 + 128.0 + 30.0;
                let top = avail.min.y + ((avail.height() - block_h) * 0.42).max(8.0);
                let mut y = top;
                if let Some(m) = img_m {
                    let w = self.cfg.sections.empty_image_size;
                    let sz = Vec2::new(w, img_h - 12.0);
                    let bob = (self.time as f32 * 2.0).sin() * 4.0;
                    glass::image(ui.painter(), m.frame(self.time).id(), Pos2::new(avail.center().x, y + sz.y / 2.0 + bob), sz, 0.0, false, Color32::WHITE);
                    y += img_h;
                }
                let p = ui.painter();
                p.text(Pos2::new(avail.center().x, y + 18.0), Align2::CENTER_CENTER, &self.cfg.sections.empty_title, semi(self.cfg.font_size * 2.25), c32(self.cfg.palette.text));
                let proj = self.current_project().map(|p| std::path::Path::new(&p).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or(p)).unwrap_or("Sin proyecto".into());
                p.text(Pos2::new(avail.center().x, y + 50.0), Align2::CENTER_CENTER, proj, semi(self.cfg.font_size), c32(self.cfg.palette.text));
                let comp = Rect::from_min_size(Pos2::new(avail.center().x - cw / 2.0, y + 74.0), Vec2::new(cw, 0.0));
                let comp_rect = self.composer(ui, ctx, comp.min, cw);
                let below = Rect::from_min_size(Pos2::new(comp_rect.min.x, comp_rect.max.y + 8.0), Vec2::new(cw - 8.0, 24.0));
                ui.scope_builder(UiBuilder::new().max_rect(below).layout(Layout::right_to_left(Align::Center)), |ui| self.access_btn(ui));
                // suggestion chips
                let chips = [
                    ("🔍", "Explícame este proyecto"),
                    ("🐞", "Busca errores y arréglalos"),
                    ("✔", "Escribe pruebas para el código"),
                    ("✨", "Mejora el diseño de la interfaz"),
                ];
                let chips_rect = Rect::from_min_size(Pos2::new(comp_rect.min.x, below.max.y + 14.0), Vec2::new(cw, 34.0));
                ui.scope_builder(UiBuilder::new().max_rect(chips_rect).layout(Layout::left_to_right(Align::Center).with_main_wrap(true)), |ui| {
                    for (ic, txt) in chips {
                        let g = ui.painter().layout_no_wrap(format!("{ic}  {txt}"), FontId::proportional(self.cfg.font_size * 0.9), c32(self.cfg.palette.text));
                        let (r, resp) = ui.allocate_exact_size(g.size() + Vec2::new(24.0, 14.0), Sense::click());
                        let tint = if resp.hovered() { mix(self.cfg.palette.button_bg, self.cfg.palette.accent, 0.3) } else { self.cfg.palette.button_bg };
                        glass::panel(ui.painter(), r, r.height() / 2.0, tint, &self.cfg.glass, &self.backdrop, self.cfg.dark);
                        ui.painter().galley(r.min + Vec2::new(12.0, 7.0), g, c32(self.cfg.palette.text));
                        if resp.clicked() {
                            self.draft = txt.to_string();
                            ctx.memory_mut(|m| m.request_focus(Id::new("composer_text")));
                        }
                    }
                });
            } else {
                let comp_h = self.composer_height();
                let list_rect = Rect::from_min_max(avail.min, Pos2::new(avail.max.x, avail.max.y - comp_h - 44.0));
                ui.scope_builder(UiBuilder::new().max_rect(list_rect), |ui| self.messages(ui, cw));
                let pos = Pos2::new(avail.center().x - cw / 2.0, avail.max.y - comp_h - 36.0);
                let comp_rect = self.composer(ui, ctx, pos, cw);
                let below = Rect::from_min_size(Pos2::new(comp_rect.min.x, comp_rect.max.y + 6.0), Vec2::new(cw - 8.0, 24.0));
                ui.scope_builder(UiBuilder::new().max_rect(below).layout(Layout::right_to_left(Align::Center)), |ui| self.access_btn(ui));
            }
        });
    }

    fn access_btn(&mut self, ui: &mut egui::Ui) {
        let full = self.cfg.agent.full_access;
        let label = if full { "Acceso total" } else { "Supervisado" };
        let icon = if full { "🔓" } else { "🔒" };
        let b = self.cfg.button("access");
        let lbl = if b.label.is_empty() { label.to_string() } else { b.label.clone() };
        let ic = if b.icon.is_empty() || b.icon == "🔓" { icon.to_string() } else { b.icon.clone() };
        if let Some(r) = self.cbtn(ui, "access", Some(Color32::TRANSPARENT), Some(&ic), Some(lbl)) {
            let r = r.on_hover_text("Acceso total: el agente puede editar archivos del proyecto. Supervisado: solo lee y propone.");
            if r.clicked() {
                self.cfg.agent.full_access = !full;
            }
        }
    }

    fn composer_height(&self) -> f32 {
        let lines = self.draft.lines().count().max(1) + usize::from(self.draft.ends_with('\n'));
        64.0 + (lines.clamp(2, 8) as f32) * (self.cfg.font_size + 5.0)
    }

    /// Paints the glass composer at `min` with width `w`; returns its rect.
    fn composer(&mut self, ui: &mut egui::Ui, ctx: &Context, min: Pos2, w: f32) -> Rect {
        let h = self.composer_height();
        let rect = Rect::from_min_size(min, Vec2::new(w, h));
        glass::panel(ui.painter(), rect, self.cfg.glass.radius.min(24.0), self.cfg.palette.composer_tint, &self.cfg.glass, &self.backdrop, self.cfg.dark);
        // peeking character on top of the composer
        let peek = self.cfg.sections.composer_image.clone();
        if let Some(m) = self.media.get(ctx, &peek, 512, 0) {
            let sz = Vec2::new(72.0, 72.0 * m.size.y / m.size.x.max(1.0));
            let bob = (self.time as f32 * 2.2).sin() * 3.0;
            glass::image(ui.painter(), m.frame(self.time).id(), Pos2::new(rect.max.x - 56.0, rect.min.y - sz.y / 2.0 + 10.0 + bob), sz, 0.0, false, Color32::WHITE);
        }
        let text_rect = Rect::from_min_max(rect.min + Vec2::new(16.0, 14.0), Pos2::new(rect.max.x - 16.0, rect.max.y - 46.0));
        let te_id = Id::new("composer_text");
        let focused = ctx.memory(|m| m.has_focus(te_id));
        let mut send_now = false;
        if focused && ui.input_mut(|i| i.consume_key(Modifiers::NONE, Key::Enter)) {
            send_now = true;
        }
        let muted = c32(self.cfg.palette.muted);
        let hint = self.cfg.sections.placeholder.clone();
        ui.put(text_rect, egui::TextEdit::multiline(&mut self.draft).id(te_id).frame(false).desired_width(text_rect.width()).hint_text(RichText::new(hint).color(muted)));
        let row = Rect::from_min_max(Pos2::new(rect.min.x + 10.0, rect.max.y - 42.0), Pos2::new(rect.max.x - 10.0, rect.max.y - 8.0));
        let running = self.current.map(|id| self.running.contains_key(&id)).unwrap_or(false);
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            if self.clicked(ui, "attach") {
                if let Some(files) = rfd::FileDialog::new().pick_files() {
                    for f in files {
                        self.draft.push_str(&format!("@{} ", f.display()));
                    }
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let ready = !self.draft.trim().is_empty();
                let send_bg = if running || ready { c32(self.cfg.palette.accent) } else { c32(self.cfg.palette.send_bg) };
                let send_bg = if self.cfg.button("send").bg.is_some() { None } else { Some(send_bg) };
                let stop_icon = running && !ready;
                if let Some(r) = self.cbtn(ui, "send", send_bg, if stop_icon { Some("■") } else { None }, None) {
                    let r = r.on_hover_text(if stop_icon { "Detener" } else if running { "Poner mensaje en cola" } else { "Enviar" });
                    if r.clicked() {
                        if stop_icon {
                            if let Some(s) = self.current.and_then(|id| self.running.get(&id)) {
                                agent::stop(s);
                            }
                        } else {
                            send_now = true;
                        }
                    }
                }
                if let Some(r) = self.cbtn(ui, "mic", Some(Color32::TRANSPARENT), None, None) {
                    if r.clicked() {
                        self.notify("El dictado por voz llegará en una próxima versión.");
                    }
                }
                let label = self.cfg.agent.label();
                if let Some(r) = self.cbtn(ui, "model", Some(Color32::TRANSPARENT), None, Some(label)) {
                    if r.clicked() && self.cfg.agent.local_models.is_empty() {
                        self.refresh_local_models(ctx);
                    }
                    egui::Popup::menu(&r).show(|ui| self.model_menu(ui, ctx));
                }
            });
        });
        if send_now {
            if running {
                let text = self.draft.trim().to_string();
                if let (Some(tid), false) = (self.current, text.is_empty()) {
                    self.queue.entry(tid).or_default().push(text);
                    self.draft.clear();
                }
            } else {
                self.send(ctx);
            }
        }
        // queued messages, shown just above the composer
        if let Some(tid) = self.current {
            let q = self.queue.get(&tid).cloned().unwrap_or_default();
            let mut remove = None;
            for (i, m) in q.iter().enumerate() {
                let y = rect.min.y - (q.len() - i) as f32 * 30.0 - 4.0;
                let r = Rect::from_min_size(Pos2::new(rect.min.x + 12.0, y), Vec2::new(rect.width() - 24.0, 26.0));
                glass::panel(ui.painter(), r, 13.0, self.cfg.palette.button_bg, &self.cfg.glass, &self.backdrop, self.cfg.dark);
                let short: String = m.lines().next().unwrap_or("").chars().take(80).collect();
                ui.painter().text(r.left_center() + Vec2::new(12.0, 0.0), Align2::LEFT_CENTER, format!("⏳ En cola: {short}"), FontId::proportional(self.cfg.font_size * 0.88), c32(self.cfg.palette.text));
                let x = Rect::from_center_size(r.right_center() - Vec2::new(16.0, 0.0), Vec2::splat(20.0));
                if ui.put(x, egui::Button::new("✕").frame(false)).on_hover_text("Quitar de la cola").clicked() {
                    remove = Some(i);
                }
            }
            if let Some(i) = remove {
                if let Some(q) = self.queue.get_mut(&tid) {
                    q.remove(i);
                }
            }
        }
        rect
    }

    fn model_menu(&mut self, ui: &mut egui::Ui, ctx: &Context) {
        ui.set_min_width(240.0);
        let a = &mut self.cfg.agent;
        ui.label(RichText::new("Claude Code").small().strong());
        for (i, (name, _)) in MODELS.iter().enumerate() {
            if ui.selectable_label(a.provider == Provider::Claude && a.model == i, *name).clicked() {
                a.provider = Provider::Claude;
                a.model = i;
            }
        }
        ui.horizontal(|ui| {
            ui.label(RichText::new("Esfuerzo").small());
            for (i, e) in EFFORTS.iter().enumerate() {
                ui.selectable_value(&mut a.effort, i, *e);
            }
        });
        ui.separator();
        if ui.selectable_label(a.provider == Provider::Codex, "Codex (OpenAI)").clicked() {
            a.provider = Provider::Codex;
        }
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new(match a.local_kind { LocalKind::Ollama => "Modelos locales · Ollama", LocalKind::OpenAi => "Modelos locales · LM Studio / OpenAI" }).small().strong());
        });
        let models = a.local_models.clone();
        let mut pick = None;
        for m in &models {
            if ui.selectable_label(a.provider == Provider::Local && &a.local_model == m, format!("🖥 {m}")).clicked() {
                pick = Some(m.clone());
            }
        }
        if let Some(m) = pick {
            a.provider = Provider::Local;
            a.local_model = m;
        }
        let custom = !a.custom_command.trim().is_empty();
        if custom {
            ui.separator();
            if ui.selectable_label(a.provider == Provider::Custom, "Comando personalizado").clicked() {
                a.provider = Provider::Custom;
            }
        }
        if models.is_empty() {
            ui.label(RichText::new(if self.local_status.is_empty() { "Sin modelos locales." } else { &self.local_status }).small().weak());
        }
        ui.horizontal(|ui| {
            if ui.small_button("⟳ Buscar modelos locales").clicked() {
                self.refresh_local_models(ctx);
            }
            if ui.small_button("⚙ Configurar").clicked() {
                self.show_settings = true;
                ui.close();
            }
        });
    }

    fn messages(&mut self, ui: &mut egui::Ui, cw: f32) {
        let Some(t) = self.current.and_then(|id| self.thread(id)).cloned() else { return };
        let running = self.running.contains_key(&t.id);
        let pal = self.cfg.palette.clone();
        egui::ScrollArea::vertical().auto_shrink([false, false]).stick_to_bottom(true).show(ui, |ui| {
            let full = ui.available_width();
            let side = ((full - cw) / 2.0).max(0.0);
            ui.add_space(12.0);
            let n = t.messages.len();
            for (i, m) in t.messages.iter().enumerate() {
                ui.horizontal(|ui| {
                    ui.add_space(side);
                    let inner_w = cw - 28.0;
                    let mut text = m.text.clone();
                    let last_running = running && i == n - 1 && !m.user;
                    if last_running && text.is_empty() {
                        let dots = ".".repeat(((self.time * 3.0) as usize % 3) + 1);
                        text = format!("Pensando{dots}");
                    }
                    let col = if m.error { Color32::from_rgb(255, 120, 120) } else { c32(pal.text) };
                    let txt = m.text.clone();
                    if m.user {
                        let galley = ui.painter().layout(text, FontId::proportional(self.cfg.font_size), col, inner_w * 0.8);
                        let bw = galley.size().x + 28.0;
                        let bh = galley.size().y + 22.0;
                        let (row, _) = ui.allocate_exact_size(Vec2::new(cw, bh), Sense::hover());
                        let bubble = Rect::from_min_size(Pos2::new(row.max.x - bw, row.min.y), Vec2::new(bw, bh));
                        glass::panel(ui.painter(), bubble, self.cfg.glass.radius.min(20.0), pal.user_bubble, &self.cfg.glass, &self.backdrop, self.cfg.dark);
                        ui.painter().galley(bubble.min + Vec2::new(14.0, 11.0), galley, col);
                        let r = ui.interact(bubble, Id::new(("msg", t.id, i)), Sense::click());
                        r.context_menu(|ui| {
                            if ui.button("Copiar").clicked() {
                                ui.ctx().copy_text(txt.clone());
                                ui.close();
                            }
                            if ui.button("Editar y reenviar").clicked() {
                                self.draft = txt.clone();
                                ui.close();
                            }
                        });
                    } else {
                        // agent reply: header, formatted body, actions; glass sized from last frame's height
                        let key = (t.id, i);
                        let h = *self.msg_heights.get(&key).unwrap_or(&60.0);
                        let (bubble, _) = ui.allocate_exact_size(Vec2::new(cw, h), Sense::hover());
                        glass::panel(ui.painter(), bubble, self.cfg.glass.radius.min(20.0), pal.agent_bubble, &self.cfg.glass, &self.backdrop, self.cfg.dark);
                        let inner = Rect::from_min_max(bubble.min + Vec2::new(14.0, 10.0), Pos2::new(bubble.max.x - 14.0, bubble.min.y + 100_000.0));
                        let st = crate::md::Style {
                            text: col,
                            muted: c32(pal.muted),
                            accent: c32(pal.accent),
                            code_bg: if self.cfg.dark { Color32::from_black_alpha(110) } else { Color32::from_black_alpha(18) },
                            size: self.cfg.font_size,
                        };
                        let used = ui
                            .scope_builder(UiBuilder::new().max_rect(inner).layout(Layout::top_down(Align::Min)), |ui| {
                                ui.spacing_mut().item_spacing.y = 4.0;
                                let who = if m.model.is_empty() { "Agente".to_string() } else { m.model.clone() };
                                ui.label(RichText::new(format!("✳ {who}")).small().color(c32(pal.muted)));
                                if m.error {
                                    ui.label(RichText::new(&text).color(col));
                                } else {
                                    crate::md::render(ui, &text, &st, key);
                                }
                                if !last_running && !txt.is_empty() {
                                    ui.horizontal(|ui| {
                                        if ui.add(egui::Button::new(RichText::new("⎘ Copiar").small().color(c32(pal.muted))).frame(false)).clicked() {
                                            ui.ctx().copy_text(txt.clone());
                                        }
                                    });
                                }
                            })
                            .response
                            .rect
                            .height();
                        let want = used + 20.0;
                        if (want - h).abs() > 0.5 {
                            self.msg_heights.insert(key, want);
                            ui.ctx().request_repaint();
                        }
                    }
                });
                ui.add_space(10.0);
            }
            ui.add_space(8.0);
        });
    }

    fn toast_ui(&mut self, ctx: &Context) {
        if let Some((msg, until)) = self.toast.clone() {
            if self.time > until {
                self.toast = None;
                return;
            }
            egui::Area::new(Id::new("toast")).order(Order::Tooltip).anchor(Align2::CENTER_BOTTOM, [0.0, -24.0]).show(ctx, |ui| {
                let g = ui.painter().layout_no_wrap(msg, FontId::proportional(self.cfg.font_size), c32(self.cfg.palette.text));
                let (r, _) = ui.allocate_exact_size(g.size() + Vec2::new(28.0, 18.0), Sense::hover());
                glass::panel(ui.painter(), r, r.height() / 2.0, self.cfg.palette.glass_tint, &self.cfg.glass, &self.backdrop, self.cfg.dark);
                ui.painter().galley(r.min + Vec2::new(14.0, 9.0), g, c32(self.cfg.palette.text));
            });
        }
    }

    fn edit_hint(&mut self, ctx: &Context) {
        egui::Area::new(Id::new("edit_hint")).order(Order::Tooltip).anchor(Align2::CENTER_TOP, [0.0, 10.0]).show(ctx, |ui| {
            egui::Frame::NONE.fill(with_alpha(self.cfg.palette.accent, 0.92)).corner_radius(cr(18.0)).inner_margin(egui::Margin::symmetric(14, 8)).show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(RichText::new("✋ Modo edición: arrastra tus personajes, rueda = tamaño, doble clic = ajustes, clic en un botón = editarlo").color(Color32::WHITE));
                    if ui.button("➕ Personaje").clicked() {
                        crate::customize::add_sticker(self);
                    }
                    if ui.button("✔ Listo").clicked() {
                        self.edit_mode = false;
                    }
                });
            });
        });
    }

    fn handle_screenshot(&mut self, ctx: &Context) {
        let Some(path) = self.screenshot.clone() else { return };
        self.frame += 1;
        ctx.request_repaint();
        if self.frame >= 120 && !self.shot_sent {
            self.shot_sent = true;
            ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(egui::UserData::default()));
        }
        let shot = ctx.input(|i| {
            i.events.iter().find_map(|e| if let egui::Event::Screenshot { image, .. } = e { Some(image.clone()) } else { None })
        });
        if let Some(img) = shot {
            let [w, h] = img.size;
            let mut bytes = Vec::with_capacity(w * h * 4);
            for p in &img.pixels {
                bytes.extend_from_slice(&[p.r(), p.g(), p.b(), 255]);
            }
            if let Some(parent) = path.parent() {
                let _ = std::fs::create_dir_all(parent);
            }
            if let Some(buf) = image::RgbaImage::from_raw(w as u32, h as u32, bytes) {
                if let Err(e) = buf.save(&path) {
                    eprintln!("could not save screenshot: {e}");
                }
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
        if self.frame > 600 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

impl eframe::App for GlassApp {
    fn clear_color(&self, _v: &egui::Visuals) -> [f32; 4] {
        if self.cfg.wallpaper.system_backdrop == 0 {
            let b = self.cfg.palette.background;
            [b[0] as f32 / 255.0, b[1] as f32 / 255.0, b[2] as f32 / 255.0, 1.0]
        } else {
            [0.0; 4]
        }
    }

    fn update(&mut self, ctx: &Context, frame: &mut eframe::Frame) {
        let want = (self.cfg.wallpaper.system_backdrop, self.cfg.dark);
        if self.applied_backdrop != Some(want) {
            glass::set_system_backdrop(frame, want.0, want.1);
            self.applied_backdrop = Some(want);
        }
        self.time = ctx.input(|i| i.time);
        self.pump_events();
        for (tid, text) in std::mem::take(&mut self.pending) {
            self.send_text(ctx, text, Some(tid));
        }
        if self.screenshot.is_none() {
            self.refresh_git(ctx, false);
        }
        self.apply_style(ctx);
        self.paint_background(ctx);
        if self.cfg.sections.sidebar {
            self.sidebar(ctx);
        }
        if self.cfg.sections.topbar {
            self.topbar(ctx);
        } else if !self.cfg.sections.sidebar {
            // keep a way back to the sidebar
            egui::Area::new(Id::new("show_sb")).anchor(Align2::LEFT_TOP, [10.0, 10.0]).show(ctx, |ui| {
                if self.clicked(ui, "toggle_sidebar") {
                    self.cfg.sections.sidebar = true;
                }
            });
        }
        if self.cfg.sections.right_panel {
            self.right_panel(ctx);
        }
        if self.cfg.sections.terminal {
            self.terminal(ctx);
        }
        self.central(ctx);
        if self.edit_mode {
            self.edit_stickers(ctx);
            self.edit_hint(ctx);
        } else {
            let p = ctx.layer_painter(egui::LayerId::new(Order::Foreground, Id::new("stickers_front")));
            self.paint_stickers(ctx, &p, true);
        }
        crate::customize::windows(self, ctx);
        self.toast_ui(ctx);
        if ctx.input(|i| i.key_pressed(Key::Escape)) && self.edit_mode {
            self.edit_mode = false;
        }
        self.handle_screenshot(ctx);
        self.autosave();
        ctx.request_repaint_after(std::time::Duration::from_millis(16));
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.last_check = -100.0;
        self.time = 1e9;
        self.autosave();
        for s in self.running.values() {
            agent::stop(s);
        }
    }
}

