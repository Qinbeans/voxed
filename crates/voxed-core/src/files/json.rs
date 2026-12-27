//! JSON laid out for reading and for git: anything short enough stays on one line, so one
//! changed shape is one changed line.

use serde_json::Value;

const WIDTH: usize = 100;

pub fn to_text(value: &Value) -> String {
    let mut out = String::new();
    write(&mut out, value, 0, 0);
    out.push('\n');
    out
}

/// `used` is how much of the line is taken before the value starts.
fn write(out: &mut String, value: &Value, depth: usize, used: usize) {
    let line = one_line(value);
    let whole_file = depth == 0;
    if !whole_file && used + line.len() < WIDTH {
        out.push_str(&line);
        return;
    }
    let inner = "  ".repeat(depth + 1);
    let outer = "  ".repeat(depth);
    match value {
        Value::Array(items) if !items.is_empty() => {
            out.push_str("[\n");
            for (at, item) in items.iter().enumerate() {
                out.push_str(&inner);
                write(out, item, depth + 1, inner.len());
                out.push_str(if at + 1 < items.len() { ",\n" } else { "\n" });
            }
            out.push_str(&outer);
            out.push(']');
        }
        Value::Object(fields) if !fields.is_empty() => {
            out.push_str("{\n");
            for (at, (key, item)) in fields.iter().enumerate() {
                let key = format!("{inner}{}: ", Value::from(key.as_str()));
                out.push_str(&key);
                write(out, item, depth + 1, key.len());
                out.push_str(if at + 1 < fields.len() { ",\n" } else { "\n" });
            }
            out.push_str(&outer);
            out.push('}');
        }
        _ => out.push_str(&line),
    }
}

fn one_line(value: &Value) -> String {
    match value {
        Value::Array(items) => {
            let items: Vec<String> = items.iter().map(one_line).collect();
            format!("[{}]", items.join(", "))
        }
        Value::Object(fields) if !fields.is_empty() => {
            let fields: Vec<String> = fields
                .iter()
                .map(|(key, item)| format!("{}: {}", Value::from(key.as_str()), one_line(item)))
                .collect();
            format!("{{ {} }}", fields.join(", "))
        }
        _ => value.to_string(),
    }
}
