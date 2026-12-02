import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location(
    "rust_accesskit", Path(__file__).resolve().parents[2] / "rust_accesskit.py"
)
assert spec is not None and spec.loader is not None
combined = importlib.util.module_from_spec(spec)
spec.loader.exec_module(combined)

MANIFEST = """[package]
name = "accesskit-c"
version = "0.23.1"
[lib]
name = "accesskit"
crate-type = ["cdylib", "staticlib"]
[features]
cbindgen = []
[dependencies]
accesskit = "0.25.1"
[profile.release]
lto = true
opt-level = "z"
codegen-units = 1
panic = "abort"
debug = true
"""
LOCK = """version = 4

[[package]]
name = "accesskit-c"
version = "0.23.1"
dependencies = [
 "accesskit_windows",
]

[[package]]
name = "hashbrown"
version = "0.16.0"
source = "registry+https://github.com/rust-lang/crates.io-index"
checksum = "example"
"""
MATH_LOCK = """version = 4

[[package]]
name = "rustydot_math"
version = "0.1.0"
"""


class CombinedAccessKitTests(unittest.TestCase):
    def test_combined_manifest_and_lock(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            source, math, generated = (root / name for name in ("accesskit", "math", "combined"))
            (source / "src").mkdir(parents=True)
            math.mkdir()
            (source / "Cargo.toml").write_text(MANIFEST)
            (source / "Cargo.lock").write_text(LOCK)
            (source / "src/lib.rs").write_text("#![allow(non_camel_case_types)]\nmod common;\n")
            (source / "src/common.rs").write_text("// C bindings\n")
            (math / "Cargo.lock").write_text(MATH_LOCK)
            manifest = combined.prepare_combined_source(source, math, generated)
            text = manifest.read_text()
            self.assertIn('crate-type = ["staticlib"]', text)
            self.assertIn('name = "rustydot_math_accesskit"', text)
            self.assertIn('double_precision = ["rustydot_math/double_precision"]', text)
            self.assertIn("rustydot_math = { path = ", text)
            self.assertIn("pub extern crate rustydot_math;", (generated / "src/lib.rs").read_text())
            self.assertIn('"rustydot_math",', (generated / "Cargo.lock").read_text())
            self.assertIn('name = "rustydot_math"\nversion = "0.1.0"', (generated / "Cargo.lock").read_text())
            self.assertIn('checksum = "example"', (generated / "Cargo.lock").read_text())
            self.assertEqual((source / "Cargo.toml").read_text(), MANIFEST)
            self.assertEqual((source / "Cargo.lock").read_text(), LOCK)
            self.assertEqual(combined.prepare_combined_source(source, math, generated), manifest)

    def test_changed_math_dependencies_fail_closed(self):
        with self.assertRaises(ValueError):
            combined.combined_lock(LOCK, MATH_LOCK + '\n[[package]]\nname = "other"\nversion = "1.0.0"\n')

    def test_library_filename(self):
        self.assertEqual(combined.library_filename("x86_64-pc-windows-msvc"), "rustydot_math_accesskit.lib")
        self.assertEqual(combined.library_filename("x86_64-pc-windows-gnu"), "librustydot_math_accesskit.a")


if __name__ == "__main__":
    unittest.main()
