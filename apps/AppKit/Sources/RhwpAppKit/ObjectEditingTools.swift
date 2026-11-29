import Foundation
import Rhwp

extension NativeViewer {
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
        let objectItem = NSMenuItem()
        objectItem.submenu = tools
        editMenu.addItem(objectItem)

        func append(_ title: String, _ action: Selector, data: String? = nil, in menu: NSMenu) {
            let item = NSMenuItem(title: title, action: action, keyEquivalent: "")
            item.target = self
            item.representedObject = data
            menu.addItem(item)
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
