#!/usr/bin/env python3
"""Compare the native session's compiled PDF support with a known PDF input."""

import argparse
from pathlib import Path

from session_contract import Host, accepted, rejected, require


def run(library, expected):
    host = Host(library)
    caps = accepted(host.call("capabilities"))
    require(caps["abiVersion"] == 1, "unexpected native ABI")
    support = caps["pdfImportSupport"]
    for field in ("enabled", "jbig2", "jpeg2000", "icc", "boundedXrefRecovery"):
        require(support[field] is expected, f"unexpected {field} capability: {support}")

    path = Path(__file__).resolve().parents[3] / "pdf" / "hwp_table_test-hwp-2020.pdf"
    data = path.read_bytes()
    require(data.startswith(b"%PDF-"), "test input must be a PDF")
    result = host.call("open", data, len(data), None, 0)
    if expected:
        handle = accepted(result)["handle"]
        try:
            require(result["pageCount"] > 0, "empty PDF import")
        finally:
            accepted(host.call("close", handle))
    else:
        rejected(result, "documentError")
        require("PDF_IMPORT_DISABLED" in result["error"], f"unexpected rejection: {result}")
        require("handle" not in result, "rejected PDF created a session")
        handle = accepted(host.call("open", None, 0, None, 0))["handle"]
        accepted(host.call("close", handle))


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--library", type=Path, required=True)
    parser.add_argument("--pdf-import", choices=("enabled", "disabled"), required=True)
    args = parser.parse_args()
    run(args.library.resolve(strict=True), args.pdf_import == "enabled")
    print("Native PDF import contract passed")
