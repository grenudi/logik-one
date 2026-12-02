//! What is written here is held against the German text: every wording quoted for a notion or a
//! relation must stand in the work as printed, and the derivation must hang together.

use logik::{bestimmungen, beziehungen, erreichbar_von, weg_zu};

/// Both parts of the text, with every run of whitespace made one space, so a wording may cross a
/// line break. The first part is kept as UTF-8; the second as ISO-8859-1, where every byte is the
/// character of the same number.
fn text() -> String {
    let erster = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/text/wissenschaft-der-logik-erster-teil-pg6729.txt"
    ))
    .expect("the text of the first part is kept in text/");
    let zweiter: String = std::fs::read(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/text/wissenschaft-der-logik-zweiter-teil-pg6834.txt"
    ))
    .expect("the text of the second part is kept in text/")
    .iter()
    .map(|&b| b as char)
    // the transcription marks emphasis with underscores; they are not part of the text
    .filter(|&c| c != '_')
    .collect();
    format!("{erster} {zweiter}")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn glatt(s: &str) -> String {
    s.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn jeder_wortlaut_einer_bestimmung_steht_im_text() {
    let text = text();
    let fehlend: Vec<String> = bestimmungen()
        .iter()
        .filter(|e| !text.contains(&glatt(e.wortlaut)))
        .map(|e| format!("{}: {}", e.name, e.wortlaut))
        .collect();
    assert!(
        fehlend.is_empty(),
        "not found in the text as printed:\n{}",
        fehlend.join("\n")
    );
}

#[test]
fn jeder_wortlaut_einer_beziehung_steht_im_text() {
    let text = text();
    let fehlend: Vec<String> = beziehungen()
        .iter()
        .filter(|b| !text.contains(&glatt(b.wortlaut)))
        .map(|b| format!("{}: {}", b.funktion, b.wortlaut))
        .collect();
    assert!(
        fehlend.is_empty(),
        "not found in the text as printed:\n{}",
        fehlend.join("\n")
    );
}

#[test]
fn jede_bestimmung_ist_vom_seyn_aus_erreichbar() {
    let erreicht = erreichbar_von("Seyn");
    let unerreicht: Vec<&str> = bestimmungen()
        .iter()
        .map(|e| e.typ)
        .filter(|t| !erreicht.contains(t))
        .collect();
    assert!(
        unerreicht.is_empty(),
        "notions no relation arrives at from the beginning: {unerreicht:?}"
    );
}

#[test]
fn jede_beziehung_nennt_nur_geschriebene_bestimmungen() {
    let typen: Vec<&str> = bestimmungen().iter().map(|e| e.typ).collect();
    for b in beziehungen() {
        assert!(
            typen.contains(&b.nach),
            "{} arrives at an unknown notion {}",
            b.funktion,
            b.nach
        );
        for q in b.quellen() {
            assert!(
                typen.contains(&q),
                "{} starts from an unknown notion {}",
                b.funktion,
                q
            );
        }
    }
}

#[test]
fn keine_bestimmung_und_keine_funktion_steht_zweimal() {
    let mut typen: Vec<&str> = bestimmungen().iter().map(|e| e.typ).collect();
    let n = typen.len();
    typen.sort_unstable();
    typen.dedup();
    assert_eq!(typen.len(), n, "a notion is declared twice");
    let mut funktionen: Vec<&str> = beziehungen().iter().map(|b| b.funktion).collect();
    let m = funktionen.len();
    funktionen.sort_unstable();
    funktionen.dedup();
    assert_eq!(funktionen.len(), m, "a step is declared twice");
}

#[test]
fn der_weg_zur_grenze_beginnt_beim_seyn_und_endet_bei_der_grenze() {
    let weg = weg_zu("Grenze");
    assert_eq!(
        weg.first().map(|b| b.quellen()),
        Some(vec!["Seyn"]),
        "the way begins from Seyn"
    );
    assert_eq!(weg.last().map(|b| b.nach), Some("Grenze"));
    // every step's sources were reached by an earlier step, or are the beginning
    let mut erreicht = vec!["Seyn"];
    for b in &weg {
        for q in b.quellen() {
            assert!(erreicht.contains(&q), "{} is used before it is reached", q);
        }
        erreicht.push(b.nach);
    }
}
