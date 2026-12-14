//! Type aliases for hashing-based collections configured with a specific hasher,
//! as used in various places thorough the API

use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;

/// [`indexmap::IndexMap`] configured with a specific hasher
pub type IndexMap<K, V> = indexmap::IndexMap<K, V, foldhash::fast::RandomState>;

/// [`indexmap::IndexSet`] configured with a specific hasher
pub type IndexSet<T> = indexmap::IndexSet<T, foldhash::fast::RandomState>;

/// [`std::collections::HashMap`] configured with a specific hasher
pub type HashMap<K, V> = std::collections::HashMap<K, V, foldhash::fast::RandomState>;

/// [`std::collections::HashSet`] configured with a specific hasher
pub type HashSet<T> = std::collections::HashSet<T, foldhash::fast::RandomState>;

/// Order-independent equality for collections of uniquely-named items
/// (e.g. arguments, input value definitions). Assumes names are unique per the
/// GraphQL spec; behavior is unspecified for duplicate names.
pub(crate) fn eq_unique_by_name<T: PartialEq>(
    a: &[crate::Node<T>],
    b: &[crate::Node<T>],
    get_name: impl Fn(&T) -> &crate::Name,
) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.iter().all(|item_a| {
        let name = get_name(item_a);
        b.iter()
            .filter(|item_b| get_name(item_b) == name)
            .any(|item_b| item_a == item_b)
    })
}

/// Order-independent hash for collections whose `PartialEq` is order-independent
/// (e.g. `IndexMap`, `IndexSet`). Adds the per-element hashes, which is
/// commutative and, unlike XOR, does not cancel out items that appear twice.
pub(crate) fn hash_unordered<H: Hasher, T: Hash>(
    items: impl Iterator<Item = T>,
    state: &mut H,
    len: usize,
) {
    len.hash(state);
    let mut combined = 0u64;
    for item in items {
        let mut h = DefaultHasher::new();
        item.hash(&mut h);
        combined = combined.wrapping_add(h.finish());
    }
    combined.hash(state);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::BuildHasher;

    fn unordered_hash(items: &[&str]) -> u64 {
        let mut state = foldhash::fast::FixedState::default().build_hasher();
        hash_unordered(items.iter(), &mut state, items.len());
        state.finish()
    }

    #[test]
    fn unordered_hash_ignores_order_and_keeps_duplicates_apart() {
        assert_eq!(unordered_hash(&["a", "b"]), unordered_hash(&["b", "a"]));
        assert_ne!(unordered_hash(&["a", "a"]), unordered_hash(&["b", "b"]));
    }
}
