//! Minimal JSON helpers (no external crates): parse record objects, escape strings.
use crate::nucleo::Record;

pub fn escape(s: &str) -> String {
    let mut out = String::new();
    for c in s.chars() {
        match c {
            '\\' => out.push_str("\\\\"),
            '"' => out.push_str("\\\""),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn value_start<'a>(obj: &'a str, key: &str) -> Option<&'a str> {
    let pat = format!("\"{}\"", key);
    let i = obj.find(&pat)? + pat.len();
    obj[i..].trim_start().strip_prefix(':').map(|r| r.trim_start())
}

fn field_str(obj: &str, key: &str) -> Option<String> {
    let rest = value_start(obj, key)?.strip_prefix('"')?;
    let mut out = String::new();
    let mut chars = rest.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(out),
            '\\' => match chars.next()? {
                'n' => out.push('\n'),
                't' => out.push('\t'),
                'r' => out.push('\r'),
                other => out.push(other),
            },
            c => out.push(c),
        }
    }
    None
}

fn field_num(obj: &str, key: &str) -> Option<i64> {
    let rest = value_start(obj, key)?;
    let mut end = 0;
    for (j, c) in rest.char_indices() {
        if c.is_ascii_digit() || c == '-' {
            end = j + c.len_utf8();
        } else {
            break;
        }
    }
    rest[..end].parse().ok()
}

fn field_bool(obj: &str, key: &str) -> bool {
    value_start(obj, key).map(|r| r.starts_with("true")).unwrap_or(false)
}

/// Parse {"records":[{...}, ...]} (also accepts "festas" or a bare array).
/// Missing optional fields default to empty/0/false so completeness can
/// report them; only "name" is required per record.
pub fn parse_records(input: &str) -> Result<Vec<Record>, String> {
    let bare = input.trim_start().starts_with('[');
    let mut out = Vec::new();
    let mut depth = 0i32;
    let mut start: Option<usize> = None;
    let mut in_str = false;
    let mut escaped = false;
    for (i, c) in input.char_indices() {
        if in_str {
            if escaped {
                escaped = false;
            } else if c == '\\' {
                escaped = true;
            } else if c == '"' {
                in_str = false;
            }
            continue;
        }
        match c {
            '"' => in_str = true,
            '{' => {
                if (bare && depth == 0) || (!bare && depth == 1) {
                    start = Some(i);
                }
                depth += 1;
            }
            '}' => {
                depth -= 1;
                if (bare && depth == 0) || (!bare && depth == 1) {
                    if let Some(s) = start.take() {
                        let obj = &input[s..=i];
                        if let Some(name) = field_str(obj, "name") {
                            out.push(Record {
                                name,
                                place: field_str(obj, "place").unwrap_or_default(),
                                month: field_num(obj, "month").unwrap_or(0),
                                category: field_str(obj, "category").unwrap_or_default(),
                                first_recorded: field_num(obj, "first_recorded").unwrap_or(0),
                                media: field_num(obj, "media").unwrap_or(0),
                                sources: field_num(obj, "sources").unwrap_or(0),
                                description: field_str(obj, "description").unwrap_or_default(),
                                consent: field_bool(obj, "consent"),
                            });
                        }
                    }
                }
            }
            _ => {}
        }
    }
    if out.is_empty() {
        return Err("no records found".into());
    }
    Ok(out)
}
