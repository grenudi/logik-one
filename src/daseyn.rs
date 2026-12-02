//! Erstes Buch, Erster Abschnitt, Zweites Kapitel: Das Daseyn. A. Daseyn als solches. B. Die Endlichkeit. C. Die Unendlichkeit.
//!
//! From determinate being through quality to something; something and an other, with what a
//! thing is in itself and what it is for another; its determination, its constitution and its
//! limit; the finite, with its barrier and its ought; the infinite - first as the bad infinite that
//! alternates with the finite without end, then as the true infinite in which both are moments.

use crate::seyn::{Entstehen, Vergehen, Werden};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Determinate being: the simple oneness of being and nothing, in the form of something immediate.
    Daseyn {
        name: "Daseyn", heute: "Dasein", englisch: "determinate being",
        ort: "Zweites Kapitel, A. Daseyn als solches, a. Daseyn überhaupt",
        wortlaut: "Das Daseyn ist das einfache Einsseyn des Seyns und Nichts."
    }
    /// Quality: determinateness taken by itself, as a determinateness that simply is.
    Qualität {
        name: "Qualität", heute: "Qualität", englisch: "quality",
        ort: "Zweites Kapitel, A. Daseyn als solches, b. Qualität",
        wortlaut: "Die Bestimmtheit so für sich isolirt, als seyende Bestimmtheit, ist die Qualität;"
    }
    /// Reality: quality with the accent on its being.
    Realität {
        name: "Realität", heute: "Realität", englisch: "reality",
        ort: "Zweites Kapitel, A. Daseyn als solches, b. Qualität",
        wortlaut: "Die Qualität, so daß sie unterschieden als seyende gelte, ist die Realität;"
    }
    /// Negation: quality as burdened with a denial - also a quality, later limit and barrier.
    Negation {
        name: "Negation", heute: "Negation", englisch: "negation",
        ort: "Zweites Kapitel, A. Daseyn als solches, b. Qualität",
        wortlaut: "sie als mit einer Verneinung behaftet, Negation überhaupt, gleichfalls eine Qualität,"
    }
    /// Something: determinate being returned into itself through the cancelling of that difference.
    Etwas {
        name: "Etwas", heute: "Etwas", englisch: "something",
        ort: "Zweites Kapitel, A. Daseyn als solches, c. Etwas",
        wortlaut: "so ist es Insichseyn; das Daseyn ist Daseyendes, Etwas."
    }
    /// An other: a second something, determined as the negative of the first.
    Anderes {
        name: "Anderes", heute: "Anderes", englisch: "an other",
        ort: "Zweites Kapitel, B. Die Endlichkeit, a. Etwas und ein Anderes",
        wortlaut: "Etwas und Anderes sind beide erstens Daseyende oder Etwas."
    }
    /// Alteration: becoming grown concrete, a passing-over whose moments are themselves somethings.
    Veränderung {
        name: "Veränderung", heute: "Veränderung", englisch: "alteration",
        ort: "Zweites Kapitel, A. Daseyn als solches, c. Etwas",
        wortlaut: "ein bereits konkret gewordenes Werden."
    }
    /// Being-for-other: the otherness contained in something and yet held apart from it.
    SeynFürAnderes {
        name: "Seyn-für-Anderes", heute: "Sein-für-Anderes", englisch: "being-for-other",
        ort: "Zweites Kapitel, B. Die Endlichkeit, a. Etwas und ein Anderes, 2.",
        wortlaut: "Das Andersseyn ist zugleich in ihm enthalten, und zugleich noch davon getrennt; es ist Seyn-für-Anderes."
    }
    /// Being-in-itself: something's relation to itself, over against its relation to an other.
    Ansichseyn {
        name: "Ansichseyn", heute: "Ansichsein", englisch: "being-in-itself",
        ort: "Zweites Kapitel, B. Die Endlichkeit, a. Etwas und ein Anderes, 2.",
        wortlaut: "als Beziehung auf sich gegen seine Beziehung auf Anderes, als Gleichheit mit sich gegen seine Ungleichheit. Ein solches Seyn ist Ansichseyn."
    }
    /// Determination: what something is in itself and also holds to in its dealings with others.
    Bestimmung {
        name: "Bestimmung", heute: "Bestimmung", englisch: "determination",
        ort: "Zweites Kapitel, B. Die Endlichkeit, b. Bestimmung, Beschaffenheit und Grenze, 1.",
        wortlaut: "Die Bestimmung enthält dieß, daß was Etwas an sich ist, auch an ihm sey."
    }
    /// Constitution: what something has on it through outside influence, not belonging to its in-itself.
    Beschaffenheit {
        name: "Beschaffenheit", heute: "Beschaffenheit", englisch: "constitution",
        ort: "Zweites Kapitel, B. Die Endlichkeit, b. Bestimmung, Beschaffenheit und Grenze, 2.",
        wortlaut: "So oder anders beschaffen, ist Etwas als in äußerem Einfluß und Verhältnissen begriffen."
    }
    /// Limit: the one determinateness through which something is what it is and where it ends.
    Grenze {
        name: "Grenze", heute: "Grenze", englisch: "limit",
        ort: "Zweites Kapitel, B. Die Endlichkeit, b. Bestimmung, Beschaffenheit und Grenze, 3.",
        wortlaut: "dieses ist durch sie das, was es ist, hat in ihr seine Qualität."
    }
    /// The finite: something whose own limit drives it beyond itself; its being is to end.
    Endliches {
        name: "das Endliche", heute: "das Endliche", englisch: "the finite",
        ort: "Zweites Kapitel, B. Die Endlichkeit, c. Die Endlichkeit",
        wortlaut: "Sie sind, aber die Wahrheit dieses Seyns ist ihr Ende."
    }
    /// Barrier: something's own limit, posited as a negative that is at the same time essential to it.
    Schranke {
        name: "Schranke", heute: "Schranke", englisch: "barrier",
        ort: "Zweites Kapitel, B. Die Endlichkeit, c. Die Endlichkeit, 2. Die Schranke und das Sollen",
        wortlaut: "ist nicht nur Grenze als solche, sondern Schranke."
    }
    /// The ought: something's in-itself as the negative relation to its own limit.
    Sollen {
        name: "Sollen", heute: "Sollen", englisch: "the ought",
        ort: "Zweites Kapitel, B. Die Endlichkeit, c. Die Endlichkeit, 2. Die Schranke und das Sollen",
        wortlaut: "Was seyn soll, ist und ist zugleich nicht."
    }
    /// The infinite: the other of the finite, as the finite's own going-together with itself.
    Unendliches {
        name: "das Unendliche", heute: "das Unendliche", englisch: "the infinite",
        ort: "Zweites Kapitel, B. Die Endlichkeit, c. Die Endlichkeit, 3. Übergang des Endlichen in das Unendliche",
        wortlaut: "Diese Identität mit sich, die Negation der Negation, ist affirmatives Seyn, so das Andere des Endlichen,"
    }
    /// The bad infinite: the infinite set over against the finite as its other, and so itself finite.
    SchlechtUnendliches {
        name: "das Schlecht-Unendliche", heute: "das Schlecht-Unendliche", englisch: "the bad infinite",
        ort: "Zweites Kapitel, C. Die Unendlichkeit, b. Wechselbestimmung des Endlichen und Unendlichen",
        wortlaut: "Nur das Schlecht-Unendliche ist das Jenseits, weil es nur die Negation des als real gesetzten Endlichen ist,"
    }
    /// Reciprocal determination: each is what it is only in relation to the other.
    Wechselbestimmung {
        name: "Wechselbestimmung", heute: "Wechselbestimmung", englisch: "reciprocal determination",
        ort: "Zweites Kapitel, C. Die Unendlichkeit, b. Wechselbestimmung des Endlichen und Unendlichen",
        wortlaut: "das Endliche ist endlich nur in der Beziehung auf das Sollen oder auf das Unendliche, und das Unendliche ist nur unendlich in Beziehung auf das Endliche."
    }
    /// The progress to infinity: the contradiction not resolved but only ever stated again.
    UnendlicherProgreß {
        name: "der Progreß ins Unendliche", heute: "der Progress ins Unendliche", englisch: "the progress to infinity",
        ort: "Zweites Kapitel, C. Die Unendlichkeit, b. Wechselbestimmung des Endlichen und Unendlichen",
        wortlaut: "Dieser Progreß ist daher der Widerspruch, der nicht aufgelöst ist, sondern immer nur als vorhanden ausgesprochen wird."
    }
    /// The true infinite: the process in which finite and bad infinite are both only moments; a circle, not a line.
    WahrhaftUnendliches {
        name: "das wahrhafte Unendliche", heute: "das wahrhafte Unendliche", englisch: "the true infinite",
        ort: "Zweites Kapitel, C. Die Unendlichkeit, c. Die affirmative Unendlichkeit",
        wortlaut: "wird deren Bild der Kreis, die sich erreicht habende Linie, die geschlossen und ganz gegenwärtig ist, ohne Anfangspunkt und Ende."
    }
    /// Ideality: the finite as it is in the true infinite - distinguished, but not standing by itself: a moment.
    Idealität {
        name: "Idealität", heute: "Idealität", englisch: "ideality",
        ort: "Zweites Kapitel, C. Die Unendlichkeit, c. Die affirmative Unendlichkeit",
        wortlaut: "ist das Endliche, wie es im wahrhaften Unendlichen ist,—als eine Bestimmung, Inhalt, der unterschieden, aber nicht selbstständig seyend, sondern als Moment ist."
    }
}

gang! {
    /// The restless balance of coming-to-be and ceasing-to-be collapses into a quiet result.
    HebtSichAufZu ["Erstes Kapitel, C. Werden, 3. Aufheben des Werdens; Zweites Kapitel, A. a. Daseyn überhaupt"]
    "Aus dem Werden geht das Daseyn hervor."
    fn das_werden_sinkt_in_ein_ruhiges_resultat_zusammen_das_daseyn((Werden, Entstehen, Vergehen)) -> Daseyn;

    /// Determinate being's determinateness, isolated, is quality.
    BestimmtheitVon ["Zweites Kapitel, A. Daseyn als solches"]
    "Daseyn ist bestimmtes Seyn; seine Bestimmtheit ist seyende Bestimmtheit, Qualität."
    fn die_bestimmtheit_des_daseyns_ist_seyende_bestimmtheit_qualität(Daseyn) -> Qualität;

    /// Quality, taken as being.
    UnterschiedAn ["Zweites Kapitel, A. Daseyn als solches, c. Etwas"]
    "an dieser als daseyender ist der Unterschied,—der Realität und der Negation."
    fn die_qualität_als_seyende_geltend_ist_die_realität(Qualität) -> Realität;

    /// Quality, taken as burdened with a denial.
    UnterschiedAn ["Zweites Kapitel, A. Daseyn als solches, b. Qualität"]
    "Die Negation als bloßer Mangel genommen, wäre was Nichts ist; aber sie ist ein Daseyn, eine Qualität nur mit einem Nichtseyn bestimmt."
    fn die_qualität_mit_einer_verneinung_behaftet_ist_die_negation(Qualität) -> Negation;

    /// The difference of reality and negation is cancelled; what results is a being-within-itself.
    NegationDerNegationVon ["Zweites Kapitel, A. Daseyn als solches, c. Etwas"]
    "Das Etwas ist die erste Negation der Negation, als einfache seyende Beziehung auf sich."
    fn das_etwas_ist_die_erste_negation_der_negation((Realität, Negation)) -> Etwas;

    /// Something has, as its second moment, another determinate being, determined as its negative.
    NegativesVon ["Zweites Kapitel, A. Daseyn als solches, c. Etwas"]
    "Das zweite ist ebenso ein Daseyendes, aber als Negatives des Etwas bestimmt,—ein Anderes."
    fn das_negative_des_etwas_ist_ein_anderes(Etwas) -> Anderes;

    /// Something as becoming: a passing-over between somethings.
    ÜbergehenZwischen ["Zweites Kapitel, A. Daseyn als solches, c. Etwas"]
    "Das Etwas als Werden ist ein Übergehen, dessen Momente selbst Etwas sind, und das darum Veränderung ist;"
    fn das_etwas_als_werden_ist_veränderung((Etwas, Anderes)) -> Veränderung;

    /// Something keeps itself in its not-being-there: its otherness is in it, and apart from it.
    MomentVon ["Zweites Kapitel, B. Die Endlichkeit, a. Etwas und ein Anderes, 2."]
    "Seyn-für-Anderes und Ansichseyn machen die zwei Momente des Etwas aus."
    fn das_etwas_in_beziehung_auf_sein_andersseyn_ist_seyn_für_anderes((Etwas, Anderes)) -> SeynFürAnderes;

    /// And over against that relation to an other, it is relation to itself.
    MomentVon ["Zweites Kapitel, B. Die Endlichkeit, a. Etwas und ein Anderes, 2."]
    "Seyn im Etwas ist Ansichseyn."
    fn das_seyn_im_etwas_ist_ansichseyn(Etwas) -> Ansichseyn;

    /// What something is in itself it also has on it: the two moments are one determinateness.
    IdentitätVon ["Zweites Kapitel, B. Die Endlichkeit, a. Etwas und ein Anderes, 2."]
    "Diese in sich reflektirte Bestimmtheit ist damit wieder einfache seyende, somit wieder eine Qualität,—die Bestimmung."
    fn ansichseyn_und_seyn_für_anderes_identisch_sind_die_bestimmung((Ansichseyn, SeynFürAnderes)) -> Bestimmung;

    /// Being open to others, the determination is lowered to constitution.
    GehtÜberIn ["Zweites Kapitel, B. Die Endlichkeit, b. Bestimmung, Beschaffenheit und Grenze, 2."]
    "Aber die Bestimmung geht für sich selbst in Beschaffenheit und diese in jene über."
    fn die_bestimmung_geht_in_beschaffenheit_über(Bestimmung) -> Beschaffenheit;

    /// And constitution, taken by itself, is again a being-in-itself with a determinateness.
    GehtÜberIn ["Zweites Kapitel, B. Die Endlichkeit, b. Bestimmung, Beschaffenheit und Grenze, 2."]
    "so Ansichseyn mit einer Bestimmtheit, also Bestimmung."
    fn die_beschaffenheit_geht_in_bestimmung_über(Beschaffenheit) -> Bestimmung;

    /// When something alters, it is its constitution that alters; it keeps itself in the alteration.
    FälltIn ["Zweites Kapitel, B. Die Endlichkeit, b. Bestimmung, Beschaffenheit und Grenze, 2."]
    "Insofern Etwas sich verändert, so fällt die Veränderung in die Beschaffenheit;"
    fn die_veränderung_fällt_in_die_beschaffenheit(Veränderung) -> Beschaffenheit;

    /// One determinateness both joins the somethings and parts them, each negating the other.
    SchließtZusammenUndScheidet ["Zweites Kapitel, B. Die Endlichkeit, b. Bestimmung, Beschaffenheit und Grenze, 2."]
    "von einander, jedes das Andere negirend, abscheidet,—die Grenze."
    fn was_etwas_und_anderes_zusammenschließt_und_abscheidet_ist_die_grenze((Bestimmung, Beschaffenheit, Etwas, Anderes)) -> Grenze;

    /// Something, posited with its immanent limit as its own contradiction, is the finite.
    GesetztAlsWiderspruch ["Zweites Kapitel, B. Die Endlichkeit, b. Bestimmung, Beschaffenheit und Grenze, 3."]
    "Etwas mit seiner immanenten Grenze gesetzt als der Widerspruch seiner selbst, durch den es über sich hinausgewiesen und getrieben wird, ist das Endliche."
    fn etwas_mit_seiner_immanenten_grenze_ist_das_endliche((Etwas, Grenze)) -> Endliches;

    /// The finite's own limit, posited as a negative that is essential to it, is its barrier.
    MomentVon ["Zweites Kapitel, B. Die Endlichkeit, c. Die Endlichkeit, 2. Die Schranke und das Sollen"]
    "jene ist in dieser Beziehung Sollen, diese ist Schranke."
    fn die_grenze_des_endlichen_ist_schranke((Endliches, Grenze)) -> Schranke;

    /// Its determination, as the negative relation to that barrier, is the ought.
    MomentVon ["Zweites Kapitel, B. Die Endlichkeit, c. Die Endlichkeit, 2. Die Schranke und das Sollen"]
    "Beide sind so Momente des Endlichen, somit beide selbst endlich, sowohl das Sollen, als die Schranke."
    fn die_bestimmung_des_endlichen_ist_sollen((Endliches, Bestimmung)) -> Sollen;

    /// Each points beyond itself only to the other; in going beyond itself the finite goes together with itself.
    HebtSichAufZu ["Zweites Kapitel, B. Die Endlichkeit, c. Die Endlichkeit, 3. Übergang des Endlichen in das Unendliche"]
    "jenes Andere ist das Unendliche."
    fn sollen_und_schranke_gehen_über_sich_hinaus_in_das_unendliche((Sollen, Schranke)) -> Unendliches;

    /// The infinite, taken as simply being, has the finite over against it and is itself bounded by it.
    InQualitativerBeziehung ["Zweites Kapitel, C. Die Unendlichkeit, b. Wechselbestimmung des Endlichen und Unendlichen"]
    "So das Unendliche gegen das Endliche in qualitativer Beziehung von Anderen zu einander gesetzt, ist es das Schlecht-Unendliche, das Unendliche des Verstandes zu nennen,"
    fn das_unendliche_gegen_das_endliche_gesetzt_ist_das_schlecht_unendliche((Unendliches, Endliches)) -> SchlechtUnendliches;

    /// Each calls the other forth: beyond the finite the infinite, and in the infinite a new limit.
    ÜbergehenZwischen ["Zweites Kapitel, C. Die Unendlichkeit, b. Wechselbestimmung des Endlichen und Unendlichen"]
    "Es ist die Wechselbestimmung des Endlichen und Unendlichen vorhanden;"
    fn endliches_und_schlecht_unendliches_bestimmen_sich_wechselseitig((Endliches, SchlechtUnendliches)) -> Wechselbestimmung;

    /// That alternation, taken as final, is the "and so on to infinity".
    TrittAufAls ["Zweites Kapitel, C. Die Unendlichkeit, b. Wechselbestimmung des Endlichen und Unendlichen"]
    "Diese sich selbst und seine Negation negirende Wechselbestimmung ist es, welche als der Progreß ins Unendliche auftritt,"
    fn die_wechselbestimmung_tritt_als_der_progreß_ins_unendliche_auf(Wechselbestimmung) -> UnendlicherProgreß;

    /// What is in fact present in that progress: each returns to itself through the other; both are moments of one process.
    HebtSichAufZu ["Zweites Kapitel, C. Die Unendlichkeit, c. Die affirmative Unendlichkeit"]
    "und diesen Unterschied seiner von sich selbst zur Affirmation seiner aufzuheben und durch diese Vermittelung als wahrhaft Unendliches zu seyn."
    fn endliches_und_schlecht_unendliches_als_momente_eines_processes_sind_das_wahrhafte_unendliche((UnendlicherProgreß, Endliches, SchlechtUnendliches)) -> WahrhaftUnendliches;

    /// The quality of that infinity: what is distinguished in it is there only as a moment.
    BestimmtheitVon ["Zweites Kapitel, C. Die Unendlichkeit, Der Übergang"]
    "Die Idealität kann die Qualität der Unendlichkeit genannt werden;"
    fn die_qualität_der_unendlichkeit_ist_die_idealität(WahrhaftUnendliches) -> Idealität;
}
