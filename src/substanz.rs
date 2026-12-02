//! Zweites Buch, Dritter Abschnitt, Drittes Kapitel: Das absolute Verhältniß.
//!
//! The absolute relation: substance and its accidents; substance as power, and so as cause; the
//! effect, in which alone a cause is a cause and in which it is extinguished; finite causality,
//! which runs back from cause to cause without end; the passive substance on which a cause
//! acts, and its reaction; and reciprocity, in which the endless running is bent round into
//! itself. There necessity is raised to freedom, and that is the concept.

use crate::wirklichkeit::AbsoluteNothwendigkeit;
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Substance: the last unity of essence and being; the being in all being.
    Substanz {
        name: "Substanz", heute: "Substanz", englisch: "substance",
        ort: "Dritter Abschnitt, Drittes Kapitel, A. Das Verhältniß der Substantialität",
        wortlaut: "Dieses Seyn ist die Substanz; als die letzte Einheit des Wesens und Seyns, ist sie das Seyn in allem Seyn;"
    }
    /// Accidentality: substance as shining totality; the accidents have no power over one another.
    Accidentalität {
        name: "Accidentalität", heute: "Akzidentalität", englisch: "accidentality",
        ort: "Dritter Abschnitt, Drittes Kapitel, A. Das Verhältniß der Substantialität",
        wortlaut: "Die Accidenzen als solche,—und es sind mehrere, indem die Mehrheit eine der Bestimmungen des Seyns ist,—haben keine Macht über einander."
    }
    /// Power: substance as what carries the possible over into actuality and leads the actual back into possibility.
    Macht {
        name: "Macht", heute: "Macht", englisch: "power",
        ort: "Dritter Abschnitt, Drittes Kapitel, A. Das Verhältniß der Substantialität",
        wortlaut: "als schaffende, durch die Möglichkeit, in die sie das Wirkliche zurückführt, als zerstörende Macht."
    }
    /// Cause: substance being for itself, the original over against the effect; it has its actuality only in its effect.
    Ursache {
        name: "Ursache", heute: "Ursache", englisch: "cause",
        ort: "Dritter Abschnitt, Drittes Kapitel, B. Das Kausalitäts-Verhältniß, a. Die formelle Kausalität",
        wortlaut: "Die Ursache ist das Ursprüngliche gegen die Wirkung."
    }
    /// Effect: the only-posited; it contains nothing that the cause does not contain.
    Wirkung {
        name: "Wirkung", heute: "Wirkung", englisch: "effect",
        ort: "Dritter Abschnitt, Drittes Kapitel, B. Das Kausalitäts-Verhältniß, a. Die formelle Kausalität",
        wortlaut: "Die Wirkung enthält daher überhaupt nichts, was nicht die Ursache enthält."
    }
    /// The finite substance: some thing that, among its many determinations, is in some respect also cause or effect.
    EndlicheSubstanz {
        name: "endliche Substanz", heute: "endliche Substanz", englisch: "the finite substance",
        ort: "Dritter Abschnitt, Drittes Kapitel, B. Das Kausalitäts-Verhältniß, b. Das bestimmte Kausalitätsverhältniß",
        wortlaut: "Aber dieses Ding ist nicht nur Substrat, sondern auch Substanz,"
    }
    /// The infinite regress from causes to causes, and the same progress from effects to effects.
    RegreßVonUrsachen {
        name: "unendlicher Regreß von Ursachen zu Ursachen", heute: "unendlicher Regress von Ursachen zu Ursachen",
        englisch: "the infinite regress of causes",
        ort: "Dritter Abschnitt, Drittes Kapitel, B. Das Kausalitäts-Verhältniß, b. Das bestimmte Kausalitätsverhältniß",
        wortlaut: "Diese Vereinigung der entgegengesetzten Bestimmungen als im seyenden Substrat macht den unendlichen Regreß von Ursachen zu Ursachen aus."
    }
    /// The passive substance: the immediate that is not also for itself; what a cause presupposes to act on.
    PassiveSubstanz {
        name: "passive Substanz", heute: "passive Substanz", englisch: "the passive substance",
        ort: "Dritter Abschnitt, Drittes Kapitel, B. Das Kausalitäts-Verhältniß, c. Wirkung und Gegenwirkung",
        wortlaut: "Passiv ist das Unmittelbare, oder Ansichseyende, das nicht auch für sich ist;"
    }
    /// Reaction: the passive substance, in being determined, goes together with itself and is itself cause.
    Gegenwirkung {
        name: "Gegenwirkung", heute: "Gegenwirkung", englisch: "reaction",
        ort: "Dritter Abschnitt, Drittes Kapitel, B. Das Kausalitäts-Verhältniß, c. Wirkung und Gegenwirkung",
        wortlaut: "Zweitens geht die Gegenwirkung gegen die erste wirkende Ursache."
    }
    /// Reciprocity: each is at once active and passive toward the other; in the effect the cause stands in relation to itself as cause.
    Wechselwirkung {
        name: "Wechselwirkung", heute: "Wechselwirkung", englisch: "reciprocity",
        ort: "Dritter Abschnitt, Drittes Kapitel, C. Die Wechselwirkung",
        wortlaut: "Die Wechselwirkung ist daher nur die Kausalität selbst;"
    }
}

gang! {
    /// The blind passing-over of necessity is the absolute's own exposition of itself.
    IstBestimmtZu ["Dritter Abschnitt, Zweites Kapitel, C. Absolute Nothwendigkeit"]
    "Diese Identität des Seyns in seiner Negation mit sich selbst, ist sie nun Substanz."
    fn die_identität_des_seyns_in_seiner_negation_mit_sich_ist_substanz(AbsoluteNothwendigkeit) -> Substanz;

    /// Being that is only posited being identical with itself.
    UnterschiedAn ["Dritter Abschnitt, Drittes Kapitel, A. Das Verhältniß der Substantialität"]
    "so ist es scheinende Totalität, die Accidentalität."
    fn die_substanz_als_scheinende_totalität_ist_die_accidentalität(Substanz) -> Accidentalität;

    /// Where one accident seems to have power over another, it is the power of the substance that holds both.
    EinheitVon ["Dritter Abschnitt, Drittes Kapitel, A. Das Verhältniß der Substantialität"]
    "ist die absolute Formeinheit der Accidentalität, die Substanz als die absolute Macht."
    fn der_wechsel_der_accidenzen_ist_die_substanz_als_absolute_macht((Substanz, Accidentalität)) -> Macht;

    /// Power reflected into itself: not only passing over but positing determinations and distinguishing them from itself.
    GehtÜberIn ["Dritter Abschnitt, Drittes Kapitel, A. Das Verhältniß der Substantialität"]
    "So geht das Substantialitäts-Verhältniß in das Kausalitäts-Verhältniß über."
    fn das_substantialitäts_verhältniß_geht_in_das_kausalitäts_verhältniß_über((Substanz, Macht)) -> Ursache;

    /// The accident posited as what it is: only a posited.
    IstGesetztAls ["Dritter Abschnitt, Drittes Kapitel, B. Das Kausalitäts-Verhältniß"]
    "Dieses ist somit überhaupt die aufgehobene Substantialität, das nur Gesetzte, die Wirkung;"
    fn die_aufgehobene_substantialität_das_nur_gesetzte_ist_die_wirkung((Ursache, Accidentalität)) -> Wirkung;

    /// One and the same content, once as cause and once as effect: the rain makes wet.
    ErlischtIn ["Dritter Abschnitt, Drittes Kapitel, B. Das Kausalitäts-Verhältniß, a. Die formelle Kausalität"]
    "Die Ursache erlischt in ihrer Wirkung;"
    fn die_ursache_erlischt_in_ihrer_wirkung((Ursache, Wirkung)) -> EndlicheSubstanz;

    /// A cause that is finite has its determinateness outside it, and so is itself an effect.
    VerfälltIn ["Dritter Abschnitt, Drittes Kapitel, B. Das Kausalitäts-Verhältniß, b. Das bestimmte Kausalitätsverhältniß"]
    "ihre Wirkung wieder von sich abstößt und so fort in das Schlecht-Unendliche."
    fn die_endliche_kausalität_läuft_in_den_schlecht_unendlichen_progreß_aus(EndlicheSubstanz) -> RegreßVonUrsachen;

    /// Causality presupposes itself; the substrate is now what it has set before itself.
    SetztVoraus ["Dritter Abschnitt, Drittes Kapitel, B. Das Kausalitäts-Verhältniß, c. Wirkung und Gegenwirkung"]
    "Das Substrat ist die passive Substanz, die sie sich vorausgesetzt hat."
    fn die_ursache_setzt_sich_die_passive_substanz_voraus((Ursache, EndlicheSubstanz)) -> PassiveSubstanz;

    /// Being posited by another and its own becoming are one and the same.
    IstBestimmtZu ["Dritter Abschnitt, Drittes Kapitel, B. Das Kausalitäts-Verhältniß, c. Wirkung und Gegenwirkung"]
    "Hierdurch, daß die passive Substanz nun selbst in Ursache verkehrt ist, wird erstlich die Wirkung in ihr aufgehoben; darin besteht ihre Gegenwirkung überhaupt."
    fn die_passive_substanz_ist_selbst_in_ursache_verkehrt((Ursache, PassiveSubstanz)) -> Gegenwirkung;

    /// The first cause gets its effect back as reaction and so comes on again as cause.
    WahrheitVon ["Dritter Abschnitt, Drittes Kapitel, B. Das Kausalitäts-Verhältniß, c. Wirkung und Gegenwirkung"]
    "wodurch das in der endlichen Kausalität in den schlecht-unendlichen Progreß auslaufende Wirken umgebogen, und zu einem in sich zurückkehrenden, einem unendlichen Wechselwirken wird."
    fn das_ins_unendliche_auslaufende_wirken_wird_zum_in_sich_zurückkehrenden_wechselwirken((Ursache, Gegenwirkung, RegreßVonUrsachen)) -> Wechselwirkung;
}
