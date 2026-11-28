//! Parses document strings into 3D geometry for drawing and cross-sections.

use std::collections::HashMap;

use crate::doc::Store;
use crate::expr::{self, Expr};
use crate::geom::*;
use crate::lexer;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LineKind {
    Line,
    Segment,
    Ray,
}

#[derive(Clone, Debug)]
pub struct LineData {
    pub p: V3,
    pub dir: V3,
    pub kind: LineKind,
    pub t: (f64, f64),
    pub color: Color,
}

#[derive(Clone, Debug)]
pub struct CircleData {
    pub c: V3,
    pub r: f64,
    pub n: V3,
    /// Starting direction (unit vector)
    pub u: V3,
    pub sweep: f64,
    pub color: Color,
}

#[derive(Clone, Debug)]
pub struct BallData {
    pub c: V3,
    pub r: f64,
    pub color: Color,
    pub range: Range,
}

#[derive(Clone, Debug)]
pub struct CylinderData {
    pub base: V3,
    pub top: V3,
    pub r: f64,
    pub color: Color,
}

#[derive(Clone, Debug)]
pub struct ConeData {
    pub base: V3,
    pub apex: V3,
    pub r: f64,
    pub color: Color,
}

#[derive(Clone, Debug)]
pub enum Geom {
    Point {
        p: V3,
        color: Color,
    },
    Line(LineData),
    Plane {
        pl: Plane,
        color: Color,
    },
    Circle(CircleData),
    Ball(BallData),
    Cylinder(CylinderData),
    Cone(ConeData),
    Surface {
        grid: Vec<Vec<Option<V3>>>,
        color: Color,
        span: f64,
    },
    Polygon {
        pts: Vec<V3>,
        color: Color,
    },
    Vector(V3, Color),
}

#[derive(Clone, Debug)]
pub struct SceneItem {
    pub name: Option<String>,
    pub label: Option<String>,
    pub geom: Geom,
}

pub struct Scene {
    pub items: Vec<SceneItem>,
    pub errors: Vec<String>,
    pub bounds: Box3,
    pub points: HashMap<String, V3>,
    pub lines: HashMap<String, LineData>,
    pub planes: HashMap<String, Plane>,
    pub circles: HashMap<String, CircleData>,
    pub balls: HashMap<String, BallData>,
    pub vars: HashMap<String, f64>,
    pub ranges: HashMap<String, Range>,
}

impl Default for Scene {
    fn default() -> Self {
        Scene {
            items: Vec::new(),
            errors: Vec::new(),
            bounds: Box3::new(V3::new(-5.0, -5.0, -5.0), V3::new(5.0, 5.0, 5.0)),
            points: HashMap::new(),
            lines: HashMap::new(),
            planes: HashMap::new(),
            circles: HashMap::new(),
            balls: HashMap::new(),
            vars: HashMap::new(),
            ranges: HashMap::new(),
        }
    }
}

// ------------------------------------------------------------------- Evaluation environment
#[derive(Clone, Default)]
pub struct Env {
    pub vars: HashMap<String, f64>,
}

impl Env {
    pub fn lookup(&self) -> impl Fn(&str) -> Option<f64> + '_ {
        move |name: &str| self.vars.get(name).copied()
    }
    pub fn value(&self, s: &str) -> Option<f64> {
        expr::eval_str(s, &self.lookup())
    }
}

fn build_vars(store: &Store) -> HashMap<String, f64> {
    let mut vars: HashMap<String, f64> = HashMap::new();
    for _ in 0..6 {
        for (name, val) in &store.variable.named {
            if let Some(v) = expr::eval_str(val, &|n: &str| vars.get(n).copied()) {
                vars.insert(name.clone(), v);
            }
        }
    }
    vars
}

// ------------------------------------------------------------------- Splitting
pub fn split_top(s: &str, sep: char) -> Vec<String> {
    let mut out = Vec::new();
    let mut cur = String::new();
    let mut depth = 0i32;
    for c in s.chars() {
        match c {
            '(' | '[' | '{' => {
                depth += 1;
                cur.push(c);
            }
            ')' | ']' | '}' => {
                depth -= 1;
                cur.push(c);
            }
            _ => {
                if c == sep && depth == 0 {
                    out.push(std::mem::take(&mut cur));
                } else {
                    cur.push(c);
                }
            }
        }
    }
    out.push(cur);
    out
}

pub fn parse_coord(s: &str, env: &Env) -> Option<V3> {
    let t = s.trim();
    let t = t
        .strip_prefix('(')
        .and_then(|x| x.strip_suffix(')'))
        .unwrap_or(t);
    let parts = split_top(t, ',');
    if parts.len() != 3 {
        return None;
    }
    let x = env.value(parts[0].trim())?;
    let y = env.value(parts[1].trim())?;
    let z = env.value(parts[2].trim())?;
    Some(V3::new(x, y, z))
}

fn looks_like_coord(s: &str) -> bool {
    let t = s.trim();
    t.starts_with('(') || (t.matches(',').count() == 2 && !t.contains('='))
}

fn parse_point_token(s: &str, env: &Env, points: &HashMap<String, V3>) -> Option<V3> {
    let t = s.trim();
    if looks_like_coord(t) {
        return parse_coord(t, env);
    }
    points.get(t).copied()
}

// ------------------------------------------------------------------- Linear forms
#[derive(Clone, Copy, Debug)]
struct Lin {
    c: f64,
    v: [f64; 3],
}

impl Lin {
    fn constant(c: f64) -> Self {
        Lin { c, v: [0.0; 3] }
    }
}

fn has_var(e: &Expr) -> bool {
    match e {
        Expr::Num(_) => false,
        Expr::Var(n) => n == "x" || n == "y" || n == "z",
        Expr::Neg(a) => has_var(a),
        Expr::Bin(_, a, b) => has_var(a) || has_var(b),
        Expr::Call(_, args) => args.iter().any(has_var),
    }
}

fn eval_lin(e: &Expr, env: &Env) -> Option<Lin> {
    if !has_var(e) {
        return Some(Lin::constant(expr::eval(
            e,
            &|n: &str| env.vars.get(n).copied(),
        )?));
    }
    match e {
        Expr::Num(v) => Some(Lin::constant(*v)),
        Expr::Var(n) => match n.as_str() {
            "x" => Some(Lin {
                c: 0.0,
                v: [1.0, 0.0, 0.0],
            }),
            "y" => Some(Lin {
                c: 0.0,
                v: [0.0, 1.0, 0.0],
            }),
            "z" => Some(Lin {
                c: 0.0,
                v: [0.0, 0.0, 1.0],
            }),
            _ => Some(Lin::constant(env.vars.get(n).copied()?)),
        },
        Expr::Neg(a) => {
            let l = eval_lin(a, env)?;
            Some(Lin {
                c: -l.c,
                v: [-l.v[0], -l.v[1], -l.v[2]],
            })
        }
        Expr::Bin(op, a, b) => match op {
            '+' => {
                let a = eval_lin(a, env)?;
                let b = eval_lin(b, env)?;
                Some(Lin {
                    c: a.c + b.c,
                    v: [a.v[0] + b.v[0], a.v[1] + b.v[1], a.v[2] + b.v[2]],
                })
            }
            '-' => {
                let a = eval_lin(a, env)?;
                let b = eval_lin(b, env)?;
                Some(Lin {
                    c: a.c - b.c,
                    v: [a.v[0] - b.v[0], a.v[1] - b.v[1], a.v[2] - b.v[2]],
                })
            }
            '*' => {
                let a = eval_lin(a, env)?;
                let b = eval_lin(b, env)?;
                if a.v == [0.0; 3] {
                    Some(Lin {
                        c: a.c * b.c,
                        v: [a.c * b.v[0], a.c * b.v[1], a.c * b.v[2]],
                    })
                } else if b.v == [0.0; 3] {
                    Some(Lin {
                        c: b.c * a.c,
                        v: [b.c * a.v[0], b.c * a.v[1], b.c * a.v[2]],
                    })
                } else {
                    None
                }
            }
            '/' => {
                let a = eval_lin(a, env)?;
                let b = eval_lin(b, env)?;
                if b.v != [0.0; 3] || b.c == 0.0 {
                    return None;
                }
                Some(Lin {
                    c: a.c / b.c,
                    v: [a.v[0] / b.c, a.v[1] / b.c, a.v[2] / b.c],
                })
            }
            '^' => {
                let a = eval_lin(a, env)?;
                let b = eval_lin(b, env)?;
                if b.v == [0.0; 3] && a.v == [0.0; 3] {
                    Some(Lin::constant(a.c.powf(b.c)))
                } else if a.v != [0.0; 3] && b.v == [0.0; 3] && (b.c - 1.0).abs() < 1e-12 {
                    Some(a)
                } else {
                    None
                }
            }
            _ => None,
        },
        Expr::Call(_, _) => None,
    }
}

// ------------------------------------------------------------------- Planes
fn plane_from_equation(s: &str, env: &Env) -> Option<Plane> {
    let sides = split_top(s, '=');
    if sides.len() != 2 {
        return None;
    }
    let a = expr::parse(&sides[0]).ok()?;
    let b = expr::parse(&sides[1]).ok()?;
    let la = eval_lin(&a, env)?;
    let lb = eval_lin(&b, env)?;
    let n = V3::new(la.v[0] - lb.v[0], la.v[1] - lb.v[1], la.v[2] - lb.v[2]);
    let c = la.c - lb.c;
    Plane::new(n, -c)
}

fn plane_from_points(pts: &[V3]) -> Option<Plane> {
    if pts.len() < 3 {
        return None;
    }
    let a = pts[1].sub(pts[0]);
    let b = pts[2].sub(pts[0]);
    Plane::from_point_normal(pts[0], a.cross(b))
}

fn preset_plane(name: &str) -> Option<Plane> {
    // `Oxy`, `xOy`, `Oyx`, `zOx`, ... — the origin and two different axes
    // in any order.
    let s = name.trim();
    let chars: Vec<char> = s.chars().collect();
    if chars.len() != 3 || !chars.iter().any(|c| *c == 'O' || *c == 'o') {
        return None;
    }
    let mut mask = 0u8;
    for c in &chars {
        match c {
            'x' | 'X' => mask |= 1,
            'y' | 'Y' => mask |= 2,
            'z' | 'Z' => mask |= 4,
            'O' | 'o' => {}
            _ => return None,
        }
    }
    let normal = match mask {
        0b011 => V3::new(0.0, 0.0, 1.0),
        0b101 => V3::new(0.0, 1.0, 0.0),
        0b110 => V3::new(1.0, 0.0, 0.0),
        _ => return None,
    };
    Plane::from_point_normal(V3::ZERO, normal)
}

/// Splits comma separated point lists such as `A,B` into separate tokens.
/// Coordinate forms like `(1,2,3)` or `1,2,3` are left untouched.
fn expand_point_commas(tokens: Vec<String>) -> Vec<String> {
    let mut out = Vec::new();
    for t in tokens {
        if t.contains(',') && !t.contains('(') && !t.contains(')') && !t.contains('[') {
            let parts: Vec<String> = t.split(',').map(|s| s.trim().to_string()).collect();
            let all_names = !parts.is_empty()
                && parts.iter().all(|p| {
                    let mut cs = p.chars();
                    match cs.next() {
                        Some(c) if c.is_alphabetic() || c == '_' => {
                            cs.all(|c| c.is_alphanumeric() || c == '_')
                        }
                        _ => false,
                    }
                });
            if all_names {
                out.extend(parts);
                continue;
            }
        }
        out.push(t);
    }
    out
}

pub fn parse_plane_tokens(
    tokens: &[String],
    env: &Env,
    points: &HashMap<String, V3>,
    lines: &HashMap<String, LineData>,
    planes: &HashMap<String, Plane>,
) -> Option<Plane> {
    if tokens.is_empty() {
        return None;
    }
    if tokens[0].starts_with("n=") {
        if tokens.len() >= 2 {
            let n = parse_coord(&tokens[0][2..], env)?;
            let p = parse_point_token(&tokens[1], env, points)?;
            return Plane::from_point_normal(p, n);
        }
        return None;
    }
    if tokens.len() >= 3 {
        let ps: Vec<Option<V3>> = tokens[..3]
            .iter()
            .map(|t| parse_point_token(t, env, points))
            .collect();
        if ps.iter().all(|p| p.is_some()) {
            let v: Vec<V3> = ps.into_iter().map(|p| p.unwrap()).collect();
            return plane_from_points(&v);
        }
    }
    if tokens.len() == 1 {
        let t = &tokens[0];
        if let Some(inner) = lexer::group_inner(t) {
            let sub = expand_point_commas(lexer::tokenize(&inner.replace("->", " ")));
            if sub.len() == 2 {
                let l1 = lines.get(sub[0].trim())?;
                let l2 = lines.get(sub[1].trim())?;
                return Plane::from_point_normal(l1.p, l1.dir.cross(l2.dir));
            }
            if sub.len() == 3 {
                let p1 = parse_point_token(&sub[0], env, points)?;
                let p2 = parse_point_token(&sub[1], env, points)?;
                let p3 = parse_point_token(&sub[2], env, points)?;
                return plane_from_points(&[p1, p2, p3]);
            }
            return None;
        }
        if let Some(p) = planes.get(t.trim()) {
            return Some(*p);
        }
        if let Some(p) = preset_plane(t.trim()) {
            return Some(p);
        }
        return plane_from_equation(t, env);
    }
    // Two tokens: possibly two points, or an equation
    plane_from_equation(&tokens.join(" "), env)
}

fn plane_spec_len(tokens: &[String], env: &Env, points: &HashMap<String, V3>) -> usize {
    if tokens.is_empty() {
        return 0;
    }
    if tokens[0].starts_with("n=") {
        return 2.min(tokens.len());
    }
    if lexer::is_group(&tokens[0]) || tokens[0].contains('=') {
        return 1;
    }
    if tokens.len() >= 3 {
        let ok = tokens[..3]
            .iter()
            .all(|t| parse_point_token(t, env, points).is_some());
        if ok {
            return 3;
        }
    }
    1
}

// ------------------------------------------------------------------- Lines
fn line_from_equation(s: &str, env: &Env) -> Option<(V3, V3)> {
    let sides = split_top(s, '=');
    if sides.len() != 3 {
        return None;
    }
    let mut base = [0.0f64; 3];
    let mut coef = [0.0f64; 3];
    let mut used = [false; 3];
    for side in &sides {
        let e = expr::parse(side).ok()?;
        let l = eval_lin(&e, env)?;
        let mut var_idx = None;
        for i in 0..3 {
            if l.v[i].abs() > 1e-12 {
                if var_idx.is_some() {
                    return None;
                }
                var_idx = Some(i);
            }
        }
        let i = var_idx?;
        used[i] = true;
        let alpha = l.v[i];
        let beta = l.c;
        base[i] = -beta / alpha;
        coef[i] = 1.0 / alpha;
    }
    if !used.iter().all(|b| *b) {
        return None;
    }
    Some((
        V3::new(base[0], base[1], base[2]),
        V3::new(coef[0], coef[1], coef[2]),
    ))
}

fn parse_angle(s: &str, env: &Env) -> Option<f64> {
    let t = s.trim();
    if let Some(deg) = t.strip_suffix('d') {
        Some(env.value(deg)?.to_radians())
    } else {
        env.value(t)
    }
}

fn default_color_point() -> Color {
    Color::rgba(0, 0, 0, 255)
}
fn default_color_line() -> Color {
    Color::rgba(0, 0, 0, 255)
}
fn default_color_face() -> Color {
    Color::rgba(0, 0, 0, 0x88)
}

// ------------------------------------------------------------------- Main build
pub fn build_scene(store: &Store, locale: &crate::i18n::Locale) -> Scene {
    let mut scene = Scene::default();
    let env = Env {
        vars: build_vars(store),
    };
    scene.vars = env.vars.clone();

    for (name, spec) in &store.range.named {
        if let Ok(r) = parse_range(spec, &|n: &str| scene.vars.get(n).copied()) {
            scene.ranges.insert(name.clone(), r);
        }
    }

    let range_of = |tok: &str, scene: &Scene| -> Option<Range> {
        if tok.starts_with("{|") {
            parse_range(tok, &|n: &str| scene.vars.get(n).copied()).ok()
        } else {
            scene.ranges.get(tok.trim()).cloned()
        }
    };

    // ---------------- Points
    let mut points: HashMap<String, V3> = HashMap::new();
    let mut point_specs: Vec<(Option<String>, String)> = Vec::new();
    for (name, params) in &store.point.named {
        point_specs.push((Some(name.clone()), params.clone()));
    }
    for params in &store.point.anon {
        point_specs.push((None, params.clone()));
    }
    for (name, params) in point_specs {
        let toks = lexer::tokenize(&params);
        if toks.is_empty() {
            continue;
        }
        let p = match parse_point_token(&toks[0], &env, &points) {
            Some(p) => p,
            None => {
                scene.errors.push(format!("{}: {}", name.clone().unwrap_or_default(), locale.tf("err.param_invalid", &["1"])));
                continue;
            }
        };
        let color = toks
            .iter()
            .skip(1)
            .find_map(|t| parse_color(t))
            .unwrap_or_else(default_color_point);
        if let Some(n) = &name {
            points.insert(n.clone(), p);
            scene.points.insert(n.clone(), p);
        }
        scene.items.push(SceneItem {
            name: name.clone(),
            label: name.clone(),
            geom: Geom::Point { p, color },
        });
    }

    // ---------------- Lines
    let mut lines: HashMap<String, LineData> = HashMap::new();
    let mut line_specs: Vec<(Option<String>, String)> = Vec::new();
    for (name, params) in &store.line.named {
        line_specs.push((Some(name.clone()), params.clone()));
    }
    for params in &store.line.anon {
        line_specs.push((None, params.clone()));
    }
    for (name, params) in line_specs {
        let toks = lexer::tokenize(&params);
        if toks.is_empty() {
            continue;
        }
        let mut idx = 0usize;
        let mut base = None;
        if let Some(inner) = lexer::group_inner(&toks[0]) {
            let sub = expand_point_commas(lexer::tokenize(&inner.replace("->", " ")));
            if sub.len() == 2 {
                if let (Some(a), Some(b)) = (
                    parse_point_token(&sub[0], &env, &points),
                    parse_point_token(&sub[1], &env, &points),
                ) {
                    base = Some((a, b.sub(a)));
                }
            }
            idx = 1;
        } else if toks[0].contains('=') {
            if let Some((p, d)) = line_from_equation(&toks[0], &env) {
                base = Some((p, d));
            }
            idx = 1;
        } else if toks.len() >= 2 {
            if let (Some(a), Some(b)) = (
                parse_point_token(&toks[0], &env, &points),
                parse_point_token(&toks[1], &env, &points),
            ) {
                base = Some((a, b.sub(a)));
                idx = 2;
            }
        }
        let (p, dirv) = match base {
            Some(x) => x,
            None => {
                scene
                    .errors
                    .push(format!("{}: {}", name.clone().unwrap_or_default(), locale.tf("err.param_invalid", &["1"])));
                continue;
            }
        };
        if dirv.is_zero() {
            scene
                .errors
                .push(format!("{}: {}", name.clone().unwrap_or_default(), locale.t("err.line_syntax")));
            continue;
        }
        let mut kind = LineKind::Line;
        let mut color = default_color_line();
        let mut range = Range::default();
        while idx < toks.len() {
            let t = &toks[idx];
            if t.starts_with("{|") {
                if let Some(r) = range_of(t, &scene) {
                    range = r;
                }
                idx += 1;
                continue;
            }
            match t.as_str() {
                "segment" | "s" => kind = LineKind::Segment,
                "ray" | "r" => kind = LineKind::Ray,
                "line" | "l" => kind = LineKind::Line,
                _ => {
                    if let Some(c) = parse_color(t) {
                        color = c;
                    } else if let Some(r) = scene.ranges.get(t) {
                        range = r.clone();
                    }
                }
            }
            idx += 1;
        }
        let dir = dirv.norm();
        let len = dirv.len();
        let mut t = match kind {
            LineKind::Line => (f64::NEG_INFINITY, f64::INFINITY),
            LineKind::Segment => (0.0, len),
            LineKind::Ray => (0.0, f64::INFINITY),
        };
        if let Some((lo, hi)) = range.param_interval(p, dir) {
            t.0 = t.0.max(lo);
            t.1 = t.1.min(hi);
        }
        let data = LineData {
            p,
            dir,
            kind,
            t,
            color,
        };
        if let Some(n) = &name {
            lines.insert(n.clone(), data.clone());
            scene.lines.insert(n.clone(), data.clone());
        }
        scene.items.push(SceneItem {
            name,
            label: None,
            geom: Geom::Line(data),
        });
    }

    // ---------------- Planes
    let mut plane_specs: Vec<(Option<String>, String)> = Vec::new();
    for (name, params) in &store.plane.named {
        plane_specs.push((Some(name.clone()), params.clone()));
    }
    for params in &store.plane.anon {
        plane_specs.push((None, params.clone()));
    }
    for (name, params) in plane_specs {
        let toks = lexer::tokenize(&params);
        if toks.is_empty() {
            continue;
        }
        let spec_len = plane_spec_len(&toks, &env, &points);
        let pl = match parse_plane_tokens(&toks[..spec_len], &env, &points, &lines, &scene.planes) {
            Some(p) => p,
            None => {
                scene
                    .errors
                    .push(format!("{}: {}", name.clone().unwrap_or_default(), locale.tf("err.param_invalid", &["1"])));
                continue;
            }
        };
        let mut color = default_color_face();
        let mut range = Range::default();
        for t in &toks[spec_len..] {
            if t.starts_with("{|") {
                if let Some(r) = range_of(t, &scene) {
                    range = r;
                }
            } else if let Some(c) = parse_color(t) {
                color = c;
            } else if let Some(r) = scene.ranges.get(t) {
                range = r.clone();
            }
        }
        if let Some(n) = &name {
            scene.planes.insert(n.clone(), pl);
        }
        scene.items.push(SceneItem {
            name,
            label: None,
            geom: Geom::Plane { pl, color },
        });
    }

    // ---------------- Polygons
    let mut poly_specs: Vec<(Option<String>, String)> = Vec::new();
    for (name, params) in &store.polygon.named {
        poly_specs.push((Some(name.clone()), params.clone()));
    }
    for params in &store.polygon.anon {
        poly_specs.push((None, params.clone()));
    }
    for (name, params) in poly_specs {
        let toks = lexer::tokenize(&params);
        if toks.len() < 3 {
            continue;
        }
        let mut color = default_color_face();
        let mut end = toks.len();
        if let Some(last) = toks.last() {
            let looks_like_coord = last.contains(',') || last.starts_with('(');
            if !looks_like_coord {
                if let Some(c) = parse_color(last) {
                    color = c;
                    end -= 1;
                }
            }
        }
        let mut pts = Vec::new();
        let mut ok = true;
        for t in &toks[..end] {
            match parse_point_token(t, &env, &points) {
                Some(p) => pts.push(p),
                None => {
                    ok = false;
                    break;
                }
            }
        }
        if !ok || pts.len() < 3 {
            scene.errors.push(format!(
                "{}: {}",
                name.clone().unwrap_or_default(),
                locale.tf("err.param_invalid", &["1"])
            ));
            continue;
        }
        let coplanar = polygon_plane(&pts)
            .map(|pl| pts.iter().all(|p| pl.signed_dist(*p).abs() < 1e-6))
            .unwrap_or(false);
        if !coplanar {
            scene.errors.push(format!(
                "{}: {}",
                name.clone().unwrap_or_default(),
                locale.t("err.not_coplanar")
            ));
            continue;
        }
        scene.items.push(SceneItem {
            name,
            label: None,
            geom: Geom::Polygon { pts, color },
        });
    }

    // ---------------- Spheres
    let mut ball_specs: Vec<(Option<String>, String)> = Vec::new();
    for (name, params) in &store.ball.named {
        ball_specs.push((Some(name.clone()), params.clone()));
    }
    for params in &store.ball.anon {
        ball_specs.push((None, params.clone()));
    }
    for (name, params) in ball_specs {
        let toks = lexer::tokenize(&params);
        if toks.is_empty() {
            continue;
        }
        let inner = lexer::group_inner(&toks[0]).unwrap_or_else(|| toks[0].clone());
        let sub = expand_point_commas(lexer::tokenize(&inner));
        if sub.len() < 2 {
            continue;
        }
        let c = match parse_point_token(&sub[0], &env, &points) {
            Some(c) => c,
            None => continue,
        };
        let r = if let Some(p) = parse_point_token(&sub[1], &env, &points) {
            p.sub(c).len()
        } else if let Some(v) = env.value(&sub[1]) {
            v
        } else {
            0.0
        };
        if r <= 0.0 {
            continue;
        }
        let color = toks
            .iter()
            .skip(1)
            .find_map(|t| parse_color(t))
            .unwrap_or_else(default_color_face);
        let mut range = Range::default();
        for t in toks.iter().skip(1) {
            if t.starts_with("{|") {
                if let Ok(r) = crate::geom::parse_range(t, &env.lookup()) {
                    range = r;
                }
            }
        }
        let data = BallData {
            c,
            r,
            color,
            range,
        };
        if let Some(n) = &name {
            scene.balls.insert(n.clone(), data.clone());
        }
        scene.items.push(SceneItem {
            name,
            label: None,
            geom: Geom::Ball(data),
        });
    }

    // ---------------- Cylinders
    let mut cylinder_specs: Vec<(Option<String>, String)> = Vec::new();
    for (name, params) in &store.cylinder.named {
        cylinder_specs.push((Some(name.clone()), params.clone()));
    }
    for params in &store.cylinder.anon {
        cylinder_specs.push((None, params.clone()));
    }
    for (name, params) in cylinder_specs {
        let toks = lexer::tokenize(&params);
        if toks.len() < 3 {
            continue;
        }
        let base = match parse_point_token(&toks[0], &env, &points) {
            Some(p) => p,
            None => {
                scene.errors.push(format!(
                    "{}: {}",
                    name.clone().unwrap_or_default(),
                    locale.tf("err.param_invalid", &["1"])
                ));
                continue;
            }
        };
        let top = match parse_point_token(&toks[1], &env, &points) {
            Some(p) => p,
            None => {
                scene.errors.push(format!(
                    "{}: {}",
                    name.clone().unwrap_or_default(),
                    locale.tf("err.param_invalid", &["2"])
                ));
                continue;
            }
        };
        let r = match env.value(&toks[2]) {
            Some(v) if v > 0.0 => v,
            _ => {
                scene.errors.push(format!(
                    "{}: {}",
                    name.clone().unwrap_or_default(),
                    locale.tf("err.param_invalid", &["3"])
                ));
                continue;
            }
        };
        if base.sub(top).len() < 1e-9 {
            scene.errors.push(format!(
                "{}: {}",
                name.clone().unwrap_or_default(),
                locale.t("err.same_center_cylinder")
            ));
            continue;
        }
        let color = toks
            .iter()
            .skip(3)
            .find_map(|t| parse_color(t))
            .unwrap_or_else(default_color_face);
        scene.items.push(SceneItem {
            name,
            label: None,
            geom: Geom::Cylinder(CylinderData { base, top, r, color }),
        });
    }

    // ---------------- Cones
    let mut cone_specs: Vec<(Option<String>, String)> = Vec::new();
    for (name, params) in &store.cone.named {
        cone_specs.push((Some(name.clone()), params.clone()));
    }
    for params in &store.cone.anon {
        cone_specs.push((None, params.clone()));
    }
    for (name, params) in cone_specs {
        let toks = lexer::tokenize(&params);
        if toks.len() < 3 {
            continue;
        }
        let base = match parse_point_token(&toks[0], &env, &points) {
            Some(p) => p,
            None => {
                scene.errors.push(format!(
                    "{}: {}",
                    name.clone().unwrap_or_default(),
                    locale.tf("err.param_invalid", &["1"])
                ));
                continue;
            }
        };
        let apex = match parse_point_token(&toks[1], &env, &points) {
            Some(p) => p,
            None => {
                scene.errors.push(format!(
                    "{}: {}",
                    name.clone().unwrap_or_default(),
                    locale.tf("err.param_invalid", &["2"])
                ));
                continue;
            }
        };
        let r = match env.value(&toks[2]) {
            Some(v) if v > 0.0 => v,
            _ => {
                scene.errors.push(format!(
                    "{}: {}",
                    name.clone().unwrap_or_default(),
                    locale.tf("err.param_invalid", &["3"])
                ));
                continue;
            }
        };
        if base.sub(apex).len() < 1e-9 {
            scene.errors.push(format!(
                "{}: {}",
                name.clone().unwrap_or_default(),
                locale.t("err.same_center_cone")
            ));
            continue;
        }
        let color = toks
            .iter()
            .skip(3)
            .find_map(|t| parse_color(t))
            .unwrap_or_else(default_color_face);
        scene.items.push(SceneItem {
            name,
            label: None,
            geom: Geom::Cone(ConeData { base, apex, r, color }),
        });
    }

    // ---------------- Arcs
    let mut arc_specs: Vec<(Option<String>, String)> = Vec::new();
    for (name, params) in &store.arc.named {
        arc_specs.push((Some(name.clone()), params.clone()));
    }
    for params in &store.arc.anon {
        arc_specs.push((None, params.clone()));
    }
    for (name, params) in arc_specs {
        let toks = lexer::tokenize(&params);
        if toks.is_empty() {
            continue;
        }
        let inner = lexer::group_inner(&toks[0]).unwrap_or_else(|| toks[0].clone());
        let sub = expand_point_commas(lexer::tokenize(&inner.replace("->", " -> ")));
        let cd = match build_arc(&sub, &env, &points, &scene.planes) {
            Some(c) => c,
            None => {
                scene
                    .errors
                    .push(format!("{}: {}", name.clone().unwrap_or_default(), locale.tf("err.param_invalid", &["1"])));
                continue;
            }
        };
        let color = toks
            .iter()
            .skip(1)
            .find_map(|t| parse_color(t))
            .unwrap_or_else(default_color_line);
        let data = CircleData { color, ..cd };
        if let Some(n) = &name {
            scene.circles.insert(n.clone(), data.clone());
        }
        scene.items.push(SceneItem {
            name,
            label: None,
            geom: Geom::Circle(data),
        });
    }

    // ---------------- Functions
    let mut func_specs: Vec<(Option<String>, String)> = Vec::new();
    for (name, params) in &store.function.named {
        func_specs.push((Some(name.clone()), params.clone()));
    }
    for params in &store.function.anon {
        func_specs.push((None, params.clone()));
    }
    for (name, params) in func_specs {
        let toks = lexer::tokenize(&params);
        if toks.is_empty() {
            continue;
        }
        let mut color = default_color_face();
        let mut range = Range::default();
        let mut eq = toks[0].clone();
        for t in &toks[1..] {
            if t.starts_with("{|") {
                if let Some(r) = range_of(t, &scene) {
                    range = r;
                }
            } else if let Some(c) = parse_color(t) {
                color = c;
            }
        }
        if eq.starts_with("{|") {
            eq = lexer::group_inner(&eq).unwrap_or_default();
        }
        match build_surface(&eq, &range, &env) {
            Some((grid, span)) => scene.items.push(SceneItem {
                name,
                label: None,
                geom: Geom::Surface { grid, color, span },
            }),
            None => scene
                .errors
                .push(locale.t("err.unable_function")),
        }
    }

    // ---------------- Vectors
    let mut vec_specs: Vec<(Option<String>, String)> = Vec::new();
    for (name, params) in &store.vector.named {
        vec_specs.push((Some(name.clone()), params.clone()));
    }
    for params in &store.vector.anon {
        vec_specs.push((None, params.clone()));
    }
    for (name, params) in vec_specs {
        let toks = lexer::tokenize(&params);
        if toks.is_empty() {
            continue;
        }
        if let Some(v) = parse_coord(&toks[0], &env) {
            let color = toks
                .iter()
                .skip(1)
                .find_map(|t| parse_color(t))
                .unwrap_or_else(default_color_line);
            scene.items.push(SceneItem {
                name,
                label: None,
                geom: Geom::Vector(v, color),
            });
        }
    }

    // ---------------- Bounding box
    let mut min = V3::new(f64::INFINITY, f64::INFINITY, f64::INFINITY);
    let mut max = V3::new(f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    let mut add = |p: V3| {
        min.x = min.x.min(p.x);
        min.y = min.y.min(p.y);
        min.z = min.z.min(p.z);
        max.x = max.x.max(p.x);
        max.y = max.y.max(p.y);
        max.z = max.z.max(p.z);
    };
    for item in &scene.items {
        match &item.geom {
            Geom::Point { p, .. } => add(*p),
            Geom::Line(l) => {
                if l.t.0.is_finite() {
                    add(l.p.add(l.dir.mul(l.t.0)));
                }
                if l.t.1.is_finite() {
                    add(l.p.add(l.dir.mul(l.t.1)));
                }
            }
            Geom::Circle(c) => {
                let v = c.n.cross(c.u).norm();
                for k in 0..16 {
                    let th = k as f64 * std::f64::consts::TAU / 16.0;
                    let p = c
                        .c
                        .add(c.u.mul(c.r * th.cos()))
                        .add(v.mul(c.r * th.sin()));
                    add(p);
                }
            }
            Geom::Ball(b) => {
                add(b.c.sub(V3::new(b.r, b.r, b.r)));
                add(b.c.add(V3::new(b.r, b.r, b.r)));
            }
            Geom::Cylinder(c) => {
                add(c.base.sub(V3::new(c.r, c.r, c.r)));
                add(c.base.add(V3::new(c.r, c.r, c.r)));
                add(c.top.sub(V3::new(c.r, c.r, c.r)));
                add(c.top.add(V3::new(c.r, c.r, c.r)));
            }
            Geom::Cone(c) => {
                add(c.base.sub(V3::new(c.r, c.r, c.r)));
                add(c.base.add(V3::new(c.r, c.r, c.r)));
                add(c.apex);
            }
            Geom::Surface { grid, .. } => {
                for row in grid {
                    for p in row.iter().flatten() {
                        add(*p);
                    }
                }
            }
            Geom::Polygon { pts, .. } => {
                for p in pts {
                    add(*p);
                }
            }
            _ => {}
        }
    }
    if min.x.is_finite() && max.x.is_finite() {
        let c = min.add(max).mul(0.5);
        let half = max.sub(min).mul(0.5);
        let h = half.x.max(half.y).max(half.z).max(1.0);
        scene.bounds = Box3::new(c.sub(V3::new(h, h, h)), c.add(V3::new(h, h, h)));
    }
    scene
}

fn basis_from_normal(n: V3) -> (V3, V3) {
    let a = if n.x.abs() < 0.9 {
        V3::new(1.0, 0.0, 0.0)
    } else {
        V3::new(0.0, 1.0, 0.0)
    };
    let u = n.cross(a).norm();
    let v = n.cross(u).norm();
    (u, v)
}

// ------------------------------------------------------------------- Arcs
fn build_arc(
    sub: &[String],
    env: &Env,
    points: &HashMap<String, V3>,
    planes: &HashMap<String, Plane>,
) -> Option<CircleData> {
    if sub.len() < 2 {
        return None;
    }
    let c = parse_point_token(&sub[0], env, points)?;
    if let Some(rest) = sub[1].strip_prefix("r=") {
        let r = env.value(rest)?;
        if r <= 0.0 {
            return None;
        }
        let (u, v) = basis_from_normal(V3::new(0.0, 0.0, 1.0));
        let _ = v;
        return Some(CircleData {
            c,
            r,
            n: V3::new(0.0, 0.0, 1.0),
            u,
            sweep: std::f64::consts::TAU,
            color: Color::rgba(0, 0, 0, 255),
        });
    }
    if let Some(arrow) = sub.iter().position(|t| t == "->") {
        if arrow + 1 < sub.len() {
            let s = parse_point_token(&sub[1], env, points)?;
            let e = parse_point_token(&sub[arrow + 1], env, points)?;
            let a = s.sub(c);
            let b = e.sub(c);
            let r = a.len();
            if (b.len() - r).abs() > 1e-6 || r < 1e-9 {
                return None;
            }
            let n = a.cross(b).norm();
            if n.is_zero() {
                return None;
            }
            let mut ang = n.dot(a.cross(b)).atan2(a.dot(b));
            if ang < 0.0 {
                ang += std::f64::consts::TAU;
            }
            return Some(CircleData {
                c,
                r,
                n,
                u: a.norm(),
                sweep: ang,
                color: Color::rgba(0, 0, 0, 255),
            });
        }
    }
    if sub.len() >= 4 {
        let s = parse_point_token(&sub[1], env, points)?;
        let angle_tok = sub.last()?.clone();
        let plane_tokens: Vec<String> = sub[2..sub.len() - 1].to_vec();
        let ang = parse_angle(&angle_tok, env)?;
        let pl = parse_plane_tokens(&plane_tokens, env, points, &HashMap::new(), planes)?;
        let a = s.sub(c);
        let proj = a.sub(pl.n.mul(a.dot(pl.n)));
        if proj.len() < 1e-9 {
            return None;
        }
        return Some(CircleData {
            c,
            r: proj.len(),
            n: pl.n,
            u: proj.norm(),
            sweep: ang,
            color: Color::rgba(0, 0, 0, 255),
        });
    }
    if sub.len() == 3 {
        let a = parse_point_token(&sub[0], env, points)?;
        let b = parse_point_token(&sub[1], env, points)?;
        let c3 = parse_point_token(&sub[2], env, points)?;
        let (center, r, n) = circle_from_three(a, b, c3)?;
        let v0 = a.sub(center);
        let v1 = c3.sub(center);
        let mut ang = n.dot(v0.cross(v1)).atan2(v0.dot(v1));
        if ang < 0.0 {
            ang += std::f64::consts::TAU;
        }
        return Some(CircleData {
            c: center,
            r,
            n,
            u: v0.norm(),
            sweep: ang,
            color: Color::rgba(0, 0, 0, 255),
        });
    }
    None
}

// ------------------------------------------------------------------- Surfaces
fn clamp_span(r: Option<(f64, f64)>) -> (f64, f64) {
    match r {
        Some((a, b)) => {
            let a = if a.is_finite() { a } else { -5.0 };
            let b = if b.is_finite() { b } else { 5.0 };
            if (b - a).abs() < 1e-9 {
                (a - 5.0, b + 5.0)
            } else {
                (a, b)
            }
        }
        None => (-5.0, 5.0),
    }
}

pub fn build_surface(eq: &str, range: &Range, env: &Env) -> Option<(Vec<Vec<Option<V3>>>, f64)> {
    let sides = split_top(eq, '=');
    let (target, body) = if sides.len() == 2 {
        let a = sides[0].trim().to_string();
        let b = sides[1].trim().to_string();
        let simple = |s: &str| -> Option<usize> {
            match s {
                "z" => Some(2),
                "y" => Some(1),
                "x" => Some(0),
                _ => None,
            }
        };
        if let Some(i) = simple(&a) {
            (i, b)
        } else if let Some(i) = simple(&b) {
            (i, a)
        } else {
            let e = expr::parse(eq).ok()?;
            return build_surface_implicit(&e, range, env);
        }
    } else {
        return None;
    };
    let f = expr::parse(&body).ok()?;
    let (i0, i1) = match target {
        0 => (1, 2),
        1 => (0, 2),
        _ => (0, 1),
    };
    let n = 32usize;
    let (lo0, hi0) = clamp_span(range.axis(i0));
    let (lo1, hi1) = clamp_span(range.axis(i1));
    let mut grid = vec![vec![None; n + 1]; n + 1];
    let mut span: f64 = 0.0;
    for a in 0..=n {
        for b in 0..=n {
            let u = lo0 + (hi0 - lo0) * a as f64 / n as f64;
            let v = lo1 + (hi1 - lo1) * b as f64 / n as f64;
            let mut p = [0.0f64; 3];
            p[i0] = u;
            p[i1] = v;
            let lookup = |name: &str| -> Option<f64> {
                match name {
                    "x" => Some(p[0]),
                    "y" => Some(p[1]),
                    "z" => Some(p[2]),
                    _ => env.vars.get(name).copied(),
                }
            };
            if let Some(w) = expr::eval(&f, &lookup) {
                if w.is_finite() && w.abs() < 1e6 {
                    p[target] = w;
                    grid[a][b] = Some(V3::new(p[0], p[1], p[2]));
                    span = span.max(u.abs()).max(v.abs()).max(w.abs());
                }
            }
        }
    }
    Some((grid, span.max(1.0)))
}

fn build_surface_implicit(
    e: &Expr,
    range: &Range,
    env: &Env,
) -> Option<(Vec<Vec<Option<V3>>>, f64)> {
    for target in 0..3 {
        let others: Vec<usize> = (0..3).filter(|i| *i != target).collect();
        let n = 40usize;
        let (lo0, hi0) = clamp_span(range.axis(others[0]));
        let (lo1, hi1) = clamp_span(range.axis(others[1]));
        let mut grid = vec![vec![None; n + 1]; n + 1];
        let mut span: f64 = 0.0;
        for a in 0..=n {
            for b in 0..=n {
                let u = lo0 + (hi0 - lo0) * a as f64 / n as f64;
                let v = lo1 + (hi1 - lo1) * b as f64 / n as f64;
                let mut p = [0.0f64; 3];
                p[others[0]] = u;
                p[others[1]] = v;
                let f = |t: f64| -> Option<f64> {
                    let mut q = p;
                    q[target] = t;
                    let lookup = |name: &str| -> Option<f64> {
                        match name {
                            "x" => Some(q[0]),
                            "y" => Some(q[1]),
                            "z" => Some(q[2]),
                            _ => env.vars.get(name).copied(),
                        }
                    };
                    expr::eval(e, &lookup)
                };
                let mut found = None;
                let mut prev = f(-10.0);
                let mut t = -10.0;
                while t <= 10.0 {
                    let cur = f(t);
                    if let (Some(pv), Some(cv)) = (prev, cur) {
                        if pv == 0.0 {
                            found = Some(t);
                            break;
                        }
                        if pv * cv < 0.0 {
                            let mut lo = t - 0.25;
                            let mut hi = t;
                            for _ in 0..40 {
                                let mid = (lo + hi) / 2.0;
                                if let Some(fm) = f(mid) {
                                    if (f(lo).unwrap_or(0.0) > 0.0) == (fm > 0.0) {
                                        lo = mid;
                                    } else {
                                        hi = mid;
                                    }
                                } else {
                                    break;
                                }
                            }
                            found = Some((lo + hi) / 2.0);
                            break;
                        }
                    }
                    prev = cur;
                    t += 0.25;
                }
                if let Some(tv) = found {
                    let mut q = p;
                    q[target] = tv;
                    grid[a][b] = Some(V3::new(q[0], q[1], q[2]));
                    span = span.max(u.abs()).max(v.abs()).max(tv.abs());
                }
            }
        }
        if grid.iter().flatten().filter(|x| x.is_some()).count() > 4 {
            return Some((grid, span.max(1.0)));
        }
    }
    None
}

// ------------------------------------------------------------------- Cross-section
/// Intersects every geometry with the given plane and returns 2D segments and points in that plane
#[derive(Clone, Debug)]
pub struct CrossShape {
    pub segments: Vec<(V3, V3)>,
    pub points: Vec<(V3, Color, Option<String>)>,
    pub polylines: Vec<(Vec<V3>, Color)>,
    pub circles: Vec<(V3, f64, Color)>, // center, radius, color (3D coordinates)
}

/// Best-fit plane of a (possibly non-convex) polygon, using Newell's method.
fn polygon_plane(pts: &[V3]) -> Option<Plane> {
    if pts.len() < 3 {
        return None;
    }
    let mut n = V3::ZERO;
    let mut c = V3::ZERO;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        n.x += (a.y - b.y) * (a.z + b.z);
        n.y += (a.z - b.z) * (a.x + b.x);
        n.z += (a.x - b.x) * (a.y + b.y);
        c = c.add(a);
    }
    if n.len() < 1e-9 {
        return None;
    }
    let center = c.mul(1.0 / pts.len() as f64);
    Plane::from_point_normal(center, n.norm())
}

fn polygon_plane_pieces(
    pts: &[V3],
    color: Color,
    plane: &Plane,
    segments: &mut Vec<(V3, V3)>,
    polylines: &mut Vec<(Vec<V3>, Color)>,
) {
    if pts.len() < 3 {
        return;
    }
    let coplanar = pts.iter().all(|p| plane.signed_dist(*p).abs() < 1e-7);
    if coplanar {
        let mut outline = pts.to_vec();
        outline.push(pts[0]);
        polylines.push((outline, color));
        return;
    }
    let Some(poly_pl) = polygon_plane(pts) else {
        return;
    };
    if poly_pl.n.cross(plane.n).len() < 1e-9 {
        return;
    }
    let mut hits: Vec<V3> = Vec::new();
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        let da = plane.signed_dist(a);
        let db = plane.signed_dist(b);
        if (da > 0.0) != (db > 0.0) {
            let t = da / (da - db);
            let p = a.lerp(b, t);
            if !hits.iter().any(|q| q.sub(p).len() < 1e-7) {
                hits.push(p);
            }
        }
    }
    if hits.len() == 2 {
        segments.push((hits[0], hits[1]));
    } else if hits.len() > 2 {
        let dir = plane.n.cross(poly_pl.n).norm();
        hits.sort_by(|a, b| {
            a.dot(dir)
                .partial_cmp(&b.dot(dir))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        let mut i = 0;
        while i + 1 < hits.len() {
            segments.push((hits[i], hits[i + 1]));
            i += 2;
        }
    }
}

fn points_on_common_bound(range: &Range, a: V3, b: V3) -> bool {
    for i in 0..3 {
        if let Some((lo, hi)) = range.axis(i) {
            for v in [lo, hi] {
                if v.is_finite()
                    && (a.index(i) - v).abs() < 1e-6
                    && (b.index(i) - v).abs() < 1e-6
                {
                    return true;
                }
            }
        }
    }
    false
}

fn axis_basis(d: V3) -> (V3, V3) {
    let a = if d.x.abs() < 0.9 {
        V3::new(1.0, 0.0, 0.0)
    } else {
        V3::new(0.0, 1.0, 0.0)
    };
    let u = d.cross(a).norm();
    let v = d.cross(u).norm();
    (u, v)
}

/// Points where a circle meets a plane (0 or 2).
fn circle_plane_hits(center: V3, normal: V3, r: f64, plane: &Plane) -> Vec<V3> {
    let (u, v) = axis_basis(normal);
    let a = plane.n.dot(u);
    let b = plane.n.dot(v);
    let rr = (a * a + b * b).sqrt();
    if rr < 1e-12 || r <= 0.0 {
        return Vec::new();
    }
    let k = (plane.d - plane.n.dot(center)) / r;
    let ratio = k / rr;
    if ratio.abs() > 1.0 + 1e-9 {
        return Vec::new();
    }
    let phi = b.atan2(a);
    let alpha = ratio.clamp(-1.0, 1.0).acos();
    let mut out = Vec::new();
    for s in [phi + alpha, phi - alpha] {
        out.push(
            center
                .add(u.mul(r * s.cos()))
                .add(v.mul(r * s.sin())),
        );
    }
    out
}

fn sample_curve<F: Fn(f64) -> Option<V3>>(f: F) -> Vec<Vec<V3>> {
    let n = 160usize;
    let mut out: Vec<Vec<V3>> = Vec::new();
    let mut cur: Vec<V3> = Vec::new();
    for i in 0..=n {
        let th = std::f64::consts::TAU * i as f64 / n as f64;
        match f(th) {
            Some(p) => cur.push(p),
            None => {
                if cur.len() > 1 {
                    out.push(std::mem::take(&mut cur));
                } else {
                    cur.clear();
                }
            }
        }
    }
    if cur.len() > 1 {
        if cur.len() == n + 1 {
            cur.push(cur[0]);
        }
        out.push(cur);
    }
    out
}

fn cylinder_plane_pieces(c: &CylinderData, plane: &Plane, out: &mut CrossShape) {
    let axis = c.top.sub(c.base);
    let len = axis.len();
    if len < 1e-9 {
        return;
    }
    let d = axis.mul(1.0 / len);
    let (u, v) = axis_basis(d);
    let denom = plane.n.dot(d);
    if denom.abs() > 1e-9 {
        for pl in sample_curve(|th| {
            let rim = c
                .base
                .add(u.mul(c.r * th.cos()))
                .add(v.mul(c.r * th.sin()));
            let t = (plane.d - plane.n.dot(rim)) / denom;
            if (-1e-9..=len + 1e-9).contains(&t) {
                Some(rim.add(d.mul(t.clamp(0.0, len))))
            } else {
                None
            }
        }) {
            out.polylines.push((pl, c.color));
        }
    } else {
        let base_hits = circle_plane_hits(c.base, d, c.r, plane);
        for p in base_hits {
            let q = p.add(axis);
            out.segments.push((p, q));
        }
    }
    for center in [c.base, c.top] {
        let hits = circle_plane_hits(center, d, c.r, plane);
        if hits.len() == 2 {
            out.segments.push((hits[0], hits[1]));
        }
    }
}

fn cone_plane_pieces(c: &ConeData, plane: &Plane, out: &mut CrossShape) {
    let axis = c.apex.sub(c.base);
    if axis.len() < 1e-9 {
        return;
    }
    let d = axis.norm();
    let (u, v) = axis_basis(d);
    // A plane through the apex cuts the cone in two generators plus a base chord.
    if plane.signed_dist(c.apex).abs() < 1e-7 {
        let hits = circle_plane_hits(c.base, d, c.r, plane);
        if hits.len() == 2 {
            out.segments.push((hits[0], hits[1]));
            out.segments.push((c.apex, hits[0]));
            out.segments.push((c.apex, hits[1]));
        }
        return;
    }
    for pl in sample_curve(|th| {
        let rim = c
            .base
            .add(u.mul(c.r * th.cos()))
            .add(v.mul(c.r * th.sin()));
        let dir = c.apex.sub(rim);
        let den = plane.n.dot(dir);
        if den.abs() < 1e-12 {
            return None;
        }
        let s = (plane.d - plane.n.dot(rim)) / den;
        if (-1e-9..=1.0 + 1e-9).contains(&s) {
            Some(rim.add(dir.mul(s.clamp(0.0, 1.0))))
        } else {
            None
        }
    }) {
        out.polylines.push((pl, c.color));
    }
    let hits = circle_plane_hits(c.base, d, c.r, plane);
    if hits.len() == 2 {
        out.segments.push((hits[0], hits[1]));
    }
}

pub fn cross_section(scene: &Scene, plane: &Plane) -> CrossShape {    let mut out = CrossShape {
        segments: Vec::new(),
        points: Vec::new(),
        polylines: Vec::new(),
        circles: Vec::new(),
    };
    let bx = scene.bounds.expand(0.3);
    let big = 1e5f64;
    for item in &scene.items {
        match &item.geom {
            Geom::Point { p, color } => {
                if plane.signed_dist(*p).abs() < 1e-7 {
                    out.points.push((*p, *color, item.label.clone()));
                }
            }
            Geom::Line(l) => {
                let denom = plane.n.dot(l.dir);
                if denom.abs() > 1e-9 {
                    let t = (plane.d - plane.n.dot(l.p)) / denom;
                    if t >= l.t.0 - 1e-9 && t <= l.t.1 + 1e-9 {
                        out.points.push((l.p.add(l.dir.mul(t)), l.color, None));
                    }
                } else if plane.signed_dist(l.p).abs() < 1e-7 {
                    let a = l.p.add(l.dir.mul(l.t.0.max(-big)));
                    let b = l.p.add(l.dir.mul(l.t.1.min(big)));
                    if let Some((a, b)) = clip_segment(a, b, &bx) {
                        out.segments.push((a, b));
                    }
                }
            }
            Geom::Plane { pl, .. } => {
                if pl.n.cross(plane.n).len() > 1e-9 {
                    // Intersection line of two planes
                    let dir = pl.n.cross(plane.n).norm();
                    let det = pl.n.dot(pl.n) * plane.n.dot(plane.n)
                        - pl.n.dot(plane.n) * pl.n.dot(plane.n);
                    if det.abs() < 1e-12 {
                        continue;
                    }
                    let b = pl.n.dot(plane.n);
                    let k1 = (pl.d * plane.n.dot(plane.n) - plane.d * b) / det;
                    let k2 = (plane.d * pl.n.dot(pl.n) - pl.d * b) / det;
                    let p0 = pl.n.mul(k1).add(plane.n.mul(k2));
                    let a = p0.sub(dir.mul(big));
                    let bb = p0.add(dir.mul(big));
                    if let Some((a, bb)) = clip_segment(a, bb, &bx) {
                        out.segments.push((a, bb));
                    }
                }
            }
            Geom::Circle(cd) => {
                let u = cd.u;
                let v = cd.n.cross(u).norm();
                let a = plane.n.dot(u);
                let b = plane.n.dot(v);
                let rr = (a * a + b * b).sqrt();
                if rr < 1e-12 {
                    // The circle is parallel to the cross-section
                    if plane.signed_dist(cd.c).abs() < 1e-7 {
                        let steps = (((cd.sweep.abs() / std::f64::consts::TAU) * 128.0).ceil()
                            as usize)
                            .max(2);
                        if (cd.sweep.abs() - std::f64::consts::TAU).abs() < 1e-6 {
                            out.circles.push((cd.c, cd.r, cd.color));
                        } else {
                            let mut pts = Vec::new();
                            for i in 0..=steps {
                                let t = cd.sweep * i as f64 / steps as f64;
                                pts.push(
                                    cd.c.add(u.mul(cd.r * t.cos()))
                                        .add(v.mul(cd.r * t.sin())),
                                );
                            }
                            out.polylines.push((pts, cd.color));
                        }
                    }
                } else {
                    let c = (plane.d - plane.n.dot(cd.c)) / cd.r;
                    let ratio = c / rr;
                    if ratio.abs() <= 1.0 + 1e-9 {
                        let phi = b.atan2(a);
                        let alpha = ratio.clamp(-1.0, 1.0).acos();
                        for s in [phi + alpha, phi - alpha] {
                            let t = s.rem_euclid(std::f64::consts::TAU);
                            if cd.sweep >= std::f64::consts::TAU - 1e-9
                                || t <= cd.sweep + 1e-9
                            {
                                let p = cd
                                    .c
                                    .add(u.mul(cd.r * t.cos()))
                                    .add(v.mul(cd.r * t.sin()));
                                out.points.push((p, cd.color, None));
                            }
                        }
                    }
                }
            }
            Geom::Ball(b) => {
                let dist = plane.signed_dist(b.c);
                if dist.abs() < b.r {
                    let r = (b.r * b.r - dist * dist).sqrt();
                    let foot = b.c.sub(plane.n.mul(dist));
                    if b.range.is_empty() {
                        out.circles.push((foot, r, b.color));
                    } else {
                        let (u, v) = plane.basis();
                        let n = 160usize;
                        let mut arcs: Vec<Vec<V3>> = Vec::new();
                        let mut cur: Vec<V3> = Vec::new();
                        for k in 0..=n {
                            let t = std::f64::consts::TAU * k as f64 / n as f64;
                            let p = foot.add(u.mul(r * t.cos())).add(v.mul(r * t.sin()));
                            if b.range.contains(p) {
                                cur.push(p);
                            } else if cur.len() > 1 {
                                arcs.push(std::mem::take(&mut cur));
                            } else {
                                cur.clear();
                            }
                        }
                        if cur.len() > 1 {
                            if arcs.is_empty() && cur.len() == n + 1 {
                                cur.push(cur[0]);
                            }
                            arcs.push(cur);
                        }
                        for a in arcs {
                            let closed = a.len() > 2
                                && a.first()
                                    .map(|f| f.sub(*a.last().unwrap()).len() < 1e-9)
                                    .unwrap_or(false);
                            if !closed {
                                if let (Some(f), Some(l)) = (a.first(), a.last()) {
                                    if points_on_common_bound(&b.range, *f, *l) {
                                        out.segments.push((*f, *l));
                                    }
                                }
                            }
                            out.polylines.push((a, b.color));
                        }
                    }
                }
            }
            Geom::Cylinder(c) => {
                cylinder_plane_pieces(c, plane, &mut out);
            }
            Geom::Cone(c) => {
                cone_plane_pieces(c, plane, &mut out);
            }
            Geom::Surface { grid, .. } => {
                let segs = surface_plane_segments(grid, plane);
                for (a, b) in segs {
                    out.segments.push((a, b));
                }
            }
            Geom::Polygon { pts, color } => {
                polygon_plane_pieces(pts, *color, plane, &mut out.segments, &mut out.polylines);
            }
            Geom::Vector(_, _) => {}
        }
    }
    out
}

fn surface_plane_segments(
    grid: &[Vec<Option<V3>>],
    plane: &Plane,
) -> Vec<(V3, V3)> {
    let rows = grid.len();
    if rows < 2 {
        return Vec::new();
    }
    let cols = grid[0].len();
    let mut out = Vec::new();
    for i in 0..rows - 1 {
        for j in 0..cols - 1 {
            let corners = [
                grid[i][j],
                grid[i][j + 1],
                grid[i + 1][j + 1],
                grid[i + 1][j],
            ];
            if corners.iter().any(|c| c.is_none()) {
                continue;
            }
            let pts: Vec<V3> = corners.iter().map(|c| c.unwrap()).collect();
            let ds: Vec<f64> = pts.iter().map(|p| plane.signed_dist(*p)).collect();
            let mut hits: Vec<V3> = Vec::new();
            for k in 0..4 {
                let a = pts[k];
                let b = pts[(k + 1) % 4];
                let da = ds[k];
                let db = ds[(k + 1) % 4];
                if (da > 0.0) != (db > 0.0) {
                    let t = da / (da - db);
                    hits.push(a.lerp(b, t));
                }
            }
            if hits.len() == 2 {
                out.push((hits[0], hits[1]));
            }
        }
    }
    out
}
