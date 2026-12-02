//! Zweiter Theil, Zweiter Abschnitt: Die Objektivität.
//!
//! Objectivity: the concept gone together into an immediate. Mechanism, where whatever relation
//! holds between things is foreign to them - a composition, a mixture, a heap; its centre and
//! its law. Chemism, where a thing's determinateness is its relation to its other, so that it
//! cannot be understood from itself. Teleology: purpose, means, and the purpose carried out -
//! which, as long as the purpose stays outside its object, yields only another means.
//!
//! Written here are the chapters' main notions and the steps between them; the section was read
//! at the opening and close of each part, not line by line.

use crate::begriff::Begriff;
use crate::schluss::SchlußDerNothwendigkeit;
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Objectivity: a being that has come forth through the cancelling of mediation, and is the concept restored out of its otherness.
    Objektivität {
        name: "Objektivität", heute: "Objektivität", englisch: "objectivity",
        ort: "Zweiter Theil, Erster Abschnitt, Drittes Kapitel, C. Der Schluß der Nothwendigkeit, c. Der disjunktive Schluß",
        wortlaut: "daher eine Sache, die an und für sich ist,--die Objektivität."
    }
    /// Mechanism: the related stay external to one another and to what relates them - also in the mind: mechanical memory, habit.
    Mechanismus {
        name: "Mechanismus", heute: "Mechanismus", englisch: "mechanism",
        ort: "Zweiter Theil, Zweiter Abschnitt, Erstes Kapitel. Der Mechanismus",
        wortlaut: "zwischen den Verbunden Statt findet, diese Beziehung ihnen eine fremde ist,"
    }
    /// The mechanical process: objects that are indifferent to one another and yet have one and the same determinateness.
    MechanischerProceß {
        name: "mechanischer Proceß", heute: "mechanischer Prozess", englisch: "the mechanical process",
        ort: "Zweiter Theil, Zweiter Abschnitt, Erstes Kapitel, B. Der mechanische Proceß",
        wortlaut: "Wenn die Objekte nur als in sich abgeschlossene Totalitäten betrachtet werden, so können sie nicht auf einander wirken."
    }
    /// The centre: the objective oneness of the objects; their immanent essence, not a relation put on them.
    Centrum {
        name: "Centrum", heute: "Zentrum", englisch: "the centre",
        ort: "Zweiter Theil, Zweiter Abschnitt, Erstes Kapitel, C. Der absolute Mechanismus, a. Das Centrum",
        wortlaut: "objektive Einzelnheit, in den einfachen selbst bestimmenden Mittelpunkt gesammelt."
    }
    /// The law of free mechanism: order become the objects' own determination; uniformity is a rule, not a law.
    GesetzDesMechanismus {
        name: "Gesetz des Mechanismus", heute: "Gesetz des Mechanismus", englisch: "the law of mechanism",
        ort: "Zweiter Theil, Zweiter Abschnitt, Erstes Kapitel, C. Der absolute Mechanismus, b. Das Gesetz",
        wortlaut: "Diese Gleichförmigkeit ist wohl eine Regel, aber nicht Gesetz."
    }
    /// Chemism: the object's determinateness is its relation to another; the being of the one is the being of the other.
    Chemismus {
        name: "Chemismus", heute: "Chemismus", englisch: "chemism",
        ort: "Zweiter Theil, Zweiter Abschnitt, Zweites Kapitel, A. Das chemische Objekt",
        wortlaut: "Sonach ist ein chemisches Objekt nicht aus ihm selbst begreiflich, und das Seyn des Einen ist das Seyn des Andern."
    }
    /// Purpose: the subjective concept as striving and drive to posit itself outwardly.
    Zweck {
        name: "Zweck", heute: "Zweck", englisch: "purpose",
        ort: "Zweiter Theil, Zweiter Abschnitt, Drittes Kapitel, A. Der subjektive Zweck",
        wortlaut: "Der Zweck ist daher der subjektive Begriff, als wesentliches Streben und Trieb sich äußerlich zu setzen."
    }
    /// The means: the middle term by which a purpose joins itself with objectivity.
    Mittel {
        name: "Mittel", heute: "Mittel", englisch: "the means",
        ort: "Zweiter Theil, Zweiter Abschnitt, Drittes Kapitel, B. Das Mittel",
        wortlaut: "Das Mittel ist die Mitte des Schlusses."
    }
    /// The purpose carried out: while the purpose only determines an object from outside, the product is again only a means, and so on without end.
    AusgeführterZweck {
        name: "ausgeführter Zweck", heute: "ausgeführter Zweck", englisch: "the realised purpose",
        ort: "Zweiter Theil, Zweiter Abschnitt, Drittes Kapitel, C. Der ausgeführte Zweck",
        wortlaut: "es käme nur ein zweckmäßiges Mittel heraus, aber nicht die Objektivität des Zweckes selbst."
    }
}

gang! {
    /// Categorical, hypothetical, disjunctive: the formalism of syllogising, and with it the subjectivity of the concept, has cancelled itself.
    HebtSichAufZu ["Zweiter Theil, Erster Abschnitt, Drittes Kapitel, C. Der Schluß der Nothwendigkeit, c. Der disjunktive Schluß"]
    "Damit ist der Begriff überhaupt realisirt worden; bestimmter hat er eine solche Realität gewonnen, welche Objektivität ist."
    fn der_begriff_hat_eine_realität_gewonnen_welche_objektivität_ist((SchlußDerNothwendigkeit, Begriff)) -> Objektivität;

    /// Its moments stand outside one another as objects, in independent indifference.
    IstZunächst ["Zweiter Theil, Zweiter Abschnitt. Die Objektivität"]
    "Vor's Erste nun ist die Objektivität in ihrer Unmittelbarkeit,"
    fn die_objektivität_in_ihrer_unmittelbarkeit_ist_der_mechanismus(Objektivität) -> Mechanismus;

    /// The contradiction of complete indifference and identical determinateness.
    IstBestimmtZu ["Zweiter Theil, Zweiter Abschnitt, Erstes Kapitel, A. Das mechanische Objekt"]
    "Widerspruch ist somit die negative Einheit mehrerer sich in ihr schlechthin abstoßender Objekte,--der mechanische Proceß."
    fn der_widerspruch_der_gleichgültigen_objekte_ist_der_mechanische_proceß(Mechanismus) -> MechanischerProceß;

    /// The result of the process is its truth and so its basis.
    WahrheitVon ["Zweiter Theil, Zweiter Abschnitt, Erstes Kapitel, B. Der mechanische Proceß, c. Das Produkt des mechanischen Processes"]
    "objektive Einsseyn der Objekte, welches individuelle Selbstständigkeit,--das Centrum ist."
    fn das_objektive_einsseyn_der_objekte_ist_das_centrum(MechanischerProceß) -> Centrum;

    /// Order, the merely outer determinateness of the objects, has become their own.
    IstÜbergegangenIn ["Zweiter Theil, Zweiter Abschnitt, Erstes Kapitel, C. Der absolute Mechanismus, a. Das Centrum"]
    "immanente und objektive Bestimmung übergegangen; diese ist das Gesetz."
    fn die_ordnung_ist_in_die_immanente_bestimmung_übergegangen_das_gesetz(Centrum) -> GesetzDesMechanismus;

    /// The object now strives not toward a centre but toward the object determinately opposed to it.
    IstBestimmtZu ["Zweiter Theil, Zweiter Abschnitt, Erstes Kapitel, C. Der absolute Mechanismus, c. Übergang des Mechanismus"]
    "So bestimmt sich der freie Mechanismus zum Chemismus."
    fn der_freie_mechanismus_bestimmt_sich_zum_chemismus((Centrum, GesetzDesMechanismus)) -> Chemismus;

    /// The concept has cancelled all moments of its objective existence as external and is free of them.
    HebtSichAufZu ["Zweiter Theil, Zweiter Abschnitt, Zweites Kapitel, C. Übergang des Chemismus"]
    "vollständig befreit, auf welche er sich nur als eine unwesentliche Realität bezieht; dieser objektive freie Begriff ist der Zweck."
    fn der_von_der_äußerlichkeit_befreite_begriff_ist_der_zweck(Chemismus) -> Zweck;

    /// It needs a means because it is finite.
    SetztVoraus ["Zweiter Theil, Zweiter Abschnitt, Drittes Kapitel, B. Das Mittel"]
    "Der Zweck bedarf eines Mittels zu seiner Ausführung, weil er endlich ist;"
    fn der_zweck_bedarf_eines_mittels_weil_er_endlich_ist(Zweck) -> Mittel;

    /// The finite concept throws the means away with contempt and has reached nothing better in its goal.
    WahrheitVon ["Zweiter Theil, Zweiter Abschnitt, Drittes Kapitel, C. Der ausgeführte Zweck"]
    "Zweck in dem Mittel erreicht, und im erfüllten Zwecke das Mittel und die Vermittelung erhalten ist,"
    fn der_zweck_ist_in_dem_mittel_erreicht_und_das_mittel_im_erfüllten_zwecke_erhalten((Zweck, Mittel)) -> AusgeführterZweck;
}
