use crate::aoc_2015;
use crate::aoc_2015::util::read_2015;
use shared::types::Day;

pub fn run() -> impl Iterator<Item = Day> {
    let days: [Day; _] = [
        // region: Exec
        ("1", "Ryan", || {
            aoc_2015::days::day_01::exec(&read_2015("01"))
        }),
        ("2", "Ryan", || {
            aoc_2015::days::day_02::exec(&read_2015("02"))
        }),
        ("3", "Ryan", || {
            aoc_2015::days::day_03::exec(&read_2015("03"))
        }),
        //We don't talk about this one
        ("4", "Ryan", || {
            aoc_2015::days::day_04::exec(&read_2015("04"))
        }),
("5", "Ryan", || aoc_2015::days::day_05::exec(&read_2015("05"))),
        // endregion,
    ];
    days.into_iter()
}
