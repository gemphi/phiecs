//! The lexicon: the names, and the ids they are known by.
//!
//! `mod.rs` holds the type; this file holds its content, as everywhere else in
//! this workspace. Apple's `EntityGenerator` is one `AtomicU64` that counts up
//! (`reality-foundation/entity.rs:39`); a language needs the inverse map too —
//! id → spelling — because every report a person reads is in words.
//!
//! The crate interned words twice: here for the ECS, where an id is an opaque
//! [`Word`], and in `phasor::facet` for the n-gram tables, where an id is the
//! `u32` the file format stores. The mechanism is the same one and stands here
//! once, over whatever [`Id`] the register issues (2026-11-27).

use super::Word;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::hash::Hash;

/// What a lexicon issues: a dense id that is its own index, so it addresses a
/// [`crate::store::Dense`] column or a row of a stored table directly.
pub trait Id: Copy + Eq + Hash {
    /// The id of the `index`th word interned.
    fn of(index: usize) -> Self;

    /// Its index, counted from the first word the lexicon issued.
    fn index(self) -> usize;
}

impl Id for Word {
    fn of(index: usize) -> Self {
        Word(index as u32)
    }

    fn index(self) -> usize {
        self.0 as usize
    }
}

/// The facet's n-gram tables key on the bare id the file format stores.
impl Id for u32 {
    fn of(index: usize) -> Self {
        index as u32
    }

    fn index(self) -> usize {
        self as usize
    }
}

/// Interns spellings and issues ids. Ids are dense from 0, so they index a
/// [`crate::store::Dense`] directly.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Lexicon<I = Word> {
    ids: HashMap<String, I>,
    words: Vec<String>,
}

impl<I> Default for Lexicon<I> {
    fn default() -> Self {
        Self { ids: HashMap::new(), words: Vec::new() }
    }
}

impl<I: Id> Lexicon<I> {
    pub fn new() -> Self {
        Self::default()
    }

    /// The id for `spelling`, interning it if this is its first sighting.
    pub fn intern(&mut self, spelling: &str) -> I {
        if let Some(w) = self.ids.get(spelling) {
            return *w;
        }
        let w = I::of(self.words.len());
        self.words.push(spelling.to_string());
        self.ids.insert(spelling.to_string(), w);
        w
    }

    /// The id for `spelling`, only if it has been seen.
    pub fn get(&self, spelling: &str) -> Option<I> {
        self.ids.get(spelling).copied()
    }

    /// Its spelling, or `None` for an id this lexicon did not issue.
    pub fn spelling(&self, word: I) -> Option<&str> {
        self.words.get(word.index()).map(String::as_str)
    }

    pub fn len(&self) -> usize {
        self.words.len()
    }

    pub fn is_empty(&self) -> bool {
        self.words.is_empty()
    }

    /// Every word, in id order.
    pub fn iter(&self) -> impl Iterator<Item = (I, &str)> {
        self.words.iter().enumerate().map(|(i, s)| (I::of(i), s.as_str()))
    }

    /// The whole id→word table, for writing it down.
    pub fn words(&self) -> &[String] {
        &self.words
    }

    /// Rebuilds a lexicon from a table it wrote down. The ids come back as
    /// they were, the table being in id order.
    pub fn from_words(words: Vec<String>) -> Self {
        let ids = words.iter().enumerate().map(|(i, w)| (w.clone(), I::of(i))).collect();
        Self { ids, words }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn interning_is_stable_and_dense() {
        let mut lex: Lexicon<Word> = Lexicon::new();
        let a = lex.intern("morning");
        let b = lex.intern("regard");
        assert_eq!(a, lex.intern("morning"));
        assert_eq!((a.id(), b.id()), (0, 1));
        assert_eq!(lex.spelling(b), Some("regard"));
        assert_eq!(lex.get("absent"), None);
    }

    /// The facet's register issues the bare ids its file format stores, and
    /// the table it writes down reads back as the same ids.
    #[test]
    fn a_lexicon_of_bare_ids_comes_back_as_it_was_written() {
        let mut lex: Lexicon<u32> = Lexicon::new();
        for w in ["ownership", "borrowing", "lifetime"] {
            lex.intern(w);
        }
        let again = Lexicon::<u32>::from_words(lex.words().to_vec());
        assert_eq!(again.get("borrowing"), Some(1));
        assert_eq!(again.spelling(2), Some("lifetime"));
        assert_eq!((again.len(), again.is_empty()), (3, false));
    }
}
