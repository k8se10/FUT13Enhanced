//! The clubs that sell on the transfer market.
//!
//! Clubs are numbered in the order they were founded: club `n` was founded
//! `n` steps after Ultimate Team opened (FIFA 09, 20 March 2009), at a steady
//! rate, so new clubs keep appearing up to the present. A club's name and
//! founding date come from its number alone, so a seller is the same club
//! every time it is seen. The names are this project's own (`names.rs`).

use crate::market::mix;

mod names;
use names::name;

/// FIFA 09 Ultimate Team opened, 20 March 2009 00:00 UTC.
pub const FIRST_CLUB: u64 = 1_237_507_200;
/// One new club this often, on average (about 52,000 a year).
const EVERY: u64 = 600;
/// Clubs founded this recently sell more than their number alone gives.
const RECENT: u64 = 120 * 86_400;
/// One listing in this many comes from a recently founded club.
const RECENT_SHARE: u64 = 4;

#[derive(Debug, Clone, PartialEq)]
pub struct Seller {
    pub name: String,
    /// Unix time the club was founded.
    pub established: u64,
}

/// Club `n`.
pub fn club(n: u64) -> Seller {
    Seller { name: name(n), established: FIRST_CLUB + n * EVERY + mix(n ^ 0x5EED) % EVERY }
}

/// The seller of a listing that opened at Unix time `opened`, picked by
/// `seed`. Only clubs founded before then can sell.
pub fn pick(seed: u64, opened: u64) -> Seller {
    // Clubs founded by then; the last one may be founded within the step.
    let founded = opened.saturating_sub(FIRST_CLUB) / EVERY;
    let newest = founded.saturating_sub(1);
    let r = mix(seed ^ 0x5E11E5);
    let n = if r.is_multiple_of(RECENT_SHARE) {
        let recent = (RECENT / EVERY).min(newest + 1);
        newest - (r >> 8) % recent
    } else {
        (r >> 8) % (newest + 1)
    };
    club(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const NOW: u64 = 1_796_601_600; // 2026-12-07

    #[test]
    fn a_club_is_always_the_same() {
        assert_eq!(club(123_456), club(123_456));
        assert_eq!(pick(77, NOW), pick(77, NOW));
    }

    #[test]
    fn sellers_go_back_to_2009_and_new_clubs_keep_appearing() {
        let sellers: Vec<Seller> = (0..5_000).map(|s| pick(s, NOW)).collect();
        assert!(sellers.iter().all(|s| (FIRST_CLUB..NOW).contains(&s.established)));
        let year = |s: &Seller| 1970 + s.established / 31_556_952;
        let years: HashSet<u64> = sellers.iter().map(year).collect();
        assert!(years.contains(&2009) && years.contains(&2026), "{years:?}");
        let recent = sellers.iter().filter(|s| s.established + RECENT >= NOW).count();
        assert!(recent > 5_000 / 6, "recent clubs: {recent}");
        // A club founded after a listing opened never sells in it.
        let early = FIRST_CLUB + 10 * 86_400;
        assert!((0..1_000).all(|s| pick(s, early).established < early));
    }
}
