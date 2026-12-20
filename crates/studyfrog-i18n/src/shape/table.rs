//! The Arabic letters and their contextual forms (Unicode Presentation Forms-B), generated from the Unicode character
//! names and checked against the bundled Noto Sans Arabic. Order: isolated, final, initial, medial; 0 means no form.

/// Each letter with its forms, as `(letter, [isolated, final, initial, medial])`.
pub(super) const FORMS: &[(char, [u32; 4])] = &[
    ('\u{621}', [0xFE80, 0, 0, 0]),                // HAMZA
    ('\u{622}', [0xFE81, 0xFE82, 0, 0]),           // ALEF WITH MADDA ABOVE
    ('\u{623}', [0xFE83, 0xFE84, 0, 0]),           // ALEF WITH HAMZA ABOVE
    ('\u{624}', [0xFE85, 0xFE86, 0, 0]),           // WAW WITH HAMZA ABOVE
    ('\u{625}', [0xFE87, 0xFE88, 0, 0]),           // ALEF WITH HAMZA BELOW
    ('\u{626}', [0xFE89, 0xFE8A, 0xFE8B, 0xFE8C]), // YEH WITH HAMZA ABOVE
    ('\u{627}', [0xFE8D, 0xFE8E, 0, 0]),           // ALEF
    ('\u{628}', [0xFE8F, 0xFE90, 0xFE91, 0xFE92]), // BEH
    ('\u{629}', [0xFE93, 0xFE94, 0, 0]),           // TEH MARBUTA
    ('\u{62a}', [0xFE95, 0xFE96, 0xFE97, 0xFE98]), // TEH
    ('\u{62b}', [0xFE99, 0xFE9A, 0xFE9B, 0xFE9C]), // THEH
    ('\u{62c}', [0xFE9D, 0xFE9E, 0xFE9F, 0xFEA0]), // JEEM
    ('\u{62d}', [0xFEA1, 0xFEA2, 0xFEA3, 0xFEA4]), // HAH
    ('\u{62e}', [0xFEA5, 0xFEA6, 0xFEA7, 0xFEA8]), // KHAH
    ('\u{62f}', [0xFEA9, 0xFEAA, 0, 0]),           // DAL
    ('\u{630}', [0xFEAB, 0xFEAC, 0, 0]),           // THAL
    ('\u{631}', [0xFEAD, 0xFEAE, 0, 0]),           // REH
    ('\u{632}', [0xFEAF, 0xFEB0, 0, 0]),           // ZAIN
    ('\u{633}', [0xFEB1, 0xFEB2, 0xFEB3, 0xFEB4]), // SEEN
    ('\u{634}', [0xFEB5, 0xFEB6, 0xFEB7, 0xFEB8]), // SHEEN
    ('\u{635}', [0xFEB9, 0xFEBA, 0xFEBB, 0xFEBC]), // SAD
    ('\u{636}', [0xFEBD, 0xFEBE, 0xFEBF, 0xFEC0]), // DAD
    ('\u{637}', [0xFEC1, 0xFEC2, 0xFEC3, 0xFEC4]), // TAH
    ('\u{638}', [0xFEC5, 0xFEC6, 0xFEC7, 0xFEC8]), // ZAH
    ('\u{639}', [0xFEC9, 0xFECA, 0xFECB, 0xFECC]), // AIN
    ('\u{63a}', [0xFECD, 0xFECE, 0xFECF, 0xFED0]), // GHAIN
    ('\u{641}', [0xFED1, 0xFED2, 0xFED3, 0xFED4]), // FEH
    ('\u{642}', [0xFED5, 0xFED6, 0xFED7, 0xFED8]), // QAF
    ('\u{643}', [0xFED9, 0xFEDA, 0xFEDB, 0xFEDC]), // KAF
    ('\u{644}', [0xFEDD, 0xFEDE, 0xFEDF, 0xFEE0]), // LAM
    ('\u{645}', [0xFEE1, 0xFEE2, 0xFEE3, 0xFEE4]), // MEEM
    ('\u{646}', [0xFEE5, 0xFEE6, 0xFEE7, 0xFEE8]), // NOON
    ('\u{647}', [0xFEE9, 0xFEEA, 0xFEEB, 0xFEEC]), // HEH
    ('\u{648}', [0xFEED, 0xFEEE, 0, 0]),           // WAW
    ('\u{649}', [0xFEEF, 0xFEF0, 0, 0]),           // ALEF MAKSURA
    ('\u{64a}', [0xFEF1, 0xFEF2, 0xFEF3, 0xFEF4]), // YEH
    ('\u{671}', [0xFB50, 0xFB51, 0, 0]),           // ALEF WASLA
    ('\u{677}', [0xFBDD, 0, 0, 0]),                // U WITH HAMZA ABOVE
    ('\u{679}', [0xFB66, 0xFB67, 0xFB68, 0xFB69]), // TTEH
    ('\u{67a}', [0xFB5E, 0xFB5F, 0xFB60, 0xFB61]), // TTEHEH
    ('\u{67b}', [0xFB52, 0xFB53, 0xFB54, 0xFB55]), // BEEH
    ('\u{67e}', [0xFB56, 0xFB57, 0xFB58, 0xFB59]), // PEH
    ('\u{67f}', [0xFB62, 0xFB63, 0xFB64, 0xFB65]), // TEHEH
    ('\u{680}', [0xFB5A, 0xFB5B, 0xFB5C, 0xFB5D]), // BEHEH
    ('\u{683}', [0xFB76, 0xFB77, 0xFB78, 0xFB79]), // NYEH
    ('\u{684}', [0xFB72, 0xFB73, 0xFB74, 0xFB75]), // DYEH
    ('\u{686}', [0xFB7A, 0xFB7B, 0xFB7C, 0xFB7D]), // TCHEH
    ('\u{687}', [0xFB7E, 0xFB7F, 0xFB80, 0xFB81]), // TCHEHEH
    ('\u{688}', [0xFB88, 0xFB89, 0, 0]),           // DDAL
    ('\u{68c}', [0xFB84, 0xFB85, 0, 0]),           // DAHAL
    ('\u{68d}', [0xFB82, 0xFB83, 0, 0]),           // DDAHAL
    ('\u{68e}', [0xFB86, 0xFB87, 0, 0]),           // DUL
    ('\u{691}', [0xFB8C, 0xFB8D, 0, 0]),           // RREH
    ('\u{698}', [0xFB8A, 0xFB8B, 0, 0]),           // JEH
    ('\u{6a4}', [0xFB6A, 0xFB6B, 0xFB6C, 0xFB6D]), // VEH
    ('\u{6a6}', [0xFB6E, 0xFB6F, 0xFB70, 0xFB71]), // PEHEH
    ('\u{6a9}', [0xFB8E, 0xFB8F, 0xFB90, 0xFB91]), // KEHEH
    ('\u{6ad}', [0xFBD3, 0xFBD4, 0xFBD5, 0xFBD6]), // NG
    ('\u{6af}', [0xFB92, 0xFB93, 0xFB94, 0xFB95]), // GAF
    ('\u{6b1}', [0xFB9A, 0xFB9B, 0xFB9C, 0xFB9D]), // NGOEH
    ('\u{6b3}', [0xFB96, 0xFB97, 0xFB98, 0xFB99]), // GUEH
    ('\u{6ba}', [0xFB9E, 0xFB9F, 0, 0]),           // NOON GHUNNA
    ('\u{6bb}', [0xFBA0, 0xFBA1, 0xFBA2, 0xFBA3]), // RNOON
    ('\u{6be}', [0xFBAA, 0xFBAB, 0xFBAC, 0xFBAD]), // HEH DOACHASHMEE
    ('\u{6c0}', [0xFBA4, 0xFBA5, 0, 0]),           // HEH WITH YEH ABOVE
    ('\u{6c1}', [0xFBA6, 0xFBA7, 0xFBA8, 0xFBA9]), // HEH GOAL
    ('\u{6c5}', [0xFBE0, 0xFBE1, 0, 0]),           // KIRGHIZ OE
    ('\u{6c6}', [0xFBD9, 0xFBDA, 0, 0]),           // OE
    ('\u{6c7}', [0xFBD7, 0xFBD8, 0, 0]),           // U
    ('\u{6c8}', [0xFBDB, 0xFBDC, 0, 0]),           // YU
    ('\u{6c9}', [0xFBE2, 0xFBE3, 0, 0]),           // KIRGHIZ YU
    ('\u{6cb}', [0xFBDE, 0xFBDF, 0, 0]),           // VE
    ('\u{6cc}', [0xFBFC, 0xFBFD, 0xFBFE, 0xFBFF]), // FARSI YEH
    ('\u{6d0}', [0xFBE4, 0xFBE5, 0xFBE6, 0xFBE7]), // E
    ('\u{6d2}', [0xFBAE, 0xFBAF, 0, 0]),           // YEH BARREE
    ('\u{6d3}', [0xFBB0, 0xFBB1, 0, 0]),           // YEH BARREE WITH HAMZA ABOVE
];
