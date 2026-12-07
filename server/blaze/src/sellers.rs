//! The clubs that sell on the transfer market.
//!
//! Clubs are numbered in the order they were founded: club `n` was founded
//! `n` steps after Ultimate Team opened (FIFA 09, 20 March 2009), at a steady
//! rate, so new clubs keep appearing up to the present. A club's name and
//! founding date come from its number alone, so a seller is the same club
//! every time it is seen. The names are this project's own, built from parts.

use crate::market::mix;

/// FIFA 09 Ultimate Team opened, 20 March 2009 00:00 UTC.
pub const FIRST_CLUB: u64 = 1_237_507_200;
/// One new club this often, on average (about 52,000 a year).
const EVERY: u64 = 600;
/// Clubs founded this recently sell more than their number alone gives.
const RECENT: u64 = 120 * 86_400;
/// One listing in this many comes from a recently founded club.
const RECENT_SHARE: u64 = 4;
/// The longest name made (FUT's own club names were short).
const LONGEST: usize = 20;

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

const WHOLE: &[&str] = &[
    "Rovers FC", "Athletic 09", "Dynamo XI", "The Reds", "Park Lane", "Kop End", "Samba Stars", "Tiki Taka",
    "North Bank", "Calcio Club", "Old Boys", "Counter FC", "Galacticos", "Sunday Side", "Route One", "False Nine",
    "Catenaccio", "Wing Play", "Total FC", "Super Subs", "Clean Sheet", "Top Bins", "Park The Bus", "Golden Boot",
    "Gegenpress", "Long Ball", "Box To Box", "Back Four", "Three At The Back", "Diamond FC", "Hold Up Play",
    "Through Ball", "Near Post", "Far Post", "Bar Down", "Worldie FC", "Screamer XI", "Panenka", "Rabona FC",
    "Nutmeg United", "Step Over", "Elastico", "Rainbow Flick", "Scorpion Kick", "Bicycle Kick", "Hat Trick",
    "Brace FC", "Golden Goal", "Extra Time", "Injury Time", "Last Minute", "Late Winner", "Own Goal FC",
    "Offside Trap", "Red Card XI", "Yellow Wall", "Away End", "Home End", "Terrace FC", "Floodlights",
    "Matchday XI", "Kick Off", "Half Time", "Full Time", "Final Whistle", "Penalty Box", "Six Yard Box",
    "Centre Circle", "Corner Flag", "Touchline", "Dugout FC", "Bench Warmers", "Fergie Time", "Pressing Game",
    "Sweeper Keeper", "Libero FC", "Regista", "Trequartista", "Mezzala", "Number Ten", "Target Man",
    "Poacher FC", "Fox In The Box", "Super Sub", "Wonderkids", "Youth Academy", "Pack Luck", "Walkout FC",
    "In Form", "Buy Now", "Snipers FC", "Trade Pile", "Bid War", "Quick Sell", "Chemistry XI", "Full Chem",
    "Perfect Link", "Hybrid FC", "Squad Builders", "Div One", "Cup Runners", "Title Race", "Relegation FC",
    "Promotion Push", "Treble Winners", "Double Winners", "Invincibles", "Underdogs", "Giant Killers",
    "Dark Horses", "The Usual Suspects", "Sunday League", "Five A Side", "Jumpers For Posts", "Muddy Boots",
    "Shin Pads", "Astro Turf", "Wet Tuesday", "Cold Night", "Boxing Day", "New Years Day", "Derby Day",
];

const PLACES: &[&str] = &[
    "Ashford", "Kingsbury", "Elmwood", "Harrowgate", "Millbrook", "Stonebridge", "Westfield", "Northwick",
    "Eastleigh", "Southport", "Riverside", "Hillcrest", "Oakfield", "Redhill", "Blackwater", "Whitecliff",
    "Greenvale", "Bramley", "Thornbury", "Fairhaven", "Lakeside", "Marston", "Brookfield", "Clayton",
    "Dunmore", "Avondale", "Hartley", "Linton", "Mossley", "Norbury", "Pendle", "Quarry Bank", "Radley",
    "Selby", "Tilbury", "Upton", "Vale", "Wexley", "Yardley", "Alderley", "Brampton", "Carlow", "Dalton",
    "Easton", "Fenwick", "Garston", "Holbeck", "Ilford", "Jarrow", "Kendal", "Langley", "Medway", "Newbury",
    "Orton", "Padstow", "Ramsey", "Saltash", "Tamworth", "Ulverston", "Ventnor", "Whitby", "Wigston",
    "Aldmere", "Bexwell", "Corbridge", "Dunholm", "Elsdon", "Farnley", "Glenmore", "Hawick", "Inverlee",
    "Kirkham", "Lochside", "Montrose", "Nairn", "Portlee", "Rosedale", "Strathmore", "Torbay", "Wolvercote",
    "San Lorenzo", "Monteverde", "Villanova", "Castelnuovo", "Rocca", "Porto Alto", "Aguaviva", "Valdemar",
    "Sankt Anton", "Nordheim", "Altstadt", "Waldberg", "Rosenthal", "Lindau", "Bergfeld", "Heidenau",
];

const BEFORE: &[&str] = &[
    "FC", "AFC", "AC", "SC", "Real", "Sporting", "Atletico", "Inter", "Dynamo", "Racing", "Union", "Olympique",
    "Deportivo", "CD", "SV", "VfB", "Spartak", "Lokomotiv", "Club", "Royal", "United", "Athletic", "KV", "SK",
];

const AFTER: &[&str] = &[
    "FC", "AFC", "United", "City", "Town", "Rovers", "Rangers", "Wanderers", "Athletic", "Albion", "Villa",
    "Celtic", "Harriers", "Dynamo", "Sporting", "Academy", "Athletico", "Borough", "County", "Orient", "Argyle",
    "Thistle", "Swifts", "Victoria", "Olympic", "XI", "Utd", "Juniors", "Vets", "Reserves", "Colts", "Casuals",
];

const COLOURS: &[&str] = &[
    "Red", "Blue", "Black", "White", "Golden", "Silver", "Green", "Claret", "Amber", "Crimson", "Scarlet",
    "Royal", "Iron", "Steel", "Bronze", "Emerald", "Navy", "Sky Blue", "Purple", "Orange", "Dark", "Wild",
    "Mighty", "Flying", "Roaring", "Fearless", "Brave", "Proud", "Young", "Old", "Northern", "Southern",
    "Eastern", "Western", "Coastal", "Highland", "Lowland", "Royal Blue", "Midnight", "Thunder",
];

const ANIMALS: &[&str] = &[
    "Lions", "Tigers", "Wolves", "Eagles", "Hawks", "Foxes", "Bears", "Bulls", "Stags", "Rams", "Owls",
    "Magpies", "Robins", "Swans", "Seagulls", "Hornets", "Wasps", "Bees", "Panthers", "Jaguars", "Falcons",
    "Ravens", "Crows", "Badgers", "Otters", "Sharks", "Dolphins", "Vipers", "Cobras", "Dragons", "Griffins",
    "Knights", "Spartans", "Titans", "Warriors", "Gladiators", "Vikings", "Pirates", "Raiders", "Rebels",
    "Saints", "Pilgrims", "Monks", "Mariners", "Sailors", "Miners", "Millers", "Potters", "Cobblers",
    "Hatters", "Blades", "Gunners", "Cannons", "Rockets", "Comets", "Stars", "Meteors", "Storm", "Lightning",
    "Hurricanes", "Cyclones", "Tornadoes", "Phoenix", "Kings", "Queens", "Royals", "Barons", "Dukes",
];

const PEOPLE: &[&str] = &[
    "Dave", "Mike", "Tom", "Sam", "Joe", "Ben", "Jack", "Dan", "Chris", "Matt", "Rob", "Steve", "Paul",
    "Gaz", "Kev", "Lee", "Jon", "Rich", "Andy", "Nick", "Luca", "Marco", "Pablo", "Diego", "Carlos", "Luis",
    "Jose", "Hugo", "Leo", "Max", "Felix", "Jonas", "Lars", "Sven", "Pierre", "Yann", "Theo", "Ali", "Omar",
    "Kofi", "Raj", "Dev", "Kenji", "Jin", "Ivan", "Dimi", "Nico", "Rui", "Tiago", "Bruno", "Kai", "Finn",
];

const CREWS: &[&str] = &["XI", "Squad", "Boys", "Men", "Army", "Crew", "Gang", "Team", "Side", "Lads", "Allstars"];

/// Club `n`'s name.
fn name(n: u64) -> String {
    // A few tries for a short enough name; the whole names always are.
    for attempt in 0..4 {
        let name = made(mix(n ^ attempt << 40 ^ 0x4E414D45));
        if name.len() <= LONGEST {
            return name;
        }
    }
    WHOLE[(mix(n) % WHOLE.len() as u64) as usize].to_string()
}

fn made(h: u64) -> String {
    let at = |list: &'static [&'static str], shift: u32| -> &'static str { list[((h >> shift) % list.len() as u64) as usize] };
    // Two digits, as a year or a number: 69 to 99, or 00 to 13.
    let year = || {
        let y = (h >> 48) % 45;
        format!("{:02}", if y < 31 { 69 + y } else { y - 31 })
    };
    match h % 100 {
        0..15 => at(WHOLE, 8).to_string(),
        15..32 => format!("{} {}", at(PLACES, 8), at(AFTER, 20)),
        32..44 => format!("{} {}", at(BEFORE, 8), at(PLACES, 20)),
        44..58 => format!("{} {}", at(COLOURS, 8), at(ANIMALS, 20)),
        58..68 => format!("{} {}", at(PLACES, 8), at(ANIMALS, 20)),
        68..76 => format!("{} {}", at(ANIMALS, 8), at(AFTER, 20)),
        76..84 => format!("{}'s {}", at(PEOPLE, 8), at(CREWS, 20)),
        84..92 => format!("{} {}", at(PLACES, 8), year()),
        _ => format!("{} {}", at(ANIMALS, 8), year()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    const NOW: u64 = 1_796_601_600; // 2026-12-07

    #[test]
    fn names_are_many_short_and_safe() {
        let names: HashSet<String> = (0..20_000).map(name).collect();
        assert!(names.len() > 10_000, "only {} different names", names.len());
        for n in &names {
            assert!(!n.is_empty() && n.len() <= LONGEST, "{n:?}");
            assert!(n.chars().all(|c| c.is_ascii_alphanumeric() || c == ' ' || c == '\''), "{n:?}");
        }
    }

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
