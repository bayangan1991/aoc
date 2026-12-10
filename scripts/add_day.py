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
MAIN_RS_PATH = CWD / 'src' / 'main.rs'
DAYS_DIR = CWD / "src" / "days"
DAYS_MOD = DAYS_DIR / "mod.rs"


def fetch_input(year: int, day: int) -> str | None:
    session = (CWD / 'session').read_text()
    url = f'https://adventofcode.com/{year}/day/{day}/input'
    resp = requests.get(url, cookies={'session': session})
    if resp.ok:
        return resp.text.rstrip('\n')
    return None


def add_main_call(day: int) -> None:
    lines = MAIN_RS_PATH.read_text().split('\n')
    region_start = 0
    region_end = 0
    for i, line in enumerate(lines):
        if 'region: Exec' in line:
            region_start = i
        if region_start > 0 and 'endregion' in line:
            region_end = i
            break
    start = lines[:region_start + 1]
    end = lines[region_end:]
    execs = set(lines[region_start + 1:region_end])

    execs.add(
        f'        || ("{day}", "Ryan", days::day_{day:02d}::exec(&read_input("{day:02d}"))),'
    )

    result = [*start, *sorted(filter(bool, execs)), *end]

    MAIN_RS_PATH.write_text('\n'.join(result))


def init_files(year: int, day: int) -> None:
    day_rs_path = DAYS_DIR / f"day_{day:02d}.rs"
    if not day_rs_path.exists():
        day_rs = day_template.read_text().replace("{day}", f"{day:02d}")
        day_rs_path.write_text(day_rs)

    days_mods = set(DAYS_MOD.read_text().split("\n"))
    days_mods.add(f"pub mod day_{day:02d};")
    DAYS_MOD.write_text("\n".join(sorted(filter(bool, days_mods))) + "\n")

    day_input_path = CWD / 'inputs' / f"{day:02d}"
    if not day_input_path.exists() and (day_input := fetch_input(year, day)):
        day_input_path.write_text(day_input)

    day_sammple_path = CWD / 'inputs' / f"{day:02d}_sample"
    day_sammple_path.touch()


def main(year: int, day: int) -> None:
    init_files(year, day)
    add_main_call(day)


if __name__ == "__main__":
    typer.run(main)
