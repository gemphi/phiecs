#[allow(unused_imports)]
use super::*;

#[inline]
pub(super) fn bump(list: &mut Followers, id: WordId) {
    match list.binary_search_by_key(&id, |(k, _)| *k) {
        Ok(i) => list[i].1 = list[i].1.saturating_add(1),
        Err(i) => list.insert(i, (id, 1)),
    }
}

#[inline]
pub(super) fn lookup(list: &[(WordId, u32)], id: WordId) -> u32 {
    match list.binary_search_by_key(&id, |(k, _)| *k) {
        Ok(i) => list[i].1,
        Err(_) => 0,
    }
}

#[inline]
pub(super) fn total_of(list: &[(WordId, u32)]) -> u32 {
    list.iter().map(|(_, c)| *c).sum()
}
