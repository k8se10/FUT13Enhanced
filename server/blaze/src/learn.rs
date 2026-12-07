//! What the market learns from real trades.
//!
//! The researched prices (`market::value`) are the starting point. Each trade
//! a real person makes is an observation of what a card is worth; an online
//! model learns a correction from them, slowly: one trade moves a card a few
//! per cent, and similar cards (same league, nation, rating, role, pace) a
//! little with it. Corrections fade by half each week without new trades and
//! never take a price below half or above double its researched value.
//!
//! The simulated buyers and sellers are not observations: they price from this
//! model, so learning from them would only feed it back to itself.
//!
//! Prices must stay the same for a listing's whole life, so a change takes
//! effect from the next market window, and every recent version of the model
//! is kept: a listing is priced by the version its window had.

use crate::cards::{CardDb, line, tier};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

/// The market's window length, in seconds (market.rs).
pub const WINDOW: u64 = 3600;
/// Corrections halve after this many windows (a week).
const HALF_LIFE: f64 = 168.0;
/// Versions older than this many windows are dropped once a newer one covers
/// that time (three days).
const KEEP: u64 = 72;
/// How far a card's learned correction may go: half to double, in log terms.
const MOST: f64 = std::f64::consts::LN_2;
/// Learning rates: for the card itself, and for each trait it shares.
const CARD_RATE: f64 = 0.15;
const TRAIT_RATE: f64 = 0.02;
/// One weight may go no further than this.
const MOST_WEIGHT: f64 = 0.5;
const FILE: &str = "market_model.txt";

/// What a real trade says about a card.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Trade {
    /// Someone paid this much for it (Buy Now, or a won auction).
    Bought(i64),
    /// A real seller's card sold for this much.
    Sold(i64),
    /// A real seller's listing ended unsold.
    Unsold,
}

/// One version of the learned weights, in force from window `from`.
#[derive(Clone, Debug, Default, PartialEq)]
struct Version {
    from: u64,
    weights: HashMap<String, f64>,
}

#[derive(Debug, Default, PartialEq)]
pub struct Model {
    /// Oldest first.
    versions: Vec<Version>,
}

/// The traits a card's correction is shared through, and its own key first.
fn features(db: &CardDb, card: i64) -> Vec<String> {
    let mut keys = vec![format!("card:{card}")];
    match db.player(card) {
        Some(p) => {
            let base = p.id & 0xFF_FFFF;
            if base != p.id {
                keys.push(format!("player:{base}"));
            }
            keys.push(format!("league:{}", db.leagues.get(&p.team).copied().unwrap_or(0)));
            keys.push(format!("nation:{}", p.nation));
            keys.push(format!("rating:{}", p.rating));
            keys.push(format!("role:{}:{}", line(p.position), tier(p.rating)));
            // A keeper's first number is not pace.
            if p.position != 0 {
                keys.push(format!("pace:{}", p.attributes[0] / 4));
            }
        }
        None => keys.push(format!("kind:{}", db.item_kind(card).unwrap_or("other"))),
    }
    keys
}

/// What a trade says the correction should move by, in log terms, given the
/// price the market shows now.
fn signal(trade: Trade, now_price: i64) -> f64 {
    let ratio = |paid: i64| (paid.max(1) as f64 / now_price.max(1) as f64).ln();
    match trade {
        // Paying a price shows the card is worth at least that, and a buyer
        // is demand in itself.
        Trade::Bought(paid) => ratio(paid).clamp(0.0, 0.5) + 0.03,
        Trade::Sold(paid) => ratio(paid).clamp(-0.5, 0.5),
        // More supply than buyers.
        Trade::Unsold => -0.04,
    }
}

impl Model {
    fn decay(windows: u64) -> f64 {
        0.5_f64.powf(windows as f64 / HALF_LIFE)
    }

    /// The version in force in `window`.
    fn version(&self, window: u64) -> Option<&Version> {
        self.versions.iter().rev().find(|v| v.from <= window)
    }

    /// The learned weights in force in `window`, faded since they were set.
    fn weights(&self, window: u64) -> HashMap<String, f64> {
        let Some(v) = self.version(window) else { return HashMap::new() };
        let fade = Self::decay(window - v.from);
        v.weights.iter().map(|(k, w)| (k.clone(), w * fade)).collect()
    }

    /// What a card's price is multiplied by in `window`.
    pub fn factor(&self, db: &CardDb, card: i64, window: u64) -> f64 {
        let Some(v) = self.version(window) else { return 1.0 };
        let sum: f64 = features(db, card).iter().filter_map(|k| v.weights.get(k)).sum();
        (sum * Self::decay(window - v.from)).clamp(-MOST, MOST).exp()
    }

    /// Learn from a trade made in `window` when the market priced the card at
    /// `now_price`. It counts from the next window. Returns the move, in log
    /// terms, for the log.
    pub fn learn(&mut self, db: &CardDb, card: i64, trade: Trade, now_price: i64, window: u64) -> f64 {
        let y = signal(trade, now_price);
        let next = window + 1;
        // (A clock set back keeps adding to the newest version.)
        if self.versions.last().is_none_or(|v| v.from < next) {
            let weights = self.weights(next);
            self.versions.push(Version { from: next, weights });
        }
        let latest = self.versions.last_mut().expect("just pushed");
        for (i, key) in features(db, card).into_iter().enumerate() {
            let rate = if i == 0 { CARD_RATE } else { TRAIT_RATE };
            let w = latest.weights.entry(key).or_insert(0.0);
            *w = (*w + rate * y).clamp(-MOST_WEIGHT, MOST_WEIGHT);
        }
        latest.weights.retain(|_, w| w.abs() > 1e-4);
        // Keep the newest version that is already old, and everything after.
        let cutoff = window.saturating_sub(KEEP);
        if let Some(keep) = self.versions.iter().rposition(|v| v.from <= cutoff) {
            self.versions.drain(..keep);
        }
        y
    }

    /// `v <from>` then `<key> <weight>` lines, per version.
    pub fn text(&self) -> String {
        let mut out = String::new();
        for v in &self.versions {
            out += &format!("v {}\n", v.from);
            let mut keys: Vec<&String> = v.weights.keys().collect();
            keys.sort();
            for k in keys {
                out += &format!("{k} {:.6}\n", v.weights[k]);
            }
        }
        out
    }

    pub fn parse(text: &str) -> Model {
        let mut versions: Vec<Version> = Vec::new();
        for line in text.lines() {
            let mut parts = line.split_whitespace();
            match (parts.next(), parts.next()) {
                (Some("v"), Some(from)) => {
                    if let Ok(from) = from.parse() {
                        versions.push(Version { from, weights: HashMap::new() });
                    }
                }
                (Some(key), Some(w)) => {
                    if let (Some(v), Ok(w)) = (versions.last_mut(), w.parse::<f64>()) {
                        v.weights.insert(key.to_string(), w.clamp(-MOST_WEIGHT, MOST_WEIGHT));
                    }
                }
                _ => {}
            }
        }
        versions.sort_by_key(|v| v.from);
        Model { versions }
    }

    fn save(&self, path: &Path) -> std::io::Result<()> {
        let mut beside = path.as_os_str().to_owned();
        beside.push(".tmp");
        std::fs::write(&beside, self.text())?;
        std::fs::rename(&beside, path)
    }
}

static MODEL: Mutex<Option<Model>> = Mutex::new(None);

fn path() -> PathBuf {
    crate::paths::data(FILE)
}

/// Run `f` on the server's model, loading it the first time.
fn with<T>(f: impl FnOnce(&mut Model) -> T) -> T {
    let mut guard = MODEL.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    let model = guard.get_or_insert_with(|| {
        // Tests never touch the player's files.
        if cfg!(test) {
            return Model::default();
        }
        std::fs::read_to_string(path()).map(|t| Model::parse(&t)).unwrap_or_default()
    });
    f(model)
}

/// What a card's price is multiplied by in `window`.
pub fn factor(db: &CardDb, card: i64, window: u64) -> f64 {
    with(|m| m.factor(db, card, window))
}

/// Learn from a trade a real person made at Unix time `now`.
pub fn observe(db: &CardDb, card: i64, trade: Trade, now: u64) {
    // Tests share this model: each one's trades would move the others' prices.
    if cfg!(test) {
        return;
    }
    let window = now / WINDOW;
    let price = crate::market::price(db, card, window);
    let (moved, saved) = with(|m| {
        let moved = m.learn(db, card, trade, price, window);
        (moved, m.save(&path()))
    });
    crate::warn(&format!("market model: card {card} {trade:?} at a market price of {price}: moved {moved:+.3}, from the next hour"));
    if let Err(e) = saved {
        crate::warn(&format!("market model: could not save {}: {e}", path().display()));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::cards::Player;

    fn db() -> CardDb {
        let mut db = crate::club::tests::fake();
        db.leagues = [(1, 13), (2, 53)].into();
        let card = |id, team, nation, pace| Player { id, name: String::new(), nation, rating: 74, position: 25, team, rare: 1, attributes: [pace, 70, 60, 70, 40, 70] };
        db.players = vec![card(1, 1, 14, 93), card(2, 1, 14, 92), card(3, 2, 45, 60)];
        db
    }

    #[test]
    fn a_purchase_raises_the_card_a_little_and_like_cards_less_from_the_next_hour() {
        let db = db();
        let mut m = Model::default();
        m.learn(&db, 1, Trade::Bought(12_000), 10_000, 100);
        assert_eq!(m.factor(&db, 1, 100), 1.0, "the running hour keeps its prices");
        let (same, like, other) = (m.factor(&db, 1, 101), m.factor(&db, 2, 101), m.factor(&db, 3, 101));
        assert!(same > like && like > other && other >= 1.0, "{same} {like} {other}");
        assert!(same < 1.06, "slowly: {same}");
    }

    #[test]
    fn unsold_listings_lower_it_and_it_fades_back() {
        let db = db();
        let mut m = Model::default();
        for w in 0..20 {
            m.learn(&db, 3, Trade::Unsold, 10_000, w);
        }
        let low = m.factor(&db, 3, 20);
        assert!(low < 0.95, "{low}");
        let later = m.factor(&db, 3, 20 + 168);
        assert!((later.ln() - low.ln() / 2.0).abs() < 1e-9, "halves in a week: {low} {later}");
    }

    #[test]
    fn it_never_goes_past_double_or_half() {
        let db = db();
        let mut m = Model::default();
        for w in 0..2_000 {
            m.learn(&db, 1, Trade::Bought(1_000_000), 10_000, w);
        }
        assert!(m.factor(&db, 1, 2_000) <= 2.0 + 1e-9);
        assert!(m.versions.len() <= KEEP as usize + 2, "old versions go: {}", m.versions.len());
    }

    #[test]
    fn an_old_listing_keeps_the_price_it_had() {
        let db = db();
        let mut m = Model::default();
        m.learn(&db, 1, Trade::Bought(12_000), 10_000, 50);
        let before = m.factor(&db, 1, 60);
        m.learn(&db, 1, Trade::Bought(12_000), 10_000, 70);
        assert_eq!(m.factor(&db, 1, 60), before);
        assert_eq!(Model::parse(&m.text()).text(), m.text());
    }
}
