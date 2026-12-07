//! The procedures that pick among choices, shared by the kinds that take any of them.
//!
//! Pattern: Value Object – a list of words of fs-tally's registry. `availability` is the date poll's own.

pub(super) const CHOOSING: [&str; 10] = [
    "approval",
    "borda",
    "consent",
    "instant-runoff",
    "majority",
    "plurality",
    "schulze",
    "score",
    "supermajority",
    "systemic-consensing",
];

#[cfg(test)]
mod tests {
    use super::CHOOSING;

    #[test]
    fn every_word_of_the_list_is_a_key_of_fs_tally() {
        let methods = fs_tally::methods();
        for word in CHOOSING {
            assert!(methods.get(word).is_some(), "{word}");
        }
    }
}
