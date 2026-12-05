#!/usr/bin/env python3

# Script used to dump case mappings from
# the Unicode Character Database to the `case_mapping.rs` file.
# NOTE: This script is deliberately not integrated into the build system;
# you should run it manually whenever you want to update the data.
import subprocess
import sys
from pathlib import Path
from typing import Final
from urllib.request import urlopen

URL: Final[str] = "https://www.unicode.org/Public/18.0.0/ucd/UnicodeData.txt"


lower_to_upper: list[tuple[str, str]] = []
upper_to_lower: list[tuple[str, str]] = []


def parse_unicode_data() -> None:
    lines: list[str] = [line.decode("utf-8") for line in urlopen(URL)]

    for line in lines:
        split_line: list[str] = line.split(";")

        code_value: str = split_line[0].strip()
        uppercase_mapping: str = split_line[12].strip()
        lowercase_mapping: str = split_line[13].strip()

        if uppercase_mapping:
            lower_to_upper.append((f"0x{code_value}", f"0x{uppercase_mapping}"))
        if lowercase_mapping:
            upper_to_lower.append((f"0x{code_value}", f"0x{lowercase_mapping}"))


def make_cap_table(name: str, table: list[tuple[str, str]]) -> str:
    entries = "".join(f"    ({src}, {dst}),\n" for src, dst in table)
    return f"pub(super) static {name}: &[(u32, u32)] = &[\n{entries}];\n"


def generate_ucaps_fetch() -> None:
    parse_unicode_data()
    path = Path(__file__).resolve().parents[2] / "core/string/rust/case_mapping.rs"
    source = f"// Generated from {URL} by misc/scripts/ucaps_fetch.py.\n\n"
    source += make_cap_table("UPPER", lower_to_upper) + "\n" + make_cap_table("LOWER", upper_to_lower)
    path.write_text(source, encoding="utf-8", newline="\n")
    subprocess.run([sys.executable, Path(__file__).with_name("copyright_headers.py"), path], check=True)


if __name__ == "__main__":
    generate_ucaps_fetch()
