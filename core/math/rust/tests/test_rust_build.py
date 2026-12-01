import importlib.util
import tempfile
import unittest
from pathlib import Path

spec = importlib.util.spec_from_file_location("rust_build", Path(__file__).resolve().parents[2] / "rust_build.py")

assert spec is not None
assert spec.loader is not None
build = importlib.util.module_from_spec(spec)
spec.loader.exec_module(build)


class RustBuildTests(unittest.TestCase):
    def test_native_and_cross_targets(self):
        self.assertEqual(build.select_target("linuxbsd", "arm64", host_system="Linux"), "aarch64-unknown-linux-gnu")
        self.assertEqual(build.select_target("linuxbsd", "x86_64", host_system="FreeBSD"), "x86_64-unknown-freebsd")
        self.assertEqual(build.select_target("windows", "x86_64", msvc=True), "x86_64-pc-windows-msvc")
        self.assertEqual(build.select_target("windows", "x86_64", msvc=False), "x86_64-pc-windows-gnu")
        self.assertEqual(build.select_target("macos", "arm64"), "aarch64-apple-darwin")
        self.assertEqual(build.select_target("ios", "arm64", simulator=True), "aarch64-apple-ios-sim")
        self.assertEqual(build.select_target("ios", "arm64"), "aarch64-apple-ios")
        self.assertEqual(build.select_target("android", "arm32"), "armv7-linux-androideabi")
        self.assertEqual(build.select_target("web", "wasm32"), "wasm32-unknown-emscripten")

    def test_override_mismatch(self):
        for kwargs in [
            dict(platform_name="linuxbsd", arch="arm64", override="x86_64-unknown-linux-gnu"),
            dict(platform_name="windows", arch="x86_64", msvc=True, override="x86_64-pc-windows-gnu"),
            dict(platform_name="web", arch="wasm32", override="wasm32-unknown-unknown"),
            dict(platform_name="ios", arch="arm64", simulator=False, override="aarch64-apple-ios-sim"),
        ]:
            with self.assertRaises(ValueError):
                build.select_target(**kwargs)

    def test_profile(self):
        self.assertEqual(build.select_profile("none"), "dev")
        self.assertEqual(build.select_profile("debug"), "dev")
        self.assertEqual(build.select_profile("speed_trace"), "release")
        self.assertEqual(build.select_profile("speed", "dev"), "dev")
        with self.assertRaises(ValueError):
            build.select_profile("speed", "invalid")

    def test_isolation_and_command(self):
        with tempfile.TemporaryDirectory() as tmp:
            config = {
                "triple": "x86_64-unknown-linux-gnu",
                "profile": "release",
                "precision": "single",
                "target": "editor",
            }
            target, library = build.cargo_paths(tmp, config)
            self.assertEqual(library.name, "libgodot_math.a")
            self.assertIn("--target", build.cargo_command("cargo", tmp, target, config))
            double = dict(config, precision="double")
            self.assertNotEqual(target, build.cargo_paths(tmp, double)[0])
            self.assertIn("double_precision", build.cargo_command("cargo", tmp, target, double))
            self.assertNotEqual(target, build.cargo_paths(tmp, dict(config, profile="dev"))[0])
            self.assertEqual(build.library_filename("x86_64-pc-windows-msvc"), "godot_math.lib")
            self.assertEqual(build.library_filename("x86_64-pc-windows-gnu"), "libgodot_math.a")

    def test_recursive_sources(self):
        with tempfile.TemporaryDirectory() as tmp:
            root = Path(tmp)
            (root / "src/ffi").mkdir(parents=True)
            (root / "src/ffi/vector.rs").write_text("")
            (root / "Cargo.toml").write_text("")
            (root / "Cargo.lock").write_text("")
            self.assertIn(str(root / "src/ffi/vector.rs"), build.rust_dependencies(root))
            self.assertIn(str(root / "Cargo.lock"), build.rust_dependencies(root))

    def test_crt_and_environment(self):
        env = build.cargo_environment({"RUSTFLAGS": "-Copt-level=2"}, triple="x86_64-pc-windows-msvc", static_crt=True)
        self.assertEqual(
            env["CARGO_ENCODED_RUSTFLAGS"].split("\x1f"), ["-Copt-level=2", "-Ctarget-feature=+crt-static"]
        )
        self.assertEqual(
            build.environment_fingerprint({"CARGO_REGISTRY_TOKEN": "secret"}), build.environment_fingerprint({})
        )
        self.assertNotEqual(
            build.environment_fingerprint({"RUSTFLAGS": "-Copt-level=2"}), build.environment_fingerprint({})
        )


if __name__ == "__main__":
    unittest.main()
