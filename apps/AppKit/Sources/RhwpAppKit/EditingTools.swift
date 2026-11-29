import Foundation
import Rhwp

struct DocumentMatch: Decodable {
    let selection: TextSelection
    let editable: Bool
}

struct DocumentMatches: Decodable {
    let matches: [DocumentMatch]
    let truncated: Bool
    let omittedContent: Bool
}

enum FindAction {
    case select
    case replace(String)
    case replaceAll(String)
}

struct FindUpdate {
    let state: ViewerEditorState
    let result: DocumentMatches
    let index: Int
    let replaced: Int?
}

extension NativeViewer {
    func findText(_ query: String) throws -> DocumentMatches {
        guard (1...256).contains(query.utf8.count) else {
            throw ViewerError.native("찾을 내용은 UTF-8 기준 1~256바이트여야 합니다.")
        }
        let response = try editorRequest("searchText", ["request": searchRequest(query)])
        guard response["kind"] as? String == "searchText" else { throw ViewerError.invalidReply }
        let result: DocumentMatches = try decodeReply(response["result"])
        guard result.matches.count <= 128 else { throw ViewerError.invalidReply }
        return result
    }

    func find(_ query: String, at requestedIndex: Int, action: FindAction) throws -> FindUpdate {
        _ = try endComposition(cancel: false)
        var result = try findText(query)
        var index = findIndex(requestedIndex, count: result.matches.count)
        var replaced: Int?
        if !result.matches.isEmpty {
            let match = result.matches[index]
            switch action {
            case .select:
                if match.editable { _ = try select(match.selection) }
            case .replace(let text):
                guard match.editable else { throw ViewerError.native("이 결과는 편집할 수 없습니다.") }
                _ = try select(match.selection)
                _ = try editorRequest("replaceRange", ["selection": encodeRequest(match.selection), "text": text])
                replaced = 1
            case .replaceAll(let text):
                guard !result.truncated else {
                    throw ViewerError.native("검색 결과가 128건을 넘었습니다. 검색어를 더 구체적으로 입력해 주세요.")
                }
                if let editable = result.matches.first(where: \.editable) {
                    _ = try select(editable.selection)
                    let response = try editorRequest("replaceAllMatches", [
                        "request": searchRequest(query), "text": text,
                    ])
                    guard let receipt = response["result"] as? [String: Any],
                          let count = receipt["replacedCount"] as? Int, count >= 0 else {
                        throw ViewerError.invalidReply
                    }
                    replaced = count
                } else {
                    replaced = 0
                }
            }
        }
        if replaced != nil {
            _ = try currentInfo()
            result = try findText(query)
            index = findIndex(index, count: result.matches.count)
        }
        return FindUpdate(state: try editorState(), result: result, index: index, replaced: replaced)
    }

    func toggleTextStyle(_ property: String) throws -> ViewerEditorState {
        let state = try endComposition(cancel: false)
        guard let selection = state.selection else {
            throw ViewerError.native("문서에 입력 위치를 놓거나 글자를 선택해 주세요.")
        }
        if property != "bold" { try requireCapability("characterDecorationFormatting") }
        let response = try editorRequest("selectionFormatting", [
            "fontGeneration": state.document.fontGeneration, "selection": encodeRequest(selection),
        ])
        guard let formatting = response["formatting"] as? [String: Any],
              let value = formatting[property] as? [String: Any] else { throw ViewerError.invalidReply }
        return try execute("formatCharacters", fields: [property: value["value"] as? Bool != true])
    }

    func exportPDF(from firstPage: Int, count: Int, to destination: URL, entireDocument: Bool = false) throws {
        let data = try pdfData(from: firstPage, count: count, entireDocument: entireDocument)
        _ = try DocumentFile.publish(data, to: destination, replacing: nil)
    }

    func pdfData(from firstPage: Int, count: Int, entireDocument: Bool) throws -> Data {
        let state = try endComposition(cancel: false)
        let document = state.document
        let capabilities = try Rhwp.sessionCapabilities()
        let whole = entireDocument && firstPage == 0 && count == document.pageCount
            && capabilities["documentPdfExport"] as? Bool == true
        let limit = (whole ? capabilities["maxDocumentPdfBytes"] : capabilities["maxLivePdfBytes"]) as? Int
            ?? 32 * 1024 * 1024
        guard firstPage >= 0, count > 0, firstPage <= document.pageCount - count,
              (whole || count <= 32) else {
            throw ViewerError.native("PDF로 저장할 수 있는 범위는 한 번에 최대 32쪽입니다.")
        }
        var fields: [String: Any] = ["fontGeneration": document.fontGeneration, "maxOutputBytes": limit]
        if !whole {
            fields["firstPage"] = firstPage
            fields["pageCount"] = count
        }
        let response = try editorRequest(whole ? "exportDocumentPdf" : "exportPdf", fields)
        guard let buffer = response["buffer"] as? UInt64 else { throw ViewerError.invalidReply }
        defer { try? Rhwp.sessionBufferRelease(buffer: buffer) }
        guard response["kind"] as? String == "exportedPdf",
              let target = response["target"] as? [String: Any],
              target["documentId"] as? UInt64 == document.id, target["revision"] as? UInt64 == document.revision,
              response["fontGeneration"] as? UInt64 == document.fontGeneration,
              response["firstPage"] as? Int == firstPage, response["pageCount"] as? Int == count,
              let length = response["byteLength"] as? Int, (1...limit).contains(length) else {
            throw ViewerError.invalidReply
        }
        let data = try Rhwp.sessionBufferCopy(buffer: buffer, byteLength: length)
        guard data.starts(with: Data("%PDF-".utf8)),
              data.suffix(32).range(of: Data("%%EOF".utf8)) != nil else { throw ViewerError.invalidReply }
        return data
    }

    private func searchRequest(_ query: String) -> [String: Any] {
        ["query": query, "caseSensitive": false, "maxMatches": 128]
    }

    private func findIndex(_ index: Int, count: Int) -> Int {
        count == 0 ? 0 : (index % count + count) % count
    }
}

#if canImport(AppKit)
import AppKit
import PDFKit
import UniformTypeIdentifiers

private final class DocumentFindSheet: NSObject {
    private let panel = NSPanel(contentRect: NSRect(x: 0, y: 0, width: 480, height: 162),
                                styleMask: [.titled], backing: .buffered, defer: false)
    private let query = NSSearchField()
    private let replacement = NSTextField()
    private let status = NSTextField(labelWithString: " ")
    private weak var viewer: ViewerWindow?
    private var index = 0
    private var activeQuery = ""
    private var pending = false

    init(viewer: ViewerWindow) {
        self.viewer = viewer
        super.init()
        panel.title = "찾기 및 바꾸기"
        panel.isReleasedWhenClosed = false
        query.placeholderString = "찾을 내용"
        query.target = self
        query.action = #selector(findFirst(_:))
        replacement.placeholderString = "바꿀 내용"

        let findRow = NSStackView(views: [
            query, button("찾기", #selector(findFirst(_:))),
            button("이전", #selector(findPrevious(_:))), button("다음", #selector(findNext(_:))),
        ])
        let replaceRow = NSStackView(views: [
            replacement, button("바꾸기", #selector(replaceCurrent(_:))),
            button("모두 바꾸기", #selector(replaceAll(_:))),
        ])
        let close = button("닫기", #selector(close(_:)))
        close.keyEquivalent = "\u{1b}"
        let actions = NSStackView(views: [status, close])
        let rows = NSStackView(views: [findRow, replaceRow, actions])
        rows.orientation = .vertical
        rows.alignment = .leading
        rows.spacing = 8
        rows.translatesAutoresizingMaskIntoConstraints = false
        guard let content = panel.contentView else { return }
        content.addSubview(rows)
        for row in [findRow, replaceRow, actions] {
            row.trailingAnchor.constraint(equalTo: rows.trailingAnchor).isActive = true
        }
        NSLayoutConstraint.activate([
            rows.leadingAnchor.constraint(equalTo: content.leadingAnchor, constant: 16),
            rows.trailingAnchor.constraint(equalTo: content.trailingAnchor, constant: -16),
            rows.topAnchor.constraint(equalTo: content.topAnchor, constant: 16),
            query.widthAnchor.constraint(greaterThanOrEqualToConstant: 170),
            replacement.widthAnchor.constraint(greaterThanOrEqualToConstant: 170),
        ])
        panel.initialFirstResponder = query
    }

    func show(on window: NSWindow) {
        window.beginSheet(panel) { [self] _ in panel.orderOut(nil) }
    }

    private func button(_ label: String, _ action: Selector) -> NSButton {
        NSButton(title: label, target: self, action: action)
    }

    @objc private func findFirst(_ sender: Any?) { submit(.select, move: 0, first: true) }
    @objc private func findPrevious(_ sender: Any?) { submit(.select, move: -1) }
    @objc private func findNext(_ sender: Any?) { submit(.select, move: 1) }
    @objc private func replaceCurrent(_ sender: Any?) { submit(.replace(replacement.stringValue)) }
    @objc private func replaceAll(_ sender: Any?) { submit(.replaceAll(replacement.stringValue)) }
    @objc private func close(_ sender: Any?) {
        if !pending { viewer?.window.endSheet(panel) }
    }

    private func submit(_ action: FindAction, move: Int = 0, first: Bool = false) {
        guard !pending, let viewer, let expected = viewer.document else { return }
        let text = query.stringValue
        let requested = first || activeQuery != text ? 0 : index + move
        pending = true
        viewer.owner.perform({ worker in
            guard worker.document?.id == expected.id, worker.document?.revision == expected.revision else {
                throw ViewerError.invalidReply
            }
            return try worker.find(text, at: requested, action: action)
        }) { [weak self] result in
            guard let self else { return }
            self.pending = false
            guard let viewer = self.viewer, viewer.document?.id == expected.id else { return }
            switch result {
            case .failure(let error):
                self.status.stringValue = error.localizedDescription
            case .success(let update):
                self.activeQuery = text
                self.index = update.index
                viewer.adoptEditor(update.state)
                let count = update.result.matches.count
                if let replaced = update.replaced {
                    self.status.stringValue = "\(replaced)곳을 바꿨습니다. 남은 결과 \(count)곳"
                } else if count == 0 {
                    self.status.stringValue = "찾은 곳이 없습니다."
                } else {
                    let editable = update.result.matches[update.index].editable
                    self.status.stringValue = "\(update.index + 1) / \(count)\(update.result.truncated ? "+" : "")곳"
                        + (editable ? "" : " · 읽기 전용")
                }
                if update.result.omittedContent { self.status.stringValue += " · 일부 내용 제외" }
            }
        }
    }
}

extension ViewerWindow {
    func installEditingTools(in editMenu: NSMenu, fileMenu: NSMenu) {
        func append(_ label: String, _ action: Selector, _ key: String, to menu: NSMenu) -> NSMenuItem {
            let item = NSMenuItem(title: label, action: action, keyEquivalent: key)
            item.target = self
            menu.addItem(item)
            return item
        }
        editMenu.addItem(.separator())
        _ = append("찾기 및 바꾸기…", #selector(findInDocument(_:)), "f", to: editMenu)
        _ = append("굵게", #selector(toggleDocumentBold(_:)), "b", to: editMenu)
        _ = append("글자 크기…", #selector(changeDocumentFontSize(_:)), "", to: editMenu)
        installObjectEditingTools(in: editMenu)
        let alignmentItem = NSMenuItem()
        let alignmentMenu = NSMenu(title: "문단 정렬")
        alignmentItem.submenu = alignmentMenu
        editMenu.addItem(alignmentItem)
        for (name, alignment) in [("왼쪽", "left"), ("가운데", "center"), ("오른쪽", "right"), ("양쪽", "justify")] {
            append(name, #selector(alignDocumentParagraph(_:)), "", to: alignmentMenu).representedObject = alignment
        }
        fileMenu.addItem(.separator())
        let pageItem = append("현재 쪽 PDF로 저장…", #selector(exportDocumentPDF(_:)), "", to: fileMenu)
        pageItem.tag = 1
        _ = append("문서 PDF로 저장…", #selector(exportDocumentPDF(_:)), "", to: fileMenu)
        _ = append("인쇄…", #selector(printDocument(_:)), "p", to: fileMenu)
    }

    @objc private func findInDocument(_ sender: Any?) {
        guard document != nil, window.attachedSheet == nil, settleComposition() else { return }
        DocumentFindSheet(viewer: self).show(on: window)
    }

    @objc private func toggleDocumentBold(_ sender: Any?) {
        guard editor?.selection != nil else { return }
        performEdit { try $0.toggleTextStyle("bold") }
    }

    @objc private func changeDocumentFontSize(_ sender: Any?) {
        guard editor?.selection != nil, window.attachedSheet == nil else { return }
        let alert = NSAlert()
        alert.messageText = "글자 크기"
        alert.informativeText = "선택한 글자의 크기를 포인트(pt)로 입력해 주세요."
        let size = NSTextField(frame: NSRect(x: 0, y: 0, width: 188, height: 26))
        size.stringValue = "10"
        alert.accessoryView = size
        alert.addButton(withTitle: "적용")
        alert.addButton(withTitle: "취소")
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertFirstButtonReturn, let self else { return }
            guard let points = Double(size.stringValue), (0.01...4096).contains(points) else {
                self.showEditorError(ViewerError.native("글자 크기는 0.01~4096 pt여야 합니다."))
                return
            }
            self.performEdit {
                _ = try $0.endComposition(cancel: false)
                return try $0.execute("formatCharacters", fields: ["fontSize": Int((points * 100).rounded())])
            }
        }
    }

    @objc private func alignDocumentParagraph(_ sender: NSMenuItem) {
        guard editor?.selection != nil, let alignment = sender.representedObject as? String else { return }
        performEdit {
            _ = try $0.endComposition(cancel: false)
            return try $0.execute("setParagraphAlignment", fields: ["alignment": alignment])
        }
    }

    @objc private func exportDocumentPDF(_ sender: NSMenuItem) {
        guard let document, let page, window.attachedSheet == nil else { return }
        let first = sender.tag == 1 ? page.index : 0
        let count = sender.tag == 1 ? 1 : document.pageCount
        let entire = sender.tag != 1
        let panel = NSSavePanel()
        panel.allowedContentTypes = [.pdf]
        panel.nameFieldStringValue = (window.representedURL?.deletingPathExtension().lastPathComponent ?? "문서") + ".pdf"
        panel.beginSheetModal(for: window) { [weak self] response in
            guard response == .OK, let self, let destination = panel.url else { return }
            self.performEdit { worker in
                guard worker.document?.id == document.id else { throw ViewerError.invalidReply }
                try worker.exportPDF(from: first, count: count, to: destination, entireDocument: entire)
                return try worker.editorState()
            }
        }
    }

    @objc private func printDocument(_ sender: Any?) {
        guard window.attachedSheet == nil, settleComposition(), let document else { return }
        owner.perform({ worker in
            guard worker.document == document else { throw ViewerError.invalidReply }
            return try worker.pdfData(from: 0, count: document.pageCount, entireDocument: true)
        }) { [weak self] result in
            guard let self, self.window.isVisible, self.window.attachedSheet == nil,
                  self.document == document else { return }
            do {
                guard let pdf = PDFDocument(data: try result.get()),
                      let operation = pdf.printOperation(for: nil, scalingMode: .pageScaleDownToFit,
                                                         autoRotate: true) else {
                    throw ViewerError.native("인쇄할 PDF를 준비할 수 없습니다.")
                }
                operation.runModal(for: self.window, delegate: nil, didRun: nil, contextInfo: nil)
            } catch {
                self.showEditorError(error)
            }
        }
    }
}
#endif
