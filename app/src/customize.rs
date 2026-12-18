//! The "Personalizar" and "Ajustes" windows and the single-button editor.

use crate::app::GlassApp;
use crate::config::*;
use crate::media::pick_image;
use crate::theme::{c32, preset_colors, PRESETS};
use egui::{Color32, Context, RichText, Vec2};

pub fn add_sticker(app: &mut GlassApp) {
    if let Some(path) = pick_image() {
        app.cfg.next_id += 1;
        let name = std::path::Path::new(&path).file_stem().map(|s| s.to_string_lossy().to_string()).unwrap_or("Personaje".into());
        let n = app.cfg.stickers.len() as f32;
        app.cfg.stickers.push(Sticker { id: app.cfg.next_id, name, path, pos: [0.80 - (n * 0.06) % 0.5, 0.70], ..Default::default() });
        app.notify("Personaje agregado. Usa ✋ Modo edición para moverlo.");
    }
}

/// A picture slot: shows the file name with buttons to pick or clear it.
fn picture_slot(ui: &mut egui::Ui, label: &str, path: &mut String) -> bool {
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.label(label);
        let name = if path.is_empty() { "(ninguna)".to_string() } else { std::path::Path::new(path.as_str()).file_name().map(|s| s.to_string_lossy().to_string()).unwrap_or(path.clone()) };
        ui.label(RichText::new(name).weak());
        if ui.button("Elegir imagen o GIF…").clicked() {
            if let Some(p) = pick_image() {
                *path = p;
                changed = true;
            }
        }
        if !path.is_empty() && ui.button("Quitar").clicked() {
            path.clear();
            changed = true;
        }
    });
    changed
}

fn color_row(ui: &mut egui::Ui, label: &str, c: &mut [u8; 4]) {
    ui.horizontal(|ui| {
        ui.color_edit_button_srgba_unmultiplied(c);
        ui.label(label);
    });
}

pub fn windows(app: &mut GlassApp, ctx: &Context) {
    if app.show_customize {
        let mut open = true;
        egui::Window::new("🎨 Personalizar")
            .open(&mut open)
            .default_size([460.0, 560.0])
            .default_pos(ctx.screen_rect().center() - Vec2::new(230.0, 280.0))
            .resizable(true)
            .collapsible(false)
            .show(ctx, |ui| customize_ui(app, ui));
        app.show_customize = open;
    }
    if app.show_settings {
        let mut open = true;
        egui::Window::new("⚙ Ajustes").open(&mut open).default_width(440.0).collapsible(false).show(ctx, |ui| settings_ui(app, ui));
        app.show_settings = open;
    }
    if let Some(id) = app.editing_button.clone() {
        let mut open = true;
        let title = BUTTONS.iter().find(|b| b.0 == id).map(|b| b.1).unwrap_or("Botón");
        egui::Window::new(format!("Botón: {title}")).id(egui::Id::new("btn_editor")).open(&mut open).collapsible(false).default_width(360.0).show(ctx, |ui| {
            let mut b = app.cfg.button(&id);
            button_editor(ui, &id, &mut b);
            app.cfg.buttons.insert(id.clone(), b);
        });
        if !open {
            app.editing_button = None;
        }
    }
}

const TABS: &[&str] = &["Tema", "Vidrio", "Fondo", "Personajes", "Botones", "Secciones"];

fn customize_ui(app: &mut GlassApp, ui: &mut egui::Ui) {
    ui.horizontal_wrapped(|ui| {
        for (i, t) in TABS.iter().enumerate() {
            ui.selectable_value(&mut app.cust_tab, i, *t);
        }
    });
    ui.separator();
    egui::ScrollArea::vertical().auto_shrink([false, false]).show(ui, |ui| match app.cust_tab {
        0 => theme_tab(app, ui),
        1 => glass_tab(app, ui),
        2 => wallpaper_tab(app, ui),
        3 => stickers_tab(app, ui),
        4 => buttons_tab(app, ui),
        _ => sections_tab(app, ui),
    });
}

fn theme_tab(app: &mut GlassApp, ui: &mut egui::Ui) {
    ui.horizontal(|ui| {
        ui.label("Apariencia:");
        let mut dark = app.cfg.dark;
        ui.selectable_value(&mut dark, true, "🌙 Oscuro");
        ui.selectable_value(&mut dark, false, "☀ Claro");
        if dark != app.cfg.dark {
            app.cfg.dark = dark;
            app.cfg.palette = Palette::from_preset(&app.cfg.preset, dark);
        }
    });
    ui.add_space(6.0);
    ui.label(RichText::new("Temas listos").strong());
    ui.horizontal_wrapped(|ui| {
        for p in PRESETS {
            let (bg, fg, ac) = preset_colors(p.id, app.cfg.dark);
            let (r, resp) = ui.allocate_exact_size(Vec2::new(128.0, 52.0), egui::Sense::click());
            ui.painter().rect_filled(r, 10.0, c32(bg));
            ui.painter().circle_filled(r.right_center() - Vec2::new(18.0, 0.0), 10.0, c32(ac));
            ui.painter().text(r.left_center() + Vec2::new(10.0, 0.0), egui::Align2::LEFT_CENTER, p.name, egui::FontId::proportional(13.0), c32(fg));
            let sel = app.cfg.preset == p.id;
            ui.painter().rect_stroke(r, 10.0, egui::Stroke::new(if sel { 2.5 } else { 1.0_f32 }, if sel { c32(ac) } else { Color32::from_gray(120) }), egui::StrokeKind::Inside);
            if resp.clicked() {
                app.cfg.preset = p.id.to_string();
                app.cfg.palette = Palette::from_preset(p.id, app.cfg.dark);
            }
        }
    });
    ui.add_space(8.0);
    ui.label(RichText::new("Colores (cada uno se puede cambiar)").strong());
    let p = &mut app.cfg.palette;
    egui::Grid::new("colors").num_columns(2).spacing([16.0, 6.0]).show(ui, |ui| {
        let rows: Vec<(&str, &mut [u8; 4])> = vec![
            ("Fondo", &mut p.background),
            ("Texto", &mut p.text),
            ("Texto suave", &mut p.muted),
            ("Acento", &mut p.accent),
            ("Vidrio general", &mut p.glass_tint),
            ("Barra lateral", &mut p.sidebar_tint),
            ("Caja de mensaje", &mut p.composer_tint),
            ("Tus mensajes", &mut p.user_bubble),
            ("Mensajes del agente", &mut p.agent_bubble),
            ("Botones", &mut p.button_bg),
            ("Texto de botones", &mut p.button_text),
            ("Botón enviar", &mut p.send_bg),
            ("Luz 1 del fondo", &mut p.blob_a),
            ("Luz 2 del fondo", &mut p.blob_b),
            ("Luz 3 del fondo", &mut p.blob_c),
        ];
        for (i, (l, c)) in rows.into_iter().enumerate() {
            color_row(ui, l, c);
            if i % 2 == 1 {
                ui.end_row();
            }
        }
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        ui.label("Tamaño de letra");
        ui.add(egui::Slider::new(&mut app.cfg.font_size, 10.0..=22.0));
    });
}

fn glass_tab(app: &mut GlassApp, ui: &mut egui::Ui) {
    let g = &mut app.cfg.glass;
    ui.checkbox(&mut g.enabled, "Efecto liquid glass (vidrio)");
    ui.add_enabled_ui(g.enabled, |ui| {
        ui.add(egui::Slider::new(&mut g.opacity, 0.0..=1.0).text("Opacidad del vidrio"));
        let r = ui.add(egui::Slider::new(&mut g.blur, 1.0..=60.0).text("Desenfoque (con fondo de imagen)"));
        if !r.dragged() && (app.applied_blur - g.blur).abs() > 0.5 {
            app.applied_blur = g.blur;
        }
        ui.add(egui::Slider::new(&mut g.shine, 0.0..=1.0).text("Brillo del borde"));
        ui.add(egui::Slider::new(&mut g.shadow, 0.0..=1.0).text("Sombra"));
        ui.add(egui::Slider::new(&mut g.border, 0.0..=4.0).text("Grosor del borde"));
    });
    ui.add(egui::Slider::new(&mut g.radius, 0.0..=40.0).text("Redondeo de esquinas"));
    ui.add(egui::Slider::new(&mut g.gap, 0.0..=30.0).text("Separación de paneles"));
    ui.checkbox(&mut app.cfg.sections.floating_panels, "Paneles flotantes (estilo tarjeta)");
    ui.add_space(6.0);
    ui.label(RichText::new("Consejo: el vidrio se ve mejor con una imagen o GIF de fondo (pestaña Fondo).").weak());
}

fn wallpaper_tab(app: &mut GlassApp, ui: &mut egui::Ui) {
    let w = &mut app.cfg.wallpaper;
    ui.horizontal(|ui| {
        ui.selectable_value(&mut w.kind, WallKind::Solid, "Color sólido");
        ui.selectable_value(&mut w.kind, WallKind::Blobs, "Luces animadas");
        ui.selectable_value(&mut w.kind, WallKind::Image, "Imagen o GIF");
    });
    ui.add_space(6.0);
    match w.kind {
        WallKind::Solid => {
            color_row(ui, "Color de fondo", &mut app.cfg.palette.background);
        }
        WallKind::Blobs => {
            ui.add(egui::Slider::new(&mut w.blob_strength, 0.0..=1.0).text("Intensidad"));
            ui.add(egui::Slider::new(&mut w.blob_speed, 0.0..=3.0).text("Velocidad"));
            ui.add(egui::Slider::new(&mut w.blob_size, 0.3..=2.0).text("Tamaño"));
            color_row(ui, "Luz 1", &mut app.cfg.palette.blob_a);
            color_row(ui, "Luz 2", &mut app.cfg.palette.blob_b);
            color_row(ui, "Luz 3", &mut app.cfg.palette.blob_c);
        }
        WallKind::Image => {
            let old = w.path.clone();
            if picture_slot(ui, "Fondo:", &mut w.path) {
                app.media.forget(&old);
            }
            if let Some(e) = app.media.error(&app.cfg.wallpaper.path) {
                ui.colored_label(Color32::from_rgb(255, 120, 120), e);
            }
        }
    }
    ui.add(egui::Slider::new(&mut app.cfg.wallpaper.dim, 0.0..=0.9).text("Oscurecer/aclarar fondo"));
    ui.separator();
    ui.label(RichText::new("Vidrio del sistema (Windows 11)").strong());
    ui.label(RichText::new("Deja ver tu escritorio difuminado detrás de toda la ventana, como el vidrio de Windows.").weak());
    ui.horizontal(|ui| {
        let b = &mut app.cfg.wallpaper.system_backdrop;
        ui.selectable_value(b, 0, "Apagado");
        ui.selectable_value(b, 2, "Mica");
        ui.selectable_value(b, 3, "Acrílico");
        ui.selectable_value(b, 4, "Pestañas");
    });
    if app.cfg.wallpaper.system_backdrop != 0 {
        ui.label(RichText::new("Con el vidrio del sistema, «Oscurecer/aclarar fondo» controla cuánto color de tema se pinta encima.").weak().small());
    }
}

fn stickers_tab(app: &mut GlassApp, ui: &mut egui::Ui) {
    ui.label("Agrega a tu personaje favorito: imágenes PNG/JPG o GIF animados. Puedes ponerlos delante o detrás de los paneles y darles animación.");
    ui.horizontal(|ui| {
        if ui.button("➕ Agregar imagen o GIF").clicked() {
            add_sticker(app);
        }
        if ui.button(if app.edit_mode { "✔ Terminar de mover" } else { "✋ Mover con el ratón" }).clicked() {
            app.edit_mode = !app.edit_mode;
        }
    });
    ui.separator();
    let mut remove = None;
    let mut dup = None;
    for (i, s) in app.cfg.stickers.iter_mut().enumerate() {
        egui::CollapsingHeader::new(format!("{} {}", if s.visible { "👁" } else { "—" }, s.name)).id_salt(("st", s.id)).default_open(true).show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label("Nombre");
                ui.text_edit_singleline(&mut s.name);
                ui.checkbox(&mut s.visible, "Visible");
            });
            picture_slot(ui, "Imagen:", &mut s.path);
            ui.add(egui::Slider::new(&mut s.size, 24.0..=900.0).text("Tamaño"));
            egui::ComboBox::from_id_salt(("anim", s.id)).selected_text(ANIMS.iter().find(|a| a.0 == s.anim).map(|a| a.1).unwrap_or("")).show_ui(ui, |ui| {
                for (a, n) in ANIMS {
                    ui.selectable_value(&mut s.anim, *a, *n);
                }
            });
            ui.add(egui::Slider::new(&mut s.speed, 0.0..=4.0).text("Velocidad de animación"));
            ui.add(egui::Slider::new(&mut s.amount, 0.0..=4.0).text("Intensidad de animación"));
            ui.add(egui::Slider::new(&mut s.opacity, 0.05..=1.0).text("Opacidad"));
            ui.add(egui::Slider::new(&mut s.rotation, -180.0..=180.0).text("Giro (°)"));
            ui.horizontal(|ui| {
                ui.add(egui::Slider::new(&mut s.pos[0], 0.0..=1.0).text("X"));
                ui.add(egui::Slider::new(&mut s.pos[1], 0.0..=1.0).text("Y"));
            });
            ui.horizontal(|ui| {
                ui.checkbox(&mut s.flip, "Espejo");
                ui.selectable_value(&mut s.front, true, "Delante de los paneles");
                ui.selectable_value(&mut s.front, false, "Detrás (como fondo)");
            });
            ui.horizontal(|ui| {
                if ui.button("Duplicar").clicked() {
                    dup = Some(i);
                }
                if ui.button("🗑 Eliminar").clicked() {
                    remove = Some(i);
                }
            });
        });
    }
    if let Some(i) = dup {
        app.cfg.next_id += 1;
        let mut s = app.cfg.stickers[i].clone();
        s.id = app.cfg.next_id;
        s.pos[0] = (s.pos[0] - 0.08).max(0.05);
        app.cfg.stickers.push(s);
    }
    if let Some(i) = remove {
        app.cfg.stickers.remove(i);
    }
    if app.cfg.stickers.is_empty() {
        ui.label(RichText::new("Aún no tienes personajes.").weak());
    }
    ui.separator();
    ui.label(RichText::new("Imágenes en secciones").strong());
    let sec = &mut app.cfg.sections;
    picture_slot(ui, "Sobre el título de inicio:", &mut sec.empty_image);
    ui.add(egui::Slider::new(&mut sec.empty_image_size, 40.0..=400.0).text("Tamaño"));
    picture_slot(ui, "Banner de la barra lateral:", &mut sec.sidebar_banner);
    ui.add(egui::Slider::new(&mut sec.banner_height, 40.0..=300.0).text("Alto del banner"));
    picture_slot(ui, "Asomado sobre la caja de mensaje:", &mut sec.composer_image);
}

fn button_editor(ui: &mut egui::Ui, id: &str, b: &mut ButtonCfg) {
    ui.horizontal(|ui| {
        ui.checkbox(&mut b.visible, "Visible");
        ui.checkbox(&mut b.glass, "Vidrio");
    });
    ui.horizontal(|ui| {
        ui.label("Ícono (emoji o símbolo)");
        ui.add(egui::TextEdit::singleline(&mut b.icon).desired_width(60.0));
        ui.label("Texto");
        ui.add(egui::TextEdit::singleline(&mut b.label).desired_width(120.0));
    });
    picture_slot(ui, "Imagen del ícono:", &mut b.image);
    ui.horizontal(|ui| {
        ui.label("Forma");
        ui.selectable_value(&mut b.shape, Shape::Square, "Cuadrada");
        ui.selectable_value(&mut b.shape, Shape::Round, "Redonda");
        ui.selectable_value(&mut b.shape, Shape::Pill, "Píldora");
    });
    ui.add(egui::Slider::new(&mut b.size, 16.0..=72.0).text("Tamaño"));
    ui.horizontal(|ui| {
        let mut has = b.bg.is_some();
        if ui.checkbox(&mut has, "Color de fondo").changed() {
            b.bg = has.then_some([120, 120, 255, 200]);
        }
        if let Some(c) = &mut b.bg {
            ui.color_edit_button_srgba_unmultiplied(c);
        }
        let mut has = b.fg.is_some();
        if ui.checkbox(&mut has, "Color del ícono").changed() {
            b.fg = has.then_some([255, 255, 255, 255]);
        }
        if let Some(c) = &mut b.fg {
            ui.color_edit_button_srgba_unmultiplied(c);
        }
    });
    if ui.button("↺ Restablecer este botón").clicked() {
        if let Some(d) = default_buttons().remove(id) {
            *b = d;
        }
    }
}

fn buttons_tab(app: &mut GlassApp, ui: &mut egui::Ui) {
    ui.label("Cambia el ícono, texto, imagen, forma y color de cada botón, u ocúltalo. También puedes activar ✋ Modo edición y hacer clic en cualquier botón.");
    ui.separator();
    for (id, desc, ..) in BUTTONS {
        let mut b = app.cfg.button(id);
        egui::CollapsingHeader::new(format!("{} {}", b.icon, desc)).id_salt(("btn", *id)).show(ui, |ui| button_editor(ui, id, &mut b));
        app.cfg.buttons.insert(id.to_string(), b);
    }
    ui.separator();
    if ui.button("↺ Restablecer todos los botones").clicked() {
        app.cfg.buttons = default_buttons();
    }
}

fn sections_tab(app: &mut GlassApp, ui: &mut egui::Ui) {
    let s = &mut app.cfg.sections;
    ui.horizontal(|ui| {
        ui.label("Nombre de la app");
        ui.text_edit_singleline(&mut s.app_name);
    });
    ui.horizontal(|ui| {
        ui.label("Título de inicio");
        ui.text_edit_singleline(&mut s.empty_title);
    });
    ui.horizontal(|ui| {
        ui.label("Texto de ayuda en la caja");
        ui.text_edit_singleline(&mut s.placeholder);
    });
    ui.separator();
    ui.label(RichText::new("Ventanas y secciones visibles").strong());
    ui.checkbox(&mut s.sidebar, "Barra lateral (hilos y proyectos)");
    ui.checkbox(&mut s.topbar, "Barra superior");
    ui.checkbox(&mut s.terminal, "Terminal");
    ui.checkbox(&mut s.right_panel, "Panel derecho (archivos y notas)");
    ui.checkbox(&mut s.floating_panels, "Paneles flotantes");
    ui.separator();
    ui.add(egui::Slider::new(&mut s.sidebar_width, 208.0..=600.0).text("Ancho de la barra lateral"));
    ui.add(egui::Slider::new(&mut s.composer_width, 320.0..=1400.0).text("Ancho del chat"));
    ui.add(egui::Slider::new(&mut s.ui_scale, 0.7..=1.6).text("Escala de la interfaz"));
    ui.separator();
    if ui.button("↺ Restablecer toda la personalización").clicked() {
        let agent = app.cfg.agent.clone();
        app.cfg = Config { agent, ..Default::default() };
        app.applied_blur = app.cfg.glass.blur;
    }
}

fn settings_ui(app: &mut GlassApp, ui: &mut egui::Ui) {
    let ctx = ui.ctx().clone();
    ui.label(RichText::new("¿Quién responde tus mensajes?").strong());
    ui.horizontal_wrapped(|ui| {
        let p = &mut app.cfg.agent.provider;
        ui.selectable_value(p, Provider::Claude, "✳ Claude Code");
        ui.selectable_value(p, Provider::Codex, "◎ Codex");
        ui.selectable_value(p, Provider::Local, "🖥 Modelo local");
        ui.selectable_value(p, Provider::Custom, "⌨ Personalizado");
    });
    ui.add_space(4.0);
    match app.cfg.agent.provider {
        Provider::Claude => {
            ui.label(RichText::new("Usa Claude Code instalado en tu equipo. {model}, {effort} y {access} se rellenan solos.").weak());
            let mut cmd = app.cfg.agent.command.clone().unwrap_or_default();
            ui.add(egui::TextEdit::singleline(&mut cmd).desired_width(f32::INFINITY).hint_text("vacío = modo demostración"));
            app.cfg.agent.command = Some(cmd);
            ui.horizontal(|ui| {
                if ui.button("Detectar Claude Code").clicked() {
                    let d = crate::agent::detect_agent();
                    if d.is_empty() {
                        app.notify("No encontré el comando «claude» en este equipo.");
                    } else {
                        app.cfg.agent.command = Some(d);
                        app.notify("Claude Code encontrado ✔");
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.label("Modelo");
                egui::ComboBox::from_id_salt("model").selected_text(MODELS[app.cfg.agent.model.min(MODELS.len() - 1)].0).show_ui(ui, |ui| {
                    for (i, (n, _)) in MODELS.iter().enumerate() {
                        ui.selectable_value(&mut app.cfg.agent.model, i, *n);
                    }
                });
                ui.label("Esfuerzo");
                egui::ComboBox::from_id_salt("effort").selected_text(EFFORTS[app.cfg.agent.effort.min(2)]).show_ui(ui, |ui| {
                    for (i, n) in EFFORTS.iter().enumerate() {
                        ui.selectable_value(&mut app.cfg.agent.effort, i, *n);
                    }
                });
            });
        }
        Provider::Codex => {
            ui.label(RichText::new("Usa la CLI de Codex. {access} pasa a --full-auto (acceso total) o --sandbox read-only.").weak());
            ui.add(egui::TextEdit::singleline(&mut app.cfg.agent.codex_command).desired_width(f32::INFINITY));
            if ui.button("Comprobar Codex").clicked() {
                let ok = crate::agent::has_codex();
                app.notify(if ok { "Codex encontrado ✔" } else { "No encontré el comando «codex» en este equipo." });
            }
        }
        Provider::Local => {
            ui.label(RichText::new("Habla con modelos que corren en tu propia computadora, sin internet. Funciona con Ollama y con servidores compatibles con OpenAI (LM Studio, llama.cpp, Jan…).").weak());
            ui.horizontal(|ui| {
                let k = app.cfg.agent.local_kind;
                ui.selectable_value(&mut app.cfg.agent.local_kind, LocalKind::Ollama, "Ollama");
                ui.selectable_value(&mut app.cfg.agent.local_kind, LocalKind::OpenAi, "LM Studio / OpenAI");
                if k != app.cfg.agent.local_kind {
                    app.cfg.agent.local_url = match app.cfg.agent.local_kind {
                        LocalKind::Ollama => "http://localhost:11434".into(),
                        LocalKind::OpenAi => "http://localhost:1234/v1".into(),
                    };
                    app.cfg.agent.local_models.clear();
                }
            });
            ui.horizontal(|ui| {
                ui.label("Dirección");
                ui.add(egui::TextEdit::singleline(&mut app.cfg.agent.local_url).desired_width(260.0));
                if ui.button(if app.local_loading { "Buscando…" } else { "⟳ Buscar modelos" }).clicked() {
                    app.refresh_local_models(&ctx);
                }
            });
            if !app.local_status.is_empty() {
                ui.label(RichText::new(app.local_status.clone()).small());
            }
            ui.horizontal(|ui| {
                ui.label("Modelo");
                let sel = if app.cfg.agent.local_model.is_empty() { "(elige uno)".to_string() } else { app.cfg.agent.local_model.clone() };
                egui::ComboBox::from_id_salt("local_model").width(220.0).selected_text(sel).show_ui(ui, |ui| {
                    for m in app.cfg.agent.local_models.clone() {
                        ui.selectable_value(&mut app.cfg.agent.local_model, m.clone(), m);
                    }
                });
            });
            ui.horizontal(|ui| {
                ui.label("o escribe su nombre");
                ui.text_edit_singleline(&mut app.cfg.agent.local_model);
            });
            ui.add(egui::Slider::new(&mut app.cfg.agent.temperature, 0.0..=1.5).text("Creatividad (temperatura)"));
            ui.label("Instrucciones para el modelo");
            ui.add(egui::TextEdit::multiline(&mut app.cfg.agent.local_system).desired_rows(2).desired_width(f32::INFINITY));
            ui.label(RichText::new("Consejo: instala Ollama y descarga un modelo, por ejemplo «ollama pull qwen2.5-coder». Los modelos locales responden en el chat pero no editan archivos.").weak().small());
        }
        Provider::Custom => {
            ui.label(RichText::new("Cualquier programa que lea tu mensaje por la entrada estándar y responda por la salida.").weak());
            ui.add(egui::TextEdit::singleline(&mut app.cfg.agent.custom_command).desired_width(f32::INFINITY).hint_text("por ejemplo: ollama run llama3.2"));
        }
    }
    ui.checkbox(&mut app.cfg.agent.full_access, "Acceso total (el agente puede editar archivos del proyecto)");
    ui.separator();
    ui.label(RichText::new("Tu diseño").strong());
    ui.horizontal(|ui| {
        if ui.button("💾 Exportar diseño…").clicked() {
            if let Some(p) = rfd::FileDialog::new().add_filter("Diseño", &["json"]).set_file_name("mi-diseño.json").save_file() {
                let mut c = app.cfg.clone();
                c.sections.notes.clear();
                match serde_json::to_string_pretty(&c).map(|s| std::fs::write(&p, s)) {
                    Ok(Ok(())) => app.notify("Diseño guardado."),
                    _ => app.notify("No se pudo guardar el diseño."),
                }
            }
        }
        if ui.button("📂 Importar diseño…").clicked() {
            if let Some(p) = rfd::FileDialog::new().add_filter("Diseño", &["json"]).pick_file() {
                match std::fs::read_to_string(&p).ok().and_then(|s| serde_json::from_str::<Config>(&s).ok()) {
                    Some(mut c) => {
                        c.agent = app.cfg.agent.clone();
                        c.sections.notes = app.cfg.sections.notes.clone();
                        for (k, v) in default_buttons() {
                            c.buttons.entry(k).or_insert(v);
                        }
                        app.applied_blur = c.glass.blur;
                        app.cfg = c;
                        app.notify("Diseño importado.");
                    }
                    None => app.notify("Ese archivo no es un diseño válido."),
                }
            }
        }
    });
    ui.label(RichText::new(format!("Se guarda solo en {}", data_dir().display())).weak().small());
}
