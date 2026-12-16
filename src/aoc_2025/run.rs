use crate::aoc_2025;
use crate::aoc_2025::util::read_2025;
use shared::types::Day;

pub fn run() -> impl Iterator<Item = Day> {
    let days: [Day; _] = [
        // region: Exec
        ("1", "Ryan", || {
            aoc_2025::days::day_01::exec(&read_2025("01"))
        }),
        ("2", "Ryan", || {
            aoc_2025::days::day_02::exec(&read_2025("02"))
        }),
        ("3", "Ryan", || {
            aoc_2025::days::day_03::exec(&read_2025("03"))
        }),
        ("4", "Ryan", || {
            aoc_2025::days::day_04::exec(&read_2025("04"))
        }),
        ("5", "Ryan", || {
            aoc_2025::days::day_05::exec(&read_2025("05"))
        }),
        ("6", "Ryan", || {
            aoc_2025::days::day_06::exec(&read_2025("06"))
        }),
        ("7", "Ryan", || {
            aoc_2025::days::day_07::exec(&read_2025("07"))
        }),
        ("8", "Ryan", || {
            aoc_2025::days::day_08::exec(&read_2025("08"))
        }),
        ("9", "Ryan", || {
            aoc_2025::days::day_09::exec(&read_2025("09"))
        }),
        ("9", "Jarek", || {
            aoc_2025::days::day_09::exec_jarek(&read_2025("09"))
        }),
        ("10", "Ryan", || {
            aoc_2025::days::day_10::exec(&read_2025("10"))
        }),
        ("11", "Ryan", || {
            aoc_2025::days::day_11::exec(&read_2025("11"))
        }),
        ("11", "Evan", || {
            aoc_2025::days::day_11::exec_evan(&read_2025("11"))
        }),
        ("12", "Ryan", || {
            aoc_2025::days::day_12::exec(&read_2025("12"))
        }),
        // endregion
    ];
    days.into_iter()
}
