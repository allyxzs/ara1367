use crate::nucleo::{archive, Record};

fn esc(s: &str) -> String {
    s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;")
}

/// Preservation-risk bars per record (fictional demo data), deterministic.
pub fn chart_svg(records: &[Record]) -> String {
    let s = archive(records).expect("demo records are valid");
    let colors = |lvl: &str| match lvl {
        "critical" => "#ef4444",
        "high" => "#f97316",
        "moderate" => "#facc15",
        _ => "#22c55e",
    };
    let h = 120 + s.ranking.len() * 56;
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" viewBox=\"0 0 880 {}\" role=\"img\" aria-label=\"Preservation risk by fictional festival record\">\n",
        h
    ));
    out.push_str(&format!(
        "<rect width=\"880\" height=\"{}\" fill=\"#04150c\"/><text x=\"40\" y=\"46\" font-family=\"monospace\" font-size=\"23\" font-weight=\"700\" fill=\"#ecfdf5\">ARA 1367 — Preservation risk by record (0-100, fictional demo)</text>\n",
        h
    ));
    for (i, a) in s.ranking.iter().enumerate() {
        let y = 78 + i * 56;
        let w = a.risk as f64 / 100.0 * 400.0;
        let label: String = a.record.name.chars().take(34).collect();
        out.push_str(&format!(
            "<text x=\"40\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#bbf7d0\">{}</text>",
            y + 20,
            esc(&label)
        ));
        out.push_str(&format!(
            "<rect x=\"380\" y=\"{}\" width=\"400\" height=\"28\" rx=\"8\" fill=\"#ffffff\" fill-opacity=\"0.10\"/><rect x=\"380\" y=\"{}\" width=\"{:.1}\" height=\"28\" rx=\"8\" fill=\"{}\"/>",
            y, y, w, colors(a.level)
        ));
        out.push_str(&format!(
            "<text x=\"{:.1}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" font-weight=\"700\" fill=\"#ffffff\">{} {}</text>\n",
            388.0 + w.min(330.0),
            y + 20,
            a.risk,
            a.level
        ));
    }
    out.push_str("</svg>\n");
    out
}
