use clap::Parser;
use jiff::ZonedDateTime;
use shared::exec;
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
    let run_2026 = aoc_2026::run::run();

    let now = ZonedDateTime::now();

    let year = match args.year {
        Some(year) => year,
        None => now.year() as u16,
    };

    match year {
        2026 => exec::exec(run_2026, args.day),
        _ => {}
    };
}
