//! Zweites Buch, Erster Abschnitt, Erstes Kapitel: Der Schein.
//!
//! Essence: being that has gone into itself - "das vergangene, aber zeitlos vergangene Seyn".
//! What is left of being over against it is at first the unessential, then mere show; and the
//! show is essence's own shining in itself, reflection. Reflection posits, presupposes what it
//! posits as found, and determines.
//!
//! The Anmerkung on reflection in the usual sense is not written down here.

use crate::maass::{AbsoluteIndifferenz, UmgekehrtesVerhältnißDerFaktoren};
use crate::seyn::Seyn;
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Essence: being that is simple being with itself only through the cancelling of being.
    Wesen {
        name: "Wesen", heute: "Wesen", englisch: "essence",
        ort: "Zweites Buch. Das Wesen",
        wortlaut: "Die Wahrheit des Seyns ist das Wesen."
    }
    /// The essential: essence taken as an immediate, only another Daseyn over against being.
    Wesentliches {
        name: "das Wesentliche", heute: "das Wesentliche", englisch: "the essential",
        ort: "Erster Abschnitt. Das Wesen als Reflexion in ihm selbst",
        wortlaut: "es ist nur wesentliches Daseyn gegen unwesentliches."
    }
    /// The unessential: immediate being, as what is cancelled over against essence.
    Unwesentliches {
        name: "das Unwesentliche", heute: "das Unwesentliche", englisch: "the unessential",
        ort: "Erster Abschnitt, Erstes Kapitel, A. Das Wesentliche und das Unwesentliche",
        wortlaut: "Zugleich aber ist das Seyn im Gegensatze gegen das Wesen, das Unwesentliche,"
    }
    /// Show: the whole remainder of the sphere of being; what has its being only in its being cancelled.
    Schein {
        name: "Schein", heute: "Schein", englisch: "show",
        ort: "Erster Abschnitt, Erstes Kapitel, B. Der Schein",
        wortlaut: "Der Schein ist der ganze Rest, der noch von der Sphäre des Seyns übrig geblieben ist."
    }
    /// Reflection: essence in its own movement, the movement from nothing to nothing and so back to itself.
    Reflexion {
        name: "Reflexion", heute: "Reflexion", englisch: "reflection",
        ort: "Erster Abschnitt, Erstes Kapitel, B. Der Schein",
        wortlaut: "Das Wesen in dieser seiner Selbstbewegung ist die Reflexion."
    }
    /// Positing reflection: immediacy only as a returning.
    SetzendeReflexion {
        name: "setzende Reflexion", heute: "setzende Reflexion", englisch: "positing reflection",
        ort: "Erster Abschnitt, Erstes Kapitel, C. Die Reflexion, 1. Die setzende Reflexion",
        wortlaut: "Sie ist Setzen, insofern sie die Unmittelbarkeit als ein Rückkehren ist;"
    }
    /// Positedness: what Daseyn is in the sphere of essence - a determinateness that is immediately as cancelled.
    Gesetztseyn {
        name: "Gesetztseyn", heute: "Gesetztsein", englisch: "positedness",
        ort: "Erster Abschnitt, Erstes Kapitel, C. Die Reflexion, 3. Bestimmende Reflexion",
        wortlaut: "Dem Daseyn entspricht in der Sphäre des Wesens das Gesetztseyn."
    }
    /// External reflection: it begins from an immediate as found, and what it determines in it stays external to it.
    ÄußereReflexion {
        name: "äußere Reflexion", heute: "äußere Reflexion", englisch: "external reflection",
        ort: "Erster Abschnitt, Erstes Kapitel, C. Die Reflexion, 2. Die äußere Reflexion",
        wortlaut: "Die äußerliche Reflexion setzt also ein Seyn voraus,"
    }
    /// Determining reflection: the unity of positing and external reflection.
    BestimmendeReflexion {
        name: "bestimmende Reflexion", heute: "bestimmende Reflexion", englisch: "determining reflection",
        ort: "Erster Abschnitt, Erstes Kapitel, C. Die Reflexion, 3. Bestimmende Reflexion",
        wortlaut: "Aus diesem Grunde ist die bestimmende Reflexion die außer sich gekommene Reflexion;"
    }
    /// A determination of reflection: positedness that is reflected into itself, and so does not pass over but persists.
    Reflexionsbestimmung {
        name: "Reflexionsbestimmung", heute: "Reflexionsbestimmung", englisch: "determination of reflection",
        ort: "Erster Abschnitt, Erstes Kapitel, C. Die Reflexion, 3. Bestimmende Reflexion",
        wortlaut: "Die Reflexionsbestimmung hingegen hat ihr Andersseyn in sich zurückgenommen."
    }
}

gang! {
    /// Indifference is the contradiction on every side; its determinations are no longer things that are, but only posited.
    WahrheitVon ["Dritter Abschnitt, Drittes Kapitel, C. Übergang in das Wesen"]
    "so ist das Seyn zum Wesen bestimmt,"
    fn das_seyn_ist_zum_wesen_bestimmt((Seyn, AbsoluteIndifferenz, UmgekehrtesVerhältnißDerFaktoren)) -> Wesen;

    /// Taken as only other than being, essence has fallen back into the sphere of Daseyn.
    IstZunächst ["Erster Abschnitt, Erstes Kapitel, A. Das Wesentliche und das Unwesentliche"]
    "so ist das Wesen nicht eigentlich Wesen, sondern nur ein anders bestimmtes Daseyn, das Wesentliche."
    fn das_wesen_als_unmittelbares_genommen_ist_nur_das_wesentliche(Wesen) -> Wesentliches;

    /// Being, over against the essential.
    IstZunächst ["Erster Abschnitt, Erstes Kapitel. Der Schein"]
    "dieß unmittelbare Seyn ist zunächst das Unwesentliche."
    fn das_unmittelbare_seyn_ist_zunächst_das_unwesentliche((Seyn, Wesentliches)) -> Unwesentliches;

    /// Essence is the absolute negativity of being: what is still distinct from it is null in and for itself.
    WahrheitVon ["Erster Abschnitt, Erstes Kapitel, B. Der Schein"]
    "daß das Unwesentliche nur Schein, und daß das Wesen vielmehr den Schein in sich selbst enthält,"
    fn das_unwesentliche_ist_nur_schein(Unwesentliches) -> Schein;

    /// The show is not the show of an other: its two moments are the moments of essence itself.
    IdentitätVon ["Erster Abschnitt, Erstes Kapitel. Der Schein"]
    "Das Scheinen des Wesens in ihm selbst ist die Reflexion."
    fn das_scheinen_des_wesens_in_ihm_selbst_ist_die_reflexion((Wesen, Schein)) -> Reflexion;

    /// There is no other from which or into which it returns.
    IstZunächst ["Erster Abschnitt, Erstes Kapitel, C. Die Reflexion"]
    "Sie ist erstlich setzende Reflexion;"
    fn die_reflexion_ist_erstlich_setzende_reflexion(Reflexion) -> SetzendeReflexion;

    /// Immediacy that is only as the return of the negative into itself.
    BestimmtheitVon ["Erster Abschnitt, Erstes Kapitel, C. Die Reflexion, 1. Die setzende Reflexion"]
    "Dieß ist das Gesetztseyn; die Unmittelbarkeit rein nur als Bestimmtheit oder als sich reflectirend."
    fn die_unmittelbarkeit_nur_als_rückkehr_ist_das_gesetztseyn(SetzendeReflexion) -> Gesetztseyn;

    /// Reflection finds an immediate before it - which only comes to be in being left behind.
    IstBestimmtZu ["Erster Abschnitt, Erstes Kapitel, C. Die Reflexion, 1. Die setzende Reflexion"]
    "sie ist, indem sie nach dieser Bestimmtheit, eine Voraussetzung hat, und von dem Unmittelbaren, als ihrem Andern anfängt, äußere Reflexion."
    fn die_reflexion_die_von_dem_unmittelbaren_als_ihrem_andern_anfängt_ist_äußere_reflexion((SetzendeReflexion, Gesetztseyn)) -> ÄußereReflexion;

    /// What it seemed to begin from as something alien is only in this its beginning.
    EinheitVon ["Erster Abschnitt, Erstes Kapitel, C. Die Reflexion, 2. Die äußere Reflexion"]
    "daß die äußere Reflexion nicht äußere, sondern ebenso sehr immanente Reflexion der Unmittelbarkeit selbst ist;"
    fn die_äußere_reflexion_ist_ebenso_sehr_immanente_und_so_bestimmende_reflexion((SetzendeReflexion, ÄußereReflexion)) -> BestimmendeReflexion;

    /// As presupposed, the negation is reflected into itself.
    IstBestimmtZu ["Erster Abschnitt, Erstes Kapitel, C. Die Reflexion, 3. Bestimmende Reflexion"]
    "So ist das Gesetztseyn Reflexions-Bestimmung."
    fn das_gesetztseyn_als_in_sich_reflektirt_ist_reflexionsbestimmung((BestimmendeReflexion, Gesetztseyn)) -> Reflexionsbestimmung;
}
