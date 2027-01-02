//! Foreign Latin letters folded onto their ASCII base.
//!
//! # The problem
//!
//! `RE_CLEAN_OTHERS` (see [`crate::lang::vi::misc`]) keeps ASCII letters,
//! digits and the Vietnamese alphabet, and replaces **everything else with a
//! space**. A German, Nordic or Slavic name therefore does not merely lose its
//! accent — it is cut in half, and each half is then read on its own:
//!
//! ```text
//! "Müller nói vậy"  ->  "M ller nói vậy"  ->  "mờ ller nói vậy"
//! "Straße số 5"     ->  "Stra e số 5"     ->  "stra e số năm"
//! ```
//!
//! The leading `M` became a stray single letter, so the spell-out pass read it
//! as a letter name. The damage is worse than a dropped diacritic: it invents a
//! word boundary that was never in the text.
//!
//! # The fold
//!
//! `ä` and `ö` differ from `a` and `o` in ways Vietnamese phonology cannot
//! express anyway, so the base letter loses nothing a Vietnamese voice could
//! have said. Folding it keeps the word whole: `Müller` -> `Muller`, which the
//! syllable passes and the G2P read as one name.
//!
//! Two mechanisms, in order:
//!
//!  1. **Canonical decomposition.** NFD splits a precomposed letter into a base
//!     plus combining marks; dropping the marks leaves the base. This covers
//!     the whole of Latin-1 Supplement, Latin Extended-A and most of Extended-B
//!     without a table: `ä ö ü ñ ç ë å š ž č ř ę ő ğ` and the rest.
//!  2. **[`IRREDUCIBLE`]** — the letters NFD leaves alone because their mark is
//!     part of the glyph (a stroke, a ligature): `ß ø ł æ œ þ ð ħ ŧ ı`.
//!
//! # Whole words, not single letters
//!
//! The fold works word by word. A word that holds even one foreign letter is
//! a foreign word, so every accent in it goes — including the ones that
//! happen to be Vietnamese letters too. Folding letter by letter turned
//! "Dvořák" into "Dvorák": the `á` survived, the word looked Vietnamese, and
//! the language detector then read the whole English sentence around it with
//! Vietnamese phonemes. "Łódź" likewise becomes "Lodz", not "Lódz".
//!
//! A word with no foreign letter is never touched, so Vietnamese text — and
//! foreign words written only with letters Vietnamese shares, such as
//! "Pokémon" — pass through exactly as before.
//!
//! # Cyrillic
//!
//! `RE_CLEAN_OTHERS` would delete a Cyrillic word outright ("Tôi đọc
//! Достоевский" lost the name and read "tôi đọc"), so Cyrillic is
//! transliterated to the Latin spelling English-language press uses:
//! "Шостакович" -> "Shostakovich", "Горбачёв" -> "Gorbachev", "Достоевский" ->
//! "Dostoevsky", "Ельцин" -> "Yeltsin". A word with a letter only Ukrainian
//! uses (`і ї є ґ`) follows the Ukrainian national system instead: "Київ" ->
//! "Kyiv", "Львів" -> "Lviv". Serbian and Macedonian letters take
//! their usual Latin equivalents.
//!
//! # What is never folded
//!
//!  - **Vietnamese words.** `ế` decomposes to `e` + two marks, so without an
//!    explicit guard this pass would flatten the language it serves. A word
//!    made only of ASCII and [`VI_LETTERS`] is left exactly as it is.
//!  - **Greek and other non-Latin scripts.** Greek `α` survives NFD unchanged
//!    and the result is not ASCII, so the fold declines it. Greek in
//!    particular already has readings in `SYMBOLS_MAP` (`α` -> "an pha") that
//!    a fold to `a` would destroy.
//!  - **`µ`, `Ω` and friends.** Same rule: NFD keeps them non-ASCII, so the
//!    unit tables keep their entries.

use std::collections::{HashMap, HashSet};

use once_cell::sync::Lazy;
use unicode_normalization::UnicodeNormalization;

use crate::lang::vi::resources::VI_LETTERS;

static VI_LETTER_SET: Lazy<HashSet<char>> = Lazy::new(|| VI_LETTERS.chars().collect());

/// Letters whose Latin base no decomposition recovers, because the difference
/// is a stroke through the glyph or a ligature rather than a combining mark.
///
/// The values follow the spelling convention of the source language where one
/// exists (`ß` -> "ss", `æ` -> "ae"), otherwise the plain base letter.
static IRREDUCIBLE: Lazy<HashMap<char, &'static str>> = Lazy::new(|| {
    let mut m = HashMap::new();
    // German sharp s. "Straße" -> "Strasse", the accepted ASCII spelling.
    m.insert('ß', "ss"); m.insert('ẞ', "SS");
    // Nordic o with stroke: Ø / ø.
    m.insert('ø', "o"); m.insert('Ø', "O");
    m.insert('ǿ', "o"); m.insert('Ǿ', "O");
    // Ligatures.
    m.insert('æ', "ae"); m.insert('Æ', "AE");
    m.insert('œ', "oe"); m.insert('Œ', "OE");
    // Polish l with stroke: "Łódź" -> "Lodz".
    m.insert('ł', "l"); m.insert('Ł', "L");
    // Icelandic thorn and eth. Note that Croatian "đ" is NOT here: it is a
    // Vietnamese letter, already pronounceable, and VI_LETTERS keeps it.
    m.insert('þ', "th"); m.insert('Þ', "TH");
    m.insert('ð', "d"); m.insert('Ð', "D");
    // Maltese and Sami strokes.
    m.insert('ħ', "h"); m.insert('Ħ', "H");
    m.insert('ŧ', "t"); m.insert('Ŧ', "T");
    // Turkish dotless i. Its capital "I" is plain ASCII already; the dotted
    // capital "İ" decomposes to I + dot above and needs no entry.
    m.insert('ı', "i");
    // Kra and eng, from older Greenlandic and from Sami orthography.
    m.insert('ĸ', "k");
    m.insert('ŋ', "ng"); m.insert('Ŋ', "NG");
    // Ligatures and typographic leftovers that would otherwise be the only
    // holes in Latin-1 Supplement and Latin Extended-A: Dutch IJ, Catalan
    // l·l, the deprecated 'n, and the long s.
    m.insert('ĳ', "ij"); m.insert('Ĳ', "IJ");
    m.insert('ŀ', "l"); m.insert('Ŀ', "L");
    m.insert('ŉ', "n");
    m.insert('ſ', "s");
    m
});

/// The ASCII spelling of `c`, or `None` if `c` must be left exactly as it is.
///
/// `None` covers ASCII itself, non-letters, Vietnamese letters and every
/// non-Latin script — see the module documentation for why each is excluded.
fn fold_letter(c: char) -> Option<String> {
    if c.is_ascii() || !c.is_alphabetic() || VI_LETTER_SET.contains(&c) {
        return None;
    }
    if let Some(base) = IRREDUCIBLE.get(&c) {
        return Some((*base).to_string());
    }
    let base: String = c.nfd().filter(|d: &char| !is_combining_mark(*d)).collect();
    // An empty result would mean the character *is* a mark; a non-ASCII one
    // means a script the fold has no business touching.
    if !base.is_empty() && base.chars().all(|d: char| d.is_ascii_alphabetic()) {
        return Some(base);
    }
    None
}

/// Combining marks, by the same ranges [`crate::lang::vi::audit`] uses.
fn is_combining_mark(c: char) -> bool {
    matches!(c as u32,
        0x0300..=0x036F   // combining diacritical marks
        | 0x1AB0..=0x1AFF // extended
        | 0x1DC0..=0x1DFF // supplement
        | 0x20D0..=0x20FF // for symbols
        | 0xFE20..=0xFE2F // half marks
    )
}

fn is_cyrillic(c: char) -> bool {
    matches!(c as u32, 0x0400..=0x045F)
}

/// Strip a Vietnamese letter to its ASCII base: "á" -> "a", "đ" -> "d".
fn strip_vi(c: char) -> String {
    match c {
        'đ' => "d".to_string(),
        'Đ' => "D".to_string(),
        _ => c.nfd().filter(|d: &char| !is_combining_mark(*d)).collect(),
    }
}

/// Latin spelling of one lowercase Cyrillic letter. `initial` is true where
/// `е`, `ё`, `є`, `ї` and Ukrainian `й` take their iotated form: at the start
/// of the word, and in Russian also after a hard or soft sign ("Ельцин" ->
/// "Yeltsin", "Достоевский" -> "Dostoevsky", "Київ" -> "Kyiv").
fn cyr_letter(c: char, initial: bool, ukrainian: bool) -> &'static str {
    match c {
        'а' => "a", 'б' => "b", 'в' => "v", 'д' => "d", 'ж' => "zh", 'з' => "z",
        'к' => "k", 'л' => "l", 'м' => "m", 'н' => "n", 'о' => "o", 'п' => "p",
        'р' => "r", 'с' => "s", 'т' => "t", 'у' => "u", 'ф' => "f", 'х' => "kh",
        'ц' => "ts", 'ч' => "ch", 'ш' => "sh", 'щ' => "shch", 'ъ' | 'ь' => "",
        'ы' => "y", 'э' => "e", 'ю' => "yu", 'я' => "ya",
        'г' => if ukrainian { "h" } else { "g" },
        'и' => if ukrainian { "y" } else { "i" },
        'й' => if ukrainian && !initial { "i" } else { "y" },
        'е' | 'ё' => if initial && !ukrainian { "ye" } else { "e" },
        'є' => if initial { "ye" } else { "ie" },
        'ї' => if initial { "yi" } else { "i" },
        'і' => "i", 'ґ' => "g", 'ў' => "u",
        // Serbian and Macedonian.
        'ђ' => "dj", 'ј' => "j", 'љ' => "lj", 'њ' => "nj", 'ћ' => "c",
        'џ' => "dz", 'ѓ' => "gj", 'ќ' => "kj", 'ѕ' => "dz",
        _ => "",
    }
}

/// Fold one word that is known to be foreign.
fn fold_word(word: &[char]) -> String {
    let ukrainian = word.iter().any(|c: &char| "іїєґІЇЄҐ".contains(*c));
    let all_upper = word.iter().filter(|c: &&char| c.is_alphabetic()).all(|c: &char| c.is_uppercase())
        && word.iter().filter(|c: &&char| c.is_alphabetic()).count() > 1;
    let mut out = String::new();
    let mut i = 0;
    while i < word.len() {
        let c = word[i];
        if is_cyrillic(c) {
            let lower = c.to_lowercase().next().unwrap_or(c);
            let initial = i == 0 || (!ukrainian && "ъьЪЬ".contains(word[i - 1]));
            // Russian adjective endings "-ий" / "-ый" read as one "y":
            // "Достоевский" -> "Dostoevsky", not "Dostoevskiy".
            let next_final_short_i = !ukrainian && i + 2 == word.len()
                && matches!(word[i + 1], 'й' | 'Й') && matches!(lower, 'и' | 'ы');
            let latin = if next_final_short_i { "y" } else { cyr_letter(lower, initial, ukrainian) };
            if next_final_short_i { i += 1; }
            if c.is_uppercase() && !latin.is_empty() {
                if all_upper {
                    out.push_str(&latin.to_uppercase());
                } else {
                    let mut it = latin.chars();
                    if let Some(f) = it.next() { out.extend(f.to_uppercase()); }
                    out.extend(it);
                }
            } else {
                out.push_str(latin);
            }
        } else if VI_LETTER_SET.contains(&c) {
            out.push_str(&strip_vi(c));
        } else if let Some(base) = fold_letter(c) {
            out.push_str(&base);
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

/// True if `word` holds a letter Vietnamese does not write: a foreign Latin
/// letter or any Cyrillic one.
fn is_foreign_word(word: &[char]) -> bool {
    word.iter().any(|c: &char| is_cyrillic(*c) || fold_letter(*c).is_some())
}

/// Rewrite every foreign word in `text` in ASCII letters.
///
/// A word holding a foreign Latin letter loses all its accents, Vietnamese
/// ones included; a Cyrillic word is transliterated; every other word is left
/// alone. See the module documentation for why the fold is per word.
///
/// Expects NFC input: a decomposed `u` + U+0308 is two characters, neither of
/// which the fold touches, and the mark would then be dropped later anyway.
/// The pipeline composes before calling this.
pub fn fold_foreign_letters(text: &str) -> String {
    if text.is_ascii() {
        return text.to_string();
    }
    let mut out = String::with_capacity(text.len());
    let mut word: Vec<char> = Vec::new();
    let flush = |word: &mut Vec<char>, out: &mut String| {
        if is_foreign_word(word) {
            out.push_str(&fold_word(word));
        } else {
            out.extend(word.iter());
        }
        word.clear();
    };
    for c in text.chars() {
        if c.is_alphabetic() {
            word.push(c);
        } else {
            flush(&mut word, &mut out);
            out.push(c);
        }
    }
    flush(&mut word, &mut out);
    out
}
