//! Zweiter Theil, Erster Abschnitt, Drittes Kapitel: Der Schluß.
//!
//! The syllogism: the concept restored in the judgment - the extremes and their mediating
//! unity both posited. Three kinds, each with three forms. In the three figures each
//! determination comes to stand in the middle, and each figure presupposes the other two; in
//! the syllogisms of reflection the middle gathers the individuals (all, induction, analogy);
//! in those of necessity it is the nature of the matter. In the last the difference of what
//! mediates and what is mediated falls away, and the concept has a reality that is objectivity.
//!
//! This chapter was read at the opening and close of each form, not line by line. In it Hegel
//! calls teaching logic mechanically by a calculus "wohl das Schlimmste" that can be said of an
//! invention for presenting the science.

use crate::begriff::Begriff;
use crate::urtheil::ApodiktischesUrtheil;
use crate::{bestimmungen, gang};

bestimmungen! {
    /// The syllogism: the completely posited concept; everything rational is a syllogism.
    Schluß {
        name: "Schluß", heute: "Schluss", englisch: "the syllogism",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel. Der Schluß",
        wortlaut: "Der Schluß ist somit der vollständig gesetzte Begriff; er ist daher das Vernünftige."
    }
    /// The syllogism of Daseyn, the formal one: each term an abstract determinateness.
    SchlußDesDaseyns {
        name: "Schluß des Daseyns", heute: "Schluss des Daseins", englisch: "the syllogism of existence",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, A. Der Schluß des Daseyns",
        wortlaut: "Der erste Schluß ist daher der eigentlich formelle."
    }
    /// The first figure, E-B-A: the individual joined with the universal through the particular.
    ErsteFigur {
        name: "erste Figur", heute: "erste Figur", englisch: "the first figure",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, A. Der Schluß des Daseyns, a. Erste Figur des Schlusses",
        wortlaut: "Einzelnheit schließt sich durch die Besonderheit mit der Allgemeinheit zusammen;"
    }
    /// The second figure, B-E-A: the individual is in truth the middle - the joining is through a contingency.
    ZweiteFigur {
        name: "zweite Figur", heute: "zweite Figur", englisch: "the second figure",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, A. Der Schluß des Daseyns, b. Die zweite Figur: B-E-A",
        wortlaut: "für sich zusammengeschlossen ist, sondern durch eine Zufälligkeit, oder in einer Einzelnheit."
    }
    /// The third figure, E-A-B: no immediate premise any more; each figure presupposes the other two.
    DritteFigur {
        name: "dritte Figur", heute: "dritte Figur", englisch: "the third figure",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, A. Der Schluß des Daseyns, c. Die dritte Figur: E-A-B",
        wortlaut: "1. Dieser dritte Schluß hat keine einzige unmittelbare Prämisse mehr;"
    }
    /// The syllogism of reflection: the middle is the totality of the determinations - all, the individuals, the genus presupposed.
    SchlußDerReflexion {
        name: "Schluß der Reflexion", heute: "Schluss der Reflexion", englisch: "the syllogism of reflection",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, B. Der Schluß der Reflexion",
        wortlaut: "indem die Mitte als die Totalität der Bestimmungen gesetzt ist;"
    }
    /// The syllogism of allness: the syllogism of the understanding in its perfection, and no more.
    SchlußDerAllheit {
        name: "Schluß der Allheit", heute: "Schluss der Allheit", englisch: "the syllogism of allness",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, B. Der Schluß der Reflexion, a. Schluß der Allheit",
        wortlaut: "1. Der Schluß der Allheit ist der Verstandesschluß in seiner Vollkommenheit, mehr aber noch nicht."
    }
    /// The syllogism of induction: the middle is the individuals, taken as complete.
    SchlußDerInduktion {
        name: "Schluß der Induktion", heute: "Schluss der Induktion", englisch: "the syllogism of induction",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, B. Der Schluß der Reflexion, b. Schluß der Induktion",
        wortlaut: "der Schluß der Induktion unter dem der zweiten A-E-B,"
    }
    /// The syllogism of analogy: the middle is an individual that is in itself universal.
    SchlußDerAnalogie {
        name: "Schluß der Analogie", heute: "Schluss der Analogie", englisch: "the syllogism of analogy",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, B. Der Schluß der Reflexion, c. Der Schluß der Analogie",
        wortlaut: "E-A-B zu seinem abstrakten Schema."
    }
    /// The syllogism of necessity: the middle is the universal nature of the matter, the genus.
    SchlußDerNothwendigkeit {
        name: "Schluß der Nothwendigkeit", heute: "Schluss der Notwendigkeit", englisch: "the syllogism of necessity",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, C. Der Schluß der Nothwendigkeit",
        wortlaut: "die allgemeine Natur der Sache, die Gattung."
    }
    /// The categorical syllogism: its middle is the objective universality.
    KategorischerSchluß {
        name: "kategorischer Schluß", heute: "kategorischer Schluss", englisch: "the categorical syllogism",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, C. Der Schluß der Nothwendigkeit, a. Der kategorische Schluß",
        wortlaut: "1. Der kategorische Schluß hat das kategorische Urtheil zu einer oder zu seinen beiden Prämissen."
    }
    /// The hypothetical syllogism: if A is, B is; now A is - it adds the immediacy of being.
    HypothetischerSchluß {
        name: "hypothetischer Schluß", heute: "hypothetischer Schluss", englisch: "the hypothetical syllogism",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, C. Der Schluß der Nothwendigkeit, b. Der hypothetische Schluß",
        wortlaut: "hypothetische Schluß fügt diese Unmittelbarkeit des Seyns hinzu:"
    }
    /// The disjunctive syllogism: the middle is the genus as completely determined.
    DisjunktiverSchluß {
        name: "disjunktiver Schluß", heute: "disjunktiver Schluss", englisch: "the disjunctive syllogism",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, C. Der Schluß der Nothwendigkeit, c. Der disjunktive Schluß",
        wortlaut: "so steht der disjunktive unter dem Schema der dritten Figur des formalen Schlusses: E-A-B."
    }
}

gang! {
    /// The copula, once the abstract "is", has become the ground why the predicate belongs to the subject.
    IstÜbergegangenIn ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, D. Das Urtheil des Begriffs, c. Das apodiktische Urtheil"]
    "Erfüllung der Kopula ist das Urtheil zum Schlusse geworden."
    fn durch_die_erfüllung_der_kopula_ist_das_urtheil_zum_schlusse_geworden((ApodiktischesUrtheil, Begriff)) -> Schluß;

    /// Its moments are the determinations of the concept as immediate.
    IstZunächst ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, A. Der Schluß des Daseyns"]
    "1. Der Schluß, wie er unmittelbar ist, hat zu seinen Momenten die Begriffsbestimmungen als unmittelbare."
    fn der_schluß_wie_er_unmittelbar_ist_ist_der_schluß_des_daseyns(Schluß) -> SchlußDesDaseyns;

    /// The general scheme of the determinate syllogism.
    IstZunächst ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, A. Der Schluß des Daseyns, a. Erste Figur des Schlusses"]
    "E-B-A ist das allgemeine Schema des bestimmten Schlusses."
    fn e_b_a_ist_das_allgemeine_schema_des_bestimmten_schlusses(SchlußDesDaseyns) -> ErsteFigur;

    /// Through the conclusion of the first syllogism the individual has become what mediates.
    WahrheitVon ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, A. Der Schluß des Daseyns, b. Die zweite Figur: B-E-A"]
    "Beziehung, somit die Vermittelung aus; insofern ist das Einzelne in Wahrheit die Mitte."
    fn in_wahrheit_ist_das_einzelne_die_mitte(ErsteFigur) -> ZweiteFigur;

    /// The positive unity still left to the middle is only abstract universality.
    WahrheitVon ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, A. Der Schluß des Daseyns, b. Die zweite Figur: B-E-A"]
    "Mitte in dieser Bestimmung, welche ihre Wahrheit ist, gesetzt wird, ist dieß aber eine andere Form des Schlusses."
    fn die_mitte_als_abstrakte_allgemeinheit_gesetzt_ist_eine_andere_form_des_schlusses(ZweiteFigur) -> DritteFigur;

    /// Mediation that rests not on a given immediacy but on mediation: the circle of mutual presupposing.
    IstÜbergegangenIn ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, A. Der Schluß des Daseyns, c. Die dritte Figur: E-A-B"]
    "ist hiermit in den Schluß der Reflexion übergegangen."
    fn der_schluß_des_daseyns_ist_in_den_schluß_der_reflexion_übergegangen((ErsteFigur, ZweiteFigur, DritteFigur)) -> SchlußDerReflexion;

    /// The first syllogism of reflection.
    IstZunächst ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, B. Der Schluß der Reflexion"]
    "der Reflexion kann der Schluß der Allheit genannt werden."
    fn der_erste_schluß_der_reflexion_ist_der_schluß_der_allheit(SchlußDerReflexion) -> SchlußDerAllheit;

    /// Its major premise already presupposes its conclusion: the individual stands in an immediate, not an inferred, relation to its predicate.
    GehtÜberIn ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, B. Der Schluß der Reflexion, a. Schluß der Allheit"]
    "Dieß aber ist der Schluß der Induktion."
    fn der_obersatz_ist_durch_die_einzelnheit_als_allheit_vermittelt_der_schluß_der_induktion(SchlußDerAllheit) -> SchlußDerInduktion;

    /// The individuals can be the middle only as immediately identical with the universality.
    WahrheitVon ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, B. Der Schluß der Reflexion, b. Schluß der Induktion"]
    "Allgemeinheit ist;--der Schluß der Analogie."
    fn die_wahrheit_des_schlusses_der_induktion_ist_der_schluß_der_analogie(SchlußDerInduktion) -> SchlußDerAnalogie;

    /// The middle has determined itself as universality in and for itself.
    IstÜbergegangenIn ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, B. Der Schluß der Reflexion, c. Der Schluß der Analogie"]
    "der Reflexion in den Schluß der Nothwendigkeit übergegangen."
    fn der_schluß_der_reflexion_ist_in_den_schluß_der_nothwendigkeit_übergegangen(SchlußDerAnalogie) -> SchlußDerNothwendigkeit;

    /// At first immediate, and in so far formal.
    IstZunächst ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, C. Der Schluß der Nothwendigkeit"]
    "Zunächst ist dieser Schluß der unmittelbare, und insofern so formale,"
    fn der_schluß_der_nothwendigkeit_ist_zunächst_der_kategorische(SchlußDerNothwendigkeit) -> KategorischerSchluß;

    /// The identity of the extremes is still only formal and inner.
    IstBestimmtZu ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, C. Der Schluß der Nothwendigkeit, a. Der kategorische Schluß"]
    "Nothwendigkeit sich zum hypothetischen bestimmt."
    fn der_schluß_der_nothwendigkeit_hat_sich_zum_hypothetischen_bestimmt(KategorischerSchluß) -> HypothetischerSchluß;

    /// The mediation has determined itself as absolute form, and so as objective universality.
    IstBestimmtZu ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, C. Der Schluß der Nothwendigkeit, b. Der hypothetische Schluß"]
    "Der Schluß ist in dieser Bestimmung der disjunktive"
    fn der_schluß_ist_in_dieser_bestimmung_der_disjunktive(HypothetischerSchluß) -> DisjunktiverSchluß;
}
