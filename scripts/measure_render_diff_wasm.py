#!/usr/bin/env python3
"""Run the deployment wasm-pack path and preserve log-boundary wall timings."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shlex
import subprocess
import time

ROOT = Path(__file__).resolve().parents[1]
ANSI = re.compile(r"\x1b\[[0-9;]*m")


def capture(*args: str, cwd: Path = ROOT) -> str:
    return subprocess.check_output(args, cwd=cwd, text=True).strip()


def digest(path: Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()


def observe(line: str, elapsed: float, events: dict, commands: dict) -> None:
    line = ANSI.sub("", line)
    markers = {
        "cargo_start": "Compiling to Wasm",
        "bindgen_start": "Installing wasm-bindgen",
        "opt_start": "Optimizing wasm binaries",
        "package_done": "Done in",
    }
    for key, marker in markers.items():
        if marker in line:
            events.setdefault(key, elapsed)
    # wasm-pack child::run logs the actual executable and arguments.
    if "wasm_pack::child" in line and "Running " in line:
        command_text = line.split("Running ", 1)[1].strip()
        argv = shlex.split(command_text, posix=os.name != "nt")
        if os.name == "nt":
            argv = [arg.strip('"') for arg in argv]
        if argv:
            tool = Path(argv[0]).stem
            # An already installed wasm-bindgen skips the installation message.
            # Its first invocation still marks the end of the Cargo phase.
            if tool == "wasm-bindgen":
                events.setdefault("bindgen_start", elapsed)
            if tool in {"wasm-opt", "wasm-bindgen"} and argv[1:] != ["--version"]:
                commands[tool] = argv


def intervals(events: dict, total: float) -> dict:
    result = {}
    boundaries = [
        ("preparation", 0, events.get("cargo_start")),
        ("cargo", events.get("cargo_start"), events.get("bindgen_start")),
        ("bindgen_setup_and_run", events.get("bindgen_start"),
         events.get("opt_start", events.get("package_done"))),
        ("wasm_opt_and_finalize", events.get("opt_start"), events.get("package_done")),
        ("after_package", events.get("package_done"), total),
    ]
    for name, start, end in boundaries:
        result[name] = round(end - start, 3) if start is not None and end is not None else None
    return result


def validate(profile: str, returncode: int, commands: dict) -> None:
    if returncode:
        raise RuntimeError(f"wasm-pack failed with exit code {returncode}")
    if profile == "release" and "wasm-opt" not in commands:
        raise RuntimeError("Release validation requires an observed wasm-opt invocation")


def build_configuration(profile: str, mode: str) -> dict:
    if mode == "auto":
        mode = "standard"
    if mode == "cdylib" and profile != "release":
        raise ValueError("cdylib-only requires the release profile")
    return {
        "profile": profile,
        "build_mode": mode,
        "cdylib_only": "1" if mode == "cdylib" else "0",
        "crate_types": "cdylib" if mode == "cdylib" else "rlib+cdylib",
        "lto_policy": "override-false" if mode == "cdylib" else "manifest",
        "cache_variant": f"{profile}-" + (
            "cdylib-lto-false" if mode == "cdylib" else "rlib-cdylib-lto-manifest"
        ),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--profile", choices=("dev", "release"), default="release")
    parser.add_argument("--build-mode", choices=("auto", "standard", "cdylib"), default="auto")
    parser.add_argument("--describe-build", action="store_true",
                        help="Emit resolved configuration for GitHub step outputs; do not build")
    parser.add_argument("--output", type=Path, default=ROOT / "output/render-diff-build")
    parser.add_argument("--source-dir", type=Path, default=ROOT)
    parser.add_argument("--package-dir", type=Path, help="Build directly into a private package directory")
    parser.add_argument("--cargo-no-default-features", action="store_true",
                        help="Pass --no-default-features to the cargo build (#11307 split build)")
    parser.add_argument("--cargo-features",
                        help="Comma-separated cargo features for the build (#11307 split build)")
    args = parser.parse_args()
    source = args.source_dir.resolve()
    package = args.package_dir.resolve() if args.package_dir else source / "pkg"
    try:
        configuration = build_configuration(args.profile, args.build_mode)
    except ValueError as error:
        parser.error(str(error))
    if args.describe_build:
        for key, value in configuration.items():
            print(f"{key}={value}")
        return 0
    args.output.mkdir(parents=True, exist_ok=True)
    manifest_path = args.output / "build.json"
    # A failed rerun must never expose the previous successful manifest.
    manifest_path.unlink(missing_ok=True)
    wrapper = "scripts/wasm-pack-locked.ps1" if os.name == "nt" else "scripts/wasm-pack-locked.sh"
    command = (["powershell.exe", "-NoProfile", "-ExecutionPolicy", "Bypass", "-File", wrapper]
               if os.name == "nt" else ["sh", wrapper])
    command += ["--target", "web", f"--{args.profile}"]
    if args.package_dir:
        command += ["--out-dir", str(package)]
    if args.cargo_no_default_features:
        command += ["--no-default-features"]
    if args.cargo_features:
        command += ["--features", args.cargo_features]
    result = {
        "source_sha": capture("git", "rev-parse", "HEAD", cwd=source),
        "source_dirty": bool(capture("git", "status", "--porcelain", "--untracked-files=no", cwd=source)),
        "profile": args.profile,
        "cargo_no_default_features": args.cargo_no_default_features,
        "cargo_features": args.cargo_features,
        "build_configuration": configuration,
        "command": command,
        "rustc": capture("rustc", "--version", cwd=source),
        "wasm_pack": capture("wasm-pack", "--version", cwd=source),
        "cargo_cache_hit": os.environ.get("RHWP_CARGO_CACHE_HIT", "unknown"),
        "cargo_cache_matched_key": os.environ.get("RHWP_CARGO_CACHE_MATCHED_KEY", "unknown"),
        "cargo_lock_sha256": digest(source / "Cargo.lock"),
        "cargo_manifest_sha256": digest(source / "Cargo.toml"),
        "wrapper_sha256": digest(source / wrapper),
        "runner": {"platform": platform.platform(), "logical_cpus": os.cpu_count(),
                   "image": os.environ.get("ImageOS"), "image_version": os.environ.get("ImageVersion"),
                   "cpu_model": next((line.split(":", 1)[1].strip() for line in
                                      Path("/proc/cpuinfo").read_text().splitlines()
                                      if line.startswith("model name")), "unknown")
                   if Path("/proc/cpuinfo").exists() else platform.processor()},
        "cargo_target_dir": os.environ.get("CARGO_TARGET_DIR", "target"),
        "cargo_build_jobs": os.environ.get("CARGO_BUILD_JOBS", "default"),
        "timing_method": "log receipt boundaries; includes setup/finalization, not isolated process timings",
        "success": False,
    }
    events, commands = {}, {}
    started = time.monotonic()
    try:
        with (args.output / "build.log").open("w") as log:
            child = subprocess.Popen(command, cwd=source, stdout=subprocess.PIPE,
                                     stderr=subprocess.STDOUT, text=True,
                                     env={**os.environ, "RUST_LOG": "wasm_pack::child=info",
                                          "RHWP_WASM_CDYLIB_ONLY": configuration["cdylib_only"]})
            for line in child.stdout:
                elapsed = time.monotonic() - started
                log.write(f"{elapsed:.6f} {line}")
                log.flush()
                print(line, end="", flush=True)
                observe(line, elapsed, events, commands)
            returncode = child.wait()
        result["wall_seconds"] = round(time.monotonic() - started, 3)
        result["returncode"] = returncode
        result["events_seconds"] = events
        result["phase_seconds_approx"] = intervals(events, result["wall_seconds"])
        result["tool_commands"] = commands
        validate(args.profile, returncode, commands)
        result["tools"] = {
            name: {"version": capture(argv[0], "--version"), "sha256": digest(Path(argv[0]))}
            for name, argv in commands.items()
        }
        result["artifacts"] = {
            name: {"sha256": digest(package / name), "bytes": (package / name).stat().st_size}
            for name in ("rhwp.js", "rhwp_bg.wasm")
        }
        result["success"] = True
    except (OSError, ValueError, RuntimeError, subprocess.SubprocessError) as error:
        result["error"] = str(error)
        print(f"WASM measurement failed: {error}", flush=True)
    manifest_path.write_text(json.dumps(result, indent=2) + "\n")
    rows = "\n".join(f"| {name} | {value if value is not None else 'unobserved'} |"
                     for name, value in result.get("phase_seconds_approx", {}).items())
    (args.output / "summary.md").write_text(
        f"### Render Diff WASM build ({configuration['cache_variant']})\n\n"
        f"Source: `{result['source_sha']}`; success: `{result['success']}`; "
        f"Cargo cache hit: `{result['cargo_cache_hit']}`.\n\n"
        f"Total: {result.get('wall_seconds', 'unobserved')} s. "
        "Approximate wall intervals from log receipt; setup and finalization included.\n\n"
        "| Interval | Seconds |\n| --- | ---: |\n" + rows + "\n\n"
        "Commands, tool versions/digests and artifact SHA-256: `build.json`; raw log: `build.log`.\n"
    )
    return 0 if result["success"] else 1


if __name__ == "__main__":
    raise SystemExit(main())
