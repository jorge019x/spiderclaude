//! Light Markdown rendering for agent replies: headings, lists, quotes, code blocks, **bold** and `code`.

use egui::text::{LayoutJob, TextFormat};
use egui::{Color32, FontId, RichText, Stroke};

pub struct Style {
    pub text: Color32,
    pub muted: Color32,
    pub accent: Color32,
    pub code_bg: Color32,
    pub size: f32,
}

fn inline(line: &str, st: &Style, size: f32, base: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let normal = TextFormat { font_id: FontId::proportional(size), color: base, ..Default::default() };
    let bold = TextFormat { font_id: crate::app::semi(size), color: base, ..Default::default() };
    let code = TextFormat { font_id: FontId::monospace(size * 0.92), color: st.accent, background: st.code_bg, ..Default::default() };
    let mut rest = line;
    let mut is_bold = false;
    while !rest.is_empty() {
        let next_b = rest.find("**");
        let next_c = rest.find('`');
        match (next_b, next_c) {
            (Some(b), c) if c.map(|c| b < c).unwrap_or(true) => {
                job.append(&rest[..b], 0.0, if is_bold { bold.clone() } else { normal.clone() });
                is_bold = !is_bold;
                rest = &rest[b + 2..];
            }
            (_, Some(c)) => {
                job.append(&rest[..c], 0.0, if is_bold { bold.clone() } else { normal.clone() });
                let after = &rest[c + 1..];
                if let Some(end) = after.find('`') {
                    job.append(&after[..end], 0.0, code.clone());
                    rest = &after[end + 1..];
                } else {
                    job.append(&rest[c..], 0.0, normal.clone());
                    rest = "";
                }
            }
            _ => {
                job.append(rest, 0.0, if is_bold { bold.clone() } else { normal.clone() });
                rest = "";
            }
        }
    }
    job
}

/// Renders `text` into `ui`, top to bottom, wrapping at the available width.
pub fn render(ui: &mut egui::Ui, text: &str, st: &Style, id_salt: impl std::hash::Hash + Copy) {
    let width = ui.available_width();
    let mut in_code = false;
    let mut code = String::new();
    let mut lang = String::new();
    let mut block_n = 0usize;
    let flush_code = |ui: &mut egui::Ui, code: &str, lang: &str, n: usize| {
        egui::Frame::NONE.fill(st.code_bg).corner_radius(8).inner_margin(egui::Margin::same(10)).stroke(Stroke::new(1.0, st.muted.gamma_multiply(0.25))).show(ui, |ui| {
            ui.set_width(width - 20.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new(if lang.is_empty() { "código" } else { lang }).small().color(st.muted));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.add(egui::Button::new(RichText::new("⎘ Copiar").small()).frame(false)).clicked() {
                        ui.ctx().copy_text(code.trim_end().to_string());
                    }
                });
            });
            egui::ScrollArea::horizontal().id_salt(("code", n, ui.id())).show(ui, |ui| {
                ui.add(egui::Label::new(RichText::new(code.trim_end()).monospace().color(st.text)).extend());
            });
        });
    };
    for line in text.lines() {
        let t = line.trim_start();
        if t.starts_with("```") {
            if in_code {
                flush_code(ui, &code, &lang, block_n);
                block_n += 1;
                code.clear();
                in_code = false;
            } else {
                in_code = true;
                lang = t.trim_start_matches('`').trim().to_string();
            }
            continue;
        }
        if in_code {
            code.push_str(line);
            code.push('\n');
            continue;
        }
        if t.is_empty() {
            ui.add_space(st.size * 0.45);
            continue;
        }
        let (size, body, prefix, color) = if let Some(h) = t.strip_prefix("### ") {
            (st.size * 1.1, h, "", st.text)
        } else if let Some(h) = t.strip_prefix("## ") {
            (st.size * 1.25, h, "", st.text)
        } else if let Some(h) = t.strip_prefix("# ") {
            (st.size * 1.4, h, "", st.text)
        } else if let Some(b) = t.strip_prefix("- ").or(t.strip_prefix("* ")) {
            (st.size, b, "•  ", st.text)
        } else if let Some(q) = t.strip_prefix("> ") {
            (st.size, q, "▎ ", st.muted)
        } else {
            (st.size, t, "", st.text)
        };
        let heading = t.starts_with('#');
        let body = if heading { format!("**{body}**") } else { body.to_string() };
        let mut job = inline(&format!("{prefix}{body}"), st, size, color);
        job.wrap.max_width = width;
        let indent = (line.len() - t.len()).min(12) as f32 * 4.0;
        ui.horizontal_wrapped(|ui| {
            ui.add_space(indent);
            ui.label(job);
        });
    }
    if in_code {
        flush_code(ui, &code, &lang, block_n);
    }
    let _ = id_salt;
}
