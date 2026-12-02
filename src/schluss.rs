//! Zweiter Theil, Erster Abschnitt, Drittes Kapitel: Der Schluß.
//!
//! The syllogism: the concept restored in the judgment - the extremes and their mediating
//! unity both posited. Three kinds, each with three forms: of Daseyn (the three figures), of
//! reflection (allness, induction, analogy), of necessity (categorical, hypothetical,
//! disjunctive). In the last the difference of what mediates and what is mediated falls away,
//! and the concept has a reality that is objectivity.
//!
//! Written here are the three kinds and the steps between them. The nine forms are named above
//! and not yet notions of their own; this chapter was read at the opening and close of each
//! form, not line by line. In it Hegel calls teaching logic mechanically by a calculus "wohl
//! das Schlimmste" that can be said of an invention for presenting the science.

use crate::begriff::Begriff;
use crate::urtheil::UrtheilDesBegriffs;
use crate::{bestimmungen, gang};

bestimmungen! {
    /// The syllogism: the completely posited concept; everything rational is a syllogism.
    Schluß {
        name: "Schluß", heute: "Schluss", englisch: "the syllogism",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel. Der Schluß",
        wortlaut: "Der Schluß ist somit der vollständig gesetzte Begriff; er ist daher das Vernünftige."
    }
    /// The syllogism of Daseyn, the formal one: the individual joined with the universal through the particular, each an abstract determinateness.
    SchlußDesDaseyns {
        name: "Schluß des Daseyns", heute: "Schluss des Daseins", englisch: "the syllogism of existence",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, A. Der Schluß des Daseyns",
        wortlaut: "Der erste Schluß ist daher der eigentlich formelle."
    }
    /// The syllogism of reflection: the middle is the totality of the determinations - all, the individuals, the genus presupposed.
    SchlußDerReflexion {
        name: "Schluß der Reflexion", heute: "Schluss der Reflexion", englisch: "the syllogism of reflection",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, B. Der Schluß der Reflexion",
        wortlaut: "indem die Mitte als die Totalität der Bestimmungen gesetzt ist;"
    }
    /// The syllogism of necessity: the middle is the universal nature of the matter, the genus.
    SchlußDerNothwendigkeit {
        name: "Schluß der Nothwendigkeit", heute: "Schluss der Notwendigkeit", englisch: "the syllogism of necessity",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, C. Der Schluß der Nothwendigkeit",
        wortlaut: "die allgemeine Natur der Sache, die Gattung."
    }
}

gang! {
    /// The copula, once the abstract "is", has become the ground why the predicate belongs to the subject.
    IstÜbergegangenIn ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, D. Das Urtheil des Begriffs, c. Das apodiktische Urtheil"]
    "Erfüllung der Kopula ist das Urtheil zum Schlusse geworden."
    fn durch_die_erfüllung_der_kopula_ist_das_urtheil_zum_schlusse_geworden((UrtheilDesBegriffs, Begriff)) -> Schluß;

    /// Its moments are the determinations of the concept as immediate.
    IstZunächst ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, A. Der Schluß des Daseyns"]
    "1. Der Schluß, wie er unmittelbar ist, hat zu seinen Momenten die Begriffsbestimmungen als unmittelbare."
    fn der_schluß_wie_er_unmittelbar_ist_ist_der_schluß_des_daseyns(Schluß) -> SchlußDesDaseyns;

    /// Through the three figures each term has posited itself as one in which the other also shines.
    IstGesetztAls ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, B. Der Schluß der Reflexion"]
    "Nunmehr ist sie gesetzt als die Totalität der Bestimmungen;"
    fn die_mitte_ist_gesetzt_als_die_totalität_der_bestimmungen(SchlußDesDaseyns) -> SchlußDerReflexion;

    /// Allness, induction, analogy: the middle has determined itself as universality in and for itself.
    IstÜbergegangenIn ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, B. Der Schluß der Reflexion, c. Der Schluß der Analogie"]
    "der Reflexion in den Schluß der Nothwendigkeit übergegangen."
    fn der_schluß_der_reflexion_ist_in_den_schluß_der_nothwendigkeit_übergegangen(SchlußDerReflexion) -> SchlußDerNothwendigkeit;
}
