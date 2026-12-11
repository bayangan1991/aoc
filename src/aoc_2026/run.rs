use crate::aoc_2026;
use crate::aoc_2026::util::read_2026;
use shared::types::Day;

pub fn run() -> impl Iterator<Item = Day> {
    let days: [Day; _] = [
        // region: Exec
        ("1", "Ryan", || {
            aoc_2026::days::day_01::exec(&read_2026("01"))
        }),
        ("2", "Ryan", || {
            aoc_2026::days::day_02::exec(&read_2026("02"))
        }),
        ("3", "Ryan", || {
            aoc_2026::days::day_03::exec(&read_2026("03"))
        }),
        ("4", "Ryan", || {
            aoc_2026::days::day_04::exec(&read_2026("04"))
        }),
        ("5", "Ryan", || {
            aoc_2026::days::day_05::exec(&read_2026("05"))
        }),
        ("6", "Ryan", || {
            aoc_2026::days::day_06::exec(&read_2026("06"))
        }),
        ("7", "Ryan", || {
            aoc_2026::days::day_07::exec(&read_2026("07"))
        }),
        ("8", "Ryan", || {
            aoc_2026::days::day_08::exec(&read_2026("08"))
        }),
        ("9", "Ryan", || {
            aoc_2026::days::day_09::exec(&read_2026("09"))
        }),
        ("10", "Ryan", || {
            aoc_2026::days::day_10::exec(&read_2026("10"))
        }),
        ("11", "Ryan", || {
            aoc_2026::days::day_11::exec(&read_2026("11"))
        }),
        // endregion
    ];
    days.into_iter()
}
