//! Zweites Buch, Erster Abschnitt, Drittes Kapitel: Der Grund.
//!
//! Ground: essence as that from which a thing is posited. Ground and grounded; form over
//! against essence, matter and content; the formal ground, which only says the same thing
//! twice; the real ground, which says another thing and then cannot say why this one is the
//! ground; the complete ground; the condition a ground presupposes; and the unconditioned, the
//! matter itself, which steps into existence when all its conditions are there.
//!
//! The Anmerkungen (the principle of sufficient reason, formal and real explanation from
//! grounds) are not written down here.

use crate::wesen::Wesen;
use crate::wesenheiten::{Negatives, Positives, Widerspruch};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Ground: essence as the unity of the positive and the negative; the real mediation of essence with itself.
    Grund {
        name: "Grund", heute: "Grund", englisch: "ground",
        ort: "Erster Abschnitt, Drittes Kapitel. Der Grund",
        wortlaut: "Das Wesen bestimmt sich selbst als Grund."
    }
    /// The grounded: the immediate that is not in and for itself; positedness as positedness.
    Begründetes {
        name: "das Begründete", heute: "das Begründete", englisch: "the grounded",
        ort: "Erster Abschnitt, Drittes Kapitel, A. Der absolute Grund, a. Form und Wesen",
        wortlaut: "Zweitens ist sie das Begründete, das Unmittelbare, das aber nicht an und für sich ist, das Gesetztseyn als Gesetztseyn."
    }
    /// Form: everything determinate, as posited and so distinct from that whose form it is.
    Form {
        name: "Form", heute: "Form", englisch: "form",
        ort: "Erster Abschnitt, Drittes Kapitel, A. Der absolute Grund, a. Form und Wesen",
        wortlaut: "Die Form ist daher das vollendete Ganze der Reflexion;"
    }
    /// Matter: essence as the formless identity, the other of form; what is left when all form is abstracted from.
    Materie {
        name: "Materie", heute: "Materie", englisch: "matter",
        ort: "Erster Abschnitt, Drittes Kapitel, A. Der absolute Grund, b. Form und Materie",
        wortlaut: "Die Materie ist also die einfache unterschiedslose Identität, welche das Wesen ist, mit der Bestimmung das Andere der Form zu seyn."
    }
    /// Content: the unity of form and matter, as their determinate basis.
    Inhalt {
        name: "Inhalt", heute: "Inhalt", englisch: "content",
        ort: "Erster Abschnitt, Drittes Kapitel, A. Der absolute Grund, c. Form und Inhalt",
        wortlaut: "Der Inhalt hat erstlich eine Form und eine Materie, die ihm angehören und wesentlich sind; er ist ihre Einheit."
    }
    /// The formal ground: one and the same content, once as ground and once as grounded.
    FormellerGrund {
        name: "formeller Grund", heute: "formeller Grund", englisch: "the formal ground",
        ort: "Erster Abschnitt, Drittes Kapitel, B. Der bestimmte Grund, a. Der formelle Grund",
        wortlaut: "es ist nichts im Grunde, was nicht im Begründeten ist, so wie nichts im Begründeten, was nicht im Grunde ist."
    }
    /// The real ground: ground and grounded have different content - and which is the ground no longer lies in the content.
    RealerGrund {
        name: "realer Grund", heute: "realer Grund", englisch: "the real ground",
        ort: "Erster Abschnitt, Drittes Kapitel, B. Der bestimmte Grund, b. Der reale Grund",
        wortlaut: "Darin nun, daß Grund und Begründetes einen verschiedenen Inhalt haben, hat die Grundbeziehung aufgehört, eine formale zu seyn;"
    }
    /// The complete ground: the real ground gone back into its own ground, so that the formal one is restored in it.
    VollständigerGrund {
        name: "vollständiger Grund", heute: "vollständiger Grund", englisch: "the complete ground",
        ort: "Erster Abschnitt, Drittes Kapitel, B. Der bestimmte Grund, c. Der vollständige Grund",
        wortlaut: "Dadurch daß der reale Grund selbst in seinen Grund zurückgegangen ist, stellt sich an ihm die Identität des Grundes und Begründeten, oder der formelle Grund wieder her."
    }
    /// The condition: an immediate, manifold Daseyn that a ground presupposes; indifferent to being a condition.
    Bedingung {
        name: "Bedingung", heute: "Bedingung", englisch: "the condition",
        ort: "Erster Abschnitt, Drittes Kapitel, C. Die Bedingung, a. Das relativ Unbedingte",
        wortlaut: "Die Bedingung ist also erstens ein unmittelbares, mannigfaltiges Daseyn."
    }
    /// The absolutely unconditioned, the matter itself: the one content and unity of form of condition and ground.
    AbsolutUnbedingtes {
        name: "das absolut Unbedingte", heute: "das absolut Unbedingte", englisch: "the absolutely unconditioned",
        ort: "Erster Abschnitt, Drittes Kapitel, C. Die Bedingung, c. Hervorgang der Sache in die Existenz",
        wortlaut: "Das absolut Unbedingte ist der absolute mit seiner Bedingung identische Grund;"
    }
}

gang! {
    /// The opposed, each cancelling itself and making itself its other, go to the ground - and in that go together with themselves.
    GehtZurückIn ["Erster Abschnitt, Zweites Kapitel, C. Der Widerspruch"]
    "Der aufgelöste Widerspruch ist also der Grund, das Wesen als Einheit des Positiven und Negativen."
    fn der_aufgelöste_widerspruch_ist_der_grund((Widerspruch, Positives, Negatives)) -> Grund;

    /// Essence as ground is the not-posited over against positedness.
    UnterschiedAn ["Erster Abschnitt, Drittes Kapitel, A. Der absolute Grund, a. Form und Wesen"]
    "Die Bestimmtheit des Wesens als Grund wird hiermit die gedoppelte, des Grundes und des Begründeten."
    fn die_bestimmtheit_des_wesens_als_grund_ist_die_gedoppelte_des_grundes_und_des_begründeten(Grund) -> Begründetes;

    /// The determinations have a subsistence, and that subsistence is itself posited.
    BestimmtheitVon ["Erster Abschnitt, Drittes Kapitel, A. Der absolute Grund, a. Form und Wesen"]
    "und machen die Form aus gegen das Wesen."
    fn grund_und_begründetes_machen_die_form_aus_gegen_das_wesen((Grund, Begründetes)) -> Form;

    /// The form presupposes its own identity as an other.
    IstBestimmtZu ["Erster Abschnitt, Drittes Kapitel, A. Der absolute Grund, b. Form und Materie"]
    "Das Wesen wird zur Materie, indem seine Reflexion sich bestimmt, zu demselben als zu dem formlosen Unbestimmten sich zu verhalten."
    fn das_wesen_wird_zur_materie((Wesen, Form)) -> Materie;

    /// Matter must be formed and form must materialise itself; neither has truth apart from the other.
    EinheitVon ["Erster Abschnitt, Drittes Kapitel, A. Der absolute Grund, b. Form und Materie"]
    "Sie ist daher die Einheit der Form und der Materie, als ihre Grundlage,"
    fn die_einheit_der_form_und_der_materie_ist_der_inhalt((Form, Materie)) -> Inhalt;

    /// Asking for a ground, one wants to see the same determination twice.
    IstZunächst ["Erster Abschnitt, Drittes Kapitel, B. Der bestimmte Grund, a. Der formelle Grund"]
    "es ist der bestimmte Grund erst in seiner reinen Form, der formelle Grund, vorhanden."
    fn der_bestimmte_grund_in_seiner_reinen_form_ist_der_formelle_grund((Grund, Inhalt)) -> FormellerGrund;

    /// The moments of the form reflect themselves into themselves and are each a content of its own.
    GehtÜberIn ["Erster Abschnitt, Drittes Kapitel, B. Der bestimmte Grund, c. Der vollständige Grund"]
    "Der formelle Grund geht in den realen über,"
    fn der_formelle_grund_geht_in_den_realen_über(FormellerGrund) -> RealerGrund;

    /// The real ground is itself a grounded that has another ground.
    EinheitVon ["Erster Abschnitt, Drittes Kapitel, B. Der bestimmte Grund, c. Der vollständige Grund"]
    "Die entstandene Grundbeziehung ist darum die vollständige, die den formellen und realen Grund zugleich in sich enthält"
    fn die_vollständige_grundbeziehung_enthält_den_formellen_und_realen_grund((FormellerGrund, RealerGrund)) -> VollständigerGrund;

    /// A thing is not through its condition; its condition is not its ground.
    SetztVoraus ["Erster Abschnitt, Drittes Kapitel, C. Die Bedingung, a. Das relativ Unbedingte"]
    "Das Unmittelbare, auf das der Grund sich als auf seine wesentliche Voraussetzung bezieht, ist die Bedingung;"
    fn der_grund_setzt_eine_bedingung_voraus(VollständigerGrund) -> Bedingung;

    /// Condition and ground presuppose each other; that is, they presuppose their one identity.
    EinheitVon ["Erster Abschnitt, Drittes Kapitel, C. Die Bedingung, b. Das absolute Unbedingte"]
    "Diese, der eine Inhalt und Formeinheit beider, ist das wahrhaft Unbedingte; die Sache an sich selbst."
    fn bedingung_und_grund_haben_ihre_einheit_im_wahrhaft_unbedingten((Bedingung, VollständigerGrund)) -> AbsolutUnbedingtes;
}
