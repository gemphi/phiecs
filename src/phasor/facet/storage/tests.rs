#[allow(unused_imports)]
use super::*;


#[test]
fn test_words_outside_the_ngram_tables_survive() {
    // A word added to the lexicon but never seen in a bigram has no id yet.
    let mut facet = Facet::new();
    facet.get_or_init("orphan");
    let path = std::env::temp_dir().join("phiano_storage_orphan.chroma");
    let path = path.to_str().unwrap();
    Storage::save(&facet, path).unwrap();
    let back = Storage::load(path).unwrap();
    assert!(back.contains_word("orphan"));
}

/// FNV-1a over the whole file, so a changed byte is a changed number.
fn fold(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf29ce484222325u64, |h, b| (h ^ *b as u64).wrapping_mul(0x100000001b3))
}

/// The bytes a save writes are the format, and the body structs are only
/// how it is declared: bincode writes a struct's fields in order, so
/// rewriting the three readers as one generic body (2026-11-25) must leave
/// every byte where it was. One word and no tables, since a facet's
/// lexicon is a map and a map has no order.
#[test]
fn the_written_bytes_are_the_format() {
    let mut facet = Facet::new();
    facet.get_or_init("one");
    let path = std::env::temp_dir().join("phiecs_storage_format.chroma");
    let path = path.to_str().unwrap();
    Storage::save(&facet, path).unwrap();
    let bytes = std::fs::read(path).unwrap();
    assert_eq!(
        (bytes.len(), fold(&bytes)),
        (483, 10583984738859890496),
        "the saved bytes moved: a v6 file this build writes is no longer the one it wrote before"
    );
    let back = Storage::load(path).unwrap();
    assert!(back.contains_word("one") && back.vocabulary_size() == facet.vocabulary_size());
}
