//! Number and expression evaluation.
//!
//! Supports the four number notations defined in the docs:
//!   * Inline format `3`, `1/2`, `sqrt(2)`, `sin(2)`
//!   * LaTeX format `\frac{1}{2}`, `\sqrt{2}`, `\sin2`
//!   * Wolfram Language code `Sqrt[2]`, `Log[2]`, `Integrate[x,{x,1,2}]`
//!   * The Greek letter `π`
//!
//! Also implements the `{approx|...}` value extraction.

use std::collections::HashMap;

#[derive(Clone, Debug)]
pub enum Expr {
    Num(f64),
    Var(String),
    Neg(Box<Expr>),
    Bin(char, Box<Expr>, Box<Expr>),
    Call(String, Vec<Expr>),
}

const FUNCS: &[&str] = &[
    "sin", "cos", "tan", "cot", "sec", "csc", "asin", "acos", "atan", "arcsin", "arccos",
    "arctan", "sinh", "cosh", "tanh", "ln", "log", "lg", "exp", "sqrt", "abs", "floor", "ceil",
    "round", "sign", "signum", "min", "max", "atan2", "pow", "integrate",
];

fn is_func(name: &str) -> bool {
    FUNCS.contains(&name)
}

// ------------------------------------------------------------------ LaTeX
fn take_group(chars: &[char], i: &mut usize) -> String {
    // Skip whitespace, read one { } group; read one character if it is not a group
    while *i < chars.len() && chars[*i].is_whitespace() {
        *i += 1;
    }
    if *i >= chars.len() {
        return String::new();
    }
    if chars[*i] == '{' {
        let mut depth = 0usize;
        let start = *i + 1;
        let mut j = *i;
        while j < chars.len() {
            match chars[j] {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        let inner: String = chars[start..j].iter().collect();
                        *i = j + 1;
                        return latex_to_plain(&inner);
                    }
                }
                _ => {}
            }
            j += 1;
        }
        *i = chars.len();
        return String::new();
    }
    let c = chars[*i];
    *i += 1;
    c.to_string()
}

fn take_single(chars: &[char], i: &mut usize) -> String {
    while *i < chars.len() && chars[*i].is_whitespace() {
        *i += 1;
    }
    if *i >= chars.len() {
        return String::new();
    }
    if chars[*i] == '{' {
        return take_group(chars, i);
    }
    let c = chars[*i];
    *i += 1;
    c.to_string()
}

fn latex_to_plain(s: &str) -> String {
    let chars: Vec<char> = s.chars().collect();
    let mut out = String::new();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c == '\\' {
            i += 1;
            if i >= chars.len() {
                break;
            }
            // Read the command name
            let mut cmd = String::new();
            if chars[i].is_ascii_alphabetic() {
                while i < chars.len() && chars[i].is_ascii_alphabetic() {
                    cmd.push(chars[i]);
                    i += 1;
                }
            } else {
                cmd.push(chars[i]);
                i += 1;
            }
            match cmd.as_str() {
                "frac" | "dfrac" | "tfrac" => {
                    let a = take_single(&chars, &mut i);
                    let b = take_single(&chars, &mut i);
                    out.push_str(&format!("(({})/({}))", a, b));
                }
                "sqrt" => {
                    // Optional [n]
                    let mut idx = i;
                    while idx < chars.len() && chars[idx].is_whitespace() {
                        idx += 1;
                    }
                    if idx < chars.len() && chars[idx] == '[' {
                        let mut j = idx + 1;
                        let mut depth = 0i32;
                        let mut root = String::new();
                        while j < chars.len() {
                            match chars[j] {
                                '[' => depth += 1,
                                ']' => {
                                    if depth == 0 {
                                        break;
                                    }
                                    depth -= 1;
                                }
                                _ => {}
                            }
                            if depth >= 0 {
                                root.push(chars[j]);
                            }
                            j += 1;
                        }
                        i = j + 1;
                        let body = take_single(&chars, &mut i);
                        out.push_str(&format!("(({})^(1/({})))", body, latex_to_plain(&root)));
                    } else {
                        let body = take_single(&chars, &mut i);
                        out.push_str(&format!("sqrt({})", body));
                    }
                }
                "left" | "right" | "big" | "Big" | "bigg" | "Bigg" => {}
                "cdot" | "times" | "ast" => out.push('*'),
                "div" => out.push('/'),
                "pi" => out.push_str("pi"),
                "e" => out.push('e'),
                "mathrm" | "text" | "operatorname" => {
                    let a = take_single(&chars, &mut i);
                    out.push_str(&a);
                }
                "sin" | "cos" | "tan" | "cot" | "sec" | "csc" | "arcsin" | "arccos" | "arctan"
                | "sinh" | "cosh" | "tanh" | "ln" | "log" | "lg" | "exp" | "abs" => {
                    out.push_str(&cmd);
                }
                "operatorname" => {}
                "quad" | "qquad" | "," | ";" | " " => out.push(' '),
                _ => {
                    // Unknown command, treat it as an ordinary identifier
                    out.push_str(&cmd);
                }
            }
        } else if c == '{' {
            let g = take_group(&chars, &mut i);
            out.push('(');
            out.push_str(&g);
            out.push(')');
        } else if c == '}' {
            i += 1;
        } else {
            out.push(c);
            i += 1;
        }
    }
    out
}

// ------------------------------------------------------------- Wolfram Language
fn split_top(s: &str, sep: char) -> Vec<String> {
    let chars: Vec<char> = s.chars().collect();
    let mut depth = 0i32;
    let mut cur = String::new();
    let mut out = Vec::new();
    for &c in &chars {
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

fn wolfram_replace_integrate(s: &str) -> String {
    // Turn Integrate[f, {x, a, b}] into integrate(f,x,a,b)
    let mut out = String::new();
    let chars: Vec<char> = s.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let rest: String = chars[i..].iter().collect();
        if rest.starts_with("Integrate[") {
            // Find the matching ]
            let mut depth = 0i32;
            let mut j = i + "Integrate".len();
            let start = j + 1;
            let mut end = None;
            while j < chars.len() {
                match chars[j] {
                    '[' => depth += 1,
                    ']' => {
                        depth -= 1;
                        if depth == 0 {
                            end = Some(j);
                            break;
                        }
                    }
                    _ => {}
                }
                j += 1;
            }
            if let Some(end) = end {
                let inner: String = chars[start..end].iter().collect();
                let parts = split_top(&inner, ',');
                if parts.len() == 2 {
                    let body = wolfram_to_plain(parts[0].trim());
                    let range = parts[1].trim();
                    let range = range.trim_start_matches('{').trim_end_matches('}');
                    let rp = split_top(range, ',');
                    if rp.len() == 3 {
                        out.push_str(&format!(
                            "integrate(({}),({}),({}),({}))",
                            body,
                            wolfram_to_plain(rp[0].trim()),
                            wolfram_to_plain(rp[1].trim()),
                            wolfram_to_plain(rp[2].trim())
                        ));
                        i = end + 1;
                        continue;
                    }
                }
            }
        }
        out.push(chars[i]);
        i += 1;
    }
    out
}

fn wolfram_to_plain(s: &str) -> String {
    let s = wolfram_replace_integrate(s);
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '[' => out.push('('),
            ']' => out.push(')'),
            '{' => out.push('('),
            '}' => out.push(')'),
            _ => out.push(c),
        }
    }
    // Case mapping: Sqrt -> sqrt, Sin -> sin, Pi -> pi, E -> e, Log -> log ...
    let mut res = String::new();
    let chars: Vec<char> = out.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_alphabetic() {
            let mut j = i;
            let mut word = String::new();
            while j < chars.len() && (chars[j].is_ascii_alphabetic()) {
                word.push(chars[j]);
                j += 1;
            }
            let low = word.to_ascii_lowercase();
            // Map only known names so user identifiers are unaffected
            if low == "pi" {
                res.push_str("pi");
            } else if word == "E" {
                res.push('e');
            } else if is_func(&low) {
                res.push_str(&low);
            } else if word == "Abs" {
                res.push_str("abs");
            } else if word == "Integrate" {
                res.push_str("integrate");
            } else {
                res.push_str(&word);
            }
            i = j;
        } else {
            res.push(chars[i]);
            i += 1;
        }
    }
    res
}

/// Detects which number notation a string uses and normalizes it
pub fn normalize(input: &str) -> String {
    let s = input.trim();
    // Strip enclosing parentheses if any (used by coordinate parsing)
    let has_latex = s.contains('\\');
    let has_wolfram = s.contains('[');
    let mut t = if has_latex {
        latex_to_plain(s)
    } else if has_wolfram {
        wolfram_to_plain(s)
    } else {
        s.to_string()
    };
    t = t.replace('π', "pi");
    t = t.replace('×', "*").replace('÷', "/");
    t
}

// ------------------------------------------------------------------- Lexing
#[derive(Clone, Debug, PartialEq)]
enum Tok {
    Num(f64),
    Ident(String),
    Op(char),
    LParen,
    RParen,
    Comma,
    Pipe,
}

fn tokenize(s: &str) -> Result<Vec<Tok>, String> {
    let chars: Vec<char> = s.chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            let mut seen_dot = false;
            while i < chars.len() {
                let d = chars[i];
                if d.is_ascii_digit() {
                    i += 1;
                } else if d == '.' && !seen_dot {
                    seen_dot = true;
                    i += 1;
                } else {
                    break;
                }
            }
            // Scientific notation
            if i < chars.len() && (chars[i] == 'e' || chars[i] == 'E') {
                let mut j = i + 1;
                if j < chars.len() && (chars[j] == '+' || chars[j] == '-') {
                    j += 1;
                }
                if j < chars.len() && chars[j].is_ascii_digit() {
                    i = j;
                    while i < chars.len() && chars[i].is_ascii_digit() {
                        i += 1;
                    }
                }
            }
            let txt: String = chars[start..i].iter().collect();
            let v: f64 = txt.parse().map_err(|_| format!("无法理解该数字: {}", txt))?;
            out.push(Tok::Num(v));
            continue;
        }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') {
                i += 1;
            }
            let mut word: String = chars[start..i].iter().collect();
            // Handle `sin2`, where a function name is immediately followed by a number
            if let Some(pos) = func_prefix(&word) {
                if pos > 0 && pos < word.len() && word.as_bytes()[pos].is_ascii_digit() {
                    let tail = word.split_off(pos);
                    out.push(Tok::Ident(word));
                    // Hand the tail back to the loop
                    for (k, ch) in tail.chars().enumerate() {
                        if k == 0 {
                            // Re-parse the number
                            let mut num = String::new();
                            num.push(ch);
                            i = start + pos + 1;
                            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                                num.push(chars[i]);
                                i += 1;
                            }
                            let v: f64 = num.parse().unwrap_or(0.0);
                            out.push(Tok::Num(v));
                            break;
                        }
                    }
                    continue;
                }
            }
            out.push(Tok::Ident(word));
            continue;
        }
        match c {
            '+' | '-' | '*' | '/' | '^' => {
                out.push(Tok::Op(c));
                i += 1;
            }
            '(' | '[' => {
                out.push(Tok::LParen);
                i += 1;
            }
            ')' | ']' => {
                out.push(Tok::RParen);
                i += 1;
            }
            ',' => {
                out.push(Tok::Comma);
                i += 1;
            }
            '|' => {
                out.push(Tok::Pipe);
                i += 1;
            }
            _ => return Err(format!("无法理解的字符: {}", c)),
        }
    }
    Ok(out)
}

fn func_prefix(word: &str) -> Option<usize> {
    for f in FUNCS {
        if word.starts_with(f) {
            return Some(f.len());
        }
    }
    None
}

// ------------------------------------------------------------------- Grammar
struct Parser {
    toks: Vec<Tok>,
    pos: usize,
}

impl Parser {
    fn peek(&self) -> Option<&Tok> {
        self.toks.get(self.pos)
    }
    fn next(&mut self) -> Option<Tok> {
        let t = self.toks.get(self.pos).cloned();
        if t.is_some() {
            self.pos += 1;
        }
        t
    }
    fn starts_atom(t: &Tok) -> bool {
        matches!(t, Tok::Num(_) | Tok::Ident(_) | Tok::LParen | Tok::Pipe)
    }

    fn parse_expr(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_term()?;
        loop {
            match self.peek() {
                Some(Tok::Op('+')) => {
                    self.pos += 1;
                    let rhs = self.parse_term()?;
                    lhs = Expr::Bin('+', Box::new(lhs), Box::new(rhs));
                }
                Some(Tok::Op('-')) => {
                    self.pos += 1;
                    let rhs = self.parse_term()?;
                    lhs = Expr::Bin('-', Box::new(lhs), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_term(&mut self) -> Result<Expr, String> {
        let mut lhs = self.parse_unary()?;
        loop {
            match self.peek() {
                Some(Tok::Op('*')) => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    lhs = Expr::Bin('*', Box::new(lhs), Box::new(rhs));
                }
                Some(Tok::Op('/')) => {
                    self.pos += 1;
                    let rhs = self.parse_unary()?;
                    lhs = Expr::Bin('/', Box::new(lhs), Box::new(rhs));
                }
                Some(t) if Self::starts_atom(t) => {
                    // Implicit multiplication
                    let rhs = self.parse_unary()?;
                    lhs = Expr::Bin('*', Box::new(lhs), Box::new(rhs));
                }
                _ => break,
            }
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<Expr, String> {
        match self.peek() {
            Some(Tok::Op('-')) => {
                self.pos += 1;
                Ok(Expr::Neg(Box::new(self.parse_unary()?)))
            }
            Some(Tok::Op('+')) => {
                self.pos += 1;
                self.parse_unary()
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<Expr, String> {
        let base = self.parse_atom()?;
        if matches!(self.peek(), Some(Tok::Op('^'))) {
            self.pos += 1;
            let exp = self.parse_unary()?;
            Ok(Expr::Bin('^', Box::new(base), Box::new(exp)))
        } else {
            Ok(base)
        }
    }

    fn parse_args(&mut self) -> Result<Vec<Expr>, String> {
        // The '(' has already been consumed
        let mut args = Vec::new();
        if matches!(self.peek(), Some(Tok::RParen)) {
            self.pos += 1;
            return Ok(args);
        }
        loop {
            args.push(self.parse_expr()?);
            match self.next() {
                Some(Tok::Comma) => continue,
                Some(Tok::RParen) => break,
                _ => return Err("括号不匹配".to_string()),
            }
        }
        Ok(args)
    }

    fn parse_atom(&mut self) -> Result<Expr, String> {
        match self.next() {
            Some(Tok::Num(v)) => Ok(Expr::Num(v)),
            Some(Tok::Ident(name)) => {
                if is_func(&name) {
                    if matches!(self.peek(), Some(Tok::LParen)) {
                        self.pos += 1;
                        let args = self.parse_args()?;
                        return Ok(Expr::Call(name, args));
                    }
                    // Compact form: sin2, sqrt2, ln x
                    let mut arg = self.parse_atom()?;
                    if matches!(self.peek(), Some(Tok::Op('^'))) {
                        self.pos += 1;
                        let e = self.parse_unary()?;
                        arg = Expr::Bin('^', Box::new(arg), Box::new(e));
                    }
                    return Ok(Expr::Call(name, vec![arg]));
                }
                Ok(Expr::Var(name))
            }
            Some(Tok::LParen) => {
                let e = self.parse_expr()?;
                match self.next() {
                    Some(Tok::RParen) => Ok(e),
                    _ => Err("括号不匹配".to_string()),
                }
            }
            Some(Tok::Pipe) => {
                let e = self.parse_expr()?;
                match self.next() {
                    Some(Tok::Pipe) => Ok(Expr::Call("abs".to_string(), vec![e])),
                    _ => Err("绝对值符号不匹配".to_string()),
                }
            }
            _ => Err("表达式不完整".to_string()),
        }
    }
}

pub fn parse(input: &str) -> Result<Expr, String> {
    let norm = normalize(input);
    if norm.trim().is_empty() {
        return Err("空表达式".to_string());
    }
    let toks = tokenize(&norm)?;
    let mut p = Parser { toks, pos: 0 };
    let e = p.parse_expr()?;
    if p.pos != p.toks.len() {
        return Err(format!("无法理解该函数: {}", input));
    }
    Ok(e)
}

// --------------------------------------------------------------------- Evaluation
pub type Lookup<'a> = dyn Fn(&str) -> Option<f64> + 'a;

pub fn eval(e: &Expr, lookup: &Lookup) -> Option<f64> {
    match e {
        Expr::Num(v) => Some(*v),
        Expr::Var(name) => {
            if name == "pi" {
                Some(std::f64::consts::PI)
            } else if name == "e" {
                Some(std::f64::consts::E)
            } else if name == "tau" {
                Some(std::f64::consts::TAU)
            } else {
                lookup(name)
            }
        }
        Expr::Neg(x) => eval(x, lookup).map(|v| -v),
        Expr::Bin(op, a, b) => {
            let a = eval(a, lookup)?;
            let b = eval(b, lookup)?;
            match op {
                '+' => Some(a + b),
                '-' => Some(a - b),
                '*' => Some(a * b),
                '/' => {
                    if b == 0.0 {
                        None
                    } else {
                        Some(a / b)
                    }
                }
                '^' => Some(a.powf(b)),
                _ => None,
            }
        }
        Expr::Call(name, args) => {
            let mut vals = Vec::with_capacity(args.len());
            match name.as_str() {
                "integrate" => {
                    if args.len() != 4 {
                        return None;
                    }
                    let var = match &args[1] {
                        Expr::Var(v) => v.clone(),
                        _ => return None,
                    };
                    let a = eval(&args[2], lookup)?;
                    let b = eval(&args[3], lookup)?;
                    return Some(simpson(&args[0], &var, a, b, lookup));
                }
                _ => {}
            }
            for a in args {
                vals.push(eval(a, lookup)?);
            }
            let one = |i: usize| -> Option<f64> { vals.get(i).copied() };
            match name.as_str() {
                "sin" => one(0).map(f64::sin),
                "cos" => one(0).map(f64::cos),
                "tan" => one(0).map(f64::tan),
                "cot" => one(0).map(|v| 1.0 / v.tan()),
                "sec" => one(0).map(|v| 1.0 / v.cos()),
                "csc" => one(0).map(|v| 1.0 / v.sin()),
                "asin" | "arcsin" => one(0).map(f64::asin),
                "acos" | "arccos" => one(0).map(f64::acos),
                "atan" | "arctan" => one(0).map(f64::atan),
                "sinh" => one(0).map(f64::sinh),
                "cosh" => one(0).map(f64::cosh),
                "tanh" => one(0).map(f64::tanh),
                "ln" | "log" => one(0).map(|v| if v > 0.0 { v.ln() } else { f64::NAN }),
                "lg" => one(0).map(|v| if v > 0.0 { v.log10() } else { f64::NAN }),
                "exp" => one(0).map(f64::exp),
                "sqrt" => one(0).map(|v| if v >= 0.0 { v.sqrt() } else { f64::NAN }),
                "abs" => one(0).map(f64::abs),
                "floor" => one(0).map(f64::floor),
                "ceil" => one(0).map(f64::ceil),
                "round" => one(0).map(f64::round),
                "sign" | "signum" => one(0).map(f64::signum),
                "min" => {
                    let mut v = one(0)?;
                    for x in &vals[1..] {
                        v = v.min(*x);
                    }
                    Some(v)
                }
                "max" => {
                    let mut v = one(0)?;
                    for x in &vals[1..] {
                        v = v.max(*x);
                    }
                    Some(v)
                }
                "atan2" => Some(one(0)?.atan2(one(1)?)),
                "pow" => Some(one(0)?.powf(one(1)?)),
                _ => None,
            }
        }
    }
}

fn simpson(f: &Expr, var: &str, a: f64, b: f64, lookup: &Lookup) -> f64 {
    if !(a.is_finite() && b.is_finite()) {
        return f64::NAN;
    }
    let n = 200usize;
    let n = if n % 2 == 0 { n } else { n + 1 };
    let h = (b - a) / n as f64;
    if h == 0.0 {
        return 0.0;
    }
    let inner = |name: &str| -> Option<f64> {
        if name == var {
            None
        } else {
            lookup(name)
        }
    };
    let mut sum = 0.0;
    for i in 0..=n {
        let x = a + h * i as f64;
        let fx = eval(
            f,
            &|name: &str| {
                if name == var {
                    Some(x)
                } else {
                    inner(name)
                }
            },
        )
        .unwrap_or(f64::NAN);
        if fx.is_nan() || !fx.is_finite() {
            return f64::NAN;
        }
        let w = if i == 0 || i == n {
            1.0
        } else if i % 2 == 1 {
            4.0
        } else {
            2.0
        };
        sum += w * fx;
    }
    sum * h / 3.0
}

/// Evaluates using a set of variables
pub fn eval_with(e: &Expr, vars: &HashMap<String, f64>) -> Option<f64> {
    eval(e, &|name: &str| vars.get(name).copied())
}

/// Evaluates an expression containing only constants
pub fn eval_const(e: &Expr) -> Option<f64> {
    eval(e, &|_| None)
}

// ----------------------------------------------------------------- Approximation
fn round_sig(x: f64, digits: usize, rule: u8) -> f64 {
    if x == 0.0 || !x.is_finite() {
        return x;
    }
    let d = digits.max(1) as i32;
    let exp = x.abs().log10().floor() as i32;
    let scale = 10f64.powi(d - 1 - exp);
    let q = x * scale;
    let r = match rule {
        1 => q.ceil(),
        2 => {
            if q >= 0.0 {
                (q + 0.5).floor()
            } else {
                (q - 0.5).ceil()
            }
        }
        3 => {
            // Round half to even
            let floor = q.floor();
            let frac = q - floor;
            if (frac - 0.5).abs() < 1e-12 {
                if (floor as i64) % 2 == 0 {
                    floor
                } else {
                    floor + 1.0
                }
            } else if frac > 0.5 {
                floor + 1.0
            } else {
                floor
            }
        }
        _ => q.floor(),
    };
    r / scale
}

fn fmt_general(x: f64) -> String {
    if !x.is_finite() {
        return "0".to_string();
    }
    let s = format!("{}", x);
    if s.contains('e') || s.contains('E') {
        s
    } else {
        s
    }
}

fn fmt_sig(x: f64, digits: usize) -> String {
    if x == 0.0 {
        return "0".to_string();
    }
    if !x.is_finite() {
        return "0".to_string();
    }
    let d = digits.max(1);
    let exp = x.abs().log10().floor() as i32;
    let decimals = (d as i32 - 1 - exp).max(0) as usize;
    let s = format!("{:.*}", decimals, x);
    let mut s = s;
    while s.contains('.') && s.ends_with('0') {
        s.pop();
    }
    if s.ends_with('.') {
        s.pop();
    }
    if s.is_empty() || s == "-" {
        s = "0".to_string();
    }
    s
}

/// Handles `{approx|<code>|[digits]|[rounding rule]|[output type]}`
pub fn approx(spec: &str) -> Result<String, String> {
    let inner = spec
        .trim()
        .trim_start_matches('{')
        .trim_end_matches('}');
    let parts: Vec<&str> = inner.split('|').collect();
    if parts.len() < 2 || parts[0] != "approx" {
        return Err("无法理解该函数".to_string());
    }
    let code = parts[1];
    let digits: usize = if parts.len() > 2 && !parts[2].trim().is_empty() {
        parts[2].trim().parse().map_err(|_| "精确位数非法".to_string())?
    } else {
        3
    };
    let rule: u8 = if parts.len() > 3 && !parts[3].trim().is_empty() {
        parts[3].trim().parse().map_err(|_| "取舍规则非法".to_string())?
    } else {
        0
    };
    let ty = if parts.len() > 4 { parts[4].trim() } else { "f64" };
    let e = parse(code)?;
    let v = eval_const(&e).ok_or_else(|| "无法计算近似值".to_string())?;
    let v = round_sig(v, digits, rule);
    let v = if ty == "f32" {
        v as f32 as f64
    } else {
        v
    };
    let out = if ty == "f32" {
        fmt_sig(v as f32 as f64, digits)
    } else {
        fmt_sig(v, digits)
    };
    Ok(out)
}

/// Whether the whole string is `{approx|...}`
pub fn is_approx(s: &str) -> bool {
    let t = s.trim();
    t.starts_with("{approx|") && t.ends_with('}')
}

/// Evaluates a numeric string (handling approx automatically)
pub fn eval_str(s: &str, lookup: &Lookup) -> Option<f64> {
    if is_approx(s) {
        let v = approx(s).ok()?;
        v.parse().ok()
    } else {
        let e = parse(s).ok()?;
        eval(&e, lookup)
    }
}

fn gcd_i64(mut a: i64, mut b: i64) -> i64 {
    a = a.abs();
    b = b.abs();
    while b != 0 {
        let t = a % b;
        a = b;
        b = t;
    }
    if a == 0 {
        1
    } else {
        a
    }
}

fn frac_latex(p: i64, q: i64) -> String {
    let g = gcd_i64(p, q);
    let (p, q) = (p / g, q / g);
    if q == 1 {
        format!("{}", p)
    } else {
        format!("\\frac{{{}}}{{{}}}", p, q)
    }
}

/// Best rational approximation with a small denominator, used for exact output
fn rationalize(v: f64) -> Option<(i64, i64)> {
    if !v.is_finite() || v < 1e-6 {
        return None;
    }
    let tol = 1e-11 * v.max(1.0);
    let max_den = 10_000i64;
    let mut x = v;
    let (mut h0, mut h1) = (0i64, 1i64);
    let (mut k0, mut k1) = (1i64, 0i64);
    for _ in 0..80 {
        let a = x.floor();
        if !a.is_finite() || a.abs() > 1e15 {
            return None;
        }
        let ai = a as i64;
        let h2 = ai.checked_mul(h1)?.checked_add(h0)?;
        let k2 = ai.checked_mul(k1)?.checked_add(k0)?;
        if k2 > max_den {
            return None;
        }
        h0 = h1;
        h1 = h2;
        k0 = k1;
        k1 = k2;
        if k1 == 0 {
            return None;
        }
        let approx = h1 as f64 / k1 as f64;
        if (approx - v).abs() <= tol {
            return Some((h1, k1));
        }
        let frac = x - a;
        if frac.abs() < 1e-13 {
            return None;
        }
        x = 1.0 / frac;
        if !x.is_finite() || x.abs() > 1e15 {
            return None;
        }
    }
    None
}

/// Formats `sqrt(p/q)` as a LaTeX radical
fn sqrt_rational_latex(p: i64, q: i64) -> Option<String> {
    let n = p.checked_mul(q)?;
    if n <= 0 {
        return None;
    }
    let (mut k, mut s) = (1i64, n);
    let mut d = 2i64;
    while d * d <= s {
        while s % (d * d) == 0 {
            k *= d;
            s /= d * d;
        }
        d += 1;
    }
    if s == 1 {
        return Some(frac_latex(k, q));
    }
    let g = gcd_i64(k, q);
    let k = k / g;
    let q = q / g;
    let num = if k == 1 {
        format!("\\sqrt{{{}}}", s)
    } else {
        format!("{}\\sqrt{{{}}}", k, s)
    };
    if q == 1 {
        Some(num)
    } else {
        Some(format!("\\frac{{{}}}{{{}}}", num, q))
    }
}

fn pi_latex(p: i64, q: i64) -> String {
    let g = gcd_i64(p, q);
    let (p, q) = (p / g, q / g);
    if p == 1 {
        if q == 1 {
            "\\pi".to_string()
        } else {
            format!("\\frac{{\\pi}}{{{}}}", q)
        }
    } else if q == 1 {
        format!("{}\\pi", p)
    } else {
        format!("\\frac{{{}\\pi}}{{{}}}", p, q)
    }
}

fn is_square_free(n: i64) -> bool {
    if n < 2 {
        return false;
    }
    let mut d = 2i64;
    while d * d <= n {
        if n % (d * d) == 0 {
            return false;
        }
        d += 1;
    }
    true
}

/// `n + b*sqrt(c)`
fn surd_inner_latex(n: i64, b: i64, c: i64) -> String {
    let term = |b: i64| -> String {
        let ab = b.abs();
        if ab == 1 {
            format!("\\sqrt{{{}}}", c)
        } else {
            format!("{}\\sqrt{{{}}}", ab, c)
        }
    };
    if b == 0 {
        return format!("{}", n);
    }
    if n == 0 {
        return format!("{}{}", if b < 0 { "-" } else { "" }, term(b));
    }
    if b > 0 {
        format!("{}+{}", n, term(b))
    } else {
        format!("{}-{}", n, term(b))
    }
}

/// Tries to write `v` as `sqrt((a + b*sqrt(c))/d)`, e.g.
/// `area point 0,0,0 1,1,0 2,5,0 \sqrt2,0,5` = `\frac{\sqrt{784-30\sqrt{2}}}{2}`.
fn surd_sqrt_latex(v: f64) -> Option<String> {
    if !v.is_finite() || v <= 1e-6 {
        return None;
    }
    let w = v * v;
    for d in 1..=12i64 {
        let x = w * d as f64;
        for c in 2..=60i64 {
            if !is_square_free(c) {
                continue;
            }
            let sc = (c as f64).sqrt();
            for b in -24i64..=24 {
                if b == 0 {
                    continue;
                }
                let a = (x - b as f64 * sc).round();
                if a.abs() > 1e9 {
                    continue;
                }
                let q = (a + b as f64 * sc) / d as f64;
                if (q - w).abs() > 1e-9 * w.max(1.0) {
                    continue;
                }
                if q <= 0.0 {
                    continue;
                }
                if (q.sqrt() - v).abs() > 1e-9 * v.max(1.0) {
                    continue;
                }
                // v = sqrt((a + b*sqrt(c))/d) = sqrt(a*d + b*d*sqrt(c)) / d
                let inner = surd_inner_latex(a as i64 * d, b * d, c);
                let s = format!("\\sqrt{{{}}}", inner);
                return Some(if d == 1 {
                    s
                } else {
                    format!("\\frac{{{}}}{{{}}}", s, d)
                });
            }
        }
    }
    None
}

/// Formats a computed value as exact LaTeX where possible: fractions, radicals
/// and multiples of pi. Falls back to a plain decimal.
pub fn format_latex(x: f64) -> String {
    if !x.is_finite() {
        return format_number(x);
    }
    if x == 0.0 {
        return "0".to_string();
    }
    let sign = if x < 0.0 { "-" } else { "" };
    let v = x.abs();
    if v >= 1e-6 {
        if let Some((p, q)) = rationalize(v) {
            return format!("{}{}", sign, frac_latex(p, q));
        }
        if let Some((p, q)) = rationalize(v * v) {
            if let Some(s) = sqrt_rational_latex(p, q) {
                return format!("{}{}", sign, s);
            }
        }
        if let Some((p, q)) = rationalize(v / std::f64::consts::PI) {
            return format!("{}{}", sign, pi_latex(p, q));
        }
        if let Some(s) = surd_sqrt_latex(v) {
            return format!("{}{}", sign, s);
        }
    }
    format!("{}{}", sign, format_number(v))
}

/// Formats an f64 for writing into a file
pub fn format_number(x: f64) -> String {
    if !x.is_finite() {
        return "0".to_string();
    }
    if (x - x.round()).abs() < 1e-10 && x.abs() < 1e15 {
        return format!("{}", x.round() as i64);
    }
    let s = format!("{:.10}", x);
    let mut s = s.trim_end_matches('0').to_string();
    if s.ends_with('.') {
        s.pop();
    }
    if s.is_empty() {
        s = fmt_general(x);
    }
    s
}

/// Extracts a numeric/expression argument that may be wrapped in `{|...}`
pub fn strip_group(s: &str) -> &str {
    let t = s.trim();
    if t.starts_with("{|") && t.ends_with('}') {
        &t[2..t.len() - 1]
    } else {
        t
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn plain() {
        assert_eq!(eval_str("1/2", &|_| None), Some(0.5));
        assert_eq!(eval_str("sqrt(2)", &|_| None).map(|v| v.round()), Some(1.0));
    }

    #[test]
    fn latex() {
        assert_eq!(eval_str("\\frac{1}{2}", &|_| None), Some(0.5));
        assert_eq!(eval_str("\\sqrt{2}", &|_| None).map(|v| (v * v).round()), Some(2.0));
    }

    #[test]
    fn wolfram() {
        assert_eq!(eval_str("Sqrt[2]", &|_| None).map(|v| (v * v).round()), Some(2.0));
    }

    #[test]
    fn approx_works() {
        assert_eq!(approx("{approx|\\sqrt{2}|4|2|f32}").unwrap(), "1.414");
    }
}
