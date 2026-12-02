//! Erstes Buch, Erster Abschnitt, Drittes Kapitel: Das Fürsichseyn.
//!
//! Being-for-itself: qualitative being completed. The one, which has nothing in it but the void;
//! the one repelling itself into many ones; the many going together into one; and repulsion and
//! attraction, each only through the other.

use crate::daseyn::{Idealität, WahrhaftUnendliches};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Being-for-itself: infinity collapsed into simple being; the other is in it only as cancelled.
    Fürsichseyn {
        name: "Fürsichseyn", heute: "Fürsichsein", englisch: "being-for-itself",
        ort: "Drittes Kapitel. Das Fürsichseyn",
        wortlaut: "Im Fürsichseyn ist das qualitative Seyn vollendet; es ist das unendliche Seyn."
    }
    /// Being-for-one: how the finite is in its unity with the infinite - as ideal, for one that is only itself.
    SeynFürEines {
        name: "Seyn-für-Eines", heute: "Sein-für-Eines", englisch: "being-for-one",
        ort: "Drittes Kapitel, A. Das Fürsichseyn als solches, b. Seyn-für-eines",
        wortlaut: "Dieß Moment drückt aus, wie das Endliche in seiner Einheit mit dem Unendlichen oder als Ideelles ist."
    }
    /// The one: being-for-itself as an immediate; incapable of becoming other, unalterable.
    Eins {
        name: "Eins", heute: "Eins", englisch: "the one",
        ort: "Drittes Kapitel, B. Eins und Vieles",
        wortlaut: "Das Eins ist die einfache Beziehung des Fürsichseyns auf sich selbst,"
    }
    /// The void: the nothing that is in the one, posited as outside it.
    Leeres {
        name: "das Leere", heute: "das Leere", englisch: "the void",
        ort: "Drittes Kapitel, B. Eins und Vieles, a. Das Eins an ihm selbst",
        wortlaut: "So dieß Nichts gesetzt, als in Einem ist das Nichts als Leeres."
    }
    /// Repulsion: the one's negative relation to itself, by which it sets many ones.
    Repulsion {
        name: "Repulsion", heute: "Repulsion", englisch: "repulsion",
        ort: "Drittes Kapitel, C. Repulsion und Attraktion, b. Das Eine Eins der Attraktion",
        wortlaut: "Die Repulsion ist die Selbstzersplitterung des Eins zunächst in Viele,"
    }
    /// The many ones: each the same as every other, their relation to one another no relation.
    VieleEins {
        name: "viele Eins", heute: "viele Eins", englisch: "the many ones",
        ort: "Drittes Kapitel, B. Eins und Vieles, c. Viele Eins. Repulsion",
        wortlaut: "Die Vielheit der Eins ist die Unendlichkeit, als unbefangen sich hervorbringender Widerspruch."
    }
    /// Attraction: the many ones positing themselves into one.
    Attraktion {
        name: "Attraktion", heute: "Attraktion", englisch: "attraction",
        ort: "Drittes Kapitel, C. Repulsion und Attraktion, a. Ausschließen des Eins",
        wortlaut: "Dieß sich in-Ein-Eines-setzen der vielen Eins ist die Attraktion."
    }
    /// The one one of attraction: ideality realised in the one, holding the many in it.
    EinesEins {
        name: "das Eine Eins", heute: "das Eine Eins", englisch: "the one one",
        ort: "Drittes Kapitel, C. Repulsion und Attraktion, b. Das Eine Eins der Attraktion",
        wortlaut: "Das Eine Eins aber ist die realisirte, an dem Eins gesetzte Idealität;"
    }
}

gang! {
    /// The return into itself, as negation relating to itself, is determinate being of a new kind.
    GehtÜberIn ["Zweites Kapitel, C. Die Unendlichkeit, Der Übergang"]
    "ist sie das Daseyn, welches Fürsichseyn genannt wird."
    fn die_sich_auf_sich_beziehende_negation_ist_das_fürsichseyn((WahrhaftUnendliches, Idealität)) -> Fürsichseyn;

    /// Determinate being is kept in being-for-itself, bent back into its unity.
    MomentVon ["Drittes Kapitel, A. Das Fürsichseyn als solches, a. Daseyn und Fürsichseyn"]
    "das Moment des Daseyns ist im Fürsichseyn als Seyn-für-Eines vorhanden."
    fn das_moment_des_daseyns_im_fürsichseyn_ist_seyn_für_eines(Fürsichseyn) -> SeynFürEines;

    /// The two moments sink together into an immediacy: the wholly abstract limit of itself.
    HebtSichAufZu ["Drittes Kapitel, A. Das Fürsichseyn als solches, c. Eins"]
    "die ganz abstrakte Grenze seiner selbst,—das Eins."
    fn die_momente_des_fürsichseyns_sinken_zusammen_in_das_eins((Fürsichseyn, SeynFürEines)) -> Eins;

    /// There is nothing in the one; that nothing, posited, is the void.
    BestimmtheitVon ["Drittes Kapitel, B. Eins und Vieles, a. Das Eins an ihm selbst"]
    "Das Leere ist so die Qualität des Eins in seiner Unmittelbarkeit."
    fn die_qualität_des_eins_in_seiner_unmittelbarkeit_ist_das_leere(Eins) -> Leeres;

    /// The one, relating negatively to itself, pushes itself off from itself.
    NegativeBeziehungAufSich ["Drittes Kapitel, B. Eins und Vieles, c. Viele Eins. Repulsion"]
    "Die negative Beziehung des Eins auf sich ist Repulsion."
    fn die_negative_beziehung_des_eins_auf_sich_ist_repulsion(Eins) -> Repulsion;

    /// What the one relates to in the void is not an indeterminate other but again a one.
    GehtÜberIn ["Drittes Kapitel, B. Eins und Vieles, c. Viele Eins. Repulsion"]
    "Das Eins ist somit Werden zu vielen Eins."
    fn das_eins_ist_werden_zu_vielen_eins((Eins, Leeres, Repulsion)) -> VieleEins;

    /// The ones that exclude one another are all the same; their excluding is a going-together.
    GehtÜberIn ["Drittes Kapitel, C. Repulsion und Attraktion, b. Das Eine Eins der Attraktion"]
    "Die Repulsion geht in Attraktion über, die vielen Eins in Ein Eins."
    fn die_repulsion_geht_in_attraktion_über((Repulsion, VieleEins)) -> Attraktion;

    /// Attraction does not swallow the many into a point: it holds repulsion in it.
    EinheitVon ["Drittes Kapitel, C. Repulsion und Attraktion, b. Das Eine Eins der Attraktion"]
    "Es ist so in ihm Einheit der Repulsion und Attraktion überhaupt."
    fn repulsion_und_attraktion_haben_ihre_einheit_im_einen_eins((Repulsion, Attraktion)) -> EinesEins;
}
