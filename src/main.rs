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
    duration: AutoDuration,
    part_a: usize,
    part_b: usize,
}

fn main() {
    let result = [|| (1, "Ryan", days::day_01::exec(&read_input("01")))]
        .par_iter()
        .map(|f| {
            let mut times = Vec::with_capacity(30);
            for _ in 0..30 {
                let start = Instant::now();
                f();
                times.push(Instant::now().duration_since(start));
            }
            let (day, author, result) = f();
            Result {
                day,
                author,
                duration: AutoDuration(*times.iter().min().unwrap()),
                part_a: result.0,
                part_b: result.1,
            }
        })
        .collect::<Vec<_>>();

    let mut table = Table::new(&result);
    table.with(Style::modern());

    println!("{}", table);
}
