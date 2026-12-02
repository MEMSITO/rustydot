"""Pure configuration helpers for the Rust math SCons integration.

Keep this file independent of SCons so target/profile decisions can be tested
without a Godot checkout or a Rust toolchain.
"""

import hashlib
import json
import platform
import re
from pathlib import Path

_LINUX = {
    "x86_32": "i686-unknown-linux-gnu",
    "x86_64": "x86_64-unknown-linux-gnu",
    "arm32": "armv7-unknown-linux-gnueabihf",
    "arm64": "aarch64-unknown-linux-gnu",
    "rv64": "riscv64gc-unknown-linux-gnu",
    "loongarch64": "loongarch64-unknown-linux-gnu",
}
_BSD_ARCH = {"x86_32": "i686", "x86_64": "x86_64", "arm64": "aarch64"}
_ANDROID = {
    "x86_32": "i686-linux-android",
    "x86_64": "x86_64-linux-android",
    "arm32": "armv7-linux-androideabi",
    "arm64": "aarch64-linux-android",
}
_ARCH_PREFIXES = {
    "x86_32": ("i386", "i486", "i586", "i686"),
    "x86_64": ("x86_64",),
    "arm32": ("arm", "thumb"),
    "arm64": ("aarch64",),
    "rv64": ("riscv64",),
    "ppc64": ("powerpc64",),
    "loongarch64": ("loongarch64",),
    "wasm32": ("wasm32",),
}


def _valid_arch(triple, arch):
    cpu = triple.split("-", 1)[0]
    return any(cpu.startswith(prefix) for prefix in _ARCH_PREFIXES.get(arch, ()))


def select_target(platform_name, arch, *, msvc=False, simulator=False, host_system=None, override=None):
    """Return a Rust target triple; never silently build for the host CPU."""
    host_system = (host_system or platform.system()).lower()
    if override:
        if not re.fullmatch(r"[A-Za-z0-9_][A-Za-z0-9_.-]*", override):
            raise ValueError("RUSTYDOT_RUST_TARGET must be a Rust target triple, not a path or command")
        if not _valid_arch(override, arch):
            raise ValueError(f"Rust target {override!r} does not match Godot arch={arch!r}")
        expected = {
            "windows": "windows",
            "macos": "apple-darwin",
            "android": "android",
            "ios": "apple-ios",
            "web": "emscripten",
        }.get(platform_name)
        if expected and expected not in override:
            raise ValueError(f"Rust target {override!r} does not match platform={platform_name!r}")
        if platform_name == "linuxbsd" and (
            "android" in override
            or not any(os_name in override for os_name in ("linux", "freebsd", "netbsd", "openbsd", "dragonfly"))
        ):
            raise ValueError(f"Rust target {override!r} is not a Linux/BSD target")
        if platform_name == "windows" and msvc != override.endswith("-msvc"):
            raise ValueError("Rust Windows ABI must match the C++ toolchain (MSVC or MinGW)")
        if platform_name == "ios" and arch == "arm64" and simulator != override.endswith("-sim"):
            raise ValueError("Rust iOS target must match Godot simulator setting")
        return override

    triple = None
    if platform_name == "linuxbsd":
        if host_system in ("freebsd", "netbsd", "openbsd", "dragonfly"):
            rust_arch = _BSD_ARCH.get(arch)
            if rust_arch:
                triple = f"{rust_arch}-unknown-{host_system}"
        else:
            # ppc64 can mean either byte order; require an explicit override.
            triple = _LINUX.get(arch)
    elif platform_name == "windows":
        if msvc:
            triple = {
                "x86_32": "i686-pc-windows-msvc",
                "x86_64": "x86_64-pc-windows-msvc",
                "arm64": "aarch64-pc-windows-msvc",
                "arm32": "thumbv7a-pc-windows-msvc",
            }.get(arch)
        else:
            triple = {
                "x86_32": "i686-pc-windows-gnu",
                "x86_64": "x86_64-pc-windows-gnu",
                "arm64": "aarch64-pc-windows-gnullvm",
            }.get(arch)
    elif platform_name == "macos":
        triple = {"x86_64": "x86_64-apple-darwin", "arm64": "aarch64-apple-darwin"}.get(arch)
    elif platform_name == "android":
        triple = _ANDROID.get(arch)
    elif platform_name == "ios":
        if arch == "arm64":
            triple = "aarch64-apple-ios-sim" if simulator else "aarch64-apple-ios"
        elif arch == "x86_64" and simulator:
            triple = "x86_64-apple-ios"
    elif platform_name == "web" and arch == "wasm32":
        triple = "wasm32-unknown-emscripten"
    if not triple:
        raise ValueError(
            f"No automatic Rust target for platform={platform_name}, arch={arch}; set RUSTYDOT_RUST_TARGET explicitly"
        )
    return triple


def select_profile(optimize, override=None):
    """The engine's resolved optimization option determines the Cargo profile."""
    if override:
        if override not in ("dev", "release"):
            raise ValueError("RUSTYDOT_RUST_PROFILE must be dev or release")
        return override
    return "dev" if optimize in ("none", "debug") else "release"


def library_filename(triple):
    return "rustydot_math.lib" if triple.endswith("-windows-msvc") else "librustydot_math.a"


def native_libraries(triple):
    """Known extra system libraries; the platform toolchain supplies its CRT.

    This is not a substitute for checking rustc's native-static-libs output
    when bringing up a new Rust target/SDK.
    """
    if "-windows-" in triple:
        return ["ws2_32", "userenv", "ntdll", "bcrypt", "advapi32", "kernel32", "dbghelp"]
    if "-linux-" in triple and "android" not in triple:
        return ["pthread", "dl", "m", "rt", "util"]
    if "freebsd" in triple or "netbsd" in triple or "openbsd" in triple or "dragonfly" in triple:
        return ["pthread", "m", "util"]
    if "android" in triple:
        return ["dl", "m", "log"]
    if "-apple-" in triple:
        return ["m"]
    return []


def cargo_environment(process_env, *, triple, static_crt=False, threaded_web=False):
    result = dict(process_env)
    if "CARGO_ENCODED_RUSTFLAGS" in result:
        flags = [f for f in result["CARGO_ENCODED_RUSTFLAGS"].split("\x1f") if f]
    else:
        flags = result.get("RUSTFLAGS", "").split()
    if triple.endswith("-windows-msvc"):
        # Match /MT or /MD and put the CRT selection last.
        flags.append("-Ctarget-feature=" + ("+crt-static" if static_crt else "-crt-static"))
    if threaded_web:
        result.setdefault("RUSTUP_TOOLCHAIN", "nightly")
        flags.append("-Ctarget-feature=+atomics,+bulk-memory")
    if threaded_web or triple.endswith("-windows-msvc"):
        result["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    return result


def environment_fingerprint(process_env):
    # Hash only configuration knobs, never include registry tokens in logs or
    # SCons Value nodes. Cargo registry authentication is not a build setting.
    explicit = {
        "RUSTFLAGS",
        "RUSTUP_TOOLCHAIN",
        "RUSTC",
        "RUSTC_WRAPPER",
        "RUSTC_WORKSPACE_WRAPPER",
        "RUSTDOCFLAGS",
        "CARGO_ENCODED_RUSTFLAGS",
        "CARGO_HOME",
        "RUSTUP_HOME",
        "PATH",
        "SDKROOT",
        "MACOSX_DEPLOYMENT_TARGET",
        "IPHONEOS_DEPLOYMENT_TARGET",
        "ANDROID_NDK_HOME",
        "ANDROID_NDK_ROOT",
        "EMSDK",
        "CC",
        "CXX",
        "AR",
        "CFLAGS",
        "CXXFLAGS",
        "LDFLAGS",
    }
    selected = {
        k: v
        for k, v in process_env.items()
        if k in explicit or k.startswith(("CARGO_TARGET_", "CARGO_PROFILE_", "CARGO_BUILD_"))
    }
    return hashlib.sha256(json.dumps(selected, sort_keys=True).encode()).hexdigest()


def configuration_key(config):
    return hashlib.sha256(json.dumps(config, sort_keys=True).encode()).hexdigest()[:16]


def cargo_paths(rust_dir, config):
    """One directory per C++ configuration; Cargo adds triple/profile below."""
    key = configuration_key(config)
    target_dir = Path(rust_dir) / "target" / "scons" / key
    profile_dir = "debug" if config["profile"] == "dev" else "release"
    library = target_dir / config["triple"] / profile_dir / library_filename(config["triple"])
    return target_dir, library


def cargo_command(cargo, rust_dir, target_dir, config):
    cmd = [
        cargo,
        "build",
        "--locked",
        "--manifest-path",
        str(Path(rust_dir) / "Cargo.toml"),
        "--target",
        config["triple"],
        "--target-dir",
        str(target_dir),
        "--profile",
        config["profile"],
    ]
    if config.get("threaded_web"):
        # The distributed Emscripten Rust std does not support shared memory.
        cmd += ["-Z", "build-std=std,panic_abort"]
    if config["precision"] == "double":
        cmd += ["--features", "double_precision"]
    return cmd


def rust_dependencies(rust_dir):
    """Track nested source modules and Cargo configuration in the SCons DAG."""
    rust_dir = Path(rust_dir)
    paths = [rust_dir / "Cargo.toml", rust_dir / "Cargo.lock"]
    paths.extend(sorted((rust_dir / "src").rglob("*.rs")))
    if (rust_dir / "build.rs").is_file():
        paths.append(rust_dir / "build.rs")
    # Cargo searches .cargo configuration from cwd to its ancestors.
    for directory in (rust_dir, *rust_dir.parents):
        for name in ("config", "config.toml"):
            config = directory / ".cargo" / name
            if config.is_file():
                paths.append(config)
    return [str(path) for path in paths]
