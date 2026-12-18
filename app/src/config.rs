//! Everything the person can customise, saved as JSON.

use crate::theme::{self, mix, preset_colors};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::path::PathBuf;

pub fn data_dir() -> PathBuf {
    let base = std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .or_else(|| std::env::var_os("HOME").map(|h| PathBuf::from(h).join(".config")))
        .unwrap_or_else(|| PathBuf::from("."));
    let dir = base.join("GlassCode");
    let _ = std::fs::create_dir_all(&dir);
    dir
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Palette {
    pub background: [u8; 4],
    pub text: [u8; 4],
    pub muted: [u8; 4],
    pub accent: [u8; 4],
    pub glass_tint: [u8; 4],
    pub sidebar_tint: [u8; 4],
    pub composer_tint: [u8; 4],
    pub topbar_tint: [u8; 4],
    pub user_bubble: [u8; 4],
    pub agent_bubble: [u8; 4],
    pub button_bg: [u8; 4],
    pub button_text: [u8; 4],
    pub send_bg: [u8; 4],
    pub blob_a: [u8; 4],
    pub blob_b: [u8; 4],
    pub blob_c: [u8; 4],
}

impl Default for Palette {
    fn default() -> Self {
        Palette::from_preset("system", true)
    }
}

impl Palette {
    pub fn from_preset(id: &str, dark: bool) -> Self {
        let (bg, fg, accent) = preset_colors(id, dark);
        let white = [255, 255, 255, 255];
        let black = [0, 0, 0, 255];
        let glass = if dark { mix(bg, white, 0.10) } else { mix(bg, white, 0.6) };
        let blob_b = if id == "system" {
            if dark { theme::hex(0xd946ef) } else { theme::hex(0xf0abfc) }
        } else {
            mix(accent, if dark { black } else { white }, 0.15)
        };
        Palette {
            background: bg,
            text: fg,
            muted: mix(fg, bg, 0.45),
            accent,
            glass_tint: glass,
            sidebar_tint: glass,
            composer_tint: if dark { mix(bg, white, 0.14) } else { mix(bg, white, 0.75) },
            topbar_tint: glass,
            user_bubble: mix(accent, bg, 0.55),
            agent_bubble: if dark { mix(bg, white, 0.08) } else { mix(bg, black, 0.04) },
            button_bg: if dark { mix(bg, white, 0.16) } else { mix(bg, black, 0.07) },
            button_text: fg,
            send_bg: if dark { mix(bg, white, 0.22) } else { mix(bg, black, 0.12) },
            blob_a: accent,
            blob_b,
            blob_c: if dark { theme::hex(0x0ea5e9) } else { theme::hex(0x7dd3fc) },
        }
    }
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Glass {
    pub enabled: bool,
    pub opacity: f32,
    pub blur: f32,
    pub radius: f32,
    pub shine: f32,
    pub shadow: f32,
    pub border: f32,
    pub gap: f32,
}

impl Default for Glass {
    fn default() -> Self {
        Glass { enabled: true, opacity: 0.42, blur: 22.0, radius: 18.0, shine: 0.55, shadow: 0.5, border: 1.0, gap: 8.0 }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub enum WallKind {
    Solid,
    Blobs,
    Image,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Wallpaper {
    pub kind: WallKind,
    pub path: String,
    pub dim: f32,
    pub blob_strength: f32,
    pub blob_speed: f32,
    pub blob_size: f32,
    /// Windows system backdrop behind the whole window: 0 none, 2 Mica, 3 Acrylic, 4 Tabbed
    /// (DWMWA_SYSTEMBACKDROP_TYPE = 38, as the original sets it at 0x143387184 / 0x143a296f0).
    pub system_backdrop: u32,
}

impl Default for Wallpaper {
    fn default() -> Self {
        Wallpaper { kind: WallKind::Blobs, path: String::new(), dim: 0.25, blob_strength: 0.32, blob_speed: 0.35, blob_size: 1.0, system_backdrop: 0 }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub enum Anim {
    None,
    Bob,
    Float,
    Bounce,
    Spin,
    Wiggle,
    Pulse,
}

pub const ANIMS: &[(Anim, &str)] = &[
    (Anim::None, "Quieto"),
    (Anim::Bob, "Flotar arriba/abajo"),
    (Anim::Float, "Deriva suave"),
    (Anim::Bounce, "Rebotar"),
    (Anim::Spin, "Girar"),
    (Anim::Wiggle, "Balancear"),
    (Anim::Pulse, "Latir"),
];

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Sticker {
    pub id: u64,
    pub name: String,
    pub path: String,
    /// Centre as a fraction of the window.
    pub pos: [f32; 2],
    pub size: f32,
    pub anim: Anim,
    pub speed: f32,
    pub amount: f32,
    pub front: bool,
    pub opacity: f32,
    pub flip: bool,
    pub rotation: f32,
    pub visible: bool,
}

impl Default for Sticker {
    fn default() -> Self {
        Sticker {
            id: 0,
            name: "Personaje".into(),
            path: String::new(),
            pos: [0.82, 0.72],
            size: 180.0,
            anim: Anim::Bob,
            speed: 1.0,
            amount: 1.0,
            front: true,
            opacity: 1.0,
            flip: false,
            rotation: 0.0,
            visible: true,
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub enum Shape {
    Round,
    Pill,
    Square,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct ButtonCfg {
    pub visible: bool,
    pub icon: String,
    pub label: String,
    pub image: String,
    pub bg: Option<[u8; 4]>,
    pub fg: Option<[u8; 4]>,
    pub shape: Shape,
    pub size: f32,
    pub glass: bool,
}

impl Default for ButtonCfg {
    fn default() -> Self {
        ButtonCfg { visible: true, icon: String::new(), label: String::new(), image: String::new(), bg: None, fg: None, shape: Shape::Square, size: 28.0, glass: false }
    }
}

/// id, description, default icon, default label, default shape, default size
pub const BUTTONS: &[(&str, &str, &str, &str, Shape, f32)] = &[
    ("toggle_sidebar", "Mostrar/ocultar barra lateral", "◧", "", Shape::Square, 26.0),
    ("search", "Buscar", "🔍", "Buscar", Shape::Square, 26.0),
    ("add_project", "Agregar proyecto", "🗁", "", Shape::Square, 26.0),
    ("new_thread", "Nuevo hilo", "✏", "", Shape::Square, 26.0),
    ("settings", "Ajustes", "⚙", "", Shape::Square, 28.0),
    ("customize", "Personalizar", "🎨", "", Shape::Square, 28.0),
    ("edit_mode", "Modo edición", "✋", "", Shape::Square, 28.0),
    ("stats", "Estadísticas", "📊", "", Shape::Square, 28.0),
    ("files_panel", "Panel de archivos", "◨", "", Shape::Square, 26.0),
    ("terminal", "Terminal", "⬓", "", Shape::Square, 26.0),
    ("notes", "Notas", "🗒", "", Shape::Square, 26.0),
    ("changes", "Cambios del proyecto (git)", "±", "", Shape::Square, 26.0),
    ("attach", "Adjuntar", "📎", "", Shape::Round, 28.0),
    ("model", "Modelo", "✳", "", Shape::Pill, 28.0),
    ("mic", "Micrófono", "🎤", "", Shape::Round, 28.0),
    ("send", "Enviar", "⬆", "", Shape::Round, 32.0),
    ("access", "Acceso", "🔓", "", Shape::Pill, 24.0),
];

pub fn default_buttons() -> BTreeMap<String, ButtonCfg> {
    BUTTONS
        .iter()
        .map(|(id, _, icon, label, shape, size)| {
            (
                id.to_string(),
                ButtonCfg { icon: icon.to_string(), label: label.to_string(), shape: *shape, size: *size, ..Default::default() },
            )
        })
        .collect()
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Sections {
    pub app_name: String,
    pub sidebar: bool,
    pub topbar: bool,
    pub terminal: bool,
    pub right_panel: bool,
    pub right_tab: u8,
    pub sidebar_width: f32,
    pub composer_width: f32,
    pub ui_scale: f32,
    pub empty_title: String,
    pub placeholder: String,
    pub empty_image: String,
    pub empty_image_size: f32,
    pub sidebar_banner: String,
    pub banner_height: f32,
    pub composer_image: String,
    pub floating_panels: bool,
    pub notes: String,
}

impl Default for Sections {
    fn default() -> Self {
        Sections {
            app_name: "Glass Code".into(),
            sidebar: true,
            topbar: true,
            terminal: false,
            right_panel: false,
            right_tab: 0,
            sidebar_width: 256.0,
            composer_width: 736.0,
            ui_scale: 1.0,
            empty_title: "¿En qué trabajamos?".into(),
            placeholder: "Pregunta lo que quieras. @ archivos, / comandos".into(),
            empty_image: String::new(),
            empty_image_size: 120.0,
            sidebar_banner: String::new(),
            banner_height: 110.0,
            composer_image: String::new(),
            floating_panels: true,
            notes: String::new(),
        }
    }
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub enum Provider {
    Claude,
    Codex,
    Local,
    Custom,
}

#[derive(Clone, Copy, Serialize, Deserialize, PartialEq, Debug)]
pub enum LocalKind {
    /// Ollama's own API (/api/chat, /api/tags)
    Ollama,
    /// OpenAI-compatible servers: LM Studio, llama.cpp server, vLLM, Jan… (/v1/chat/completions)
    OpenAi,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Agent {
    /// Claude Code command. None until first start, then auto-detected.
    pub command: Option<String>,
    pub provider: Provider,
    pub model: usize,
    pub effort: usize,
    pub full_access: bool,
    pub codex_command: String,
    pub custom_command: String,
    pub local_kind: LocalKind,
    pub local_url: String,
    pub local_model: String,
    pub local_models: Vec<String>,
    pub local_system: String,
    pub temperature: f32,
}

impl Default for Agent {
    fn default() -> Self {
        Agent {
            command: None,
            provider: Provider::Claude,
            model: 0,
            effort: 1,
            full_access: true,
            codex_command: "codex exec --skip-git-repo-check {access} -".into(),
            custom_command: String::new(),
            local_kind: LocalKind::Ollama,
            local_url: "http://localhost:11434".into(),
            local_model: String::new(),
            local_models: Vec::new(),
            local_system: "Eres un asistente de programación útil. Responde en el idioma del usuario.".into(),
            temperature: 0.7,
        }
    }
}

impl Agent {
    /// Short label for the composer's model button.
    pub fn label(&self) -> String {
        match self.provider {
            Provider::Claude => format!("{} {}", MODELS.get(self.model).map(|m| m.0).unwrap_or("Opus 5.5"), EFFORTS[self.effort.min(2)]),
            Provider::Codex => "Codex".into(),
            Provider::Local => {
                if self.local_model.is_empty() { "Modelo local".into() } else { format!("🖥 {}", self.local_model) }
            }
            Provider::Custom => "Personalizado".into(),
        }
    }
}

pub const MODELS: &[(&str, &str)] = &[
    ("Opus 5.5", "claude-opus-5-5"),
    ("Sonnet 5.5", "claude-sonnet-5-5"),
    ("Haiku 5.5", "claude-haiku-5-5"),
    ("Fable 5.2", "claude-fable-5-2"),
];
pub const EFFORTS: &[&str] = &["Baja", "Media", "Alta"];

#[derive(Clone, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Config {
    pub preset: String,
    pub dark: bool,
    pub palette: Palette,
    pub glass: Glass,
    pub wallpaper: Wallpaper,
    pub stickers: Vec<Sticker>,
    pub buttons: BTreeMap<String, ButtonCfg>,
    pub sections: Sections,
    pub agent: Agent,
    pub font_size: f32,
    pub next_id: u64,
}

impl Default for Config {
    fn default() -> Self {
        Config {
            preset: "system".into(),
            dark: true,
            palette: Palette::default(),
            glass: Glass::default(),
            wallpaper: Wallpaper::default(),
            stickers: Vec::new(),
            buttons: default_buttons(),
            sections: Sections::default(),
            agent: Agent::default(),
            font_size: 14.0,
            next_id: 1,
        }
    }
}

impl Config {
    pub fn path() -> PathBuf {
        data_dir().join("config.json")
    }
    pub fn load() -> Self {
        let mut c: Config = std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default();
        // add any buttons that are new since the file was saved
        for (k, v) in default_buttons() {
            c.buttons.entry(k).or_insert(v);
        }
        c
    }
    pub fn button(&self, id: &str) -> ButtonCfg {
        self.buttons.get(id).cloned().unwrap_or_default()
    }
}

// ---------- threads ----------

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Message {
    pub user: bool,
    pub text: String,
    #[serde(default)]
    pub error: bool,
    /// Which model answered (agent messages).
    #[serde(default)]
    pub model: String,
}

#[derive(Clone, Serialize, Deserialize, PartialEq)]
pub struct Thread {
    pub id: u64,
    pub title: String,
    pub project: Option<String>,
    pub messages: Vec<Message>,
    #[serde(default)]
    pub pinned: bool,
}

#[derive(Clone, Serialize, Deserialize, PartialEq, Default)]
#[serde(default)]
pub struct Data {
    pub projects: Vec<String>,
    pub threads: Vec<Thread>,
    pub next_id: u64,
}

impl Data {
    pub fn path() -> PathBuf {
        data_dir().join("threads.json")
    }
    pub fn load() -> Self {
        std::fs::read_to_string(Self::path())
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_default()
    }
}
