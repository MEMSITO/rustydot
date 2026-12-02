"""Build one Rust staticlib containing AccessKit C bindings and rustydot_math.

The AccessKit SDK supplies matching headers. The SDK's separately compiled
static archive must never be linked together with this archive. Its source
revision is pinned by misc/scripts/install_accesskit.py.
"""

import argparse
import json
import re
import shutil
from pathlib import Path

ACCESSKIT_REV = "8b6ed37c20ed4c59390e253407983333053662ba"
ACCESSKIT_VERSION = "0.23.1"
COMBINED_LIBRARY = "rustydot_math_accesskit"


def replace_once(text, old, new):
    if text.count(old) != 1:
        raise ValueError(f"Unexpected AccessKit source/manifest: {old!r}")
    return text.replace(old, new, 1)


def write_if_changed(path, content):
    if not path.is_file() or path.read_text(encoding="utf-8") != content:
        path.write_text(content, encoding="utf-8")


def combined_manifest(source_manifest, math_dir):
    if f'version = "{ACCESSKIT_VERSION}"' not in source_manifest:
        raise ValueError("AccessKit source does not match SDK version 0.23.1")
    text = replace_once(source_manifest, 'name = "accesskit"', f'name = "{COMBINED_LIBRARY}"')
    text = replace_once(text, 'crate-type = ["cdylib", "staticlib"]', 'crate-type = ["staticlib"]')
    path = json.dumps(Path(math_dir).resolve().as_posix(), ensure_ascii=False)
    text = replace_once(text, "[dependencies]\n", f"[dependencies]\nrustydot_math = {{ path = {path} }}\n")
    text = replace_once(text, "[features]\n", '[features]\ndouble_precision = ["rustydot_math/double_precision"]\n')
    # The final crate controls profiles for both Rust subsystems. Preserve
    # panic=abort, and avoid AccessKit's size-only release profile for math.
    text = replace_once(text, "[profile.release]\n", '[profile.dev]\npanic = "abort"\n\n[profile.release]\n')
    text = replace_once(text, "lto = true", "lto = false")
    text = replace_once(text, 'opt-level = "z"', "opt-level = 3")
    text = replace_once(text, "codegen-units = 1", "codegen-units = 16")
    text = replace_once(text, "debug = true", "debug = false")
    return text


def combined_lock(upstream_lock, math_lock):
    # The math crate currently has no dependencies. Preserve every pinned
    # AccessKit registry version/checksum; add exactly the local math package.
    # Cargo --locked validates this merged lockfile during the actual build.
    math_packages = re.split(r"(?=^\[\[package\]\]\n)", math_lock, flags=re.M)
    if len(math_packages) != 2 or not re.fullmatch(
        r'\[\[package\]\]\nname = "rustydot_math"\nversion = "[^"\n]+"', math_packages[1].strip()
    ):
        raise ValueError("rustydot_math dependencies changed; update the combined Cargo lock strategy")
    if 'name = "rustydot_math"' in upstream_lock:
        raise ValueError("Unexpected pre-existing rustydot_math in AccessKit Cargo.lock")
    parts = re.split(r"(?=^\[\[package\]\]\n)", upstream_lock, flags=re.M)
    if len(parts) < 2:
        raise ValueError("Invalid upstream AccessKit Cargo.lock")
    result = [parts[0]]
    found_root = False
    inserted = False
    for package in parts[1:]:
        match = re.search(r'^name = "([^"]+)"$', package, flags=re.M)
        if not match:
            raise ValueError("Invalid package in AccessKit Cargo.lock")
        name = match.group(1)
        if name == "accesskit-c":
            if found_root or f'version = "{ACCESSKIT_VERSION}"' not in package:
                raise ValueError("Unexpected AccessKit root package/version")
            package = replace_once(package, ' "accesskit_windows",\n]', ' "accesskit_windows",\n "rustydot_math",\n]')
            found_root = True
        if not inserted and name > "rustydot_math":
            result.append(math_packages[1].strip() + "\n\n")
            inserted = True
        result.append(package)
    if not inserted:
        result.append("\n" + math_packages[1].strip() + "\n")
    if not found_root:
        raise ValueError("AccessKit root package missing from Cargo.lock")
    return "".join(result)


def prepare_combined_source(accesskit_source, math_dir, destination):
    source = Path(accesskit_source).resolve()
    math_dir = Path(math_dir).resolve()
    destination = Path(destination).resolve()
    if source == destination or source in destination.parents or destination in source.parents:
        raise ValueError("Combined source must be separate from the installed AccessKit source")
    manifest = combined_manifest((source / "Cargo.toml").read_text(encoding="utf-8"), math_dir)
    lock = combined_lock(
        (source / "Cargo.lock").read_text(encoding="utf-8"),
        (math_dir / "Cargo.lock").read_text(encoding="utf-8"),
    )
    # Keep upstream module paths unchanged. A public extern crate makes the
    # math rlib a dependency of the final staticlib, not a separate C archive.
    lib = (source / "src/lib.rs").read_text(encoding="utf-8")
    lib = replace_once(lib, "mod common;", "pub extern crate rustydot_math;\n\nmod common;")
    destination.mkdir(parents=True, exist_ok=True)
    # The source revision is immutable, but remove stale Rust sources if the
    # SDK was upgraded or a previously generated directory was reused.
    dst_src = destination / "src"
    if dst_src.is_dir():
        for old in dst_src.rglob("*.rs"):
            if not (source / "src" / old.relative_to(dst_src)).is_file():
                old.unlink()
    dst_src.mkdir(exist_ok=True)
    for file in (source / "src").rglob("*"):
        if file.is_file():
            target = dst_src / file.relative_to(source / "src")
            target.parent.mkdir(parents=True, exist_ok=True)
            if file.suffix == ".rs":
                if target == dst_src / "lib.rs":
                    continue
                write_if_changed(target, file.read_text(encoding="utf-8"))
            elif not target.is_file() or target.read_bytes() != file.read_bytes():
                shutil.copy2(file, target)
    write_if_changed(dst_src / "lib.rs", lib)
    write_if_changed(destination / "Cargo.toml", manifest)
    write_if_changed(destination / "Cargo.lock", lock)
    for license_file in source.glob("LICENSE*"):
        if license_file.is_file():
            shutil.copy2(license_file, destination / license_file.name)
    return destination / "Cargo.toml"


def library_filename(triple):
    return COMBINED_LIBRARY + ".lib" if triple.endswith("-windows-msvc") else "lib" + COMBINED_LIBRARY + ".a"


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("accesskit_source", type=Path)
    parser.add_argument("math_dir", type=Path)
    parser.add_argument("destination", type=Path)
    args = parser.parse_args()
    print(prepare_combined_source(args.accesskit_source, args.math_dir, args.destination))


if __name__ == "__main__":
    main()
