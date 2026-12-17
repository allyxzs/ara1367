use ara1367::grafico::chart_svg;
use ara1367::json::parse_records;
use ara1367::nucleo::{
    archive, completeness, demo_records, duplicate_key, level, missing_fields, normalize,
    preservation_risk, summary_json, Record,
};
use ara1367::web::PAGE;
use std::collections::BTreeSet;

fn full() -> Record {
    Record {
        name: "Festa Exemplo".into(),
        place: "Vila Exemplo".into(),
        month: 6,
        category: "harvest".into(),
        first_recorded: 1990,
        media: 10,
        sources: 3,
        description: "A sufficiently long fictional description.".into(),
        consent: true,
    }
}

#[test]
fn demo_ranking_and_means() {
    let s = archive(&demo_records()).unwrap();
    assert_eq!(s.count, 6);
    assert_eq!(s.most_at_risk, "Encontro Imaginado de Violeiros");
    assert_eq!(s.ranking[0].risk, 63);
    assert_eq!(s.ranking[0].level, "high");
    assert_eq!(s.ranking[5].risk, 0);
    assert_eq!(s.mean_completeness, 85.2);
    assert_eq!(s.mean_risk, 30.7);
    assert_eq!(s.high_risk, 1);
}

#[test]
fn completeness_and_missing() {
    assert_eq!(completeness(&full()), 100.0);
    assert!(missing_fields(&full()).is_empty());
    let mut r = full();
    r.place = "  ".into();
    r.month = 0;
    r.description = "short".into();
    r.consent = false;
    assert_eq!(missing_fields(&r), vec!["place", "month", "description", "consent"]);
    assert_eq!(completeness(&r), 55.6);
}

#[test]
fn risk_components_and_levels() {
    assert_eq!(preservation_risk(&full()), 0);
    let mut r = full();
    r.sources = 0;
    r.media = 0;
    // completeness 77.8 -> 0.45*22.2=10, +30 sources, +25 media
    assert_eq!(preservation_risk(&r), 65);
    assert_eq!(level(85), "critical");
    assert_eq!(level(60), "high");
    assert_eq!(level(35), "moderate");
    assert_eq!(level(34), "low");
}

#[test]
fn duplicates_normalized() {
    assert_eq!(normalize("  Festa   da Çolheita "), "festa da colheita");
    let s = archive(&demo_records()).unwrap();
    assert_eq!(s.duplicates.len(), 1);
    assert_eq!(s.duplicates[0].names.len(), 2);
    assert_eq!(
        s.duplicates[0].key,
        "festa inventada da colheita verde @ vila exemplo"
    );
    let mut other = full();
    other.place = "Outro Lugar".into();
    assert_ne!(duplicate_key(&full()), duplicate_key(&other));
}

#[test]
fn category_means() {
    let s = archive(&demo_records()).unwrap();
    let harvest = s.categories.iter().find(|c| c.category == "harvest").unwrap();
    assert_eq!(harvest.count, 2);
    assert_eq!(harvest.mean_completeness, 94.5);
    assert_eq!(harvest.mean_risk, 25.0);
    let cats: Vec<&str> = s.categories.iter().map(|c| c.category.as_str()).collect();
    assert_eq!(cats, vec!["craft", "food", "harvest", "music", "street"]);
}

#[test]
fn errors() {
    assert!(archive(&[]).is_err());
    let mut r = full();
    r.month = 13;
    assert!(archive(&[r.clone()]).is_err());
    r.month = 6;
    r.media = -1;
    assert!(archive(&[r.clone()]).is_err());
    r.media = 1;
    r.name = " ".into();
    assert!(archive(&[r]).is_err());
    assert!(parse_records("{}").is_err());
}

#[test]
fn parse_example_bare_array_and_json() {
    let raw = std::fs::read_to_string("exemplo/festas.json").unwrap();
    let records = parse_records(&raw).unwrap();
    assert_eq!(records.len(), 6);
    assert_eq!(records, demo_records());
    let bare = parse_records("[{\"name\":\"X\",\"month\":3}]").unwrap();
    assert_eq!(bare.len(), 1);
    assert_eq!(bare[0].month, 3);
    assert!(!bare[0].consent);
    let s = archive(&records).unwrap();
    let j = summary_json(&s);
    assert!(j.contains("\"duplicate_groups\":1"));
    assert!(j.contains("\"most_at_risk\":\"Encontro Imaginado de Violeiros\""));
}

#[test]
fn chart_deterministic() {
    assert_eq!(chart_svg(&demo_records()), chart_svg(&demo_records()));
    assert!(chart_svg(&demo_records()).contains("fictional demo"));
}

fn dict_keys(lang: &str, next: &str) -> BTreeSet<String> {
    let start = PAGE.find(&format!("{lang}:{{")).unwrap() + lang.len() + 2;
    let end = PAGE[start..].find(next).unwrap() + start;
    let seg = &PAGE[start..end];
    seg.split(",")
        .filter_map(|part| part.split(":\"").next())
        .map(|k| k.trim().trim_start_matches('{').to_string())
        .filter(|k| !k.is_empty() && k.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'))
        .collect()
}

#[test]
fn trilingual_page_same_keys() {
    for needle in [
        "localStorage",
        "ara1367-lang",
        "data-lang=\"en\"",
        "data-lang=\"pt\"",
        "data-lang=\"es\"",
        "document.documentElement.lang",
    ] {
        assert!(PAGE.contains(needle), "missing {needle}");
    }
    let en = dict_keys("en", "},\npt:{");
    let pt = dict_keys("pt", "},\nes:{");
    let es = dict_keys("es", "}};");
    assert!(en.len() >= 40, "only {} en keys", en.len());
    assert_eq!(en, pt, "en/pt key sets differ");
    assert_eq!(en, es, "en/es key sets differ");
    for key in ["title", "subtitle", "wall", "analyze", "limits", "fictional"] {
        assert!(en.contains(key), "missing key {key}");
    }
}

#[test]
fn readmes_trilingual() {
    for f in ["README.md", "README.pt-BR.md", "README.es.md"] {
        let txt = std::fs::read_to_string(f).unwrap();
        for link in [
            "README.md",
            "README.pt-BR.md",
            "README.es.md",
            "assets/demo.gif",
            "assets/print.png",
            "assets/grafico.svg",
            "assets/logo.svg",
            "13670",
        ] {
            assert!(txt.contains(link), "{f} missing {link}");
        }
    }
}
