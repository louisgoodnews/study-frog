# DEC-0084: Fonts for the scripts of the remaining languages

- **Status:** accepted for the five non-CJK scripts (2026-12-20). The CJK options stay open.
- **Date:** 2026-12-20
- **Decided by:** the owner, in chat: "Bundle the five non-CJK fonts"
- **Items affected:** STORY-0295 to STORY-0306 (Arabic, Hebrew, Persian, Hindi, Bengali, Urdu, Chinese, Japanese, Korean, Thai), STORY-0287 (Greek, closed), DEC-0082
- **ADR:** none

## Question

Twelve languages have draft translations (`crates/studyfrog-i18n/locales/`). Eleven of them use scripts the window cannot
draw with the one bundled font (Noto Sans Latin, Greek and Cyrillic, DEC-0082). Which fonts should be bundled, and how
should the CJK scripts, whose full fonts are very large, be handled?

## What was measured

Sizes of the Google Fonts Noto Sans files (SIL OFL 1.1), as downloaded from the `google/fonts` repository on 2026-12-20:

| Script | Font | Size |
|---|---|---|
| Arabic (Arabic, Persian, Urdu) | Noto Sans Arabic, variable | 845 KB |
| Hebrew | Noto Sans Hebrew, variable | 113 KB |
| Devanagari (Hindi) | Noto Sans Devanagari, variable | 642 KB |
| Bengali | Noto Sans Bengali, variable | 464 KB |
| Thai | Noto Sans Thai, variable | 219 KB |
| Chinese Simplified | Noto Sans SC, full | 17.8 MB |
| Chinese Traditional | Noto Sans TC, full | 11.9 MB |
| Japanese | Noto Sans JP, full | 9.6 MB |
| Korean | Noto Sans KR, full | 10.4 MB |

The five non-CJK fonts together are about 2.3 MB. The CJK fonts, subset to the 1,154 distinct characters the Chinese,
Japanese and Korean drafts use (`fonttools` `pyftsubset`, TTF output): Simplified 425 KB, Traditional 365 KB, Japanese
361 KB, Korean 428 KB, about 1.6 MB together. A subset holds only the characters in the drafts, so text a learner types
in these scripts would not draw.

The text stack: `epaint` 0.37 shapes text with `harfrust`, so Arabic letters join and Devanagari conjuncts form. It does
not handle bidirectional text (`epaint-0.37.0/src/text/unicode.rs`: "TODO heed bidi characters"). Hebrew, Arabic, Persian
and Urdu would therefore show right-to-left text in logical order, left to right, until bidi is added.

## Options

1. **Bundle the five non-CJK fonts whole (recommended).** About 2.3 MB of binary size. The same family and licence as
   DEC-0082. Variable fonts could be cut to a fixed weight to shrink them; not measured yet.
2. **Bundle the CJK fonts subset to the catalogue's characters.** About 1.6 MB. Only the drafted text draws; a learner's
   own Chinese, Japanese or Korean cards would show empty boxes. Not recommended.
3. **Load the CJK fonts from the operating system at run time.** No size cost. Windows, macOS and Linux each ship CJK
   fonts (for example Microsoft YaHei, Yu Gothic, Malgun Gothic, PingFang, Noto CJK when installed). Needs per-OS font
   lookup, which belongs to EPIC-091 (platform paths and fonts). Works for user text when the system has the font.
4. **Bundle the full CJK fonts.** About 50 MB of binary size for four fonts. Not acceptable for the desktop binary.
5. **Leave the CJK languages out until option 3 exists (recommended for CJK).** Keeps the bundle small, and their
   stories stay open.

## Recommendation

- Bundle option 1 for Arabic, Hebrew, Devanagari, Bengali and Thai (about 2.3 MB). Enable Arabic, Persian and Urdu only
  after bidi support is added, or accept the reversed-order display and say so in the language picker.
- For Chinese, Japanese and Korean: option 5 now, and option 3 as its own story under EPIC-091.

## Consequences

- The binary grows by about 2.3 MB for the five scripts. The reference-machine size and start-up cost belong to TASK-0386,
  as DEC-0082 notes.
- Urdu uses a Nastaliq style that Noto Sans Arabic does not draw; a separate font (Noto Nastaliq Urdu) would be needed for
  a native look. Not measured here.
- Right-to-left layout and bidi are not covered by any font choice; they need their own story before Arabic, Hebrew,
  Persian and Urdu can be enabled.
