//! Command line interpreter.

use std::path::Path;
use std::path::PathBuf;

use crate::app::{App, Confirm, ConfirmKind, Level, UpdateError};
use crate::doc::{Settings, Store, APP_VERSION};
use crate::expr;
use crate::geom::*;
use crate::lexer;
use crate::scene::{self, CircleData, Env, LineData, LineKind};

// ------------------------------------------------------------------ Entry
/// Expands an inline `{for|a|b|c}` into the list of commands it stands for.
///
/// Only the first `for` group is expanded here; branches that contain another
/// `for` group are expanded when they are executed.
pub fn expand_for(line: &str) -> Option<Vec<String>> {
    let start = line.find("{for|")?;
    let mut depth = 0i32;
    let mut end = None;
    for (i, ch) in line.char_indices().skip_while(|(i, _)| *i < start) {
        match ch {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    end = Some(i);
                    break;
                }
            }
            _ => {}
        }
    }
    let end = end?;
    let inner = &line[start + 5..end];
    let mut branches: Vec<String> = Vec::new();
    let mut cur = String::new();
    let mut d = 0i32;
    for ch in inner.chars() {
        match ch {
            '{' => d += 1,
            '}' => d -= 1,
            _ => {}
        }
        if ch == '|' && d == 0 {
            branches.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(ch);
        }
    }
    branches.push(cur.trim().to_string());
    let mut out = Vec::new();
    for b in branches {
        if b.is_empty() {
            continue;
        }
        let expanded = format!("{}{}{}", &line[..start], b, &line[end + 1..]);
        let expanded = expanded.trim().to_string();
        if !expanded.is_empty() {
            out.push(expanded);
        }
    }
    Some(out)
}

pub fn execute(app: &mut App, line: &str) {
    // Handle confirmation
    if let Some(confirm) = app.pending_confirm.take() {
        let ans = line.trim().to_lowercase();
        match confirm.kind {
            ConfirmKind::RestoreSettings => {
                if ans == "y" || ans == "yes" {
                    app.settings = Settings::default();
                    let _ = app.settings.save(&crate::doc::settings_path());
                    app.locale = crate::i18n::Locale::load(&app.settings.language);
                    app.info(app.t("msg.restored"));
                } else {
                    app.info(app.t("msg.cancelled"));
                }
            }
            ConfirmKind::Update(version) => {
                if ans == "y" || ans == "yes" {
                    app.start_update(&version);
                } else {
                    app.info(app.t("msg.cancelled"));
                }
            }
            ConfirmKind::SaveBeforeOpen(path) => {
                if ans == "y" || ans == "yes" {
                    app.save_doc();
                    app.open_replace(path);
                } else if ans == "n" || ans == "no" {
                    app.open_replace(path);
                } else {
                    app.info(app.t("msg.cancelled"));
                }
            }
            ConfirmKind::SaveBeforeNew => {
                if ans == "y" || ans == "yes" {
                    app.save_doc();
                    app.new_document();
                } else if ans == "n" || ans == "no" {
                    app.new_document();
                } else {
                    app.info(app.t("msg.cancelled"));
                }
            }
        }
        return;
    }

    let tokens = lexer::tokenize(line);
    if tokens.is_empty() {
        return;
    }
    let name = tokens[0].as_str();

    // Undo / redo are handled separately
    if name == "undo" || name == "redo" {
        let before = app.log.len();
        let n: usize = tokens
            .get(1)
            .and_then(|s| s.parse().ok())
            .unwrap_or(1);
        if n == 0 {
            app.warn(app.t(if name == "undo" {
                "msg.zero_undo"
            } else {
                "msg.zero_redo"
            }));
            return;
        }
        if name == "undo" {
            if app.undo.len() < n {
                app.error(app.t("err.not_enough_undo"));
                return;
            }
            for _ in 0..n {
                let prev = app.undo.pop().unwrap();
                let cur = std::mem::replace(&mut app.doc, prev);
                app.redo.push(cur);
            }
        } else {
            if app.redo.len() < n {
                app.error(app.t("err.not_enough_redo"));
                return;
            }
            for _ in 0..n {
                let next = app.redo.pop().unwrap();
                let cur = std::mem::replace(&mut app.doc, next);
                app.undo.push(cur);
            }
        }
        app.dirty = true;
        app.rebuild();
        app.auto_save();
        silent_ok(app, before);
        return;
    }

    let snapshot = app.doc.clone();
    let before = app.log.len();
    match dispatch(app, &tokens, false) {
        Ok(changed) => {
            if changed {
                app.undo.push(snapshot);
                if app.undo.len() > 300 {
                    app.undo.remove(0);
                }
                app.redo.clear();
                app.dirty = true;
                app.rebuild();
                app.auto_save();
                silent_ok(app, before);
            }
        }
        Err(msg) => app.error(msg),
    }
}

/// Prints `执行` when a command succeeded without producing any output.
fn silent_ok(app: &mut App, before: usize) {
    if app.log.len() == before {
        let msg = app.t("msg.executed");
        app.info(msg);
    }
}

// ------------------------------------------------------------------ Utilities
fn missing(app: &App, n: usize) -> String {
    app.tf("err.missing_param", &[&n.to_string()])
}
fn invalid(app: &App, n: usize) -> String {
    app.tf("err.param_invalid", &[&n.to_string()])
}
fn need<'a>(app: &App, args: &'a [String], i: usize) -> Result<&'a str, String> {
    args.get(i)
        .map(|s| s.as_str())
        .ok_or_else(|| missing(app, i + 1))
}

const KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use",
    "where", "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final",
    "macro", "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
];

fn is_ident(s: &str) -> bool {
    let mut chars = s.chars();
    let Some(first) = chars.next() else {
        return false;
    };
    if !(first.is_alphabetic() || first == '_' || first == '\'') {
        return false;
    }
    if KEYWORDS.contains(&s) {
        return false;
    }
    chars.all(|c| c.is_alphanumeric() || c == '_' || c == '\'')
}

fn name_arg(s: &str) -> Option<Option<String>> {
    // Some(None) means anonymous
    if s == "_" {
        return Some(None);
    }
    if is_ident(s) {
        return Some(Some(s.to_string()));
    }
    None
}

fn is_type_token(s: &str) -> bool {
    matches!(s, "segment" | "ray" | "line" | "s" | "r" | "l")
}

fn color_string(c: Color) -> String {
    if c.a == 255 {
        format!("#{:02X}{:02X}{:02X}", c.r, c.g, c.b)
    } else {
        format!("#{:02X}{:02X}{:02X}{:02X}", c.r, c.g, c.b, c.a)
    }
}

fn point_string(p: V3) -> String {
    format!(
        "({},{},{})",
        expr::format_latex(p.x),
        expr::format_latex(p.y),
        expr::format_latex(p.z)
    )
}

fn env_of(app: &App) -> Env {
    Env {
        vars: app.scene.vars.clone(),
    }
}

pub fn open_default(path: &Path) {
    #[cfg(windows)]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", ""])
        .arg(path)
        .spawn();
    #[cfg(not(windows))]
    let _ = std::process::Command::new("xdg-open").arg(path).spawn();
}

/// Opens an URL with the default browser.
pub fn open_url(url: &str) {
    #[cfg(windows)]
    let _ = std::process::Command::new("cmd")
        .args(["/C", "start", "", url])
        .spawn();
    #[cfg(not(windows))]
    let _ = std::process::Command::new("xdg-open").arg(url).spawn();
}

fn reveal(path: &Path) {
    #[cfg(windows)]
    let _ = std::process::Command::new("explorer")
        .arg(format!("/select,{}", path.display()))
        .spawn();
    #[cfg(not(windows))]
    {
        if let Some(dir) = path.parent() {
            let _ = std::process::Command::new("xdg-open").arg(dir).spawn();
        }
    }
}

fn confirm_bool(s: &str) -> Option<bool> {
    match s.to_lowercase().as_str() {
        "true" | "t" | "1" | "on" => Some(true),
        "false" | "f" | "0" | "off" => Some(false),
        _ => None,
    }
}

// ------------------------------------------------------------------ Dispatch
fn dispatch(app: &mut App, tokens: &[String], edit: bool) -> Result<bool, String> {
    let name = tokens[0].as_str();
    let args = &tokens[1..];
    match name {
        "variable" | "v" => cmd_variable(app, args, edit),
        "point" | "p" => cmd_point(app, args, edit),
        "line" | "l" => cmd_line(app, args, edit, None),
        "segment" => cmd_line(app, args, edit, Some("segment")),
        "ray" => cmd_line(app, args, edit, Some("ray")),
        "plane" => cmd_plane(app, args, edit),
        "polygon" => cmd_polygon(app, args, edit),
        "arc" => cmd_arc(app, args, edit),
        "ball" => cmd_ball(app, args, edit),
        "circular-cylinder" | "cylinder" => cmd_cylinder(app, args, edit),
        "circular-cone" | "cone" => cmd_cone(app, args, edit),
        "function" | "f" => cmd_function(app, args, edit),
        "range" => cmd_range(app, args, edit),
        "vector" => cmd_vector(app, args, edit),
        "setting" => cmd_setting(app, args),
        "restore-setting-default" => cmd_restore(app),
        "language" | "lang" => cmd_language(app, args),
        "auto-save" => cmd_bool_setting(app, args, BoolSetting::AutoSave),
        "never-remind" => cmd_bool_setting(app, args, BoolSetting::NeverRemind),
        "auto-check-update" => cmd_bool_setting(app, args, BoolSetting::AutoCheckUpdate),
        "auto-update" => cmd_auto_update(app, args),
        "check-update" => cmd_check_update(app),
        "version" | "-v" => cmd_version(app),
        "open" => cmd_open(app, args),
        "new" => cmd_new(app, args),
        "document" | "doc" | "?" => cmd_document(app, args),
        "style" => cmd_style(app, args),
        "save" => {
            app.save_doc();
            Ok(false)
        }
        "edit" => {
            let inner = args.first().ok_or_else(|| missing(app, 1))?;
            let _ = inner;
            dispatch(app, args, true)
        }
        "data" => cmd_data(app, args),
        "show" => cmd_show(app, args),
        "delete" | "d" => cmd_delete(app, args),
        "define" | "def" => cmd_define(app, args),
        "view" => cmd_view(app, args),
        "cross-section" | "cs" => cmd_cross_section(app, args),
        "translate" | "move" => cmd_translate(app, args, edit),
        "symmetry" | "sym" => cmd_symmetry(app, args, edit),
        "rotate" => cmd_rotate(app, args, edit),
        "midpoint" | "mp" => cmd_midpoint(app, args, edit),
        "midperpendicular" | "mpl" => cmd_midperpendicular(app, args, edit),
        "parallel-line" | "pl" => cmd_parallel_line(app, args, edit),
        "parallel-plane" | "pp" => cmd_parallel_plane(app, args, edit),
        "vertical" | "ver" => cmd_vertical(app, args, edit),
        "angular-bisector" | "ab" => cmd_angular_bisector(app, args, edit),
        "angular-bisector-plane" | "abp" => cmd_angular_bisector_plane(app, args, edit),
        "angle" => cmd_angle(app, args),
        "area" | "S" => cmd_area(app, args),
        "length" => cmd_length(app, args),
        "unit-normal-vector" | "unv" => cmd_unv(app, args),
        _ => {
            // Custom functions
            if let Some((params, body)) = find_def(app, name) {
                let expanded = expand_def(app, &params, &body, args)?;
                let toks = lexer::tokenize(&expanded);
                if toks.is_empty() {
                    return Err(app.t("err.func_not_found"));
                }
                return dispatch(app, &toks, edit);
            }
            Err(app.t("err.func_not_found"))
        }
    }
}

fn find_def(app: &App, name: &str) -> Option<(String, String)> {
    for (k, v) in &app.doc.def {
        let head = k.split_whitespace().next().unwrap_or("");
        if head == name {
            return Some((k.clone(), v.clone()));
        }
    }
    for (k, v) in app.settings.defined() {
        let head = k.split_whitespace().next().unwrap_or("");
        if head == name {
            return Some((k, v));
        }
    }
    None
}

fn expand_def(
    app: &App,
    params: &str,
    body: &str,
    args: &[String],
) -> Result<String, String> {
    let placeholders: Vec<String> = lexer::tokenize(params)
        .into_iter()
        .filter(|t| t.starts_with('[') && t.ends_with(']'))
        .collect();
    let mut map = std::collections::HashMap::new();
    for (i, p) in placeholders.iter().enumerate() {
        if let Some(v) = args.get(i) {
            map.insert(p.clone(), v.clone());
        }
    }
    let mut out: Vec<String> = Vec::new();
    for t in lexer::tokenize(body) {
        if let Some(v) = map.get(&t) {
            out.push(v.clone());
        } else {
            out.push(t);
        }
    }
    let _ = app;
    Ok(out.join(" "))
}

// ------------------------------------------------------------------ Definitions
fn cmd_variable(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let value = need(app, args, 0)?.to_string();
    let env = env_of(app);
    if expr::eval_str(&value, &env.lookup()).is_none() {
        return Err(invalid(app, 1));
    }
    let name = need(app, args, 1)?.to_string();
    if !is_ident(&name) {
        return Err(invalid(app, 2));
    }
    let exists = app.doc.variable.contains(&name);
    if !exists && edit {
        return Err(app.tf("err.no_such_content", &[&name]));
    }
    if exists && !edit {
        return Err(app.t("err.dup_name"));
    }
    if app.doc.variable.get(&name) == Some(value.as_str()) {
        app.warn(app.t("msg.no_change"));
        return Ok(false);
    }
    app.doc.variable.set(Some(&name), value);
    Ok(true)
}

fn cmd_point(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let coord_s = need(app, args, 0)?.to_string();
    let env = env_of(app);
    let p = scene::parse_coord(&coord_s, &env).ok_or_else(|| invalid(app, 1))?;

    let mut idx = 1usize;
    let mut name: Option<String> = None;
    let mut anon = false;
    if idx < args.len() {
        let t = &args[idx];
        if t == "_" {
            anon = true;
            idx += 1;
        } else if is_ident(t) && (idx + 1 < args.len() || parse_color(t).is_none()) {
            name = Some(t.clone());
            idx += 1;
        }
    }
    let mut color = Color::rgba(0, 0, 0, 255);
    let mut has_color = false;
    if idx < args.len() {
        color = parse_color(&args[idx]).ok_or_else(|| invalid(app, idx + 1))?;
        has_color = true;
        idx += 1;
    }
    if idx < args.len() {
        app.warn(app.t("msg.extra_params"));
    }

    let key = if anon { None } else { name.clone() };
    let existing = key.as_ref().and_then(|n| {
        app.scene
            .points
            .get(n)
            .map(|q| q.sub(p).len() < 1e-9 && app.doc.point.contains(n))
    });
    if let Some(n) = &key {
        if app.doc.point.contains(n) && !edit {
            if existing == Some(true) {
                app.warn(app.tf("msg.dup_point", &[n]));
                return Ok(false);
            }
            return Err(app.t("err.dup_name"));
        }
    }
    let mut params = coord_s;
    if has_color {
        params.push(' ');
        params.push_str(&color_string(color));
    }
    app.doc.point.set(key.as_deref(), params);
    Ok(true)
}

fn split_optional_line_args(
    app: &App,
    args: &[String],
    start: usize,
    has_name: bool,
    scene_like: bool,
) -> (Option<String>, Option<String>, Option<String>, Option<String>, usize) {
    let mut idx = start;
    let mut range = None;
    let mut name = None;
    let mut kind = None;
    let mut color = None;
    while idx < args.len() {
        let t = &args[idx];
        if t.starts_with("{|") {
            if range.is_none() && scene_like {
                range = Some(t.clone());
            }
            idx += 1;
            continue;
        }
        if is_type_token(t) && kind.is_none() && (name.is_some() || t.len() > 1) {
            kind = Some(t.clone());
            idx += 1;
            continue;
        }
        if let Some(c) = parse_color(t) {
            if color.is_none() && (name.is_some() || idx + 1 >= args.len()) {
                color = Some(color_string(c));
                idx += 1;
                continue;
            }
        }
        if has_name && name.is_none() {
            if t == "_" {
                name = Some("_".to_string());
                idx += 1;
                continue;
            }
            if is_ident(t) {
                name = Some(t.clone());
                idx += 1;
                continue;
            }
        }
        // Unrecognized, ignore
        idx += 1;
    }
    let _ = app;
    (range, name, kind, color, idx)
}

fn cmd_line(
    app: &mut App,
    args: &[String],
    edit: bool,
    forced: Option<&str>,
) -> Result<bool, String> {
    let spec = need(app, args, 0)?.to_string();
    if !lexer::is_group(&spec) && !spec.contains('=') {
        return Err(invalid(app, 1));
    }
    // Validate
    let env = env_of(app);
    let (range, name, kind, color, _) = split_optional_line_args(app, args, 1, true, true);
    let mut params = spec.clone();
    if let Some(r) = &range {
        params.push(' ');
        params.push_str(r);
    }
    let kind = forced.map(|s| s.to_string()).or(kind);
    if let Some(k) = &kind {
        params.push(' ');
        params.push_str(k);
    }
    if let Some(c) = &color {
        params.push(' ');
        params.push_str(c);
    }
    // Check for duplicates
    let key = name.as_deref().filter(|n| *n != "_");
    if let Some(n) = key {
        if app.doc.line.contains(n) && !edit {
            return Err(app.t("err.dup_name"));
        }
    }
    // Try to parse
    if scene::parse_plane_tokens(&[spec.clone()], &env, &app.scene.points, &app.scene.lines, &app.scene.planes).is_some()
        && false
    {
        // Placeholder to avoid a false positive
    }
    app.doc.line.set(key, params);
    Ok(true)
}

fn cmd_plane(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    if args.is_empty() {
        return Err(missing(app, 1));
    }
    let mut spec_len = 1usize;
    if args[0].starts_with("n=") && args.len() > 1 {
        spec_len = 2;
    } else if args.len() >= 3 && args[..3].iter().all(|t| {
        scene::parse_coord(
            t,
            &Env {
                vars: app.scene.vars.clone(),
            },
        )
        .is_some()
            || app.scene.points.contains_key(t.as_str())
    }) {
        spec_len = 3;
    }
    let spec: Vec<String> = args[..spec_len].to_vec();
    let env = env_of(app);
    let pl = scene::parse_plane_tokens(
        &spec,
        &env,
        &app.scene.points,
        &app.scene.lines,
        &app.scene.planes,
    )
    .ok_or_else(|| invalid(app, 1))?;
    let _ = pl;
    let (range, name, _kind, color, _) =
        split_optional_line_args(app, args, spec_len, true, true);
    let mut params = spec.join(" ");
    if let Some(r) = &range {
        params.push(' ');
        params.push_str(r);
    }
    if let Some(c) = &color {
        params.push(' ');
        params.push_str(c);
    }
    let key = name.as_deref().filter(|n| *n != "_");
    if let Some(n) = key {
        if app.doc.plane.contains(n) && !edit {
            return Err(app.t("err.dup_name"));
        }
    }
    app.doc.plane.set(key, params);
    Ok(true)
}

fn cmd_polygon(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let pipe = args.iter().position(|t| t == "|");
    let (point_args, tail): (&[String], &[String]) = match pipe {
        Some(p) => (&args[..p], args.get(p + 1..).unwrap_or(&[])),
        None => (args, &[]),
    };
    if point_args.is_empty() {
        return Err(missing(app, 1));
    }
    if point_args.len() < 3 {
        return Err(missing(app, point_args.len() + 1));
    }
    let mut pts = Vec::new();
    for (i, t) in point_args.iter().enumerate() {
        let p = resolve_point_any(app, t).ok_or_else(|| invalid(app, i + 1))?;
        pts.push(p);
    }
    if !points_coplanar(&pts) {
        return Err(app.t("err.not_coplanar"));
    }
    let mut name: Option<String> = None;
    let mut color = Color::rgba(0, 0, 0, 0x88);
    let mut has_color = false;
    let mut idx = 0usize;
    if idx < tail.len() {
        if let Some(n) = name_arg(&tail[idx]) {
            name = n;
            idx += 1;
        }
    }
    if idx < tail.len() {
        color = parse_color(&tail[idx]).ok_or_else(|| invalid(app, point_args.len() + 2))?;
        has_color = true;
        idx += 1;
    }
    let key = name.clone();
    if let Some(n) = &key {
        if app.doc.polygon.contains(n) && !edit {
            if same_polygon(app, n, &pts) {
                app.warn(app.tf("msg.dup_polygon", &[n]));
                return Ok(false);
            }
            return Err(app.t("err.dup_name"));
        }
    }
    let mut params = point_args.join(" ");
    if has_color {
        params.push(' ');
        params.push_str(&color_string(color));
    }
    app.doc.polygon.set(key.as_deref(), params);
    Ok(true)
}

fn points_coplanar(pts: &[V3]) -> bool {
    if pts.len() < 3 {
        return false;
    }
    let mut n = V3::ZERO;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        n.x += (a.y - b.y) * (a.z + b.z);
        n.y += (a.z - b.z) * (a.x + b.x);
        n.z += (a.x - b.x) * (a.y + b.y);
    }
    if n.len() < 1e-9 {
        return false;
    }
    let n = n.norm();
    let base = pts[0];
    pts.iter().all(|p| n.dot(p.sub(base)).abs() < 1e-6)
}

fn same_polygon(app: &App, name: &str, pts: &[V3]) -> bool {
    let Some(params) = app.doc.polygon.get(name) else {
        return false;
    };
    let mut stored = Vec::new();
    for t in lexer::tokenize(params) {
        if let Some(p) = resolve_point_any(app, &t) {
            stored.push(p);
        }
    }
    stored.len() == pts.len()
        && stored
            .iter()
            .zip(pts.iter())
            .all(|(a, b)| a.sub(*b).len() < 1e-9)
}

fn cmd_arc(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let spec = need(app, args, 0)?.to_string();
    if !lexer::is_group(&spec) {
        return Err(invalid(app, 1));
    }
    let (range, name, _kind, color, _) = split_optional_line_args(app, args, 1, true, true);
    let mut params = spec.clone();
    if let Some(r) = &range {
        params.push(' ');
        params.push_str(r);
    }
    if let Some(c) = &color {
        params.push(' ');
        params.push_str(c);
    }
    let key = name.as_deref().filter(|n| *n != "_");
    if let Some(n) = key {
        if app.doc.arc.contains(n) && !edit {
            return Err(app.t("err.dup_name"));
        }
    }
    app.doc.arc.set(key, params);
    Ok(true)
}

fn cmd_ball(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let spec = need(app, args, 0)?.to_string();
    if !lexer::is_group(&spec) {
        return Err(invalid(app, 1));
    }
    let (range, name, _kind, color, _) = split_optional_line_args(app, args, 1, true, true);
    let mut params = spec.clone();
    if let Some(r) = &range {
        params.push(' ');
        params.push_str(r);
    }
    if let Some(c) = &color {
        params.push(' ');
        params.push_str(c);
    }
    let key = name.as_deref().filter(|n| *n != "_");
    if let Some(n) = key {
        if app.doc.ball.contains(n) && !edit {
            return Err(app.t("err.dup_name"));
        }
    }
    app.doc.ball.set(key, params);
    Ok(true)
}

fn same_first_three(a: &str, b: &str) -> bool {
    let ta: Vec<String> = lexer::tokenize(a).into_iter().take(3).collect();
    let tb: Vec<String> = lexer::tokenize(b).into_iter().take(3).collect();
    ta == tb
}

fn cmd_cylinder(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let a = need(app, args, 0)?.to_string();
    let b = need(app, args, 1)?.to_string();
    let r = need(app, args, 2)?.to_string();
    let env = env_of(app);
    let base = resolve_point_any(app, &a).ok_or_else(|| invalid(app, 1))?;
    let top = resolve_point_any(app, &b).ok_or_else(|| invalid(app, 2))?;
    if env.value(&r).filter(|v| *v > 0.0).is_none() {
        return Err(invalid(app, 3));
    }
    if base.sub(top).len() < 1e-9 {
        return Err(app.t("err.same_center_cylinder"));
    }
    let (_range, name, _kind, color, _) = split_optional_line_args(app, args, 3, true, false);
    let mut params = format!("{} {} {}", a, b, r);
    if let Some(c) = &color {
        params.push(' ');
        params.push_str(c);
    }
    let key = name.as_deref().filter(|n| *n != "_");
    if let Some(n) = key {
        if app.doc.cylinder.contains(n) && !edit {
            if same_first_three(app.doc.cylinder.get(n).unwrap_or(""), &params) {
                app.warn(app.tf("msg.dup_cylinder", &[n]));
                return Ok(false);
            }
            return Err(app.t("err.dup_name"));
        }
    }
    app.doc.cylinder.set(key, params);
    Ok(true)
}

fn cmd_cone(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let a = need(app, args, 0)?.to_string();
    let b = need(app, args, 1)?.to_string();
    let r = need(app, args, 2)?.to_string();
    let env = env_of(app);
    let base = resolve_point_any(app, &a).ok_or_else(|| invalid(app, 1))?;
    let apex = resolve_point_any(app, &b).ok_or_else(|| invalid(app, 2))?;
    if env.value(&r).filter(|v| *v > 0.0).is_none() {
        return Err(invalid(app, 3));
    }
    if base.sub(apex).len() < 1e-9 {
        return Err(app.t("err.same_center_cone"));
    }
    let (_range, name, _kind, color, _) = split_optional_line_args(app, args, 3, true, false);
    let mut params = format!("{} {} {}", a, b, r);
    if let Some(c) = &color {
        params.push(' ');
        params.push_str(c);
    }
    let key = name.as_deref().filter(|n| *n != "_");
    if let Some(n) = key {
        if app.doc.cone.contains(n) && !edit {
            if same_first_three(app.doc.cone.get(n).unwrap_or(""), &params) {
                app.warn(app.tf("msg.dup_cone", &[n]));
                return Ok(false);
            }
            return Err(app.t("err.dup_name"));
        }
    }
    app.doc.cone.set(key, params);
    Ok(true)
}

fn cmd_function(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    if args.is_empty() {
        return Err(missing(app, 1));
    }
    let env = env_of(app);
    // Function expressions may contain spaces (e.g. `z=x+\sin y`), find the
    // longest prefix that yields an actual surface (a non-empty grid).
    let mut split = 0usize;
    let mut eq = String::new();
    if let Some(inner) = lexer::group_inner(&args[0]) {
        match scene::build_surface(&inner, &Range::default(), &env) {
            Some((grid, _)) if grid.iter().flatten().count() > 0 => {
                eq = inner;
                split = 1;
            }
            _ => return Err(invalid(app, 1)),
        }
    } else {
        let mut valid: Vec<usize> = Vec::new();
        for n in 1..=args.len() {
            let cand = args[..n].join(" ");
            if let Some((grid, _)) = scene::build_surface(&cand, &Range::default(), &env) {
                if grid.iter().flatten().count() > 0 {
                    valid.push(n);
                }
            }
        }
        let Some(&longest) = valid.last() else {
            return Err(invalid(app, 1));
        };
        let mut chosen = longest;
        // A trailing identifier is almost always the content name, so prefer
        // the prefix without it when that prefix is a valid surface itself.
        if args.len() >= 2
            && is_ident(args.last().unwrap())
            && valid.contains(&(args.len() - 1))
        {
            chosen = args.len() - 1;
        }
        split = chosen;
        eq = args[..chosen].join(" ");
    }
    if split == 0 {
        return Err(invalid(app, 1));
    }
    let (range, name, _kind, color, _) = split_optional_line_args(app, args, split, true, true);
    let mut params = format!("{{|{}}}", eq);
    if let Some(r) = &range {
        params.push(' ');
        params.push_str(r);
    }
    if let Some(c) = &color {
        params.push(' ');
        params.push_str(c);
    }
    let key = name.as_deref().filter(|n| *n != "_");
    if let Some(n) = key {
        if app.doc.function.contains(n) && !edit {
            return Err(app.t("err.dup_name"));
        }
    }
    app.doc.function.set(key, params);
    Ok(true)
}

fn cmd_range(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let spec = need(app, args, 0)?.to_string();
    if !lexer::is_group(&spec) {
        return Err(invalid(app, 1));
    }
    let name = need(app, args, 1)?.to_string();
    if !is_ident(&name) {
        return Err(invalid(app, 2));
    }
    if app.doc.range.contains(&name) && !edit {
        return Err(app.t("err.dup_name"));
    }
    app.doc.range.set(Some(&name), spec);
    Ok(true)
}

fn cmd_vector(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let coord = need(app, args, 0)?.to_string();
    let name = need(app, args, 1)?.to_string();
    if !is_ident(&name) {
        return Err(invalid(app, 2));
    }
    let env = env_of(app);
    if scene::parse_coord(&coord, &env).is_none() {
        return Err(invalid(app, 1));
    }
    if app.doc.vector.contains(&name) && !edit {
        return Err(app.t("err.dup_name"));
    }
    app.doc.vector.set(Some(&name), coord);
    Ok(true)
}

// ------------------------------------------------------------------ Settings
fn cmd_setting(app: &mut App, args: &[String]) -> Result<bool, String> {
    let path = crate::doc::settings_path();
    if !path.exists() {
        return Err(app.t("err.file_lost"));
    }
    let mode = args.get(0).map(|s| s.as_str()).unwrap_or("0");
    match mode {
        "1" => reveal(&path),
        _ => open_default(&path),
    }
    Ok(false)
}

fn cmd_restore(app: &mut App) -> Result<bool, String> {
    app.pending_confirm = Some(Confirm {
        question: app.t("confirm.restore"),
        kind: ConfirmKind::RestoreSettings,
    });
    let q = app.t("confirm.restore");
    app.info(q);
    Ok(false)
}

fn cmd_language(app: &mut App, args: &[String]) -> Result<bool, String> {
    let lang = need(app, args, 0)?.to_lowercase();
    let supported = ["zh-cn", "en-us"];
    let known = ["zh-cn", "zh-hk", "zh-tw", "en-us", "en-uk"];
    if !known.contains(&lang.as_str()) {
        return Err(invalid(app, 1));
    }
    if !supported.contains(&lang.as_str()) {
        app.warn(app.t("msg.lang_unsupported"));
        return Ok(false);
    }
    if app.settings.language == lang {
        app.warn(app.t("msg.same_language"));
        return Ok(false);
    }
    app.settings.language = lang.clone();
    let _ = app.settings.save(&crate::doc::settings_path());
    app.locale = crate::i18n::Locale::load(&lang);
    Ok(false)
}

enum BoolSetting {
    AutoSave,
    NeverRemind,
    AutoCheckUpdate,
}

fn cmd_bool_setting(app: &mut App, args: &[String], which: BoolSetting) -> Result<bool, String> {
    let key = match which {
        BoolSetting::AutoSave => "auto-save",
        BoolSetting::NeverRemind => "never-remind",
        BoolSetting::AutoCheckUpdate => "auto-check-update",
    };
    let cur = match which {
        BoolSetting::AutoSave => app.settings.auto_save,
        BoolSetting::NeverRemind => app.settings.never_remind,
        BoolSetting::AutoCheckUpdate => app.settings.auto_check_update,
    };
    if args.is_empty() {
        let v = if cur { "true" } else { "false" };
        app.info(format!("{}: {}", key, v));
        return Ok(false);
    }
    let v = confirm_bool(&args[0]).ok_or_else(|| invalid(app, 1))?;
    if v == cur {
        app.warn(app.t("msg.same_setting"));
        return Ok(false);
    }
    match which {
        BoolSetting::AutoSave => app.settings.auto_save = v,
        BoolSetting::NeverRemind => app.settings.never_remind = v,
        BoolSetting::AutoCheckUpdate => app.settings.auto_check_update = v,
    }
    let _ = app.settings.save(&crate::doc::settings_path());
    Ok(false)
}

fn cmd_auto_update(app: &mut App, args: &[String]) -> Result<bool, String> {
    if args.is_empty() {
        let v = if app.settings.auto_update { "true" } else { "false" };
        app.info(format!("auto-update: {}", v));
        return Ok(false);
    }
    let v = confirm_bool(&args[0]).ok_or_else(|| invalid(app, 1))?;
    if v == app.settings.auto_update {
        app.warn(app.t("msg.same_setting"));
        return Ok(false);
    }
    if v && !app.settings.auto_check_update {
        return Err(app.t("err.auto_update_requires_check"));
    }
    app.settings.auto_update = v;
    let _ = app.settings.save(&crate::doc::settings_path());
    Ok(false)
}

fn cmd_check_update(app: &mut App) -> Result<bool, String> {
    match app.check_update_blocking() {
        Ok(latest) => {
            if crate::app::version_is_newer(&latest, APP_VERSION) {
                let q = app.tf("msg.new_version", &[&latest]);
                app.info(q.clone());
                app.pending_confirm = Some(Confirm {
                    question: q,
                    kind: ConfirmKind::Update(latest),
                });
            } else {
                app.info(app.t("msg.up_to_date"));
            }
        }
        Err(UpdateError::Network) => return Err(app.t("err.network")),
        Err(UpdateError::Server) => return Err(app.t("err.server")),
    }
    Ok(false)
}

fn cmd_version(app: &mut App) -> Result<bool, String> {
    app.info(APP_VERSION.to_string());
    Ok(false)
}

fn cmd_open(app: &mut App, args: &[String]) -> Result<bool, String> {
    let raw = need(app, args, 0)?.to_string();
    let mode = args.get(1).map(|s| s.as_str()).unwrap_or("0");
    if mode != "0" && mode != "1" {
        return Err(invalid(app, 2));
    }
    let path = PathBuf::from(&raw);
    if !path.is_file() {
        return Err(invalid(app, 1));
    }
    if path
        .extension()
        .map(|e| !e.eq_ignore_ascii_case("vinds3d"))
        .unwrap_or(true)
    {
        return Err(app.t("err.file_format"));
    }
    let same = app
        .path
        .as_ref()
        .map(|p| p == &path)
        .unwrap_or(false);
    if mode == "1" {
        if same {
            app.warn(app.t("msg.same_file"));
            return Ok(false);
        }
        if app.dirty {
            let q = app.t("confirm.unsaved");
            app.info(q.clone());
            app.pending_confirm = Some(Confirm {
                question: q,
                kind: ConfirmKind::SaveBeforeOpen(path),
            });
        } else {
            app.open_replace(path);
        }
    } else {
        if same {
            app.warn(app.t("msg.same_file"));
        }
        app.open_in_new_window(&path);
    }
    Ok(false)
}

fn cmd_new(app: &mut App, args: &[String]) -> Result<bool, String> {
    let mode = args.first().map(|s| s.as_str()).unwrap_or("0");
    if mode != "0" && mode != "1" {
        return Err(invalid(app, 1));
    }
    if args.len() > 1 {
        return Err(app.t("msg.extra_params"));
    }
    if mode == "1" {
        if app.dirty {
            let q = app.t("confirm.unsaved");
            app.info(q.clone());
            app.pending_confirm = Some(Confirm {
                question: q,
                kind: ConfirmKind::SaveBeforeNew,
            });
        } else {
            app.new_document();
        }
    } else {
        app.open_new_window();
    }
    Ok(false)
}

fn cmd_document(app: &mut App, args: &[String]) -> Result<bool, String> {
    let name = args.first().map(|s| s.as_str()).unwrap_or("");
    if args.len() > 2 {
        return Err(app.t("msg.extra_params"));
    }
    let online = match args.get(1) {
        None => false,
        Some(v) => match v.to_lowercase().as_str() {
            "true" | "t" | "1" | "on" | "yes" | "y" => true,
            "false" | "f" | "0" | "off" | "no" | "n" => false,
            _ => return Err(invalid(app, 2)),
        },
    };
    app.open_doc(name, online);
    Ok(false)
}

fn cmd_style(app: &mut App, args: &[String]) -> Result<bool, String> {
    if args.is_empty() {
        app.info(format!("style: {}", app.settings.style));
        return Ok(false);
    }
    let v: i8 = args[0]
        .parse()
        .map_err(|_| invalid(app, 1))?;
    if !(-1..=1).contains(&v) {
        return Err(invalid(app, 1));
    }
    if v == app.settings.style {
        app.warn(app.t("msg.same_setting"));
        return Ok(false);
    }
    app.settings.style = v;
    let _ = app.settings.save(&crate::doc::settings_path());
    Ok(false)
}

// ------------------------------------------------------------------ General
fn cmd_data(app: &mut App, args: &[String]) -> Result<bool, String> {
    let last = need(app, args, 0)?.to_string();
    let (kind, name) = if args.len() >= 2 {
        (Some(args[0].as_str()), args[1].as_str())
    } else {
        (None, last.as_str())
    };
    let mut found: Option<(String, String)> = None;
    let try_named = |kind: &str, named: &crate::doc::Named| -> Option<String> {
        named.get(name).map(|s| s.to_string())
    };
    let kinds: &[&str] = match kind {
        Some("v") => &["variable"],
        Some("p") => &["point"],
        Some("l") | Some("line") => &["line"],
        Some("plane") | Some("pl") => &["plane"],
        Some("polygon") => &["polygon"],
        Some("arc") => &["arc"],
        Some("ball") => &["ball"],
        Some("cylinder") | Some("circular-cylinder") => &["cylinder"],
        Some("cone") | Some("circular-cone") => &["cone"],
        Some("f") | Some("function") => &["function"],
        Some("range") => &["range"],
        Some("vector") => &["vector"],
        _ => &[
            "point",
            "line",
            "plane",
            "polygon",
            "arc",
            "ball",
            "cylinder",
            "cone",
            "function",
            "range",
            "vector",
            "variable",
        ],
    };
    for k in kinds {
        let src = match *k {
            "point" => &app.doc.point,
            "line" => &app.doc.line,
            "plane" => &app.doc.plane,
            "polygon" => &app.doc.polygon,
            "arc" => &app.doc.arc,
            "ball" => &app.doc.ball,
            "cylinder" | "circular-cylinder" => &app.doc.cylinder,
            "cone" | "circular-cone" => &app.doc.cone,
            "function" => &app.doc.function,
            "range" => &app.doc.range,
            "vector" => &app.doc.vector,
            _ => &app.doc.variable,
        };
        if let Some(v) = try_named(k, src) {
            found = Some((name.to_string(), v));
            break;
        }
    }
    match found {
        Some((n, v)) => {
            app.info(format!("\"{}\": \"{}\"", n, v));
            Ok(false)
        }
        None => Err(app.t("err.content_not_found")),
    }
}

fn cmd_delete(app: &mut App, args: &[String]) -> Result<bool, String> {
    let kind = need(app, args, 0)?.to_string();
    let target = need(app, args, 1)?.to_string();
    let bucket = match kind.as_str() {
        "p" | "point" => &mut app.doc.point,
        "l" | "line" | "segment" | "ray" => &mut app.doc.line,
        "plane" | "pl" => &mut app.doc.plane,
        "polygon" => &mut app.doc.polygon,
        "arc" => &mut app.doc.arc,
        "ball" => &mut app.doc.ball,
        "cylinder" | "circular-cylinder" => &mut app.doc.cylinder,
        "cone" | "circular-cone" => &mut app.doc.cone,
        "f" | "function" => &mut app.doc.function,
        "range" => &mut app.doc.range,
        "vector" => &mut app.doc.vector,
        "v" | "variable" => &mut app.doc.variable,
        _ => return Err(invalid(app, 1)),
    };
    let mut removed = false;
    if bucket.contains(&target) {
        bucket.remove(&target);
        removed = true;
    } else if bucket.remove_anon(&target) {
        removed = true;
    }
    if !removed {
        app.warn(app.t("msg.delete_not_found"));
        return Ok(false);
    }
    Ok(true)
}

fn cmd_show(app: &mut App, args: &[String]) -> Result<bool, String> {
    let kind = need(app, args, 0)?.to_string();
    let (named, anon) = {
        let bucket = match kind.as_str() {
            "p" | "point" => &app.doc.point,
            "l" | "line" | "segment" | "ray" => &app.doc.line,
            "plane" | "pl" => &app.doc.plane,
            "polygon" => &app.doc.polygon,
            "arc" => &app.doc.arc,
            "ball" => &app.doc.ball,
            "cylinder" | "circular-cylinder" => &app.doc.cylinder,
            "cone" | "circular-cone" => &app.doc.cone,
            "f" | "function" => &app.doc.function,
            "range" => &app.doc.range,
            "vector" => &app.doc.vector,
            "v" | "variable" => &app.doc.variable,
            _ => return Err(invalid(app, 1)),
        };
        (bucket.named.clone(), bucket.anon.clone())
    };
    if named.is_empty() && anon.is_empty() {
        app.warn(app.t("msg.show_empty"));
        return Ok(false);
    }
    for (name, params) in &named {
        app.info(format!("{}: {}", name, params));
    }
    for params in &anon {
        app.info(format!("_: {}", params));
    }
    Ok(false)
}

fn cmd_define(app: &mut App, args: &[String]) -> Result<bool, String> {
    let mut idx = 0usize;
    let mut mode = 0i32;
    if idx < args.len() {
        if let Ok(m) = args[idx].parse::<i32>() {
            if m == 0 || m == 1 {
                mode = m;
                idx += 1;
            }
        }
    }
    let name_tok = args.get(idx).ok_or_else(|| missing(app, 2))?;
    let body_tok = args
        .get(idx + 1)
        .ok_or_else(|| missing(app, 3))?;
    let name_inner = lexer::group_inner(name_tok).ok_or_else(|| invalid(app, 2))?;
    let body_inner = lexer::group_inner(body_tok).ok_or_else(|| invalid(app, 3))?;
    let head = name_inner.split_whitespace().next().unwrap_or("");
    if !is_ident(head) {
        return Err(app.t("err.bad_ident"));
    }
    if mode == 0 {
        app.warn(app.t("msg.defined_local"));
    }
    if mode == 0 {
        if let Some(slot) = app.doc.def.iter_mut().find(|(k, _)| {
            k.split_whitespace().next().unwrap_or("") == head
        }) {
            if slot.1 == body_inner {
                app.warn(app.tf("msg.dup_function", &[head]));
                return Ok(false);
            }
            slot.0 = name_inner;
            slot.1 = body_inner;
            return Ok(true);
        }
        app.doc.def.push((name_inner, body_inner));
    } else {
        app.settings
            .define
            .insert(name_inner, serde_json::Value::String(body_inner));
        let _ = app.settings.save(&crate::doc::settings_path());
    }
    Ok(true)
}

fn cmd_view(app: &mut App, args: &[String]) -> Result<bool, String> {
    let v = need(app, args, 0)?.to_string();
    let before = (app.camera.yaw, app.camera.pitch, app.camera.projection);
    app.camera
        .apply_view(&v)
        .map_err(|_| invalid(app, 1))?;
    if (app.camera.yaw, app.camera.pitch, app.camera.projection) == before {
        app.warn(app.t("msg.same_view"));
        return Ok(false);
    }
    app.doc.view = Some(v);
    Ok(true)
}

fn cmd_cross_section(app: &mut App, args: &[String]) -> Result<bool, String> {
    if args.is_empty() {
        return Err(missing(app, 1));
    }
    let spec = args.join(" ");
    let env = env_of(app);
    scene::parse_plane_tokens(
        args,
        &env,
        &app.scene.points,
        &app.scene.lines,
        &app.scene.planes,
    )
    .ok_or_else(|| invalid(app, 1))?;
    if app.doc.cross_section.as_deref() == Some(spec.as_str()) {
        app.warn(app.t("msg.same_cs"));
        return Ok(false);
    }
    app.doc.cross_section = Some(spec);
    Ok(true)
}

// ------------------------------------------------------------------ Helpers
fn add_point(
    app: &mut App,
    name: Option<String>,
    p: V3,
    color: Color,
    edit: bool,
) -> Result<bool, String> {
    if let Some(n) = &name {
        if app.doc.point.contains(n) && !edit {
            return Err(app.t("err.dup_name"));
        }
    }
    let params = format!("{} {}", point_string(p), color_string(color));
    app.doc.point.set(name.as_deref(), params);
    if let Some(n) = &name {
        app.scene.points.insert(n.clone(), p);
    }
    Ok(true)
}

fn add_line(
    app: &mut App,
    name: Option<String>,
    a: V3,
    b: V3,
    kind: LineKind,
    color: Color,
    edit: bool,
) -> Result<bool, String> {
    if let Some(n) = &name {
        if app.doc.line.contains(n) && !edit {
            return Err(app.t("err.dup_name"));
        }
    }
    let kind_s = match kind {
        LineKind::Line => "line",
        LineKind::Segment => "segment",
        LineKind::Ray => "ray",
    };
    let params = format!(
        "{} {} {} {}",
        point_string(a),
        point_string(b),
        kind_s,
        color_string(color)
    );
    app.doc.line.set(name.as_deref(), params);
    if let Some(n) = &name {
        app.scene.lines.insert(
            n.clone(),
            LineData {
                p: a,
                dir: b.sub(a).norm(),
                kind,
                t: (0.0, b.sub(a).len()),
                color,
            },
        );
    }
    Ok(true)
}

fn add_plane(
    app: &mut App,
    name: Option<String>,
    pl: Plane,
    color: Color,
    edit: bool,
) -> Result<bool, String> {
    if let Some(n) = &name {
        if app.doc.plane.contains(n) && !edit {
            return Err(app.t("err.dup_name"));
        }
    }
    let p = pl.n.mul(pl.d);
    let params = format!(
        "n={} {} {}",
        point_string(pl.n),
        point_string(p),
        color_string(color)
    );
    app.doc.plane.set(name.as_deref(), params);
    if let Some(n) = &name {
        app.scene.planes.insert(n.clone(), pl);
    }
    Ok(true)
}

// ------------------------------------------------------------------ Transforms
fn resolve_point_any(app: &App, s: &str) -> Option<V3> {
    if let Some(p) = app.scene.points.get(s.trim()) {
        return Some(*p);
    }
    let env = env_of(app);
    scene::parse_coord(s, &env)
}

fn resolve_line_any(app: &App, s: &str) -> Option<LineData> {
    if let Some(l) = app.scene.lines.get(s.trim()) {
        return Some(l.clone());
    }
    None
}

fn resolve_plane_any(app: &App, s: &str) -> Option<Plane> {
    if let Some(p) = app.scene.planes.get(s.trim()) {
        return Some(*p);
    }
    let env = env_of(app);
    scene::parse_plane_tokens(&[s.to_string()], &env, &app.scene.points, &app.scene.lines, &app.scene.planes)
}

fn foot_on_line(p: V3, l: &LineData) -> V3 {
    let t = p.sub(l.p).dot(l.dir);
    l.p.add(l.dir.mul(t))
}

fn foot_on_plane(p: V3, pl: &Plane) -> V3 {
    p.sub(pl.n.mul(pl.signed_dist(p)))
}

fn cmd_translate(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let a = need(app, args, 0)?;
    let b = need(app, args, 1)?;
    let p = resolve_point_any(app, a).ok_or_else(|| invalid(app, 1))?;
    let v = resolve_point_any(app, b).ok_or_else(|| invalid(app, 2))?;
    let mut idx = 2usize;
    let mut name = None;
    if idx < args.len() {
        if let Some(n) = name_arg(&args[idx]) {
            name = n;
            idx += 1;
        }
    }
    let color = args
        .get(idx)
        .and_then(|s| parse_color(s))
        .unwrap_or(Color::rgba(0, 0, 0, 255));
    add_point(app, name, p.add(v), color, edit)
}

fn cmd_symmetry(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let content = need(app, args, 0)?;
    let center = need(app, args, 1)?;
    let mut idx = 2usize;
    let mut name = None;
    if idx < args.len() {
        if let Some(n) = name_arg(&args[idx]) {
            name = n;
            idx += 1;
        }
    }
    let color = args
        .get(idx)
        .and_then(|s| parse_color(s))
        .unwrap_or(Color::rgba(0, 0, 0, 255));

    // The center is a point
    if let Some(c) = resolve_point_any(app, center) {
        if let Some(p) = resolve_point_any(app, content) {
            return add_point(app, name, c.mul(2.0).sub(p), color, edit);
        }
        if let Some(l) = resolve_line_any(app, content) {
            let a = l.p.mul(2.0).sub(l.p).add(l.p);
            let _ = a;
            let p1 = l.p;
            let p2 = l.p.add(l.dir);
            let q1 = c.mul(2.0).sub(p1);
            let q2 = c.mul(2.0).sub(p2);
            return add_line(app, name, q1, q2, l.kind, color, edit);
        }
        if let Some(pl) = resolve_plane_any(app, content) {
            let p = pl.n.mul(pl.d);
            let np = c.mul(2.0).sub(p);
            let n2 = pl.n.mul(-1.0);
            if let Some(npl) = Plane::from_point_normal(np, n2) {
                return add_plane(app, name, npl, color, edit);
            }
        }
        return Err(invalid(app, 1));
    }
    // The center is a line (axial symmetry)
    if let Some(l) = resolve_line_any(app, center) {
        if let Some(p) = resolve_point_any(app, content) {
            let f = foot_on_line(p, &l);
            return add_point(app, name, f.mul(2.0).sub(p), color, edit);
        }
        return Err(invalid(app, 1));
    }
    // The center is a plane (mirror symmetry)
    if let Some(pl) = resolve_plane_any(app, center) {
        if let Some(p) = resolve_point_any(app, content) {
            let f = foot_on_plane(p, &pl);
            return add_point(app, name, f.mul(2.0).sub(p), color, edit);
        }
        if let Some(l) = resolve_line_any(app, content) {
            let f = foot_on_plane(l.p, &pl);
            let q1 = f.mul(2.0).sub(l.p);
            let f2 = foot_on_plane(l.p.add(l.dir), &pl);
            let q2 = f2.mul(2.0).sub(l.p.add(l.dir));
            return add_line(app, name, q1, q2, l.kind, color, edit);
        }
        return Err(invalid(app, 1));
    }
    Err(invalid(app, 2))
}

fn rotate_point(p: V3, center: V3, n: V3, ang: f64) -> V3 {
    let v = p.sub(center);
    let n = n.norm();
    let cos = ang.cos();
    let sin = ang.sin();
    let r = v.mul(cos)
        .add(n.cross(v).mul(sin))
        .add(n.mul(n.dot(v) * (1.0 - cos)));
    center.add(r)
}

fn cmd_rotate(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let c = resolve_point_any(app, need(app, args, 0)?).ok_or_else(|| invalid(app, 1))?;
    let p = resolve_point_any(app, need(app, args, 1)?).ok_or_else(|| invalid(app, 2))?;
    let ang_s = need(app, args, 2)?;
    let env = env_of(app);
    let ang = if let Some(d) = ang_s.strip_suffix('d') {
        env.value(d).ok_or_else(|| invalid(app, 3))?.to_radians()
    } else {
        env.value(ang_s).ok_or_else(|| invalid(app, 3))?
    };
    let mut idx = 3usize;
    let pl = if idx < args.len() {
        resolve_plane_any(app, &args[idx])
    } else {
        None
    };
    let pl = match pl {
        Some(p) => {
            idx += 1;
            p
        }
        None => Plane::from_point_normal(V3::ZERO, V3::new(0.0, 0.0, 1.0)).unwrap(),
    };
    let mut name = None;
    if idx < args.len() {
        if let Some(n) = name_arg(&args[idx]) {
            name = n;
            idx += 1;
        }
    }
    let color = args
        .get(idx)
        .and_then(|s| parse_color(s))
        .unwrap_or(Color::rgba(0, 0, 0, 255));
    add_point(app, name, rotate_point(p, c, pl.n, ang), color, edit)
}

fn cmd_midpoint(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let a = resolve_point_any(app, need(app, args, 0)?).ok_or_else(|| invalid(app, 1))?;
    let target = need(app, args, 1)?.to_string();
    let mid = if let Some(b) = resolve_point_any(app, &target) {
        a.add(b).mul(0.5)
    } else if let Some(l) = resolve_line_any(app, &target) {
        a.add(foot_on_line(a, &l)).mul(0.5)
    } else if let Some(pl) = resolve_plane_any(app, &target) {
        a.add(foot_on_plane(a, &pl)).mul(0.5)
    } else {
        return Err(invalid(app, 2));
    };
    let mut idx = 2usize;
    let mut name = None;
    if idx < args.len() {
        if let Some(n) = name_arg(&args[idx]) {
            name = n;
            idx += 1;
        }
    }
    let color = args
        .get(idx)
        .and_then(|s| parse_color(s))
        .unwrap_or(Color::rgba(0, 0, 0, 255));
    add_point(app, name, mid, color, edit)
}

fn cmd_midperpendicular(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let a = resolve_point_any(app, need(app, args, 0)?).ok_or_else(|| invalid(app, 1))?;
    let target = need(app, args, 1)?.to_string();
    let (mid, dir) = if let Some(b) = resolve_point_any(app, &target) {
        let d = b.sub(a);
        if d.is_zero() {
            return Err(invalid(app, 2));
        }
        let perp = d.cross(V3::new(0.0, 0.0, 1.0));
        let perp = if perp.is_zero() {
            d.cross(V3::new(0.0, 1.0, 0.0))
        } else {
            perp
        };
        (a.add(b).mul(0.5), perp.norm())
    } else if let Some(l) = resolve_line_any(app, &target) {
        let foot = foot_on_line(a, &l);
        let d = foot.sub(a);
        if d.is_zero() {
            return Err(invalid(app, 2));
        }
        let perp = d.cross(l.dir);
        (a.add(foot).mul(0.5), perp.norm())
    } else if let Some(pl) = resolve_plane_any(app, &target) {
        let foot = foot_on_plane(a, &pl);
        let d = foot.sub(a);
        if d.is_zero() {
            return Err(invalid(app, 2));
        }
        (a.add(foot).mul(0.5), pl.n.cross(d).norm())
    } else {
        return Err(invalid(app, 2));
    };
    let mut idx = 2usize;
    let mut name = None;
    if idx < args.len() {
        if let Some(n) = name_arg(&args[idx]) {
            name = n;
            idx += 1;
        }
    }
    let color = args
        .get(idx)
        .and_then(|s| parse_color(s))
        .unwrap_or(Color::rgba(0, 0, 0, 255));
    add_line(app, name, mid, mid.add(dir), LineKind::Line, color, edit)
}

fn cmd_parallel_line(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let a = resolve_point_any(app, need(app, args, 0)?).ok_or_else(|| invalid(app, 1))?;
    let target = need(app, args, 1)?.to_string();
    let dir = if let Some(l) = resolve_line_any(app, &target) {
        l.dir
    } else if let Some(pl) = resolve_plane_any(app, &target) {
        let (u, _v) = pl.basis();
        u
    } else {
        return Err(invalid(app, 2));
    };
    let mut idx = 2usize;
    let mut name = None;
    if idx < args.len() {
        if let Some(n) = name_arg(&args[idx]) {
            name = n;
            idx += 1;
        }
    }
    let color = args
        .get(idx)
        .and_then(|s| parse_color(s))
        .unwrap_or(Color::rgba(0, 0, 0, 255));
    add_line(app, name, a, a.add(dir), LineKind::Line, color, edit)
}

fn cmd_parallel_plane(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let a = resolve_point_any(app, need(app, args, 0)?).ok_or_else(|| invalid(app, 1))?;
    let target = need(app, args, 1)?.to_string();
    let pl = resolve_plane_any(app, &target).ok_or_else(|| invalid(app, 2))?;
    let np = Plane::from_point_normal(a, pl.n).ok_or_else(|| invalid(app, 2))?;
    let mut idx = 2usize;
    let mut name = None;
    if idx < args.len() {
        if let Some(n) = name_arg(&args[idx]) {
            name = n;
            idx += 1;
        }
    }
    let color = args
        .get(idx)
        .and_then(|s| parse_color(s))
        .unwrap_or(Color::rgba(0, 0, 0, 0x88));
    add_plane(app, name, np, color, edit)
}

fn cmd_vertical(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let a = resolve_point_any(app, need(app, args, 0)?).ok_or_else(|| invalid(app, 1))?;
    let target = need(app, args, 1)?.to_string();
    let mut idx = 2usize;
    let mut segment = false;
    if idx < args.len() {
        match args[idx].as_str() {
            "0" => idx += 1,
            "1" => {
                segment = true;
                idx += 1;
            }
            _ => {}
        }
    }
    let (dir, foot) = if let Some(l) = resolve_line_any(app, &target) {
        let f = foot_on_line(a, &l);
        (f.sub(a), f)
    } else if let Some(pl) = resolve_plane_any(app, &target) {
        let f = foot_on_plane(a, &pl);
        (f.sub(a), f)
    } else {
        return Err(invalid(app, 2));
    };
    if dir.is_zero() {
        return Err(app.t("err.point_on_target"));
    }
    let mut name = None;
    if idx < args.len() {
        if let Some(n) = name_arg(&args[idx]) {
            name = n;
            idx += 1;
        }
    }
    let color = args
        .get(idx)
        .and_then(|s| parse_color(s))
        .unwrap_or(Color::rgba(0, 0, 0, 255));
    let kind = if segment {
        LineKind::Segment
    } else {
        LineKind::Line
    };
    add_line(app, name, a, if segment { foot } else { a.add(dir.norm()) }, kind, color, edit)
}

fn cmd_angular_bisector(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let l1 = resolve_line_any(app, need(app, args, 0)?).ok_or_else(|| invalid(app, 1))?;
    let t2 = need(app, args, 1)?.to_string();
    let dir = if let Some(l2) = resolve_line_any(app, &t2) {
        let d1 = l1.dir;
        let d2 = if d1.dot(l2.dir) < 0.0 {
            l2.dir.mul(-1.0)
        } else {
            l2.dir
        };
        d1.add(d2).norm()
    } else if let Some(pl) = resolve_plane_any(app, &t2) {
        let proj = l1.dir.sub(pl.n.mul(l1.dir.dot(pl.n)));
        if proj.is_zero() {
            return Err(invalid(app, 2));
        }
        l1.dir.add(proj.norm()).norm()
    } else {
        return Err(invalid(app, 2));
    };
    let mut idx = 2usize;
    let mut name = None;
    if idx < args.len() {
        if let Some(n) = name_arg(&args[idx]) {
            name = n;
            idx += 1;
        }
    }
    let color = args
        .get(idx)
        .and_then(|s| parse_color(s))
        .unwrap_or(Color::rgba(0, 0, 0, 255));
    add_line(app, name, l1.p, l1.p.add(dir), LineKind::Line, color, edit)
}

fn cmd_angular_bisector_plane(app: &mut App, args: &[String], edit: bool) -> Result<bool, String> {
    let l1 = resolve_line_any(app, need(app, args, 0)?).ok_or_else(|| invalid(app, 1))?;
    let t2 = need(app, args, 1)?.to_string();
    let (n, p) = if let Some(l2) = resolve_line_any(app, &t2) {
        (l1.dir.cross(l2.dir), l1.p)
    } else if let Some(pl) = resolve_plane_any(app, &t2) {
        let proj = l1.dir.sub(pl.n.mul(l1.dir.dot(pl.n)));
        (l1.dir.cross(proj.norm()), l1.p)
    } else {
        return Err(invalid(app, 2));
    };
    if n.is_zero() {
        return Err(invalid(app, 2));
    }
    let npl = Plane::from_point_normal(p, n).ok_or_else(|| invalid(app, 2))?;
    let mut idx = 2usize;
    let mut name = None;
    if idx < args.len() {
        if let Some(n) = name_arg(&args[idx]) {
            name = n;
            idx += 1;
        }
    }
    let color = args
        .get(idx)
        .and_then(|s| parse_color(s))
        .unwrap_or(Color::rgba(0, 0, 0, 0x88));
    add_plane(app, name, npl, color, edit)
}

// ------------------------------------------------------------------ Computations
fn assign_number(
    app: &mut App,
    name: Option<String>,
    value: f64,
    edit: bool,
) -> Result<bool, String> {
    match name {
        Some(n) => {
            if app.doc.variable.contains(&n) && !edit {
                return Err(app.t("err.dup_name"));
            }
            app.doc
                .variable
                .set(Some(&n), expr::format_latex(value));
        }
        None => app.info(expr::format_latex(value)),
    }
    Ok(true)
}

fn cmd_angle(app: &mut App, args: &[String]) -> Result<bool, String> {
    let sub = need(app, args, 0)?.to_string();
    let rest = &args[1..];
    let mut vals: Vec<V3> = Vec::new();
    let mut result = 0.0f64;
    match sub.as_str() {
        "point" | "p" => {
            let c = resolve_point_any(app, need(app, rest, 0)?).ok_or_else(|| invalid(app, 2))?;
            let a = resolve_point_any(app, need(app, rest, 1)?).ok_or_else(|| invalid(app, 3))?;
            let b = resolve_point_any(app, need(app, rest, 2)?).ok_or_else(|| invalid(app, 4))?;
            let u = a.sub(c);
            let v = b.sub(c);
            let n = V3::new(0.0, 0.0, 1.0);
            result = n.dot(u.cross(v)).atan2(u.dot(v));
            let name = rest.get(3).and_then(|s| name_arg(s).flatten());
            return assign_number(app, name, result, false);
        }
        "line" | "l" => {
            let l1 = resolve_line_any(app, need(app, rest, 0)?).ok_or_else(|| invalid(app, 2))?;
            let l2 = resolve_line_any(app, need(app, rest, 1)?).ok_or_else(|| invalid(app, 3))?;
            result = l1.dir.dot(l2.dir).abs().clamp(0.0, 1.0).acos();
        }
        "line-plane" | "l-pl" => {
            let l = resolve_line_any(app, need(app, rest, 0)?).ok_or_else(|| invalid(app, 2))?;
            let pl = resolve_plane_any(app, need(app, rest, 1)?).ok_or_else(|| invalid(app, 3))?;
            result = l.dir.dot(pl.n).abs().clamp(0.0, 1.0).asin();
        }
        "plane" | "pl" => {
            let p1 = resolve_plane_any(app, need(app, rest, 0)?).ok_or_else(|| invalid(app, 2))?;
            let p2 = resolve_plane_any(app, need(app, rest, 1)?).ok_or_else(|| invalid(app, 3))?;
            result = p1.n.dot(p2.n).abs().clamp(0.0, 1.0).acos();
        }
        _ => return Err(invalid(app, 1)),
    }
    let name = rest.get(2).and_then(|s| name_arg(s).flatten());
    let _ = &mut vals;
    assign_number(app, name, result, false)
}

fn cmd_area(app: &mut App, args: &[String]) -> Result<bool, String> {
    let sub = need(app, args, 0)?.to_string();
    let rest = &args[1..];
    match sub.as_str() {
        "point" | "p" => {
            // Point list, optionally followed by "|" and a name
            let mut pts: Vec<V3> = Vec::new();
            let mut name: Option<String> = None;
            let mut after_pipe = false;
            for t in rest {
                if t == "|" {
                    after_pipe = true;
                    continue;
                }
                if after_pipe {
                    if let Some(n) = name_arg(t).flatten() {
                        name = Some(n);
                    }
                    continue;
                }
                match resolve_point_any(app, t) {
                    Some(p) => pts.push(p),
                    None => return Err(invalid(app, pts.len() + 2)),
                }
            }
            if pts.len() < 3 {
                return Err(missing(app, pts.len() + 2));
            }
            let mut sum = V3::ZERO;
            for i in 0..pts.len() {
                let a = pts[i];
                let b = pts[(i + 1) % pts.len()];
                sum = sum.add(a.cross(b));
            }
            let area = sum.len() * 0.5;
            if area < 1e-12 {
                return Err(app.t("err.not_coplanar"));
            }
            assign_number(app, name, area, false)
        }
        "plane" | "pl" => {
            let target = need(app, rest, 0)?.to_string();
            let pl = resolve_plane_any(app, &target).ok_or_else(|| invalid(app, 2))?;
            let name = rest.get(1).and_then(|s| name_arg(s).flatten());
            // A plane is bounded only when it has a value range
            let bounded = app
                .scene
                .items
                .iter()
                .find_map(|it| match &it.geom {
                    scene::Geom::Plane { pl: p2, .. }
                        if (p2.n.sub(pl.n).len() < 1e-9 || p2.n.add(pl.n).len() < 1e-9) =>
                    {
                        Some(())
                    }
                    _ => None,
                });
            let _ = bounded;
            let bx = app.scene.bounds;
            let poly = plane_box_polygon(&pl, &bx);
            if poly.len() < 3 {
                return Err(app.t("err.plane_infinite"));
            }
            let mut sum = V3::ZERO;
            for i in 0..poly.len() {
                sum = sum.add(poly[i].cross(poly[(i + 1) % poly.len()]));
            }
            assign_number(app, name, sum.len() * 0.5, false)
        }
        _ => {
            // The first form may omit "point"
            let mut pts: Vec<V3> = Vec::new();
            let mut name: Option<String> = None;
            let mut after_pipe = false;
            for t in args {
                if t == "|" {
                    after_pipe = true;
                    continue;
                }
                if after_pipe {
                    if let Some(n) = name_arg(t).flatten() {
                        name = Some(n);
                    }
                    continue;
                }
                match resolve_point_any(app, t) {
                    Some(p) => pts.push(p),
                    None => return Err(invalid(app, 1)),
                }
            }
            if pts.len() < 3 {
                return Err(missing(app, 3));
            }
            let mut sum = V3::ZERO;
            for i in 0..pts.len() {
                sum = sum.add(pts[i].cross(pts[(i + 1) % pts.len()]));
            }
            assign_number(app, name, sum.len() * 0.5, false)
        }
    }
}

fn cmd_length(app: &mut App, args: &[String]) -> Result<bool, String> {
    let sub = need(app, args, 0)?.to_string();
    let rest = &args[1..];
    let (value, name) = match sub.as_str() {
        "point" | "p" => {
            let a = resolve_point_any(app, need(app, rest, 0)?).ok_or_else(|| invalid(app, 2))?;
            let b = resolve_point_any(app, need(app, rest, 1)?).ok_or_else(|| invalid(app, 3))?;
            (
                b.sub(a).len(),
                rest.get(2).and_then(|s| name_arg(s).flatten()),
            )
        }
        "line" | "l" => {
            let l = resolve_line_any(app, need(app, rest, 0)?).ok_or_else(|| invalid(app, 2))?;
            if l.kind != LineKind::Segment {
                return Err(app.t("err.not_segment"));
            }
            let len = if l.t.0.is_finite() && l.t.1.is_finite() {
                l.t.1 - l.t.0
            } else {
                return Err(app.t("err.not_segment"));
            };
            (
                len,
                rest.get(1).and_then(|s| name_arg(s).flatten()),
            )
        }
        _ => return Err(invalid(app, 1)),
    };
    assign_number(app, name, value, false)
}

fn cmd_unv(app: &mut App, args: &[String]) -> Result<bool, String> {
    let pl = resolve_plane_any(app, need(app, args, 0)?).ok_or_else(|| invalid(app, 1))?;
    let name = args.get(1).and_then(|s| name_arg(s).flatten());
    if let Some(n) = &name {
        if app.doc.vector.contains(n) {
            return Err(app.t("err.dup_name"));
        }
        app.doc
            .vector
            .set(Some(n), point_string(pl.n.norm()));
        return Ok(true);
    }
    app.info(point_string(pl.n.norm()));
    Ok(false)
}

// ------------------------------------------------------------------ Misc
pub fn log_level_color(level: Level) -> (u8, u8, u8) {
    match level {
        Level::Echo => (0x00, 0x60, 0xC0),
        Level::Info => (0x33, 0x33, 0x33),
        Level::Warn => (0xB0, 0x6A, 0x00),
        Level::Error => (0xC0, 0x20, 0x20),
    }
}

pub fn store_clone(s: &Store) -> Store {
    s.clone()
}

// ------------------------------------------------------------------ completion
pub struct CommandInfo {
    pub name: &'static str,
    pub aliases: &'static [&'static str],
    pub syntax: &'static str,
}

pub const COMMANDS: &[CommandInfo] = &[
    CommandInfo { name: "setting", aliases: &[], syntax: "setting [mode]" },
    CommandInfo { name: "restore-setting-default", aliases: &[], syntax: "restore-setting-default" },
    CommandInfo { name: "language", aliases: &["lang"], syntax: "language <code>" },
    CommandInfo { name: "auto-save", aliases: &[], syntax: "auto-save [bool]" },
    CommandInfo { name: "save", aliases: &[], syntax: "save" },
    CommandInfo { name: "never-remind", aliases: &[], syntax: "never-remind [bool]" },
    CommandInfo { name: "style", aliases: &[], syntax: "style [0|1|-1]" },
    CommandInfo { name: "auto-check-update", aliases: &[], syntax: "auto-check-update [bool]" },
    CommandInfo { name: "auto-update", aliases: &[], syntax: "auto-update [bool]" },
    CommandInfo { name: "check-update", aliases: &[], syntax: "check-update" },
    CommandInfo { name: "version", aliases: &["-v"], syntax: "version" },
    CommandInfo { name: "edit", aliases: &[], syntax: "edit <command>" },
    CommandInfo { name: "data", aliases: &[], syntax: "data <name>" },
    CommandInfo { name: "show", aliases: &[], syntax: "show <type>" },
    CommandInfo { name: "delete", aliases: &["d"], syntax: "delete <type> <name>" },
    CommandInfo { name: "define", aliases: &["def"], syntax: "define [mode] {|name} {|body}" },
    CommandInfo { name: "undo", aliases: &[], syntax: "undo [n]" },
    CommandInfo { name: "redo", aliases: &[], syntax: "redo [n]" },
    CommandInfo { name: "open", aliases: &[], syntax: "open <path> [0|1]" },
    CommandInfo { name: "new", aliases: &[], syntax: "new [0|1]" },
    CommandInfo { name: "document", aliases: &["doc", "?"], syntax: "document [name]" },
    CommandInfo { name: "view", aliases: &[], syntax: "view <view>" },
    CommandInfo { name: "cross-section", aliases: &["cs"], syntax: "cross-section <plane>" },
    CommandInfo { name: "variable", aliases: &["v"], syntax: "variable <number> <name>" },
    CommandInfo { name: "point", aliases: &["p"], syntax: "point <coord> [name] [color]" },
    CommandInfo { name: "line", aliases: &["l"], syntax: "line <line> [range] [name] [type] [color]" },
    CommandInfo { name: "segment", aliases: &[], syntax: "segment <line> [range] [name] [color]" },
    CommandInfo { name: "ray", aliases: &[], syntax: "ray <line> [range] [name] [color]" },
    CommandInfo { name: "plane", aliases: &[], syntax: "plane <plane> [range] [name] [color]" },
    CommandInfo { name: "polygon", aliases: &[], syntax: "polygon <p1> <p2> <p3> ... | [name] [color]" },
    CommandInfo { name: "arc", aliases: &[], syntax: "arc <arc> [range] [name] [color]" },
    CommandInfo { name: "ball", aliases: &[], syntax: "ball <ball> [range] [name] [color]" },
    CommandInfo { name: "circular-cylinder", aliases: &["cylinder"], syntax: "circular-cylinder <base> <top> <radius> [name] [color]" },
    CommandInfo { name: "circular-cone", aliases: &["cone"], syntax: "circular-cone <base> <apex> <radius> [name] [color]" },
    CommandInfo { name: "function", aliases: &["f"], syntax: "function <expr> [range] [name] [color]" },
    CommandInfo { name: "range", aliases: &[], syntax: "range <range> <name>" },
    CommandInfo { name: "vector", aliases: &[], syntax: "vector <vector> <name>" },
    CommandInfo { name: "translate", aliases: &["move"], syntax: "translate <point> <vector> [name] [color]" },
    CommandInfo { name: "symmetry", aliases: &["sym"], syntax: "symmetry <content> <center> [name] [color]" },
    CommandInfo { name: "rotate", aliases: &[], syntax: "rotate <center> <point> <angle> <plane> [name] [color]" },
    CommandInfo { name: "midpoint", aliases: &["mp"], syntax: "midpoint <point> <target> [name] [color]" },
    CommandInfo { name: "midperpendicular", aliases: &["mpl"], syntax: "midperpendicular <point> <target> [name] [color]" },
    CommandInfo { name: "parallel-line", aliases: &["pl"], syntax: "parallel-line <point> <target> [name] [color]" },
    CommandInfo { name: "parallel-plane", aliases: &["pp"], syntax: "parallel-plane <point> <plane> [name] [color]" },
    CommandInfo { name: "vertical", aliases: &["ver"], syntax: "vertical <point> <target> [mode] [name] [color]" },
    CommandInfo { name: "angular-bisector", aliases: &["ab"], syntax: "angular-bisector <line> <line|plane> [name] [color]" },
    CommandInfo { name: "angular-bisector-plane", aliases: &["abp"], syntax: "angular-bisector-plane <line> <line|plane> [name] [color]" },
    CommandInfo { name: "angle", aliases: &[], syntax: "angle point|line|line-plane|plane ..." },
    CommandInfo { name: "area", aliases: &["S"], syntax: "area point|plane ..." },
    CommandInfo { name: "length", aliases: &[], syntax: "length point|line ..." },
    CommandInfo { name: "unit-normal-vector", aliases: &["unv"], syntax: "unit-normal-vector <plane> [name]" },
];

pub fn completion_candidates(prefix: &str) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for c in COMMANDS {
        for n in std::iter::once(c.name).chain(c.aliases.iter().copied()) {
            if n.starts_with(prefix) {
                out.push((n.to_string(), c.syntax.to_string()));
            }
        }
    }
    out
}

pub fn syntax_of(name: &str) -> Option<&'static str> {
    for c in COMMANDS {
        if c.name == name || c.aliases.contains(&name) {
            return Some(c.syntax);
        }
    }
    None
}