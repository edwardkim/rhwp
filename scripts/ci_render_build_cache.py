#!/usr/bin/env python3
"""Reuse verified CI build products without reusing any test verdicts."""
from __future__ import annotations

import argparse
import hashlib
import json
import os
from pathlib import Path
import platform
import re
import shutil
import subprocess
import sys
import tempfile
import time
import zipfile

from verify_release_wasm import verify as verify_wasm

# These paths are not compiler inputs. The finished Cargo dep-info is checked
# before a bundle may be published, including dependencies outside src/.
NON_BUILD_PREFIXES = (b"rhwp-studio/", b"mydocs/pr/", b"mydocs/orders/", b"mydocs/plans/")
SCHEMA = 1
PACKAGE_FILES = ("rhwp.js", "rhwp_bg.wasm", "rhwp.d.ts", "rhwp_bg.wasm.d.ts", "package.json", "README.md", "LICENSE", ".gitignore")
MAX_ARCHIVE_BYTES = 200 * 1024 * 1024


def run(*args: str) -> str:
    return subprocess.check_output(args, text=True, timeout=30).strip()


def head() -> str:
    return run("git", "rev-parse", "HEAD")


def digest(path: Path) -> dict:
    with path.open("rb") as stream:
        return {"sha256": hashlib.file_digest(stream, "sha256").hexdigest(), "bytes": path.stat().st_size}


def tracked_inputs() -> str:
    tree = subprocess.check_output(["git", "ls-tree", "-r", "-z", "HEAD"])
    kept = []
    for entry in tree.split(b"\0"):
        if entry and not entry.split(b"\t", 1)[1].startswith(NON_BUILD_PREFIXES):
            kept.append(entry)
    return hashlib.sha256(b"\0".join(kept)).hexdigest()


def identity(kind: str) -> dict:
    # The hosted-image revision includes system libraries and linkers. Do not
    # reuse products across an unknown image, different workspace or tooling.
    image = os.environ.get("ImageVersion", "")
    if not image or run("git", "status", "--porcelain", "--untracked-files=no"):
        raise ValueError("reuse requires a clean checkout on an identified runner image")
    env_names = ("RUSTFLAGS", "CARGO_ENCODED_RUSTFLAGS", "RUSTC", "RUSTC_WRAPPER",
                 "RUSTC_WORKSPACE_WRAPPER", "RUSTUP_TOOLCHAIN", "CARGO_BUILD_TARGET",
                 "CARGO_BUILD_RUSTFLAGS", "CC", "CXX", "CFLAGS", "CXXFLAGS", "AR",
                 "PKG_CONFIG_PATH", "SKIA_BINARIES_URL", "SKIA_SOURCE_DIR", "CARGO_INCREMENTAL",
                 "RUSTC_BOOTSTRAP", "SOURCE_DATE_EPOCH", "CARGO_BUILD_RUSTC",
                 "CARGO_BUILD_RUSTC_WRAPPER", "CARGO_BUILD_RUSTC_WORKSPACE_WRAPPER")
    settings = {key: value for key, value in os.environ.items()
                if key in env_names or key.startswith(("CARGO_PROFILE_", "CARGO_TARGET_"))}
    result = {"schema": SCHEMA, "kind": kind, "tree": tracked_inputs(),
              "image": image, "os": os.environ.get("ImageOS", ""),
              "arch": platform.machine(), "workspace": str(Path.cwd()),
              "rustc": run("rustc", "-vV"), "cargo": run("cargo", "--version"),
              "settings": settings}
    if kind == "wasm":
        result.update(rhwp_codegen_units=os.environ.get("RHWP_CI_WASM_CODEGEN_UNITS", ""),
                      wasm_pack=run("wasm-pack", "--version"),
                      wasm_pack_binary=digest(Path(shutil.which("wasm-pack"))),
                      command="release standard web locked")
    else:
        result.update(command="cargo build --features native-skia -p rhwp-cli --bin rhwp --locked",
                      cc=run("cc", "--version"), pkg_config=run("pkg-config", "--modversion", "fontconfig", "freetype2"))
    return result


def key_for(value: dict) -> str:
    return hashlib.sha256(json.dumps(value, sort_keys=True).encode()).hexdigest()


def deps_eligible(kind: str) -> bool:
    # Cargo's final target dep-info lists repository source and include files.
    # A future compile-time use of an excluded path disables publication.
    target = Path(os.environ.get("CARGO_TARGET_DIR", "target"))
    depfile = target / ("wasm32-unknown-unknown/release/rhwp.d" if kind == "wasm" else "debug/rhwp.d")
    data = depfile.read_bytes()
    return bool(data) and not any(prefix in data for prefix in NON_BUILD_PREFIXES)


def read_json(path: Path) -> dict:
    return json.loads(path.read_text())


def write_json(path: Path, value: dict) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    path.write_text(json.dumps(value, indent=2) + "\n")


def files_in(bundle: Path) -> dict:
    files = {}
    for path in sorted(bundle.rglob("*")):
        if path.is_symlink() or (not path.is_file() and not path.is_dir()):
            raise ValueError("invalid bundle entry")
        if path.is_file() and path != bundle / "receipt.json":
            files[path.relative_to(bundle).as_posix()] = digest(path)
    return files


def verify_codegen(manifest: Path, current: dict) -> None:
    config = read_json(manifest)["build_configuration"]
    if config.get("rhwp_codegen_units", "") != current.get("rhwp_codegen_units", ""):
        raise ValueError("WASM codegen setting differs from product key")


def record(kind: str, bundle: Path, manifest: Path) -> None:
    current = identity(kind)
    if not deps_eligible(kind):
        raise ValueError("Cargo dep-info references a non-build path")
    if kind == "wasm":
        if Path("pkg").is_symlink():
            raise ValueError("unexpected package directory symlink")
        verify_wasm(manifest, [Path("pkg")], head())
        verify_codegen(manifest, current)
    if bundle.exists():
        shutil.rmtree(bundle)
    bundle.mkdir(parents=True)
    if kind == "wasm":
        (bundle / "pkg").mkdir()
        for name in PACKAGE_FILES:
            source = Path("pkg") / name
            if source.is_symlink():
                raise ValueError("unexpected package symlink")
            shutil.copy2(source, bundle / "pkg" / name)
        shutil.copy2(manifest, bundle / "build.json")
    else:
        shutil.copy2(Path("target/debug/rhwp"), bundle / "rhwp")
    data = {"identity": current, "key": key_for(current), "source_sha": head(),
            "run_id": os.environ.get("GITHUB_RUN_ID", ""),
            "run_attempt": os.environ.get("GITHUB_RUN_ATTEMPT", ""),
            "event": os.environ.get("GITHUB_EVENT_NAME", ""), "ref": os.environ.get("GITHUB_REF", ""),
            "pr_number": read_json(Path(os.environ["GITHUB_EVENT_PATH"])).get("pull_request", {}).get("number")
            if os.environ.get("GITHUB_EVENT_PATH") else None, "files": files_in(bundle)}
    write_json(bundle / "receipt.json", data)
    print(f"{kind}: recorded verified product {data['key']} from {data['source_sha']}")


def validate_bundle(kind: str, bundle: Path, *, exact_source: bool = False,
                    producer: tuple[str, str] | None = None) -> dict:
    data = read_json(bundle / "receipt.json")
    current = identity(kind)
    if data.get("identity") != current or data.get("key") != key_for(current):
        raise ValueError("compiled inputs or runner environment differ")
    if not re.fullmatch(r"[0-9a-f]{40}", data.get("source_sha", "")):
        raise ValueError("invalid producer source SHA")
    if exact_source and data.get("source_sha") != head():
        raise ValueError("different tested merge SHA")
    if producer:
        event_pr = read_json(Path(os.environ["GITHUB_EVENT_PATH"]))["pull_request"]
        if ((data.get("run_id"), data.get("run_attempt")) != producer
                or data.get("pr_number") != event_pr["number"]
                or data.get("event") != "pull_request"
                or data.get("ref") != f"refs/pull/{event_pr['number']}/merge"):
            raise ValueError("different producer PR, run or attempt")
    elif data.get("event") != "workflow_dispatch" or data.get("ref") not in {"refs/heads/devel", "refs/heads/main"}:
        raise ValueError("cache producer is not a trusted manual branch run")
    expected_files = ({"build.json", *(f"pkg/{name}" for name in PACKAGE_FILES)} if kind == "wasm" else {"rhwp"})
    if set(data.get("files", {})) != expected_files or data["files"] != files_in(bundle):
        raise ValueError("missing, extra or changed bundle file")
    if kind == "wasm":
        verify_wasm(bundle / "build.json", [bundle / "pkg"], data["source_sha"])
        verify_codegen(bundle / "build.json", current)
    return data


def restore(kind: str, bundle: Path, manifest: Path, *, origin: str,
            exact_source: bool = False, producer: tuple[str, str] | None = None) -> None:
    data = validate_bundle(kind, bundle, exact_source=exact_source, producer=producer)
    reused = {"origin": origin, "input_key": data["key"], "producer_source_sha": data["source_sha"],
              "producer_run_id": data["run_id"], "producer_run_attempt": data["run_attempt"],
              "consumer_source_sha": head()}
    if kind == "wasm":
        Path("pkg").mkdir(exist_ok=True)
        for name in PACKAGE_FILES:
            shutil.copy2(bundle / "pkg" / name, Path("pkg") / name)
        fresh = read_json(bundle / "build.json")
        fresh["reuse"] = reused
        write_json(manifest, fresh)
        # Retain the genuine producer's SHA and original timing, instead of
        # reporting the consumer as a fresh compilation.
        (manifest.parent / "summary.md").write_text(f"Standard release WASM reused: {origin}; producer {data['source_sha']}; consumer {head()}\n")
    else:
        binary = Path("target/debug/rhwp")
        binary.parent.mkdir(parents=True, exist_ok=True)
        shutil.copy2(bundle / "rhwp", binary)
        binary.chmod(0o755)
        write_json(manifest.parent / "native-reuse.json", reused)
    print(f"{kind}: verified {origin} reuse ({data['source_sha']} -> {head()})")


def api(endpoint: str) -> dict:
    return json.loads(run("gh", "api", endpoint))


def matched_run(run_data: dict, pr: dict) -> bool:
    return (run_data.get("event") == "pull_request"
            and run_data.get("head_sha") == pr["head"]["sha"]
            and run_data.get("head_branch") == pr["head"]["ref"]
            and (run_data.get("head_repository") or {}).get("id") == pr["head"]["repo"]["id"]
            and (not run_data.get("pull_requests")
                 or any(item.get("number") == pr["number"] and item.get("base", {}).get("ref") == pr["base"]["ref"]
                        for item in run_data["pull_requests"])))


def unpack_archive(archive: Path, destination: Path) -> None:
    with zipfile.ZipFile(archive) as zipped:
        allowed = {"receipt.json", "build.json", *(f"pkg/{name}" for name in PACKAGE_FILES)}
        members = zipped.infolist()
        names = [member.filename for member in members if not member.is_dir()]
        if (set(names) != allowed or len(names) != len(allowed)
                or sum(member.file_size for member in members) > MAX_ARCHIVE_BYTES):
            raise ValueError("unexpected artifact files or size")
        for member in members:
            if not member.is_dir():
                path = destination / member.filename
                path.parent.mkdir(parents=True, exist_ok=True)
                with zipped.open(member) as source, path.open("wb") as target:
                    shutil.copyfileobj(source, target)


def shared_wasm(manifest: Path, wait_seconds: int) -> None:
    event = read_json(Path(os.environ["GITHUB_EVENT_PATH"]))
    pr = event["pull_request"]
    repository = os.environ["GITHUB_REPOSITORY"]
    base = f"repos/{repository}/actions"
    start = time.monotonic()
    deadline = start + wait_seconds
    # Slow or absent producers keep the previous discovery limit. Only an
    # active build or upload can use the remaining workflow budget.
    discovery_deadline = min(deadline, start + 720)
    previous = None
    while True:
        phase = "waiting for frontend"
        runs = api(f"{base}/workflows/ci.yml/runs?event=pull_request&head_sha={pr['head']['sha']}&per_page=20")
        candidates = [item for item in runs["workflow_runs"] if matched_run(item, pr)]
        if candidates:
            latest = max(candidates, key=lambda item: item["id"])
            run_id, attempt = latest["id"], latest["run_attempt"]
            jobs = api(f"{base}/runs/{run_id}/attempts/{attempt}/jobs?per_page=100")["jobs"]
            frontend = next((job for job in jobs if job["name"] == "Frontend package gates"), None)
            if frontend:
                steps = {step["name"]: step for step in frontend["steps"]}
                upload = steps.get("Upload shared standard WASM")
                if upload and upload.get("conclusion") == "success":
                    name = f"rhwp-standard-wasm-{run_id}-{attempt}"
                    artifacts = api(f"{base}/runs/{run_id}/artifacts?name={name}&per_page=100")["artifacts"]
                    matches = [item for item in artifacts if item["name"] == name and not item["expired"]]
                    if len(matches) != 1 or matches[0]["size_in_bytes"] > MAX_ARCHIVE_BYTES:
                        raise ValueError("expected one bounded producer artifact")
                    artifact = matches[0]
                    with tempfile.TemporaryDirectory() as tmp:
                        archive = Path(tmp) / "artifact.zip"
                        with archive.open("wb") as stream:
                            subprocess.run(["gh", "api", f"{base}/artifacts/{artifact['id']}/zip"], stdout=stream, check=True, timeout=90)
                        if artifact.get("digest") != "sha256:" + digest(archive)["sha256"]:
                            raise ValueError("artifact digest mismatch")
                        bundle = Path(tmp) / "bundle"
                        unpack_archive(archive, bundle)
                        restore("wasm", bundle, manifest, origin="same-pr-ci-artifact", exact_source=True,
                                producer=(str(run_id), str(attempt)))
                    return
                build = steps.get("Build optimized WASM for frontend Canvas gates")
                if build and build.get("conclusion") not in (None, "success"):
                    raise ValueError(f"frontend WASM build ended with {build['conclusion']}")
                if (build and not upload) or (upload and upload.get("conclusion") is not None):
                    raise ValueError("producer has no usable shared upload")
                if upload and upload.get("status") == "in_progress":
                    phase = "uploading"
                elif build and build.get("status") == "in_progress":
                    phase = "building"
                elif build and build.get("conclusion") == "success":
                    phase = "awaiting upload"
                if frontend["status"] == "completed":
                    raise ValueError("producer completed without a shared artifact")
            if latest["status"] == "completed":
                raise ValueError("CI run completed without a shared artifact")
        now = time.monotonic()
        active = phase in ("building", "uploading", "awaiting upload")
        remaining = (deadline if active else discovery_deadline) - now
        if phase != previous:
            print(f"Shared WASM: {phase}, elapsed={now - start:.0f}s, remaining={max(0, remaining):.0f}s", flush=True)
            previous = phase
        if remaining <= 0:
            raise ValueError(f"bounded wait for CI WASM expired ({phase})")
        time.sleep(min(5 if phase in ("uploading", "awaiting upload") else 20, remaining))


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("operation", choices=("key", "record", "restore", "shared-wasm"))
    parser.add_argument("--kind", choices=("wasm", "native"), default="wasm")
    parser.add_argument("--bundle", type=Path)
    parser.add_argument("--manifest", type=Path, default=Path("output/render-diff-build/build.json"))
    parser.add_argument("--wait-seconds", type=int, default=720)
    args = parser.parse_args()
    try:
        if args.operation == "key":
            print(f"key=rhwp-ci-product-v{SCHEMA}-{args.kind}-{key_for(identity(args.kind))}")
        elif args.operation == "record":
            record(args.kind, args.bundle, args.manifest)
        elif args.operation == "restore":
            restore(args.kind, args.bundle, args.manifest, origin="trusted-branch-cache")
        else:
            shared_wasm(args.manifest, args.wait_seconds)
        return 0
    except (OSError, ValueError, KeyError, TypeError, subprocess.SubprocessError, zipfile.BadZipFile) as error:
        print(f"CI build reuse unavailable: {error}", file=sys.stderr)
        return 1


if __name__ == "__main__":
    raise SystemExit(main())
