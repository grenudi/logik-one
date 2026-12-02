//! Erstes Buch, Zweiter Abschnitt: Die Größe (Quantität).
//!
//! So far only its beginning: quantity as what quality passes over into. The section itself is
//! not written down yet.

use crate::fuersichseyn::{Attraktion, EinesEins, Repulsion};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Quantity: being whose determinateness is posited as cancelled, a limit that is none.
    Quantität {
        name: "Quantität", heute: "Quantität", englisch: "quantity",
        ort: "Drittes Kapitel. Das Fürsichseyn",
        wortlaut: "die Qualität, die sich im Fürsichseyn auf ihre Spitze trieb, in Quantität übergeht."
    }
}

gang! {
    /// Repulsion and attraction sink together into a simple immediacy that is indifferent to its limit.
    HebtSichAufZu ["Drittes Kapitel, C. Repulsion und Attraktion, c. Die Beziehung der Repulsion und Attraktion"]
    "Seyn nach der Bestimmung, die es nunmehr erhalten, ist die Quantität."
    fn repulsion_und_attraktion_sinken_zusammen_in_die_quantität((EinesEins, Repulsion, Attraktion)) -> Quantität;
}
