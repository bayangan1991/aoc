use crate::types::Day;
use std::time::{Duration, Instant};
use tabled::settings::Style;
use tabled::settings::style::HorizontalLine;
use tabled::{Table, Tabled};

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

pub fn exec(days: impl Iterator<Item = Day>, only_day: Option<u16>) {
    let mut results = days
        .filter(|&day| {
            if let Some(only) = only_day {
                format!("{:02}", only) == day.0
            } else {
                true
            }
        })
        .map(|(day, author, f)| {
            let mut times = Vec::with_capacity(300);
            let start = Instant::now();
            let result = f();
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
                run_count: format!("{}", run_count),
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
        results
            .iter()
            .filter(|r| r.author == "Ryan")
            .map(field)
            .sum::<Duration>()
    };

    let subtotal = Result {
        day: "All",
        author: "Ryan",
        run_count: "".to_string(),
        min_duration: total(|r| r.min_duration),
        max_duration: total(|r| r.max_duration),
        avg_duration: total(|r| r.avg_duration),
        median_duration: total(|r| r.median_duration),
        part_a: "".to_string(),
        part_b: "".to_string(),
    };
    results.push(subtotal);

    // Row 0 is the header, so the subtotal (last row) sits at index result.len().
    // A horizontal line at index N is drawn above row N.
    let separator = HorizontalLine::full('─', '┼', '├', '┤');
    let mut table = Table::new(&results);
    table.with(Style::rounded().horizontals([(1, separator), (results.len(), separator)]));

    println!("{}", table);
}
