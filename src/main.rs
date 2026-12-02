//! Runs the Logic as far as it is written down, and answers questions about it.
//!
//!   logik                 walk the derivation, step by step, in Hegel's words
//!   logik tabelle         the notions and the relations as Markdown tables
//!   logik mermaid         the relations as a diagram
//!   logik seite           diagram and tables as one page (GANG.md)
//!   logik weg NOTION      the steps by which a notion is reached from the beginning
//!   logik was NOTION      what a notion comes from and what it passes into

use logik::daseyn::*;
use logik::seyn::*;
use logik::{Beziehung, Eintrag, bestimmungen, beziehungen, weg_zu};

/// The derivation itself, as a chain of calls. It compiles only in this order: no notion can be
/// used before the step that arrives at it. Returns the last notion reached.
fn der_gang() -> Unendliches {
    let seyn = Seyn::anfang();
    let nichts = das_seyn_das_unbestimmte_unmittelbare_ist_in_der_that_nichts(seyn);
    let seyn = das_nichts_ist_dasselbe_was_das_reine_seyn_ist(nichts);
    let werden = die_wahrheit_des_seyns_und_des_nichts_ist_das_werden((seyn, nichts));
    let vergehen = das_werden_vom_seyn_anfangend_ist_vergehen(werden);
    let entstehen = das_werden_vom_nichts_anfangend_ist_entstehen(werden);

    let daseyn =
        das_werden_sinkt_in_ein_ruhiges_resultat_zusammen_das_daseyn((werden, entstehen, vergehen));
    let qualität = die_bestimmtheit_des_daseyns_ist_seyende_bestimmtheit_qualität(daseyn);
    let realität = die_qualität_als_seyende_geltend_ist_die_realität(qualität);
    let negation = die_qualität_mit_einer_verneinung_behaftet_ist_die_negation(qualität);
    let etwas = das_etwas_ist_die_erste_negation_der_negation((realität, negation));

    let anderes = das_negative_des_etwas_ist_ein_anderes(etwas);
    let veränderung = das_etwas_als_werden_ist_veränderung((etwas, anderes));
    let seyn_für_anderes =
        das_etwas_in_beziehung_auf_sein_andersseyn_ist_seyn_für_anderes((etwas, anderes));
    let ansichseyn = das_seyn_im_etwas_ist_ansichseyn(etwas);

    let bestimmung = ansichseyn_und_seyn_für_anderes_identisch_sind_die_bestimmung((
        ansichseyn,
        seyn_für_anderes,
    ));
    let beschaffenheit = die_bestimmung_geht_in_beschaffenheit_über(bestimmung);
    let bestimmung = die_beschaffenheit_geht_in_bestimmung_über(beschaffenheit);
    let beschaffenheit = die_veränderung_fällt_in_die_beschaffenheit(veränderung);
    let grenze = was_etwas_und_anderes_zusammenschließt_und_abscheidet_ist_die_grenze((
        bestimmung,
        beschaffenheit,
        etwas,
        anderes,
    ));

    let endliches = etwas_mit_seiner_immanenten_grenze_ist_das_endliche((etwas, grenze));
    let schranke = die_grenze_des_endlichen_ist_schranke((endliches, grenze));
    let sollen = die_bestimmung_des_endlichen_ist_sollen((endliches, bestimmung));
    sollen_und_schranke_gehen_über_sich_hinaus_in_das_unendliche((sollen, schranke))
}

fn name_von(typ: &str, alle: &[Eintrag]) -> &'static str {
    alle.iter()
        .find(|e| e.typ == typ)
        .map(|e| e.name)
        .unwrap_or("?")
}

fn satz(b: &Beziehung, alle: &[Eintrag]) -> String {
    let quellen: Vec<&str> = b.quellen().iter().map(|q| name_von(q, alle)).collect();
    format!(
        "{} {} {}",
        quellen.join(" und "),
        b.art.in_worten(quellen.len() > 1),
        name_von(b.nach, alle)
    )
}

fn schritt_zeigen(nr: usize, b: &Beziehung, alle: &[Eintrag]) {
    println!("{nr:>2}. {}", satz(b, alle));
    println!("    »{}«", b.wortlaut);
    println!("    {}  ·  fn {}", b.ort, b.funktion);
    println!();
}

fn gang_zeigen() {
    let erreicht = der_gang();
    let alle = bestimmungen();
    println!("Wissenschaft der Logik - der Gang, so weit er hier geschrieben steht\n");
    for (i, b) in beziehungen().iter().enumerate() {
        schritt_zeigen(i + 1, b, &alle);
    }
    println!(
        "Erreicht: {erreicht:?} - {} Bestimmungen, {} Beziehungen, vom Seyn an.",
        alle.len(),
        beziehungen().len()
    );
}

fn tabelle_zeigen() {
    let alle = bestimmungen();
    println!("| Bestimmung | heute | English | Ort | Wortlaut |\n|---|---|---|---|---|");
    for e in &alle {
        println!(
            "| **{}** | {} | {} | {} | {} |",
            e.name, e.heute, e.englisch, e.ort, e.wortlaut
        );
    }
    println!("\n| Nr. | Beziehung | Wortlaut | Ort | Funktion |\n|---|---|---|---|---|");
    for (i, b) in beziehungen().iter().enumerate() {
        println!(
            "| {} | {} | {} | {} | `{}` |",
            i + 1,
            satz(b, &alle),
            b.wortlaut,
            b.ort,
            b.funktion
        );
    }
}

fn mermaid_zeigen() {
    let alle = bestimmungen();
    println!("flowchart TD");
    for e in &alle {
        println!("    {}[\"{}\"]", e.typ, e.name);
    }
    for b in beziehungen() {
        for q in b.quellen() {
            println!("    {} -->|\"{}\"| {}", q, b.art.in_worten(false), b.nach);
        }
    }
}

fn typ_finden(wort: &str, alle: &[Eintrag]) -> Option<&'static str> {
    let w = wort.to_lowercase();
    alle.iter()
        .find(|e| {
            [e.typ, e.name, e.heute, e.englisch]
                .iter()
                .any(|n| n.to_lowercase() == w)
        })
        .map(|e| e.typ)
}

fn weg_zeigen(wort: &str) {
    let alle = bestimmungen();
    let Some(typ) = typ_finden(wort, &alle) else {
        eprintln!(
            "logik: keine Bestimmung namens {wort} (so weit geschrieben: {})",
            alle.iter().map(|e| e.name).collect::<Vec<_>>().join(", ")
        );
        std::process::exit(2);
    };
    println!("Der Weg vom Seyn zu: {}\n", name_von(typ, &alle));
    for (i, b) in weg_zu(typ).iter().enumerate() {
        schritt_zeigen(i + 1, b, &alle);
    }
}

fn was_zeigen(wort: &str) {
    let alle = bestimmungen();
    let Some(typ) = typ_finden(wort, &alle) else {
        eprintln!("logik: keine Bestimmung namens {wort}");
        std::process::exit(2);
    };
    let e = alle.iter().find(|e| e.typ == typ).expect("found above");
    println!(
        "{} (heute: {}; English: {})\n    »{}«\n    {}\n",
        e.name, e.heute, e.englisch, e.wortlaut, e.ort
    );
    println!("Woher:");
    for b in beziehungen().iter().filter(|b| b.nach == typ) {
        println!("    {}\n        »{}«", satz(b, &alle), b.wortlaut);
    }
    println!("Wohin:");
    for b in beziehungen().iter().filter(|b| b.quellen().contains(&typ)) {
        println!("    {}\n        »{}«", satz(b, &alle), b.wortlaut);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [] => gang_zeigen(),
        ["tabelle"] => tabelle_zeigen(),
        ["mermaid"] => mermaid_zeigen(),
        ["seite"] => seite_zeigen(),
        ["weg", wort] => weg_zeigen(wort),
        ["was", wort] => was_zeigen(wort),
        _ => {
            eprintln!("usage: logik [tabelle | mermaid | seite | weg NOTION | was NOTION]");
            std::process::exit(2);
        }
    }
}

/// The whole as one page for people: the diagram, then the tables. `GANG.md` is this, written down.
fn seite_zeigen() {
    println!("# Der Gang\n");
    println!(
        "*Printed by `cargo run -- seite` from the Rust source; not written by hand. {} notions, {} relations, from Seyn on.*\n",
        bestimmungen().len(),
        beziehungen().len()
    );
    println!("```mermaid");
    mermaid_zeigen();
    println!("```\n");
    tabelle_zeigen();
}
