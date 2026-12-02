//! Zweites Buch, Zweiter Abschnitt, Drittes Kapitel: Das wesentliche Verhältniß.
//!
//! The essential relation: two sides, each independent and each only in relation to the other.
//! Whole and parts; force and its expression; inner and outer - which are one identity, so that
//! what a thing is, it is wholly in its outwardness.
//!
//! The Anmerkungen (infinite divisibility; the immediate identity of inner and outer) are not
//! written down here.

use crate::erscheinung::{AnSichSeyendeWelt, ErscheinendeWelt, GesetzDerErscheinung};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// The essential relation: the truth of appearance.
    WesentlichesVerhältniß {
        name: "wesentliches Verhältniß", heute: "wesentliches Verhältnis", englisch: "the essential relation",
        ort: "Zweiter Abschnitt, Drittes Kapitel. Das wesentliche Verhältniß",
        wortlaut: "Die Wahrheit der Erscheinung ist das wesentliche Verhältniß."
    }
    /// The whole: the reflected unity; it consists of the parts and is nothing without them.
    Ganzes {
        name: "das Ganze", heute: "das Ganze", englisch: "the whole",
        ort: "Zweiter Abschnitt, Drittes Kapitel, A. Das Verhältniß des Ganzen und der Theile",
        wortlaut: "Das Ganze ist das Selbstständige, die Theile sind nur Momente dieser Einheit;"
    }
    /// The parts: the immediate, manifold existence; without a whole there are no parts.
    Theile {
        name: "die Theile", heute: "die Teile", englisch: "the parts",
        ort: "Zweiter Abschnitt, Drittes Kapitel, A. Das Verhältniß des Ganzen und der Theile",
        wortlaut: "ohne Ganzes giebt es keine Theile."
    }
    /// Force: the negative unity into which the contradiction of whole and parts has resolved itself; it is active.
    Kraft {
        name: "Kraft", heute: "Kraft", englisch: "force",
        ort: "Zweiter Abschnitt, Drittes Kapitel, B. Das Verhältniß der Kraft und ihrer Äußerung, a. Das Bedingtseyn der Kraft",
        wortlaut: "Die Kraft ist so der sich von sich selbst abstoßende Widerspruch; sie ist thätig;"
    }
    /// The expression of force: solicited by another force, and in that only its own doing.
    Äußerung {
        name: "Äußerung", heute: "Äußerung", englisch: "expression",
        ort: "Zweiter Abschnitt, Drittes Kapitel, B. Das Verhältniß der Kraft und ihrer Äußerung, b. Die Sollicitation der Kraft",
        wortlaut: "Die Äußerung ist Reaktion in dem Sinne, daß sie die Äußerlichkeit als ihr eigenes Moment setzt,"
    }
    /// The inner: the form of reflected immediacy, of essence.
    Inneres {
        name: "das Innere", heute: "das Innere", englisch: "the inner",
        ort: "Zweiter Abschnitt, Drittes Kapitel, C. Verhältniß des Äußern und Innern",
        wortlaut: "Das Innere ist als die Form der reflektirten Unmittelbarkeit oder des Wesens, gegen das Äußere als die Form des Seyns bestimmt,"
    }
    /// The outer: the form of immediacy reflected into another; what is only inner is for that very reason only outer.
    Äußeres {
        name: "das Äußere", heute: "das Äußere", englisch: "the outer",
        ort: "Zweiter Abschnitt, Drittes Kapitel, C. Verhältniß des Äußern und Innern",
        wortlaut: "das Äußere aber als die Form der in Anderes reflektirten Unmittelbarkeit, oder der Unwesentlichkeit."
    }
}

gang! {
    /// Each world continues itself in the other; the law is realised.
    WahrheitVon ["Zweiter Abschnitt, Zweites Kapitel, C. Auflösung der Erscheinung"]
    "So ist das Gesetz wesentliches Verhältniß."
    fn das_gesetz_ist_wesentliches_verhältniß((AnSichSeyendeWelt, ErscheinendeWelt, GesetzDerErscheinung)) -> WesentlichesVerhältniß;

    /// The whole is the independence that the world in and for itself was.
    IstZunächst ["Zweiter Abschnitt, Drittes Kapitel. Das wesentliche Verhältniß"]
    "Das wesentliche Verhältniß ist daher unmittelbar das Verhältniß des Ganzen und der Theile;"
    fn das_wesentliche_verhältniß_ist_unmittelbar_das_des_ganzen_und_der_theile((WesentlichesVerhältniß, AnSichSeyendeWelt)) -> Ganzes;

    /// The parts are the immediate existence that the appearing world was.
    SetztVoraus ["Zweiter Abschnitt, Drittes Kapitel, A. Das Verhältniß des Ganzen und der Theile"]
    "daß auch es nur ist, insofern es die Theile zur Voraussetzung hat."
    fn das_ganze_ist_nur_insofern_es_die_theile_zur_voraussetzung_hat((Ganzes, ErscheinendeWelt)) -> Theile;

    /// Held apart, whole and parts each destroy themselves: each has its independence in the other.
    WahrheitVon ["Zweiter Abschnitt, Drittes Kapitel, B. Das Verhältniß der Kraft und ihrer Äußerung"]
    "Die Kraft ist die negative Einheit, in welche sich der Widerspruch des Ganzen und der Theile aufgelöst hat, die Wahrheit jenes ersten Verhältnisses."
    fn die_wahrheit_des_ganzen_und_der_theile_ist_die_kraft((Ganzes, Theile)) -> Kraft;

    /// The force does not so much pass over as translate itself, and stays what it is.
    GehtÜberIn ["Zweiter Abschnitt, Drittes Kapitel, B. Das Verhältniß der Kraft und ihrer Äußerung"]
    "jene, die Kraft, geht in ihre Äußerung, über,"
    fn die_kraft_geht_in_ihre_äußerung_über(Kraft) -> Äußerung;

    /// The impulse that solicits it is its own soliciting.
    IdentitätVon ["Zweiter Abschnitt, Drittes Kapitel, B. Das Verhältniß der Kraft und ihrer Äußerung, c. Die Unendlichkeit der Kraft"]
    "oder die Kraft äußert dieß, daß ihre Äußerlichkeit identisch ist mit ihrer Innerlichkeit."
    fn die_kraft_äußert_daß_ihre_äußerlichkeit_identisch_ist_mit_ihrer_innerlichkeit((Kraft, Äußerung)) -> Inneres;

    /// Each is immediately its opposite.
    GehtÜberIn ["Zweiter Abschnitt, Drittes Kapitel, C. Verhältniß des Äußern und Innern"]
    "So ist das Innere unmittelbar nur das Äußere,"
    fn das_innere_ist_unmittelbar_nur_das_äußere((Inneres, Äußerung)) -> Äußeres;
}
