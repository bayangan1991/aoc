use std::time::{Duration, Instant};
use tabled::settings::Style;
use tabled::settings::style::HorizontalLine;
use tabled::{Table, Tabled};
use utils::file::read_input;

mod days;
mod utils;

fn fmt_duration(d: &Duration) -> String {
    format!("{d:.2?}")
}

#[derive(Tabled)]
#[tabled(display(Duration, "fmt_duration"))]
struct Result {
    day: &'static str,
    author: &'static str,
    run_count: String,
    min_duration: Duration,
    max_duration: Duration,
    avg_duration: Duration,
    median_duration: Duration,
    part_a: String,
    part_b: String,
}

fn main() {
    let mut result = [
        // region: Exec
        || ("1", "Ryan", days::day_01::exec(&read_input("01"))),
        || ("2", "Ryan", days::day_02::exec(&read_input("02"))),
        || ("3", "Ryan", days::day_03::exec(&read_input("03"))),
        || ("4", "Ryan", days::day_04::exec(&read_input("04"))),
        || ("5", "Ryan", days::day_05::exec(&read_input("05"))),
        || ("6", "Ryan", days::day_06::exec(&read_input("06"))),
        || ("7", "Ryan", days::day_07::exec(&read_input("07"))),
        || ("8", "Ryan", days::day_08::exec(&read_input("08"))),
        || ("9", "Ryan", days::day_09::exec(&read_input("09"))),
        || ("10", "Ryan", days::day_10::exec(&read_input("10"))),
        // endregion
    ]
    .iter()
    .map(|f| {
        let mut times = Vec::with_capacity(30);
        let start = Instant::now();
        let (day, author, result) = f();
        let duration = start.elapsed().as_micros();

        let run_count = 1.max(300.min(1000000 / duration.max(1))) as usize;

        for _ in 0..run_count {
            let start = Instant::now();
            f();
            times.push(Instant::now().duration_since(start));
        }
        times.sort_unstable();

        Result {
            day,
            author,
            run_count: run_count.to_string(),
            min_duration: times[0],
            max_duration: times[times.len() - 1],
            avg_duration: times.iter().sum::<Duration>() / (times.len() as u32),
            median_duration: times[times.len() / 2],
            part_a: result.0,
            part_b: result.1,
        }
    })
    .collect::<Vec<_>>();

    let total = |field: fn(&Result) -> Duration| {
        result
            .iter()
            .filter(|r| r.author == "Ryan")
            .map(field)
            .sum::<Duration>()
    };

    let subtotal = Result {
        day: "All",
        author: "Ryan",
        run_count: String::new(),
        min_duration: total(|r| r.min_duration),
        max_duration: total(|r| r.max_duration),
        avg_duration: total(|r| r.avg_duration),
        median_duration: total(|r| r.median_duration),
        part_a: String::new(),
        part_b: String::new(),
    };
    result.push(subtotal);

    // Row 0 is the header, so the subtotal (last row) sits at index result.len().
    // A horizontal line at index N is drawn above row N.
    let separator = HorizontalLine::full('─', '┼', '├', '┤');
    let mut table = Table::new(&result);
    table.with(Style::rounded().horizontals([(1, separator), (result.len(), separator)]));

    println!("{}", table);
}
