//! vinds-3d-graph: a command driven 3D graphing application.

#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod app;
mod commands;
mod doc;
mod expr;
mod geom;
mod i18n;
mod lexer;
mod mdview;
mod render;
mod scene;

use std::path::PathBuf;

use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{self, Align2, Color32, FontId, Key, Modifiers, Pos2, Rect, RichText, Vec2};

/// Window / taskbar icon, generated from `favicon.png` (root, 64x64 RGBA).
const ICON_RGBA: &[u8] = include_bytes!("../assets/icon_rgba.bin");
const ICON_SIZE: u32 = 64;

/// Startup log next to the executable (falls back to %TEMP% when the program
/// folder is not writable). It is rewritten on every start.
fn log_path() -> PathBuf {
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            let p = dir.join("startup.log");
            if std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&p)
                .is_ok()
            {
                return p;
            }
        }
    }
    std::env::temp_dir().join("vinds-3d-graph-startup.log")
}

fn log_line(msg: &str) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path())
    {
        let _ = writeln!(f, "{}", msg);
    }
}

fn log_start() {
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(log_path())
    {
        use std::io::Write;
        let _ = writeln!(
            f,
            "vinds-3d-graph {} starting ({:?})",
            env!("CARGO_PKG_VERSION"),
            std::env::current_exe()
        );
    }
}

/// Shows a native message box so that startup errors are never silent
/// (`windows_subsystem = "windows"` hides stderr).
fn show_message(text: &str) {
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::ffi::OsStrExt;
        extern "system" {
            fn MessageBoxW(
                hwnd: *mut core::ffi::c_void,
                text: *const u16,
                caption: *const u16,
                utype: u32,
            ) -> i32;
        }
        let wide = |s: &str| -> Vec<u16> {
            std::ffi::OsStr::new(s)
                .encode_wide()
                .chain(std::iter::once(0))
                .collect()
        };
        let t = wide(text);
        let c = wide("vinds-3d-graph");
        unsafe {
            MessageBoxW(std::ptr::null_mut(), t.as_ptr(), c.as_ptr(), 0x10);
        }
    }
    #[cfg(not(target_os = "windows"))]
    {
        eprintln!("{text}");
    }
}

#[cfg(target_os = "android")]
include!(concat!(env!("OUT_DIR"), "/android_assets.rs"));

/// Android entry point (the desktop `main` is not used on Android).
#[cfg(target_os = "android")]
#[no_mangle]
fn android_main(app: android_activity::AndroidApp) {
    let dir = app
        .internal_data_path()
        .map(|p| p.to_path_buf())
        .or_else(|| app.external_data_path().map(|p| p.to_path_buf()))
        .unwrap_or_else(|| std::path::PathBuf::from("/data/data/top.vinds.graph3d/files"));
    {
        let _ = std::fs::create_dir_all(&dir);
        crate::doc::set_resource_dir(dir.clone());
        for (rel, bytes) in ANDROID_ASSETS {
            let path = dir.join(rel);
            if !path.exists() {
                if let Some(parent) = path.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                let _ = std::fs::write(&path, bytes);
            }
        }
    }
    let options = eframe::NativeOptions {
        android_app: Some(app),
        ..Default::default()
    };
    let _ = eframe::run_native(
        "vinds-3d-graph",
        options,
        Box::new(|cc| Ok(Box::new(VindsApp::new(cc, None, None)))),
    );
}

fn main() -> eframe::Result<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if let Some(pos) = args.iter().position(|a| a == "--exec") {
        run_exec(&args, pos);
        return Ok(());
    }

    log_start();
    std::panic::set_hook(Box::new(|info| {
        let msg = format!("panic: {info}");
        log_line(&msg);
        show_message(&format!("程序发生错误:\n{info}"));
    }));

    let arg = std::env::args().nth(1);
    let path: Option<PathBuf> = arg.as_ref().and_then(|a| {
        let p = PathBuf::from(a);
        if p.extension()
            .map(|e| e.eq_ignore_ascii_case("vinds3d"))
            .unwrap_or(false)
        {
            Some(p)
        } else {
            None
        }
    });

    let native_options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_inner_size([1280.0, 820.0])
            .with_min_inner_size([900.0, 600.0])
            .with_icon(std::sync::Arc::new(egui::IconData {
                rgba: ICON_RGBA.to_vec(),
                width: ICON_SIZE,
                height: ICON_SIZE,
            }))
            .with_title("vinds-3d-graph"),
        ..Default::default()
    };

    let result = eframe::run_native(
        "vinds-3d-graph",
        native_options,
        Box::new(move |cc| Ok(Box::new(VindsApp::new(cc, path.clone(), arg.clone())))),
    );
    if let Err(err) = result {
        let text = format!(
            "无法创建窗口或初始化 OpenGL:\n{err}\n\n\
             本程序需要 OpenGL 3.3 或更高版本。\n\
             - 如果这是虚拟机：请安装 VMware Tools，并在虚拟机设置中开启 3D 加速；\n\
             - 或者更新显卡驱动程序；\n\
             详细信息见同目录下的 startup.log。"
        );
        log_line(&text);
        show_message(&text);
    }
    Ok(())
}

fn run_exec(args: &[String], pos: usize) {
    let dump = args.iter().any(|a| a == "--dump-doc");
    let file = args[..pos]
        .iter()
        .find(|a| a.to_lowercase().ends_with(".vinds3d"))
        .map(PathBuf::from);
    let cmds: Vec<&String> = args[pos + 1..]
        .iter()
        .filter(|a| !a.starts_with("--"))
        .collect();
    let mut app = app::App::new_headless(file);
    let mut seen = 0usize;
    for cmd in cmds {
        app.exec_line(cmd);
        while seen < app.log.len() {
            let m = &app.log[seen];
            match m.level {
                app::Level::Echo => println!("{}", m.text),
                app::Level::Info => println!("[INFO] {}", m.text),
                app::Level::Warn => println!("[WARN] {}", m.text),
                app::Level::Error => println!("[ERROR] {}", m.text),
            }
            seen += 1;
        }
    }
    let mut counts = std::collections::BTreeMap::new();
    for it in &app.scene.items {
        let k = match &it.geom {
            scene::Geom::Point { .. } => "point",
            scene::Geom::Line(_) => "line",
            scene::Geom::Plane { .. } => "plane",
            scene::Geom::Circle(_) => "circle",
            scene::Geom::Ball(_) => "ball",
            scene::Geom::Cylinder(_) => "cylinder",
            scene::Geom::Cone(_) => "cone",
            scene::Geom::Surface { .. } => "surface",
            scene::Geom::Polygon { .. } => "polygon",
            scene::Geom::Vector(_, _) => "vector",
        };
        *counts.entry(k).or_insert(0) += 1;
    }
    println!("scene: {:?}", counts);
    for it in &app.scene.items {
        let name = it.name.clone().unwrap_or_default();
        match &it.geom {
            scene::Geom::Point { p, .. } => {
                println!("  point {} = ({}, {}, {})", name, p.x, p.y, p.z)
            }
            scene::Geom::Line(l) => println!(
                "  line {} p=({},{},{}) d=({},{},{}) t=({},{})",
                name, l.p.x, l.p.y, l.p.z, l.dir.x, l.dir.y, l.dir.z, l.t.0, l.t.1
            ),
            scene::Geom::Plane { pl, .. } => {
                println!("  plane {} n=({},{},{}) d={}", name, pl.n.x, pl.n.y, pl.n.z, pl.d)
            }
            scene::Geom::Circle(c) => println!(
                "  circle {} c=({},{},{}) r={} n=({},{},{}) u=({},{},{}) sweep={}",
                name, c.c.x, c.c.y, c.c.z, c.r, c.n.x, c.n.y, c.n.z, c.u.x, c.u.y, c.u.z, c.sweep
            ),
            scene::Geom::Ball(b) => {
                println!("  ball {} c=({},{},{}) r={}", name, b.c.x, b.c.y, b.c.z, b.r)
            }
            scene::Geom::Surface { span, grid, .. } => {
                let mut mn = (f64::INFINITY, f64::INFINITY, f64::INFINITY);
                let mut mx = (f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
                let mut cnt = 0usize;
                for row in grid {
                    for p in row.iter().flatten() {
                        mn.0 = mn.0.min(p.x);
                        mn.1 = mn.1.min(p.y);
                        mn.2 = mn.2.min(p.z);
                        mx.0 = mx.0.max(p.x);
                        mx.1 = mx.1.max(p.y);
                        mx.2 = mx.2.max(p.z);
                        cnt += 1;
                    }
                }
                println!(
                    "  surface {} span={} pts={} min=({:.3},{:.3},{:.3}) max=({:.3},{:.3},{:.3})",
                    name, span, cnt, mn.0, mn.1, mn.2, mx.0, mx.1, mx.2
                )
            }
            scene::Geom::Cylinder(c) => println!(
                "  cylinder {} base=({},{},{}) top=({},{},{}) r={}",
                name, c.base.x, c.base.y, c.base.z, c.top.x, c.top.y, c.top.z, c.r
            ),
            scene::Geom::Cone(c) => println!(
                "  cone {} base=({},{},{}) apex=({},{},{}) r={}",
                name, c.base.x, c.base.y, c.base.z, c.apex.x, c.apex.y, c.apex.z, c.r
            ),
            scene::Geom::Polygon { pts, .. } => {
                println!("  polygon {} vertices={}", name, pts.len())
            }
            scene::Geom::Vector(v, _) => {
                println!("  vector {} = ({},{},{})", name, v.x, v.y, v.z)
            }
        }
    }
    println!(
        "camera yaw={} pitch={} zoom={} center=({},{},{})",
        app.camera.yaw,
        app.camera.pitch,
        app.camera.zoom,
        app.camera.center.x,
        app.camera.center.y,
        app.camera.center.z
    );
    if dump {
        println!(
            "{}",
            serde_json::to_string_pretty(&app.doc.to_json()).unwrap_or_default()
        );
    }
}

fn install_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();
    let mut candidates: Vec<String> = Vec::new();
    let bundled = crate::doc::resource_dir().join("fonts").join("cjk.otf");
    candidates.push(bundled.to_string_lossy().to_string());
    #[cfg(not(target_os = "android"))]
    candidates.extend(
        [
            "C:/Windows/Fonts/Deng.ttf",
            "C:/Windows/Fonts/simhei.ttf",
            "C:/Windows/Fonts/simkai.ttf",
            "C:/Windows/Fonts/simfang.ttf",
            "C:/Windows/Fonts/msyh.ttf",
            "C:/Windows/Fonts/simsunb.ttf",
        ]
        .iter()
        .map(|s| s.to_string()),
    );
    for path in candidates {
        if let Ok(bytes) = std::fs::read(&path) {
            fonts
                .font_data
                .insert("cjk".to_owned(), egui::FontData::from_owned(bytes).into());
            if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Proportional) {
                fam.insert(0, "cjk".to_owned());
            }
            if let Some(fam) = fonts.families.get_mut(&egui::FontFamily::Monospace) {
                fam.push("cjk".to_owned());
            }
            break;
        }
    }
    ctx.set_fonts(fonts);
}

struct VindsApp {
    app: app::App,
    focus_input: bool,
    input_focus: bool,
    vkb: bool,
    vkb_submit: bool,
    vkb_tab: bool,
    history: Vec<String>,
    history_pos: usize,
    draft: String,
    suggestions: Vec<(String, String)>,
    suggestion_index: usize,
    cursor_end: bool,
    /// Persistent syntax hint while arguments are typed: (syntax, filled slots, pipe typed)
    syntax_hint: Option<(String, Vec<String>)>,
}

impl VindsApp {
    fn new(cc: &eframe::CreationContext, path: Option<PathBuf>, raw: Option<String>) -> Self {
        install_fonts(&cc.egui_ctx);
        #[cfg(target_os = "android")]
        log_line(&format!("resource dir: {}", crate::doc::resource_dir().display()));
        if let Some(gl) = &cc.gl {
            use eframe::glow::HasContext;
            let version = unsafe { gl.get_parameter_string(eframe::glow::VERSION) };
            let renderer = unsafe { gl.get_parameter_string(eframe::glow::RENDERER) };
            log_line(&format!("OpenGL: {} / {}", version, renderer));
        }
        let mut app = app::App::new(path);
        #[cfg(target_os = "android")]
        app.info(format!("资源: {}", crate::doc::resource_dir().display()));
        if let Some(a) = raw {
            if !a.trim().is_empty() && app.path.is_none() {
                let msg = app.t("err.open_extension");
                app.error(msg);
            }
        }
        app.apply_theme(&cc.egui_ctx);
        VindsApp {
            app,
            focus_input: true,
            input_focus: false,
            vkb: false,
            vkb_submit: false,
            vkb_tab: false,
            history: Vec::new(),
            history_pos: 0,
            draft: String::new(),
            suggestions: Vec::new(),
            suggestion_index: 0,
            cursor_end: false,
            syntax_hint: None,
        }
    }

    fn update_suggestions(&mut self) {
        let text = self.app.input.clone();
        self.syntax_hint = syntax_hint_for(&text);
        if text.trim().is_empty() {
            self.suggestions.clear();
            self.suggestion_index = 0;
            return;
        }
        let (_, prefix, index) = token_prefix(&text);
        let mut list = if index == 0 {
            commands::completion_candidates(&prefix)
        } else {
            self.name_candidates(&prefix)
        };
        list.truncate(8);
        self.suggestions = list;
        if self.suggestion_index >= self.suggestions.len() {
            self.suggestion_index = 0;
        }
    }

    fn name_candidates(&self, prefix: &str) -> Vec<(String, String)> {
        let mut out: Vec<(String, String)> = Vec::new();
        let mut push = |name: &str, kind: &str| {
            if name.starts_with(prefix) {
                out.push((name.to_string(), kind.to_string()));
            }
        };
        let d = &self.app.doc;
        for (n, _) in &d.point.named {
            push(n, "point");
        }
        for (n, _) in &d.line.named {
            push(n, "line");
        }
        for (n, _) in &d.plane.named {
            push(n, "plane");
        }
        for (n, _) in &d.polygon.named {
            push(n, "polygon");
        }
        for (n, _) in &d.arc.named {
            push(n, "arc");
        }
        for (n, _) in &d.ball.named {
            push(n, "ball");
        }
        for (n, _) in &d.cylinder.named {
            push(n, "cylinder");
        }
        for (n, _) in &d.cone.named {
            push(n, "cone");
        }
        for (n, _) in &d.function.named {
            push(n, "function");
        }
        for (n, _) in &d.range.named {
            push(n, "range");
        }
        for (n, _) in &d.vector.named {
            push(n, "vector");
        }
        for (n, _) in &d.variable.named {
            push(n, "variable");
        }
        for (k, _) in &d.def {
            if let Some(head) = k.split_whitespace().next() {
                push(head, "defined");
            }
        }
        for key in [
            "Oxy", "Oyz", "Ozx", "segment", "ray", "line", "s", "l", "r", "true", "false", "f32",
            "f64",
        ] {
            push(key, "keyword");
        }
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out.dedup_by(|a, b| a.0 == b.0);
        out
    }

    fn apply_completion(&mut self, name: &str) {
        let text = self.app.input.clone();
        let (start, _, _) = token_prefix(&text);
        self.app.input = format!("{}{}", &text[..start], name);
        self.focus_input = true;
        self.cursor_end = true;
    }

    fn complete(&mut self) {
        if self.suggestions.is_empty() {
            return;
        }
        let text = self.app.input.clone();
        let (_, prefix, _) = token_prefix(&text);
        let mut list: Vec<(String, String)> = self
            .suggestions
            .iter()
            .filter(|(n, _)| n.as_str() != prefix)
            .cloned()
            .collect();
        if list.is_empty() {
            list = self.suggestions.clone();
        }
        if list.len() == 1 {
            let name = list[0].0.clone();
            self.apply_completion(&name);
            return;
        }
        let lcp = common_prefix(list.iter().map(|(n, _)| n.as_str()));
        if lcp.len() > prefix.len() {
            self.apply_completion(&lcp);
            return;
        }
        self.suggestion_index = self.suggestion_index % list.len();
        let name = list[self.suggestion_index].0.clone();
        self.suggestion_index = (self.suggestion_index + 1) % list.len();
        self.apply_completion(&name);
    }

    fn submit_command(&mut self, line: &str) {
        let line = line.trim().to_string();
        if line.is_empty() {
            return;
        }
        self.history.push(line.clone());
        if self.history.len() > 200 {
            self.history.remove(0);
        }
        self.history_pos = self.history.len();
        self.draft.clear();
        self.app.input.clear();
        self.focus_input = true;
        self.app.exec_line(&line);
    }

    fn history_up(&mut self) {
        if self.history.is_empty() {
            return;
        }
        if self.history_pos == self.history.len() {
            self.draft = self.app.input.clone();
        }
        if self.history_pos > 0 {
            self.history_pos -= 1;
            self.app.input = self.history[self.history_pos].clone();
        }
        self.focus_input = true;
    }

    fn history_down(&mut self) {
        if self.history_pos < self.history.len() {
            self.history_pos += 1;
            self.app.input = if self.history_pos == self.history.len() {
                self.draft.clone()
            } else {
                self.history[self.history_pos].clone()
            };
            self.focus_input = true;
        }
    }
}

/// Returns the syntax of the command being typed once its arguments start,
/// together with the argument tokens typed so far.
fn syntax_hint_for(text: &str) -> Option<(String, Vec<String>)> {
    let trimmed_end = text.trim_end();
    if trimmed_end.is_empty() {
        return None;
    }
    let trailing = trimmed_end.len() < text.len();
    let toks = crate::lexer::tokenize(trimmed_end);
    if toks.is_empty() {
        return None;
    }
    let syntax = commands::syntax_of(toks[0].as_str())?;
    if toks.len() == 1 && !trailing {
        return None;
    }
    Some((syntax.to_string(), toks[1..].to_vec()))
}

fn is_color_token(t: &str) -> bool {
    t.starts_with('#') || is_named_color(&t.to_lowercase())
}

/// Splits a syntax string into segments and marks the ones already typed.
fn syntax_segments(syntax: &str, args: &[String]) -> Vec<(String, bool)> {
    let segs: Vec<String> = syntax.split_whitespace().map(|s| s.to_string()).collect();
    let mut filled = vec![false; segs.len()];
    let color_slot = segs.iter().rposition(|s| s.contains("color"));
    let mut next = 1usize;
    for a in args {
        if a == "|" {
            continue;
        }
        if is_color_token(a) {
            if let Some(cs) = color_slot {
                if !filled[cs] {
                    filled[cs] = true;
                    continue;
                }
            }
        }
        while next < segs.len() && (filled[next] || segs[next] == "|") {
            next += 1;
        }
        if next >= segs.len() {
            break;
        }
        if segs[next] == "..." {
            filled[next] = true;
            break;
        }
        filled[next] = true;
        next += 1;
    }
    if args.iter().any(|a| a == "|") {
        if let Some(i) = segs.iter().position(|s| s == "|") {
            filled[i] = true;
        }
    }
    segs.into_iter().zip(filled).collect()
}

fn token_prefix(text: &str) -> (usize, String, usize) {    let trimmed_end = text.trim_end();
    let end = trimmed_end.len();
    let start = text[..end]
        .rfind(char::is_whitespace)
        .map(|i| i + 1)
        .unwrap_or(0);
    let prefix = text[start..end].to_string();
    let index = text[..start].split_whitespace().count();
    (start, prefix, index)
}

fn common_prefix<'a>(items: impl Iterator<Item = &'a str>) -> String {
    let mut iter = items;
    let Some(first) = iter.next() else {
        return String::new();
    };
    let mut out = first.to_string();
    for item in iter {
        let mut n = 0usize;
        for (a, b) in out.chars().zip(item.chars()) {
            if a != b {
                break;
            }
            n += a.len_utf8();
        }
        out.truncate(n);
    }
    out
}

fn highlight_input(ui: &egui::Ui, text: &str) -> LayoutJob {
    let dark = ui.visuals().dark_mode;
    let command_color = if dark {
        Color32::from_rgb(0x7C, 0xB8, 0xFF)
    } else {
        Color32::from_rgb(0x1D, 0x5F, 0xB0)
    };
    let group_color = if dark {
        Color32::from_rgb(0xC8, 0x9B, 0xFF)
    } else {
        Color32::from_rgb(0x7B, 0x2F, 0xB3)
    };
    let color_color = if dark {
        Color32::from_rgb(0x7F, 0xD0, 0x8A)
    } else {
        Color32::from_rgb(0x1A, 0x7A, 0x33)
    };
    let number_color = if dark {
        Color32::from_rgb(0xF2, 0xB0, 0x60)
    } else {
        Color32::from_rgb(0xB0, 0x5A, 0x00)
    };
    let normal = ui.visuals().text_color();
    let font = FontId::monospace(14.0);

    let mut job = LayoutJob::default();
    let mut token_index = 0usize;
    let mut i = 0usize;
    let mut buf = String::new();
    let bytes = text.as_bytes();
    let mut flush = |buf: &mut String, job: &mut LayoutJob, index: usize| {
        if buf.is_empty() {
            return;
        }
        let color = if index == 0 {
            command_color
        } else if buf.starts_with("{|") || buf.starts_with("{approx") || buf.starts_with("{for") {
            group_color
        } else if buf.starts_with('#')
            || buf.starts_with("rgb")
            || buf.starts_with("hsl")
            || is_named_color(buf)
        {
            color_color
        } else if buf
            .chars()
            .next()
            .map(|c| c.is_ascii_digit() || c == '-' || c == '.')
            .unwrap_or(false)
            && buf.chars().any(|c| c.is_ascii_digit())
        {
            number_color
        } else {
            normal
        };
        job.append(
            buf,
            0.0,
            TextFormat {
                font_id: font.clone(),
                color,
                ..Default::default()
            },
        );
        buf.clear();
    };
    while i < bytes.len() {
        let c = text[i..].chars().next().unwrap();
        if c.is_whitespace() {
            flush(&mut buf, &mut job, token_index);
            if token_index > 0 || !buf.is_empty() {
                // count tokens only when we actually saw a token
            }
            job.append(
                &text[i..i + c.len_utf8()],
                0.0,
                TextFormat {
                    font_id: font.clone(),
                    color: normal,
                    ..Default::default()
                },
            );
            token_index += 1;
            i += c.len_utf8();
        } else {
            buf.push(c);
            i += c.len_utf8();
        }
    }
    flush(&mut buf, &mut job, token_index);
    if job.sections.is_empty() {
        job.append(
            "",
            0.0,
            TextFormat {
                font_id: font,
                color: normal,
                ..Default::default()
            },
        );
    }
    job
}

fn is_named_color(s: &str) -> bool {
    matches!(
        s.to_ascii_lowercase().as_str(),
        "black"
            | "white"
            | "red"
            | "green"
            | "blue"
            | "yellow"
            | "cyan"
            | "magenta"
            | "gray"
            | "grey"
            | "silver"
            | "maroon"
            | "olive"
            | "purple"
            | "teal"
            | "navy"
            | "orange"
            | "brown"
            | "pink"
            | "gold"
            | "violet"
            | "indigo"
            | "lime"
            | "transparent"
    )
}

impl eframe::App for VindsApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        self.app.poll_update();
        self.app.apply_theme(ctx);

        // Command line keys are consumed before any widget is built, so that
        // Tab / arrows / Enter never reach the text edit or the focus system.
        let mut do_tab = false;
        let mut do_up = false;
        let mut do_down = false;
        let mut do_enter = false;
        if self.input_focus {
            ctx.input(|i| {
                do_tab = i.key_pressed(Key::Tab);
                do_up = i.key_pressed(Key::ArrowUp);
                do_down = i.key_pressed(Key::ArrowDown);
                do_enter = i.key_pressed(Key::Enter);
            });
            ctx.input_mut(|i| {
                if do_tab {
                    let _ = i.consume_key(Modifiers::NONE, Key::Tab);
                }
                if do_enter {
                    let _ = i.consume_key(Modifiers::NONE, Key::Enter);
                }
                if do_up {
                    let _ = i.consume_key(Modifiers::NONE, Key::ArrowUp);
                }
                if do_down {
                    let _ = i.consume_key(Modifiers::NONE, Key::ArrowDown);
                }
            });
        }
        if !self.input_focus {
            ctx.memory_mut(|m| m.request_focus(egui::Id::new("vinds_command_input")));
        }
        if do_up {
            self.history_up();
        }
        if do_down {
            self.history_down();
        }
        if do_tab {
            self.complete();
        }
        self.update_suggestions();

        // Shortcuts
        let (save, undo, redo, new) = ctx.input(|i| {
            (
                i.modifiers.command && i.key_pressed(egui::Key::S),
                i.modifiers.command && i.key_pressed(egui::Key::Z),
                i.modifiers.command && i.key_pressed(egui::Key::Y),
                i.modifiers.command && i.key_pressed(egui::Key::N),
            )
        });
        if save {
            self.app.save_doc();
        }
        if undo {
            self.app.exec_line("undo");
        }
        if redo {
            self.app.exec_line("redo");
        }
        if new {
            self.app.exec_line("new");
        }

        // Android back button: leave the documentation viewer instead of the app.
        if self.app.doc_view.is_some() {
            let close = ctx.input(|i| i.viewport().close_requested());
            if close {
                ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            }
            let key_back = ctx.input(|i| {
                i.key_pressed(egui::Key::Escape)
            });
            if close || key_back {
                self.app.doc_view_back();
            }
        }

        // ---------------------------------------------------------- Title bar
        egui::TopBottomPanel::top("titlebar")
            .exact_height(34.0)
            .frame(egui::Frame::NONE.fill(Color32::from_rgb(0x00, 0x80, 0xFF)))
            .show(ctx, |ui| {
                let rect = ui.max_rect();
                let white = Color32::WHITE;
                let painter = ui.painter();
                painter.text(
                    Pos2::new(rect.left() + 12.0, rect.center().y),
                    Align2::LEFT_CENTER,
                    self.app.t("title.left"),
                    FontId::proportional(14.0),
                    white,
                );
                painter.text(
                    rect.center(),
                    Align2::CENTER_CENTER,
                    self.app.t("title.center"),
                    FontId::proportional(16.0),
                    white,
                );
                let btn_rect = Rect::from_center_size(
                    Pos2::new(rect.right() - 20.0, rect.center().y),
                    Vec2::new(26.0, 24.0),
                );
                let btn = ui.put(
                    btn_rect,
                    egui::Button::new(
                        RichText::new(self.app.t("title.help")).color(Color32::WHITE),
                    )
                    .fill(Color32::from_rgb(0x00, 0x66, 0xCC))
                    .stroke(egui::Stroke::new(1.0, Color32::WHITE)),
                );
                if btn
                    .on_hover_text(self.app.t("title.help.tip"))
                    .clicked()
                {
                    self.app.open_doc("", false);
                }
            });

        // ---------------------------------------------------------- on-screen keyboard (Android)
        #[cfg(target_os = "android")]
        if self.vkb {
            let mut key_press: Option<String> = None;
            egui::TopBottomPanel::bottom("vkb")
                .exact_height(198.0)
                .show(ctx, |ui| {
                    ui.add_space(4.0);
                    let rows: [&[&str]; 5] = [
                        &["1", "2", "3", "4", "5", "6", "7", "8", "9", "0", "-", "="],
                        &["q", "w", "e", "r", "t", "y", "u", "i", "o", "p", "_"],
                        &["a", "s", "d", "f", "g", "h", "j", "k", "l", ".", ","],
                        &["z", "x", "c", "v", "b", "n", "m", "(", ")", "/"],
                        &["空格", "⌫", "Tab", "执行", "隐藏"],
                    ];
                    for row in rows {
                        ui.horizontal(|ui| {
                            for k in row {
                                let wide = matches!(*k, "空格" | "⌫" | "Tab" | "执行" | "隐藏");
                                let w = if wide { 62.0 } else { 30.0 };
                                if ui.add_sized([w, 33.0], egui::Button::new(*k)).clicked() {
                                    key_press = Some((*k).to_string());
                                }
                            }
                        });
                    }
                });
            if let Some(k) = key_press {
                match k.as_str() {
                    "空格" => {
                        self.app.input.push(' ');
                        self.cursor_end = true;
                    }
                    "⌫" => {
                        self.app.input.pop();
                    }
                    "Tab" => {
                        self.vkb_tab = true;
                    }
                    "执行" => {
                        self.vkb_submit = true;
                    }
                    "隐藏" => {
                        self.vkb = false;
                    }
                    c => {
                        self.app.input.push_str(c);
                        self.cursor_end = true;
                    }
                }
            }
        }

        // ---------------------------------------------------------- workbench
        egui::TopBottomPanel::bottom("workbench")
            .resizable(true)
            .default_height(210.0)
            .min_height(90.0)
            .show(ctx, |ui| {
                ui.add_space(2.0);
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(self.app.t("workbench.title"))
                            .strong()
                            .size(14.0),
                    );
                    let file = match &self.app.path {
                        Some(p) => p
                            .file_name()
                            .map(|s| s.to_string_lossy().to_string())
                            .unwrap_or_default(),
                        None => self.app.t("workbench.untitled"),
                    };
                    ui.label(RichText::new(file).weak());
                    if let Some(v) = &self.app.update_version {
                        ui.label(
                            RichText::new(
                                self.app.tf("msg.update_available", &[v.as_str()]),
                            )
                            .color(Color32::from_rgb(0xC0, 0x60, 0x00)),
                        );
                    }
                });

                let has_bar = !self.suggestions.is_empty() || self.syntax_hint.is_some();
                let hint_height = if has_bar { 22.0 } else { 0.0 };
                let input_height = 30.0;
                let log_height =
                    (ui.available_height() - input_height - hint_height - 10.0).max(20.0);
                let log = self.app.log.clone();
                egui::ScrollArea::vertical()
                    .id_salt("workbench_log")
                    .max_height(log_height)
                    .stick_to_bottom(true)
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        for m in &log {
                            let (r, g, b) = commands::log_level_color(m.level);
                            ui.label(
                                RichText::new(&m.text)
                                    .color(Color32::from_rgb(r, g, b))
                                    .monospace(),
                            );
                        }
                    });

                // syntax hint / completion hints
                let mut pick: Option<String> = None;
                if let Some((syn, args)) = self.syntax_hint.clone() {
                    ui.horizontal(|ui| {
                        for (seg, filled) in syntax_segments(&syn, &args) {
                            let text = RichText::new(seg).monospace().size(12.0);
                            let text = if filled {
                                text.strong().color(ui.visuals().hyperlink_color)
                            } else {
                                text.weak()
                            };
                            ui.label(text);
                        }
                    });
                } else if !self.suggestions.is_empty() {
                    ui.horizontal(|ui| {
                        for (i, (name, _)) in self.suggestions.iter().take(8).enumerate() {
                            let mut text = RichText::new(name).monospace().size(12.0);
                            if i == self.suggestion_index {
                                text = text.strong().color(ui.visuals().hyperlink_color);
                            }
                            if ui
                                .add(egui::Label::new(text).sense(egui::Sense::click()))
                                .clicked()
                            {
                                pick = Some(name.clone());
                            }
                        }
                        if let Some((_, syn)) = self.suggestions.get(self.suggestion_index) {
                            ui.label(RichText::new(syn).weak().monospace().size(11.0));
                        }
                    });
                }
                if let Some(name) = pick {
                    self.apply_completion(&name);
                }

                // command line
                let mut clicked = false;
                ui.horizontal(|ui| {
                    let mut input = self.app.input.clone();
                    let width = (ui.available_width() - 84.0).max(80.0);
                    let mut layouter = |ui: &egui::Ui, text: &str, _wrap: f32| {
                        let job = highlight_input(ui, text);
                        ui.fonts(|f| f.layout_job(job))
                    };
                    let output = egui::TextEdit::singleline(&mut input)
                        .id(egui::Id::new("vinds_command_input"))
                        .hint_text(self.app.t("workbench.hint"))
                        .desired_width(width)
                        .font(egui::TextStyle::Monospace)
                        .layouter(&mut layouter);
                    let resp = ui.add(output);
                    if self.focus_input {
                        resp.request_focus();
                        self.focus_input = false;
                    }
                    self.input_focus = resp.has_focus();

                    if self.cursor_end {
                        if let Some(mut state) = egui::widgets::text_edit::TextEditState::load(ui.ctx(), egui::Id::new("vinds_command_input")) {
                            let n = self.app.input.chars().count();
                            state.cursor.set_char_range(Some(egui::text::CCursorRange::one(
                                egui::text::CCursor::new(n),
                            )));
                            state.store(ui.ctx(), egui::Id::new("vinds_command_input"));
                        }
                        self.cursor_end = false;
                    }
                    clicked = ui.button(self.app.t("workbench.submit")).clicked();
                    clicked |= resp.lost_focus() && ctx.input(|i| i.key_pressed(Key::Enter));
                    self.app.input = input;
                });
                if do_enter || clicked || self.vkb_submit {
                    self.vkb_submit = false;
                    let line = self.app.input.trim().to_string();
                    self.submit_command(&line);
                }
                if self.vkb_tab {
                    self.vkb_tab = false;
                    self.complete();
                }
            });

        // ---------------------------------------------------------- Cross-section
        let w = ctx.screen_rect().width() / 3.0;
        egui::SidePanel::right("cross_section")
            .exact_width(w)
            .resizable(false)
            .show(ctx, |ui| {
                render::draw_cross(&mut self.app, ui);
            });

        // ---------------------------------------------------------- 3D view
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE)
            .show(ctx, |ui| {
                render::draw_3d(&mut self.app, ui);
            });

        // Android: show the on-screen keyboard while the command line is focused.
        #[cfg(target_os = "android")]
        ctx.send_viewport_cmd(egui::ViewportCommand::IMEAllowed(self.input_focus && self.app.doc_view.is_none()));

        self.draw_doc_view(ctx);
    }
}

impl VindsApp {
    /// Draws the in-app documentation window, if one is open.
    fn draw_doc_view(&mut self, ctx: &egui::Context) {
        let Some(view) = self.app.doc_view.clone() else {
            return;
        };
        let text = std::fs::read_to_string(&view.path)
            .unwrap_or_else(|_| "无法读取文档 / Cannot read the document.".to_string());
        let title = view
            .path
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_default();
        let mut open = true;
        let mut go_back = false;
        let mut actions: Vec<mdview::LinkAction> = Vec::new();
        egui::Window::new(title)
            .id(egui::Id::new("doc_viewer"))
            .open(&mut open)
            .resizable(true)
            .default_size([1000.0, 740.0])
            .min_width(460.0)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    if ui
                        .add_enabled(!view.back.is_empty(), egui::Button::new("←"))
                        .on_hover_text("返回 / Back")
                        .clicked()
                    {
                        go_back = true;
                    }
                });
                ui.separator();
                egui::ScrollArea::both()
                    .auto_shrink([false, false])
                    .show(ui, |ui| {
                        actions = mdview::render(ui, &text);
                    });
            });
        if go_back {
            self.app.doc_view_back();
            return;
        }
        for action in actions {
            match action {
                mdview::LinkAction::Doc(name) => {
                    if let Some(path) = self.app.resolve_doc(&name) {
                        self.app.doc_view_open(path);
                    }
                }
                mdview::LinkAction::Url(url) => commands::open_url(&url),
            }
        }
        if !open {
            self.app.doc_view = None;
        }
    }
}

