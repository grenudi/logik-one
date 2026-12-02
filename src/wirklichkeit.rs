//! Zweites Buch, Dritter Abschnitt, Erstes und Zweites Kapitel: Das Absolute. Die Wirklichkeit.
//!
//! Actuality: the unity of essence and existence - what is itself in its outwardness. The
//! absolute, which an external reflection only arrives at; attribute and mode. Then actuality
//! proper: what is actual is possible; what is only possible could as well be otherwise, and
//! that is contingency; the circle of conditions that are really there is real possibility, and
//! under them nothing else can follow; and absolute necessity, which is because it is.
//!
//! The Anmerkung on Spinoza and Leibniz is not written down here.

use crate::verhaeltniss::{Inneres, WesentlichesVerhältniß, Äußeres};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Actuality: the complete interpenetration of reflection into another and reflection into itself.
    Wirklichkeit {
        name: "Wirklichkeit", heute: "Wirklichkeit", englisch: "actuality",
        ort: "Zweiter Abschnitt. Die Erscheinung",
        wortlaut: "die vollkommene Durchdringung beider ist die Wirklichkeit."
    }
    /// The absolute: the absolute unity of inner and outer, in which every determinateness has dissolved.
    Absolutes {
        name: "das Absolute", heute: "das Absolute", englisch: "the absolute",
        ort: "Dritter Abschnitt, Erstes Kapitel, A. Die Auslegung des Absoluten",
        wortlaut: "Das Absolute selbst ist die absolute Einheit beider;"
    }
    /// The attribute: the absolute in one determinateness - the absolute only of an external reflection.
    Attribut {
        name: "Attribut", heute: "Attribut", englisch: "the attribute",
        ort: "Dritter Abschnitt, Erstes Kapitel, B. Das absolute Attribut",
        wortlaut: "Das Attribut ist das nur relative Absolute,"
    }
    /// The mode: mere way and manner - and just so the absolute's own reflecting movement, its showing of itself.
    Modus {
        name: "Modus", heute: "Modus", englisch: "the mode",
        ort: "Dritter Abschnitt, Erstes Kapitel, C. Der Modus des Absoluten",
        wortlaut: "Die wahrhafte Bedeutung des Modus ist daher, daß er die reflektirende eigene Bewegung des Absoluten ist;"
    }
    /// Possibility: actuality reflected into itself; only possible, so its opposite is possible as well.
    Möglichkeit {
        name: "Möglichkeit", heute: "Möglichkeit", englisch: "possibility",
        ort: "Dritter Abschnitt, Zweites Kapitel, A. Zufälligkeit oder formelle Wirklichkeit, Möglichkeit und Nothwendigkeit",
        wortlaut: "Diese Möglichkeit ist die in sich reflektirte Wirklichkeit."
    }
    /// Contingency: an actual that is at the same time determined as only possible.
    Zufälligkeit {
        name: "Zufälligkeit", heute: "Zufälligkeit", englisch: "contingency",
        ort: "Dritter Abschnitt, Zweites Kapitel, A. Zufälligkeit oder formelle Wirklichkeit, Möglichkeit und Nothwendigkeit",
        wortlaut: "Das Zufällige hat also darum keinen Grund, weil es zufällig ist; und ebenso wohl hat es einen Grund, darum weil es zufällig ist."
    }
    /// Necessity: actuality identical with itself in its possibility.
    Nothwendigkeit {
        name: "Nothwendigkeit", heute: "Notwendigkeit", englisch: "necessity",
        ort: "Dritter Abschnitt, Zweites Kapitel, A. Zufälligkeit oder formelle Wirklichkeit, Möglichkeit und Nothwendigkeit",
        wortlaut: "Das Nothwendige ist ein Wirkliches; so ist es als unmittelbares, Grundloses;"
    }
    /// Real actuality: what is actual can act; it makes itself known by what it brings forth.
    RealeWirklichkeit {
        name: "reale Wirklichkeit", heute: "reale Wirklichkeit", englisch: "real actuality",
        ort: "Dritter Abschnitt, Zweites Kapitel, B. Relative Nothwendigkeit oder reale Wirklichkeit, Möglichkeit und Nothwendigkeit",
        wortlaut: "Was wirklich ist, kann wirken; seine Wirklichkeit giebt Etwas kund durch das, was es hervorbringt."
    }
    /// Real possibility: the manifold of circumstances that are there and bear on a matter; the whole of its conditions.
    RealeMöglichkeit {
        name: "reale Möglichkeit", heute: "reale Möglichkeit", englisch: "real possibility",
        ort: "Dritter Abschnitt, Zweites Kapitel, B. Relative Nothwendigkeit oder reale Wirklichkeit, Möglichkeit und Nothwendigkeit",
        wortlaut: "Die reale Möglichkeit einer Sache ist daher die daseyende Mannigfaltigkeit von Umständen, die sich auf sie beziehen."
    }
    /// Real necessity: under these conditions and circumstances nothing else can follow; and it is relative, since it begins from the contingent.
    RealeNothwendigkeit {
        name: "reale Nothwendigkeit", heute: "reale Notwendigkeit", englisch: "real necessity",
        ort: "Dritter Abschnitt, Zweites Kapitel, B. Relative Nothwendigkeit oder reale Wirklichkeit, Möglichkeit und Nothwendigkeit",
        wortlaut: "Was daher real möglich ist, das kann nicht mehr anders seyn;"
    }
    /// Absolute necessity: it is because it is; it has only itself for ground and condition. It is blind.
    AbsoluteNothwendigkeit {
        name: "absolute Nothwendigkeit", heute: "absolute Notwendigkeit", englisch: "absolute necessity",
        ort: "Dritter Abschnitt, Zweites Kapitel, C. Absolute Nothwendigkeit",
        wortlaut: "Das schlechthin Nothwendige ist nur, weil es ist; es hat sonst keine Bedingung, noch Grund."
    }
}

gang! {
    /// What something is, it is wholly in its outwardness; its essence consists only in being what reveals itself.
    IstBestimmtZu ["Zweiter Abschnitt, Drittes Kapitel, C. Verhältniß des Äußern und Innern"]
    "Das wesentliche Verhältniß hat sich in dieser Identität der Erscheinung mit dem Innern oder dem Wesen zur Wirklichkeit bestimmt."
    fn das_wesentliche_verhältniß_hat_sich_zur_wirklichkeit_bestimmt((Inneres, Äußeres, WesentlichesVerhältniß)) -> Wirklichkeit;

    /// As a unity in which the form has cancelled itself.
    IstZunächst ["Dritter Abschnitt. Die Wirklichkeit"]
    "Diese Wirklichkeit aber ist zunächst das Absolute als solches;"
    fn die_wirklichkeit_ist_zunächst_das_absolute_als_solches(Wirklichkeit) -> Absolutes;

    /// The absolute that is only arrived at, as absolute identity, is itself determinate.
    IstBestimmtZu ["Dritter Abschnitt, Erstes Kapitel, A. Die Auslegung des Absoluten"]
    "Es ist daher nicht das Absolut-Absolute, sondern das Absolute in einer Bestimmtheit, oder es ist Attribut."
    fn das_absolute_in_einer_bestimmtheit_ist_attribut(Absolutes) -> Attribut;

    /// The form by which the absolute would be attribute is null in itself.
    IstGesetztAls ["Dritter Abschnitt, Erstes Kapitel, B. Das absolute Attribut"]
    "ist zugleich gesetzt, ein an sich selbst Nichtiges, ein äußerlicher Schein, oder bloße Art und Weise zu seyn."
    fn die_form_des_attributs_ist_gesetzt_als_bloße_art_und_weise(Attribut) -> Modus;

    /// The content of the absolute is just this: to manifest itself.
    IstBestimmtZu ["Dritter Abschnitt, Erstes Kapitel, C. Der Modus des Absoluten"]
    "ist nur als absolutes sich für sich selbst Manifestiren; es ist so Wirklichkeit."
    fn das_absolute_als_sich_für_sich_selbst_manifestiren_ist_wirklichkeit((Absolutes, Modus)) -> Wirklichkeit;

    /// What is actual is possible.
    UnterschiedAn ["Dritter Abschnitt, Zweites Kapitel, A. Zufälligkeit oder formelle Wirklichkeit, Möglichkeit und Nothwendigkeit"]
    "so enthält sie unmittelbar das Ansichseyn oder die Möglichkeit."
    fn die_wirklichkeit_enthält_unmittelbar_die_möglichkeit(Wirklichkeit) -> Möglichkeit;

    /// In the possible A the possible not-A is contained too.
    EinheitVon ["Dritter Abschnitt, Zweites Kapitel, A. Zufälligkeit oder formelle Wirklichkeit, Möglichkeit und Nothwendigkeit"]
    "Diese Einheit der Möglichkeit und Wirklichkeit ist die Zufälligkeit."
    fn die_einheit_der_möglichkeit_und_wirklichkeit_ist_die_zufälligkeit((Wirklichkeit, Möglichkeit)) -> Zufälligkeit;

    /// Each turns over immediately into the other, and in that goes together with itself.
    IdentitätVon ["Dritter Abschnitt, Zweites Kapitel, A. Zufälligkeit oder formelle Wirklichkeit, Möglichkeit und Nothwendigkeit"]
    "und diese Identität derselben einer in der andern ist die Nothwendigkeit."
    fn die_identität_der_wirklichkeit_und_möglichkeit_einer_in_der_andern_ist_die_nothwendigkeit((Zufälligkeit, Wirklichkeit, Möglichkeit)) -> Nothwendigkeit;

    /// The unity, now indifferent to its differences of form, has a content.
    IstBestimmtZu ["Dritter Abschnitt, Zweites Kapitel, B. Relative Nothwendigkeit oder reale Wirklichkeit, Möglichkeit und Nothwendigkeit"]
    "Diese Wirklichkeit ist reale Wirklichkeit."
    fn die_nothwendigkeit_die_einen_inhalt_hat_ist_reale_wirklichkeit(Nothwendigkeit) -> RealeWirklichkeit;

    /// One looks into the determinations, circumstances, conditions of a matter to know its possibility.
    UnterschiedAn ["Dritter Abschnitt, Zweites Kapitel, B. Relative Nothwendigkeit oder reale Wirklichkeit, Möglichkeit und Nothwendigkeit"]
    "Die reale Wirklichkeit hat nun gleichfalls die Möglichkeit unmittelbar an ihr selbst."
    fn die_reale_wirklichkeit_hat_die_reale_möglichkeit_an_ihr_selbst(RealeWirklichkeit) -> RealeMöglichkeit;

    /// When all the conditions of a matter are completely there, it steps into actuality.
    HebtSichAufZu ["Dritter Abschnitt, Zweites Kapitel, B. Relative Nothwendigkeit oder reale Wirklichkeit, Möglichkeit und Nothwendigkeit"]
    "Die Negation der realen Möglichkeit ist somit ihre Identität mit sich:"
    fn die_sich_aufhebende_reale_möglichkeit_ist_die_reale_nothwendigkeit(RealeMöglichkeit) -> RealeNothwendigkeit;

    /// Real necessity has contingency in it; it is necessity itself that determines itself as contingency.
    WahrheitVon ["Dritter Abschnitt, Zweites Kapitel, C. Absolute Nothwendigkeit"]
    "Die absolute Nothwendigkeit ist also die Wahrheit, in welche Wirklichkeit und Möglichkeit überhaupt, so wie die formelle und reale Nothwendigkeit zurückgeht."
    fn die_absolute_nothwendigkeit_ist_die_wahrheit_der_formellen_und_realen((RealeNothwendigkeit, Zufälligkeit)) -> AbsoluteNothwendigkeit;
}
