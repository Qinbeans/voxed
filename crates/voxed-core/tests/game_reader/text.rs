//! Values written the way the Python version writes them, so the two games' logs
//! and error messages can be read, and tested, by the same eyes.
use std::fmt::Display;

use serde_json::Value;

/// A string in quotes: single ones, unless that would need escaping.
pub fn quoted(text: &str) -> String {
    let quote = if text.contains('\'') && !text.contains('"') {
        '"'
    } else {
        '\''
    };
    let mut out = String::from(quote);
    for c in text.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if c == quote => out.extend(['\\', c]),
            c => out.push(c),
        }
    }
    out.push(quote);
    out
}

/// Strings as a list: `['a', 'b']`.
pub fn list<S: AsRef<str>>(items: impl IntoIterator<Item = S>) -> String {
    bracketed(items.into_iter().map(|item| quoted(item.as_ref())))
}

/// Anything that prints as itself, as a list.
pub fn bracketed(items: impl IntoIterator<Item = impl Display>) -> String {
    let items: Vec<String> = items.into_iter().map(|item| item.to_string()).collect();
    format!("[{}]", items.join(", "))
}

/// A JSON value, as an error message shows it.
pub fn value(value: &Value) -> String {
    match value {
        Value::Null => "None".to_owned(),
        Value::Bool(true) => "True".to_owned(),
        Value::Bool(false) => "False".to_owned(),
        Value::Number(number) => number.to_string(),
        Value::String(text) => quoted(text),
        Value::Array(items) => bracketed(items.iter().map(self::value)),
        Value::Object(map) => {
            let pairs = map
                .iter()
                .map(|(k, v)| format!("{}: {}", quoted(k), self::value(v)));
            format!("{{{}}}", pairs.collect::<Vec<_>>().join(", "))
        }
    }
}
