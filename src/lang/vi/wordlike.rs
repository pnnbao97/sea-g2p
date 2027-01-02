//! Is an unknown all-caps Latin token pronounceable as a word?
//!
//! A Vietnamese sentence spells an unlisted acronym letter by letter with
//! Vietnamese letter names ("XYZ" -> "ích y dét"). That is wrong for brand
//! names and English words written in capitals ("OPPO", "REPI", "TRUST"),
//! which people say as a word. [`is_word_like`] decides between the two for
//! tokens of four letters or more; shorter tokens are almost always
//! initialisms and stay spelled unless the abbreviation table says otherwise.
//!
//! The test splits the token into vowel runs and consonant runs and accepts it
//! when every consonant run is one English allows in that position: word
//! initial, word medial or word final. The three cluster sets below were
//! learned from the CMU Pronouncing Dictionary (alphabetic words of three
//! letters or more), keeping clusters seen in at least 50 words. On held-out
//! common English words the test accepts about 92%; on the hand-labelled
//! acronym lexicon it reads about 93% of four-plus-letter tokens the way a
//! Vietnamese speaker does. Misses are fixed with table entries, not by
//! loosening the sets.

const INITIAL: &[&str] = &["b", "bl", "br", "c", "ch", "chr", "cl", "cr", "d", "dr", "f", "fl", "fr", "g", "gl", "gr", "h", "j", "k", "kl", "kn", "kr", "l", "m", "mc", "mcc", "mccl", "mcg", "mck", "mcm", "mcn", "n", "p", "ph", "pl", "pr", "ps", "q", "r", "rh", "s", "sc", "sch", "schl", "schm", "schn", "schr", "schw", "scr", "sh", "shr", "sk", "sl", "sm", "sn", "sp", "spr", "sq", "st", "str", "sw", "t", "th", "thr", "tr", "tw", "v", "w", "wh", "wr", "x", "z"];
const MEDIAL: &[&str] = &["b", "bb", "bbl", "bl", "br", "bs", "c", "cc", "cch", "ch", "chl", "chm", "chn", "cht", "ck", "ckh", "ckl", "ckm", "ckn", "cl", "cq", "cr", "ct", "ctr", "d", "db", "dd", "ddl", "dg", "dh", "dl", "dm", "dn", "dr", "ds", "dv", "dw", "f", "ff", "ffl", "fl", "fr", "ft", "g", "gg", "ggl", "gh", "ght", "gl", "gm", "gn", "gr", "h", "hl", "hm", "hn", "hr", "j", "k", "kl", "l", "lb", "lc", "ld", "ldr", "lf", "lg", "lh", "lk", "ll", "llm", "lm", "ln", "lp", "lr", "ls", "lsk", "lst", "lt", "ltr", "lv", "lw", "lz", "m", "mb", "mbl", "mbr", "ml", "mm", "mn", "mp", "mph", "mpl", "mpr", "mpt", "mr", "ms", "n", "nb", "nc", "nch", "ncl", "nct", "nd", "ndl", "ndr", "nf", "nfl", "nfr", "ng", "ngh", "ngl", "ngr", "ngt", "nh", "nj", "nk", "nkl", "nl", "nm", "nn", "np", "nq", "nr", "ns", "nsc", "nsh", "nsk", "nsl", "nsp", "nst", "nstr", "nt", "nth", "ntl", "ntr", "nv", "nw", "nz", "p", "ph", "pk", "pl", "pp", "ppl", "ppr", "pr", "ps", "pt", "q", "r", "rb", "rc", "rch", "rd", "rdl", "rf", "rg", "rh", "rk", "rl", "rm", "rn", "rp", "rph", "rpr", "rr", "rs", "rsh", "rsk", "rst", "rt", "rth", "rtl", "rtn", "rtr", "rv", "rw", "rz", "s", "sb", "sc", "sch", "scr", "sd", "sh", "shm", "sk", "sl", "sm", "sn", "sp", "sq", "sr", "ss", "ssl", "ssm", "ssn", "st", "stl", "str", "sw", "t", "tb", "tch", "th", "tk", "tl", "tm", "tn", "tr", "ts", "tt", "ttl", "ttr", "tw", "tz", "v", "w", "wb", "wd", "wl", "wn", "wr", "ws", "wsk", "x", "xc", "xp", "xt", "xtr", "z", "zz", "zzl"];
const FINAL: &[&str] = &["b", "bs", "c", "ch", "cht", "ck", "cks", "cs", "ct", "cts", "cz", "d", "ds", "dt", "f", "ff", "ft", "g", "gg", "gh", "ght", "gs", "h", "hl", "hn", "hr", "k", "ks", "l", "ld", "lds", "lf", "lk", "ll", "lls", "lm", "ls", "lt", "ltz", "m", "mb", "mm", "mp", "ms", "n", "nch", "nd", "nds", "ng", "ngs", "nk", "nks", "nn", "ns", "nt", "nts", "ntz", "nz", "p", "pp", "ps", "r", "rd", "rds", "rf", "rg", "rk", "rks", "rm", "rn", "rns", "rp", "rr", "rs", "rst", "rt", "rth", "rts", "s", "sch", "sh", "sm", "ss", "st", "sts", "t", "tch", "th", "ts", "tt", "tts", "tz", "v", "w", "wn", "ws", "x", "z"];

use crate::lang::en::top_words::EN_TOP_WORDS;

fn is_vowel(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'y')
}

/// True when the lowercase ASCII `word` can be read as one English-like word.
pub fn is_pronounceable(word: &str) -> bool {
    if word.is_empty() || !word.chars().all(|c: char| c.is_ascii_lowercase()) {
        return false;
    }
    // Split into alternating runs of vowels and consonants.
    let mut runs: Vec<(bool, String)> = Vec::new();
    for c in word.chars() {
        let v = is_vowel(c);
        match runs.last_mut() {
            Some((lv, s)) if *lv == v => s.push(c),
            _ => runs.push((v, c.to_string())),
        }
    }
    if !runs.iter().any(|(v, _)| *v) {
        return false;
    }
    let last = runs.len() - 1;
    for (i, (v, s)) in runs.iter().enumerate() {
        if *v {
            // "aeio" and longer vowel runs do not occur in real words.
            if s.len() > 3 { return false; }
            continue;
        }
        let ok = if i == 0 {
            INITIAL.contains(&s.as_str())
        } else if i == last {
            FINAL.contains(&s.as_str())
        } else {
            // A medial run is fine if English has it medially, or if it splits
            // into a word-final cluster plus a word-initial one, the way a
            // compound or a brand name joins two syllables: "tecno" = tec|no,
            // "blackpink" = black|pink, "amdi" = am|di.
            MEDIAL.contains(&s.as_str())
                || (1..s.len()).any(|k| FINAL.contains(&&s[..k]) && INITIAL.contains(&&s[k..]))
        };
        if !ok {
            return false;
        }
    }
    true
}

pub const MIN_LEN: usize = 4;

/// Should an unlisted all-caps ASCII token of `MIN_LEN` letters or more be read
/// as a word? `en_known` is whether the English dictionary has it and
/// `en_spelled` whether that entry is itself a spelled-out initialism (HSBC).

pub fn is_word_like(lower: &str, en_known: bool, en_spelled: bool) -> bool {
    if lower.chars().count() < MIN_LEN {
        return false;
    }
    if en_known && en_spelled {
        return false;
    }
    if is_pronounceable(lower) {
        return true;
    }
    // The English dictionary alone is not enough: it also holds junk entries
    // for initialisms with word-like phonemes ("pubg" -> pˈʌbɡ, "macd" ->
    // məkdˈiː). A token that fails the syllable test is accepted only when it
    // is also a common English word ("school", "world", "download").
    en_known && EN_TOP_WORDS.contains(lower)
}
