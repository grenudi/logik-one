//! Zweites Buch, Zweiter Abschnitt: Die Erscheinung.
//!
//! So far only its beginning: existence as what the matter itself steps forth into. The section
//! itself is not written down yet.

use crate::grund::{AbsolutUnbedingtes, Bedingung, Grund};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Existence: immediacy mediated by ground and condition, and identical with itself through the cancelling of that mediation.
    Existenz {
        name: "Existenz", heute: "Existenz", englisch: "existence",
        ort: "Erster Abschnitt, Drittes Kapitel, C. Die Bedingung, c. Hervorgang der Sache in die Existenz",
        wortlaut: "Wenn alle Bedingungen einer Sache vorhanden sind, so tritt sie in die Existenz."
    }
}

gang! {
    /// The matter does not stay behind as a ground beneath what it grounds: the ground vanishes in it.
    GehtÜberIn ["Erster Abschnitt, Drittes Kapitel, C. Die Bedingung, c. Hervorgang der Sache in die Existenz"]
    "Diese durch Grund und Bedingung vermittelte, und durch das Aufheben der Vermittelung mit sich identische Unmittelbarkeit ist die Existenz."
    fn die_sache_tritt_aus_dem_grunde_hervor_in_die_existenz((AbsolutUnbedingtes, Bedingung, Grund)) -> Existenz;
}
