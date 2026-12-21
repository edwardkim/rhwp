import Foundation
import XCTest
@testable import RhwpAppKit

final class CellAppearanceTests: XCTestCase {
    func testRectangleMustBeOrderedAndInsideTable() {
        let whole = CellGridRange(startRow: 0, startColumn: 0, endRow: 2, endColumn: 3)
        XCTAssertTrue(whole.fits(rows: 3, columns: 4))
        XCTAssertFalse(whole.fits(rows: 2, columns: 4))
        XCTAssertFalse(CellGridRange(startRow: 1, startColumn: 1, endRow: 0, endColumn: 2).fits(rows: 3, columns: 3))
        XCTAssertFalse(CellGridRange(startRow: -1, startColumn: 0, endRow: 0, endColumn: 0).fits(rows: 3, columns: 3))
    }

    func testMergedBlockFormattingHistoryAndPersistence() throws {
        let viewer = NativeViewer()
        defer { try? viewer.shutdown() }
        guard try viewer.supportsCellAppearance() else { throw XCTSkip("Requires coordinate selection and cell appearance") }
        let fixture = URL(fileURLWithPath: #filePath).deletingLastPathComponent()
            .appendingPathComponent("../../../../samples/semanticist21-20261123/merged-grid-row.hwpx").standardizedFileURL
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        _ = try viewer.open(fixture)
        let origin = TextPosition(section: 0, paragraph: 0, scalarOffset: 0,
                                  cellPath: [.init(control: 2, cell: 0, paragraph: 0)])
        let requested = CellGridRange(startRow: 0, startColumn: 2, endRow: 1, endColumn: 2)
        func block() throws -> ViewerCellBlock {
            _ = try viewer.select(.init(anchor: origin, focus: origin))
            return try viewer.cellBlock(viewer.currentCellBlock(), range: requested)
        }
        let selected = try block()
        XCTAssertEqual(selected.selection.gridRange, .init(startRow: 0, startColumn: 1, endRow: 1, endColumn: 2))
        XCTAssertEqual(selected.selection.selectedCellCount, 3)
        XCTAssertFalse(selected.selection.bounds.isEmpty)
        let initial = try viewer.cellAppearance(selected)
        XCTAssertTrue(initial.editable)
        let outside = try viewer.cellAppearance(viewer.currentCellBlock()).values
        let stroke: [String: Any] = ["type": 1, "width": 6, "color": "#883311"]
        let edit = try viewer.formatCells(selected, scope: "outer", properties: [
            "fillType": "solid", "fillColor": "#3185a5", "borderLeft": stroke, "borderRight": stroke,
            "borderTop": stroke, "borderBottom": stroke,
        ])
        XCTAssertEqual(edit.document.revision, selected.document.revision + 1)
        XCTAssertThrowsError(try viewer.formatCells(selected, scope: "each", properties: ["fillType": "none"]))
        let changed = try viewer.cellAppearance(block()).values
        XCTAssertEqual(changed.fillColor, "#3185a5")
        _ = try viewer.history(false)
        XCTAssertEqual(try viewer.cellAppearance(block()).values, initial.values)
        _ = try viewer.history(true)
        XCTAssertEqual(try viewer.cellAppearance(block()).values, changed)
        for ext in ["hwp", "hwpx"] {
            let url = directory.appendingPathComponent("cell-range.\(ext)")
            _ = try viewer.save(to: url)
            _ = try viewer.open(url)
            XCTAssertEqual(try viewer.cellAppearance(block()).values, changed, ext)
            // The neighboring cell shares its right edge with the formatted block.
            let neighbor = try viewer.cellAppearance(viewer.currentCellBlock()).values
            XCTAssertEqual(neighbor.borderRight, .init(type: 1, width: 6, color: "#883311"), ext)
            XCTAssertEqual(neighbor.borderLeft, outside.borderLeft, ext)
            XCTAssertEqual(neighbor.borderTop, outside.borderTop, ext)
            XCTAssertEqual(neighbor.borderBottom, outside.borderBottom, ext)
            XCTAssertEqual(neighbor.fillType, outside.fillType, ext)
            XCTAssertEqual(neighbor.fillColor, outside.fillColor, ext)
        }
    }
}
