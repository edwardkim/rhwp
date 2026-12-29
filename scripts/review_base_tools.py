#!/usr/bin/env python3
"""Build or validate a private Native and optimized web package for one clean review base."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import shutil
import stat
import subprocess
import sys
import tempfile

import review_guard
from measure_render_diff_wasm import digest
from verify_release_wasm import verify


def output(source, *args):
    return subprocess.check_output(args, cwd=source, text=True).strip()


def primary_worktree(source):
    listing = subprocess.check_output(["git", "worktree", "list", "--porcelain", "-z"], cwd=source)
    for record in listing.split(b"\0\0"):
        path, *attributes = record.split(b"\0")
        if (path.startswith(b"worktree ") and b"bare" not in attributes
                and not any(attr.startswith(b"prunable") for attr in attributes)):
            return Path(os.fsdecode(path[len(b"worktree "):]))
    raise ValueError("No checkout found for the shared review directories")


def default_target(source, primary):
    configured = os.environ.get("CARGO_TARGET_DIR")
    if configured:
        return source / configured
    metadata = json.loads(output(source, "cargo", "metadata", "--format-version", "1",
                                 "--no-deps", "--locked", "--offline"))
    target = Path(metadata["target_directory"])
    if target.resolve() == (Path(metadata["workspace_root"]) / "target").resolve():
        return primary / "target" / "pr-review"
    return target


def build_key(args):
    source = args.source
    sha = output(source, "git", "rev-parse", "--verify", args.ref + "^{commit}")
    # Cargo reads config from the working directory, its parents and CARGO_HOME.
    home = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    config_dirs = [home, *(parent / ".cargo" for parent in (source, *source.parents))]
    configs = {str(p): digest(p) for directory in config_dirs for name in ("config", "config.toml")
               if (p := directory / name).is_file()}
    # Store a digest, never the values of environment variables in the review record.
    env = {k: v for k, v in os.environ.items()
           if k.startswith(("CARGO_", "RUST", "SKIA_", "CC_", "CXX_", "SDK", "MACOSX_",
                            "WASM_", "BINARYEN", "RHWP_"))
           or k in ("CC", "CXX", "CFLAGS", "CXXFLAGS", "LDFLAGS", "PATH", "AR", "DEVELOPER_DIR")}
    # The comparison checkout may predate the CLI package split.
    cli = "crates/rhwp-cli" if output(source, "git", "ls-tree", "--name-only", sha, "crates/rhwp-cli/Cargo.toml") else "."
    return {"format": 3, "source_sha": sha, "cli_package": cli, "cargo_lock_sha256": hashlib.sha256(subprocess.check_output(
                ["git", "show", sha + ":Cargo.lock"], cwd=source)).hexdigest(),
            "platform": platform.platform(), "rustc": output(source, "rustc", "-vV"),
            "cargo": output(source, "cargo", "--version"), "wasm_pack": output(source, "wasm-pack", "--version"),
            "native_profile": args.profile, "native_features": args.features, "wasm": "release-standard-web",
            "target_dir": str(args.target_dir), "configs": configs,
            "environment_sha256": hashlib.sha256(json.dumps(env, sort_keys=True).encode()).hexdigest()}


def artifacts(root):
    native = root / ("rhwp.exe" if os.name == "nt" else "rhwp")
    files = [native, *(p for p in (root / "pkg").rglob("*") if p.is_file())]
    return {p.relative_to(root).as_posix(): digest(p) for p in files}


def native_sources(key):
    return [(Path(key["cli_package"]) / "src/main.rs").as_posix(), "src/lib.rs"]


def check(root, key):
    manifest = json.loads((root / "base.json").read_text(encoding="utf-8"))
    if manifest["build"] != key or artifacts(root) != manifest["files"]:
        raise ValueError(f"Base conditions or pinned files differ: {root}")
    origins = manifest.get("compiled_sources", {})
    for name, sources in (("native", native_sources(key)), ("wasm", ["src/lib.rs"])):
        receipt = origins.get(name, {})
        if receipt.get("sources") != sources or len(receipt.get("depfile_sha256", "")) != 64:
            raise ValueError(f"Missing build-time source evidence for {name}")
    build = root / "wasm" / "build.json"
    verify(build, [root / "pkg"], key["source_sha"])
    wasm = json.loads(build.read_text(encoding="utf-8"))
    for name, info in wasm["tools"].items():
        exe = Path(wasm["tool_commands"][name][0])
        if not exe.is_file() or digest(exe) != info["sha256"]:
            raise ValueError(f"Build tool changed: {name}")


def require_clean_base(source, key):
    if output(source, "git", "rev-parse", "HEAD") != key["source_sha"] or output(source, "git", "status", "--porcelain"):
        raise ValueError("Building requires a clean checkout of the requested base ref")


def check_probe(root, source, spec):
    if spec is None:
        return
    probe = json.loads(spec.read_text(encoding="utf-8"))
    argv = probe["args"]
    if not isinstance(argv, list) or not argv or not all(isinstance(arg, str) for arg in argv):
        raise ValueError("The Native baseline probe needs an argument list")
    native = root / ("rhwp.exe" if os.name == "nt" else "rhwp")
    response = subprocess.check_output([str(native), *argv], cwd=source)
    if hashlib.sha256(response).hexdigest() != probe["stdout_sha256"]:
        raise ValueError("Pinned Native did not reproduce the expected baseline probe")


def check_compiled_sources(depfile, source, expected):
    # Cargo writes absolute source dependencies next to its final artifacts.
    # Match complete path tokens, including Make-escaped spaces in checkout names.
    text = depfile.read_text(encoding="utf-8").replace("\\\n", " ")
    rule = text.partition("\n")[0].replace("\\ ", " ").replace("\\#", "#").replace("\\:", ":")
    rule = " " + rule.replace("\\", "/").replace("//?/", "") + " "
    if os.name == "nt":
        rule = rule.casefold()
    for relative in expected:
        path = (source / relative).as_posix()
        token = path.casefold() if os.name == "nt" else path
        if " " + token + " " not in rule:
            raise ValueError(f"Shared Cargo artifact lacks the expected source dependency: {path}")
    return {"sources": expected, "depfile_sha256": digest(depfile)}


def copy_build_file(source, destination):
    """Publish independent files. macOS cp -c can clone without copying every byte."""
    if os.path.lexists(destination):
        raise FileExistsError(destination)
    if sys.platform == "darwin":
        try:
            subprocess.run(["/bin/cp", "-c", "-p", "-n", os.path.abspath(source),
                            os.path.abspath(destination)], check=True, capture_output=True)
        except (OSError, subprocess.CalledProcessError):
            if os.path.lexists(destination):
                raise  # Never overwrite a partial result.
        else:
            info = os.lstat(destination)
            if not stat.S_ISREG(info.st_mode) or info.st_nlink != 1:
                raise ValueError(f"Expected an independent build file: {destination}")
            return destination
    return shutil.copy2(source, destination)


def copy_build(donor, stage, key):
    # A browser must observe this copy itself. Never import consumption records,
    # prior test results or other files next to the original build.
    check(donor, key)
    native = "rhwp.exe" if os.name == "nt" else "rhwp"
    copy_build_file(donor / native, stage / native)
    shutil.copytree(donor / "pkg", stage / "pkg", copy_function=copy_build_file)
    copy_build_file(donor / "base.json", stage / "base.json")
    (stage / "wasm").mkdir()
    for name in ("build.json", "build.log", "summary.md"):
        path = donor / "wasm" / name
        if path.is_file():
            copy_build_file(path, stage / "wasm" / name)


def matching_donor(args, canonical, key):
    donor = getattr(args, "reuse_from", None)
    if donor is not None:
        return donor.resolve()
    if args.out != canonical and (canonical / "base.json").is_file():
        manifest = json.loads((canonical / "base.json").read_text(encoding="utf-8"))
        if manifest.get("build") == key:
            return canonical
    return None


def reuse_existing(args, key, pins):
    check(args.out, key)
    check_probe(args.out, args.source, args.probe)
    review_guard.check_revisions(args.source, pins)
    return "reused"


def prepare(args):
    primary = primary_worktree(args.source)
    if args.target_dir is None:
        args.target_dir = default_target(args.source, primary)
    args.target_dir = args.target_dir.resolve()
    pins = review_guard.revisions(args)
    key = build_key(args)
    if pins and key["source_sha"] != args.expect_base:
        raise ValueError("Base ref differs from the pinned devel SHA")
    canonical = (primary / "output" / "pr-review" / key["source_sha"] / "base-tools").resolve()
    root = args.out = (args.out or canonical).resolve()

    # A private, immutable build never has to wait behind an unrelated Cargo run.
    if root.exists():
        review_guard.check_revisions(args.source, pins)
        return reuse_existing(args, key, pins)
    donor = matching_donor(args, canonical, key)
    if donor is not None:
        review_guard.check_revisions(args.source, pins)
        return publish(args, key, pins, donor)

    with review_guard.review_slot(args.target_dir, args.source):
        review_guard.check_revisions(args.source, pins)
        if build_key(args) != key:
            raise ValueError("Source or build conditions changed in the review queue")
        # Another checkout may have published the exact build while we waited.
        if root.exists():
            return reuse_existing(args, key, pins)
        return publish(args, key, pins, matching_donor(args, canonical, key))


def publish(args, key, pins, donor):
    root = args.out
    if donor is None:
        require_clean_base(args.source, key)
    elif root.is_relative_to(donor.resolve()):
        raise ValueError("Choose a destination outside the pinned build")
    root.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=root.parent, prefix=".base-build-") as temp:
        stage = Path(temp) / "base"
        stage.mkdir()
        if donor is None:
            build(args, stage, key)
        else:
            copy_build(donor, stage, key)
        if build_key(args) != key:
            raise ValueError("Source or build conditions changed during preparation")
        check(stage, key)
        check_probe(stage, args.source, args.probe)
        review_guard.check_revisions(args.source, pins)
        try:
            stage.rename(root)
        except OSError:
            if not root.is_dir():
                raise
            check(root, key)
            check_probe(root, args.source, args.probe)
            return "reused concurrent publication"
    return "built" if donor is None else "reused verified build"


def build(args, stage, key):
    # Cargo installs the executable directly into this private destination.
    # Never pick a previously built rhwp from the shared target directory.
    command = ["cargo", "install", "--message-format=json-render-diagnostics", "--locked",
               "--path", key["cli_package"], "--bin", "rhwp", "--profile", args.profile, "--features", args.features,
               "--target-dir", str(args.target_dir), "--root", str(stage), "--no-track"]
    messages = subprocess.check_output(command, cwd=args.source, text=True)
    native, = (stage / "bin").iterdir()
    records = map(json.loads, messages.splitlines())
    artifacts_built = [item for item in records if item.get("reason") == "compiler-artifact"
                       and item.get("executable") and item["target"]["name"] == "rhwp"]
    if len(artifacts_built) != 1 or Path(artifacts_built[0]["manifest_path"]).resolve() != args.source / key["cli_package"] / "Cargo.toml":
        raise ValueError("Cargo did not identify exactly one Native executable from the requested checkout")
    executable = Path(artifacts_built[0]["executable"])
    if digest(executable) != digest(native):
        raise ValueError("Installed Native and Cargo's reported executable differ")
    native_receipt = check_compiled_sources(executable.with_suffix(".d"), args.source,
                                            native_sources(key))
    native.rename(stage / native.name)
    (stage / "bin").rmdir()
    subprocess.run([sys.executable, str(Path(__file__).with_name("measure_render_diff_wasm.py")),
                    "--source-dir", str(args.source), "--profile", "release", "--build-mode", "standard",
                    "--output", str(stage / "wasm"), "--package-dir", str(stage / "pkg")],
                   cwd=args.source, env={**os.environ, "CARGO_TARGET_DIR": str(args.target_dir)}, check=True)
    wasm_receipt = check_compiled_sources(args.target_dir / "wasm32-unknown-unknown/release/rhwp.d",
                                          args.source, ["src/lib.rs"])
    require_clean_base(args.source, key)
    (stage / "base.json").write_text(json.dumps({"build": key, "files": artifacts(stage),
                                                  "compiled_sources": {"native": native_receipt, "wasm": wasm_receipt}},
                                                 indent=2) + "\n", encoding="utf-8")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    review_guard.add_revision_options(parser)
    parser.add_argument("--reuse-from", type=Path, help="Use an identical verified build to populate a new --out")
    parser.add_argument("--source", type=Path, default=Path.cwd())
    parser.add_argument("--ref", default="upstream/devel", help="Expected base SHA or ref (default: upstream/devel)")
    parser.add_argument("--target-dir", type=Path,
                        help="Override the configured Cargo target or primary checkout target/pr-review")
    parser.add_argument("--out", type=Path, help="Override primary checkout output/pr-review/<base SHA>/base-tools")
    parser.add_argument("--profile", choices=("release", "release-test"), default="release")
    parser.add_argument("--probe", type=Path, help="Known baseline CLI args and expected stdout_sha256 JSON")
    parser.add_argument("--features", default="native-skia")
    args = parser.parse_args()
    try:
        args.source = Path(output(args.source, "git", "rev-parse", "--show-toplevel")).resolve()
        print(f"{prepare(args)}: {args.out}")
    except (OSError, ValueError, KeyError, subprocess.SubprocessError) as exc:
        parser.exit(1, f"{exc}\n")


if __name__ == "__main__":
    main()
