//! Erstes Buch, Zweiter Abschnitt: Die Größe (Quantität).
//!
//! Quantity: determinateness that has become indifferent to being, a limit that is just as much
//! none. Continuity and discreteness; the quantum and number; extensive and intensive magnitude;
//! the quantum driven beyond itself without end; and the ratio, in which the quantum has its
//! determinateness in another quantum and so is qualitative again.
//!
//! The Anmerkungen (the antinomy of divisibility, the kinds of reckoning, the mathematical
//! infinite) are not steps of the derivation and are not written down here.

use crate::fuersichseyn::{Attraktion, EinesEins, Eins, Repulsion};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Quantity: being whose determinateness is posited as cancelled, a limit that is none.
    Quantität {
        name: "Quantität", heute: "Quantität", englisch: "quantity",
        ort: "Drittes Kapitel. Das Fürsichseyn",
        wortlaut: "die Qualität, die sich im Fürsichseyn auf ihre Spitze trieb, in Quantität übergeht."
    }
    /// Continuity: the many ones as uninterrupted, each the same as the other.
    Kontinuität {
        name: "Kontinuität", heute: "Kontinuität", englisch: "continuity",
        ort: "Zweiter Abschnitt, Erstes Kapitel, A. Die reine Quantität",
        wortlaut: "Die Kontinuität ist also einfache, sich selbst gleiche Beziehung auf sich,"
    }
    /// Discreteness: repulsion as it is in quantity - many ones that do not break their sameness.
    Diskretion {
        name: "Diskretion", heute: "Diskretion", englisch: "discreteness",
        ort: "Zweiter Abschnitt, Erstes Kapitel, A. Die reine Quantität",
        wortlaut: "Die Diskretion ist daher ihrer Seits zusammenfliessende Diskretion,"
    }
    /// Continuous magnitude: the whole of quantity posited in its moment of continuity.
    KontinuirlicheGröße {
        name: "kontinuirliche Größe", heute: "kontinuierliche Größe", englisch: "continuous magnitude",
        ort: "Zweiter Abschnitt, Erstes Kapitel, B. Kontinuirliche und diskrete Größe",
        wortlaut: "die kontinuirliche Größe ist dieß Außereinanderseyn, als sich ohne Negation fortsetzend,"
    }
    /// Discrete magnitude: the whole of quantity posited in its moment of the one - the many of one unit.
    DiskreteGröße {
        name: "diskrete Größe", heute: "diskrete Größe", englisch: "discrete magnitude",
        ort: "Zweiter Abschnitt, Erstes Kapitel, B. Kontinuirliche und diskrete Größe",
        wortlaut: "Die diskrete Größe ist also das Außereinander des vielen Eins, als des Gleichen,"
    }
    /// The quantum: quantity with a limit - quantity as a Daseyn and a something.
    Quantum {
        name: "Quantum", heute: "Quantum", englisch: "quantum",
        ort: "Zweiter Abschnitt, Erstes Kapitel, C. Begrenzung der Quantität",
        wortlaut: "Die reale diskrete Quantität ist so eine Quantität, oder Quantum,—die Quantität als ein Daseyn und Etwas."
    }
    /// Number: the quantum in its complete determinateness.
    Zahl {
        name: "Zahl", heute: "Zahl", englisch: "number",
        ort: "Zweiter Abschnitt, Zweites Kapitel. Quantum",
        wortlaut: "ist in seiner vollkommenen Bestimmtheit die Zahl."
    }
    /// Amount: the definite many that a number encloses; its moment of discreteness.
    Anzahl {
        name: "Anzahl", heute: "Anzahl", englisch: "amount",
        ort: "Zweiter Abschnitt, Zweites Kapitel, A. Die Zahl",
        wortlaut: "die von ihr umschlossenen Eins sind eine bestimmte Menge, —die Anzahl,"
    }
    /// Unit: what the many of a number are each the same as; its moment of continuity.
    Einheit {
        name: "Einheit", heute: "Einheit", englisch: "unit",
        ort: "Zweiter Abschnitt, Zweites Kapitel, A. Die Zahl",
        wortlaut: "Dadurch ist es erstlich kontinuirlich, es ist Einheit;"
    }
    /// Extensive magnitude: the quantum whose limit is a many within it.
    ExtensiveGröße {
        name: "extensive Größe", heute: "extensive Größe", englisch: "extensive magnitude",
        ort: "Zweiter Abschnitt, Zweites Kapitel, B. Extensives und intensives Quantum, a. Unterschied derselben",
        wortlaut: "Diese ist unmittelbar extensives Quantum,"
    }
    /// Degree, intensive magnitude: the quantum whose limit is simple, and which has its amount outside it.
    Grad {
        name: "Grad", heute: "Grad", englisch: "degree",
        ort: "Zweiter Abschnitt, Zweites Kapitel, B. Extensives und intensives Quantum, a. Unterschied derselben",
        wortlaut: "In dieser einfachen Bestimmung der Grenze ist es intensive Größe;"
    }
    /// The bad quantitative infinity: the beyond of the quantum, persistently only a beyond.
    SchlechteQuantitativeUnendlichkeit {
        name: "schlechte quantitative Unendlichkeit", heute: "schlechte quantitative Unendlichkeit",
        englisch: "the bad quantitative infinity",
        ort: "Zweiter Abschnitt, Zweites Kapitel, C. Die quantitative Unendlichkeit, b. Der quantitative unendliche Progreß",
        wortlaut: "ist als die schlechte quantitative Unendlichkeit zu bezeichnen."
    }
    /// The quantitative infinite progress: the contradiction of the quantum stated again and again, not resolved.
    QuantitativerUnendlicherProgreß {
        name: "quantitativer unendlicher Progreß", heute: "quantitativer unendlicher Progress",
        englisch: "the quantitative infinite progress",
        ort: "Zweiter Abschnitt, Zweites Kapitel, C. Die quantitative Unendlichkeit, b. Der quantitative unendliche Progreß",
        wortlaut: "Der unendliche Progreß ist nun nur der Ausdruck dieses Widerspruchs, nicht die Auflösung desselben,"
    }
    /// The quantitative ratio: the quantum that has its determinateness in another quantum, and so is qualitative.
    QuantitativesVerhältniß {
        name: "quantitatives Verhältniß", heute: "quantitatives Verhältnis", englisch: "the quantitative ratio",
        ort: "Zweiter Abschnitt. Die Größe (Quantität)",
        wortlaut: "Drittens, das Quantum in qualitativer Form ist das quantitative Verhältniß."
    }
    /// The direct ratio: the ratio as immediate; the qualitative does not yet come out for itself.
    DirektesVerhältniß {
        name: "direktes Verhältniß", heute: "direktes Verhältnis", englisch: "the direct ratio",
        ort: "Zweiter Abschnitt, Drittes Kapitel. Das quantitative Verhältniß",
        wortlaut: "1. das direkte Verhältniß. In demselben tritt das Qualitative noch nicht als solches für sich heraus;"
    }
    /// The exponent: the one determinateness of both sides of a ratio.
    Exponent {
        name: "Exponent", heute: "Exponent", englisch: "the exponent",
        ort: "Zweiter Abschnitt, Drittes Kapitel, A. Das direkte Verhältniß",
        wortlaut: "Der Exponent ist dieser Unterschied als einfache Bestimmtheit"
    }
    /// The inverse ratio: each side is as much greater as the other is smaller; the exponent their limit.
    UmgekehrtesVerhältniß {
        name: "umgekehrtes Verhältniß", heute: "umgekehrtes Verhältnis", englisch: "the inverse ratio",
        ort: "Zweiter Abschnitt, Drittes Kapitel, B. Das umgekehrte Verhältniß",
        wortlaut: "Das Verhältniß, wie es sich nun ergeben, ist das aufgehobene direkte Verhältniß;"
    }
    /// The ratio of powers: the quantum whose otherness is determined by itself alone.
    Potenzenverhältniß {
        name: "Potenzenverhältniß", heute: "Potenzenverhältnis", englisch: "the ratio of powers",
        ort: "Zweiter Abschnitt, Drittes Kapitel, C. Potenzverhältniß",
        wortlaut: "Die Potenz ist eine Menge von Einheiten, deren jede diese Menge selbst ist."
    }
}

gang! {
    /// Repulsion and attraction sink together into a simple immediacy that is indifferent to its limit.
    HebtSichAufZu ["Drittes Kapitel, C. Repulsion und Attraktion, c. Die Beziehung der Repulsion und Attraktion"]
    "Seyn nach der Bestimmung, die es nunmehr erhalten, ist die Quantität."
    fn repulsion_und_attraktion_sinken_zusammen_in_die_quantität((EinesEins, Repulsion, Attraktion)) -> Quantität;

    /// Attraction is kept in quantity as its continuity.
    MomentVon ["Zweiter Abschnitt, Erstes Kapitel, A. Die reine Quantität"]
    "Die Attraktion ist auf diese Weise als das Moment der Kontinuität in der Quantität."
    fn die_attraktion_ist_in_der_quantität_das_moment_der_kontinuität((Quantität, Attraktion)) -> Kontinuität;

    /// Repulsion is kept in quantity as its discreteness.
    MomentVon ["Zweiter Abschnitt, Erstes Kapitel, A. Die reine Quantität"]
    "Unmittelbar hat daher die Größe in der Kontinuität das Moment der Diskretion,"
    fn die_repulsion_ist_in_der_quantität_das_moment_der_diskretion((Quantität, Repulsion, Kontinuität)) -> Diskretion;

    /// Quantity is the unity of the two.
    EinheitVon ["Zweiter Abschnitt, Erstes Kapitel, A. Die reine Quantität"]
    "Die Quantität ist die Einheit dieser Momente, der Kontinuität und Diskretion,"
    fn die_quantität_ist_die_einheit_der_kontinuität_und_diskretion((Kontinuität, Diskretion)) -> Quantität;

    /// Continuity taken as the unity of the discrete is no longer a moment but the whole.
    IstGesetztAls ["Zweiter Abschnitt, Erstes Kapitel, B. Kontinuirliche und diskrete Größe"]
    "so gesetzt ist sie nicht mehr nur Moment, sondern ganze Quantität; kontinuirliche Größe."
    fn die_kontinuität_als_einheit_des_diskreten_gesetzt_ist_kontinuirliche_größe((Quantität, Kontinuität)) -> KontinuirlicheGröße;

    /// Quantity posited in the determinateness immanent to it, the one.
    IstGesetztAls ["Zweiter Abschnitt, Erstes Kapitel, B. Kontinuirliche und diskrete Größe"]
    "Sie ist also in der ihr immanenten Bestimmtheit zu setzen, diese ist das Eins. Die Quantität ist diskrete Größe."
    fn die_quantität_in_ihrer_immanenten_bestimmtheit_dem_eins_gesetzt_ist_diskrete_größe((Quantität, Diskretion, Eins)) -> DiskreteGröße;

    /// The one as limit encloses the many; against it the difference of continuous and discrete is indifferent.
    GehtÜberIn ["Zweiter Abschnitt, Erstes Kapitel, C. Begrenzung der Quantität"]
    "beide gehen darein über, Quanta zu seyn."
    fn kontinuirliche_und_diskrete_größe_gehen_darein_über_quanta_zu_seyn((KontinuirlicheGröße, DiskreteGröße)) -> Quantum;

    /// The limit as a many that has the one for its principle.
    IstGesetztAls ["Zweiter Abschnitt, Zweites Kapitel, A. Die Zahl"]
    "Das Quantum in diesen Bestimmungen vollständig gesetzt, ist die Zahl."
    fn das_quantum_vollständig_gesetzt_ist_die_zahl((Quantum, Eins)) -> Zahl;

    /// Discreteness as it is in number.
    MomentVon ["Zweiter Abschnitt, Zweites Kapitel, A. Die Zahl"]
    "Anzahl und Einheit machen die Momente der Zahl aus."
    fn die_diskretion_wie_sie_in_der_zahl_ist_ist_die_anzahl((Zahl, Diskretion)) -> Anzahl;

    /// Continuity as it is in number.
    MomentVon ["Zweiter Abschnitt, Zweites Kapitel, A. Die Zahl"]
    "zu welcher als der Diskretion, wie sie in der Zahl ist, das andere die Einheit, die Kontinuität derselben, ist."
    fn die_kontinuität_wie_sie_in_der_zahl_ist_ist_die_einheit((Zahl, Kontinuität)) -> Einheit;

    /// The quantum with its limit as a many in itself.
    IstGesetztAls ["Zweiter Abschnitt, Zweites Kapitel, B. Extensives und intensives Quantum, a. Unterschied derselben"]
    "Das Quantum so mit seiner Grenze, die ein Vielfaches an ihr selbst ist, ist extensive Größe."
    fn das_quantum_mit_seiner_grenze_als_vielfachem_ist_extensive_größe((Zahl, Anzahl)) -> ExtensiveGröße;

    /// The many of the limit falls together into simple unity: the twentieth degree, not twenty.
    GehtÜberIn ["Zweiter Abschnitt, Zweites Kapitel, B. Extensives und intensives Quantum, b. Identität der extensiven und intensiven Größe"]
    "Die extensive Größe geht in intensive Größe über,"
    fn die_extensive_größe_geht_in_intensive_größe_über(ExtensiveGröße) -> Grad;

    /// The degree has its determinateness only in the amount, as its own: one and the same quantum in two forms.
    GehtÜberIn ["Zweiter Abschnitt, Zweites Kapitel, B. Extensives und intensives Quantum, b. Identität der extensiven und intensiven Größe"]
    "so ist die intensive Größe eben so wesentlich extensive Größe."
    fn die_intensive_größe_ist_eben_so_wesentlich_extensive_größe(Grad) -> ExtensiveGröße;

    /// The degree, simple in itself, has its determinateness outside it: at first the mere not-being of the quantum.
    NegativesVon ["Zweiter Abschnitt, Zweites Kapitel, C. Die quantitative Unendlichkeit, c. Die Unendlichkeit des Quantums"]
    "Dieß sein Außersichseyn ist zunächst das abstrakte Nichtseyn des Quantums überhaupt, die schlechte Unendlichkeit."
    fn das_außersichseyn_des_quantums_ist_zunächst_die_schlechte_unendlichkeit(Grad) -> SchlechteQuantitativeUnendlichkeit;

    /// The quantum sends itself beyond itself; the beyond is again a quantum; and so on.
    VerfälltIn ["Zweiter Abschnitt. Die Größe (Quantität)"]
    "es verfällt als dieß Andersseyn des Andersseyn in den unendlichen Progreß."
    fn das_quantum_schickt_sich_über_sich_hinaus_und_verfällt_in_den_unendlichen_progreß((Grad, SchlechteQuantitativeUnendlichkeit)) -> QuantitativerUnendlicherProgreß;

    /// In the progress the beyond vanishes too: the quantum is related to itself in its outside, as two quanta that are moments of one.
    WahrheitVon ["Zweiter Abschnitt, Zweites Kapitel, C. Die quantitative Unendlichkeit, c. Die Unendlichkeit des Quantums"]
    "Dieses so in seiner Äußerlichkeit als gleichgültige Grenze auf sich bezogen, hiermit qualitativ gesetzt, ist das quantitative Verhältniß."
    fn das_quantum_in_seiner_äußerlichkeit_auf_sich_bezogen_ist_das_quantitative_verhältniß((QuantitativerUnendlicherProgreß, Grad, SchlechteQuantitativeUnendlichkeit)) -> QuantitativesVerhältniß;

    /// The ratio as it first is.
    IstZunächst ["Zweiter Abschnitt, Drittes Kapitel, A. Das direkte Verhältniß"]
    "Im Verhältnisse, welches als unmittelbar das direkte ist, liegt die Bestimmtheit des einen Quantums gegenseitig in der Bestimmtheit des andern."
    fn das_verhältniß_als_unmittelbar_ist_das_direkte_verhältniß(QuantitativesVerhältniß) -> DirektesVerhältniß;

    /// Unit and amount, once the moments of the quantum, are now each a quantum of its own; the exponent is their one limit.
    BestimmtheitVon ["Zweiter Abschnitt, Drittes Kapitel, A. Das direkte Verhältniß"]
    "Es ist nur Eine Bestimmtheit oder Grenze beider, die selbst Quantum ist, der Exponent des Verhältnisses."
    fn die_eine_bestimmtheit_beider_seiten_ist_der_exponent((DirektesVerhältniß, Einheit, Anzahl)) -> Exponent;

    /// The sides are incomplete quanta; posited with this negation the exponent is their product.
    HebtSichAufZu ["Zweiter Abschnitt, Drittes Kapitel, A. Das direkte Verhältniß"]
    "nach dieser Bestimmtheit ist es das umgekehrte Verhältniß."
    fn das_direkte_verhältniß_hebt_sich_auf_in_das_umgekehrte_verhältniß((DirektesVerhältniß, Exponent)) -> UmgekehrtesVerhältniß;

    /// The exponent keeps itself in the negation of its sides and determines their going beyond themselves.
    IstBestimmtZu ["Zweiter Abschnitt, Drittes Kapitel, B. Das umgekehrte Verhältniß"]
    "Das Verhältniß ist hiermit zum Potenzenverhältniß bestimmt."
    fn das_umgekehrte_verhältniß_ist_zum_potenzenverhältniß_bestimmt((UmgekehrtesVerhältniß, Exponent)) -> Potenzenverhältniß;
}
