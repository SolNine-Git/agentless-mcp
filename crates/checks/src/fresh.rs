//! The multiset subtraction that `comment_delta` and `linter_delta` share.

use std::collections::HashMap;
use std::hash::Hash;

/// Returns the `new` items whose key `old` holds fewer times, in the order of `new`.
pub(crate) fn fresh_by<T, K: Hash + Eq>(old: &[T], new: Vec<T>, key: impl Fn(&T) -> K) -> Vec<T> {
    let mut carried: HashMap<K, usize> = HashMap::new();
    for item in old {
        *carried.entry(key(item)).or_default() += 1;
    }
    new.into_iter()
        .filter(|item| match carried.get_mut(&key(item)) {
            Some(left) if *left > 0 => {
                *left -= 1;
                false
            }
            _ => true,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::fresh_by;

    #[test]
    fn a_key_the_old_side_holds_n_times_hides_n_of_the_new_items() {
        let old = [("a", 1), ("a", 2), ("b", 3)];
        let new = vec![("a", 4), ("a", 5), ("a", 6), ("b", 7), ("b", 8), ("c", 9)];
        let fresh = fresh_by(&old, new, |item| item.0);
        assert_eq!(fresh, [("a", 6), ("b", 8), ("c", 9)]);
    }
}
