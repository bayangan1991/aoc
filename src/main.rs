use rayon::iter::*;
use std::fmt::Display;
use std::time::{Duration, Instant};
use tabled::settings::Style;
use tabled::settings::style::HorizontalLine;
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
    day: &'static str,
    author: &'static str,
    run_count: String,
    min_duration: AutoDuration,
    max_duration: AutoDuration,
    avg_duration: AutoDuration,
    mean_duration: AutoDuration,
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
            run_count: run_count.to_string(),
            min_duration: AutoDuration(*times.iter().min().unwrap()),
            max_duration: AutoDuration(*times.iter().max().unwrap()),
            avg_duration: AutoDuration(times.iter().sum::<Duration>() / (times.len() as u32)),
            mean_duration: AutoDuration(*times.get(times.len() / 2).unwrap()),
            part_a: result.0,
            part_b: result.1,
        }
    })
    .collect::<Vec<_>>();

    let sum: [u128; 4] = result
        .iter()
        .filter_map(|r| {
            if r.author == "Ryan" {
                Some([
                    r.min_duration.0.as_nanos(),
                    r.max_duration.0.as_nanos(),
                    r.avg_duration.0.as_nanos(),
                    r.mean_duration.0.as_nanos(),
                ])
            } else {
                None
            }
        })
        .fold([0, 0, 0, 0], |acc, r| {
            [acc[0] + r[0], acc[1] + r[1], acc[2] + r[2], acc[3] + r[3]]
        });

    let subtotal = Result {
        day: "All",
        author: "Ryan",
        run_count: "".to_string(),
        min_duration: AutoDuration(Duration::from_nanos(sum[0] as u64)),
        max_duration: AutoDuration(Duration::from_nanos(sum[1] as u64)),
        avg_duration: AutoDuration(Duration::from_nanos(sum[2] as u64)),
        mean_duration: AutoDuration(Duration::from_nanos(sum[3] as u64)),
        part_a: "".to_string(),
        part_b: "".to_string(),
    };
    result.push(subtotal);

    // Row 0 is the header, so the subtotal (last row) sits at index result.len().
    // A horizontal line at index N is drawn above row N.
    let separator = HorizontalLine::full('─', '┼', '├', '┤');
    let mut table = Table::new(&result);
    table.with(Style::rounded().horizontals([(1, separator), (result.len(), separator)]));

    println!("{}", table);
}
