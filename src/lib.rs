//! Hegel's *Wissenschaft der Logik*, written down as Rust.
//!
//! Each notion (eine **Bestimmung**) is a type. Each relation between notions is a function from the
//! notions it starts from to the notion it arrives at, named in Hegel's own words. A value of a
//! notion's type cannot be made from outside its module: the only way to hold an `Etwas` is to have
//! come the whole way from [`seyn::Seyn::anfang`]. So the order of the derivation is not a comment
//! beside the code - it is what the compiler checks.
//!
//! Every notion and every relation carries the place in the work where it is said and Hegel's
//! wording there; the tests look each wording up in the German text kept in `text/`.
//!
//! What compiling proves: the bookkeeping - that nothing is used before it was reached, that every
//! step names where it comes from. What it does not prove: that Hegel's arguments hold.

pub mod begriff;
pub mod daseyn;
pub mod erscheinung;
pub mod existenz;
pub mod fuersichseyn;
pub mod grund;
pub mod idee;
pub mod maass;
pub mod objektivitaet;
pub mod quantitaet;
pub mod schluss;
pub mod seyn;
pub mod substanz;
pub mod urtheil;
pub mod verhaeltniss;
pub mod wesen;
pub mod wesenheiten;
pub mod wirklichkeit;

/// A notion of the Logic, as a type: its name as printed, today's spelling, an English word for
/// it, the place in the work where it is introduced, and Hegel's wording there.
pub trait Bestimmung: Copy {
    /// The name as the text prints it (the spelling of the edition: Seyn, Daseyn).
    const NAME: &'static str;
    /// Today's German spelling.
    const HEUTE: &'static str;
    /// An English word for it.
    const ENGLISCH: &'static str;
    /// Where in the work it is introduced.
    const ORT: &'static str;
    /// Hegel's wording at that place.
    const WORTLAUT: &'static str;
}

/// A notion as a row: what [`Bestimmung`] says of a type, as data that can be listed and asked.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Eintrag {
    /// The Rust type's name.
    pub typ: &'static str,
    pub name: &'static str,
    pub heute: &'static str,
    pub englisch: &'static str,
    pub ort: &'static str,
    pub wortlaut: &'static str,
}

/// The kinds of relation between notions, each named by the words Hegel uses for it in the part
/// of the work read so far.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Art {
    /// "nicht übergeht, sondern übergegangen ist": the one has passed over into the other.
    IstÜbergegangenIn,
    /// "ihre Wahrheit ist ...": the truth of the two is a third.
    WahrheitVon,
    /// "sinken ... zu Momenten herab": a moment of a whole.
    MomentVon,
    /// "hebt sich auf": it cancels itself and is kept in what results.
    HebtSichAufZu,
    /// "seine Bestimmtheit ist ...": the determinateness of a notion, taken by itself.
    BestimmtheitVon,
    /// "an dieser ... ist der Unterschied": a difference found in a notion.
    UnterschiedAn,
    /// "die erste Negation der Negation": the cancelling of a difference, as a new immediate.
    NegationDerNegationVon,
    /// "als Negatives des Etwas bestimmt": the negative of a notion, itself a notion of the same kind.
    NegativesVon,
    /// "ein Übergehen, dessen Momente selbst Etwas sind": a passing-over between the two.
    ÜbergehenZwischen,
    /// "identisch mit seinem Ansich": the identity of two moments, as a new determinateness.
    IdentitätVon,
    /// "geht ... über": passes over into the other.
    GehtÜberIn,
    /// "fällt in": falls within the other.
    FälltIn,
    /// "die sie ... zusammenschließt und ebenso von einander ... abscheidet": joins and divides the two.
    SchließtZusammenUndScheidet,
    /// "gesetzt als der Widerspruch seiner selbst": the same, posited with its contradiction.
    GesetztAlsWiderspruch,
    /// "in qualitativer Beziehung von Anderen zu einander gesetzt": set over against its other, as an other.
    InQualitativerBeziehung,
    /// "welche als ... auftritt": comes on the scene as.
    TrittAufAls,
    /// "die negative Beziehung des Eins auf sich": its negative relation to itself.
    NegativeBeziehungAufSich,
    /// "in ihm Einheit der ... überhaupt": the unity of the two.
    EinheitVon,
    /// "so gesetzt ist sie nicht mehr nur Moment, sondern ganze Quantität": the same, posited as.
    IstGesetztAls,
    /// "es verfällt ... in den unendlichen Progreß": falls into.
    VerfälltIn,
    /// "ist zunächst ...": what a notion is at first, as an immediate.
    IstZunächst,
    /// "Das Verhältniß ist hiermit zum Potenzenverhältniß bestimmt": is determined to.
    IstBestimmtZu,
    /// "Das Maaß geht damit im Maaßlosen zu Grunde": perishes in.
    GehtZuGrundeIn,
    /// "zu Zuständen herabgesetzt": reduced to.
    HerabgesetztZu,
    /// "Die Identität zerfällt an ihr selbst in Verschiedenheit": falls apart into.
    ZerfälltIn,
    /// "in seinen Grund zurückgegangen": has gone back into.
    GehtZurückIn,
    /// "der Grund setzt eine Bedingung voraus": presupposes.
    SetztVoraus,
    /// "Die Ursache erlischt in ihrer Wirkung": is extinguished in.
    ErlischtIn,
    /// "die Nothwendigkeit zur Freiheit erhoben ist": is raised to.
    ErhobenZu,
    /// "daß die Idee sich selbst frei entläßt": freely releases itself as.
    EntlässtSichIn,
}

impl Art {
    /// The relation in Hegel's words, to be read between source and result; `mehrere` when it
    /// starts from more than one notion.
    pub fn in_worten(self, mehrere: bool) -> &'static str {
        match (self, mehrere) {
            (Art::IstÜbergegangenIn, false) => "ist übergegangen in",
            (Art::IstÜbergegangenIn, true) => "sind übergegangen in",
            (Art::WahrheitVon, false) => "hat zu seiner Wahrheit",
            (Art::WahrheitVon, true) => "haben zu ihrer Wahrheit",
            (Art::MomentVon, false) => "hat zum Moment",
            (Art::MomentVon, true) => "haben zum Moment",
            (Art::HebtSichAufZu, false) => "hebt sich auf in",
            (Art::HebtSichAufZu, true) => "heben sich auf in",
            (Art::BestimmtheitVon, false) => "hat zur Bestimmtheit",
            (Art::BestimmtheitVon, true) => "haben zur Bestimmtheit",
            (Art::UnterschiedAn, false) => "hat an ihm den Unterschied",
            (Art::UnterschiedAn, true) => "haben an ihnen den Unterschied",
            (Art::NegationDerNegationVon, false) => "ist aufgehoben in",
            (Art::NegationDerNegationVon, true) => "sind aufgehoben in",
            (Art::NegativesVon, false) => "hat zu seinem Negativen",
            (Art::NegativesVon, true) => "haben zu ihrem Negativen",
            (Art::ÜbergehenZwischen, false) => "geht über als",
            (Art::ÜbergehenZwischen, true) => "gehen ineinander über als",
            (Art::IdentitätVon, false) => "ist identisch als",
            (Art::IdentitätVon, true) => "sind identisch als",
            (Art::GehtÜberIn, false) => "geht über in",
            (Art::GehtÜberIn, true) => "gehen über in",
            (Art::FälltIn, false) => "fällt in",
            (Art::FälltIn, true) => "fallen in",
            (Art::SchließtZusammenUndScheidet, false) => {
                "wird zusammengeschlossen und geschieden durch"
            }
            (Art::SchließtZusammenUndScheidet, true) => {
                "werden zusammengeschlossen und geschieden durch"
            }
            (Art::GesetztAlsWiderspruch, false) => "als Widerspruch seiner selbst gesetzt ist",
            (Art::GesetztAlsWiderspruch, true) => "als Widerspruch gesetzt sind",
            (Art::InQualitativerBeziehung, false) => "gegen sein Anderes gesetzt ist",
            (Art::InQualitativerBeziehung, true) => {
                "in qualitativer Beziehung zueinander gesetzt sind"
            }
            (Art::TrittAufAls, false) => "tritt auf als",
            (Art::TrittAufAls, true) => "treten auf als",
            (Art::NegativeBeziehungAufSich, false) => "hat zu seiner negativen Beziehung auf sich",
            (Art::NegativeBeziehungAufSich, true) => "haben zu ihrer negativen Beziehung auf sich",
            (Art::EinheitVon, false) => "hat seine Einheit in",
            (Art::EinheitVon, true) => "haben ihre Einheit in",
            (Art::IstGesetztAls, false) => "ist gesetzt als",
            (Art::IstGesetztAls, true) => "sind gesetzt als",
            (Art::VerfälltIn, false) => "verfällt in",
            (Art::VerfälltIn, true) => "verfallen in",
            (Art::IstZunächst, false) => "ist zunächst",
            (Art::IstZunächst, true) => "sind zunächst",
            (Art::IstBestimmtZu, false) => "ist bestimmt zu",
            (Art::IstBestimmtZu, true) => "sind bestimmt zu",
            (Art::GehtZuGrundeIn, false) => "geht zu Grunde in",
            (Art::GehtZuGrundeIn, true) => "gehen zu Grunde in",
            (Art::HerabgesetztZu, false) => "ist herabgesetzt zu",
            (Art::HerabgesetztZu, true) => "sind herabgesetzt zu",
            (Art::ZerfälltIn, false) => "zerfällt in",
            (Art::ZerfälltIn, true) => "zerfallen in",
            (Art::GehtZurückIn, false) => "geht zurück in",
            (Art::GehtZurückIn, true) => "gehen zurück in",
            (Art::SetztVoraus, false) => "setzt voraus",
            (Art::SetztVoraus, true) => "setzen voraus",
            (Art::ErlischtIn, false) => "erlischt in",
            (Art::ErlischtIn, true) => "erlöschen in",
            (Art::ErhobenZu, false) => "ist erhoben zu",
            (Art::ErhobenZu, true) => "sind erhoben zu",
            (Art::EntlässtSichIn, false) => "entläßt sich frei als",
            (Art::EntlässtSichIn, true) => "entlassen sich frei als",
        }
    }
}

/// One relation between notions: its kind, the notion or notions it starts from, the notion it
/// arrives at, where it is said, Hegel's wording, and the name of the function that is this step.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Beziehung {
    pub art: Art,
    /// The source type or types, as written in the function's signature: `Seyn` or `(Seyn, Nichts)`.
    pub von: &'static str,
    pub nach: &'static str,
    pub ort: &'static str,
    pub wortlaut: &'static str,
    pub funktion: &'static str,
}

impl Beziehung {
    /// The source types by name, one or several.
    pub fn quellen(&self) -> Vec<&'static str> {
        self.von
            .trim_matches(|c| c == '(' || c == ')')
            .split(',')
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect()
    }
}

/// Declares the notions of one module: for each a type nobody outside the module can construct,
/// its [`Bestimmung`], and its row in the module's `BESTIMMUNGEN`.
#[macro_export]
macro_rules! bestimmungen {
    ( $( $(#[$m:meta])* $typ:ident { name: $n:literal, heute: $h:literal, englisch: $e:literal, ort: $o:literal, wortlaut: $w:literal } )* ) => {
        $(
            $(#[$m])*
            #[derive(Debug, Clone, Copy, PartialEq, Eq)]
            pub struct $typ(());
            impl $crate::Bestimmung for $typ {
                const NAME: &'static str = $n;
                const HEUTE: &'static str = $h;
                const ENGLISCH: &'static str = $e;
                const ORT: &'static str = $o;
                const WORTLAUT: &'static str = $w;
            }
        )*
        /// The notions this module introduces, in the order of the text.
        pub const BESTIMMUNGEN: &[$crate::Eintrag] = &[
            $( $crate::Eintrag { typ: stringify!($typ), name: $n, heute: $h, englisch: $e, ort: $o, wortlaut: $w } ),*
        ];
    };
}

/// Declares the steps of one module: each a function from the notion or notions it starts from to
/// the notion it arrives at, and its row in the module's `BEZIEHUNGEN`. A step can only be
/// declared in the module of the notion it arrives at, since only there can that notion be made.
#[macro_export]
macro_rules! gang {
    ( $( $(#[$m:meta])* $art:ident [$ort:literal] $wortlaut:literal fn $name:ident ( $von:ty ) -> $nach:ident ; )* ) => {
        $(
            $(#[$m])*
            #[doc = ""]
            #[doc = concat!("> ", $wortlaut)]
            #[doc = ""]
            #[doc = concat!("(", $ort, ")")]
            pub fn $name(_: $von) -> $nach { $nach(()) }
        )*
        /// The steps this module takes, in the order of the text.
        pub const BEZIEHUNGEN: &[$crate::Beziehung] = &[
            $( $crate::Beziehung { art: $crate::Art::$art, von: stringify!($von), nach: stringify!($nach), ort: $ort, wortlaut: $wortlaut, funktion: stringify!($name) } ),*
        ];
    };
}

/// The notion the science begins with: the one that is taken up, not arrived at.
pub const ANFANG: &str = "Seyn";

/// Every notion written down so far, in the order of the text.
pub fn bestimmungen() -> Vec<Eintrag> {
    [
        seyn::BESTIMMUNGEN,
        daseyn::BESTIMMUNGEN,
        fuersichseyn::BESTIMMUNGEN,
        quantitaet::BESTIMMUNGEN,
        maass::BESTIMMUNGEN,
        wesen::BESTIMMUNGEN,
        wesenheiten::BESTIMMUNGEN,
        grund::BESTIMMUNGEN,
        existenz::BESTIMMUNGEN,
        erscheinung::BESTIMMUNGEN,
        verhaeltniss::BESTIMMUNGEN,
        wirklichkeit::BESTIMMUNGEN,
        substanz::BESTIMMUNGEN,
        begriff::BESTIMMUNGEN,
        urtheil::BESTIMMUNGEN,
        schluss::BESTIMMUNGEN,
        objektivitaet::BESTIMMUNGEN,
        idee::BESTIMMUNGEN,
    ]
    .concat()
}

/// Every relation written down so far, in the order of the text.
pub fn beziehungen() -> Vec<Beziehung> {
    [
        seyn::BEZIEHUNGEN,
        daseyn::BEZIEHUNGEN,
        fuersichseyn::BEZIEHUNGEN,
        quantitaet::BEZIEHUNGEN,
        maass::BEZIEHUNGEN,
        wesen::BEZIEHUNGEN,
        wesenheiten::BEZIEHUNGEN,
        grund::BEZIEHUNGEN,
        existenz::BEZIEHUNGEN,
        erscheinung::BEZIEHUNGEN,
        verhaeltniss::BEZIEHUNGEN,
        wirklichkeit::BEZIEHUNGEN,
        substanz::BEZIEHUNGEN,
        begriff::BEZIEHUNGEN,
        urtheil::BEZIEHUNGEN,
        schluss::BEZIEHUNGEN,
        objektivitaet::BEZIEHUNGEN,
        idee::BEZIEHUNGEN,
    ]
    .concat()
}

/// The notions reachable from `anfang` by following relations forward, in the order reached.
pub fn erreichbar_von(anfang: &str) -> Vec<&'static str> {
    let alle = beziehungen();
    let mut erreicht: Vec<&'static str> = Vec::new();
    if let Some(e) = bestimmungen().iter().find(|e| e.typ == anfang) {
        erreicht.push(e.typ);
    }
    loop {
        let vorher = erreicht.len();
        for b in &alle {
            let quellen = b.quellen();
            if !erreicht.contains(&b.nach) && quellen.iter().all(|q| erreicht.contains(q)) {
                erreicht.push(b.nach);
            }
        }
        if erreicht.len() == vorher {
            return erreicht;
        }
    }
}

/// The steps by which `ziel` is reached from the beginning: every relation needed, each after
/// the relations its sources need, in the order of the text.
pub fn weg_zu(ziel: &str) -> Vec<Beziehung> {
    let alle = beziehungen();
    let mut nötig: Vec<&str> = vec![ziel];
    let mut i = 0;
    while i < nötig.len() {
        // the first relation in the text that arrives at this notion is how it is first reached;
        // the beginning is not arrived at
        if nötig[i] != ANFANG
            && let Some(b) = alle.iter().find(|b| b.nach == nötig[i])
        {
            for q in b.quellen() {
                if !nötig.contains(&q) {
                    nötig.push(q);
                }
            }
        }
        i += 1;
    }
    let mut erster_schritt: Vec<Beziehung> = Vec::new();
    for b in &alle {
        if b.nach != ANFANG
            && nötig.contains(&b.nach)
            && !erster_schritt.iter().any(|e| e.nach == b.nach)
        {
            erster_schritt.push(*b);
        }
    }
    erster_schritt
}
