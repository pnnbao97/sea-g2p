//! The neural English G2P for words the dictionary does not hold.
//!
//! These tests need `python/sea_g2p/en_g2p.bin`; the file ships with the
//! repository and the wheel.

use sea_g2p_rs::g2p::neural::NeuralG2P;
use sea_g2p_rs::g2p::G2PEngine;

const MODEL: &str = "python/sea_g2p/en_g2p.bin";
const DICT: &str = "python/sea_g2p/sea_g2p.bin";

fn model() -> NeuralG2P {
    NeuralG2P::load(MODEL).expect("en_g2p.bin should load")
}

#[test]
fn reads_unseen_names_by_english_spelling() {
    // None of these were in the training data.
    let m = model();
    for (word, phones) in [
        ("tiktok", "tˈɪktɑːk"),
        ("numpy", "nˈʌmpi"),
        ("quidditch", "kwˈɪdɪtʃ"),
        ("chatgpt", "tʃˈætɡpt"),
        ("huawei", "hjˈuːɐwˌeɪ"),
    ] {
        assert_eq!(m.predict(word).as_deref(), Some(phones), "{}", word);
    }
}

#[test]
fn decoding_is_deterministic() {
    // Greedy decoding has no sampling: the same word always reads the same.
    let m = model();
    let first = m.predict("thiomersal");
    for _ in 0..3 {
        assert_eq!(m.predict("thiomersal"), first);
    }
}

#[test]
fn declines_what_it_was_not_trained_on() {
    let m = model();
    assert!(!m.accepts("việt"), "Vietnamese letters are outside its alphabet");
    assert!(!m.accepts("Tiktok"), "input is lowercase");
    assert!(!m.accepts(""));
    assert!(!m.accepts(&"a".repeat(25)), "longer than any training word");
    assert_eq!(m.predict("việt"), None);
}

#[test]
fn rejects_a_file_that_is_not_a_model() {
    assert!(NeuralG2P::load(DICT).is_err());
    assert!(NeuralG2P::load("does/not/exist.bin").is_err());
}

#[test]
fn engine_reads_unknown_words_with_the_model() {
    // "samtron" is not in the dictionary. Splitting read it as two Vietnamese
    // syllables, "sˈaːm tʃˈɔn"; the model reads the name as one English word.
    let e = G2PEngine::new(DICT).unwrap();
    assert_eq!(e.phonemize("samtron"), "sˈæmtɹɑːn");
    assert_eq!(e.phonemize("thiomersal"), "θˌaɪoʊmˈɜːsəl");
}

#[test]
fn engine_without_the_model_still_reads_unknown_words() {
    // A C host that ships only sea_g2p.bin gets the old dictionary split.
    let dir = std::env::temp_dir().join(format!("sea_g2p_nomodel_{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let dict = dir.join("sea_g2p.bin");
    if !dict.exists() {
        std::fs::copy(DICT, &dict).unwrap();
    }
    let e = G2PEngine::new(dict.to_str().unwrap()).unwrap();
    assert_eq!(e.phonemize("samtron"), "sˈaːm tʃˈɔn");
    std::fs::remove_dir_all(&dir).ok();
}
