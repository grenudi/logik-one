//! Zweites Buch: Das Wesen.
//!
//! So far only its beginning: essence as what being has determined itself to. The book itself is
//! not written down yet.

use crate::maass::{AbsoluteIndifferenz, UmgekehrtesVerhältnißDerFaktoren};
use crate::seyn::Seyn;
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Essence: being that is simple being with itself only through the cancelling of being.
    Wesen {
        name: "Wesen", heute: "Wesen", englisch: "essence",
        ort: "Zweites Buch. Das Wesen",
        wortlaut: "Die Wahrheit des Seyns ist das Wesen."
    }
}

gang! {
    /// Indifference is the contradiction on every side; its determinations are no longer things that are, but only posited.
    WahrheitVon ["Dritter Abschnitt, Drittes Kapitel, C. Übergang in das Wesen"]
    "so ist das Seyn zum Wesen bestimmt,"
    fn das_seyn_ist_zum_wesen_bestimmt((Seyn, AbsoluteIndifferenz, UmgekehrtesVerhältnißDerFaktoren)) -> Wesen;
}
