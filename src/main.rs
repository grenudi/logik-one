//! Runs the Logic as far as it is written down, and answers questions about it.
//!
//!   logik                 walk the derivation, step by step, in Hegel's words
//!   logik tabelle         the notions and the relations as Markdown tables
//!   logik mermaid         the relations as a diagram
//!   logik seite           diagram and tables as one page (GANG.md)
//!   logik daten           notions and relations as data, one JSON object per line
//!   logik weg NOTION      the steps by which a notion is reached from the beginning
//!   logik was NOTION      what a notion comes from and what it passes into

use logik::begriff::*;
use logik::daseyn::*;
use logik::erscheinung::*;
use logik::existenz::*;
use logik::fuersichseyn::*;
use logik::grund::*;
use logik::idee::*;
use logik::maass::*;
use logik::objektivitaet::*;
use logik::quantitaet::*;
use logik::schluss::*;
use logik::seyn::*;
use logik::substanz::*;
use logik::urtheil::*;
use logik::verhaeltniss::*;
use logik::wesen::*;
use logik::wesenheiten::*;
use logik::wirklichkeit::*;
use logik::{Beziehung, Eintrag, bestimmungen, beziehungen, weg_zu};

/// The derivation itself, as a chain of calls. It compiles only in this order: no notion can be
/// used before the step that arrives at it. Returns the last notion reached.
fn der_gang() -> Seyn {
    let seyn = Seyn::anfang();
    let nichts = das_seyn_das_unbestimmte_unmittelbare_ist_in_der_that_nichts(seyn);
    let seyn = das_nichts_ist_dasselbe_was_das_reine_seyn_ist(nichts);
    let werden = die_wahrheit_des_seyns_und_des_nichts_ist_das_werden((seyn, nichts));
    let vergehen = das_werden_vom_seyn_anfangend_ist_vergehen(werden);
    let entstehen = das_werden_vom_nichts_anfangend_ist_entstehen(werden);

    let daseyn =
        das_werden_sinkt_in_ein_ruhiges_resultat_zusammen_das_daseyn((werden, entstehen, vergehen));
    let qualität = die_bestimmtheit_des_daseyns_ist_seyende_bestimmtheit_qualität(daseyn);
    let realität = die_qualität_als_seyende_geltend_ist_die_realität(qualität);
    let negation = die_qualität_mit_einer_verneinung_behaftet_ist_die_negation(qualität);
    let etwas = das_etwas_ist_die_erste_negation_der_negation((realität, negation));

    let anderes = das_negative_des_etwas_ist_ein_anderes(etwas);
    let veränderung = das_etwas_als_werden_ist_veränderung((etwas, anderes));
    let seyn_für_anderes =
        das_etwas_in_beziehung_auf_sein_andersseyn_ist_seyn_für_anderes((etwas, anderes));
    let ansichseyn = das_seyn_im_etwas_ist_ansichseyn(etwas);

    let bestimmung = ansichseyn_und_seyn_für_anderes_identisch_sind_die_bestimmung((
        ansichseyn,
        seyn_für_anderes,
    ));
    let beschaffenheit = die_bestimmung_geht_in_beschaffenheit_über(bestimmung);
    let bestimmung = die_beschaffenheit_geht_in_bestimmung_über(beschaffenheit);
    let beschaffenheit = die_veränderung_fällt_in_die_beschaffenheit(veränderung);
    let grenze = was_etwas_und_anderes_zusammenschließt_und_abscheidet_ist_die_grenze((
        bestimmung,
        beschaffenheit,
        etwas,
        anderes,
    ));

    let endliches = etwas_mit_seiner_immanenten_grenze_ist_das_endliche((etwas, grenze));
    let schranke = die_grenze_des_endlichen_ist_schranke((endliches, grenze));
    let sollen = die_bestimmung_des_endlichen_ist_sollen((endliches, bestimmung));
    let unendliches =
        sollen_und_schranke_gehen_über_sich_hinaus_in_das_unendliche((sollen, schranke));

    let schlecht_unendliches =
        das_unendliche_gegen_das_endliche_gesetzt_ist_das_schlecht_unendliche((
            unendliches,
            endliches,
        ));
    let wechselbestimmung = endliches_und_schlecht_unendliches_bestimmen_sich_wechselseitig((
        endliches,
        schlecht_unendliches,
    ));
    let progreß =
        die_wechselbestimmung_tritt_als_der_progreß_ins_unendliche_auf(wechselbestimmung);
    let wahrhaft_unendliches =
        endliches_und_schlecht_unendliches_als_momente_eines_processes_sind_das_wahrhafte_unendliche((
            progreß,
            endliches,
            schlecht_unendliches,
        ));
    let idealität = die_qualität_der_unendlichkeit_ist_die_idealität(wahrhaft_unendliches);

    let fürsichseyn = die_sich_auf_sich_beziehende_negation_ist_das_fürsichseyn((
        wahrhaft_unendliches,
        idealität,
    ));
    let seyn_für_eines = das_moment_des_daseyns_im_fürsichseyn_ist_seyn_für_eines(fürsichseyn);
    let eins =
        die_momente_des_fürsichseyns_sinken_zusammen_in_das_eins((fürsichseyn, seyn_für_eines));
    let leeres = die_qualität_des_eins_in_seiner_unmittelbarkeit_ist_das_leere(eins);
    let repulsion = die_negative_beziehung_des_eins_auf_sich_ist_repulsion(eins);
    let viele_eins = das_eins_ist_werden_zu_vielen_eins((eins, leeres, repulsion));
    let attraktion = die_repulsion_geht_in_attraktion_über((repulsion, viele_eins));
    let eines_eins =
        repulsion_und_attraktion_haben_ihre_einheit_im_einen_eins((repulsion, attraktion));
    let quantität = repulsion_und_attraktion_sinken_zusammen_in_die_quantität((
        eines_eins, repulsion, attraktion,
    ));
    let kontinuität =
        die_attraktion_ist_in_der_quantität_das_moment_der_kontinuität((quantität, attraktion));
    let diskretion = die_repulsion_ist_in_der_quantität_das_moment_der_diskretion((
        quantität,
        repulsion,
        kontinuität,
    ));
    let quantität =
        die_quantität_ist_die_einheit_der_kontinuität_und_diskretion((kontinuität, diskretion));
    let kontinuirliche_größe =
        die_kontinuität_als_einheit_des_diskreten_gesetzt_ist_kontinuirliche_größe((
            quantität,
            kontinuität,
        ));
    let diskrete_größe =
        die_quantität_in_ihrer_immanenten_bestimmtheit_dem_eins_gesetzt_ist_diskrete_größe((
            quantität, diskretion, eins,
        ));

    let quantum = kontinuirliche_und_diskrete_größe_gehen_darein_über_quanta_zu_seyn((
        kontinuirliche_größe,
        diskrete_größe,
    ));
    let zahl = das_quantum_vollständig_gesetzt_ist_die_zahl((quantum, eins));
    let anzahl = die_diskretion_wie_sie_in_der_zahl_ist_ist_die_anzahl((zahl, diskretion));
    let einheit = die_kontinuität_wie_sie_in_der_zahl_ist_ist_die_einheit((zahl, kontinuität));
    let extensive_größe =
        das_quantum_mit_seiner_grenze_als_vielfachem_ist_extensive_größe((zahl, anzahl));
    let grad = die_extensive_größe_geht_in_intensive_größe_über(extensive_größe);
    let _extensive_größe = die_intensive_größe_ist_eben_so_wesentlich_extensive_größe(grad);
    let schlechte_unendlichkeit =
        das_außersichseyn_des_quantums_ist_zunächst_die_schlechte_unendlichkeit(grad);
    let progreß =
        das_quantum_schickt_sich_über_sich_hinaus_und_verfällt_in_den_unendlichen_progreß((
            grad,
            schlechte_unendlichkeit,
        ));

    let verhältniß =
        das_quantum_in_seiner_äußerlichkeit_auf_sich_bezogen_ist_das_quantitative_verhältniß((
            progreß,
            grad,
            schlechte_unendlichkeit,
        ));
    let direktes = das_verhältniß_als_unmittelbar_ist_das_direkte_verhältniß(verhältniß);
    let exponent =
        die_eine_bestimmtheit_beider_seiten_ist_der_exponent((direktes, einheit, anzahl));
    let umgekehrtes =
        das_direkte_verhältniß_hebt_sich_auf_in_das_umgekehrte_verhältniß((direktes, exponent));
    let potenzenverhältniß =
        das_umgekehrte_verhältniß_ist_zum_potenzenverhältniß_bestimmt((umgekehrtes, exponent));

    let maaß =
        die_wahrheit_des_quantums_ist_maaß_zu_seyn((potenzenverhältniß, qualität, quantität));
    let specifisches_quantum = das_maaß_ist_zunächst_ein_unmittelbares_specifisches_quantum(maaß);
    let regel = das_maaß_äußerlich_gegen_das_bloße_quantum_ist_die_regel(specifisches_quantum);
    let specificirendes = das_maaß_ist_nicht_nur_äußerliche_regel_sondern_specificirendes_maaß(
        (regel, specifisches_quantum),
    );
    let realisirtes = beide_seiten_als_qualitativ_bestimmte_quanta_sind_das_realisirte_maaß((
        specificirendes,
        potenzenverhältniß,
    ));
    let fürsichseyn_im_maaße =
        das_specificirte_und_das_unmittelbare_maaß_haben_ihre_einheit_im_fürsichseyn_des_maaßes(
            (realisirtes, direktes, exponent),
        );

    let reales = das_maaß_ist_bestimmt_zu_einer_beziehung_von_maaßen(fürsichseyn_im_maaße);
    let selbstständiges = das_reale_maaß_ist_erstens_ein_selbstständiges_maaß(reales);
    let reihe =
        die_specifische_selbstständigkeit_geht_in_eine_reihe_von_maaßen_über(selbstständiges);
    let wahlverwandtschaft =
        die_verwandtschaft_zu_den_mehrern_ist_als_ausschließende_wahlverwandtschaft(reihe);
    let knotenlinie = das_ausschließende_maaß_stößt_sich_von_sich_selbst_ab_zur_knotenlinie(
        wahlverwandtschaft,
    );
    let sprung = der_übergang_von_einer_qualität_in_die_andere_ist_ein_sprung(knotenlinie);
    let maaßloses = das_maaß_geht_im_maaßlosen_zu_grunde((knotenlinie, sprung));
    let substrat = dem_wechsel_der_maaße_liegt_ein_substrat_zu_grunde((knotenlinie, maaßloses));
    let zustand = die_maaße_sind_zu_zuständen_herabgesetzt((selbstständiges, substrat));

    let indifferenz = alle_bestimmtheiten_des_seyns_heben_sich_auf_in_die_absolute_indifferenz((
        maaß, substrat, zustand,
    ));
    let faktoren = die_unterschiede_an_der_indifferenz_sind_im_umgekehrten_verhältnisse((
        indifferenz,
        umgekehrtes,
    ));

    let wesen = das_seyn_ist_zum_wesen_bestimmt((seyn, indifferenz, faktoren));
    let wesentliches = das_wesen_als_unmittelbares_genommen_ist_nur_das_wesentliche(wesen);
    let unwesentliches =
        das_unmittelbare_seyn_ist_zunächst_das_unwesentliche((seyn, wesentliches));
    let schein = das_unwesentliche_ist_nur_schein(unwesentliches);
    let reflexion = das_scheinen_des_wesens_in_ihm_selbst_ist_die_reflexion((wesen, schein));
    let setzende = die_reflexion_ist_erstlich_setzende_reflexion(reflexion);
    let gesetztseyn = die_unmittelbarkeit_nur_als_rückkehr_ist_das_gesetztseyn(setzende);
    let äußere =
        die_reflexion_die_von_dem_unmittelbaren_als_ihrem_andern_anfängt_ist_äußere_reflexion((
            setzende,
            gesetztseyn,
        ));
    let bestimmende = die_äußere_reflexion_ist_ebenso_sehr_immanente_und_so_bestimmende_reflexion(
        (setzende, äußere),
    );
    let reflexionsbestimmung =
        das_gesetztseyn_als_in_sich_reflektirt_ist_reflexionsbestimmung((bestimmende, gesetztseyn));

    let identität =
        das_wesen_ist_zuerst_einfache_identität_mit_sich((wesen, reflexionsbestimmung));
    let unterschied = der_unterschied_ist_das_wesentliche_moment_der_identität(identität);
    let verschiedenheit =
        die_identität_zerfällt_an_ihr_selbst_in_verschiedenheit((identität, unterschied));
    let gleichheit =
        die_äußerliche_identität_ist_die_gleichheit((verschiedenheit, identität, äußere));
    let ungleichheit =
        der_äußerliche_unterschied_ist_die_ungleichheit((verschiedenheit, unterschied, äußere));
    let gegensatz =
        die_verschiedenheit_deren_seiten_nur_momente_einer_negativen_einheit_sind_ist_der_gegensatz(
            (verschiedenheit, gleichheit, ungleichheit),
        );
    let positives = die_in_sich_reflektirte_gleichheit_ist_das_positive((gegensatz, gleichheit));
    let negatives =
        die_in_sich_reflektirte_ungleichheit_ist_das_negative((gegensatz, ungleichheit));
    let widerspruch =
        das_positive_und_negative_sind_der_gesetzte_widerspruch((positives, negatives));

    let grund = der_aufgelöste_widerspruch_ist_der_grund((widerspruch, positives, negatives));
    let begründetes =
        die_bestimmtheit_des_wesens_als_grund_ist_die_gedoppelte_des_grundes_und_des_begründeten(
            grund,
        );
    let form = grund_und_begründetes_machen_die_form_aus_gegen_das_wesen((grund, begründetes));
    let materie = das_wesen_wird_zur_materie((wesen, form));
    let inhalt = die_einheit_der_form_und_der_materie_ist_der_inhalt((form, materie));
    let formeller =
        der_bestimmte_grund_in_seiner_reinen_form_ist_der_formelle_grund((grund, inhalt));
    let realer = der_formelle_grund_geht_in_den_realen_über(formeller);
    let vollständiger = die_vollständige_grundbeziehung_enthält_den_formellen_und_realen_grund((
        formeller, realer,
    ));
    let bedingung = der_grund_setzt_eine_bedingung_voraus(vollständiger);
    let unbedingtes =
        bedingung_und_grund_haben_ihre_einheit_im_wahrhaft_unbedingten((bedingung, vollständiger));

    let existenz =
        die_sache_tritt_aus_dem_grunde_hervor_in_die_existenz((unbedingtes, bedingung, grund));
    let ding = das_existirende_etwas_ist_ein_ding(existenz);
    let ding_an_sich =
        die_existenz_enthält_den_unterschied_von_ding_an_sich_und_äußerlicher_existenz((
            existenz, ding,
        ));
    let eigenschaft =
        die_bestimmtheit_des_dings_an_sich_ist_die_eigenschaft((ding_an_sich, äußere));
    let materien = die_eigenschaft_geht_über_in_selbstständige_materien((ding, eigenschaft));
    let dieses_ding = das_ding_als_dieses_ist_das_auch_seiner_materien((ding, materien));

    let erscheinung =
        die_erscheinung_ist_einheit_des_scheins_und_der_existenz((schein, existenz, dieses_ding));
    let gesetz =
        die_existenz_geht_in_das_gesetz_als_in_ihren_grund_zurück((existenz, erscheinung));
    let an_sich_seyende_welt =
        die_in_sich_reflektirte_erscheinung_ist_eine_an_und_für_sich_seyende_welt(gesetz);
    let erscheinende_welt =
        die_an_und_für_sich_seyende_welt_stößt_sich_ab_in_die_welt_der_erscheinung((
            an_sich_seyende_welt,
            erscheinung,
        ));

    let wesentliches_verhältniß =
        das_gesetz_ist_wesentliches_verhältniß((an_sich_seyende_welt, erscheinende_welt, gesetz));
    let ganzes = das_wesentliche_verhältniß_ist_unmittelbar_das_des_ganzen_und_der_theile((
        wesentliches_verhältniß,
        an_sich_seyende_welt,
    ));
    let theile =
        das_ganze_ist_nur_insofern_es_die_theile_zur_voraussetzung_hat((ganzes, erscheinende_welt));
    let kraft = die_wahrheit_des_ganzen_und_der_theile_ist_die_kraft((ganzes, theile));
    let äußerung = die_kraft_geht_in_ihre_äußerung_über(kraft);
    let inneres =
        die_kraft_äußert_daß_ihre_äußerlichkeit_identisch_ist_mit_ihrer_innerlichkeit((
            kraft, äußerung,
        ));
    let äußeres = das_innere_ist_unmittelbar_nur_das_äußere((inneres, äußerung));

    let wirklichkeit = das_wesentliche_verhältniß_hat_sich_zur_wirklichkeit_bestimmt((
        inneres,
        äußeres,
        wesentliches_verhältniß,
    ));
    let absolutes = die_wirklichkeit_ist_zunächst_das_absolute_als_solches(wirklichkeit);
    let attribut = das_absolute_in_einer_bestimmtheit_ist_attribut(absolutes);
    let modus = die_form_des_attributs_ist_gesetzt_als_bloße_art_und_weise(attribut);
    let wirklichkeit =
        das_absolute_als_sich_für_sich_selbst_manifestiren_ist_wirklichkeit((absolutes, modus));

    let möglichkeit = die_wirklichkeit_enthält_unmittelbar_die_möglichkeit(wirklichkeit);
    let zufälligkeit = die_einheit_der_möglichkeit_und_wirklichkeit_ist_die_zufälligkeit((
        wirklichkeit,
        möglichkeit,
    ));
    let nothwendigkeit =
        die_identität_der_wirklichkeit_und_möglichkeit_einer_in_der_andern_ist_die_nothwendigkeit(
            (zufälligkeit, wirklichkeit, möglichkeit),
        );
    let reale_wirklichkeit =
        die_nothwendigkeit_die_einen_inhalt_hat_ist_reale_wirklichkeit(nothwendigkeit);
    let reale_möglichkeit =
        die_reale_wirklichkeit_hat_die_reale_möglichkeit_an_ihr_selbst(reale_wirklichkeit);
    let reale_nothwendigkeit =
        die_sich_aufhebende_reale_möglichkeit_ist_die_reale_nothwendigkeit(reale_möglichkeit);
    let absolute_nothwendigkeit =
        die_absolute_nothwendigkeit_ist_die_wahrheit_der_formellen_und_realen((
            reale_nothwendigkeit,
            zufälligkeit,
        ));

    let substanz =
        die_identität_des_seyns_in_seiner_negation_mit_sich_ist_substanz(absolute_nothwendigkeit);
    let accidentalität = die_substanz_als_scheinende_totalität_ist_die_accidentalität(substanz);
    let macht =
        der_wechsel_der_accidenzen_ist_die_substanz_als_absolute_macht((substanz, accidentalität));
    let ursache = das_substantialitäts_verhältniß_geht_in_das_kausalitäts_verhältniß_über((
        substanz, macht,
    ));
    let wirkung = die_aufgehobene_substantialität_das_nur_gesetzte_ist_die_wirkung((
        ursache,
        accidentalität,
    ));
    let endliche_substanz = die_ursache_erlischt_in_ihrer_wirkung((ursache, wirkung));
    let regreß =
        die_endliche_kausalität_läuft_in_den_schlecht_unendlichen_progreß_aus(endliche_substanz);
    let passive_substanz =
        die_ursache_setzt_sich_die_passive_substanz_voraus((ursache, endliche_substanz));
    let gegenwirkung =
        die_passive_substanz_ist_selbst_in_ursache_verkehrt((ursache, passive_substanz));
    let wechselwirkung =
        das_ins_unendliche_auslaufende_wirken_wird_zum_in_sich_zurückkehrenden_wechselwirken((
            ursache,
            gegenwirkung,
            regreß,
        ));

    let begriff = die_nothwendigkeit_ist_zur_freiheit_erhoben_dieß_ist_der_begriff((
        wechselwirkung,
        substanz,
        absolute_nothwendigkeit,
    ));
    let allgemeines = der_begriff_ist_zuerst_reiner_begriff_oder_die_allgemeinheit(begriff);
    let besonderes = das_allgemeine_bestimmt_sich_so_ist_es_selbst_das_besondere(allgemeines);
    let einzelnes =
        die_einzelnheit_ist_schon_durch_die_besonderheit_gesetzt((allgemeines, besonderes));

    let urtheil = als_einzelnheit_ist_der_begriff_als_urtheil_gesetzt((begriff, einzelnes));
    let subjekt = das_urtheil_enthält_die_beiden_selbstständigen_subjekt_und_prädikat(urtheil);
    let prädikat = was_das_subjekt_ist_drückt_erst_das_prädikat_aus((urtheil, subjekt));
    let kopula = die_kopula_drückt_aus_daß_das_subjekt_das_prädikat_ist((subjekt, prädikat));

    let urtheil_des_daseyns = das_erste_urtheil_ist_ein_urtheil_des_daseyns((urtheil, kopula));
    let positives =
        das_urtheil_das_noch_keine_negation_enthält_wird_das_positive_genannt(urtheil_des_daseyns);
    let negatives = das_positive_urtheil_hat_seine_wahrheit_in_dem_negativen(positives);
    let unendliches = der_ganze_umfang_des_prädikats_negirt_ist_das_unendliche_urtheil(negatives);

    let urtheil_der_reflexion =
        das_urtheil_des_daseyns_ist_in_das_urtheil_der_reflexion_übergegangen(unendliches);
    let singulares = das_unmittelbare_reflexions_urtheil_ist_das_singulare(urtheil_der_reflexion);
    let partikulares = das_singuläre_urtheil_hat_seine_wahrheit_im_partikularen(singulares);
    let universelles = das_partikulare_urtheil_ist_in_das_universelle_übergegangen(partikulares);

    let urtheil_der_nothwendigkeit =
        der_an_und_für_sich_seyende_zusammenhang_ist_die_grundlage_des_urtheils_der_nothwendigkeit(
            universelles,
        );
    let kategorisches =
        das_erste_urtheil_der_nothwendigkeit_ist_das_kategorische(urtheil_der_nothwendigkeit);
    let hypothetisches =
        das_kategorische_urtheil_ist_in_das_hypothetische_übergegangen(kategorisches);
    let disjunktives = das_hypothetische_urtheil_ist_so_das_disjunktive(hypothetisches);

    let urtheil_des_begriffs =
        das_urtheil_der_nothwendigkeit_hat_sich_zum_urtheil_des_begriffs_erhoben(disjunktives);
    let assertorisches =
        das_urtheil_des_begriffs_ist_zuerst_das_assertorische(urtheil_des_begriffs);
    let problematisches = das_assertorische_urtheil_ist_wesentlich_problematisch(assertorisches);
    let apodiktisches =
        die_sache_mit_ihrer_beschaffenheit_gesetzt_ist_das_urtheil_apodiktisch(problematisches);

    let schluß = durch_die_erfüllung_der_kopula_ist_das_urtheil_zum_schlusse_geworden((
        apodiktisches,
        begriff,
    ));
    let schluß_des_daseyns = der_schluß_wie_er_unmittelbar_ist_ist_der_schluß_des_daseyns(schluß);
    let erste_figur = e_b_a_ist_das_allgemeine_schema_des_bestimmten_schlusses(schluß_des_daseyns);
    let zweite_figur = in_wahrheit_ist_das_einzelne_die_mitte(erste_figur);
    let dritte_figur =
        die_mitte_als_abstrakte_allgemeinheit_gesetzt_ist_eine_andere_form_des_schlusses(
            zweite_figur,
        );

    let schluß_der_reflexion =
        der_schluß_des_daseyns_ist_in_den_schluß_der_reflexion_übergegangen((
            erste_figur,
            zweite_figur,
            dritte_figur,
        ));
    let allheit = der_erste_schluß_der_reflexion_ist_der_schluß_der_allheit(schluß_der_reflexion);
    let induktion =
        der_obersatz_ist_durch_die_einzelnheit_als_allheit_vermittelt_der_schluß_der_induktion(
            allheit,
        );
    let analogie = die_wahrheit_des_schlusses_der_induktion_ist_der_schluß_der_analogie(induktion);

    let schluß_der_nothwendigkeit =
        der_schluß_der_reflexion_ist_in_den_schluß_der_nothwendigkeit_übergegangen(analogie);
    let kategorischer =
        der_schluß_der_nothwendigkeit_ist_zunächst_der_kategorische(schluß_der_nothwendigkeit);
    let hypothetischer =
        der_schluß_der_nothwendigkeit_hat_sich_zum_hypothetischen_bestimmt(kategorischer);
    let disjunktiver = der_schluß_ist_in_dieser_bestimmung_der_disjunktive(hypothetischer);

    let objektivität =
        der_begriff_hat_eine_realität_gewonnen_welche_objektivität_ist((disjunktiver, begriff));
    let mechanismus = die_objektivität_in_ihrer_unmittelbarkeit_ist_der_mechanismus(objektivität);
    let mechanischer_proceß =
        der_widerspruch_der_gleichgültigen_objekte_ist_der_mechanische_proceß(mechanismus);
    let centrum = das_objektive_einsseyn_der_objekte_ist_das_centrum(mechanischer_proceß);
    let gesetz_des_mechanismus =
        die_ordnung_ist_in_die_immanente_bestimmung_übergegangen_das_gesetz(centrum);
    let chemismus =
        der_freie_mechanismus_bestimmt_sich_zum_chemismus((centrum, gesetz_des_mechanismus));
    let zweck = der_von_der_äußerlichkeit_befreite_begriff_ist_der_zweck(chemismus);
    let mittel = der_zweck_bedarf_eines_mittels_weil_er_endlich_ist(zweck);
    let ausgeführter_zweck =
        der_zweck_ist_in_dem_mittel_erreicht_und_das_mittel_im_erfüllten_zwecke_erhalten((
            zweck, mittel,
        ));

    let idee = so_ist_der_begriff_nun_die_idee((ausgeführter_zweck, begriff, objektivität));
    let leben = die_idee_ist_erstlich_das_leben(idee);
    let individuum = das_leben_hat_die_einzelnheit_zur_form_seiner_existenz(leben);
    let lebens_proceß =
        der_proceß_des_lebens_geht_in_die_beziehung_zur_vorausgesetzten_objektivität_über(
            individuum,
        );
    let gattung = das_lebendige_hat_sich_als_gattung_gesetzt(lebens_proceß);
    let erkennen = der_tod_dieses_lebens_ist_das_hervorgehen_des_geistes(gattung);
    let analytisches = das_erkennen_als_auffassen_eines_gegebenen_ist_das_analytische(erkennen);
    let synthetisches = das_analytische_erkennen_geht_über_zur_vermittelung(analytisches);
    let praktische_idee =
        die_idee_als_an_und_für_sich_bestimmter_begriff_ist_die_praktische_idee(synthetisches);
    let absolute_idee = die_absolute_idee_ist_die_identität_der_theoretischen_und_der_praktischen(
        (synthetisches, praktische_idee),
    );
    let methode = das_allgemeine_der_form_der_absoluten_idee_ist_die_methode(absolute_idee);
    let _natur = die_idee_entläßt_sich_selbst_frei_als_natur((absolute_idee, methode));

    // the end winds back into the beginning
    die_logik_ist_in_der_absoluten_idee_zu_ihrem_anfang_zurückgegangen((absolute_idee, methode))
}

fn name_von(typ: &str, alle: &[Eintrag]) -> &'static str {
    alle.iter()
        .find(|e| e.typ == typ)
        .map(|e| e.name)
        .unwrap_or("?")
}

fn satz(b: &Beziehung, alle: &[Eintrag]) -> String {
    let quellen: Vec<&str> = b.quellen().iter().map(|q| name_von(q, alle)).collect();
    format!(
        "{} {} {}",
        quellen.join(" und "),
        b.art.in_worten(quellen.len() > 1),
        name_von(b.nach, alle)
    )
}

fn schritt_zeigen(nr: usize, b: &Beziehung, alle: &[Eintrag]) {
    println!("{nr:>2}. {}", satz(b, alle));
    println!("    »{}«", b.wortlaut);
    println!("    {}  ·  fn {}", b.ort, b.funktion);
    println!();
}

fn gang_zeigen() {
    let erreicht = der_gang();
    let alle = bestimmungen();
    println!("Wissenschaft der Logik - der Gang, so weit er hier geschrieben steht\n");
    for (i, b) in beziehungen().iter().enumerate() {
        schritt_zeigen(i + 1, b, &alle);
    }
    println!(
        "Erreicht: {erreicht:?} - {} Bestimmungen, {} Beziehungen, vom Seyn an.",
        alle.len(),
        beziehungen().len()
    );
}

fn tabelle_zeigen() {
    let alle = bestimmungen();
    println!("| Bestimmung | heute | English | Ort | Wortlaut |\n|---|---|---|---|---|");
    for e in &alle {
        println!(
            "| **{}** | {} | {} | {} | {} |",
            e.name, e.heute, e.englisch, e.ort, e.wortlaut
        );
    }
    println!("\n| Nr. | Beziehung | Wortlaut | Ort | Funktion |\n|---|---|---|---|---|");
    for (i, b) in beziehungen().iter().enumerate() {
        println!(
            "| {} | {} | {} | {} | `{}` |",
            i + 1,
            satz(b, &alle),
            b.wortlaut,
            b.ort,
            b.funktion
        );
    }
}

fn mermaid_zeigen() {
    let alle = bestimmungen();
    println!("flowchart TD");
    for e in &alle {
        println!("    {}[\"{}\"]", e.typ, e.name);
    }
    for b in beziehungen() {
        for q in b.quellen() {
            println!("    {} -->|\"{}\"| {}", q, b.art.in_worten(false), b.nach);
        }
    }
}

fn typ_finden(wort: &str, alle: &[Eintrag]) -> Option<&'static str> {
    let w = wort.to_lowercase();
    alle.iter()
        .find(|e| {
            [e.typ, e.name, e.heute, e.englisch]
                .iter()
                .any(|n| n.to_lowercase() == w)
        })
        .map(|e| e.typ)
}

fn weg_zeigen(wort: &str) {
    let alle = bestimmungen();
    let Some(typ) = typ_finden(wort, &alle) else {
        eprintln!(
            "logik: keine Bestimmung namens {wort} (so weit geschrieben: {})",
            alle.iter().map(|e| e.name).collect::<Vec<_>>().join(", ")
        );
        std::process::exit(2);
    };
    println!("Der Weg vom Seyn zu: {}\n", name_von(typ, &alle));
    for (i, b) in weg_zu(typ).iter().enumerate() {
        schritt_zeigen(i + 1, b, &alle);
    }
}

fn was_zeigen(wort: &str) {
    let alle = bestimmungen();
    let Some(typ) = typ_finden(wort, &alle) else {
        eprintln!("logik: keine Bestimmung namens {wort}");
        std::process::exit(2);
    };
    let e = alle.iter().find(|e| e.typ == typ).expect("found above");
    println!(
        "{} (heute: {}; English: {})\n    »{}«\n    {}\n",
        e.name, e.heute, e.englisch, e.wortlaut, e.ort
    );
    println!("Woher:");
    for b in beziehungen().iter().filter(|b| b.nach == typ) {
        println!("    {}\n        »{}«", satz(b, &alle), b.wortlaut);
    }
    println!("Wohin:");
    for b in beziehungen().iter().filter(|b| b.quellen().contains(&typ)) {
        println!("    {}\n        »{}«", satz(b, &alle), b.wortlaut);
    }
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match args
        .iter()
        .map(String::as_str)
        .collect::<Vec<_>>()
        .as_slice()
    {
        [] => gang_zeigen(),
        ["tabelle"] => tabelle_zeigen(),
        ["mermaid"] => mermaid_zeigen(),
        ["seite"] => seite_zeigen(),
        ["daten"] => daten_zeigen(),
        ["weg", wort] => weg_zeigen(wort),
        ["was", wort] => was_zeigen(wort),
        _ => {
            eprintln!("usage: logik [tabelle | mermaid | seite | daten | weg NOTION | was NOTION]");
            std::process::exit(2);
        }
    }
}

/// The whole as one page for people: the diagram, then the tables. `GANG.md` is this, written down.
fn seite_zeigen() {
    println!("# Der Gang\n");
    println!(
        "*Printed by `cargo run -- seite` from the Rust source; not written by hand. {} notions, {} relations, from Seyn on.*\n",
        bestimmungen().len(),
        beziehungen().len()
    );
    println!("```mermaid");
    mermaid_zeigen();
    println!("```\n");
    tabelle_zeigen();
}

/// A string as JSON: quotes, backslashes and control characters escaped.
fn json(s: &str) -> String {
    let mut aus = String::from("\"");
    for c in s.chars() {
        match c {
            '"' => aus.push_str("\\\""),
            '\\' => aus.push_str("\\\\"),
            '\n' => aus.push_str("\\n"),
            c if (c as u32) < 0x20 => aus.push_str(&format!("\\u{:04x}", c as u32)),
            c => aus.push(c),
        }
    }
    aus.push('"');
    aus
}

/// The notions and the relations as data, one JSON object per line: first every notion
/// (`"art":"Bestimmung"`), then every relation. For loading into a table and asking there.
fn daten_zeigen() {
    for (i, e) in bestimmungen().iter().enumerate() {
        println!(
            "{{\"art\":\"Bestimmung\",\"nr\":{},\"typ\":{},\"name\":{},\"heute\":{},\"englisch\":{},\"ort\":{},\"wortlaut\":{}}}",
            i + 1,
            json(e.typ),
            json(e.name),
            json(e.heute),
            json(e.englisch),
            json(e.ort),
            json(e.wortlaut)
        );
    }
    for (i, b) in beziehungen().iter().enumerate() {
        let von: Vec<String> = b.quellen().iter().map(|q| json(q)).collect();
        println!(
            "{{\"art\":\"Beziehung\",\"nr\":{},\"beziehung\":{},\"von\":[{}],\"nach\":{},\"ort\":{},\"wortlaut\":{},\"funktion\":{}}}",
            i + 1,
            json(&format!("{:?}", b.art)),
            von.join(","),
            json(b.nach),
            json(b.ort),
            json(b.wortlaut),
            json(b.funktion)
        );
    }
}
