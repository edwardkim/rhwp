"""Check #3587 research-note edits and saved documents through the rhwp CLI.

Run from the repository root:
python3 mydocs/tech/investigations/issue-3587/probes/gym-labnote.py \
  target/pr-review/release-test/rhwp output/3587/labnote
This probe covers saved content and structure. Print fidelity requires separate verification.
An existing output directory is refused. Do not run with python -O (assertions).
"""
import hashlib
import json
import pathlib
import platform
import subprocess
import sys
import time
import xml.etree.ElementTree as ET
import zipfile

ROOT = pathlib.Path(__file__).resolve().parents[5]


def sha(file):
    return hashlib.sha256(pathlib.Path(file).read_bytes()).hexdigest()


def write(file, value):
    with pathlib.Path(file).open("x", encoding="utf-8") as stream:
        json.dump(value, stream, ensure_ascii=False, indent=2)
        stream.write("\n")


def binding(key, paragraph, control, cell, end=0):
    return {"key": key, "target": {"kind": "textRange", "path": [
        {"kind": "paragraph", "index": paragraph},
        {"kind": "control", "index": control},
        {"kind": "cell", "index": cell},
        {"kind": "paragraph", "index": 0}], "start": 0, "end": end}}


def table_checks(tables, original, records):
    """Check the table count, six named cells and six intact introductory tables."""
    checks = {"15 tables": len(tables) == 15}
    for index, values in enumerate(records):
        for key, offset, row, col in (("title", 0, 0, 1), ("body", 1, 5, 0)):
            # Missing copies have no table. Match by cell address even if export order changes.
            table = 6 + index * 3 + offset
            cells = tables[table]["cells"] if table < len(tables) else []
            matches = [c["text"] for c in cells if c["row"] == row and c["col"] == col]
            checks[f"record {index+1} {key}"] = matches == [values[key]]
    for index in range(6):
        checks[f"unchanged introductory table {index}"] = tables[index] == original[index]
    return checks


def xml_state(file):
    # Ignore only regenerated identity and saved line-layout cache in structural comparison.
    def local(node):
        return node.tag.rsplit("}", 1)[-1]

    def tree(node):
        return [node.tag, {k: v for k, v in node.attrib.items() if k not in ("id", "instid")},
                node.text or "", [tree(c) for c in node if local(c) != "linesegarray"]]

    with zipfile.ZipFile(file) as archive:
        root = ET.fromstring(archive.read("Contents/section0.xml"))
    paragraphs = [tree(p) for p in root if local(p) == "p"]
    ids = [e.get("id") for e in root.iter() if local(e) == "tbl"]
    return {"paragraphs": paragraphs, "tableIds": ids,
            "pagePr": [tree(e) for e in root.iter() if local(e) == "pagePr"]}


def main():
    if not __debug__:
        raise RuntimeError("Assertions required; do not use python -O")
    binary = pathlib.Path(sys.argv[1]).resolve()
    output = pathlib.Path(sys.argv[2]).resolve()
    output.mkdir(parents=True, exist_ok=False)
    commands = []

    def cli(args, parse=True):
        started = time.monotonic()
        process = subprocess.run([str(binary), *map(str, args)], cwd=ROOT,
                                 capture_output=True, text=True, timeout=120)
        row = {"args": list(map(str, args)), "exit": process.returncode,
               "seconds": time.monotonic() - started,
               "stdout": process.stdout, "stderr": process.stderr}
        commands.append(row)
        write(output / f"command-{len(commands):03}.json", row)
        if process.returncode:
            raise RuntimeError(f"Command {len(commands)} failed: {args[0]} exit {process.returncode}")
        return json.loads(process.stdout) if parse else process.stdout

    sample = ROOT / "samples/rnote/labnote-001.hwp"
    source_sha = sha(sample)
    write(output / "identity.json", {
        "sourceHead": subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=ROOT, text=True).strip(),
        "sourceTree": subprocess.check_output(["git", "rev-parse", "HEAD^{tree}"], cwd=ROOT, text=True).strip(),
        "probeSha256": sha(__file__), "binarySha256": sha(binary),
        "sampleSha256": source_sha, "platform": platform.platform(), "python": sys.version,
        "version": cli(["--version"], False), "started": time.strftime("%Y-%m-%dT%H:%M:%S%z")})
    derived = output / "source-derived.hwpx"
    cli(["export-hwpx", sample, derived], False)
    records = [{"title": f"실험 {n}: 온도 관찰", "body": f"실험 {n} 기록: 온도 {20+n}도, 관찰 완료."}
               for n in range(1, 4)]
    write(output / "records.json", records)
    results = []
    for ext, source in (("hwp", sample), ("hwpx", derived)):
        case = output / ext
        case.mkdir()
        before_sha = sha(source)

        def apply(name, input_file, action):
            file = case / f"{name}.{ext}"
            plan = {"planVersion": "1.0", "input": str(input_file), "output": str(file),
                    "preconditions": {"inputSha256": sha(input_file)}, "steps": [action]}
            write(case / f"{name}.plan.json", plan)
            preview = cli(["run", "--plan-json", json.dumps({**plan, "dryRun": True}), "--json"])
            assert not file.exists(), "dry-run wrote output"
            applied = cli(["run", "--plan-json", json.dumps(plan), "--json"])
            assert preview["preview"][0]["operationResult"] == applied["steps"][0]["operationResult"]
            write(case / f"{name}.journal.json", {"preview": preview, "applied": applied})
            return file

        # These paragraph, control and cell indices belong to labnote-001.
        seeded = apply("seeded", source, {"action": "fill_template", "request": {
            "scope": {"sectionIndex": 0, "start": 12, "end": 13},
            "bindings": [binding("title", 0, 0, 1), binding("body", 0, 1, 5)], "record": records[0]}})
        copied = apply("copied", seeded, {"action": "repeat_and_fill_paragraph_block", "request": {
            "block": {"sectionIndex": 0, "sourceStart": 12, "sourceEnd": 13, "insertBefore": 13, "count": 2},
            "bindings": [], "records": [{}, {}]}})
        bindings, record = [], {}
        for index, values in enumerate(records[1:]):
            for key, control, cell in (("title", 0, 1), ("body", 1, 5)):
                name = f"{key}{index}"
                bindings.append(binding(name, index, control, cell, len(records[0][key])))
                record[name] = values[key]
        final = apply("labnote-filled", copied, {"action": "fill_template", "request": {
            "scope": {"sectionIndex": 0, "start": 13, "end": 15}, "bindings": bindings, "record": record}})

        def export_tables(file):
            data = cli(["export-tables", file, "--json"])
            assert data["tableCount"] == len(data["tables"]), f"Inconsistent table count in {file}"
            return data["tables"]

        original = export_tables(source)
        checks = table_checks(export_tables(final), original, records)
        write(case / "checks.json", checks)
        assert len(checks) == 13 and all(checks.values()), f"Check {case / 'checks.json'}"

        # Each control must fail for the expected missing records only.
        copies = {"record 2 title", "record 2 body", "record 3 title", "record 3 body"}
        negatives = []
        for name, tables, expected_count, expected_failures in (
            ("untouched", original, 9, copies | {"15 tables", "record 1 title", "record 1 body"}),
            ("without-copy", export_tables(seeded), 9, copies | {"15 tables"}),
            ("without-final-fill", export_tables(copied), 15, copies),
        ):
            failures = [key for key, ok in table_checks(tables, original, records).items() if not ok]
            assert len(tables) == expected_count, f"{name}: unexpected number of tables"
            assert set(failures) == expected_failures, f"{name}: unexpected differences {failures}"
            negatives.append({"name": name, "rejected": True, "failedChecks": failures})

        # Saved output reopened through the public exporter; compare same-format roundtrips.
        before_xml, after_xml = case / "before.hwpx", case / "after.hwpx"
        cli(["export-hwpx", source, before_xml], False)
        cli(["export-hwpx", final, after_xml], False)
        before, after = xml_state(before_xml), xml_state(after_xml)
        write(case / "structure.json", {"before": before, "after": after})
        assert before["paragraphs"][:12] == after["paragraphs"][:12], "Leading paragraphs changed"
        assert before["paragraphs"][13:] == after["paragraphs"][15:], "Trailing paragraphs changed"
        assert before["pagePr"] == after["pagePr"], "Paper setup changed"
        ids = after["tableIds"]
        assert len(ids) == len(set(ids)) == 15 and None not in ids, "Table identity collision"
        assert sha(source) == before_sha and sha(sample) == source_sha, "Input modified"
        results.append({"format": ext, "positiveChecks": len(checks), "negativeControls": negatives,
                        "surroundingStructure": "pass", "pageSettings": "pass", "uniqueTableIds": 15,
                        "file": str(final), "sha256": sha(final)})
    write(output / "result.json", {"ok": True, "scope": "CLI research-note content and structure",
                                   "results": results, "commands": len(commands)})
    print(json.dumps({"ok": True, "output": str(output), "formats": len(results)}, ensure_ascii=False))


if __name__ == "__main__":
    main()
