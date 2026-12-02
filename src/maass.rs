//! Erstes Buch, Dritter Abschnitt: Das Maaß.
//!
//! Measure: the quantum that is qualitative - a size that belongs to what a thing is. The rule
//! and the measure that specifies; things as ratios of measures, known only in their series of
//! ratios to others; the nodal line, on which a merely gradual change of size breaks off into a
//! new quality; the measureless; and the one substrate that stays the same through it all, of
//! which the measures are only states. That substrate, as absolute indifference, is the last
//! determination of being before it becomes essence.
//!
//! The Anmerkungen (Kant's modality, Spinoza's mode, the chemistry of affinities, examples of
//! nodal lines) are not steps of the derivation and are not written down here.

use crate::daseyn::Qualität;
use crate::quantitaet::{
    DirektesVerhältniß, Exponent, Potenzenverhältniß, Quantität, UmgekehrtesVerhältniß,
};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Measure: quality and quantity united; the concrete truth of being.
    Maaß {
        name: "Maaß", heute: "Maß", englisch: "measure",
        ort: "Dritter Abschnitt. Das Maaß",
        wortlaut: "Im Maaße sind, abstrakt ausgedrückt, Qualität und Quantität vereinigt."
    }
    /// The specific quantum: measure as immediate - some quantum to which some quality is bound.
    SpecifischesQuantum {
        name: "specifisches Quantum", heute: "spezifisches Quantum", englisch: "the specific quantum",
        ort: "Dritter Abschnitt, Erstes Kapitel. Die specifische Quantität",
        wortlaut: "Die qualitative Quantität ist zunächst ein unmittelbares specifisches Quantum;"
    }
    /// The rule, the yardstick: a measure external to the mere quantum it measures.
    Regel {
        name: "Regel", heute: "Regel", englisch: "the rule",
        ort: "Dritter Abschnitt, Erstes Kapitel, B. Specificirendes Maaß",
        wortlaut: "erstlich eine Regel, ein Maaß äußerlich gegen das bloße Quantum;"
    }
    /// The specifying measure: it takes up an outer change of size in its own way.
    SpecificirendesMaaß {
        name: "specificirendes Maaß", heute: "spezifizierendes Maß", englisch: "the specifying measure",
        ort: "Dritter Abschnitt, Erstes Kapitel, B. Specificirendes Maaß, b. Das specificirende Maaß",
        wortlaut: "Das Maaß ist specifisches Bestimmen der äußerlichen Größe,"
    }
    /// The realised measure: both sides qualitatively determined quanta, related to one another.
    RealisirtesMaaß {
        name: "realisirtes Maaß", heute: "realisiertes Maß", englisch: "the realised measure",
        ort: "Dritter Abschnitt, Erstes Kapitel, B. Specificirendes Maaß, c. Verhältniß beider Seiten als Qualitäten",
        wortlaut: "Das Maaß ist so das immanente quantitative Verhalten zweier Qualitäten zu einander."
    }
    /// Being-for-itself in measure: a something as the unity of qualities that stand in a ratio of measure.
    FürsichseynImMaaße {
        name: "Fürsichseyn im Maaße", heute: "Fürsichsein im Maße", englisch: "being-for-itself in measure",
        ort: "Dritter Abschnitt, Erstes Kapitel, C. Das Fürsichseyn im Maaße",
        wortlaut: "Diese negative Einheit ist reales Fürsichseyn, die Kategorie eines Etwas, als Einheit von Qualitäten, die im Maaßverhältnisse sind;"
    }
    /// Real measure: a relation of measures that make up the quality of distinct independent things.
    RealesMaaß {
        name: "reales Maaß", heute: "reales Maß", englisch: "real measure",
        ort: "Dritter Abschnitt, Zweites Kapitel. Das reale Maaß",
        wortlaut: "Das Maaß ist bestimmt zu einer Beziehung von Maaßen, welche die Qualität unterschiedener selbstständiger Etwas, geläufiger: Dinge ausmachen."
    }
    /// The independent measure: a thing that is in itself a ratio of measures.
    SelbstständigesMaaß {
        name: "selbstständiges Maaß", heute: "selbständiges Maß", englisch: "the independent measure",
        ort: "Dritter Abschnitt, Zweites Kapitel, A. Das Verhältniß selbstständiger Maaße",
        wortlaut: "Die Maaße heißen nun nicht mehr bloß unmittelbare, sondern selbstständige,"
    }
    /// The series of ratios of measure: what a thing specifically is shows only in its row of ratios to others.
    ReiheVonMaaßverhältnissen {
        name: "Reihe von Maaßverhältnissen", heute: "Reihe von Maßverhältnissen", englisch: "the series of ratios of measure",
        ort: "Dritter Abschnitt, Zweites Kapitel, A. Das Verhältniß selbstständiger Maaße, b. Das Maaß als Reihe von Maaßverhältnissen",
        wortlaut: "als eine Reihe von specifischem Verhalten zu Andern."
    }
    /// Elective affinity: the relation to the many others as excluding - this one rather than those.
    Wahlverwandtschaft {
        name: "Wahlverwandtschaft", heute: "Wahlverwandtschaft", englisch: "elective affinity",
        ort: "Dritter Abschnitt, Zweites Kapitel, B. Knotenlinie von Maaßverhältnissen",
        wortlaut: "Für diese fürsichseyende Einheit, die Wahlverwandtschaft,"
    }
    /// The nodal line: on one scale of more and less, stretches of mere change of size and points where the quality changes.
    Knotenlinie {
        name: "Knotenlinie", heute: "Knotenlinie", englisch: "the nodal line",
        ort: "Dritter Abschnitt, Zweites Kapitel, B. Knotenlinie von Maaßverhältnissen",
        wortlaut: "Sie bilden auf solche Weise eine Knotenlinie von Maaßen auf einer Skale des Mehr und Weniger."
    }
    /// The leap: gradualness concerns only the outside of a change; the new quality comes in at once.
    Sprung {
        name: "Sprung", heute: "Sprung", englisch: "the leap",
        ort: "Dritter Abschnitt, Zweites Kapitel, B. Knotenlinie von Maaßverhältnissen",
        wortlaut: "Aber die Allmähligkeit betrifft bloß das Äußerliche der Veränderung, nicht das Qualitative derselben;"
    }
    /// The measureless: the quantum as without determination in itself, into which a measure is driven by mere change of size.
    Maaßloses {
        name: "das Maaßlose", heute: "das Maßlose", englisch: "the measureless",
        ort: "Dritter Abschnitt, Zweites Kapitel, C. Das Maaßlose",
        wortlaut: "Das abstrakte Maaßlose ist das Quantum überhaupt als in sich bestimmungslos,"
    }
    /// The substrate, the matter itself: one and the same, continuing itself through the change of its measures.
    Substrat {
        name: "Substrat", heute: "Substrat", englisch: "the substrate",
        ort: "Dritter Abschnitt, Zweites Kapitel, C. Das Maaßlose",
        wortlaut: "Diese so sich in ihrem Wechsel der Maaße in sich selbst kontinuirende Einheit ist die wahrhaft bestehenbleibende, selbstständige Materie, Sache."
    }
    /// State: what a measure is once it is only a node of one substrate; what passes over stays the same in it.
    Zustand {
        name: "Zustand", heute: "Zustand", englisch: "state",
        ort: "Dritter Abschnitt, Zweites Kapitel, C. Das Maaßlose",
        wortlaut: "Die Veränderung ist nur Änderung eines Zustandes und das Übergehende ist als darin dasselbe bleibend gesetzt."
    }
    /// Absolute indifference: the unity mediated with itself by the negation of every determinateness of being.
    AbsoluteIndifferenz {
        name: "absolute Indifferenz", heute: "absolute Indifferenz", englisch: "absolute indifference",
        ort: "Dritter Abschnitt, Drittes Kapitel, A. Die absolute Indifferenz",
        wortlaut: "die Indifferenz aber, welche die absolute genannt werden kann,"
    }
    /// The inverse ratio of its factors: two qualities in one substrate, each only so far as the other is not - and each to be the whole.
    UmgekehrtesVerhältnißDerFaktoren {
        name: "umgekehrtes Verhältniß der Faktoren", heute: "umgekehrtes Verhältnis der Faktoren",
        englisch: "the inverse ratio of the factors",
        ort: "Dritter Abschnitt, Drittes Kapitel, B. Die Indifferenz als umgekehrtes Verhältniß ihrer Faktoren",
        wortlaut: "Von dem frühern formellen umgekehrten Verhältnisse ist dieses dadurch unterschieden, daß hier das Ganze ein reales Substrat,"
    }
}

gang! {
    /// The outside of the quantum, mediated by itself, is that by which something is what it is.
    WahrheitVon ["Zweiter Abschnitt, Drittes Kapitel, C. Potenzverhältniß"]
    "ist die Wahrheit des Quantums, Maaß zu seyn."
    fn die_wahrheit_des_quantums_ist_maaß_zu_seyn((Potenzenverhältniß, Qualität, Quantität)) -> Maaß;

    /// Everything that is there has a measure: a size that belongs to its nature.
    IstZunächst ["Dritter Abschnitt, Erstes Kapitel, A. Das specifische Quantum"]
    "Zunächst ist es als unmittelbares Maaß, ein unmittelbares, daher als irgend ein bestimmtes, Quantum;"
    fn das_maaß_ist_zunächst_ein_unmittelbares_specifisches_quantum(Maaß) -> SpecifischesQuantum;

    /// The measure taken as a unit against a quantum that exists in another something.
    IstZunächst ["Dritter Abschnitt, Erstes Kapitel, B. Specificirendes Maaß, a. Die Regel"]
    "Die Regel oder der Maaßstab, von dem schon gesprochen worden, ist zunächst als eine an sich bestimmte Größe,"
    fn das_maaß_äußerlich_gegen_das_bloße_quantum_ist_die_regel(SpecifischesQuantum) -> Regel;

    /// Measure is not only an outer rule: it relates itself to its other.
    IstBestimmtZu ["Dritter Abschnitt, Erstes Kapitel, B. Specificirendes Maaß, a. Die Regel"]
    "Aber das Maaß ist nicht nur äußerliche Regel, sondern als specifisches ist es dieß, sich an sich selbst zu seinem Andern zu verhalten, das ein Quantum ist."
    fn das_maaß_ist_nicht_nur_äußerliche_regel_sondern_specificirendes_maaß((Regel, SpecifischesQuantum)) -> SpecificirendesMaaß;

    /// The other of the quantum is the qualitative, and that is its ratio of powers.
    IstBestimmtZu ["Dritter Abschnitt, Erstes Kapitel, B. Specificirendes Maaß, c. Verhältniß beider Seiten als Qualitäten"]
    "in welcher beide Seiten als qualitativ bestimmte Quanta sich zu einander verhalten, was das realisirte Maaß genannt werden kann."
    fn beide_seiten_als_qualitativ_bestimmte_quanta_sind_das_realisirte_maaß((SpecificirendesMaaß, Potenzenverhältniß)) -> RealisirtesMaaß;

    /// The specified ratio and the immediate quantum, the exponent of a direct ratio, are each a measure; measure is their unity.
    EinheitVon ["Dritter Abschnitt, Erstes Kapitel, C. Das Fürsichseyn im Maaße"]
    "daß seine beiden Seiten Maaße, unterschieden als unmittelbares, äußerliches, und als in sich specificirtes, sind, und es die Einheit derselben ist."
    fn das_specificirte_und_das_unmittelbare_maaß_haben_ihre_einheit_im_fürsichseyn_des_maaßes((RealisirtesMaaß, DirektesVerhältniß, Exponent)) -> FürsichseynImMaaße;

    /// Such an independent whole repels itself into distinct independent things.
    IstBestimmtZu ["Dritter Abschnitt, Zweites Kapitel. Das reale Maaß"]
    "Indem die Seiten, welche nun das Maaßverhältniß ausmachen, selbst Maaße, aber zugleich reelle Etwas sind,"
    fn das_maaß_ist_bestimmt_zu_einer_beziehung_von_maaßen(FürsichseynImMaaße) -> RealesMaaß;

    /// A thing with an inner measure of its own, such as a specific weight.
    IstZunächst ["Dritter Abschnitt, Zweites Kapitel. Das reale Maaß"]
    "erstens ein selbstständiges Maaß einer Körperlichkeit, das sich zu andern verhält"
    fn das_reale_maaß_ist_erstens_ein_selbstständiges_maaß(RealesMaaß) -> SelbstständigesMaaß;

    /// Its exponent is determined only in comparison with others; it has its determinateness in other ratios of measure.
    GehtÜberIn ["Dritter Abschnitt, Zweites Kapitel. Das reale Maaß"]
    "geht in specifische Bestimmtheit, die eine Reihe von Maaßen ist, über."
    fn die_specifische_selbstständigkeit_geht_in_eine_reihe_von_maaßen_über(SelbstständigesMaaß) -> ReiheVonMaaßverhältnissen;

    /// In the neutral relation both are posited negatively and each keeps itself: negation of negation, an excluding unity.
    NegationDerNegationVon ["Dritter Abschnitt, Zweites Kapitel, A. Das Verhältniß selbstständiger Maaße, b. Das Maaß als Reihe von Maaßverhältnissen"]
    "Dadurch ist die Verwandtschaft eines Selbstständigen zu den Mehrern der andern Seite nicht mehr eine indifferente Beziehung, sondern eine Wahlverwandtschaft."
    fn die_verwandtschaft_zu_den_mehrern_ist_als_ausschließende_wahlverwandtschaft(ReiheVonMaaßverhältnissen) -> Wahlverwandtschaft;

    /// The excluding measure repels itself from itself, into ratios that are now only other in size, now other measures.
    NegativeBeziehungAufSich ["Dritter Abschnitt, Zweites Kapitel, B. Knotenlinie von Maaßverhältnissen"]
    "Das ausschließende Maaß nach dieser nähern Bestimmung nun, in seinem Fürsichseyn sich äußerlich, stößt sich von sich selbst ab,"
    fn das_ausschließende_maaß_stößt_sich_von_sich_selbst_ab_zur_knotenlinie(Wahlverwandtschaft) -> Knotenlinie;

    /// A point comes at which the changed ratio of sizes has turned over into a new quality.
    ÜbergehenZwischen ["Dritter Abschnitt, Zweites Kapitel, B. Knotenlinie von Maaßverhältnissen"]
    "ist der Übergang ein Sprung;"
    fn der_übergang_von_einer_qualität_in_die_andere_ist_ein_sprung(Knotenlinie) -> Sprung;

    /// A quality resting on a ratio of sizes is driven beyond itself by the mere change of its size.
    GehtZuGrundeIn ["Dritter Abschnitt. Das Maaß"]
    "Das Maaß geht damit im Maaßlosen zu Grunde."
    fn das_maaß_geht_im_maaßlosen_zu_grunde((Knotenlinie, Sprung)) -> Maaßloses;

    /// The passing of quality and quantity into each other shows that one substrate underlies them.
    NegationDerNegationVon ["Dritter Abschnitt, Zweites Kapitel, C. Das Maaßlose"]
    "daß demselben ein solches Substrat zu Grunde liegt, welches ihre Einheit sey."
    fn dem_wechsel_der_maaße_liegt_ein_substrat_zu_grunde((Knotenlinie, Maaßloses)) -> Substrat;

    /// The independent measures are only nodes of one and the same substrate.
    HerabgesetztZu ["Dritter Abschnitt, Zweites Kapitel, C. Das Maaßlose"]
    "Damit sind die Maaße und die damit gesetzten Selbstständigkeiten zu Zuständen herabgesetzt."
    fn die_maaße_sind_zu_zuständen_herabgesetzt((SelbstständigesMaaß, Substrat)) -> Zustand;

    /// Quality, quantity and measure negated: determinateness is on it only as a state.
    HebtSichAufZu ["Dritter Abschnitt, Drittes Kapitel, A. Die absolute Indifferenz"]
    "Die Bestimmtheit ist an ihr nur noch als Zustand d. i. als ein qualitatives Äußerliches, das die Indifferenz zum Substrate hat."
    fn alle_bestimmtheiten_des_seyns_heben_sich_auf_in_die_absolute_indifferenz((Maaß, Substrat, Zustand)) -> AbsoluteIndifferenz;

    /// The difference on it is at first only one of size: two quanta bounded by their fixed sum.
    IstGesetztAls ["Dritter Abschnitt, Drittes Kapitel, B. Die Indifferenz als umgekehrtes Verhältniß ihrer Faktoren"]
    "Sie sind darnach im umgekehrten Verhältnisse zu einander."
    fn die_unterschiede_an_der_indifferenz_sind_im_umgekehrten_verhältnisse((AbsoluteIndifferenz, UmgekehrtesVerhältniß)) -> UmgekehrtesVerhältnißDerFaktoren;
}
