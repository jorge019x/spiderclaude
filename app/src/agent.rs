//! Runs the coding agent, local models, terminal commands and git queries in the background.

use crate::config::LocalKind;
use std::io::{BufRead, BufReader, Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::Sender;
use std::sync::{Arc, Mutex};

pub enum Event {
    AgentText(u64, String),
    AgentDone(u64, Option<String>),
    TermText(String),
    TermDone(Option<i32>),
    LocalModels(Result<Vec<String>, String>),
    Git { project: String, branch: String, status: String, diff: String },
}

/// One running job: a child process and/or a cancel flag.
#[derive(Default)]
pub struct Job {
    pub child: Mutex<Option<Child>>,
    pub cancel: AtomicBool,
}

pub type Slot = Arc<Job>;

fn no_window(c: &mut Command) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        c.creation_flags(0x0800_0000);
    }
    #[cfg(not(windows))]
    let _ = c;
}

fn shell(cmdline: &str) -> Command {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        let mut c = Command::new("cmd");
        c.arg("/C").raw_arg(cmdline);
        no_window(&mut c);
        c
    }
    #[cfg(not(windows))]
    {
        let mut c = Command::new("sh");
        c.arg("-c").arg(cmdline);
        c
    }
}

fn on_path(name: &str) -> bool {
    let mut c = Command::new(if cfg!(windows) { "where" } else { "which" });
    c.arg(name).stdout(Stdio::null()).stderr(Stdio::null());
    no_window(&mut c);
    c.status().map(|s| s.success()).unwrap_or(false)
}

/// Looks for the `claude` command line on PATH.
pub fn detect_agent() -> String {
    if on_path("claude") { "claude -p --model {model} --effort {effort} {access}".into() } else { String::new() }
}

pub fn has_codex() -> bool {
    on_path("codex")
}

pub fn run_agent(cmdline: String, prompt: String, cwd: Option<PathBuf>, tid: u64, tx: Sender<Event>, slot: Slot, ctx: egui::Context) {
    std::thread::spawn(move || {
        let mut c = shell(&cmdline);
        c.stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped());
        if let Some(d) = cwd.filter(|d| d.is_dir()) {
            c.current_dir(d);
        }
        let mut child = match c.spawn() {
            Ok(ch) => ch,
            Err(e) => {
                let _ = tx.send(Event::AgentDone(tid, Some(format!("No se pudo iniciar el agente: {e}"))));
                ctx.request_repaint();
                return;
            }
        };
        if let Some(mut si) = child.stdin.take() {
            let _ = si.write_all(prompt.as_bytes());
        }
        let out = child.stdout.take();
        let mut err = child.stderr.take();
        *slot.child.lock().unwrap() = Some(child);
        let err_thread = std::thread::spawn(move || {
            let mut s = String::new();
            if let Some(e) = err.as_mut() {
                let _ = e.read_to_string(&mut s);
            }
            s
        });
        if let Some(out) = out {
            for line in BufReader::new(out).lines() {
                let Ok(line) = line else { break };
                let _ = tx.send(Event::AgentText(tid, line + "\n"));
                ctx.request_repaint();
            }
        }
        let stderr = err_thread.join().unwrap_or_default();
        let status = slot.child.lock().unwrap().take().and_then(|mut ch| ch.wait().ok());
        let err = if slot.cancel.load(Ordering::Relaxed) {
            Some("Detenido".into())
        } else {
            match status {
                Some(s) if s.success() => None,
                Some(s) => Some(if stderr.trim().is_empty() { format!("El agente terminó con código {:?}", s.code()) } else { stderr.trim().to_string() }),
                None => Some("Detenido".into()),
            }
        };
        let _ = tx.send(Event::AgentDone(tid, err));
        ctx.request_repaint();
    });
}

fn http() -> ureq::Agent {
    ureq::AgentBuilder::new().timeout_connect(std::time::Duration::from_secs(4)).timeout_read(std::time::Duration::from_secs(600)).build()
}

/// Base URL without a trailing slash; OpenAI-compatible bases end in /v1.
fn base(kind: LocalKind, url: &str) -> String {
    let u = url.trim().trim_end_matches('/').to_string();
    match kind {
        LocalKind::Ollama => u,
        LocalKind::OpenAi => {
            if u.ends_with("/v1") { u } else { format!("{u}/v1") }
        }
    }
}

fn http_err(e: ureq::Error, url: &str) -> String {
    match e {
        ureq::Error::Status(code, r) => format!("El servidor local respondió {code}: {}", r.into_string().unwrap_or_default().chars().take(300).collect::<String>()),
        ureq::Error::Transport(t) => format!("No pude conectar con {url} ({t}). ¿Está abierto Ollama o LM Studio?"),
    }
}

pub fn list_local_models(kind: LocalKind, url: String, tx: Sender<Event>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let b = base(kind, &url);
        let endpoint = match kind {
            LocalKind::Ollama => format!("{b}/api/tags"),
            LocalKind::OpenAi => format!("{b}/models"),
        };
        let res = http().get(&endpoint).call().map_err(|e| http_err(e, &url)).and_then(|r| r.into_json::<serde_json::Value>().map_err(|e| e.to_string())).map(|v| {
            let (list, key) = match kind {
                LocalKind::Ollama => (v["models"].clone(), "name"),
                LocalKind::OpenAi => (v["data"].clone(), "id"),
            };
            let mut out: Vec<String> = list.as_array().map(|a| a.iter().filter_map(|m| m[key].as_str().map(String::from)).collect()).unwrap_or_default();
            out.sort();
            out
        });
        let _ = tx.send(Event::LocalModels(res));
        ctx.request_repaint();
    });
}

/// Streams a chat answer from a local model server. `messages` are (role, content).
#[allow(clippy::too_many_arguments)]
pub fn run_local(kind: LocalKind, url: String, model: String, temperature: f32, messages: Vec<(String, String)>, tid: u64, tx: Sender<Event>, slot: Slot, ctx: egui::Context) {
    std::thread::spawn(move || {
        let b = base(kind, &url);
        let msgs: Vec<serde_json::Value> = messages.iter().map(|(r, c)| serde_json::json!({"role": r, "content": c})).collect();
        let (endpoint, body) = match kind {
            LocalKind::Ollama => (format!("{b}/api/chat"), serde_json::json!({"model": model, "messages": msgs, "stream": true, "options": {"temperature": temperature}})),
            LocalKind::OpenAi => (format!("{b}/chat/completions"), serde_json::json!({"model": model, "messages": msgs, "stream": true, "temperature": temperature})),
        };
        let resp = match http().post(&endpoint).send_json(body) {
            Ok(r) => r,
            Err(e) => {
                let _ = tx.send(Event::AgentDone(tid, Some(http_err(e, &url))));
                ctx.request_repaint();
                return;
            }
        };
        let reader = BufReader::new(resp.into_reader());
        let mut err = None;
        for line in reader.lines() {
            if slot.cancel.load(Ordering::Relaxed) {
                err = Some("Detenido".to_string());
                break;
            }
            let Ok(line) = line else { break };
            let line = line.trim();
            if line.is_empty() {
                continue;
            }
            let json = match kind {
                LocalKind::Ollama => line,
                LocalKind::OpenAi => {
                    let Some(d) = line.strip_prefix("data:") else { continue };
                    let d = d.trim();
                    if d == "[DONE]" {
                        break;
                    }
                    d
                }
            };
            let Ok(v) = serde_json::from_str::<serde_json::Value>(json) else { continue };
            if let Some(e) = v["error"].as_str().or(v["error"]["message"].as_str()) {
                err = Some(e.to_string());
                break;
            }
            let piece = match kind {
                LocalKind::Ollama => v["message"]["content"].as_str(),
                LocalKind::OpenAi => v["choices"][0]["delta"]["content"].as_str(),
            };
            if let Some(p) = piece {
                if !p.is_empty() {
                    let _ = tx.send(Event::AgentText(tid, p.to_string()));
                    ctx.request_repaint();
                }
            }
            if kind == LocalKind::Ollama && v["done"].as_bool() == Some(true) {
                break;
            }
        }
        let _ = tx.send(Event::AgentDone(tid, err));
        ctx.request_repaint();
    });
}

pub fn run_terminal(cmdline: String, cwd: Option<PathBuf>, tx: Sender<Event>, slot: Slot, ctx: egui::Context) {
    std::thread::spawn(move || {
        let mut c = shell(&cmdline);
        c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
        if let Some(d) = cwd.filter(|d| d.is_dir()) {
            c.current_dir(d);
        }
        let mut child = match c.spawn() {
            Ok(ch) => ch,
            Err(e) => {
                let _ = tx.send(Event::TermText(format!("error: {e}\n")));
                let _ = tx.send(Event::TermDone(None));
                ctx.request_repaint();
                return;
            }
        };
        let out = child.stdout.take();
        let err = child.stderr.take();
        *slot.child.lock().unwrap() = Some(child);
        let tx2 = tx.clone();
        let ctx2 = ctx.clone();
        let et = std::thread::spawn(move || {
            if let Some(e) = err {
                for line in BufReader::new(e).lines().map_while(Result::ok) {
                    let _ = tx2.send(Event::TermText(line + "\n"));
                    ctx2.request_repaint();
                }
            }
        });
        if let Some(o) = out {
            for line in BufReader::new(o).lines().map_while(Result::ok) {
                let _ = tx.send(Event::TermText(line + "\n"));
                ctx.request_repaint();
            }
        }
        let _ = et.join();
        let code = slot.child.lock().unwrap().take().and_then(|mut ch| ch.wait().ok()).and_then(|s| s.code());
        let _ = tx.send(Event::TermDone(code));
        ctx.request_repaint();
    });
}

fn git(project: &str, args: &[&str]) -> String {
    let mut c = Command::new("git");
    c.arg("-C").arg(project).args(args).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    no_window(&mut c);
    c.output().ok().filter(|o| o.status.success()).map(|o| String::from_utf8_lossy(&o.stdout).to_string()).unwrap_or_default()
}

/// Branch, short status and diff of a project folder (empty when it isn't a git repository).
pub fn git_info(project: String, tx: Sender<Event>, ctx: egui::Context) {
    std::thread::spawn(move || {
        let branch = git(&project, &["rev-parse", "--abbrev-ref", "HEAD"]).trim().to_string();
        let (status, diff) = if branch.is_empty() {
            (String::new(), String::new())
        } else {
            let mut d = git(&project, &["diff", "--no-color", "HEAD"]);
            if d.len() > 300_000 {
                let mut cut = 300_000;
                while !d.is_char_boundary(cut) {
                    cut -= 1;
                }
                d.truncate(cut);
                d.push_str("\n… (diferencias recortadas)\n");
            }
            (git(&project, &["status", "--short"]), d)
        };
        let _ = tx.send(Event::Git { project, branch, status, diff });
        ctx.request_repaint();
    });
}

pub fn stop(slot: &Slot) {
    slot.cancel.store(true, Ordering::Relaxed);
    if let Some(ch) = slot.child.lock().unwrap().as_mut() {
        let _ = ch.kill();
    }
}
