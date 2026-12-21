"""보호 목록의 원본과 한컴 Print를 같은 호환 세대로 Direct PDF와 대조한다.

Direct PDF 보조 진단 전용이다. Native·WASM 기준 점수는 읽거나 갱신하지 않는다.
"""
from __future__ import annotations

import argparse
import json
import subprocess
from pathlib import Path

if __package__:
    from . import visual_sweep as sweep, visual_sweep_handbook as handbook, visual_sweep_pdf as pdf
else:
    import visual_sweep as sweep
    import visual_sweep_handbook as handbook
    import visual_sweep_pdf as pdf

MANIFEST = Path(__file__).resolve().parents[1] / handbook.BASELINE_MANIFEST
# PDF 안의 래스터 해상도다. 양쪽 PDF를 읽을 때의 96dpi와 구별한다.
RASTER_DPI = 144


def print_conditions(datasets, source_hash, reference_hash):
    """파일 이름이나 CLI 기본값으로 세대를 유추하지 않는다."""
    rows = [row for row in datasets if row["input"]["sha256"] == source_hash
            and row["reference_pdf"]["sha256"] == reference_hash]
    if len(rows) != 2 or {row["backend"] for row in rows} != {"native", "wasm"}:
        raise ValueError("보호 목록에서 원본·인쇄본 해시 쌍을 하나로 확인할 수 없습니다")
    identity = rows[0]["identity"]
    count = rows[0]["page_count"]
    if (identity != rows[1]["identity"] or identity["input_sha256"] != source_hash
            or identity["reference_pdf_sha256"] != reference_hash
            or identity["compat"] not in ("2022", "2024") or identity["profile"] != "print"
            or identity["dpi"] != 96 or identity["metric"] != handbook.METRIC
            or identity["radius_px"] != 2 or type(count) is not int or count < 1
            or count != rows[1]["page_count"]):
        raise ValueError("Native·WASM의 인쇄 조건 또는 전체 쪽수를 확인하세요")
    return identity, count


def verify_export(report, source, output, count):
    if (report["format"] != "pdf" or report["backend"] != "direct"
            or report["source"] != str(source) or report["exportStatus"] != "complete"
            or not (report["pageCount"] == report["requestedCount"] == report["renderedCount"] == count)
            or report["output"] != str(output) or not output.is_file()
            or not (report["bytes"] == output.stat().st_size > 0)):
        raise ValueError("Direct PDF 전체 내보내기를 확인할 수 없습니다")
    pages = [(page["sourcePage"], page["outputPage"], page["status"]) for page in report["pageResults"]]
    if pages != [(i, i, "rendered") for i in range(count)]:
        raise ValueError("Direct PDF의 원본 쪽과 출력 순서가 일치하지 않습니다")


def compare(binary: Path, source: Path, reference: Path, out: Path):
    datasets = json.loads(MANIFEST.read_text(encoding="utf-8"))["datasets"]
    identity, count = print_conditions(datasets, sweep.sha256_file(source), sweep.sha256_file(reference))
    out.mkdir(parents=True)  # 이전 PNG와 매니페스트가 섞이지 않게 새 경로만 허용한다.
    output = out / "direct.pdf"
    command = [str(binary), "export-pdf", str(source), "--backend", "direct",
               "--profile", identity["profile"], "--compat", identity["compat"],
               "--raster-dpi", str(RASTER_DPI), "-o", str(output), "--json"]
    binary_hash = sweep.sha256_file(binary)
    report = json.loads(subprocess.run(command, check=True, stdout=subprocess.PIPE).stdout)
    verify_export(report, source, output, count)
    sweep.write_json_atomic(out / "export.json", report)

    text = out / "direct.txt"
    subprocess.run(["pdftotext", "-layout", str(output), str(text)], check=True)
    dpi = identity["dpi"]
    pdf.rasterize(output, dpi, out / "direct" / "page")
    pdf.rasterize(reference, dpi, out / "print" / "page")
    pairs = sweep.silhouette_png_pairs(out / "direct", out / "print", None)
    if [page for page, _, _ in pairs] != list(range(1, count + 1)):
        raise ValueError("래스터 쪽 목록이 인쇄 기준의 전체 쪽수와 다릅니다")
    result = sweep.write_silhouette_tsv(
        pairs, out, "direct-pdf", dpi=dpi, document_counts={"rhwp": count, "pdf": count},
    )
    sweep.write_json_atomic(out / "direct_pdf.json", {
        "identity": identity, "command": command, "binary_sha256": binary_hash,
        "raster_dpi": RASTER_DPI, "reference_pdf": str(reference), "page_count": count,
        "pdf_rasterizer": pdf.pdf_rasterizer_provenance(), "pdf_sha256": sweep.sha256_file(output),
        "text_sha256": sweep.sha256_file(text), "tsv_sha256": result["tsv_sha256"],
    })
    if result["pr_review_gate"]["status"] == "re_review_required":
        raise ValueError("실루엣 TSV에서 재검토 대상 쪽을 확인하세요")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--rhwp-bin", type=Path, required=True, help="native-skia 빌드의 rhwp")
    parser.add_argument("--hwp", type=Path, required=True, help="보호 목록의 HWP 또는 HWPX")
    parser.add_argument("--pdf", type=Path, required=True, help="대응하는 한컴 Print PDF")
    parser.add_argument("--out", type=Path, required=True, help="새로 만들 출력 디렉터리")
    args = parser.parse_args()
    try:
        compare(args.rhwp_bin.resolve(strict=True), args.hwp.resolve(strict=True),
                args.pdf.resolve(strict=True), args.out.resolve())
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        parser.error(str(error))


if __name__ == "__main__":
    main()
