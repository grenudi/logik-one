//! Erstes Buch. Die Lehre vom Seyn. Erster Abschnitt: Bestimmtheit (Qualität). Erstes Kapitel: Seyn.
//!
//! The beginning: pure being, which is nothing; nothing, which is the same as being; and their
//! truth, becoming, with its two directions.

use crate::idee::{AbsoluteIdee, Methode};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Pure being, without any further determination: the beginning of the science.
    Seyn {
        name: "Seyn", heute: "Sein", englisch: "being",
        ort: "Erstes Buch, Erster Abschnitt, Erstes Kapitel, A. Seyn",
        wortlaut: "Seyn, reines Seyn,—ohne alle weitere Bestimmung."
    }
    /// Pure nothing: complete emptiness, and so the same as pure being.
    Nichts {
        name: "Nichts", heute: "Nichts", englisch: "nothing",
        ort: "Erstes Kapitel, B. Nichts",
        wortlaut: "Nichts, das reine Nichts; es ist einfache Gleichheit mit sich selbst, vollkommene Leerheit, Bestimmungs- und Inhaltslosigkeit;"
    }
    /// Becoming: the movement in which being and nothing each vanish at once into the other.
    Werden {
        name: "Werden", heute: "Werden", englisch: "becoming",
        ort: "Erstes Kapitel, C. Werden, 1. Einheit des Seyns und Nichts",
        wortlaut: "eine Bewegung, worin beide unterschieden sind, aber durch einen Unterschied, der sich eben so unmittelbar aufgelöst hat."
    }
    /// Coming-to-be: becoming as beginning from nothing, which passes over into being.
    Entstehen {
        name: "Entstehen", heute: "Entstehen", englisch: "coming-to-be",
        ort: "Erstes Kapitel, C. Werden, 2. Momente des Werdens",
        wortlaut: "in der einen ist das Nichts als unmittelbar, d. i. sie ist anfangend vom Nichts, das sich auf das Seyn bezieht, das heißt, in dasselbe übergeht,"
    }
    /// Ceasing-to-be: becoming as beginning from being, which passes over into nothing.
    Vergehen {
        name: "Vergehen", heute: "Vergehen", englisch: "ceasing-to-be",
        ort: "Erstes Kapitel, C. Werden, 2. Momente des Werdens",
        wortlaut: "in der anderen ist das Seyn als unmittelbar d. i. sie ist anfangend vom Seyn, das in das Nichts übergeht,—Entstehen und Vergehen."
    }
}

impl Seyn {
    /// The beginning. Nothing comes before it, so this is the one notion that is simply taken up;
    /// every other is reached from it.
    ///
    /// > Womit muß der Anfang der Wissenschaft gemacht werden?
    pub fn anfang() -> Seyn {
        Seyn(())
    }
}

gang! {
    /// Pure being, held fast in its indeterminateness, turns out to be nothing.
    IstÜbergegangenIn ["Erstes Kapitel, A. Seyn"]
    "Das Seyn, das unbestimmte Unmittelbare ist in der That Nichts, und nicht mehr noch weniger als Nichts."
    fn das_seyn_das_unbestimmte_unmittelbare_ist_in_der_that_nichts(Seyn) -> Nichts;

    /// And nothing, thought purely, is the same emptiness that pure being is.
    IstÜbergegangenIn ["Erstes Kapitel, B. Nichts"]
    "Nichts ist somit dieselbe Bestimmung oder vielmehr Bestimmungslosigkeit, und damit überhaupt dasselbe, was das reine Seyn ist."
    fn das_nichts_ist_dasselbe_was_das_reine_seyn_ist(Nichts) -> Seyn;

    /// The truth of the two is neither of them but the vanishing of each into the other.
    WahrheitVon ["Erstes Kapitel, C. Werden, 1. Einheit des Seyns und Nichts"]
    "Ihre Wahrheit ist also diese Bewegung des unmittelbaren Verschwindens des einen in dem andern; das Werden;"
    fn die_wahrheit_des_seyns_und_des_nichts_ist_das_werden((Seyn, Nichts)) -> Werden;

    /// Becoming, taken from the side of being: being passes over into nothing.
    MomentVon ["Erstes Kapitel, C. Werden, 2. Momente des Werdens"]
    "Die eine ist Vergehen; Seyn geht in Nichts über,"
    fn das_werden_vom_seyn_anfangend_ist_vergehen(Werden) -> Vergehen;

    /// Becoming, taken from the side of nothing: nothing passes over into being.
    MomentVon ["Erstes Kapitel, C. Werden, 2. Momente des Werdens"]
    "Dieß Entstehen ist die andere Richtung; Nichts geht in Seyn über,"
    fn das_werden_vom_nichts_anfangend_ist_entstehen(Werden) -> Entstehen;

    /// The end winds back into the beginning: pure being, now as fulfilled being, the concept that comprehends itself.
    GehtZurückIn ["Zweiter Theil, Dritter Abschnitt, Drittes Kapitel. Die absolute Idee"]
    "So ist denn auch die Logik in der absoluten Idee zu dieser einfachen Einheit zurückgegangen, welche ihr Anfang ist;"
    fn die_logik_ist_in_der_absoluten_idee_zu_ihrem_anfang_zurückgegangen((AbsoluteIdee, Methode)) -> Seyn;
}
