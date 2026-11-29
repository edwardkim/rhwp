#!/usr/bin/env python3
"""Generate a long document for the mobile viewport test."""

import argparse
from pathlib import Path
from xml.etree import ElementTree as ET
from zipfile import ZipFile


def write_long_document(source: Path, destination: Path) -> None:
    """Reuse the synthetic test package and insert one marked paragraph per page."""
    paragraphs = "http://www.hancom.co.kr/hwpml/2011/paragraph"
    section = "http://www.hancom.co.kr/hwpml/2011/section"
    ET.register_namespace("hp", paragraphs)
    ET.register_namespace("hs", section)
    hp = f"{{{paragraphs}}}"
    entry = "Contents/section0.xml"
    with ZipFile(source) as original, ZipFile(destination, "w") as output:
        root = ET.fromstring(original.read(entry))
        first = root[0]
        for paragraph in list(root)[1:]:
            root.remove(paragraph)
        first_text = first.find(f"{hp}run/{hp}t")
        if first_text is None:
            raise ValueError("The synthetic base sheet lacks its first paragraph text.")
        first_text.text = "Page 001"
        for page in range(2, 384):
            paragraph = ET.SubElement(root, f"{hp}p", {
                "id": str(page + 1),
                "paraPrIDRef": "0",
                "styleIDRef": "0",
                "pageBreak": "1",
                "columnBreak": "0",
                "merged": "0",
            })
            run = ET.SubElement(paragraph, f"{hp}run", {"charPrIDRef": "0"})
            ET.SubElement(run, f"{hp}t").text = f"Page {page:03}"
        contents = ET.tostring(root, encoding="utf-8", xml_declaration=True)
        for item in original.infolist():
            data = contents if item.filename == entry else original.read(item)
            output.writestr(item, data)


def main() -> None:
    repo = Path(__file__).resolve().parents[3]
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--long-document", type=Path, required=True)
    options = parser.parse_args()
    write_long_document(
        repo / "bindings/Flutter/test/fixtures/desktop-consumer.hwpx",
        options.long_document,
    )


if __name__ == "__main__":
    main()
