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
from string import Template
from typing import Any

HERE = Path(__file__).parent
TEMPLATES_DIR = HERE / "templates"
TEMPLATES = dict(
    map(lambda t: (t.name, Template(t.read_text())), TEMPLATES_DIR.glob("*"))
)

CWD = Path(".")
SRC = CWD / "src"


def fetch_input(year: int, day: int) -> str | None:
    session = (CWD / "session").read_text()
    url = f"https://adventofcode.com/{year}/day/{day}/input"
    resp = requests.get(url, cookies={"session": session})
    if resp.ok:
        return resp.text.rstrip("\n")
    return None


def add_run(year: int, day: int) -> None:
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
    execs = lines[region_start + 1 : region_end]

    execs.append(
        f'("{day}", "Ryan", || aoc_{year}::days::day_{day:02d}::exec(&read_{year}("{day:02d}"))),'
    )

    result = [*start, *execs, *end]

    run_path.write_text("\n".join(result))


def render(name: str, **args: Any) -> str:
    if template := TEMPLATES.get(name):
        return template.safe_substitute(**args)
    return ""


def init_module(year: int) -> None:
    module = SRC / f"aoc_{year}"
    days = module / "days"

    days.mkdir(exist_ok=True, parents=True)

    module_mod = module / "mod.rs"
    module_run = module / "run.rs"
    module_util = module / "util.rs"
    days_mod = days / "mod.rs"
    days_mod.touch()

    if not module_mod.exists():
        module_mod.write_text(render("mod.rs.template"))

    if not module_run.exists():
        module_run.write_text(render("run.rs.template", year=year))

    if not module_util.exists():
        module_util.write_text(render("util.rs.template", year=year))


def init_day(year: int, day: int) -> None:
    year = str(year)
    module = SRC / f"aoc_{year}"
    days_mod = module / "days" / "mod.rs"
    day_rs_path = module / "days" / f"day_{day:02d}.rs"
    if not day_rs_path.exists():
        day_rs_path.write_text(render("day.rs.template", year=year, day=f"{day:02d}"))

    mods = set(days_mod.read_text().split("\n"))
    mods.add(f"pub mod day_{day:02d};")
    days_mod.write_text("\n".join(sorted(filter(bool, mods))) + "\n")

    day_input_path = CWD / "inputs" / year / f"{day:02d}"
    day_input_path.parent.mkdir(exist_ok=True, parents=True)
    if not day_input_path.exists() and (day_input := fetch_input(year, day)):
        day_input_path.write_text(day_input)

    day_sammple_path = CWD / "inputs" / year / f"{day:02d}_sample"
    day_sammple_path.touch()


def main(year: int, day: int) -> None:
    init_module(year)
    init_day(year, day)
    add_run(year, day)


if __name__ == "__main__":
    typer.run(main)
