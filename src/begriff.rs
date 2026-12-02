//! Zweiter Theil, Erster Abschnitt, Erstes Kapitel: Der Begriff.
//!
//! The concept: the truth of substance, freedom as the truth of necessity. The universal,
//! which stays what it is in its determination; the particular, which is the universal's own
//! difference; the individual, in which the concept returns into itself and is at once lost
//! into actuality - and so is judgment.
//!
//! Hegel says in this chapter that the concept cannot be held fast by figures, algebraic signs
//! or a calculus ("Es ist vergeblich, ihn durch Raumfiguren und algebraische Zeichen ... eines
//! Calculs, festhalten zu wollen"). What is written here is bookkeeping of what he says follows
//! from what, in his words; it is not offered as the concept itself.

use crate::substanz::{Substanz, Wechselwirkung};
use crate::wirklichkeit::AbsoluteNothwendigkeit;
use crate::{bestimmungen, gang};

bestimmungen! {
    /// The concept: the realm of subjectivity or of freedom - necessity whose inner identity is made manifest.
    Begriff {
        name: "Begriff", heute: "Begriff", englisch: "the concept",
        ort: "Dritter Abschnitt, Drittes Kapitel, C. Die Wechselwirkung",
        wortlaut: "Hierdurch ist die Kausalität zu ihrem absoluten Begriffe zurückgekehrt, und zugleich zum Begriffe selbst gekommen."
    }
    /// The universal: the free power; it reaches over its other and is at rest and with itself in it.
    Allgemeines {
        name: "das Allgemeine", heute: "das Allgemeine", englisch: "the universal",
        ort: "Zweiter Theil, Erster Abschnitt, Erstes Kapitel, A. Der allgemeine Begriff",
        wortlaut: "Das Allgemeine ist daher die freie Macht;"
    }
    /// The particular: the universal itself, as its difference; the genus is unchanged in its species.
    Besonderes {
        name: "das Besondere", heute: "das Besondere", englisch: "the particular",
        ort: "Zweiter Theil, Erster Abschnitt, Erstes Kapitel, B. Der besondere Begriff",
        wortlaut: "Das Besondere ist das Allgemeine selbst, aber es ist dessen Unterschied oder Beziehung auf ein Anderes,"
    }
    /// The individual: determinateness related to itself; a this, which is not merely pointed at from outside.
    Einzelnes {
        name: "das Einzelne", heute: "das Einzelne", englisch: "the individual",
        ort: "Zweiter Theil, Erster Abschnitt, Erstes Kapitel, C. Das Einzelne",
        wortlaut: "Das Einzelne also ist als sich auf sich beziehende Negativität unmittelbare Identität des Negativen mit sich;"
    }
}

gang! {
    /// Necessity does not become freedom by vanishing, but by its still inner identity being manifested.
    ErhobenZu ["Dritter Abschnitt, Drittes Kapitel, C. Die Wechselwirkung"]
    "Dieß ist der Begriff, das Reich der Subjektivität oder der Freiheit."
    fn die_nothwendigkeit_ist_zur_freiheit_erhoben_dieß_ist_der_begriff((Wechselwirkung, Substanz, AbsoluteNothwendigkeit)) -> Begriff;

    /// The pure relation of the concept to itself, as positing itself through negativity.
    IstZunächst ["Zweiter Theil, Erster Abschnitt, Erstes Kapitel. Der Begriff"]
    "Zuerst ist er reiner Begriff, oder die Bestimmung der Allgemeinheit."
    fn der_begriff_ist_zuerst_reiner_begriff_oder_die_allgemeinheit(Begriff) -> Allgemeines;

    /// There is no other from which the particular would be distinguished than the universal itself.
    IstBestimmtZu ["Zweiter Theil, Erster Abschnitt, Erstes Kapitel, B. Der besondere Begriff"]
    "bestimmt sich, so ist es selbst das Besondere;"
    fn das_allgemeine_bestimmt_sich_so_ist_es_selbst_das_besondere(Allgemeines) -> Besonderes;

    /// Abstraction climbs to ever emptier genera; individuality is the depth in which the concept grasps itself.
    NegationDerNegationVon ["Zweiter Theil, Erster Abschnitt, Erstes Kapitel, C. Das Einzelne"]
    "Die Einzelnheit ist, wie sich ergeben, schon durch die Besonderheit gesetzt;"
    fn die_einzelnheit_ist_schon_durch_die_besonderheit_gesetzt((Allgemeines, Besonderes)) -> Einzelnes;
}
