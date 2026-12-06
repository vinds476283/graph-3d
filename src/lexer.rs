//! Command-line lexer: splits on whitespace, keeping `{| ... }` and `{approx|...}` as single tokens.

/// Finds the `{...}` group starting at a character position, returns the end index (exclusive)
fn matching_brace(chars: &[char], start: usize) -> Option<usize> {
    let mut depth = 0i32;
    let mut i = start;
    while i < chars.len() {
        match chars[i] {
            '{' => depth += 1,
            '}' => {
                depth -= 1;
                if depth == 0 {
                    return Some(i);
                }
            }
            _ => {}
        }
        i += 1;
    }
    None
}

pub fn tokenize(line: &str) -> Vec<String> {
    let chars: Vec<char> = line.chars().collect();
    let mut out = Vec::new();
    let mut i = 0usize;
    while i < chars.len() {
        while i < chars.len() && chars[i].is_whitespace() {
            i += 1;
        }
        if i >= chars.len() {
            break;
        }
        if chars[i] == '{' {
            if let Some(end) = matching_brace(&chars, i) {
                let after = end + 1;
                if after >= chars.len() || chars[after].is_whitespace() {
                    let tok: String = chars[i..=end].iter().collect();
                    out.push(tok);
                    i = after;
                    continue;
                }
            }
        }
        // Ordinary token: read until whitespace
        let start = i;
        while i < chars.len() && !chars[i].is_whitespace() {
            i += 1;
        }
        let tok: String = chars[start..i].iter().collect();
        out.push(tok);
    }
    out
}

/// Splits `{|a b c}` into its inner tokens
pub fn group_inner(tok: &str) -> Option<String> {
    let t = tok.trim();
    if t.starts_with("{|") && t.ends_with('}') {
        Some(t[2..t.len() - 1].to_string())
    } else {
        None
    }
}

/// Whether a token is a `{|...}` group (ordinary tokens such as comma-separated points are not split further)
pub fn is_group(tok: &str) -> bool {
    let t = tok.trim();
    t.starts_with("{|") && t.ends_with('}')
}
