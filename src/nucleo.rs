//! Core of ARA 1367 Popular Festivals Archive.
//! Organizes festival records/metadata supplied by the user: metadata
//! completeness, preservation risk, missing fields, duplicates (normalized
//! name+place) and per-category means. It verifies nothing about real
//! festivals, authenticity or consent — it only reports what was supplied.

#[derive(Debug, Clone, PartialEq)]
pub struct Record {
    pub name: String,
    pub place: String,
    pub month: i64,           // 1-12, 0 = not recorded
    pub category: String,
    pub first_recorded: i64,  // year, 0 = not recorded
    pub media: i64,           // count of media items archived
    pub sources: i64,         // count of sources cited
    pub description: String,
    pub consent: bool,        // consent flag as supplied by the user
}

#[derive(Debug, Clone, PartialEq)]
pub struct Assessment {
    pub record: Record,
    pub completeness: f64, // 0-100, share of the 9 metadata fields present
    pub risk: i64,         // 0-100 preservation risk (higher = more at risk)
    pub level: &'static str, // low|moderate|high|critical
    pub missing: Vec<&'static str>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Duplicate {
    pub key: String, // normalized "name @ place"
    pub names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq)]
pub struct CategoryMean {
    pub category: String,
    pub count: usize,
    pub mean_completeness: f64,
    pub mean_risk: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Summary {
    pub count: usize,
    pub mean_completeness: f64,
    pub mean_risk: f64,
    pub high_risk: usize, // high or critical
    pub most_at_risk: String,
    pub ranking: Vec<Assessment>, // preservation risk, highest first
    pub duplicates: Vec<Duplicate>,
    pub categories: Vec<CategoryMean>,
}

fn round1(v: f64) -> f64 {
    (v * 10.0).round() / 10.0
}

/// Fields considered missing, in a fixed order. A description counts as
/// present only with at least 20 characters (a stub is not a record).
pub fn missing_fields(r: &Record) -> Vec<&'static str> {
    let mut m = Vec::new();
    if r.name.trim().is_empty() {
        m.push("name");
    }
    if r.place.trim().is_empty() {
        m.push("place");
    }
    if !(1..=12).contains(&r.month) {
        m.push("month");
    }
    if r.category.trim().is_empty() {
        m.push("category");
    }
    if r.first_recorded <= 0 {
        m.push("first_recorded");
    }
    if r.media <= 0 {
        m.push("media");
    }
    if r.sources <= 0 {
        m.push("sources");
    }
    if r.description.trim().chars().count() < 20 {
        m.push("description");
    }
    if !r.consent {
        m.push("consent");
    }
    m
}

/// Percentage of the 9 metadata fields present.
pub fn completeness(r: &Record) -> f64 {
    round1((9 - missing_fields(r).len()) as f64 / 9.0 * 100.0)
}

/// Preservation risk 0-100: 45% weight on incompleteness, up to 30 points
/// for few sources, up to 25 points for little/no archived media.
pub fn preservation_risk(r: &Record) -> i64 {
    let sources_risk = match r.sources {
        i64::MIN..=0 => 30.0,
        1 => 18.0,
        2 => 8.0,
        _ => 0.0,
    };
    let media_risk = match r.media {
        i64::MIN..=0 => 25.0,
        1..=2 => 15.0,
        3..=5 => 7.0,
        _ => 0.0,
    };
    (0.45 * (100.0 - completeness(r)) + sources_risk + media_risk).round() as i64
}

pub fn level(risk: i64) -> &'static str {
    if risk >= 80 {
        "critical"
    } else if risk >= 60 {
        "high"
    } else if risk >= 35 {
        "moderate"
    } else {
        "low"
    }
}

/// Lowercase, strip common Latin accents, collapse whitespace — so
/// "Festa da Colheita" and "festa  da colheita" compare equal.
pub fn normalize(s: &str) -> String {
    let mut out = String::new();
    let mut last_space = true;
    for c in s.chars() {
        let c = match c.to_lowercase().next().unwrap_or(c) {
            'á' | 'à' | 'â' | 'ã' | 'ä' | 'å' => 'a',
            'é' | 'è' | 'ê' | 'ë' => 'e',
            'í' | 'ì' | 'î' | 'ï' => 'i',
            'ó' | 'ò' | 'ô' | 'õ' | 'ö' => 'o',
            'ú' | 'ù' | 'û' | 'ü' => 'u',
            'ç' => 'c',
            'ñ' => 'n',
            'ý' | 'ÿ' => 'y',
            other => other,
        };
        if c.is_whitespace() {
            if !last_space {
                out.push(' ');
                last_space = true;
            }
        } else {
            out.push(c);
            last_space = false;
        }
    }
    out.trim().to_string()
}

pub fn duplicate_key(r: &Record) -> String {
    format!("{} @ {}", normalize(&r.name), normalize(&r.place))
}

pub fn archive(records: &[Record]) -> Result<Summary, String> {
    if records.is_empty() {
        return Err("no records".into());
    }
    let mut ranking = Vec::new();
    for r in records {
        if r.name.trim().is_empty() {
            return Err("record without name".into());
        }
        if !(0..=12).contains(&r.month) {
            return Err(format!("month out of 0..12 in {}", r.name));
        }
        if r.first_recorded < 0 || r.first_recorded > 2026 {
            return Err(format!("first_recorded out of range in {}", r.name));
        }
        if r.media < 0 || r.sources < 0 {
            return Err(format!("negative media/sources in {}", r.name));
        }
        let risk = preservation_risk(r);
        ranking.push(Assessment {
            record: r.clone(),
            completeness: completeness(r),
            risk,
            level: level(risk),
            missing: missing_fields(r),
        });
    }
    ranking.sort_by(|a, b| {
        b.risk
            .cmp(&a.risk)
            .then_with(|| a.record.name.cmp(&b.record.name))
    });

    // Duplicates by normalized name+place, in first-seen key order.
    let mut keys: Vec<String> = Vec::new();
    let mut groups: Vec<Vec<String>> = Vec::new();
    for r in records {
        let k = duplicate_key(r);
        match keys.iter().position(|x| *x == k) {
            Some(i) => groups[i].push(r.name.clone()),
            None => {
                keys.push(k);
                groups.push(vec![r.name.clone()]);
            }
        }
    }
    let duplicates: Vec<Duplicate> = keys
        .into_iter()
        .zip(groups)
        .filter(|(_, names)| names.len() > 1)
        .map(|(key, names)| Duplicate { key, names })
        .collect();

    // Per-category means, sorted by category name ("" -> "uncategorized").
    let mut cats: Vec<CategoryMean> = Vec::new();
    for a in &ranking {
        let cat = if a.record.category.trim().is_empty() {
            "uncategorized".to_string()
        } else {
            a.record.category.trim().to_string()
        };
        match cats.iter_mut().find(|c| c.category == cat) {
            Some(c) => {
                c.mean_completeness = round1(
                    (c.mean_completeness * c.count as f64 + a.completeness)
                        / (c.count + 1) as f64,
                );
                c.mean_risk =
                    round1((c.mean_risk * c.count as f64 + a.risk as f64) / (c.count + 1) as f64);
                c.count += 1;
            }
            None => cats.push(CategoryMean {
                category: cat,
                count: 1,
                mean_completeness: a.completeness,
                mean_risk: a.risk as f64,
            }),
        }
    }
    cats.sort_by(|a, b| a.category.cmp(&b.category));

    let n = ranking.len() as f64;
    Ok(Summary {
        count: ranking.len(),
        mean_completeness: round1(ranking.iter().map(|a| a.completeness).sum::<f64>() / n),
        mean_risk: round1(ranking.iter().map(|a| a.risk as f64).sum::<f64>() / n),
        high_risk: ranking
            .iter()
            .filter(|a| a.level == "high" || a.level == "critical")
            .count(),
        most_at_risk: ranking[0].record.name.clone(),
        ranking,
        duplicates,
        categories: cats,
    })
}

/// Deterministic offline demo: FICTIONAL records with invented generic
/// names/places — they assert nothing about any real festival.
pub fn demo_records() -> Vec<Record> {
    let r = |name: &str,
             place: &str,
             month: i64,
             category: &str,
             first_recorded: i64,
             media: i64,
             sources: i64,
             description: &str,
             consent: bool| Record {
        name: name.into(),
        place: place.into(),
        month,
        category: category.into(),
        first_recorded,
        media,
        sources,
        description: description.into(),
        consent,
    };
    vec![
        r("Festa Inventada da Colheita Verde", "Vila Exemplo", 6, "harvest", 1987, 24, 4,
          "Fictional harvest celebration invented for this demo archive.", true),
        r("Mostra Fictícia de Rua", "Bairro Modelo", 2, "street", 2005, 3, 1,
          "Invented street showcase used only as example metadata.", true),
        r("Encontro Imaginado de Violeiros", "Praça Central Fictícia", 9, "music", 0, 0, 1,
          "", false),
        r("Feira Inventada de Artesanato", "Vila Exemplo", 11, "craft", 2012, 8, 2,
          "Fictional craft fair record with consent still pending.", false),
        r("festa inventada da colheita verde", "vila exemplo", 6, "harvest", 1990, 2, 0,
          "Fictional duplicate record kept to show duplicate detection.", true),
        r("Celebração Fictícia do Rio", "Margem Modelo", 0, "food", 1975, 1, 2,
          "", true),
    ]
}

pub fn summary_json(s: &Summary) -> String {
    let esc = crate::json::escape;
    let items: Vec<String> = s
        .ranking
        .iter()
        .map(|a| {
            let r = &a.record;
            let missing: Vec<String> = a.missing.iter().map(|m| format!("\"{}\"", m)).collect();
            format!(
                "{{\"name\":\"{}\",\"place\":\"{}\",\"month\":{},\"category\":\"{}\",\"first_recorded\":{},\"media\":{},\"sources\":{},\"description\":\"{}\",\"consent\":{},\"completeness\":{},\"risk\":{},\"level\":\"{}\",\"missing\":[{}]}}",
                esc(&r.name), esc(&r.place), r.month, esc(&r.category), r.first_recorded,
                r.media, r.sources, esc(&r.description), r.consent, a.completeness, a.risk,
                a.level, missing.join(",")
            )
        })
        .collect();
    let dups: Vec<String> = s
        .duplicates
        .iter()
        .map(|d| {
            let names: Vec<String> = d.names.iter().map(|n| format!("\"{}\"", esc(n))).collect();
            format!(
                "{{\"key\":\"{}\",\"count\":{},\"names\":[{}]}}",
                esc(&d.key),
                d.names.len(),
                names.join(",")
            )
        })
        .collect();
    let cats: Vec<String> = s
        .categories
        .iter()
        .map(|c| {
            format!(
                "{{\"category\":\"{}\",\"count\":{},\"mean_completeness\":{},\"mean_risk\":{}}}",
                esc(&c.category), c.count, c.mean_completeness, c.mean_risk
            )
        })
        .collect();
    format!(
        "{{\"agent\":\"ara1367\",\"date\":\"2026-12-17\",\"count\":{},\"mean_completeness\":{},\"mean_risk\":{},\"high_risk\":{},\"duplicate_groups\":{},\"most_at_risk\":\"{}\",\"ranking\":[{}],\"duplicates\":[{}],\"categories\":[{}]}}",
        s.count, s.mean_completeness, s.mean_risk, s.high_risk, s.duplicates.len(),
        esc(&s.most_at_risk), items.join(","), dups.join(","), cats.join(",")
    )
}
