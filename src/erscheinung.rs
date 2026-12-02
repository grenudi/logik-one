//! Zweites Buch, Zweiter Abschnitt, Zweites Kapitel: Die Erscheinung.
//!
//! Appearance: existence as essential - what has its subsistence in another. What stays the
//! same in the change of appearance is its law; the realm of laws becomes a world in and for
//! itself over against the appearing world, and is its inversion; in that opposition their
//! difference vanishes.

use crate::existenz::{DiesesDing, Existenz};
use crate::wesen::Schein;
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Appearance: existence as posited, not in and for itself - and that is its truth, not a lack.
    Erscheinung {
        name: "Erscheinung", heute: "Erscheinung", englisch: "appearance",
        ort: "Zweiter Abschnitt, Zweites Kapitel. Die Erscheinung",
        wortlaut: "oder die Existenz als wesentliche Existenz ist Erscheinung."
    }
    /// The law of appearance: what remains in its change; its restful image. It is present in appearance, not beyond it.
    GesetzDerErscheinung {
        name: "Gesetz der Erscheinung", heute: "Gesetz der Erscheinung", englisch: "the law of appearance",
        ort: "Zweiter Abschnitt, Zweites Kapitel, A. Das Gesetz der Erscheinung",
        wortlaut: "das Reich der Gesetze ist das ruhige Abbild der existirenden oder erscheinenden Welt."
    }
    /// The world in and for itself: the realm of laws once it holds the whole content of appearance, change included.
    AnSichSeyendeWelt {
        name: "an und für sich seyende Welt", heute: "an und für sich seiende Welt", englisch: "the world in and for itself",
        ort: "Zweiter Abschnitt, Zweites Kapitel, B. Die erscheinende und die an-sich-seynede Welt",
        wortlaut: "Diese an und für sich seyende Welt heißt auch die übersinnliche Welt;"
    }
    /// The appearing world: the world of otherness; the world in itself is its inversion.
    ErscheinendeWelt {
        name: "erscheinende Welt", heute: "erscheinende Welt", englisch: "the appearing world",
        ort: "Zweiter Abschnitt, Zweites Kapitel, B. Die erscheinende und die an-sich-seynede Welt",
        wortlaut: "daß die an und für sich seyende Welt die verkehrte der erscheinenden ist."
    }
}

gang! {
    /// The thing is the contradictory mediation of independent subsistence with itself through its opposite.
    EinheitVon ["Zweiter Abschnitt, Zweites Kapitel. Die Erscheinung"]
    "Die Erscheinung ist daher Einheit des Scheins und der Existenz."
    fn die_erscheinung_ist_einheit_des_scheins_und_der_existenz((Schein, Existenz, DiesesDing)) -> Erscheinung;

    /// The positedness of the one is the positedness of the other: one subsistence of both.
    GehtZurückIn ["Zweiter Abschnitt, Zweites Kapitel, A. Das Gesetz der Erscheinung"]
    "Die Existenz geht in das Gesetz als in ihren Grund zurück;"
    fn die_existenz_geht_in_das_gesetz_als_in_ihren_grund_zurück((Existenz, Erscheinung)) -> GesetzDerErscheinung;

    /// The law takes into itself the moment it lacked, the restless form of appearance.
    IstBestimmtZu ["Zweiter Abschnitt, Zweites Kapitel, B. Die erscheinende und die an-sich-seynede Welt"]
    "So ist die in sich reflektirte Erscheinung nun eine Welt, die sich als an und für sich seyende über der erscheinenden Welt aufthut."
    fn die_in_sich_reflektirte_erscheinung_ist_eine_an_und_für_sich_seyende_welt(GesetzDerErscheinung) -> AnSichSeyendeWelt;

    /// As the totality it is negative relation to itself.
    NegativeBeziehungAufSich ["Zweiter Abschnitt, Zweites Kapitel, B. Die erscheinende und die an-sich-seynede Welt"]
    "Sie enthält den Gegensatz, und stößt sich ab in sich als die wesentliche Welt, und in sich als die Welt des Andersseyns oder die Welt der Erscheinung."
    fn die_an_und_für_sich_seyende_welt_stößt_sich_ab_in_die_welt_der_erscheinung((AnSichSeyendeWelt, Erscheinung)) -> ErscheinendeWelt;
}
