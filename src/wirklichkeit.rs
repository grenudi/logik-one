//! Zweites Buch, Dritter Abschnitt: Die Wirklichkeit.
//!
//! So far only its beginning: actuality as what the essential relation has determined itself
//! to. The section itself is not written down yet.

use crate::verhaeltniss::{Inneres, WesentlichesVerhältniß, Äußeres};
use crate::{bestimmungen, gang};

bestimmungen! {
    /// Actuality: the complete interpenetration of reflection into another and reflection into itself.
    Wirklichkeit {
        name: "Wirklichkeit", heute: "Wirklichkeit", englisch: "actuality",
        ort: "Zweiter Abschnitt. Die Erscheinung",
        wortlaut: "die vollkommene Durchdringung beider ist die Wirklichkeit."
    }
}

gang! {
    /// What something is, it is wholly in its outwardness; its essence consists only in being what reveals itself.
    IstBestimmtZu ["Zweiter Abschnitt, Drittes Kapitel, C. Verhältniß des Äußern und Innern"]
    "Das wesentliche Verhältniß hat sich in dieser Identität der Erscheinung mit dem Innern oder dem Wesen zur Wirklichkeit bestimmt."
    fn das_wesentliche_verhältniß_hat_sich_zur_wirklichkeit_bestimmt((Inneres, Äußeres, WesentlichesVerhältniß)) -> Wirklichkeit;
}
