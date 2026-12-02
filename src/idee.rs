//! Zweiter Theil, Dritter Abschnitt: Die Idee.
//!
//! The Idea: the adequate concept, the true as such. Life - the living individual, its process
//! with the world it presupposes, the genus. Cognition - analytic, which only takes up what
//! is; synthetic, which grasps the manifold in its unity by definition, division and theorem;
//! and the practical Idea, acting. The absolute Idea, whose content is only the method: the
//! science as a circle that winds its end back into its beginning. There the Logic has gone
//! back to pure being - and the Idea freely releases itself as nature, "die ... Äußerlichkeit
//! des Raums und der Zeit". Time, by his own word, begins where the Logic ends.
//!
//! Written here are the chapters' main notions and the steps between them; the section was read
//! at the opening and close of each part, not line by line. Definition, division and theorem,
//! and the moments of the method, are named and not yet notions of their own.

use crate::begriff::Begriff;
use crate::objektivitaet::{AusgeführterZweck, Objektivität};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// The Idea: the adequate concept; a thing has truth only in so far as it is Idea.
    Idee {
        name: "Idee", heute: "Idee", englisch: "the Idea",
        ort: "Zweiter Theil, Dritter Abschnitt. Die Idee",
        wortlaut: "Die Idee ist der adäquate Begriff, das objektive Wahre, oder das Wahre als solches."
    }
    /// Life: the immediate Idea; the concept that pervades its objectivity and has in it its own means.
    Leben {
        name: "Leben", heute: "Leben", englisch: "life",
        ort: "Zweiter Theil, Dritter Abschnitt, Zweites Kapitel. Die Idee des Erkennens",
        wortlaut: "Das Leben ist die unmittelbare Idee, oder die Idee als ihr noch nicht an sich selbst realisirter Begriff."
    }
    /// The living individual: actual individuality, related to itself and at once really related outward.
    LebendigesIndividuum {
        name: "lebendiges Individuum", heute: "lebendiges Individuum", englisch: "the living individual",
        ort: "Zweiter Theil, Dritter Abschnitt, Erstes Kapitel, A. Das lebendige Individuum",
        wortlaut: "Lebendige als wirkliche Individualität, ein sich auf sich beziehendes Fürsichseyn;"
    }
    /// The life-process: the individual over against the world it presupposes; its drive is the need to cancel that otherness.
    LebensProceß {
        name: "Lebens-Proceß", heute: "Lebensprozess", englisch: "the life-process",
        ort: "Zweiter Theil, Dritter Abschnitt, Erstes Kapitel, B. Der Lebens-Proceß",
        wortlaut: "Bedürfniß, dieß Andersseyn aufzuheben, und sich die Wahrheit jener Gewißheit zu geben."
    }
    /// The genus: in its process the separate individuals perish, and the universal comes to be for itself.
    Gattung {
        name: "Gattung", heute: "Gattung", englisch: "the genus",
        ort: "Zweiter Theil, Dritter Abschnitt, Erstes Kapitel, C. Die Gattung",
        wortlaut: "abgesonderten Einzelnheiten des individuellen Lebens unter;"
    }
    /// Cognition: the Idea in its judgment - the concept that has itself for its object, over against a world it presupposes.
    Erkennen {
        name: "Erkennen", heute: "Erkennen", englisch: "cognition",
        ort: "Zweiter Theil, Dritter Abschnitt, Zweites Kapitel. Die Idee des Erkennens",
        wortlaut: "In ihrem Urtheil ist sie das Erkennen überhaupt."
    }
    /// Analytic cognition: only the taking up of what is; it holds itself back so that the given may show itself.
    AnalytischesErkennen {
        name: "analytisches Erkennen", heute: "analytisches Erkennen", englisch: "analytic cognition",
        ort: "Zweiter Theil, Dritter Abschnitt, Zweites Kapitel, A. Die Idee des Wahren, b. Das synthetische Erkennen",
        wortlaut: "erkennt, und es ist nur das Auffassen dessen, was ist."
    }
    /// Synthetic cognition: grasping the manifold of determinations in their unity; its goal is necessity.
    SynthetischesErkennen {
        name: "synthetisches Erkennen", heute: "synthetisches Erkennen", englisch: "synthetic cognition",
        ort: "Zweiter Theil, Dritter Abschnitt, Zweites Kapitel, A. Die Idee des Wahren, b. Das synthetische Erkennen",
        wortlaut: "synthetische Erkennen geht auf das Begreifen dessen, was ist,"
    }
    /// The practical Idea, acting: the concept as something actual over against the actual.
    PraktischeIdee {
        name: "praktische Idee", heute: "praktische Idee", englisch: "the practical Idea",
        ort: "Zweiter Theil, Dritter Abschnitt, Zweites Kapitel, B. Die Idee des Guten",
        wortlaut: "aber steht er als Wirkliches dem Wirklichen gegenüber;"
    }
    /// The absolute Idea: the identity of the theoretical and the practical; self-knowing truth.
    AbsoluteIdee {
        name: "absolute Idee", heute: "absolute Idee", englisch: "the absolute Idea",
        ort: "Zweiter Theil, Dritter Abschnitt, Drittes Kapitel. Die absolute Idee",
        wortlaut: "die absolute Idee allein ist Seyn, unvergängliches Leben, sich wissende Wahrheit, und ist alle Wahrheit."
    }
    /// The method: the movement of the concept itself; by it the science is a circle of circles.
    Methode {
        name: "Methode", heute: "Methode", englisch: "the method",
        ort: "Zweiter Theil, Dritter Abschnitt, Drittes Kapitel. Die absolute Idee",
        wortlaut: "Wissenschaft als einen in sich geschlungenen Kreis dar,"
    }
    /// Nature: the Idea as the totality in the form of immediate being - the outwardness of space and time. Here the Logic ends.
    Natur {
        name: "Natur", heute: "Natur", englisch: "nature",
        ort: "Zweiter Theil, Dritter Abschnitt, Drittes Kapitel. Die absolute Idee",
        wortlaut: "Äußerlichkeit des Raums und der Zeit."
    }
}

gang! {
    /// The concept is no longer only an ought and a striving, but identical with immediate objectivity.
    IstBestimmtZu ["Zweiter Theil, Zweiter Abschnitt, Drittes Kapitel, C. Der ausgeführte Zweck"]
    "So ist der Begriff nun die Idee."
    fn so_ist_der_begriff_nun_die_idee((AusgeführterZweck, Begriff, Objektivität)) -> Idee;

    /// At first the Idea is again only immediate: a soul that has not yet grasped itself as soul.
    IstZunächst ["Zweiter Theil, Dritter Abschnitt. Die Idee"]
    "erstlich das Leben;"
    fn die_idee_ist_erstlich_das_leben(Idee) -> Leben;

    /// Sensibility, irritability, reproduction: with the last the living posits itself as actual individuality.
    BestimmtheitVon ["Zweiter Theil, Dritter Abschnitt. Die Idee"]
    "die Einzelnheit zur Form ihrer Existenz."
    fn das_leben_hat_die_einzelnheit_zur_form_seiner_existenz(Leben) -> LebendigesIndividuum;

    /// The process shut within the individual passes into the relation to the objectivity it presupposes.
    GehtÜberIn ["Zweiter Theil, Dritter Abschnitt, Erstes Kapitel, A. Das lebendige Individuum"]
    "Individuums eingeschlossene Proceß des Lebens geht in die Beziehung zur vorausgesetzten Objektivität als solcher dadurch über,"
    fn der_proceß_des_lebens_geht_in_die_beziehung_zur_vorausgesetzten_objektivität_über(LebendigesIndividuum) -> LebensProceß;

    /// Going together with the objectivity it presupposed, the individual has cancelled its particularity.
    IstGesetztAls ["Zweiter Theil, Dritter Abschnitt, Erstes Kapitel, B. Der Lebens-Proceß"]
    "Leben, als Gattung gesetzt."
    fn das_lebendige_hat_sich_als_gattung_gesetzt(LebensProceß) -> Gattung;

    /// The Idea that relates itself to itself as Idea.
    HebtSichAufZu ["Zweiter Theil, Dritter Abschnitt, Erstes Kapitel, C. Die Gattung"]
    "dieses Lebens ist das Hervorgehen des Geistes."
    fn der_tod_dieses_lebens_ist_das_hervorgehen_des_geistes(Gattung) -> Erkennen;

    /// Its activity appears limited to removing an outer shell from the object.
    IstZunächst ["Zweiter Theil, Dritter Abschnitt, Zweites Kapitel, A. Die Idee des Wahren"]
    "Dieß Erkennen ist das Analytische."
    fn das_erkennen_als_auffassen_eines_gegebenen_ist_das_analytische(Erkennen) -> AnalytischesErkennen;

    /// The abstract identity it knows as its own is essentially the identity of the distinct.
    GehtÜberIn ["Zweiter Theil, Dritter Abschnitt, Zweites Kapitel, A. Die Idee des Wahren, a. Das analytische Erkennen"]
    "Übergange von der Form der Unmittelbarkeit zur Vermittelung, der abstrakten Identität zum Unterschiede."
    fn das_analytische_erkennen_geht_über_zur_vermittelung(AnalytischesErkennen) -> SynthetischesErkennen;

    /// In necessity the concept has its identity before it, but not itself: its object is not adequate to it.
    GehtÜberIn ["Zweiter Theil, Dritter Abschnitt, Zweites Kapitel, A. Die Idee des Wahren, b. Das synthetische Erkennen"]
    "ist die praktische Idee, das Handeln."
    fn die_idee_als_an_und_für_sich_bestimmter_begriff_ist_die_praktische_idee(SynthetischesErkennen) -> PraktischeIdee;

    /// The good stands in its own way only by its own view of itself.
    IdentitätVon ["Zweiter Theil, Dritter Abschnitt, Drittes Kapitel. Die absolute Idee"]
    "Die absolute Idee, wie sich ergeben hat, ist die Identität der theoretischen und der praktischen,"
    fn die_absolute_idee_ist_die_identität_der_theoretischen_und_der_praktischen((SynthetischesErkennen, PraktischeIdee)) -> AbsoluteIdee;

    /// What remains to be considered is not a content but the universal of its form.
    BestimmtheitVon ["Zweiter Theil, Dritter Abschnitt, Drittes Kapitel. Die absolute Idee"]
    "somit nicht ein Inhalt als solcher, sondern das Allgemeine seiner Form,--das ist die Methode."
    fn das_allgemeine_der_form_der_absoluten_idee_ist_die_methode(AbsoluteIdee) -> Methode;

    /// Not a having-become and passing-over: the Idea, sure of itself and at rest in itself, lets itself go.
    EntlässtSichIn ["Zweiter Theil, Dritter Abschnitt, Drittes Kapitel. Die absolute Idee"]
    "ist also hier vielmehr so zu fassen, daß die Idee sich selbst frei entläßt, ihrer absolut sicher und in sich ruhend."
    fn die_idee_entläßt_sich_selbst_frei_als_natur((AbsoluteIdee, Methode)) -> Natur;
}
