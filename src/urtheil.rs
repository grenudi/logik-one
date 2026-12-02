//! Zweiter Theil, Erster Abschnitt, Zweites Kapitel: Das Urtheil.
//!
//! Judgment: the concept's original division of itself - one object seen twice, once in its
//! individual actuality and once in its concept. The subject is at first only a kind of name;
//! what it is, the predicate says. A sentence that only reports something individual of an
//! individual ("my friend N. has died") is a mere Satz, a judgment only when it is in question.
//! Four kinds, each with three forms; in the last a thing is measured against what it ought to
//! be, and the ground of the verdict is how the thing is made.
//!
//! The general part and the judgment of Daseyn (to the negative judgment) were read line by
//! line; the other kinds at the opening and close of each form.

use crate::begriff::{Begriff, Einzelnes};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Judgment: the determinateness of the concept posited in the concept itself.
    Urtheil {
        name: "Urtheil", heute: "Urteil", englisch: "judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel. Das Urtheil",
        wortlaut: "Das Urtheil ist die am Begriffe selbst gesetzte Bestimmtheit desselben."
    }
    /// The subject: what is judged about; as such at first only a name.
    Subjekt {
        name: "Subjekt", heute: "Subjekt", englisch: "the subject",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel. Das Urtheil",
        wortlaut: "so ist das Subjekt als solches zunächst nur eine Art von Name;"
    }
    /// The predicate: what the subject is, according to its concept.
    Prädikat {
        name: "Prädikat", heute: "Prädikat", englisch: "the predicate",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel. Das Urtheil",
        wortlaut: "Das Prädikat drückt das Subjekt in seinem Begriffe aus;"
    }
    /// The copula: at first the still indeterminate relation of being - A is B.
    Kopula {
        name: "Kopula", heute: "Kopula", englisch: "the copula",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel. Das Urtheil",
        wortlaut: "die Kopula ist als die noch unbestimmte Beziehung des Seyns überhaupt: A ist B;"
    }
    /// The judgment of Daseyn, the qualitative one: the individual is some abstract universal - the rose is red.
    UrtheilDesDaseyns {
        name: "Urtheil des Daseyns", heute: "Urteil des Daseins", englisch: "the judgment of existence",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, A. Das Urtheil des Daseyns",
        wortlaut: "das auch das qualitative genannt werden kann,"
    }
    /// The positive judgment: the individual is universal - and, by its content, the universal is individual.
    PositivesUrtheil {
        name: "positives Urtheil", heute: "positives Urteil", englisch: "the positive judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, A. Das Urtheil des Daseyns, a. Das positive Urtheil",
        wortlaut: "Dieser Ausdruck muß nicht gefaßt werden: A ist B; denn A und B sind gänzlich formlose und daher bedeutungslose Namen;"
    }
    /// The negative judgment: the rose is not red - but it keeps the sphere of colour; the individual is a particular.
    NegativesUrtheil {
        name: "negatives Urtheil", heute: "negatives Urteil", englisch: "the negative judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, A. Das Urtheil des Daseyns, b. Negatives Urtheil",
        wortlaut: "Das negative Urtheil ist also nicht die totale"
    }
    /// The infinite judgment: no positive relation left between subject and predicate - a senseless judgment.
    UnendlichesUrtheil {
        name: "unendliches Urtheil", heute: "unendliches Urteil", englisch: "the infinite judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, A. Das Urtheil des Daseyns, c. Unendliches Urtheil",
        wortlaut: "ist ein widersinniges Urtheil."
    }
    /// The judgment of reflection: the predicate gathers many properties and existences - this thing is useful, man is mortal.
    UrtheilDerReflexion {
        name: "Urtheil der Reflexion", heute: "Urteil der Reflexion", englisch: "the judgment of reflection",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, B. Das Urtheil der Reflexion",
        wortlaut: "Im Reflexions-Urtheil ist eigentlich erst ein bestimmter Inhalt, d. h. ein Inhalt überhaupt vorhanden;"
    }
    /// The singular judgment: this is an essential universal.
    SingularesUrtheil {
        name: "singulares Urtheil", heute: "singuläres Urteil", englisch: "the singular judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, B. Das Urtheil der Reflexion, a. Das singulare Urtheil",
        wortlaut: "Dieses ist ein wesentlich Allgemeines."
    }
    /// The particular judgment: some.
    PartikularesUrtheil {
        name: "partikulares Urtheil", heute: "partikuläres Urteil", englisch: "the particular judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, B. Das Urtheil der Reflexion, b. Das partikulare Urtheil",
        wortlaut: "Besonderheit sich deswegen als Einige bestimmte,"
    }
    /// The universal judgment: all - a gathering of individuals that stay unchanged in it, a commonness they have only in comparison.
    UniversellesUrtheil {
        name: "universelles Urtheil", heute: "universelles Urteil", englisch: "the universal judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, B. Das Urtheil der Reflexion, c. Das universelle Urtheil",
        wortlaut: "Alle sind alle Einzelne; das Einzelne ist unverändert darin."
    }
    /// The judgment of necessity: genus and species; what belongs to all individuals of a genus belongs to them by its nature.
    UrtheilDerNothwendigkeit {
        name: "Urtheil der Nothwendigkeit", heute: "Urteil der Notwendigkeit", englisch: "the judgment of necessity",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, C. Das Urtheil der Nowthwendigkeit, a. Das kategorische Urtheil",
        wortlaut: "Die Gattung theilt sich, oder stößt sich wesentlich in Arten ab;"
    }
    /// The categorical judgment: the species under its genus.
    KategorischesUrtheil {
        name: "kategorisches Urtheil", heute: "kategorisches Urteil", englisch: "the categorical judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, C. Das Urtheil der Nowthwendigkeit, a. Das kategorische Urtheil",
        wortlaut: "kategorische Urtheil hat nun eine solche Allgemeinheit zum"
    }
    /// The hypothetical judgment: if A is, B is - the being of A is the being of another.
    HypothetischesUrtheil {
        name: "hypothetisches Urtheil", heute: "hypothetisches Urteil", englisch: "the hypothetical judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, C. Das Urtheil der Nowthwendigkeit, b. Das hypothetische Urtheil",
        wortlaut: "Wenn A ist, so ist B; oder das Seyn des A ist nicht sein eigenes Seyn, sondern das Seyn eines Andern, des B."
    }
    /// The disjunctive judgment: the genus is either this species or that - the universal together with its form.
    DisjunktivesUrtheil {
        name: "disjunktives Urtheil", heute: "disjunktives Urteil", englisch: "the disjunctive judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, C. Das Urtheil der Nowthwendigkeit, c. Das disjunktive Urtheil",
        wortlaut: "disjunktive Urtheil ist daher die objektive Allgemeinheit zugleich in der Vereinigung mit der Form gesetzt."
    }
    /// The judgment of the concept: the matter measured against its concept as what it ought to be - good, bad, true, right.
    UrtheilDesBegriffs {
        name: "Urtheil des Begriffs", heute: "Urteil des Begriffs", englisch: "the judgment of the concept",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, D. Das Urtheil des Begriffs",
        wortlaut: "--Solches Urtheil enthält daher erst eine wahrhafte Beurtheilung;"
    }
    /// The assertoric judgment: this house is bad, this action is good - an assurance, as well met by the opposite one.
    AssertorischesUrtheil {
        name: "assertorisches Urtheil", heute: "assertorisches Urteil", englisch: "the assertoric judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, D. Das Urtheil des Begriffs, a. Das assertorische Urtheil",
        wortlaut: "(Dieß Haus ist schlecht, diese Handlung ist gut.)"
    }
    /// The problematic judgment: the assertoric, in so far as it must be taken as much positively as negatively.
    ProblematischesUrtheil {
        name: "problematisches Urtheil", heute: "problematisches Urteil", englisch: "the problematic judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, D. Das Urtheil des Begriffs, b. Das problematische Urtheil",
        wortlaut: "Das problematische Urtheil ist das assertorische, insofern dieses ebenso wohl positiv als negativ genommen werden muß."
    }
    /// The apodictic judgment: the house made so and so is good - the verdict has its ground in how the subject is made.
    ApodiktischesUrtheil {
        name: "apodiktisches Urtheil", heute: "apodiktisches Urteil", englisch: "the apodictic judgment",
        ort: "Zweiter Theil, Erster Abschnitt, Zweites Kapitel, D. Das Urtheil des Begriffs, c. Das apodiktische Urtheil",
        wortlaut: "Das Urtheil hat daher an der Beschaffenheit des Subjekts seinen Grund, und ist dadurch apodiktisch."
    }
}

gang! {
    /// The concept's return into itself is its absolute, original division.
    IstGesetztAls ["Zweiter Theil, Erster Abschnitt, Erstes Kapitel, C. Das Einzelne"]
    "oder als Einzelnheit ist er als Urtheil gesetzt."
    fn als_einzelnheit_ist_der_begriff_als_urtheil_gesetzt((Begriff, Einzelnes)) -> Urtheil;

    /// The two sides are at first undetermined; names serve best to hold them fast, since names stay the same.
    UnterschiedAn ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel. Das Urtheil"]
    "Selbstständigen, welche Subjekt und Prädikat heißen."
    fn das_urtheil_enthält_die_beiden_selbstständigen_subjekt_und_prädikat(Urtheil) -> Subjekt;

    /// Asking what a thing is, one is often content with its name; the predicate first gives the concept.
    InQualitativerBeziehung ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel. Das Urtheil"]
    "denn was es ist, drückt erst das Prädikat aus,"
    fn was_das_subjekt_ist_drückt_erst_das_prädikat_aus((Urtheil, Subjekt)) -> Prädikat;

    /// The predicate belongs to the being of the subject and is not merely joined to it from outside.
    IdentitätVon ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel. Das Urtheil"]
    "die Kopula drückt aus, daß das Subjekt das Prädikat ist."
    fn die_kopula_drückt_aus_daß_das_subjekt_das_prädikat_ist((Subjekt, Prädikat)) -> Kopula;

    /// At first no reflection or movement of the determinations has shown itself in it.
    IstZunächst ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, A. Das Urtheil des Daseyns"]
    "Diese Unmittelbarkeit macht das erste Urtheil zu einem Urtheile des Daseyns,"
    fn das_erste_urtheil_ist_ein_urtheil_des_daseyns((Urtheil, Kopula)) -> UrtheilDesDaseyns;

    /// Subject an abstract individual, predicate an abstract universal, copula an immediate "is".
    IstZunächst ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, A. Das Urtheil des Daseyns, a. Das positive Urtheil"]
    "noch keine Vermittelung oder Negation enthält, wird dieß Urtheil das Positive genannt."
    fn das_urtheil_das_noch_keine_negation_enthält_wird_das_positive_genannt(UrtheilDesDaseyns) -> PositivesUrtheil;

    /// Such an immediate individual is not universal; such a predicate is not the whole subject.
    WahrheitVon ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, A. Das Urtheil des Daseyns, b. Negatives Urtheil"]
    "Das positive Urtheil hat seine Wahrheit zunächst in dem negativen:"
    fn das_positive_urtheil_hat_seine_wahrheit_in_dem_negativen(PositivesUrtheil) -> NegativesUrtheil;

    /// The negation of the negative judgment at first appears itself as a negative judgment.
    WahrheitVon ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, A. Das Urtheil des Daseyns, b. Negatives Urtheil"]
    "ist der ganze Umfang des Prädikats negirt, und keine positive Beziehung mehr zwischen ihm und dem Subjekte."
    fn der_ganze_umfang_des_prädikats_negirt_ist_das_unendliche_urtheil(NegativesUrtheil) -> UnendlichesUrtheil;

    /// The qualitative extremes are cancelled in their identity.
    IstÜbergegangenIn ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, A. Das Urtheil des Daseyns, c. Unendliches Urtheil"]
    "Das Urtheil des Daseyns ist in das Urtheil der Reflexion übergegangen."
    fn das_urtheil_des_daseyns_ist_in_das_urtheil_der_reflexion_übergegangen(UnendlichesUrtheil) -> UrtheilDerReflexion;

    /// Here it is the subject that changes and is to be determined, not the predicate.
    IstZunächst ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, B. Das Urtheil der Reflexion, a. Das singulare Urtheil"]
    "Das unmittelbare Reflexions-Urtheil ist nun wieder: Das Einzelne ist allgemein;"
    fn das_unmittelbare_reflexions_urtheil_ist_das_singulare(UrtheilDerReflexion) -> SingularesUrtheil;

    /// Such an in-itself has a wider existence than in one this.
    WahrheitVon ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, B. Das Urtheil der Reflexion, a. Das singulare Urtheil"]
    "Urtheil hat hiermit seine nächste Wahrheit im partikularen."
    fn das_singuläre_urtheil_hat_seine_wahrheit_im_partikularen(SingularesUrtheil) -> PartikularesUrtheil;

    /// "Some" is as much positive as negative; the universality the subject has reached is allness.
    IstÜbergegangenIn ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, B. Das Urtheil der Reflexion, b. Das partikulare Urtheil"]
    "partikulare Urtheil ist in das universelle übergegangen."
    fn das_partikulare_urtheil_ist_in_das_universelle_übergegangen(PartikularesUrtheil) -> UniversellesUrtheil;

    /// "All men" strips off its form, and "man" is to be said instead.
    GehtÜberIn ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, B. Das Urtheil der Reflexion, c. Das universelle Urtheil"]
    "--Dieser an und für sich seyende Zusammenhang macht die Grundlage eines neuen Urtheils aus;--des Urtheils der Nothwendigkeit."
    fn der_an_und_für_sich_seyende_zusammenhang_ist_die_grundlage_des_urtheils_der_nothwendigkeit(UniversellesUrtheil) -> UrtheilDerNothwendigkeit;

    /// The first, immediate judgment of necessity.
    IstZunächst ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, C. Das Urtheil der Nowthwendigkeit, a. Das kategorische Urtheil"]
    "aber selbst das erste oder unmittelbare Urtheil der Nothwendigkeit;"
    fn das_erste_urtheil_der_nothwendigkeit_ist_das_kategorische(UrtheilDerNothwendigkeit) -> KategorischesUrtheil;

    /// The determinateness the genus has pushed off from itself is to be posited as essential, not as contingent.
    IstÜbergegangenIn ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, C. Das Urtheil der Nowthwendigkeit, a. Das kategorische Urtheil"]
    "ist auf diese Weise in das hypothetische Urtheil übergegangen."
    fn das_kategorische_urtheil_ist_in_das_hypothetische_übergegangen(KategorischesUrtheil) -> HypothetischesUrtheil;

    /// What is truly posited is the universality whose determinations have no subsistence of their own.
    IstBestimmtZu ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, C. Das Urtheil der Nowthwendigkeit, b. Das hypothetische Urtheil"]
    "nur in ihr gesetzte Besonderheiten sind. So ist es das disjunktive Urtheil."
    fn das_hypothetische_urtheil_ist_so_das_disjunktive(HypothetischesUrtheil) -> DisjunktivesUrtheil;

    /// The copula is the concept itself, as posited.
    ErhobenZu ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, C. Das Urtheil der Nowthwendigkeit, c. Das disjunktive Urtheil"]
    "das bloße Urtheil der Nothwendigkeit hat sich damit zum Urtheil des Begriffs erhoben."
    fn das_urtheil_der_nothwendigkeit_hat_sich_zum_urtheil_des_begriffs_erhoben(DisjunktivesUrtheil) -> UrtheilDesBegriffs;

    /// The subject is to be something; whether it is, is at first only asserted.
    IstZunächst ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, D. Das Urtheil des Begriffs, a. Das assertorische Urtheil"]
    "Das Urtheil des Begriffs ist zuerst unmittelbar; so ist es das assertorische Urtheil."
    fn das_urtheil_des_begriffs_ist_zuerst_das_assertorische(UrtheilDesBegriffs) -> AssertorischesUrtheil;

    /// It is still contingent whether the thing answers to its concept or not.
    IstBestimmtZu ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, D. Das Urtheil des Begriffs, a. Das assertorische Urtheil"]
    "Das Urtheil ist daher wesentlich problematisch."
    fn das_assertorische_urtheil_ist_wesentlich_problematisch(AssertorischesUrtheil) -> ProblematischesUrtheil;

    /// The problematic posited as of the matter itself, the matter with how it is made.
    IstGesetztAls ["Zweiter Theil, Erster Abschnitt, Zweites Kapitel, D. Das Urtheil des Begriffs, b. Das problematische Urtheil"]
    "ihrer Beschaffenheit, gesetzt, so ist das Urtheil selbst nicht mehr problematisch, sondern apodiktisch."
    fn die_sache_mit_ihrer_beschaffenheit_gesetzt_ist_das_urtheil_apodiktisch(ProblematischesUrtheil) -> ApodiktischesUrtheil;
}
