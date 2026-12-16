use clap::Parser;
use jiff::ZonedDateTime;
use shared::exec;
mod aoc_2015;
mod aoc_2025;
mod aoc_2026;

#[derive(Parser)]
struct Cli {
    #[arg(short, long)]
    year: Option<u16>,

    #[arg(short, long)]
    day: Option<u16>,
}

fn main() {
    let args = Cli::parse();

    let now = ZonedDateTime::now();

    let year = match args.year {
        Some(year) => year,
        None => now.year() as u16,
    };

    match year {
        2015 => exec::exec(aoc_2015::run::run(), args.day),
        2025 => exec::exec(aoc_2025::run::run(), args.day),
        2026 => exec::exec(aoc_2026::run::run(), args.day),
        _ => {}
    };
}
