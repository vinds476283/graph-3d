//! Locale files.

use std::collections::HashMap;

pub struct Locale {
    pub lang: String,
    map: HashMap<String, String>,
}

impl Locale {
    pub fn load(lang: &str) -> Locale {
        let path = crate::doc::locale_path(lang);
        let mut map = HashMap::new();
        if let Ok(text) = std::fs::read_to_string(&path) {
            if let Ok(serde_json::Value::Object(m)) = serde_json::from_str(&text) {
                for (k, v) in m {
                    if let serde_json::Value::String(s) = v {
                        map.insert(k, s);
                    }
                }
            }
        }
        Locale {
            lang: lang.to_string(),
            map,
        }
    }

    pub fn t(&self, key: &str) -> String {
        self.map.get(key).cloned().unwrap_or_else(|| key.to_string())
    }

    pub fn tf(&self, key: &str, args: &[&str]) -> String {
        let mut s = self.t(key);
        for a in args {
            if let Some(pos) = s.find("{}") {
                s.replace_range(pos..pos + 2, a);
            }
        }
        s
    }
}
