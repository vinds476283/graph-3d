//! In-app Markdown viewer used by the `document` command.
//!
//! It renders the subset of Markdown used by the documentation: headings,
//! paragraphs, lists, tables, quotes, code and inline markup. A small LaTeX
//! renderer draws the math used in the docs (fractions, roots, scripts,
//! Greek letters and a few operators).

use eframe::egui::text::LayoutJob;
use eframe::egui::{self, Color32, FontId, Pos2, Sense, Stroke, TextFormat, Vec2};

pub enum LinkAction {
    Doc(String),
    Url(String),
}

// ------------------------------------------------------------------ blocks

enum Block {
    Heading(u8, String),
    Paragraph(String),
    Bullets(Vec<String>),
    Ordered(Vec<String>),
    Table(Vec<Vec<String>>),
    Code(String),
    Quote(String),
    Rule,
}

fn is_table_sep(line: &str) -> bool {
    let t = line.trim();
    if !t.starts_with('|') {
        return false;
    }
    let cells: Vec<&str> = t.trim_matches('|').split('|').collect();
    !cells.is_empty()
        && cells
            .iter()
            .all(|c| {
                let c = c.trim();
                !c.is_empty() && c.chars().all(|ch| ch == '-' || ch == ':' || ch == ' ')
            })
}

fn split_row(line: &str) -> Vec<String> {
    let t = line.trim().trim_start_matches('|').trim_end_matches('|');
    let mut out: Vec<String> = Vec::new();
    let mut cur = String::new();
    let chars: Vec<char> = t.chars().collect();
    let mut i = 0;
    let mut braces = 0i32;
    let mut in_code = false;
    let mut in_math = false;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() {
            cur.push(c);
            cur.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if c == '`' {
            in_code = !in_code;
            cur.push(c);
            i += 1;
            continue;
        }
        if !in_code && c == '$' {
            in_math = !in_math;
            cur.push(c);
            i += 1;
            continue;
        }
        if !in_code && !in_math {
            if c == '[' && i + 1 < chars.len() && chars[i + 1] == '[' {
                braces += 1;
            } else if c == ']' && i + 1 < chars.len() && chars[i + 1] == ']' && braces > 0 {
                braces -= 1;
            }
        }
        if c == '|' && !in_code && !in_math && braces == 0 {
            out.push(cur.trim().to_string());
            cur.clear();
        } else {
            cur.push(c);
        }
        i += 1;
    }
    out.push(cur.trim().to_string());
    out
}

fn parse_blocks(text: &str) -> Vec<Block> {
    let lines: Vec<&str> = text.lines().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < lines.len() {
        let line = lines[i];
        let t = line.trim();
        if t.is_empty() {
            i += 1;
            continue;
        }
        if t.starts_with("```") {
            let mut code = String::new();
            i += 1;
            while i < lines.len() && !lines[i].trim().starts_with("```") {
                code.push_str(lines[i]);
                code.push('\n');
                i += 1;
            }
            i += 1;
            out.push(Block::Code(code));
            continue;
        }
        if t.starts_with('#') {
            let level = t.chars().take_while(|c| *c == '#').count().min(6) as u8;
            let rest = t[level as usize..].trim().trim_end_matches('#').trim();
            out.push(Block::Heading(level, rest.to_string()));
            i += 1;
            continue;
        }
        if t == "---" || t == "***" || t == "___" {
            out.push(Block::Rule);
            i += 1;
            continue;
        }
        if t.starts_with('|') && i + 1 < lines.len() && is_table_sep(lines[i + 1]) {
            let mut rows = vec![split_row(t)];
            i += 2;
            while i < lines.len() && lines[i].trim().starts_with('|') {
                rows.push(split_row(lines[i]));
                i += 1;
            }
            out.push(Block::Table(rows));
            continue;
        }
        if t.starts_with("- ") || t.starts_with("* ") || t.starts_with("+ ") {
            let mut items = Vec::new();
            while i < lines.len() {
                let l = lines[i].trim();
                if l.starts_with("- ") || l.starts_with("* ") || l.starts_with("+ ") {
                    items.push(l[2..].trim().to_string());
                    i += 1;
                } else {
                    break;
                }
            }
            out.push(Block::Bullets(items));
            continue;
        }
        // ordered list: "1. xxx"
        {
            let mut rest = t;
            let mut digits = 0;
            while let Some(c) = rest.chars().next() {
                if c.is_ascii_digit() {
                    digits += 1;
                    rest = &rest[1..];
                } else {
                    break;
                }
            }
            if digits > 0 && (rest.starts_with(". ") || rest.starts_with(')')) {
                let mut items = Vec::new();
                while i < lines.len() {
                    let l = lines[i].trim();
                    let mut r = l;
                    let mut d = 0;
                    while let Some(c) = r.chars().next() {
                        if c.is_ascii_digit() {
                            d += 1;
                            r = &r[1..];
                        } else {
                            break;
                        }
                    }
                    if d > 0 && (r.starts_with(". ") || r.starts_with(')')) {
                        items.push(r.trim_start_matches('.').trim_start_matches(')').trim().to_string());
                        i += 1;
                    } else {
                        break;
                    }
                }
                if !items.is_empty() {
                    out.push(Block::Ordered(items));
                    continue;
                }
            }
        }
        if t.starts_with('>') {
            let mut q = String::new();
            while i < lines.len() && lines[i].trim().starts_with('>') {
                q.push_str(lines[i].trim().trim_start_matches('>').trim());
                q.push(' ');
                i += 1;
            }
            out.push(Block::Quote(q.trim().to_string()));
            continue;
        }
        // paragraph
        let mut p = String::from(t);
        i += 1;
        while i < lines.len() {
            let l = lines[i].trim();
            if l.is_empty()
                || l.starts_with('#')
                || l.starts_with("```")
                || l.starts_with('|')
                || l.starts_with("- ")
                || l.starts_with("* ")
                || l.starts_with("> ")
                || is_table_sep(l)
            {
                break;
            }
            p.push(' ');
            p.push_str(l);
            i += 1;
        }
        out.push(Block::Paragraph(p));
    }
    out
}

// ------------------------------------------------------------------ inline

enum Inline {
    Text(String, bool),
    Code(String),
    Math(String),
    DocLink(String, String),
    UrlLink(String, String),
    Italic(String),
}

fn parse_inline(s: &str) -> Vec<Inline> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut buf = String::new();
    let mut i = 0usize;
    let flush = |buf: &mut String, out: &mut Vec<Inline>| {
        if !buf.is_empty() {
            out.push(Inline::Text(std::mem::take(buf), false));
        }
    };
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' && i + 1 < chars.len() && (chars[i + 1] == '[' || chars[i + 1] == '|' || chars[i + 1] == '`') {
            buf.push(chars[i + 1]);
            i += 2;
            continue;
        }
        if c == '$' {
            let mut j = i + 1;
            while j < chars.len() && chars[j] != '$' {
                j += 1;
            }
            if j < chars.len() {
                flush(&mut buf, &mut out);
                out.push(Inline::Math(chars[i + 1..j].iter().collect()));
                i = j + 1;
                continue;
            }
        }
        if c == '`' {
            let mut j = i + 1;
            while j < chars.len() && chars[j] != '`' {
                j += 1;
            }
            if j < chars.len() {
                flush(&mut buf, &mut out);
                out.push(Inline::Code(chars[i + 1..j].iter().collect()));
                i = j + 1;
                continue;
            }
        }
        if c == '[' && i + 1 < chars.len() && chars[i + 1] == '[' {
            if let Some(end) = find_sub(&chars, i + 2, &[']', ']']) {
                let inner: String = chars[i + 2..end].iter().collect();
                flush(&mut buf, &mut out);
                let (target, label) = match inner.split_once('|') {
                    Some((t, l)) => (t.trim().to_string(), l.trim().to_string()),
                    None => (inner.trim().to_string(), inner.trim().to_string()),
                };
                out.push(Inline::DocLink(target, label));
                i = end + 2;
                continue;
            }
        }
        if c == '[' {
            if let Some(close) = find_char(&chars, i + 1, ']') {
                if close + 1 < chars.len() && chars[close + 1] == '(' {
                    if let Some(end) = find_char(&chars, close + 2, ')') {
                        let label: String = chars[i + 1..close].iter().collect();
                        let url: String = chars[close + 2..end].iter().collect();
                        flush(&mut buf, &mut out);
                        out.push(Inline::UrlLink(url.trim().to_string(), label.trim().to_string()));
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        if c == '*' && i + 1 < chars.len() && chars[i + 1] == '*' {
            if let Some(end) = find_sub(&chars, i + 2, &['*', '*']) {
                flush(&mut buf, &mut out);
                let inner: String = chars[i + 2..end].iter().collect();
                out.push(Inline::Text(inner, true));
                i = end + 2;
                continue;
            }
        }
        if c == '*' {
            if let Some(end) = find_char(&chars, i + 1, '*') {
                flush(&mut buf, &mut out);
                let inner: String = chars[i + 1..end].iter().collect();
                out.push(Inline::Italic(inner));
                i = end + 1;
                continue;
            }
        }
        buf.push(c);
        i += 1;
    }
    flush(&mut buf, &mut out);
    out
}

fn find_char(chars: &[char], from: usize, c: char) -> Option<usize> {
    (from..chars.len()).find(|i| chars[*i] == c)
}

fn find_sub(chars: &[char], from: usize, pat: &[char]) -> Option<usize> {
    if from >= chars.len() {
        return None;
    }
    let mut i = from;
    while i + pat.len() <= chars.len() {
        if chars[i..i + pat.len()] == *pat {
            return Some(i);
        }
        i += 1;
    }
    None
}

// ------------------------------------------------------------------ rendering

pub fn render(ui: &mut egui::Ui, text: &str) -> Vec<LinkAction> {
    let mut actions = Vec::new();
    let body = ui.visuals().text_color();
    let mut grid_id = 0usize;
    for block in parse_blocks(text) {
        match block {
            Block::Heading(level, s) => {
                let size = match level {
                    1 => 26.0,
                    2 => 21.0,
                    3 => 18.0,
                    _ => 16.0,
                };
                ui.add_space(if level <= 2 { 10.0 } else { 6.0 });
                let mut job = LayoutJob::default();
                job.append(
                    &s,
                    0.0,
                    TextFormat {
                        font_id: FontId::proportional(size),
                        color: body,
                        ..Default::default()
                    },
                );
                ui.label(job);
                if level <= 2 {
                    let y = ui.cursor().top();
                    let w = ui.available_width();
                    ui.painter().line_segment(
                        [Pos2::new(ui.cursor().left(), y), Pos2::new(ui.cursor().left() + w, y)],
                        Stroke::new(1.0, ui.visuals().widgets.noninteractive.bg_stroke.color),
                    );
                }
                ui.add_space(4.0);
            }
            Block::Paragraph(s) => {
                ui.horizontal_wrapped(|ui| render_inline(ui, &s, &mut actions));
                ui.add_space(6.0);
            }
            Block::Bullets(items) => {
                for it in items {
                    ui.horizontal(|ui| {
                        ui.label("•");
                        ui.horizontal_wrapped(|ui| render_inline(ui, &it, &mut actions));
                    });
                }
                ui.add_space(6.0);
            }
            Block::Ordered(items) => {
                for (n, it) in items.iter().enumerate() {
                    ui.horizontal(|ui| {
                        ui.label(format!("{}.", n + 1));
                        ui.horizontal_wrapped(|ui| render_inline(ui, it, &mut actions));
                    });
                }
                ui.add_space(6.0);
            }
            Block::Table(rows) => {
                if rows.is_empty() {
                    continue;
                }
                grid_id += 1;
                egui::Grid::new(format!("mdtable{}", grid_id))
                    .striped(true)
                    .min_col_width(40.0)
                    .show(ui, |ui| {
                        for (ri, row) in rows.iter().enumerate() {
                            for cell in row {
                                if ri == 0 {
                                    let mut job = LayoutJob::default();
                                    job.append(
                                        cell,
                                        0.0,
                                        TextFormat {
                                            font_id: FontId::proportional(14.0),
                                            color: body,
                                            italics: false,
                                            ..Default::default()
                                        },
                                    );
                                    ui.label(job);
                                } else {
                                    let w = if row.len() <= 2 {
                                        320.0
                                    } else if row.len() <= 3 {
                                        240.0
                                    } else {
                                        170.0
                                    };
                                    ui.vertical(|ui| {
                                        ui.set_width(w);
                                        ui.set_max_width(w);
                                        render_inline(ui, cell, &mut actions);
                                    });
                                }
                            }
                            ui.end_row();
                        }
                    });
                ui.add_space(6.0);
            }
            Block::Code(code) => {
                let mut job = LayoutJob::default();
                job.append(
                    &code,
                    0.0,
                    TextFormat {
                        font_id: FontId::monospace(13.0),
                        color: body,
                        ..Default::default()
                    },
                );
                egui::Frame::new()
                    .fill(ui.visuals().extreme_bg_color)
                    .inner_margin(6.0)
                    .show(ui, |ui| {
                        ui.label(job);
                    });
                ui.add_space(6.0);
            }
            Block::Quote(s) => {
                ui.horizontal(|ui| {
                    ui.label(egui::RichText::new("│").color(ui.visuals().weak_text_color()));
                    ui.horizontal_wrapped(|ui| render_inline(ui, &s, &mut actions));
                });
                ui.add_space(6.0);
            }
            Block::Rule => {
                ui.separator();
            }
        }
    }
    actions
}

fn render_inline(ui: &mut egui::Ui, s: &str, actions: &mut Vec<LinkAction>) {
    for item in parse_inline(s) {
        match item {
            Inline::Text(t, bold) => {
                let mut rt = egui::RichText::new(t);
                if bold {
                    rt = rt.strong();
                }
                ui.add(egui::Label::new(rt).wrap_mode(egui::TextWrapMode::Wrap));
            }
            Inline::Italic(t) => {
                ui.add(egui::Label::new(egui::RichText::new(t).italics()).wrap_mode(egui::TextWrapMode::Wrap));
            }
            Inline::Code(t) => {
                let mut job = LayoutJob::default();
                job.append(
                    &t,
                    0.0,
                    TextFormat {
                        font_id: FontId::monospace(13.0),
                        color: ui.visuals().text_color(),
                        background: ui.visuals().extreme_bg_color,
                        ..Default::default()
                    },
                );
                ui.label(job);
            }
            Inline::Math(t) => {
                math_widget(ui, &t, 16.0);
            }
            Inline::DocLink(target, label) => {
                let resp = ui.link(label);
                if resp.clicked() {
                    actions.push(LinkAction::Doc(target));
                }
            }
            Inline::UrlLink(url, label) => {
                let resp = ui.link(label);
                if resp.clicked() {
                    actions.push(LinkAction::Url(url));
                }
            }
        }
    }
}

// ------------------------------------------------------------------ math

fn math_widget(ui: &mut egui::Ui, src: &str, size: f32) {
    let node = math_parse(src);
    let met = math_measure(ui.ctx(), &node, size);
    let (rect, _resp) = ui.allocate_exact_size(Vec2::new(met.w.max(1.0), met.asc + met.desc), Sense::hover());
    let color = ui.visuals().text_color();
    math_paint(ui.painter().clone(), ui.ctx(), &node, rect.left(), rect.top() + met.asc, size, color);
}

enum M {
    Row(Vec<M>),
    Text(String, bool),
    Space(f32),
    Frac(Box<M>, Box<M>),
    Sqrt(Box<M>),
    Script {
        base: Box<M>,
        sup: Option<Box<M>>,
        sub: Option<Box<M>>,
    },
    Over(Box<M>),
}

struct Parser {
    chars: Vec<char>,
    i: usize,
}

fn math_parse(s: &str) -> M {
    let mut p = Parser {
        chars: s.chars().collect(),
        i: 0,
    };
    let row = p.parse_row(false);
    M::Row(row)
}

impl Parser {
    fn peek(&self) -> Option<char> {
        self.chars.get(self.i).copied()
    }
    fn bump(&mut self) -> Option<char> {
        let c = self.peek();
        if c.is_some() {
            self.i += 1;
        }
        c
    }
    fn parse_row(&mut self, stop_brace: bool) -> Vec<M> {
        let mut out: Vec<M> = Vec::new();
        while let Some(c) = self.peek() {
            if stop_brace && c == '}' {
                self.bump();
                break;
            }
            match c {
                '^' | '_' => {
                    self.bump();
                    let atom = self.parse_atom().unwrap_or(M::Space(0.0));
                    let base = out.pop().unwrap_or(M::Space(0.0));
                    let (mut sup, mut sub) = (None, None);
                    if c == '^' {
                        sup = Some(Box::new(atom));
                    } else {
                        sub = Some(Box::new(atom));
                    }
                    // another script directly after
                    if let Some(nc) = self.peek() {
                        if nc == '^' || nc == '_' {
                            self.bump();
                            let a2 = self.parse_atom().unwrap_or(M::Space(0.0));
                            if nc == '^' {
                                sup = Some(Box::new(a2));
                            } else {
                                sub = Some(Box::new(a2));
                            }
                        }
                    }
                    out.push(M::Script {
                        base: Box::new(base),
                        sup,
                        sub,
                    });
                }
                '{' => {
                    self.bump();
                    let inner = self.parse_row(true);
                    out.push(M::Row(inner));
                }
                '}' => {
                    self.bump();
                }
                '~' => {
                    self.bump();
                    out.push(M::Space(0.22));
                }
                ' ' => {
                    self.bump();
                    out.push(M::Space(0.12));
                }
                _ => {
                    if let Some(a) = self.parse_atom() {
                        out.push(a);
                    }
                }
            }
        }
        out
    }

    fn parse_atom(&mut self) -> Option<M> {
        let c = self.peek()?;
        if c == '{' {
            self.bump();
            return Some(M::Row(self.parse_row(true)));
        }
        if c == '\\' {
            self.bump();
            let mut name = String::new();
            while let Some(ch) = self.peek() {
                if ch.is_ascii_alphabetic() {
                    name.push(ch);
                    self.bump();
                } else {
                    break;
                }
            }
            return Some(self.command(&name));
        }
        if c.is_ascii_digit() || c == '.' {
            let mut num = String::new();
            while let Some(ch) = self.peek() {
                if ch.is_ascii_digit() || ch == '.' {
                    num.push(ch);
                    self.bump();
                } else {
                    break;
                }
            }
            return Some(M::Text(num, false));
        }
        if c.is_ascii_alphabetic() {
            self.bump();
            return Some(M::Text(c.to_string(), true));
        }
        self.bump();
        Some(M::Text(c.to_string(), false))
    }

    fn command(&mut self, name: &str) -> M {
        match name {
            "frac" | "dfrac" | "tfrac" => {
                let a = self.parse_atom().unwrap_or(M::Space(0.0));
                let b = self.parse_atom().unwrap_or(M::Space(0.0));
                M::Frac(Box::new(a), Box::new(b))
            }
            "sqrt" => {
                let a = self.parse_atom().unwrap_or(M::Space(0.0));
                M::Sqrt(Box::new(a))
            }
            "text" | "mathrm" | "textrm" | "mbox" | "operatorname" => {
                let s = self.group_text();
                M::Text(s, false)
            }
            "vec" | "overrightarrow" => {
                let a = self.parse_atom().unwrap_or(M::Space(0.0));
                M::Over(Box::new(a))
            }
            "left" | "right" => {
                let mut s = String::new();
                if let Some(c) = self.bump() {
                    s.push(c);
                }
                M::Text(s, false)
            }
            "quad" => M::Space(0.6),
            "qquad" => M::Space(1.2),
            "sin" | "cos" | "tan" | "cot" | "sec" | "csc" | "log" | "ln" | "exp" | "max" | "min"
            | "lim" => M::Text(name.to_string(), false),
            "pi" => M::Text("π".into(), false),
            "circ" => M::Text("°".into(), false),
            "ge" | "geq" => M::Text("≥".into(), false),
            "le" | "leq" => M::Text("≤".into(), false),
            "ne" | "neq" => M::Text("≠".into(), false),
            "approx" => M::Text("≈".into(), false),
            "cdot" => M::Text("·".into(), false),
            "times" => M::Text("×".into(), false),
            "pm" => M::Text("±".into(), false),
            "infty" => M::Text("∞".into(), false),
            "to" | "rightarrow" => M::Text("→".into(), false),
            "angle" => M::Text("∠".into(), false),
            "degree" => M::Text("°".into(), false),
            "alpha" => M::Text("α".into(), false),
            "beta" => M::Text("β".into(), false),
            "gamma" => M::Text("γ".into(), false),
            "delta" => M::Text("δ".into(), false),
            "Delta" => M::Text("Δ".into(), false),
            "theta" => M::Text("θ".into(), false),
            "lambda" => M::Text("λ".into(), false),
            "mu" => M::Text("μ".into(), false),
            "sigma" => M::Text("σ".into(), false),
            "omega" => M::Text("ω".into(), false),
            "sum" => M::Text("∑".into(), false),
            "int" => M::Text("∫".into(), false),
            _ => {
                let mut s = String::from("\\");
                s.push_str(name);
                M::Text(s, false)
            }
        }
    }

    fn group_text(&mut self) -> String {
        if self.peek() == Some('{') {
            self.bump();
            let mut s = String::new();
            let mut depth = 1;
            while let Some(c) = self.bump() {
                match c {
                    '{' => {
                        depth += 1;
                        s.push(c);
                    }
                    '}' => {
                        depth -= 1;
                        if depth == 0 {
                            break;
                        }
                        s.push(c);
                    }
                    _ => s.push(c),
                }
            }
            s
        } else if let Some(c) = self.bump() {
            c.to_string()
        } else {
            String::new()
        }
    }
}

struct Met {
    w: f32,
    asc: f32,
    desc: f32,
}

fn text_galley(ctx: &egui::Context, s: &str, size: f32, italic: bool, color: Color32) -> std::sync::Arc<egui::Galley> {
    let mut job = LayoutJob::default();
    job.append(
        s,
        0.0,
        TextFormat {
            font_id: FontId::proportional(size),
            color,
            italics: italic,
            ..Default::default()
        },
    );
    ctx.fonts(|f| f.layout_job(job))
}

fn math_measure(ctx: &egui::Context, m: &M, size: f32) -> Met {
    match m {
        M::Row(items) => {
            let mut w = 0.0;
            let mut asc: f32 = 0.0;
            let mut desc: f32 = 0.0;
            for it in items {
                let met = math_measure(ctx, it, size);
                w += met.w;
                asc = asc.max(met.asc);
                desc = desc.max(met.desc);
            }
            Met { w, asc, desc }
        }
        M::Text(s, italic) => {
            let g = text_galley(ctx, s, size, *italic, Color32::WHITE);
            let h = g.size().y;
            Met {
                w: g.size().x.max(size * 0.25),
                asc: h * 0.78,
                desc: h * 0.22,
            }
        }
        M::Space(k) => Met {
            w: size * k,
            asc: 0.0,
            desc: 0.0,
        },
        M::Frac(a, b) => {
            let ma = math_measure(ctx, a, size * 0.92);
            let mb = math_measure(ctx, b, size * 0.92);
            let axis = size * 0.30;
            Met {
                w: ma.w.max(mb.w) + size * 0.36,
                asc: ma.asc + axis + size * 0.18,
                desc: mb.asc + mb.desc + size * 0.18 - axis,
            }
        }
        M::Sqrt(a) => {
            let ma = math_measure(ctx, a, size);
            Met {
                w: ma.w + size * 0.75,
                asc: ma.asc.max(size * 0.75) + size * 0.12,
                desc: ma.desc + size * 0.12,
            }
        }
        M::Script { base, sup, sub } => {
            let mb = math_measure(ctx, base, size);
            let mut w = mb.w;
            let mut asc = mb.asc;
            let mut desc = mb.desc;
            if let Some(s) = sup {
                let ms = math_measure(ctx, s, size * 0.7);
                w += ms.w + size * 0.05;
                asc = asc.max(mb.asc * 0.72 + ms.asc + ms.desc + size * 0.12);
            }
            if let Some(s) = sub {
                let ms = math_measure(ctx, s, size * 0.7);
                w += ms.w + size * 0.05;
                desc = desc.max(mb.desc + ms.asc + ms.desc + size * 0.10);
            }
            Met { w, asc, desc }
        }
        M::Over(a) => {
            let ma = math_measure(ctx, a, size);
            Met {
                w: ma.w,
                asc: ma.asc + size * 0.22,
                desc: ma.desc,
            }
        }
    }
}

fn math_paint(
    painter: egui::Painter,
    ctx: &egui::Context,
    m: &M,
    x: f32,
    baseline: f32,
    size: f32,
    color: Color32,
) -> f32 {
    match m {
        M::Row(items) => {
            let mut cx = x;
            for it in items {
                cx += math_paint(painter.clone(), ctx, it, cx, baseline, size, color);
            }
            cx - x
        }
        M::Text(s, italic) => {
            let g = text_galley(ctx, s, size, *italic, color);
            let w = g.size().x.max(size * 0.25);
            let h = g.size().y;
            painter.galley(Pos2::new(x, baseline - h * 0.78), g, color);
            w
        }
        M::Space(k) => size * k,
        M::Frac(a, b) => {
            let ma = math_measure(ctx, a, size * 0.92);
            let mb = math_measure(ctx, b, size * 0.92);
            let w = ma.w.max(mb.w) + size * 0.36;
            let axis = size * 0.30;
            let bar_y = baseline - axis;
            let num_y = bar_y - size * 0.18;
            let den_y = bar_y + size * 0.18 + mb.asc;
            math_paint(
                painter.clone(),
                ctx,
                a,
                x + (w - ma.w) / 2.0,
                num_y,
                size * 0.92,
                color,
            );
            math_paint(
                painter.clone(),
                ctx,
                b,
                x + (w - mb.w) / 2.0,
                den_y,
                size * 0.92,
                color,
            );
            painter.line_segment(
                [Pos2::new(x + 1.0, bar_y), Pos2::new(x + w - 1.0, bar_y)],
                Stroke::new(1.2, color),
            );
            w
        }
        M::Sqrt(a) => {
            let ma = math_measure(ctx, a, size);
            let h = ma.asc + ma.desc;
            let rad = text_galley(ctx, "√", size * 1.15, false, color);
            let rad_w = rad.size().x.max(size * 0.5);
            let top = baseline - ma.asc - size * 0.08;
            painter.galley(Pos2::new(x, top), rad, color);
            math_paint(painter.clone(), ctx, a, x + rad_w, baseline, size, color);
            painter.line_segment(
                [Pos2::new(x + rad_w, top), Pos2::new(x + rad_w + ma.w, top)],
                Stroke::new(1.0, color),
            );
            rad_w + ma.w + size * 0.05
        }
        M::Script { base, sup, sub } => {
            let wb = math_paint(painter.clone(), ctx, base, x, baseline, size, color);
            let mut cx = x + wb + size * 0.05;
            if let Some(s) = sup {
                let ms = math_measure(ctx, s, size * 0.7);
                math_paint(
                    painter.clone(),
                    ctx,
                    s,
                    cx,
                    baseline - size * 0.42,
                    size * 0.7,
                    color,
                );
                cx += ms.w + size * 0.05;
            }
            if let Some(s) = sub {
                math_paint(painter.clone(), ctx, s, cx, baseline + size * 0.20, size * 0.7, color);
            }
            cx - x
        }
        M::Over(a) => {
            let ma = math_measure(ctx, a, size);
            let w = math_paint(painter.clone(), ctx, a, x, baseline, size, color);
            let y = baseline - ma.asc - size * 0.10;
            painter.line_segment(
                [Pos2::new(x + 1.0, y), Pos2::new(x + w - 1.0, y)],
                Stroke::new(1.0, color),
            );
            w
        }
    }
}
