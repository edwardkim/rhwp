import Foundation
import Rhwp

struct CellGridRange: Codable, Equatable {
    let startRow, startColumn, endRow, endColumn: Int

    func fits(rows: Int, columns: Int) -> Bool {
        startRow >= 0 && startRow <= endRow && endRow < rows &&
            startColumn >= 0 && startColumn <= endColumn && endColumn < columns
    }

    var display: String {
        "\(startRow + 1)행 \(startColumn + 1)열 – \(endRow + 1)행 \(endColumn + 1)열"
    }
}

struct ViewerCellBlock {
    struct Selection: Decodable {
        let anchor, focus: TextPosition
        let rowCount, columnCount, selectedCellCount: Int
        let bounds: [PageBounds]
        let gridRange: CellGridRange
        let focusMerged: Bool
    }

    let document: ViewerDocument
    let page: Int
    let selection: Selection

    fileprivate func targetFields() throws -> [String: Any] {
        // The two endpoints resolve to the same merged rectangle for readback and apply.
        ["selection": try encodeRequest(TextSelection(anchor: selection.anchor, focus: selection.focus))]
    }
}

struct ViewerCellAppearance: Decodable {
    struct Border: Decodable, Equatable {
        let type, width: Int?
        let color: String?
    }

    struct Values: Decodable, Equatable {
        let fillType, fillColor: String?
        let borderLeft, borderRight, borderTop, borderBottom: Border?
    }

    let selectedCellCount: Int
    let editable: Bool
    let values: Values
}

extension NativeViewer {
    func supportsCellAppearance() throws -> Bool {
        let capabilities = try Rhwp.sessionCapabilities()
        return ["tableCellSelection", "tableCellGridRange", "tableCellAppearance"].allSatisfy {
            capabilities[$0] as? Bool == true
        }
    }

    func currentCellBlock() throws -> ViewerCellBlock {
        guard try supportsCellAppearance() else { throw ViewerError.native("셀 범위 서식을 지원하는 Native 엔진이 필요합니다.") }
        let info = try currentInfo()
        guard let document, let selection: TextSelection = try? decodeReply(info["selection"]),
              !selection.focus.cellPath.isEmpty, let caret = try caret(at: selection.focus) else {
            throw ViewerError.native("서식을 바꿀 표의 셀에 커서를 놓아 주세요.")
        }
        return try queryCellBlock(document, page: caret.page, anchor: selection.focus, range: nil)
    }

    func cellBlock(_ original: ViewerCellBlock, range: CellGridRange) throws -> ViewerCellBlock {
        guard range.fits(rows: original.selection.rowCount, columns: original.selection.columnCount) else {
            throw ViewerError.native("시작 행·열과 끝 행·열을 표 안의 순서대로 입력해 주세요.")
        }
        return try queryCellBlock(original.document, page: original.page, anchor: original.selection.anchor, range: range)
    }

    private func queryCellBlock(_ expected: ViewerDocument, page: Int, anchor: TextPosition,
                                range: CellGridRange?) throws -> ViewerCellBlock {
        try checkCellDocument(expected)
        var fields: [String: Any] = ["fontGeneration": expected.fontGeneration, "page": page,
                                     "anchor": try encodeRequest(anchor)]
        if let range { fields["gridRange"] = try encodeRequest(range) }
        let reply = try editorRequest("tableCellSelection", fields)
        let target = reply["target"] as? [String: Any]
        let selection: ViewerCellBlock.Selection = try decodeReply(reply["selection"])
        guard reply["kind"] as? String == "tableCellSelection", reply["page"] as? Int == page,
              reply["fontGeneration"] as? UInt64 == expected.fontGeneration,
              target?["documentId"] as? UInt64 == expected.id, target?["revision"] as? UInt64 == expected.revision,
              selection.selectedCellCount > 0, selection.gridRange.fits(rows: selection.rowCount, columns: selection.columnCount)
        else { throw ViewerError.invalidReply }
        return ViewerCellBlock(document: expected, page: page, selection: selection)
    }

    func cellAppearance(_ block: ViewerCellBlock) throws -> ViewerCellAppearance {
        try checkCellDocument(block.document)
        let reply = try editorRequest("tableCellAppearance", block.targetFields())
        let target = reply["target"] as? [String: Any]
        let appearance: ViewerCellAppearance = try decodeReply(reply["appearance"])
        guard reply["kind"] as? String == "tableCellAppearance",
              target?["documentId"] as? UInt64 == block.document.id,
              target?["revision"] as? UInt64 == block.document.revision,
              appearance.selectedCellCount == block.selection.selectedCellCount else { throw ViewerError.invalidReply }
        return appearance
    }

    func formatCells(_ block: ViewerCellBlock, scope: String, properties: [String: Any]) throws -> ViewerEditorState {
        try checkCellDocument(block.document)
        if properties.isEmpty { return try editorState(committedEdit: false) }
        var fields = try block.targetFields()
        fields["properties"] = properties
        fields["borderScope"] = scope
        return try execute("formatTableCells", fields: fields)
    }

    private func checkCellDocument(_ expected: ViewerDocument) throws {
        guard document?.matchesEditingContext(expected) == true else {
            throw ViewerError.native("문서가 바뀌었습니다. 셀 서식을 다시 열어 주세요.")
        }
    }
}
