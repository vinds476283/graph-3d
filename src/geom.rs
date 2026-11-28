//! Basic 3D geometry types and utilities.

use crate::expr;

#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl V3 {
    pub const fn new(x: f64, y: f64, z: f64) -> Self {
        V3 { x, y, z }
    }
    pub const ZERO: V3 = V3::new(0.0, 0.0, 0.0);
    pub fn add(self, o: V3) -> V3 {
        V3::new(self.x + o.x, self.y + o.y, self.z + o.z)
    }
    pub fn sub(self, o: V3) -> V3 {
        V3::new(self.x - o.x, self.y - o.y, self.z - o.z)
    }
    pub fn mul(self, k: f64) -> V3 {
        V3::new(self.x * k, self.y * k, self.z * k)
    }
    pub fn dot(self, o: V3) -> f64 {
        self.x * o.x + self.y * o.y + self.z * o.z
    }
    pub fn cross(self, o: V3) -> V3 {
        V3::new(
            self.y * o.z - self.z * o.y,
            self.z * o.x - self.x * o.z,
            self.x * o.y - self.y * o.x,
        )
    }
    pub fn len(self) -> f64 {
        self.dot(self).sqrt()
    }
    pub fn norm(self) -> V3 {
        let l = self.len();
        if l == 0.0 {
            V3::ZERO
        } else {
            self.mul(1.0 / l)
        }
    }
    pub fn is_zero(self) -> bool {
        self.len() < 1e-12
    }
    pub fn lerp(self, o: V3, t: f64) -> V3 {
        self.add(o.sub(self).mul(t))
    }
    pub fn index(self, i: usize) -> f64 {
        match i {
            0 => self.x,
            1 => self.y,
            _ => self.z,
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct Plane {
    pub n: V3,
    pub d: f64,
}

impl Plane {
    pub fn new(n: V3, d: f64) -> Option<Plane> {
        let len = n.len();
        if len < 1e-12 {
            return None;
        }
        Some(Plane {
            n: n.mul(1.0 / len),
            d: d / len,
        })
    }
    pub fn from_point_normal(p: V3, n: V3) -> Option<Plane> {
        Plane::new(n, n.dot(p))
    }
    pub fn signed_dist(&self, p: V3) -> f64 {
        self.n.dot(p) - self.d
    }
    /// Parameter t of the intersection of a line and a plane (p + t*d)
    pub fn ray_t(&self, p: V3, dir: V3) -> Option<f64> {
        let denom = self.n.dot(dir);
        if denom.abs() < 1e-12 {
            None
        } else {
            Some((self.d - self.n.dot(p)) / denom)
        }
    }
    /// An orthonormal basis inside the plane
    pub fn basis(&self) -> (V3, V3) {
        let a = if self.n.x.abs() < 0.9 {
            V3::new(1.0, 0.0, 0.0)
        } else {
            V3::new(0.0, 1.0, 0.0)
        };
        let u = self.n.cross(a).norm();
        let v = self.n.cross(u).norm();
        (u, v)
    }
    pub fn project(&self, p: V3) -> V3 {
        p.sub(self.n.mul(self.signed_dist(p)))
    }
}

/// Value range (only the lower/upper bounds needed for drawing are kept)
#[derive(Clone, Debug, Default)]
pub struct Range {
    pub x: Option<(f64, f64)>,
    pub y: Option<(f64, f64)>,
    pub z: Option<(f64, f64)>,
}

impl Range {
    pub fn is_empty(&self) -> bool {
        self.x.is_none() && self.y.is_none() && self.z.is_none()
    }
    pub fn axis(&self, i: usize) -> Option<(f64, f64)> {
        match i {
            0 => self.x,
            1 => self.y,
            _ => self.z,
        }
    }
    pub fn contains(&self, p: V3) -> bool {
        let checks = [
            (self.x, p.x),
            (self.y, p.y),
            (self.z, p.z),
        ];
        for (r, v) in checks {
            if let Some((lo, hi)) = r {
                if v < lo - 1e-9 || v > hi + 1e-9 {
                    return false;
                }
            }
        }
        true
    }
    /// Valid interval of parameter t on the line p + t*d
    pub fn param_interval(&self, p: V3, d: V3) -> Option<(f64, f64)> {
        let mut lo = f64::NEG_INFINITY;
        let mut hi = f64::INFINITY;
        for i in 0..3 {
            if let Some((a, b)) = self.axis(i) {
                let pi = p.index(i);
                let di = d.index(i);
                if di.abs() < 1e-12 {
                    if pi < a - 1e-9 || pi > b + 1e-9 {
                        return None;
                    }
                } else {
                    let t1 = (a - pi) / di;
                    let t2 = (b - pi) / di;
                    lo = lo.max(t1.min(t2));
                    hi = hi.min(t1.max(t2));
                }
            }
        }
        if lo > hi {
            None
        } else {
            Some((lo, hi))
        }
    }
}

/// Parses `{|3>x>=1 0<=y<2 z!=5}` and returns the Range (or an error)
pub fn parse_range(
    s: &str,
    lookup_value: &dyn Fn(&str) -> Option<f64>,
) -> Result<Range, String> {
    let inner = expr::strip_group(s).trim();
    if inner.is_empty() {
        return Ok(Range::default());
    }
    let mut r = Range::default();
    for cond in inner.split_whitespace() {
        parse_condition(cond, &mut r, lookup_value)?;
    }
    Ok(r)
}

fn parse_condition(
    cond: &str,
    r: &mut Range,
    lookup_value: &dyn Fn(&str) -> Option<f64>,
) -> Result<(), String> {
    let mut parts: Vec<String> = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = cond.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c == '<' || c == '>' || c == '!' || c == '=' {
            let mut op = String::new();
            op.push(c);
            i += 1;
            if i < chars.len() && chars[i] == '=' {
                op.push('=');
                i += 1;
            }
            if !cur.is_empty() {
                parts.push(std::mem::take(&mut cur));
            }
            parts.push(op);
        } else {
            cur.push(c);
            i += 1;
        }
    }
    if !cur.is_empty() {
        parts.push(cur);
    }
    // parts: A op B or A op V op B
    let axis_of = |s: &str| -> Option<usize> {
        let t = s.trim();
        match t {
            "x" => Some(0),
            "y" => Some(1),
            "z" => Some(2),
            _ => None,
        }
    };
    let val_of = |s: &str| -> Result<f64, String> {
        expr::eval_str(s.trim(), lookup_value).ok_or_else(|| "取值范围非法".to_string())
    };
    let mut apply = |axis: usize, op: &str, v: f64, is_lower: bool| {
        let slot = match axis {
            0 => &mut r.x,
            1 => &mut r.y,
            _ => &mut r.z,
        };
        match op {
            "!=" => {}
            _ => {
                let entry = slot.get_or_insert((f64::NEG_INFINITY, f64::INFINITY));
                if is_lower {
                    entry.0 = entry.0.max(v);
                } else {
                    entry.1 = entry.1.min(v);
                }
            }
        }
    };

    if parts.len() == 3 {
        let (a, op, b) = (&parts[0], &parts[1], &parts[2]);
        if let Some(ax) = axis_of(a) {
            // x op b
            let v = val_of(b)?;
            let lower = matches!(op.as_str(), ">" | ">=");
            apply(ax, op, v, lower);
        } else if let Some(ax) = axis_of(b) {
            // a op x
            let v = val_of(a)?;
            let lower = matches!(op.as_str(), "<" | "<=");
            apply(ax, op, v, lower);
        } else {
            return Err("取值范围非法".to_string());
        }
    } else if parts.len() == 5 {
        let (a, op1, v, op2, b) = (
            &parts[0],
            &parts[1],
            &parts[2],
            &parts[3],
            &parts[4],
        );
        let ax = axis_of(v).ok_or_else(|| "取值范围非法".to_string())?;
        let av = val_of(a)?;
        let bv = val_of(b)?;
        apply(ax, op1, av, matches!(op1.as_str(), ">" | ">="));
        apply(ax, op2, bv, matches!(op2.as_str(), ">" | ">="));
    } else {
        return Err("取值范围非法".to_string());
    }
    Ok(())
}

// ------------------------------------------------------------------- Colors
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Color {
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub a: u8,
}

impl Color {
    pub const fn rgba(r: u8, g: u8, b: u8, a: u8) -> Self {
        Color { r, g, b, a }
    }
}

fn named_color(name: &str) -> Option<(u8, u8, u8)> {
    let n = name.trim().to_ascii_lowercase();
    let v = match n.as_str() {
        "black" => (0, 0, 0),
        "white" => (255, 255, 255),
        "red" => (255, 0, 0),
        "green" => (0, 128, 0),
        "lime" => (0, 255, 0),
        "blue" => (0, 0, 255),
        "yellow" => (255, 255, 0),
        "cyan" | "aqua" => (0, 255, 255),
        "magenta" | "fuchsia" => (255, 0, 255),
        "gray" | "grey" => (128, 128, 128),
        "silver" => (192, 192, 192),
        "maroon" => (128, 0, 0),
        "olive" => (128, 128, 0),
        "purple" => (128, 0, 128),
        "teal" => (0, 128, 128),
        "navy" => (0, 0, 128),
        "orange" => (255, 165, 0),
        "brown" => (165, 42, 42),
        "pink" => (255, 192, 203),
        "gold" => (255, 215, 0),
        "violet" => (238, 130, 238),
        "indigo" => (75, 0, 130),
        "darkgreen" => (0, 100, 0),
        "darkblue" => (0, 0, 139),
        "darkred" => (139, 0, 0),
        "lightgray" | "lightgrey" => (211, 211, 211),
        "darkgray" | "darkgrey" => (169, 169, 169),
        "transparent" => (0, 0, 0),
        _ => return None,
    };
    Some(v)
}

fn hex_val(s: &str) -> Option<u8> {
    u8::from_str_radix(s, 16).ok()
}

fn clamp_u8(v: f64) -> u8 {
    if v.is_nan() {
        0
    } else {
        v.max(0.0).min(255.0).round() as u8
    }
}

fn hsl_to_rgb(h: f64, s: f64, l: f64) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0) / 360.0;
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h * 6.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = if h < 1.0 / 6.0 {
        (c, x, 0.0)
    } else if h < 2.0 / 6.0 {
        (x, c, 0.0)
    } else if h < 3.0 / 6.0 {
        (0.0, c, x)
    } else if h < 4.0 / 6.0 {
        (0.0, x, c)
    } else if h < 5.0 / 6.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };
    (
        clamp_u8((r + m) * 255.0),
        clamp_u8((g + m) * 255.0),
        clamp_u8((b + m) * 255.0),
    )
}

/// Parses a CSS color
pub fn parse_color(s: &str) -> Option<Color> {
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    if let Some(hex) = t.strip_prefix('#') {
        let h: Vec<char> = hex.chars().collect();
        if !h.iter().all(|c| c.is_ascii_hexdigit()) {
            return None;
        }
        match h.len() {
            3 => Some(Color::rgba(
                hex_val(&format!("{}{}", h[0], h[0]))?,
                hex_val(&format!("{}{}", h[1], h[1]))?,
                hex_val(&format!("{}{}", h[2], h[2]))?,
                255,
            )),
            4 => Some(Color::rgba(
                hex_val(&format!("{}{}", h[0], h[0]))?,
                hex_val(&format!("{}{}", h[1], h[1]))?,
                hex_val(&format!("{}{}", h[2], h[2]))?,
                hex_val(&format!("{}{}", h[3], h[3]))?,
            )),
            6 => Some(Color::rgba(
                hex_val(&hex[0..2])?,
                hex_val(&hex[2..4])?,
                hex_val(&hex[4..6])?,
                255,
            )),
            8 => Some(Color::rgba(
                hex_val(&hex[0..2])?,
                hex_val(&hex[2..4])?,
                hex_val(&hex[4..6])?,
                hex_val(&hex[6..8])?,
            )),
            _ => None,
        }
    } else if let Some(rest) = t.strip_prefix("rgb") {
        let (is_hsl, rest) = if let Some(r) = rest.strip_prefix('a') {
            (false, r)
        } else {
            (false, rest)
        };
        let _ = is_hsl;
        let inner = rest.trim().trim_start_matches('(').trim_end_matches(')');
        let parts: Vec<&str> = inner.split(',').map(|s| s.trim()).collect();
        if parts.len() != 3 && parts.len() != 4 {
            return None;
        }
        let num = |s: &str| -> Option<f64> {
            if let Some(p) = s.strip_suffix('%') {
                p.trim().parse::<f64>().ok().map(|v| v * 2.55)
            } else {
                s.parse::<f64>().ok()
            }
        };
        let r = num(parts[0])?;
        let g = num(parts[1])?;
        let b = num(parts[2])?;
        let a = if parts.len() == 4 {
            let v = num(parts[3])?;
            clamp_u8(if v <= 1.0 { v * 255.0 } else { v })
        } else {
            255
        };
        Some(Color::rgba(clamp_u8(r), clamp_u8(g), clamp_u8(b), a))
    } else if let Some(rest) = t.strip_prefix("hsl") {
        let rest = rest.strip_prefix('a').unwrap_or(rest);
        let inner = rest.trim().trim_start_matches('(').trim_end_matches(')');
        let parts: Vec<&str> = inner.split(',').map(|s| s.trim()).collect();
        if parts.len() != 3 && parts.len() != 4 {
            return None;
        }
        let h = parts[0].trim_end_matches("deg").trim().parse::<f64>().ok()?;
        let s = parts[1].trim_end_matches('%').trim().parse::<f64>().ok()? / 100.0;
        let l = parts[2].trim_end_matches('%').trim().parse::<f64>().ok()? / 100.0;
        let (r, g, b) = hsl_to_rgb(h, s, l);
        let a = if parts.len() == 4 {
            clamp_u8(parts[3].parse::<f64>().ok()?.min(1.0) * 255.0)
        } else {
            255
        };
        Some(Color::rgba(r, g, b, a))
    } else {
        named_color(t).map(|(r, g, b)| Color::rgba(r, g, b, 255))
    }
}

// ------------------------------------------------------------------ Box clipping
#[derive(Clone, Copy, Debug)]
pub struct Box3 {
    pub min: V3,
    pub max: V3,
}

impl Box3 {
    pub fn new(min: V3, max: V3) -> Self {
        Box3 { min, max }
    }
    pub fn center(&self) -> V3 {
        self.min.add(self.max).mul(0.5)
    }
    pub fn size(&self) -> f64 {
        self.max.sub(self.min).len().max(1e-6)
    }
    pub fn expand(&self, k: f64) -> Box3 {
        let c = self.center();
        let h = self.max.sub(self.min).mul(0.5 * (1.0 + k));
        Box3::new(c.sub(h), c.add(h))
    }
    pub fn corners(&self) -> [V3; 8] {
        [
            V3::new(self.min.x, self.min.y, self.min.z),
            V3::new(self.max.x, self.min.y, self.min.z),
            V3::new(self.max.x, self.max.y, self.min.z),
            V3::new(self.min.x, self.max.y, self.min.z),
            V3::new(self.min.x, self.min.y, self.max.z),
            V3::new(self.max.x, self.min.y, self.max.z),
            V3::new(self.max.x, self.max.y, self.max.z),
            V3::new(self.min.x, self.max.y, self.max.z),
        ]
    }
}

/// Liang-Barsky segment clipping
pub fn clip_segment(a: V3, b: V3, bx: &Box3) -> Option<(V3, V3)> {
    let d = b.sub(a);
    let mut t0 = 0.0f64;
    let mut t1 = 1.0f64;
    let p = [-d.x, d.x, -d.y, d.y, -d.z, d.z];
    let q = [
        a.x - bx.min.x,
        bx.max.x - a.x,
        a.y - bx.min.y,
        bx.max.y - a.y,
        a.z - bx.min.z,
        bx.max.z - a.z,
    ];
    for i in 0..6 {
        if p[i].abs() < 1e-12 {
            if q[i] < 0.0 {
                return None;
            }
        } else {
            let r = q[i] / p[i];
            if p[i] < 0.0 {
                if r > t1 {
                    return None;
                }
                if r > t0 {
                    t0 = r;
                }
            } else {
                if r < t0 {
                    return None;
                }
                if r < t1 {
                    t1 = r;
                }
            }
        }
    }
    Some((a.lerp(b, t0), a.lerp(b, t1)))
}

/// Intersection polygon of a plane and a box
pub fn plane_box_polygon(pl: &Plane, bx: &Box3) -> Vec<V3> {
    let c = bx.corners();
    let edges = [
        (0, 1),
        (1, 2),
        (2, 3),
        (3, 0),
        (4, 5),
        (5, 6),
        (6, 7),
        (7, 4),
        (0, 4),
        (1, 5),
        (2, 6),
        (3, 7),
    ];
    let mut pts: Vec<V3> = Vec::new();
    for (i, j) in edges {
        let a = c[i];
        let b = c[j];
        let da = pl.signed_dist(a);
        let db = pl.signed_dist(b);
        if (da > 0.0) != (db > 0.0) || da.abs() < 1e-9 {
            let t = if (da - db).abs() < 1e-12 {
                0.0
            } else {
                da / (da - db)
            };
            let p = a.lerp(b, t);
            if !pts.iter().any(|q| q.sub(p).len() < 1e-9) {
                pts.push(p);
            }
        }
    }
    if pts.len() < 3 {
        return pts;
    }
    // Sort around the plane basis
    let (u, v) = pl.basis();
    let center = pts
        .iter()
        .fold(V3::ZERO, |acc, p| acc.add(*p))
        .mul(1.0 / pts.len() as f64);
    pts.sort_by(|a, b| {
        let aa = a.sub(center).dot(v).atan2(a.sub(center).dot(u));
        let bb = b.sub(center).dot(v).atan2(b.sub(center).dot(u));
        aa.partial_cmp(&bb).unwrap_or(std::cmp::Ordering::Equal)
    });
    pts
}

/// Circle through three points
pub fn circle_from_three(a: V3, b: V3, c: V3) -> Option<(V3, f64, V3)> {
    // Returns (center, radius, normal)
    let ab = b.sub(a);
    let ac = c.sub(a);
    let n = ab.cross(ac);
    if n.len() < 1e-9 {
        return None;
    }
    let n = n.norm();
    let ab2 = ab.dot(ab);
    let ac2 = ac.dot(ac);
    let d = ab.cross(ac);
    let center = a.add(
        ac
            .mul(ab2)
            .cross(d)
            .add(d.cross(ab).mul(ac2))
            .mul(1.0 / (2.0 * d.dot(d))),
    );
    Some((center, center.sub(a).len(), n))
}
