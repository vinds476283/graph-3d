//! Application state.

use std::path::PathBuf;
use std::sync::mpsc::Receiver;

use crate::doc::{self, Settings, Store, APP_VERSION};
use crate::geom::{Box3, V3};
use crate::i18n::Locale;
use crate::scene::{build_scene, Scene};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Level {
    Echo,
    Info,
    Warn,
    Error,
}

#[derive(Clone, Debug)]
pub struct Msg {
    pub level: Level,
    pub text: String,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Projection {
    Ortho,
    Oblique,
}

#[derive(Clone, Debug)]
pub struct Camera {
    pub yaw: f64,
    pub pitch: f64,
    pub center: V3,
    pub zoom: f64,
    pub projection: Projection,
    pub fitted: bool,
    pub fit_w: f32,
    pub fit_h: f32,
}

impl Default for Camera {
    fn default() -> Self {
        Camera {
            yaw: 0.0,
            pitch: 0.0,
            center: V3::ZERO,
            zoom: 40.0,
            projection: Projection::Ortho,
            fitted: false,
            fit_w: 0.0,
            fit_h: 0.0,
        }
    }
}

impl Camera {
    pub fn forward(&self) -> V3 {
        let cp = self.pitch.cos();
        V3::new(-cp * self.yaw.cos(), -cp * self.yaw.sin(), -self.pitch.sin())
    }
    pub fn axis(&self) -> (V3, V3, V3) {
        let f = self.forward();
        // The right vector depends on the yaw only, so looking straight down
        // the z axis does not make the Oxy plane spin around.
        let r = V3::new(-self.yaw.sin(), self.yaw.cos(), 0.0);
        let u = r.cross(f).norm();
        (f, r, u)
    }
    pub fn project(&self, p: V3, cx: f64, cy: f64) -> (f64, f64, f64) {
        let q = p.sub(self.center);
        if self.projection == Projection::Oblique {
            let k = 0.5 * std::f64::consts::FRAC_1_SQRT_2;
            let sx = q.x + q.y * k;
            let sy = q.z + q.y * k;
            return (cx + sx * self.zoom, cy - sy * self.zoom, q.y);
        }
        let (f, r, u) = self.axis();
        (
            cx + q.dot(r) * self.zoom,
            cy - q.dot(u) * self.zoom,
            q.dot(f),
        )
    }
    pub fn apply_view(&mut self, s: &str) -> Result<(), ()> {
        let t = s.trim();
        let (yaw, pitch) = match t {
            "x" | "x+" => (0.0, 0.0),
            "x-" => (std::f64::consts::PI, 0.0),
            "y" | "y+" => (std::f64::consts::FRAC_PI_2, 0.0),
            "y-" => (-std::f64::consts::FRAC_PI_2, 0.0),
            "z" | "z+" => (0.0, std::f64::consts::FRAC_PI_2),
            "z-" => (0.0, -std::f64::consts::FRAC_PI_2),
            "oblique-second-measurement" | "obm" => {
                self.projection = Projection::Oblique;
                return Ok(());
            }
            _ => {
                // hkl notation
                let digits: Vec<char> = t.chars().filter(|c| c.is_ascii_digit()).collect();
                if digits.len() == 3 {
                    let h = digits[0].to_digit(10).unwrap() as f64;
                    let k = digits[1].to_digit(10).unwrap() as f64;
                    let l = digits[2].to_digit(10).unwrap() as f64;
                    let d = V3::new(h, k, l);
                    if d.is_zero() {
                        return Err(());
                    }
                    let d = d.norm();
                    self.projection = Projection::Ortho;
                    (
                        d.y.atan2(d.x),
                        d.z.clamp(-1.0, 1.0).asin(),
                    )
                } else {
                    return Err(());
                }
            }
        };
        self.projection = Projection::Ortho;
        self.yaw = yaw;
        self.pitch = pitch;
        Ok(())
    }
    pub fn fit(&mut self, bounds: &Box3, w: f64, h: f64) {
        self.center = bounds.center();
        let half = ((bounds.max.x - bounds.min.x) * 0.5)
            .max((bounds.max.y - bounds.min.y) * 0.5)
            .max((bounds.max.z - bounds.min.z) * 0.5)
            .max(0.5);
        self.zoom = (w.min(h) * 0.40 / half).max(0.1);
    }
    pub fn rotate(&mut self, dx: f64, dy: f64) {
        self.projection = Projection::Ortho;
        self.yaw -= dx * 0.01;
        self.pitch = (self.pitch + dy * 0.01).clamp(
            -std::f64::consts::FRAC_PI_2 + 0.001,
            std::f64::consts::FRAC_PI_2 - 0.001,
        );
    }
    pub fn pan(&mut self, dx: f64, dy: f64) {
        if self.projection == Projection::Oblique {
            self.center.x -= dx / self.zoom;
            self.center.z += dy / self.zoom;
            return;
        }
        let (_f, r, u) = self.axis();
        self.center = self
            .center
            .sub(r.mul(dx / self.zoom))
            .add(u.mul(dy / self.zoom));
    }
}

pub struct App {
    pub doc: Store,
    pub path: Option<PathBuf>,
    pub settings: Settings,
    pub locale: Locale,
    pub camera: Camera,
    pub scene: Scene,
    pub undo: Vec<Store>,
    pub redo: Vec<Store>,
    pub log: Vec<Msg>,
    pub input: String,
    pub pending_confirm: Option<Confirm>,
    pub dirty: bool,
    pub update_rx: Option<Receiver<Option<String>>>,
    pub update_version: Option<String>,
    pub initial_path: Option<PathBuf>,
    pub status: String,
    pub headless: bool,
    /// Cross-section display rotation in quarter turns (clockwise).
    pub cross_rot: i32,
    /// Horizontal mirror (left-right) of the cross-section figure.
    pub cross_mirror_x: bool,
    /// Vertical mirror (up-down) of the cross-section figure.
    pub cross_mirror_y: bool,
    /// Documentation viewer opened by the `document` command.
    pub doc_view: Option<DocView>,
}

/// An open in-app documentation window.
#[derive(Clone, Debug)]
pub struct DocView {
    pub path: PathBuf,
    pub back: Vec<PathBuf>,
}

pub struct Confirm {
    pub question: String,
    pub kind: ConfirmKind,
}

pub enum ConfirmKind {
    RestoreSettings,
    Update(String),
    SaveBeforeOpen(PathBuf),
    SaveBeforeNew,
}

impl App {
    pub fn new(path: Option<PathBuf>) -> App {
        App::new_inner(path, true)
    }

    /// Headless mode (used for command-line self checks)
    pub fn new_headless(path: Option<PathBuf>) -> App {
        App::new_inner(path, false)
    }

    fn new_inner(path: Option<PathBuf>, check_update: bool) -> App {
        let settings_path = doc::settings_path();
        if !settings_path.exists() {
            let _ = Settings::default().save(&settings_path);
        }
        let settings = Settings::load(&settings_path);
        let locale = Locale::load(&settings.language);
        let mut app = App {
            doc: Store::default(),
            path: None,
            settings,
            locale,
            camera: Camera::default(),
            scene: Scene::default(),
            undo: Vec::new(),
            redo: Vec::new(),
            log: Vec::new(),
            input: String::new(),
            pending_confirm: None,
            dirty: false,
            update_rx: None,
            update_version: None,
            initial_path: path.clone(),
            status: String::new(),
            headless: !check_update,
            cross_rot: 0,
            cross_mirror_x: false,
            cross_mirror_y: false,
            doc_view: None,
        };
        if let Some(p) = path {
            app.open_path(p);
        } else {
            app.doc.view = Some("152".to_string());
            let _ = app.camera.apply_view("152");
            app.rebuild();
            app.info(app.locale.t("msg.new_file"));
        }
        if check_update {
            app.start_update_check();
        }
        app
    }

    pub fn t(&self, key: &str) -> String {
        self.locale.t(key)
    }
    pub fn tf(&self, key: &str, args: &[&str]) -> String {
        self.locale.tf(key, args)
    }

    pub fn info(&mut self, s: String) {
        self.log.push(Msg {
            level: Level::Info,
            text: s,
        });
        self.trim_log();
    }
    pub fn warn(&mut self, s: String) {
        self.log.push(Msg {
            level: Level::Warn,
            text: s,
        });
        self.trim_log();
    }
    pub fn error(&mut self, s: String) {
        self.log.push(Msg {
            level: Level::Error,
            text: s,
        });
        self.trim_log();
    }
    fn trim_log(&mut self) {
        if self.log.len() > 2000 {
            let extra = self.log.len() - 2000;
            self.log.drain(0..extra);
        }
    }

    pub fn rebuild(&mut self) {
        let previous: std::collections::HashSet<String> =
            self.scene.errors.iter().cloned().collect();
        self.scene = build_scene(&self.doc, &self.locale);
        let errs = self.scene.errors.clone();
        for e in errs {
            if previous.contains(&e) {
                continue;
            }
            self.error(e);
        }
    }

    pub fn open_path(&mut self, p: PathBuf) {
        match Store::load(&p) {
            Ok(s) => {
                self.apply_store(s, p);
            }
            Err(_) => {
                self.error(self.tf("err.open_file", &[&p.display().to_string()]));
            }
        }
    }

    pub fn open_replace(&mut self, p: PathBuf) {
        match Store::load(&p) {
            Ok(s) => self.apply_store(s, p),
            Err(_) => {
                let msg = self.t("err.file_corrupt");
                self.error(msg);
            }
        }
    }

    pub fn apply_store(&mut self, s: Store, p: PathBuf) {
        self.doc = s;
        self.path = Some(p.clone());
        self.dirty = false;
        self.rebuild();
        if let Some(v) = self.doc.view.clone() {
            let _ = self.camera.apply_view(&v);
        }
        self.camera.fitted = false;
        self.info(self.tf("msg.opened", &[&p.display().to_string()]));
    }

    /// Opens the file in a brand new window (new process).
    pub fn open_in_new_window(&self, path: &std::path::Path) {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).arg(path).spawn();
        }
    }

    /// Opens an empty document in a new window.
    pub fn open_new_window(&self) {
        if let Ok(exe) = std::env::current_exe() {
            let _ = std::process::Command::new(exe).spawn();
        }
    }

    /// Replaces the current document with an empty one.
    pub fn new_document(&mut self) {
        self.undo.push(self.doc.clone());
        if self.undo.len() > 100 {
            self.undo.remove(0);
        }
        self.redo.clear();
        self.doc = Store::default();
        self.path = None;
        self.dirty = false;
        self.camera = Camera::default();
        self.rebuild();
        self.info(self.t("msg.new_file"));
    }

    /// Opens a doc page by its short name, e.g. `目录`, `标识名`, `函数 point`.
    /// Opens a documentation page: in the built-in viewer, or online when
    /// `online` is true.
    pub fn open_doc(&mut self, name: &str, online: bool) {
        let trimmed = name.trim();
        let lang = self.settings.language.clone();
        let path = if trimmed.is_empty()
            || trimmed.eq_ignore_ascii_case("contents")
            || trimmed.eq_ignore_ascii_case("index")
        {
            crate::doc::doc_index_file(&lang)
        } else {
            match find_doc_file(trimmed, &lang) {
                Some(p) => p,
                None => {
                    let msg = self.t("err.doc_missing");
                    self.error(msg);
                    return;
                }
            }
        };
        if online {
            let url = doc_online_url(&path, &lang);
            crate::commands::open_url(&url);
        } else {
            self.doc_view_open(path);
        }
    }

    /// Shows a document in the built-in viewer.
    pub fn doc_view_open(&mut self, path: PathBuf) {
        let back = match self.doc_view.take() {
            Some(v) => {
                let mut b = v.back;
                b.push(v.path);
                b
            }
            None => Vec::new(),
        };
        self.doc_view = Some(DocView { path, back });
    }

    /// Goes back to the previous documentation page.
    pub fn doc_view_back(&mut self) {
        if let Some(mut v) = self.doc_view.take() {
            if let Some(prev) = v.back.pop() {
                self.doc_view = Some(DocView {
                    path: prev,
                    back: v.back,
                });
            } else {
                self.doc_view = None;
            }
        }
    }

    /// Resolves a documentation link target (a document name).
    pub fn resolve_doc(&self, name: &str) -> Option<PathBuf> {
        find_doc_file(name, &self.settings.language)
    }

    /// Blocking update check used by the `check-update` command.
    pub fn check_update_blocking(&self) -> Result<String, UpdateError> {
        let url = "https://graph-3d.vinds.top/new_version.txt";
        let resp = ureq::get(url)
            .config()
            .timeout_global(Some(std::time::Duration::from_secs(10)))
            .build()
            .call();
        match resp {
            Ok(mut r) => match r.body_mut().read_to_string() {
                Ok(txt) => Ok(txt.trim().to_string()),
                Err(_) => Err(UpdateError::Server),
            },
            Err(ureq::Error::StatusCode(_)) => Err(UpdateError::Server),
            Err(_) => Err(UpdateError::Network),
        }
    }

    /// Downloads the release package and replaces the current installation.
    pub fn start_update(&mut self, version: &str) {
        self.info(format!(
            "{} {}",
            self.t("msg.updating"),
            version
        ));
        let url = "https://graph-3d.vinds.top/download/vinds-3d-graph.zip";
        let zip = std::env::temp_dir().join("vinds3d-update.zip");
        let downloaded = (|| -> Option<()> {
            let mut r = ureq::get(url)
                .config()
                .timeout_global(Some(std::time::Duration::from_secs(120)))
                .build()
                .call()
                .ok()?;
            let bytes = r.body_mut().read_to_vec().ok()?;
            std::fs::write(&zip, &bytes).ok()?;
            Some(())
        })();
        if downloaded.is_none() {
            let msg = self.t("err.update_download");
            self.error(msg);
            return;
        }
        let exe = match std::env::current_exe() {
            Ok(e) => e,
            Err(_) => {
                let msg = self.t("err.update_download");
                self.error(msg);
                return;
            }
        };
        let dir = exe.parent().map(|p| p.to_path_buf()).unwrap_or_default();
        let bat = std::env::temp_dir().join("vinds3d-update.bat");
        let script = format!(
            "@echo off\r\ntimeout /t 2 /nobreak >nul\r\npowershell -NoProfile -ExecutionPolicy Bypass -Command \"Expand-Archive -LiteralPath '{}' -DestinationPath '{}' -Force\"\r\nstart \"\" \"{}\"\r\ndel \"{}\"\r\ndel \"%~f0\"\r\n",
            zip.display(),
            dir.display(),
            exe.display(),
            zip.display()
        );
        if std::fs::write(&bat, script).is_err() {
            let msg = self.t("err.update_download");
            self.error(msg);
            return;
        }
        #[cfg(windows)]
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", "/min"])
            .arg(&bat)
            .spawn();
        #[cfg(not(windows))]
        let _ = std::process::Command::new("sh").arg(&bat).spawn();
        std::process::exit(0);
    }

    pub fn save_doc(&mut self) {
        let mut target = self.path.clone();
        if target.is_none() {
            if self.headless {
                self.warn(self.t("msg.cancelled"));
                return;
            }
            #[cfg(not(target_os = "android"))]
            let picked = rfd::FileDialog::new()
                .add_filter("vinds-3d-graph", &["vinds3d"])
                .set_file_name("graph.vinds3d")
                .save_file();
            #[cfg(target_os = "android")]
            let picked: Option<PathBuf> = None;
            target = match picked {
                Some(p) => {
                    let p = if p.extension().map(|e| e == "vinds3d").unwrap_or(false) {
                        p
                    } else {
                        p.with_extension("vinds3d")
                    };
                    Some(p)
                }
                None => {
                    self.warn(self.t("msg.cancelled"));
                    return;
                }
            };
        }
        let p = target.unwrap();
        // Only .vinds3d is accepted
        if p.extension().map(|e| e != "vinds3d").unwrap_or(true) {
            self.error(self.t("err.extension"));
            return;
        }
        match self.doc.save(&p) {
            Ok(_) => {
                self.path = Some(p.clone());
                self.dirty = false;
                if self.settings.auto_save {
                    self.warn(self.t("msg.auto_save_on"));
                }
                self.info(self.t("msg.saved"));
            }
            Err(_) => self.error(self.t("err.file_lost")),
        }
    }

    pub fn auto_save(&mut self) {
        if !self.settings.auto_save {
            return;
        }
        if let Some(p) = self.path.clone() {
            let _ = self.doc.save(&p);
            self.dirty = false;
        }
    }

    pub fn start_update_check(&mut self) {
        if !self.settings.auto_check_update {
            return;
        }
        let (tx, rx) = std::sync::mpsc::channel();
        self.update_rx = Some(rx);
        std::thread::spawn(move || {
            let url = "https://graph-3d.vinds.top/new_version.txt";
            let res = ureq::get(url)
                .config()
                .timeout_global(Some(std::time::Duration::from_secs(8)))
                .build()
                .call()
                .ok()
                .and_then(|mut r| r.body_mut().read_to_string().ok());
            let _ = tx.send(res);
        });
    }

    pub fn poll_update(&mut self) {
        let mut got = None;
        if let Some(rx) = &self.update_rx {
            if let Ok(v) = rx.try_recv() {
                got = Some(v);
            }
        }
        if let Some(v) = got {
            self.update_rx = None;
            match v {
                Some(txt) => {
                    let latest = txt.trim().to_string();
                    if latest.is_empty() {
                        let msg = self.t("msg.update_failed");
                        self.warn(msg);
                    } else if version_is_newer(&latest, APP_VERSION) {
                        self.update_version = Some(latest.clone());
                        if self.settings.auto_update {
                            self.start_update(&latest);
                        } else {
                            let q = self.tf("msg.new_version", &[&latest]);
                            self.info(q.clone());
                            self.pending_confirm = Some(Confirm {
                                question: q,
                                kind: ConfirmKind::Update(latest),
                            });
                        }
                    } else {
                        let msg = self.t("msg.up_to_date");
                        self.info(msg);
                    }
                }
                None => {
                    let msg = self.t("msg.update_failed");
                    self.warn(msg);
                }
            }
        }
    }

    pub fn apply_theme(&self, ctx: &eframe::egui::Context) {
        use eframe::egui::ThemePreference;
        let pref = match self.settings.style {
            1 => ThemePreference::Light,
            -1 => ThemePreference::Dark,
            _ => ThemePreference::System,
        };
        ctx.set_theme(pref);
    }

    /// Executes one line of command
    pub fn exec_line(&mut self, line: &str) {
        let line = line.trim();
        if line.is_empty() {
            return;
        }
        if let Some(branches) = crate::commands::expand_for(line) {
            for branch in branches {
                self.exec_line(&branch);
            }
            return;
        }
        self.echo(line);
        crate::commands::execute(self, line);
    }

    /// Prints the `timestamp> command` header of a command in the workbench.
    pub fn echo(&mut self, line: &str) {
        self.log.push(Msg {
            level: Level::Echo,
            text: format!("{}> {}", now_timestamp(), line),
        });
        self.trim_log();
    }
}

/// Local time formatted as `YYYY-MM-DD HH:MM:SS`.
#[cfg(windows)]
fn now_timestamp() -> String {
    #[repr(C)]
    #[allow(non_snake_case)]
    struct SYSTEMTIME {
        wYear: u16,
        wMonth: u16,
        wDayOfWeek: u16,
        wDay: u16,
        wHour: u16,
        wMinute: u16,
        wSecond: u16,
        wMilliseconds: u16,
    }
    extern "system" {
        fn GetLocalTime(lpSystemTime: *mut SYSTEMTIME);
    }
    let mut t = SYSTEMTIME {
        wYear: 0,
        wMonth: 0,
        wDayOfWeek: 0,
        wDay: 0,
        wHour: 0,
        wMinute: 0,
        wSecond: 0,
        wMilliseconds: 0,
    };
    unsafe { GetLocalTime(&mut t) };
    format!(
        "{:04}-{:02}-{:02} {:02}:{:02}:{:02}",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    )
}

#[cfg(not(windows))]
fn now_timestamp() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let secs = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    format!(
        "{:02}:{:02}:{:02}",
        (secs / 3600) % 24,
        (secs / 60) % 60,
        secs % 60
    )
}

pub enum UpdateError {
    Network,
    Server,
}

/// Compares dotted version strings, e.g. `0.2.0` > `0.1.9`.
pub fn version_is_newer(latest: &str, current: &str) -> bool {
    let parse = |s: &str| -> Vec<u32> {
        s.split(|c: char| !c.is_ascii_digit())
            .filter(|p| !p.is_empty())
            .filter_map(|p| p.parse().ok())
            .collect()
    };
    let a = parse(latest);
    let b = parse(current);
    a > b
}

fn collect_md(dir: &std::path::Path, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    for entry in rd.flatten() {
        let p = entry.path();
        if p.is_dir() {
            collect_md(&p, out);
        } else if p
            .extension()
            .map(|e| e.eq_ignore_ascii_case("md"))
            .unwrap_or(false)
        {
            out.push(p);
        }
    }
}

/// Finds a documentation file by a short name.
fn find_doc_file(name: &str, lang: &str) -> Option<PathBuf> {
    let mut files = Vec::new();
    collect_md(&crate::doc::doc_root(lang), &mut files);
    let stems: Vec<(String, PathBuf)> = files
        .into_iter()
        .filter_map(|p| {
            p.file_stem()
                .map(|s| (s.to_string_lossy().to_string(), p.clone()))
        })
        .collect();
    let wants = [
        name.to_string(),
        format!("函数 {}", name),
        format!("{}参数规范", name),
        format!("function {}", name),
        format!("功能 {}", name),
        format!("feature {}", name),
        format!("{} conventions", name),
    ];
    for want in &wants {
        if let Some((_, p)) = stems.iter().find(|(s, _)| s == want) {
            return Some(p.clone());
        }
    }
    for (s, p) in &stems {
        if s.starts_with(name) {
            return Some(p.clone());
        }
    }
    for (s, p) in &stems {
        if s.contains(name) {
            return Some(p.clone());
        }
    }
    None
}

/// URL of a documentation page on the website.
fn doc_online_url(path: &std::path::Path, lang: &str) -> String {
    let root = crate::doc::doc_root(lang);
    let rel = path.strip_prefix(&root).unwrap_or(path);
    let s = rel.to_string_lossy().replace('\\', "/");
    let s = s.strip_suffix(".md").map(|x| format!("{}.html", x)).unwrap_or(s);
    let mut enc = String::new();
    for b in s.bytes() {
        match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' | b'/' => {
                enc.push(b as char)
            }
            _ => enc.push_str(&format!("%{:02X}", b)),
        }
    }
    format!("https://graph-3d.vinds.top/document/{}/{}", lang, enc)
}
