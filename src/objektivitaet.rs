//! Zweiter Theil, Zweiter Abschnitt: Die Objektivität.
//!
//! So far only its beginning: objectivity as the reality the concept has won through the
//! syllogism. The section itself is not written down yet.

use crate::begriff::Begriff;
use crate::schluss::SchlußDerNothwendigkeit;
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Objectivity: a being that has come forth through the cancelling of mediation, and is the concept restored out of its otherness.
    Objektivität {
        name: "Objektivität", heute: "Objektivität", englisch: "objectivity",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, C. Der Schluß der Nothwendigkeit, c. Der disjunktive Schluß",
        wortlaut: "daher eine Sache, die an und für sich ist,--die Objektivität."
    }
}

gang! {
    /// Categorical, hypothetical, disjunctive: the formalism of syllogising, and with it the subjectivity of the concept, has cancelled itself.
    HebtSichAufZu ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, C. Der Schluß der Nothwendigkeit, c. Der disjunktive Schluß"]
    "Damit ist der Begriff überhaupt realisirt worden; bestimmter hat er eine solche Realität gewonnen, welche Objektivität ist."
    fn der_begriff_hat_eine_realität_gewonnen_welche_objektivität_ist((SchlußDerNothwendigkeit, Begriff)) -> Objektivität;
}
