//! Zweiter Theil, Erster Abschnitt, Zweites Kapitel: Das Urtheil.
//!
//! Judgment: the concept's original division of itself - one object seen twice, once in its
//! individual actuality and once in its concept. Four kinds, each with three forms: of Daseyn
//! (positive, negative, infinite), of reflection (singular, particular, universal), of
//! necessity (categorical, hypothetical, disjunctive), and of the concept (assertoric,
//! problematic, apodictic), in which a thing is measured against what it ought to be.
//!
//! Written here are the four kinds and the steps between them. The twelve forms are named
//! above and not yet notions of their own; this chapter was read at the opening and close of
//! each form, not line by line.

use crate::begriff::{Begriff, Einzelnes};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Judgment: the determinateness of the concept posited in the concept itself.
    Urtheil {
        name: "Urtheil", heute: "Urteil", englisch: "judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel. Das Urtheil",
        wortlaut: "Das Urtheil ist die am Begriffe selbst gesetzte Bestimmtheit desselben."
    }
    /// The judgment of Daseyn, the qualitative one: the individual is some abstract universal - the rose is red.
    UrtheilDesDaseyns {
        name: "Urtheil des Daseyns", heute: "Urteil des Daseins", englisch: "the judgment of existence",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, A. Das Urtheil des Daseyns",
        wortlaut: "das auch das qualitative genannt werden kann,"
    }
    /// The judgment of reflection: the predicate gathers many properties and existences - this thing is useful, man is mortal.
    UrtheilDerReflexion {
        name: "Urtheil der Reflexion", heute: "Urteil der Reflexion", englisch: "the judgment of reflection",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, B. Das Urtheil der Reflexion",
        wortlaut: "Im Reflexions-Urtheil ist eigentlich erst ein bestimmter Inhalt, d. h. ein Inhalt überhaupt vorhanden;"
    }
    /// The judgment of necessity: genus and species; what belongs to all individuals of a genus belongs to them by its nature.
    UrtheilDerNothwendigkeit {
        name: "Urtheil der Nothwendigkeit", heute: "Urteil der Notwendigkeit", englisch: "the judgment of necessity",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, C. Das Urtheil der Nowthwendigkeit, a. Das kategorische Urtheil",
        wortlaut: "Die Gattung theilt sich, oder stößt sich wesentlich in Arten ab;"
    }
    /// The judgment of the concept: the matter measured against its concept as what it ought to be - good, bad, true, right.
    UrtheilDesBegriffs {
        name: "Urtheil des Begriffs", heute: "Urteil des Begriffs", englisch: "the judgment of the concept",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, D. Das Urtheil des Begriffs",
        wortlaut: "--Solches Urtheil enthält daher erst eine wahrhafte Beurtheilung;"
    }
}

gang! {
    /// The concept's return into itself is its absolute, original division.
    IstGesetztAls ["Zweiter Theil, Erster Abschnitt, Erstes Kapitel, C. Das Einzelne"]
    "oder als Einzelnheit ist er als Urtheil gesetzt."
    fn als_einzelnheit_ist_der_begriff_als_urtheil_gesetzt((Begriff, Einzelnes)) -> Urtheil;

    /// At first no reflection or movement of the determinations has shown itself in it.
    IstZunächst ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, A. Das Urtheil des Daseyns"]
    "Diese Unmittelbarkeit macht das erste Urtheil zu einem Urtheile des Daseyns,"
    fn das_erste_urtheil_ist_ein_urtheil_des_daseyns(Urtheil) -> UrtheilDesDaseyns;

    /// Positive, negative, infinite: the qualitative extremes are cancelled in their identity.
    IstÜbergegangenIn ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, A. Das Urtheil des Daseyns, c. Unendliches Urtheil"]
    "Das Urtheil des Daseyns ist in das Urtheil der Reflexion übergegangen."
    fn das_urtheil_des_daseyns_ist_in_das_urtheil_der_reflexion_übergegangen(UrtheilDesDaseyns) -> UrtheilDerReflexion;

    /// Singular, particular, universal: "all men" strips off its form, and "man" is to be said instead.
    GehtÜberIn ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, B. Das Urtheil der Reflexion, c. Das universelle Urtheil"]
    "--Dieser an und für sich seyende Zusammenhang macht die Grundlage eines neuen Urtheils aus;--des Urtheils der Nothwendigkeit."
    fn der_an_und_für_sich_seyende_zusammenhang_ist_die_grundlage_des_urtheils_der_nothwendigkeit(UrtheilDerReflexion) -> UrtheilDerNothwendigkeit;

    /// Categorical, hypothetical, disjunctive: the copula is the concept itself, as posited.
    ErhobenZu ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, C. Das Urtheil der Nowthwendigkeit, c. Das disjunktive Urtheil"]
    "das bloße Urtheil der Nothwendigkeit hat sich damit zum Urtheil des Begriffs erhoben."
    fn das_urtheil_der_nothwendigkeit_hat_sich_zum_urtheil_des_begriffs_erhoben(UrtheilDerNothwendigkeit) -> UrtheilDesBegriffs;
}
