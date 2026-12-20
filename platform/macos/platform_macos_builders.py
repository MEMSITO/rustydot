"""Functions used to generate source files during build time"""

import os
import shutil
import subprocess
import tempfile

from methods import get_version_info
from platform_methods import lipo


def _compile_editor_icon(env, app_dir):
    # Xcode 26+ can compile Icon Composer artwork. Other builds use the bundled ICNS.
    if not shutil.which("xcrun"):
        return
    with tempfile.TemporaryDirectory() as temp_dir:
        result = subprocess.run(
            [
                "xcrun",
                "actool",
                env.Dir("#misc/dist/macos/RustydotLG.icon").abspath,
                "--compile",
                temp_dir,
                "--platform",
                "macosx",
                "--target-device",
                "mac",
                "--minimum-deployment-target",
                "26",
                "--app-icon",
                "RustydotLG",
                "--output-partial-info-plist",
                os.path.join(temp_dir, "icon.plist"),
            ],
            capture_output=True,
            text=True,
        )
        catalog = os.path.join(temp_dir, "Assets.car")
        if result.returncode == 0 and os.path.isfile(catalog):
            shutil.copy2(catalog, os.path.join(app_dir, "Contents", "Resources"))
        else:
            print("Using RustydotLG.icns because actool could not compile the editor icon.", result.stderr or result.stdout)


def generate_bundle(target, source, env):
    bin_dir = env.Dir("#bin").abspath
    version = get_version_info("", True)
    binary_prefix = version["short_name"] + "." + env["platform"]

    if env.editor_build:
        # Editor bundle.
        prefix = binary_prefix + "." + env["target"]
        if env.dev_build:
            prefix += ".dev"
        if env["precision"] == "double":
            prefix += ".double"

        # Lipo editor executable.
        target_bin = lipo(bin_dir + "/" + prefix, env.extra_suffix + env.module_version_string)

        # Assemble .app bundle and update version info.
        app_dir = env.Dir(
            "#bin/" + (prefix + env.extra_suffix + env.module_version_string).replace(".", "_") + ".app"
        ).abspath
        templ = env.Dir("#misc/dist/macos_tools.app").abspath
        if os.path.exists(app_dir):
            shutil.rmtree(app_dir)

        # Create the .app bundle directory itself from scratch so that the creation
        # date is accurate, but copy the rest of the template over.
        os.mkdir(app_dir)
        shutil.copytree(
            os.path.join(templ, "Contents"),
            os.path.join(app_dir, "Contents"),
            ignore=shutil.ignore_patterns("Info.plist"),
        )

        if not os.path.isdir(app_dir + "/Contents/MacOS"):
            os.mkdir(app_dir + "/Contents/MacOS")
        if target_bin != "":
            shutil.copy(target_bin, app_dir + "/Contents/MacOS/Godot")
        if "mono" in env.module_version_string:
            shutil.copytree(env.Dir("#bin/RustydotSharp").abspath, app_dir + "/Contents/Resources/RustydotSharp")
        with open(env.Dir("#misc/dist/macos").abspath + "/editor_info_plist.template", "rt", encoding="utf-8") as fin:
            with open(app_dir + "/Contents/Info.plist", "wt", encoding="utf-8", newline="\n") as fout:
                for line in fin:
                    line = line.replace("$version", "{major}.{minor}.{patch}.{status}.{build}".format(**version))
                    line = line.replace("$short_version", "{major}.{minor}.{patch}".format(**version))
                    if version["build"] != "official" and version["build"] != "steam":
                        line = line.replace(
                            "org.rustydotengine.rustydot", "org.rustydotengine.rustydot." + version["build"]
                        )
                    fout.write(line)

        _compile_editor_icon(env, app_dir)

        # Sign .app bundle.
        if env["bundle_sign_identity"] != "":
            sign_command = [
                "codesign",
                "-s",
                env["bundle_sign_identity"],
                "--deep",
                "--force",
                "--options=runtime",
                "--entitlements",
            ]
            if env.dev_build:
                sign_command += [env.Dir("#misc/dist/macos").abspath + "/editor_debug.entitlements"]
            else:
                sign_command += [env.Dir("#misc/dist/macos").abspath + "/editor.entitlements"]
            sign_command += [app_dir]
            subprocess.run(sign_command)

    else:
        # Template bundle.
        app_prefix = binary_prefix
        rel_prefix = binary_prefix + ".template_release"
        dbg_prefix = binary_prefix + ".template_debug"
        if env.dev_build:
            app_prefix += ".dev"
            rel_prefix += ".dev"
            dbg_prefix += ".dev"
        if env["precision"] == "double":
            app_prefix += ".double"
            rel_prefix += ".double"
            dbg_prefix += ".double"

        # Lipo template executables.
        rel_target_bin = lipo(bin_dir + "/" + rel_prefix, env.extra_suffix + env.module_version_string)
        dbg_target_bin = lipo(bin_dir + "/" + dbg_prefix, env.extra_suffix + env.module_version_string)

        # Assemble .app bundle.
        app_dir = env.Dir("#bin/macos_template.app").abspath
        templ = env.Dir("#misc/dist/macos_template.app").abspath
        if os.path.exists(app_dir):
            shutil.rmtree(app_dir)
        shutil.copytree(templ, app_dir)
        if not os.path.isdir(app_dir + "/Contents/MacOS"):
            os.mkdir(app_dir + "/Contents/MacOS")
        if rel_target_bin != "":
            shutil.copy(rel_target_bin, app_dir + "/Contents/MacOS/godot_macos_release.universal")
        if dbg_target_bin != "":
            shutil.copy(dbg_target_bin, app_dir + "/Contents/MacOS/godot_macos_debug.universal")

        # ZIP .app bundle.
        zip_dir = env.Dir(
            "#bin/" + (app_prefix + env.extra_suffix + env.module_version_string).replace(".", "_")
        ).abspath
        shutil.make_archive(zip_dir, "zip", root_dir=bin_dir, base_dir="macos_template.app")
        shutil.rmtree(app_dir)


def make_debug_macos(target, source, env):
    dst = str(target[0])
    if env["macports_clang"] != "no":
        mpprefix = os.environ.get("MACPORTS_PREFIX", "/opt/local")
        mpclangver = env["macports_clang"]
        dsymutil = f"{mpprefix}/libexec/llvm-{mpclangver}/bin/llvm-dsymutil"
    else:
        dsymutil = "dsymutil"
    subprocess.run([dsymutil, dst, "-o", f"{dst}.dSYM"], check=True)
    if "APPLE_LLVM_CROSS" in os.environ or "osxcross" in env:
        subprocess.run(["llvm-strip", dst], check=True)
    else:
        subprocess.run(["strip", "-u", "-r", dst], check=True)
