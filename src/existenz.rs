//! Zweites Buch, Zweiter Abschnitt, Erstes Kapitel: Die Existenz.
//!
//! Existence: essence gone forth into immediacy. The thing; the thing in itself, which has its
//! variety only in the regard another takes of it; the property, a way of behaving toward
//! others; properties made independent as matters; and "this" thing, which is then only their
//! "also" - a collection that dissolves.
//!
//! The Anmerkungen (the thing in itself of transcendental idealism, the porosity of matters)
//! are not written down here.

use crate::grund::{AbsolutUnbedingtes, Bedingung, Grund};
use crate::wesen::ÄußereReflexion;
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Existence: immediacy mediated by ground and condition, and identical with itself through the cancelling of that mediation.
    Existenz {
        name: "Existenz", heute: "Existenz", englisch: "existence",
        ort: "Erster Abschnitt, Drittes Kapitel, C. Die Bedingung, c. Hervorgang der Sache in die Existenz",
        wortlaut: "Wenn alle Bedingungen einer Sache vorhanden sind, so tritt sie in die Existenz."
    }
    /// The thing: an existing something - an immediacy that has come about through mediation reflected into itself.
    Ding {
        name: "Ding", heute: "Ding", englisch: "the thing",
        ort: "Zweiter Abschnitt, Erstes Kapitel, A. Das Ding und seine Eigenschaften",
        wortlaut: "Das existirende Etwas ist aber unterschieden von dem seyenden Etwas."
    }
    /// The thing in itself: the existent as the essential immediate; it has no variety of its own, only what another's regard gives it.
    DingAnSich {
        name: "Ding-an-sich", heute: "Ding an sich", englisch: "the thing in itself",
        ort: "Zweiter Abschnitt, Erstes Kapitel, A. Das Ding und seine Eigenschaften, a. Ding an sich und Existenz",
        wortlaut: "Das Ding an sich ist das Existirende als das durch die aufgehobene Vermittelung vorhandene, wesentliche Unmittelbare."
    }
    /// The property: the thing's own determinateness, present only as a way of behaving toward one another.
    Eigenschaft {
        name: "Eigenschaft", heute: "Eigenschaft", englisch: "the property",
        ort: "Zweiter Abschnitt, Erstes Kapitel, A. Das Ding und seine Eigenschaften, b. Die Eigenschaft",
        wortlaut: "die Eigenschaft ist nur vorhanden als eine Weise des Verhaltens zu einander;"
    }
    /// The independent matters: the properties as what really subsists; they continue beyond this thing into others.
    SelbstständigeMaterien {
        name: "selbstständige Materien", heute: "selbständige Materien", englisch: "the independent matters",
        ort: "Zweiter Abschnitt, Erstes Kapitel, B. Das Bestehen des Dings aus Materien",
        wortlaut: "Das Ding besteht aus selbstständigen Materien, die gegen ihre Beziehung im Dinge gleichgültig sind."
    }
    /// This thing: fully determinate, and that determinateness external - a mere collection, the "also" of its matters.
    DiesesDing {
        name: "dieses Ding", heute: "dieses Ding", englisch: "this thing",
        ort: "Zweiter Abschnitt, Erstes Kapitel, B. Das Bestehen des Dings aus Materien",
        wortlaut: "Das Diese macht also so die vollkommene Bestimmtheit des Dinges aus, daß sie zugleich eine äußerliche ist."
    }
}

gang! {
    /// The matter does not stay behind as a ground beneath what it grounds: the ground vanishes in it.
    GehtÜberIn ["Erster Abschnitt, Drittes Kapitel, C. Die Bedingung, c. Hervorgang der Sache in die Existenz"]
    "Diese durch Grund und Bedingung vermittelte, und durch das Aufheben der Vermittelung mit sich identische Unmittelbarkeit ist die Existenz."
    fn die_sache_tritt_aus_dem_grunde_hervor_in_die_existenz((AbsolutUnbedingtes, Bedingung, Grund)) -> Existenz;

    /// Existence is negative unity and being-within-itself.
    IstBestimmtZu ["Zweiter Abschnitt, Erstes Kapitel, A. Das Ding und seine Eigenschaften"]
    "So ist das existirende Etwas ein Ding."
    fn das_existirende_etwas_ist_ein_ding(Existenz) -> Ding;

    /// Not a passing-over but an analysis: existence contains this distinction in its moment of mediation.
    UnterschiedAn ["Zweiter Abschnitt, Erstes Kapitel, A. Das Ding und seine Eigenschaften"]
    "den Unterschied von Ding-an-sich, und von äußerlicher Existenz."
    fn die_existenz_enthält_den_unterschied_von_ding_an_sich_und_äußerlicher_existenz((Existenz, Ding)) -> DingAnSich;

    /// Two things in themselves with no determinateness against each other fall into one: the relation to other is its own relation to itself.
    BestimmtheitVon ["Zweiter Abschnitt, Erstes Kapitel, A. Das Ding und seine Eigenschaften, a. Ding an sich und Existenz"]
    "Diese Bestimmtheit des Dings-an-sich ist die Eigenschaft des Dings."
    fn die_bestimmtheit_des_dings_an_sich_ist_die_eigenschaft((DingAnSich, ÄußereReflexion)) -> Eigenschaft;

    /// A thing is this thing only by its properties; without them it is an unessential compass - a book, each leaf, each scrap of a leaf.
    GehtÜberIn ["Zweiter Abschnitt, Erstes Kapitel, B. Das Bestehen des Dings aus Materien"]
    "Der Übergang der Eigenschaft in eine Materie oder in einen selbstständigen Stoff"
    fn die_eigenschaft_geht_über_in_selbstständige_materien((Ding, Eigenschaft)) -> SelbstständigeMaterien;

    /// To have this connection - to have no connection - is all that makes the thing.
    IstBestimmtZu ["Zweiter Abschnitt, Erstes Kapitel, B. Das Bestehen des Dings aus Materien"]
    "Das Ding als dieses ist diese ihre bloß quantitative Beziehung, eine bloße Sammlung, das Auch derselben."
    fn das_ding_als_dieses_ist_das_auch_seiner_materien((Ding, SelbstständigeMaterien)) -> DiesesDing;
}
