#[allow(unused_imports)]
use super::*;

// ── v1 and v2: the string-keyed body ─────────────────────────────────

/// The body of a v1 or v2 file: n-grams keyed by the words themselves,
/// before they were interned. v1 is parsed by hand (`read_v1_lexicon`,
/// its bincode being fixed-int) and v2 by bincode, and the two said the
/// same five fields twice. `#[serde(default)]` stood on v2's four: bincode
/// is positional and reads every field in order, so it never fired.
#[derive(Deserialize)]
pub(super) struct StringKeyed {
    pub(super) lexicon: HashMap<String, LegacyPhasor>,
    pub(super) bigrams: HashMap<String, HashMap<String, u32>>,
    pub(super) trigrams: HashMap<String, HashMap<String, u32>>,
    pub(super) phase_lags: HashMap<String, HashMap<String, f64>>,
    pub(super) grounded_version: u32,
}

/// A cursor over a bincode body with fixed-int encoding, little-endian.
pub(super) struct V1Reader<'a> {
    pub(super) body: &'a [u8],
    pub(super) o: usize,
}

/// Storage - facade for persisting and loading facets to/from disk.
pub struct Storage;
