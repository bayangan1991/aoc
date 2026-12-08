use rayon::iter::*;
use std::fmt::Display;
use std::time::{Duration, Instant};
use tabled::settings::Style;
use tabled::{Table, Tabled};
use utils::file::read_input;

mod days;
mod utils;

struct AutoDuration(Duration);
impl Display for AutoDuration {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_fmt(format_args!("{:?}", self.0))
    }
}

#[derive(Tabled)]
struct Result {
    day: usize,
    author: &'static str,
    run_count: usize,
    min_duration: AutoDuration,
    max_duration: AutoDuration,
    avg_duration: AutoDuration,
    mean_duration: AutoDuration,
    part_a: String,
    part_b: String,
}

fn main() {
    let result = [
        // region: Exec
        || (1, "Ryan", days::day_01::exec(&read_input("01"))),
        || (2, "Ryan", days::day_02::exec(&read_input("02"))),
        || (3, "Ryan", days::day_03::exec(&read_input("03"))),
        || (4, "Ryan", days::day_04::exec(&read_input("04"))),
        || (5, "Ryan", days::day_05::exec(&read_input("05"))),
        || (6, "Ryan", days::day_06::exec(&read_input("06"))),
        || (7, "Ryan", days::day_07::exec(&read_input("07"))),
        || (8, "Ryan", days::day_08::exec(&read_input("08"))),
        // endregion
    ]
    .par_iter()
    .map(|f| {
        let mut times = Vec::with_capacity(30);
        let start = Instant::now();
        let (day, author, result) = f();
        let duration = start.elapsed().as_micros();

        let run_count = 1.max(30.min(1000000 / duration)) as usize;

        for _ in 0..run_count {
            let start = Instant::now();
            f();
            times.push(Instant::now().duration_since(start));
        }

        Result {
            day,
            author,
            run_count,
            min_duration: AutoDuration(*times.iter().min().unwrap()),
            max_duration: AutoDuration(*times.iter().max().unwrap()),
            avg_duration: AutoDuration(times.iter().sum::<Duration>() / (times.len() as u32)),
            mean_duration: AutoDuration(*times.get(times.len() / 2).unwrap()),
            part_a: result.0,
            part_b: result.1,
        }
    })
    .collect::<Vec<_>>();

    let mut table = Table::new(&result);
    table.with(Style::rounded());

    println!("{}", table);
}
