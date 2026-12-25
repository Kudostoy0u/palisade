//! What stands in front in the shop today: one thing for the week, four or six for the day, of as many kinds as
//! there are.
//!
//! This only decides what is shown first. Everything in the stock is on sale every day at the same price;
//! nothing here is cheaper, scarcer or gone tomorrow. The choice follows from the date and the stock list
//! alone, so everybody sees the same.
use pal_core::math::Rng;
use pal_core::Ware;
use std::mem::discriminant;

const DAY_SECS: u64 = 86_400;
/// Monday, 21 December 2026, in days since 1970. The draws are played forward from here.
const FIRST_DAY: u64 = 20_808;
/// A clock that is centuries wrong costs a few milliseconds, not minutes.
const DAYS_MAX: u64 = 36_500;
const SEED: u64 = 0x5EA_C4A7;
/// Things shown for a day while the stock is small, and as soon as it is large enough to change all of them
/// from one day to the next.
pub const DAILY: usize = 4;
pub const DAILY_FULL: usize = 6;

/// One thing of the stock, as far as the choice needs to know it.
pub(crate) type Choice = (&'static str, Ware);

/// Days since 1970, UTC. The `n` of a daily quest id `day.<n>.x`.
pub fn day_number(unix_secs: u64) -> u64 {
    unix_secs / DAY_SECS
}

/// Weeks that begin on Monday, 00:00 UTC. The `n` of a weekly quest id `week.<n>.x`.
pub fn week_number(unix_secs: u64) -> u64 {
    (day_number(unix_secs) + 3) / 7
}

/// The Monday of a week, as a day number.
pub(crate) fn first_day_of_week(week: u64) -> u64 {
    week.saturating_mul(7).saturating_sub(3)
}

/// Seconds until the choice changes.
pub(crate) fn change_in(unix_secs: u64) -> u32 {
    (DAY_SECS - unix_secs % DAY_SECS) as u32
}

#[derive(Default)]
pub(crate) struct Front {
    pub featured: Vec<&'static str>,
    pub daily: Vec<&'static str>,
}

/// The choice for a day. Yesterday's things stay away as long as there are enough others.
pub(crate) fn front(stock: &[Choice], day: u64) -> Front {
    let count = if stock.len() > DAILY_FULL * 2 { DAILY_FULL } else { DAILY };
    let mut rng = Rng::new(SEED);
    let mut front = Front::default();
    for passed in 0..=day.saturating_sub(FIRST_DAY).min(DAYS_MAX) {
        if passed % 7 == 0 {
            front.featured = draw(&mut rng, stock.to_vec(), &front.featured, 1);
        }
        let others = stock.iter().copied().filter(|(id, _)| !front.featured.contains(id)).collect();
        front.daily = draw(&mut rng, others, &front.daily, count);
    }
    front
}

/// Takes `count` at random: each time from the kind of which the fewest are taken, and those of the `last` time
/// only when that kind has nothing else left.
fn draw(rng: &mut Rng, mut pool: Vec<Choice>, last: &[&str], count: usize) -> Vec<&'static str> {
    for end in (1..pool.len()).rev() {
        pool.swap(end, rng.below(end + 1));
    }
    pool.sort_by_key(|(id, _)| last.contains(id));
    let mut taken: Vec<Choice> = vec![];
    while taken.len() < count && !pool.is_empty() {
        let same = |ware: &Ware| taken.iter().filter(|(_, other)| discriminant(other) == discriminant(ware)).count();
        // the first of the smallest: `min_by_key` keeps the order of the shuffled pool
        let Some(at) = (0..pool.len()).min_by_key(|at| same(&pool[*at].1)) else { break };
        taken.push(pool.remove(at));
    }
    taken.into_iter().map(|(id, _)| id).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const IDS: [&str; 12] = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l"];

    /// A stock of canvases only.
    fn canvases(ids: &[&'static str], day: u64) -> Front {
        let stock: Vec<Choice> = ids.iter().map(|id| (*id, Ware::Paint(id))).collect();
        front(&stock, day)
    }

    /// With enough of everything the day shows one of each kind, and nothing twice running.
    #[test]
    fn a_large_stock_shows_every_kind() {
        let ids = ["a", "b", "c", "d", "e", "f", "g", "h", "i", "j", "k", "l", "m", "n", "o", "p"];
        let kinds = [Ware::Outfit(9), Ware::Glider(2), Ware::Pickaxe(3), Ware::Back(5)];
        let stock: Vec<Choice> = ids.iter().enumerate().map(|(at, id)| (*id, kinds[at % 4])).collect();
        for day in FIRST_DAY..FIRST_DAY + 60 {
            let today = front(&stock, day).daily;
            assert_eq!(today.len(), DAILY_FULL);
            for kind in kinds {
                assert!(today.iter().any(|id| stock.contains(&(*id, kind))), "day {day}: {today:?}");
            }
        }
    }

    fn repeats(ids: &[&'static str], day: u64) -> usize {
        let (one, two) = (canvases(ids, day), canvases(ids, day + 1));
        two.daily.iter().filter(|id| one.daily.contains(id)).count()
    }

    #[test]
    fn nothing_stands_there_two_days_running_while_the_stock_allows_it() {
        for day in FIRST_DAY..FIRST_DAY + 120 {
            // nine or more besides the featured one: always four others
            assert_eq!(repeats(&IDS, day), 0, "day {day}");
            // today's eight: seven besides the featured one, so one of four has to come again
            assert!(repeats(&IDS[..8], day) <= 1, "day {day}");
        }
    }

    #[test]
    fn a_day_has_four_and_the_week_one_of_its_own() {
        for day in FIRST_DAY..FIRST_DAY + 120 {
            let today = canvases(&IDS, day);
            assert_eq!((today.featured.len(), today.daily.len()), (1, DAILY));
            assert!(!today.daily.contains(&today.featured[0]));
            let monday = first_day_of_week(week_number(day * DAY_SECS));
            assert_eq!(today.featured, canvases(&IDS, monday).featured);
            assert_ne!(today.featured, canvases(&IDS, monday + 7).featured);
        }
    }

    #[test]
    fn everything_gets_its_turn() {
        for id in &IDS[..8] {
            assert!((FIRST_DAY..FIRST_DAY + 21).any(|day| canvases(&IDS[..8], day).daily.contains(id)), "{id}");
        }
    }

    #[test]
    fn small_stocks_and_wrong_clocks_are_fine() {
        for day in [0, FIRST_DAY, u64::MAX / DAY_SECS, u64::MAX] {
            assert!(canvases(&[], day).featured.is_empty() && canvases(&["a"], day).daily.is_empty());
            assert_eq!(canvases(&["a", "b", "c"], day).daily.len(), 2);
        }
        assert_eq!((change_in(0), change_in(86_399), change_in(u64::MAX)), (86_400, 1, 61_185));
        assert_eq!((week_number(FIRST_DAY * DAY_SECS), first_day_of_week(2973)), (2973, FIRST_DAY));
        assert_eq!(week_number(FIRST_DAY * DAY_SECS - 1), 2972);
    }
}
