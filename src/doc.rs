//! Document data model, settings and file I/O.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

// ------------------------------------------------------------------ Named collections
#[derive(Clone, Debug, Default)]
pub struct Named {
    pub named: Vec<(String, String)>,
    pub anon: Vec<String>,
}

impl Named {
    pub fn get(&self, name: &str) -> Option<&str> {
        self.named
            .iter()
            .find(|(k, _)| k == name)
            .map(|(_, v)| v.as_str())
    }
    pub fn contains(&self, name: &str) -> bool {
        self.named.iter().any(|(k, _)| k == name)
    }
    pub fn set(&mut self, name: Option<&str>, params: String) {
        match name {
            Some(n) => {
                if let Some(slot) = self.named.iter_mut().find(|(k, _)| k == n) {
                    slot.1 = params;
                } else {
                    self.named.push((n.to_string(), params));
                }
            }
            None => self.anon.push(params),
        }
    }
    pub fn remove(&mut self, name: &str) {
        self.named.retain(|(k, _)| k != name);
    }
    pub fn remove_anon(&mut self, spec: &str) -> bool {
        let key = canonical_spec(spec);
        if let Some(pos) = self.anon.iter().position(|s| canonical_spec(s) == key) {
            self.anon.remove(pos);
            true
        } else {
            false
        }
    }
    pub fn is_empty(&self) -> bool {
        self.named.is_empty() && self.anon.is_empty()
    }
}

/// Canonical form of an anonymous description, used for `delete`.
///
/// Point lists accept spaces or commas (`{|A P}`, `{|A,P}`), coordinates may
/// carry parentheses and spaces (`(1, 2, 3)`), and trailing options such as a
/// range, the line type or a color are ignored when matching.
fn canonical_spec(spec: &str) -> String {
    let spec = spec.trim();
    if let Some(close) = spec.find('}') {
        if spec.starts_with("{|") {
            let group = &spec[..=close];
            if let Some(inner) = crate::lexer::group_inner(group) {
                let norm: Vec<String> = group_parts(&inner);
                return format!("{{|{}}}", norm.join(" "));
            }
        }
    }
    let words: Vec<&str> = spec.split_whitespace().collect();
    for n in 1..=words.len().min(4) {
        if let Some((a, b, c)) = parse_coord_text(&words[..n].join(" ")) {
            return format!("{},{},{}", number_text(a), number_text(b), number_text(c));
        }
    }
    words
        .first()
        .map(|w| w.chars().filter(|c| !c.is_whitespace()).collect())
        .unwrap_or_default()
}

/// Splits the inner part of a `{|...}` group into canonical point tokens.
fn group_parts(inner: &str) -> Vec<String> {
    let inner = inner.replace("->", " ");
    if let Some((a, b, c)) = parse_coord_text(&inner) {
        return vec![format!("{},{},{}", number_text(a), number_text(b), number_text(c))];
    }
    let mut raw: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    for ch in inner.chars() {
        match ch {
            '(' | '[' | '{' => depth += 1,
            ')' | ']' | '}' => depth -= 1,
            _ => {}
        }
        if ch.is_whitespace() && depth <= 0 {
            if !cur.is_empty() {
                raw.push(std::mem::take(&mut cur));
            }
        } else {
            cur.push(ch);
        }
    }
    if !cur.is_empty() {
        raw.push(cur);
    }
    let mut out = Vec::new();
    for chunk in raw {
        let chunk = chunk.trim_matches(',').to_string();
        if chunk.is_empty() {
            continue;
        }
        if !chunk.contains('(') && chunk.contains(',') {
            let pieces: Vec<&str> = chunk.split(',').map(|p| p.trim()).collect();
            let all_num = pieces.len() == 3 && pieces.iter().all(|p| p.parse::<f64>().is_ok());
            if all_num {
                out.push(canonical_token(&chunk));
                continue;
            }
            if !pieces.is_empty() && pieces.iter().all(|p| is_name(p)) {
                for p in pieces {
                    out.push(p.to_string());
                }
                continue;
            }
        }
        out.push(canonical_token(&chunk));
    }
    out
}

fn is_name(s: &str) -> bool {
    let mut cs = s.chars();
    matches!(cs.next(), Some(c) if c.is_alphabetic() || c == '_')
        && cs.all(|c| c.is_alphanumeric() || c == '_')
}

fn parse_coord_text(s: &str) -> Option<(f64, f64, f64)> {
    let t = s.trim();
    let t = t.trim_start_matches('(').trim_end_matches(')');
    let parts: Vec<&str> = t.split(',').map(|p| p.trim()).collect();
    if parts.len() != 3 {
        return None;
    }
    Some((
        parts[0].parse().ok()?,
        parts[1].parse().ok()?,
        parts[2].parse().ok()?,
    ))
}

/// Normalizes a single point token: `(1, 2, 3)` and `1,2,3` compare equal.
fn canonical_token(token: &str) -> String {
    if let Some((a, b, c)) = parse_coord_text(token) {
        return format!("{},{},{}", number_text(a), number_text(b), number_text(c));
    }
    token
        .chars()
        .filter(|c| !c.is_whitespace())
        .collect::<String>()
}

fn number_text(x: f64) -> String {
    if x == x.round() && x.abs() < 1e15 {
        format!("{}", x as i64)
    } else {
        format!("{}", x)
    }
}

// --------------------------------------------------------------------- Document
#[derive(Clone, Debug, Default)]
pub struct Store {
    pub point: Named,
    pub line: Named,
    pub plane: Named,
    pub polygon: Named,
    pub arc: Named,
    pub ball: Named,
    pub cylinder: Named,
    pub cone: Named,
    pub function: Named,
    pub range: Named,
    pub vector: Named,
    pub variable: Named,
    pub def: Vec<(String, String)>,
    pub cross_section: Option<String>,
    pub view: Option<String>,
}

fn named_to_json(n: &Named) -> Value {
    let mut m = Map::new();
    for (k, v) in &n.named {
        m.insert(k.clone(), Value::String(v.clone()));
    }
    if !n.anon.is_empty() {
        m.insert(
            "_".to_string(),
            Value::Array(n.anon.iter().map(|s| Value::String(s.clone())).collect()),
        );
    }
    Value::Object(m)
}

fn named_from_json(v: Option<&Value>) -> Named {
    let mut n = Named::default();
    if let Some(Value::Object(m)) = v {
        for (k, val) in m {
            if k == "_" {
                if let Value::Array(a) = val {
                    for e in a {
                        if let Value::String(s) = e {
                            n.anon.push(s.clone());
                        }
                    }
                }
            } else if let Value::String(s) = val {
                n.named.push((k.clone(), s.clone()));
            }
        }
    }
    n
}

impl Store {
    pub fn to_json(&self) -> Value {
        let mut m = Map::new();
        m.insert("point".into(), named_to_json(&self.point));
        m.insert("line".into(), named_to_json(&self.line));
        m.insert("plane".into(), named_to_json(&self.plane));
        if !self.polygon.is_empty() {
            m.insert("polygon".into(), named_to_json(&self.polygon));
        }
        if !self.arc.is_empty() {
            m.insert("arc".into(), named_to_json(&self.arc));
        }
        if !self.ball.is_empty() {
            m.insert("ball".into(), named_to_json(&self.ball));
        }
        if !self.cylinder.is_empty() {
            m.insert("cylinder".into(), named_to_json(&self.cylinder));
        }
        if !self.cone.is_empty() {
            m.insert("cone".into(), named_to_json(&self.cone));
        }
        if !self.function.is_empty() {
            m.insert("function".into(), named_to_json(&self.function));
        }
        if !self.range.is_empty() {
            m.insert("range".into(), named_to_json(&self.range));
        }
        if !self.vector.is_empty() {
            m.insert("vector".into(), named_to_json(&self.vector));
        }
        m.insert("variable".into(), named_to_json(&self.variable));
        let mut defs = Map::new();
        for (k, v) in &self.def {
            defs.insert(k.clone(), Value::String(v.clone()));
        }
        m.insert("def".into(), Value::Object(defs));
        if let Some(cs) = &self.cross_section {
            m.insert("cross-section".into(), Value::String(cs.clone()));
        }
        if let Some(v) = &self.view {
            m.insert("view".into(), Value::String(v.clone()));
        }
        Value::Object(m)
    }

    pub fn from_json(v: &Value) -> Store {
        let mut s = Store::default();
        if let Value::Object(m) = v {
            s.point = named_from_json(m.get("point"));
            s.line = named_from_json(m.get("line"));
            s.plane = named_from_json(m.get("plane"));
            s.polygon = named_from_json(m.get("polygon"));
            s.arc = named_from_json(m.get("arc"));
            s.ball = named_from_json(m.get("ball"));
            s.cylinder = named_from_json(m.get("cylinder"));
            s.cone = named_from_json(m.get("cone"));
            s.function = named_from_json(m.get("function"));
            s.range = named_from_json(m.get("range"));
            s.vector = named_from_json(m.get("vector"));
            s.variable = named_from_json(m.get("variable"));
            if let Some(Value::Object(defs)) = m.get("def") {
                for (k, val) in defs {
                    if let Value::String(v) = val {
                        s.def.push((k.clone(), v.clone()));
                    }
                }
            }
            match m.get("cross-section") {
                Some(Value::String(x)) if !x.trim().is_empty() => {
                    s.cross_section = Some(x.clone())
                }
                _ => {}
            }
            match m.get("view") {
                Some(Value::String(x)) if !x.trim().is_empty() => s.view = Some(x.clone()),
                _ => {}
            }
        }
        s
    }

    pub fn load(path: &Path) -> Result<Store, String> {
        let text = std::fs::read_to_string(path).map_err(|e| e.to_string())?;
        let text = text.trim_start_matches('\u{feff}');
        let v: Value = serde_json::from_str(text).map_err(|e| e.to_string())?;
        Ok(Store::from_json(&v))
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let v = self.to_json();
        let text = serde_json::to_string_pretty(&v).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| e.to_string())
    }
}

// --------------------------------------------------------------------- Settings
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Settings {
    #[serde(default = "default_version")]
    pub version: String,
    #[serde(default = "default_language")]
    pub language: String,
    #[serde(default)]
    pub style: i8,
    #[serde(rename = "auto-save", default = "default_true")]
    pub auto_save: bool,
    #[serde(rename = "never-remind", default)]
    pub never_remind: bool,
    #[serde(rename = "auto-check-update", default = "default_true")]
    pub auto_check_update: bool,
    #[serde(rename = "auto-update", default = "default_true")]
    pub auto_update: bool,
    #[serde(rename = "define", default)]
    pub define: Map<String, Value>,
}

fn default_version() -> String {
    APP_VERSION.to_string()
}
fn default_language() -> String {
    "zh-cn".to_string()
}
fn default_true() -> bool {
    true
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            version: APP_VERSION.to_string(),
            language: "zh-cn".to_string(),
            style: 0,
            auto_save: true,
            never_remind: false,
            auto_check_update: true,
            auto_update: true,
            define: Map::new(),
        }
    }
}

impl Settings {
    pub fn load(path: &Path) -> Settings {
        if let Ok(text) = std::fs::read_to_string(path) {
            if let Ok(s) = serde_json::from_str::<Settings>(&text) {
                return s;
            }
        }
        Settings::default()
    }
    pub fn save(&self, path: &Path) -> Result<(), String> {
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, text).map_err(|e| e.to_string())
    }
    pub fn defined(&self) -> Vec<(String, String)> {
        let mut out = Vec::new();
        for (k, v) in &self.define {
            if let Value::String(s) = v {
                out.push((k.clone(), s.clone()));
            }
        }
        out
    }
}

// --------------------------------------------------------------------- Paths
static RESOURCE_OVERRIDE: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

/// Forces the resource directory (used on Android, where assets are copied to
/// the application data directory on first start).
pub fn set_resource_dir(path: PathBuf) {
    let _ = RESOURCE_OVERRIDE.set(path);
}

/// Directory containing the program (preferring the one that contains locale)
pub fn resource_dir() -> PathBuf {
    if let Some(p) = RESOURCE_OVERRIDE.get() {
        return p.clone();
    }
    let mut cands: Vec<PathBuf> = Vec::new();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            cands.push(dir.to_path_buf());
        }
    }
    if let Ok(cwd) = std::env::current_dir() {
        cands.push(cwd.clone());
        cands.push(cwd.join("exe"));
    }
    for c in &cands {
        if c.join("locale").is_dir() {
            return c.clone();
        }
    }
    cands.into_iter().next().unwrap_or_else(|| PathBuf::from("."))
}

pub fn locale_path(lang: &str) -> PathBuf {
    resource_dir().join("locale").join(format!("{}.json", lang))
}

pub fn settings_path() -> PathBuf {
    resource_dir().join("user_setting.json")
}

/// Documentation root for a language (falls back to Chinese when missing).
pub fn doc_root(lang: &str) -> PathBuf {
    let root = resource_dir().join("doc");
    let dir = root.join(lang);
    if dir.is_dir() {
        dir
    } else {
        root.join("zh-cn")
    }
}

/// Documentation index file (the target opened by the question-mark button)
pub fn doc_index_file(lang: &str) -> PathBuf {
    let root = doc_root(lang);
    for cand in [
        root.join("contents").join("contents.md"),
        root.join("index.md"),
        root.join("目录").join("目录.md"),
    ] {
        if cand.is_file() {
            return cand;
        }
    }
    root.join("目录").join("目录.md")
}
