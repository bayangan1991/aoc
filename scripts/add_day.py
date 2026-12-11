# /// script
# requires-python = ">=3.14"
# dependencies = [
#     "requests>=2.34.2",
#     "typer>=0.29.3",
# ]
# ///
import typer
import requests
from pathlib import Path

HERE = Path(__file__).parent
day_template = HERE / "day.rs.template"

CWD = Path(".")


def fetch_input(year: int, day: int) -> str | None:
    session = (CWD / "session").read_text()
    url = f"https://adventofcode.com/{year}/day/{day}/input"
    resp = requests.get(url, cookies={"session": session})
    if resp.ok:
        return resp.text.rstrip("\n")
    return None


def add_main_call(year: int, day: int) -> None:
    run_path = CWD / "src" / f"aoc_{year}" / "run.rs"
    lines = run_path.read_text().split("\n")
    region_start = 0
    region_end = 0
    for i, line in enumerate(lines):
        if "region: Exec" in line:
            region_start = i
        if region_start > 0 and "endregion" in line:
            region_end = i
            break
    start = lines[: region_start + 1]
    end = lines[region_end:]
    execs = lines[region_start + 1: region_end]

    execs.append(
        f'("{day}", "Ryan", || aoc_{year}::days::day_{day:02d}::exec(&read_{year}("{day:02d}"))),'
    )

    result = [*start, *execs, *end]

    run_path.write_text("\n".join(result))


def init_files(year: int, day: int) -> None:
    year = str(year)
    year_dir = CWD / "src" / f"aoc_{year}"
    days_mod = year_dir / "days" / "mod.rs"
    day_rs_path = year_dir / "days" / f"day_{day:02d}.rs"
    if not day_rs_path.exists():
        day_rs = day_template.read_text().replace("{day}", f"{day:02d}")
        day_rs = day_rs.replace("{year}", f"{year}")
        day_rs_path.write_text(day_rs)

    mods = set(days_mod.read_text().split("\n"))
    mods.add(f"pub mod day_{day:02d};")
    days_mod.write_text("\n".join(sorted(filter(bool, mods))) + "\n")

    day_input_path = CWD / "inputs" / year / f"{day:02d}"
    if not day_input_path.exists() and (day_input := fetch_input(year, day)):
        day_input_path.write_text(day_input)

    day_sammple_path = CWD / "inputs" / year / f"{day:02d}_sample"
    day_sammple_path.touch()


def main(year: int, day: int) -> None:
    init_files(year, day)
    add_main_call(year, day)


if __name__ == "__main__":
    typer.run(main)
