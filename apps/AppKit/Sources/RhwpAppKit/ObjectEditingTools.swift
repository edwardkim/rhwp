import Foundation
import Rhwp

struct DocumentObjectAddress: Codable, Equatable {
    let section, paragraph, control: UInt32
}

struct ViewerTableProperties {
    struct Table: Decodable {
        struct Properties: Decodable, Equatable {
            let tableWidth, tableHeight: UInt32
            var cellSpacing, paddingLeft, paddingRight, paddingTop, paddingBottom: Int16
            var outerLeft, outerRight, outerTop, outerBottom: Int16
            var pageBreak: UInt8
            var repeatHeader: Bool

            static let measurements: [(key: String, title: String, path: WritableKeyPath<Self, Int16>)] = [
                ("cellSpacing", "셀 간격", \.cellSpacing),
                ("paddingLeft", "셀 안쪽 왼쪽", \.paddingLeft), ("paddingRight", "셀 안쪽 오른쪽", \.paddingRight),
                ("paddingTop", "셀 안쪽 위", \.paddingTop), ("paddingBottom", "셀 안쪽 아래", \.paddingBottom),
                ("outerLeft", "표 바깥 왼쪽", \.outerLeft), ("outerRight", "표 바깥 오른쪽", \.outerRight),
                ("outerTop", "표 바깥 위", \.outerTop), ("outerBottom", "표 바깥 아래", \.outerBottom),
            ]
        }
        let address: DocumentObjectAddress
        let editable, canResize: Bool
        let canDelete: Bool?
        let rowCount, columnCount: Int
        let properties: Properties
    }
    let document: ViewerDocument
    let table: Table
    let selection: TextSelection
}

extension NativeViewer {
    func currentTableProperties() throws -> ViewerTableProperties {
        try requireCapability("tableObjectProperties")
        let info = try currentInfo()
        let selection: TextSelection? = try? decodeReply(info["selection"])
        guard let document, let selection else { throw ViewerError.native("표의 셀을 클릭해 주세요.") }
        let focus = selection.focus
        guard focus.cellPath.count == 1,
              let cell = focus.cellPath.first, let page = try caret(at: focus)?.page else {
            throw ViewerError.native("속성을 볼 표의 셀에 커서를 놓아 주세요.")
        }
        let reply = try editorRequest("tableObject", ["page": page, "position": encodeRequest(focus)])
        let table: ViewerTableProperties.Table = try decodeReply(reply["table"])
        let target = reply["target"] as? [String: Any]
        guard reply["kind"] as? String == "tableObject", reply["page"] as? Int == page,
              target?["documentId"] as? UInt64 == document.id,
              target?["revision"] as? UInt64 == document.revision,
              table.address == .init(section: focus.section, paragraph: focus.paragraph, control: cell.control)
        else { throw ViewerError.invalidReply }
        return ViewerTableProperties(document: document, table: table, selection: selection)
    }

    func applyTableProperties(_ original: ViewerTableProperties, properties: ViewerTableProperties.Table.Properties) throws
        -> ViewerEditorState {
        let current = try checkedTable(original)
        guard current.table.editable else { throw ViewerError.native("이 표의 속성은 읽기 전용입니다.") }
        let before = current.table.properties
        var changes: [String: Any] = [:]
        for (key, title, path) in ViewerTableProperties.Table.Properties.measurements {
            let value = properties[keyPath: path]
            if value == before[keyPath: path] { continue }
            guard value >= 0 else { throw ViewerError.native("\(title)은 0 이상이어야 합니다.") }
            changes[key] = Int(value)
        }
        if properties.pageBreak != before.pageBreak {
            guard properties.pageBreak <= 2 else { throw ViewerError.native("쪽 나눔 방식을 선택해 주세요.") }
            changes["pageBreak"] = Int(properties.pageBreak)
        }
        if properties.repeatHeader != before.repeatHeader { changes["repeatHeader"] = properties.repeatHeader }
        if changes.isEmpty { return try editorState(committedEdit: false) }
        return try editTable(current, command: "setTableObjectProperties", fields: ["properties": changes])
    }

    func resizeTable(_ original: ViewerTableProperties, width: Int, height: Int) throws -> ViewerEditorState {
        let current = try checkedTable(original)
        guard current.table.canResize else { throw ViewerError.native("이 표의 크기는 읽기 전용입니다.") }
        let size = current.table.properties
        if width == Int(size.tableWidth), height == Int(size.tableHeight) { return try editorState(committedEdit: false) }
        let range = 1...Int(Int32.max)
        guard range.contains(width), range.contains(height) else { throw ViewerError.native("표 크기를 양수로 입력해 주세요.") }
        return try editTable(current, command: "resizeTableObject", fields: ["width": width, "height": height])
    }

    func deleteCurrentTable() throws -> ViewerEditorState {
        try requireCapability("deleteTableAndPictureObjects")
        let current = try currentTableProperties()
        guard current.table.canDelete == true else { throw ViewerError.native("이 표는 삭제할 수 없습니다.") }
        return try execute("deleteTableObject", fields: ["position": encodeRequest(current.selection.focus)])
    }

    private func checkedTable(_ original: ViewerTableProperties) throws -> ViewerTableProperties {
        let current = try currentTableProperties()
        guard current.document.matchesEditingContext(original.document),
              current.table.address == original.table.address else {
            throw ViewerError.native("표나 문서가 바뀌었습니다. 표 속성을 다시 열어 주세요.")
        }
        return current
    }

    private func editTable(_ current: ViewerTableProperties, command: String, fields: [String: Any]) throws -> ViewerEditorState {
        var fields = fields
        fields["table"] = try encodeRequest(current.table.address)
        let selection = current.selection
        if selection.anchor == selection.focus { return try execute(command, fields: fields) }
        // The command requires a caret in the table. These properties do not
        // alter the selected text positions, so restore the user's range.
        let previous = try encodeRequest(selection)
        let caret = TextSelection(anchor: selection.focus, focus: selection.focus)
        _ = try editorRequest("setSelection", ["selection": encodeRequest(caret)])
        let edited: ViewerEditorState
        do {
            edited = try execute(command, fields: fields)
        } catch {
            _ = try? editorRequest("setSelection", ["selection": previous])
            throw error
        }
        _ = try editorRequest("setSelection", ["selection": previous])
        return try editorState(committedEdit: edited.committedEdit)
    }

    func requireCapability(_ capability: String) throws {
        guard try Rhwp.sessionCapabilities()[capability] as? Bool == true else {
            throw ViewerError.native("이 기능을 지원하는 Native 라이브러리가 필요합니다.")
        }
    }

    func advancedCommand(_ capability: String, _ command: String, fields: [String: Any] = [:]) throws
        -> ViewerEditorState {
        try requireCapability(capability)
        _ = try endComposition(cancel: false)
        return try execute(command, fields: fields)
    }

    func editTableGrid(_ action: [String: Any]) throws -> ViewerEditorState {
        try requireCapability("tableGridEditing")
        let state = try endComposition(cancel: false)
        guard let selection = state.selection, selection.focus.cellPath.count == 1 else {
            throw ViewerError.native("편집할 표의 셀에 커서를 놓아 주세요.")
        }
        return try execute("editTableGrid", fields: ["selection": encodeRequest(selection), "action": action])
    }

    func insertPicture(from url: URL) throws -> ViewerEditorState {
        try requireCapability("insertPicture")
        _ = try endComposition(cancel: false)
        let limit = try Rhwp.sessionCapabilities()["maxPictureBytes"] as? Int ?? 16 * 1024 * 1024
        let file = try DocumentFile.read(url, limit: limit)
        _ = try submitHostPayload("workerInsertPicture", data: file.bytes)
        return try editorState()
    }
}

#if canImport(AppKit)
import AppKit
import UniformTypeIdentifiers

extension ViewerWindow {
    func installObjectEditingTools(in editMenu: NSMenu) {
        let tools = NSMenu(title: "표 및 개체")
        let objectItem = NSMenuItem(title: tools.title, action: nil, keyEquivalent: "")
        objectItem.submenu = tools
        editMenu.addItem(objectItem)

        func append(_ title: String, _ action: Selector, data: String? = nil, in menu: NSMenu) {
            let item = NSMenuItem(title: title, action: action, keyEquivalent: "")
            item.target = self
            item.representedObject = data
            menu.addItem(item)
        }

        append("표 속성…", #selector(showTableProperties(_:)), in: tools)
        if (try? owner.performAndWait({ try $0.supportsCellAppearance() })) == true {
            append("셀 테두리와 배경…", #selector(showCellAppearance(_:)), in: tools)
        }
        append("표 크기 조절…", #selector(showTableSize(_:)), in: tools)
        if (try? owner.performAndWait({ try $0.requireCapability("deleteTableAndPictureObjects") })) != nil {
            append("표 삭제", #selector(deleteSelectedTable(_:)), in: tools)
        }
        append("표 삽입…", #selector(insertDocumentTable(_:)), in: tools)
        for (title, operation) in [
            ("위에 행 추가", "insertRowAbove"), ("아래에 행 추가", "insertRowBelow"),
            ("왼쪽에 열 추가", "insertColumnLeft"), ("오른쪽에 열 추가", "insertColumnRight"),
            ("행 삭제", "deleteRow"), ("열 삭제", "deleteColumn"), ("셀 병합 해제", "unmerge"),
        ] {
            append(title, #selector(changeDocumentTable(_:)), data: operation, in: tools)
        }
        append("셀 나누기…", #selector(splitDocumentTableCell(_:)), in: tools)
        tools.addItem(.separator())
        append("그림 삽입…", #selector(insertDocumentPicture(_:)), in: tools)
        append("수식 삽입…", #selector(insertDocumentEquation(_:)), in: tools)

        for (title, property) in [("기울임", "italic"), ("밑줄", "underline"), ("취소선", "strikethrough")] {
            append(title, #selector(toggleDocumentDecoration(_:)), data: property, in: editMenu)
        }
        append("글꼴…", #selector(changeDocumentFont(_:)), in: editMenu)
        append("글자색…", #selector(changeDocumentTextColor(_:)), in: editMenu)
    }

    @objc func deleteSelectedTable(_ sender: Any?) {
        guard window.attachedSheet == nil, settleComposition() else { return }
        performEdit(followCaret: false) { try $0.deleteCurrentTable() }
    }

    @objc func showTableProperties(_ sender: Any?) {
        showTableSheet(resize: false)
    }

    @objc private func showTableSize(_ sender: Any?) {
        showTableSheet(resize: true)
    }

    private func showTableSheet(resize: Bool) {
        guard window.attachedSheet == nil, settleComposition() else { return }
        do {
            let original = try owner.performAndWait { try $0.currentTableProperties() }
            let table = original.table
            let editable = resize ? table.canResize : table.editable
            let alert = NSAlert()
            alert.messageText = resize ? "표 크기 조절" : "표 속성"
            alert.informativeText = "\(table.rowCount)행 × \(table.columnCount)열" + (editable ? "" : " · 읽기 전용")
            let grid = NSGridView()
            grid.columnSpacing = 12
            grid.rowSpacing = 6
            func field(_ label: String, units: Int) -> NSTextField {
                let text = NSTextField(string: DocumentMeasurement.display(units))
                text.setAccessibilityLabel(label + " (mm)")
                text.isEnabled = editable
                text.widthAnchor.constraint(equalToConstant: 104).isActive = true
                grid.addRow(with: [NSTextField(labelWithString: label + " (mm)"), text])
                return text
            }
            let apply: () throws -> Void
            if resize {
                let before = table.properties
                let w = field("너비", units: Int(before.tableWidth))
                let h = field("높이", units: Int(before.tableHeight))
                apply = { [weak self] in
                    let range = 1...Int(Int32.max)
                    guard let width = DocumentMeasurement.read(w.stringValue, original: Int(before.tableWidth), range: range),
                          let height = DocumentMeasurement.read(h.stringValue, original: Int(before.tableHeight), range: range),
                          width > 0, height > 0 else { throw ViewerError.native("표 너비와 높이를 양수(mm)로 입력해 주세요.") }
                    self?.performEdit { try $0.resizeTable(original, width: width, height: height) }
                }
            } else {
                let pageBreak = NSPopUpButton(frame: .zero, pullsDown: false)
                pageBreak.addItems(withTitles: ["나누지 않음", "셀 단위로 나눔", "글줄 단위로 나눔"])
                pageBreak.selectItem(at: Int(table.properties.pageBreak) < pageBreak.numberOfItems ? Int(table.properties.pageBreak) : -1)
                pageBreak.setAccessibilityLabel("쪽 경계에서")
                pageBreak.isEnabled = editable
                grid.addRow(with: [NSTextField(labelWithString: "쪽 경계에서"), pageBreak])
                let header = NSButton(checkboxWithTitle: "제목 줄 반복", target: nil, action: nil)
                header.state = table.properties.repeatHeader ? .on : .off
                header.isEnabled = editable
                grid.addRow(with: [NSGridCell.emptyContentView, header])
                let measurements = ViewerTableProperties.Table.Properties.measurements
                let boxes = measurements.map { field($0.title, units: Int(table.properties[keyPath: $0.path])) }
                apply = { [weak self] in
                    var properties = table.properties
                    if let mode = UInt8(exactly: pageBreak.indexOfSelectedItem) { properties.pageBreak = mode }
                    properties.repeatHeader = header.state == .on
                    for (field, box) in zip(measurements, boxes) {
                        guard let value = DocumentMeasurement.read(box.stringValue, original: Int(properties[keyPath: field.path]),
                                                                   range: 0...Int(Int16.max)) else {
                            throw ViewerError.native("\(field.title)에 허용 범위 안의 숫자(mm)를 입력해 주세요.")
                        }
                        properties[keyPath: field.path] = Int16(value)
                    }
                    let requested = properties
                    self?.performEdit { try $0.applyTableProperties(original, properties: requested) }
                }
            }
            grid.frame = NSRect(origin: .zero, size: grid.fittingSize)
            alert.accessoryView = grid
            alert.addButton(withTitle: editable ? "적용" : "닫기")
            if editable { alert.addButton(withTitle: "취소") }
            alert.beginSheetModal(for: window) { [weak self] response in
                guard editable, response == .alertFirstButtonReturn else { return }
                do { try apply() } catch { self?.showEditorError(error) }
            }
        } catch { showEditorError(error) }
    }

    @objc private func insertDocumentTable(_ sender: Any?) {
        requestTableDimensions(title: "표 삽입", example: "2 × 3") { [weak self] rows, columns in
            self?.performEdit {
                try $0.advancedCommand("createTable", "createTable", fields: ["rows": rows, "columns": columns])
            }
        }
    }

    @objc private func splitDocumentTableCell(_ sender: Any?) {
        requestTableDimensions(title: "셀 나누기", example: "1 × 2") { [weak self] rows, columns in
            self?.performEdit { try $0.editTableGrid(["kind": "split", "rows": rows, "columns": columns,
                                                     "equalRowHeight": false, "mergeFirst": false]) }
        }
    }

    @objc private func changeDocumentTable(_ sender: NSMenuItem) {
        guard let operation = sender.representedObject as? String else { return }
        performEdit { try $0.editTableGrid(["kind": operation]) }
    }

    @objc private func insertDocumentPicture(_ sender: Any?) {
        guard let document, editor?.selection != nil, window.attachedSheet == nil, settleComposition() else { return }
        let panel = NSOpenPanel()
        panel.allowedContentTypes = [.png, .jpeg]
        panel.beginSheetModal(for: window) { [weak self] response in
            guard response == .OK, let self, let url = panel.url, self.document?.id == document.id else { return }
            self.performEdit { try $0.insertPicture(from: url) }
        }
    }

    @objc private func insertDocumentEquation(_ sender: Any?) {
        requestInput(title: "수식 삽입", explanation: "한글 수식 문법으로 수식을 입력해 주세요.",
                     example: "x^2 + y^2") { [weak self] script in
            self?.performEdit {
                try $0.advancedCommand("insertEquation", "insertEquation", fields: ["script": script])
            }
        }
    }

    @objc private func toggleDocumentDecoration(_ sender: NSMenuItem) {
        guard let property = sender.representedObject as? String else { return }
        performEdit { try $0.toggleTextStyle(property) }
    }

    @objc private func changeDocumentFont(_ sender: Any?) {
        requestInput(title: "글꼴", explanation: "시스템에 설치된 글꼴 이름을 입력해 주세요.",
                     example: "Noto Sans CJK KR") { [weak self] name in
            self?.performEdit {
                try $0.advancedCommand("characterFontColorFormatting", "formatCharacters", fields: ["fontName": name])
            }
        }
    }

    @objc private func changeDocumentTextColor(_ sender: Any?) {
        requestInput(title: "글자색", explanation: "#RRGGBB 형식으로 글자색을 입력해 주세요.",
                     example: "#204060") { [weak self] color in
            self?.performEdit {
                try $0.advancedCommand("characterFontColorFormatting", "formatCharacters", fields: ["textColor": color])
            }
        }
    }

    private func requestTableDimensions(title: String, example: String, completion: @escaping (Int, Int) -> Void) {
        requestInput(title: title, explanation: "행 × 열을 입력해 주세요.", example: example) { [weak self] value in
            let fields = value.lowercased().replacingOccurrences(of: "x", with: "×").split(separator: "×")
            guard fields.count == 2,
                  let rows = Int(fields[0].trimmingCharacters(in: .whitespaces)),
                  let columns = Int(fields[1].trimmingCharacters(in: .whitespaces)),
                  (1...256).contains(rows), (1...256).contains(columns), rows * columns <= 4096 else {
                self?.showEditorError(ViewerError.native("행과 열은 각각 1~256이며 전체 셀 수는 4,096개 이하여야 합니다."))
                return
            }
            completion(rows, columns)
        }
    }

    private func requestInput(title: String, explanation: String, example: String,
                              completion: @escaping (String) -> Void) {
        guard let document, editor?.selection != nil, window.attachedSheet == nil, settleComposition() else { return }
        let alert = NSAlert()
        alert.messageText = title
        alert.informativeText = explanation
        let field = NSTextField(frame: NSRect(x: 0, y: 0, width: 250, height: 26))
        field.stringValue = example
        alert.accessoryView = field
        alert.addButton(withTitle: "적용")
        alert.addButton(withTitle: "취소")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertFirstButtonReturn, self?.document?.id == document.id else { return }
            completion(field.stringValue.trimmingCharacters(in: .whitespacesAndNewlines))
        }
    }
}
#endif
