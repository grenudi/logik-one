//! Zweites Buch, Erster Abschnitt, Zweites Kapitel: Die Wesenheiten oder die Reflexions-Bestimmungen.
//!
//! Identity; difference - absolute, then as diversity (things merely various, alike or unlike
//! only for a third that compares), then as opposition (the positive and the negative, each
//! only through the other); and contradiction, which resolves itself into ground.
//!
//! The Anmerkungen (the laws of thought: A = A, the excluded middle, contradiction) are not
//! written down here.

use crate::wesen::{Reflexionsbestimmung, Wesen, ÄußereReflexion};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Identity: essence's simple sameness with itself - not what is left when difference is taken away, but a restoring of itself from itself.
    Identität {
        name: "Identität", heute: "Identität", englisch: "identity",
        ort: "Erster Abschnitt, Zweites Kapitel, A. Die Identität",
        wortlaut: "Diese Identität mit sich ist die Unmittelbarkeit der Reflexion."
    }
    /// Difference: the negativity reflection has in it; not difference from an other but of itself from itself.
    Unterschied {
        name: "Unterschied", heute: "Unterschied", englisch: "difference",
        ort: "Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 1. Der absolute Unterschied",
        wortlaut: "Der Unterschied ist die Negativität, welche die Reflexion in sich hat;"
    }
    /// Diversity: the different as indifferent to one another and to their difference.
    Verschiedenheit {
        name: "Verschiedenheit", heute: "Verschiedenheit", englisch: "diversity",
        ort: "Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 2. Die Verschiedenheit",
        wortlaut: "Die Verschiedenheit macht das Andersseyn als solches der Reflexion aus."
    }
    /// Likeness: identity only as posited from outside.
    Gleichheit {
        name: "Gleichheit", heute: "Gleichheit", englisch: "likeness",
        ort: "Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 2. Die Verschiedenheit",
        wortlaut: "Die Gleichheit ist zwar Identität, aber nur als ein Gesetztseyn,"
    }
    /// Unlikeness: difference only as external; whether two things are alike or not is the regard of a third.
    Ungleichheit {
        name: "Ungleichheit", heute: "Ungleichheit", englisch: "unlikeness",
        ort: "Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 2. Die Verschiedenheit",
        wortlaut: "die Identität oder Nichtidentität als Gleichheit und Ungleichheit ist die Rücksicht eines Dritten, die außer ihnen fällt."
    }
    /// Opposition: difference completed; its moments are diverse in one identity.
    Gegensatz {
        name: "Gegensatz", heute: "Gegensatz", englisch: "opposition",
        ort: "Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 3. Der Gegensatz",
        wortlaut: "Er ist die Einheit der Identität und der Verschiedenheit;"
    }
    /// The positive: positedness reflected into likeness with itself.
    Positives {
        name: "das Positive", heute: "das Positive", englisch: "the positive",
        ort: "Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 3. Der Gegensatz",
        wortlaut: "Das Positive ist das Gesetztseyn als in die Gleichheit mit sich reflektirt;"
    }
    /// The negative: positedness reflected into unlikeness.
    Negatives {
        name: "das Negative", heute: "das Negative", englisch: "the negative",
        ort: "Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 3. Der Gegensatz",
        wortlaut: "Das Negative ist das Gesetztseyn als in die Ungleichheit reflektirt;"
    }
    /// Contradiction: each side is independent by containing the other, and by that very fact excludes it.
    Widerspruch {
        name: "Widerspruch", heute: "Widerspruch", englisch: "contradiction",
        ort: "Erster Abschnitt, Zweites Kapitel, C. Der Widerspruch",
        wortlaut: "Der Unterschied überhaupt ist schon der Widerspruch an sich;"
    }
}

gang! {
    /// Otherness and relation to other have vanished into pure sameness with itself.
    IstZunächst ["Erster Abschnitt, Zweites Kapitel, A. Die Identität"]
    "Das Wesen ist also einfache Identität mit sich."
    fn das_wesen_ist_zuerst_einfache_identität_mit_sich((Wesen, Reflexionsbestimmung)) -> Identität;

    /// The nothing that identical speech says.
    MomentVon ["Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 1. Der absolute Unterschied"]
    "das wesentliche Moment der Identität selbst,"
    fn der_unterschied_ist_das_wesentliche_moment_der_identität(Identität) -> Unterschied;

    /// Each moment of difference is reflected into itself, so they stand indifferent to one another.
    ZerfälltIn ["Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 2. Die Verschiedenheit"]
    "Die Identität zerfällt an ihr selbst in Verschiedenheit,"
    fn die_identität_zerfällt_an_ihr_selbst_in_verschiedenheit((Identität, Unterschied)) -> Verschiedenheit;

    /// Identity as external reflection sets it on the diverse.
    IstGesetztAls ["Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 2. Die Verschiedenheit"]
    "Diese äußerliche Identität nun ist die Gleichheit, und der äußerliche Unterschied die Ungleichheit."
    fn die_äußerliche_identität_ist_die_gleichheit((Verschiedenheit, Identität, ÄußereReflexion)) -> Gleichheit;

    /// Difference as external reflection sets it on the diverse.
    IstGesetztAls ["Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 2. Die Verschiedenheit"]
    "Ebenso die Ungleichheit ist Unterschied, aber als ein äußerlicher,"
    fn der_äußerliche_unterschied_ist_die_ungleichheit((Verschiedenheit, Unterschied, ÄußereReflexion)) -> Ungleichheit;

    /// Kept apart by "in so far" and "in this respect", likeness and unlikeness destroy themselves: each is what it is only as not the other.
    HebtSichAufZu ["Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 2. Die Verschiedenheit"]
    "Die Verschiedenheit, deren gleichgültige Seiten ebenso sehr schlechthin nur Momente als Einer negativen Einheit sind, ist der Gegensatz."
    fn die_verschiedenheit_deren_seiten_nur_momente_einer_negativen_einheit_sind_ist_der_gegensatz((Verschiedenheit, Gleichheit, Ungleichheit)) -> Gegensatz;

    /// Likeness that contains in itself the relation to unlikeness.
    MomentVon ["Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 3. Der Gegensatz"]
    "Diese in sich reflektirte Gleichheit mit sich, die in ihr selbst die Beziehung auf die Ungleichheit enthält, ist das Positive;"
    fn die_in_sich_reflektirte_gleichheit_ist_das_positive((Gegensatz, Gleichheit)) -> Positives;

    /// Unlikeness that contains in itself the relation to its not-being, likeness.
    MomentVon ["Erster Abschnitt, Zweites Kapitel, B. Der Unterschied, 3. Der Gegensatz"]
    "so die Ungleichheit die in ihr selbst die Beziehung auf ihr Nichtseyn, die Gleichheit enthält, ist das Negative."
    fn die_in_sich_reflektirte_ungleichheit_ist_das_negative((Gegensatz, Ungleichheit)) -> Negatives;

    /// Each, in being itself, makes itself into the other it excludes.
    IstGesetztAls ["Erster Abschnitt, Zweites Kapitel, C. Der Widerspruch"]
    "Das Positive und Negative aber sind der gesetzte Widerspruch,"
    fn das_positive_und_negative_sind_der_gesetzte_widerspruch((Positives, Negatives)) -> Widerspruch;
}
