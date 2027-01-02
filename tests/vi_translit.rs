//! Foreign Latin letters folded onto their ASCII base.
//!
//! The pipeline's final whitelist replaces every unknown character with a
//! space, so an unfolded "ü" does not just lose its diaeresis — it splits the
//! word around it. These tests pin both halves of the contract: foreign
//! letters must fold, and Vietnamese letters must not.

use sea_g2p_rs::lang::vi::resources::VI_LETTERS;
use sea_g2p_rs::lang::vi::translit::fold_foreign_letters;

#[test]
fn umlauts_fold_to_the_base_letter() {
    assert_eq!(fold_foreign_letters("Müller"), "Muller");
    assert_eq!(fold_foreign_letters("München"), "Munchen");
    assert_eq!(fold_foreign_letters("Zoë"), "Zoe");
    assert_eq!(fold_foreign_letters("Ångström"), "Angstrom");
}

#[test]
fn letters_with_a_stroke_or_ligature_use_the_table() {
    // No decomposition recovers these: the mark is part of the glyph.
    assert_eq!(fold_foreign_letters("Straße"), "Strasse");
    assert_eq!(fold_foreign_letters("Łódź"), "Lodz"); // foreign word: "ó" goes too
    assert_eq!(fold_foreign_letters("Ørsted"), "Orsted");
    assert_eq!(fold_foreign_letters("Ærø"), "AEro");
    assert_eq!(fold_foreign_letters("ırmak"), "irmak");
}

#[test]
fn vietnamese_letters_are_never_folded() {
    // "ế" decomposes to e + circumflex + acute: without the guard this pass
    // would flatten the language it serves.
    assert_eq!(fold_foreign_letters("Tiếng Việt đường phố"), "Tiếng Việt đường phố");
    let all: String = VI_LETTERS.to_string();
    assert_eq!(fold_foreign_letters(&all), all);
}

#[test]
fn non_latin_scripts_are_left_alone() {
    // Greek has readings in SYMBOLS_MAP ("α" -> "an pha"); folding it to "a"
    // would destroy them. CJK is simply not this pass's business.
    assert_eq!(fold_foreign_letters("góc α và β"), "góc α và β");
    assert_eq!(fold_foreign_letters("5 µm, 10 Ω"), "5 µm, 10 Ω");
    assert_eq!(fold_foreign_letters("日本"), "日本");
}

#[test]
fn ascii_is_returned_unchanged() {
    assert_eq!(fold_foreign_letters("plain ASCII 123"), "plain ASCII 123");
    assert_eq!(fold_foreign_letters(""), "");
}

#[test]
fn every_european_latin_letter_has_an_ascii_form() {
    // Latin-1 Supplement (U+00C0..U+00FF) and Latin Extended-A
    // (U+0100..U+017F) together cover the alphabets of western, northern,
    // central and eastern Europe. Any letter here that the fold declines would
    // be replaced by a space downstream and split the word it sits in, so the
    // range must have no holes.
    let vi: std::collections::HashSet<char> = VI_LETTERS.chars().collect();
    let mut unfolded: Vec<char> = Vec::new();
    for cp in 0x00C0u32..=0x017Fu32 {
        let c = char::from_u32(cp).unwrap();
        if !c.is_alphabetic() || vi.contains(&c) {
            continue;
        }
        let folded = fold_foreign_letters(&c.to_string());
        if !folded.chars().all(|d: char| d.is_ascii_alphabetic()) {
            unfolded.push(c);
        }
    }
    assert!(unfolded.is_empty(), "letters with no ASCII form: {:?}", unfolded);
}

#[test]
fn a_foreign_word_loses_every_accent() {
    // One foreign letter makes the whole word foreign. Folding only "ř" left
    // "Dvorák", which looked Vietnamese and dragged the sentence with it.
    assert_eq!(fold_foreign_letters("Dvořák"), "Dvorak");
    assert_eq!(fold_foreign_letters("Antonín Dvořák"), "Antonín Dvorak");
    assert_eq!(fold_foreign_letters("Škoda Octavia"), "Skoda Octavia");
    assert_eq!(fold_foreign_letters("Dvořák's symphony"), "Dvorak's symphony");
}

#[test]
fn words_without_a_foreign_letter_are_kept() {
    // Only letters Vietnamese shares: nothing marks these as foreign, so the
    // fold leaves them to the passes that know Vietnamese syllables.
    assert_eq!(fold_foreign_letters("Pokémon và Việt Nam"), "Pokémon và Việt Nam");
    assert_eq!(fold_foreign_letters("Nguyễn Müller"), "Nguyễn Muller");
}

#[test]
fn russian_cyrillic_uses_the_press_spelling() {
    assert_eq!(fold_foreign_letters("Шостакович"), "Shostakovich");
    assert_eq!(fold_foreign_letters("Горбачёв"), "Gorbachev");
    assert_eq!(fold_foreign_letters("Достоевский"), "Dostoevsky");
    assert_eq!(fold_foreign_letters("Ельцин"), "Yeltsin");
    assert_eq!(fold_foreign_letters("Хрущёв"), "Khrushchev");
    assert_eq!(fold_foreign_letters("Чайковский"), "Chaykovsky");
    assert_eq!(fold_foreign_letters("Привет"), "Privet");
    assert_eq!(fold_foreign_letters("СССР"), "SSSR");
    assert_eq!(fold_foreign_letters("Tôi đọc Толстой"), "Tôi đọc Tolstoy");
}

#[test]
fn ukrainian_letters_switch_to_the_ukrainian_system() {
    assert_eq!(fold_foreign_letters("Київ"), "Kyiv");
    assert_eq!(fold_foreign_letters("Львів"), "Lviv");
    assert_eq!(fold_foreign_letters("Європа"), "Yevropa");
    // No letter marks this one as Ukrainian, so it takes the Russian rules
    // and lands on the spelling the English press uses anyway.
    assert_eq!(fold_foreign_letters("Зеленський"), "Zelensky");
    assert_eq!(fold_foreign_letters("Харків"), "Kharkiv");
}

#[test]
fn every_russian_letter_has_a_latin_form() {
    // A Cyrillic letter the fold declined would be deleted downstream.
    for c in "абвгдеёжзийклмнопрстуфхцчшщъыьэюяАБВГДЕЁЖЗИЙКЛМНОПРСТУФХЦЧШЩЪЫЬЭЮЯ".chars() {
        let folded = fold_foreign_letters(&format!("а{}а", c));
        assert!(folded.chars().all(|d: char| d.is_ascii_alphabetic()), "{} -> {}", c, folded);
    }
}
