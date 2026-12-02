//! Zweiter Theil: Die subjektive Logik oder die Lehre vom Begriff.
//!
//! So far only its beginning: the concept as what substance, through reciprocity, has come to.
//! The doctrine itself is not written down yet.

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
}

gang! {
    /// Necessity does not become freedom by vanishing, but by its still inner identity being manifested.
    ErhobenZu ["Dritter Abschnitt, Drittes Kapitel, C. Die Wechselwirkung"]
    "Dieß ist der Begriff, das Reich der Subjektivität oder der Freiheit."
    fn die_nothwendigkeit_ist_zur_freiheit_erhoben_dieß_ist_der_begriff((Wechselwirkung, Substanz, AbsoluteNothwendigkeit)) -> Begriff;
}
