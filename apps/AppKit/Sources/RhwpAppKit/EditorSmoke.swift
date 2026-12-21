import Foundation
import Rhwp

private struct SmokeTextNode: Decodable {
    let role: String
    let text: String
    let start: TextPosition
    let end: TextPosition
}

func runEditorSmoke(_ viewer: NativeViewer, fixture: URL) throws {
    _ = try viewer.open(fixture)

    func snapshot() throws -> [SmokeTextNode] {
        let reply = try viewer.editorRequest("accessibility", ["request": ["maxNodes": 128]])
        guard let snapshot = reply["snapshot"] as? [String: Any], snapshot["truncated"] as? Bool == false else {
            throw ViewerError.invalidReply
        }
        return try decodeReply(snapshot["nodes"])
    }

    let nodes = try snapshot()
    guard let title = nodes.first(where: { $0.role == "bodyParagraph" && !$0.text.isEmpty }),
          let nameLabel = nodes.firstIndex(where: { $0.text.replacingOccurrences(of: " ", with: "") == "성명" }),
          nameLabel + 1 < nodes.count else { throw ViewerError.invalidReply }
    let name = nodes[nameLabel + 1]
    guard name.start.cellPath.count == 2, let titleCaret = try viewer.caret(at: title.start),
          let nameCaret = try viewer.caret(at: name.start) else { throw ViewerError.invalidReply }

    func hit(_ caret: EditorCaret, expected: TextPosition) throws -> TextPosition {
        let point = CGPoint(x: caret.x + 0.5, y: caret.y + caret.height / 2)
        let actual = try viewer.hitPosition(page: caret.page, point: point)
        guard actual.sharesParagraph(with: expected) else { throw ViewerError.invalidReply }
        return actual
    }

    let bodyFocus = try hit(titleCaret, expected: title.start)
    _ = try viewer.select(TextSelection(anchor: bodyFocus, focus: bodyFocus))
    let body = try viewer.replaceText("나")
    guard body.input?.text != title.text, body.canUndo else { throw ViewerError.invalidReply }
    let deletion = try viewer.execute("deleteBackward")
    guard deletion.input?.text == title.text else { throw ViewerError.invalidReply }

    let cellFocus = try hit(nameCaret, expected: name.start)
    _ = try viewer.select(TextSelection(anchor: cellFocus, focus: cellFocus))
    let missing = NSRange(location: NSNotFound, length: 0)

    func mark(_ text: String) throws -> ViewerEditorState {
        let input = try viewer.inputContext()
        guard let edit = input.mark(text, selectedRange: NSRange(location: text.utf16.count, length: 0),
                                    replacementRange: missing) else { throw ViewerError.invalidReply }
        return try viewer.applyInput(input, edit: edit)
    }

    let preview = try mark("ㅎ")
    guard preview.input?.marked?.length == 1 else { throw ViewerError.invalidReply }
    let cancelled = try viewer.endComposition(cancel: true)
    guard cancelled.input?.marked == nil, cancelled.input?.text == name.text else { throw ViewerError.invalidReply }
    _ = try mark("ㅎ")
    let continued = try mark("하")
    guard continued.input?.text.contains("하") == true else { throw ViewerError.invalidReply }
    let input = try viewer.inputContext()
    guard let edit = input.commit("한", replacementRange: missing) else { throw ViewerError.invalidReply }
    let committed = try viewer.applyInput(input, edit: edit)
    guard committed.input?.marked == nil, committed.canUndo, committed.document.isDirty,
          committed.input?.text.contains("한") == true else { throw ViewerError.invalidReply }
    let undone = try viewer.history(false)
    guard undone.input?.text == name.text, undone.canRedo else { throw ViewerError.invalidReply }
    let redone = try viewer.history(true)
    guard redone.input?.text == committed.input?.text else { throw ViewerError.invalidReply }

    let directory = FileManager.default.temporaryDirectory.appendingPathComponent("rhwp-edit-\(UUID())", isDirectory: true)
    try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: false,
                                            attributes: [.posixPermissions: 0o700])
    defer { try? FileManager.default.removeItem(at: directory) }
    let hwp = directory.appendingPathComponent("edited.hwp")
    let hwpx = directory.appendingPathComponent("edited.hwpx")
    let expected = try snapshot().map(\.text)
    for destination in [hwp, hwpx] {
        for _ in 0..<2 {
            let saved = try viewer.save(to: destination)
            guard !saved.document.isDirty else { throw ViewerError.invalidReply }
            let reopened = try viewer.open(destination)
            let actual = try snapshot().map(\.text)
            guard !reopened.isDirty, actual == expected else { throw ViewerError.invalidReply }
        }
    }
    _ = try viewer.select(TextSelection(anchor: name.start, focus: name.end))
    _ = try viewer.replaceText("글")
    let external = Data("외부 변경".utf8)
    try external.write(to: hwpx)
    do {
        _ = try viewer.save(to: hwpx)
        throw ViewerError.invalidReply
    } catch ViewerError.destinationChanged {
        let retained = try DocumentFile.read(hwpx)
        guard retained.bytes == external, viewer.document?.isDirty == true else { throw ViewerError.invalidReply }
    }
    let retry = try viewer.save(to: directory.appendingPathComponent("recovered.hwpx"))
    guard !retry.document.isDirty else { throw ViewerError.invalidReply }
    print("AppKit editor passed: body and nested cell hit test, Korean IME cancel/commit, undo/redo, HWP/HWPX round trip, external change guard")
    try runEditingToolsSmoke(viewer, fixture: fixture, directory: directory)
    try runObjectEditingSmoke(viewer, directory: directory)
    try runRecoverySmoke(viewer, fixture: fixture)
    try runAccessibilitySmoke(viewer, fixture: fixture)
}

private func runEditingToolsSmoke(_ viewer: NativeViewer, fixture: URL, directory: URL) throws {
    _ = try viewer.open(fixture)
    let query = "생년월일"
    let found = try viewer.find(query, at: 1, action: .select)
    guard found.result.matches.count == 2, found.result.matches.allSatisfy(\.editable), found.index == 1,
          found.state.selection == found.result.matches[1].selection,
          found.state.selection?.anchor.cellPath.count == 2 else { throw ViewerError.invalidReply }

    _ = try viewer.toggleTextStyle("bold")
    _ = try viewer.execute("formatCharacters", fields: ["fontSize": 1500])
    let aligned = try viewer.execute("setParagraphAlignment", fields: ["alignment": "right"])
    guard let selection = aligned.selection else { throw ViewerError.invalidReply }
    let receipt = try viewer.editorRequest("selectionFormatting", [
        "fontGeneration": aligned.document.fontGeneration, "selection": encodeRequest(selection),
    ])
    guard let formatting = receipt["formatting"] as? [String: Any],
          formatting["alignment"] as? String == "right",
          (formatting["fontSize"] as? [String: Any])?["value"] as? Int == 1500 else {
        throw ViewerError.invalidReply
    }
    let renamed = try viewer.find(query, at: 1, action: .replace("출생일"))
    guard renamed.replaced == 1, renamed.result.matches.count == 1 else { throw ViewerError.invalidReply }
    let replaced = try viewer.find(query, at: 0, action: .replaceAll("기준일"))
    guard replaced.replaced == 1, replaced.result.matches.isEmpty else { throw ViewerError.invalidReply }

    let pdf = directory.appendingPathComponent("live.pdf")
    try viewer.exportPDF(from: 0, count: 1, to: pdf)
    let original = try Data(contentsOf: pdf)
    do {
        try viewer.exportPDF(from: 0, count: 1, to: pdf)
        throw ViewerError.invalidReply
    } catch let error as CocoaError where error.code == .fileWriteFileExists {
        guard try Data(contentsOf: pdf) == original else { throw ViewerError.invalidReply }
    }
    let document = directory.appendingPathComponent("tools.hwpx")
    _ = try viewer.save(to: document)
    _ = try viewer.open(document)
    let one = try viewer.findText("출생일")
    let all = try viewer.findText("기준일")
    guard one.matches.count == 1, all.matches.count == 1 else { throw ViewerError.invalidReply }
    print("AppKit editing tools passed: nested find and replace, formatting, live PDF and overwrite protection, save and reopen")
}

private func runObjectEditingSmoke(_ viewer: NativeViewer, directory: URL) throws {
    let capabilities = try Rhwp.sessionCapabilities()
    func startBlankDocument() throws -> ViewerEditorState {
        guard let previous = viewer.document else { throw ViewerError.invalidReply }
        _ = try viewer.submit(["op": "new", "replace": previous.target])
        let start = TextPosition(section: 0, paragraph: 0, scalarOffset: 0, cellPath: [])
        return try viewer.select(TextSelection(anchor: start, focus: start))
    }

    if capabilities["tableObjectProperties"] as? Bool == true, capabilities["createTable"] as? Bool == true {
        _ = try startBlankDocument()
        let table = try viewer.advancedCommand("createTable", "createTable", fields: ["rows": 2, "columns": 2])
        guard let anchor = table.selection?.focus else { throw ViewerError.invalidReply }
        _ = try viewer.replaceText("표😀")
        var end = anchor
        end.scalarOffset += 2
        let selected = TextSelection(anchor: anchor, focus: end)
        _ = try viewer.select(selected)
        let original = try viewer.currentTableProperties()
        var properties = original.table.properties
        properties.cellSpacing = 240
        properties.paddingLeft = 110
        properties.paddingRight = 120
        properties.paddingTop = 130
        properties.paddingBottom = 140
        properties.outerLeft = 150
        properties.outerRight = 160
        properties.outerTop = 170
        properties.outerBottom = 180
        properties.pageBreak = 2
        properties.repeatHeader.toggle()
        let saved = try viewer.applyTableProperties(original, properties: properties)
        guard saved.selection == selected, saved.document.revision == original.document.revision + 1 else { throw ViewerError.invalidReply }
        do {
            _ = try viewer.applyTableProperties(original, properties: properties)
            throw ViewerError.invalidReply
        } catch ViewerError.native(_) {}
        let after = try viewer.currentTableProperties()
        guard try viewer.applyTableProperties(after, properties: properties).committedEdit == false else { throw ViewerError.invalidReply }
        var width = after.table.properties.tableWidth
        var height = after.table.properties.tableHeight
        if after.table.canResize {
            width += 720
            height += 720
            let resized = try viewer.resizeTable(after, width: Int(width), height: Int(height))
            guard resized.selection == selected, resized.document.revision == saved.document.revision + 1 else { throw ViewerError.invalidReply }
        }
        for ext in ["hwp", "hwpx"] {
            let path = directory.appendingPathComponent("table-properties.\(ext)")
            _ = try viewer.save(to: path)
            _ = try viewer.open(path)
            _ = try viewer.select(TextSelection(anchor: anchor, focus: anchor))
            let reopened = try viewer.currentTableProperties().table
            guard reopened.properties.pageBreak == properties.pageBreak, reopened.properties.repeatHeader == properties.repeatHeader,
                  ViewerTableProperties.Table.Properties.measurements.allSatisfy({ reopened.properties[keyPath: $0.path] == properties[keyPath: $0.path] }),
                  reopened.properties.tableWidth == width, reopened.properties.tableHeight == height,
                  reopened.address == original.table.address else { throw ViewerError.invalidReply }
        }
        if capabilities["deleteTableAndPictureObjects"] as? Bool == true {
            let before = try viewer.currentTableProperties()
            guard before.table.canDelete == true else { throw ViewerError.invalidReply }
            let deleted = try viewer.deleteCurrentTable()
            guard deleted.document.revision == before.document.revision + 1,
                  deleted.selection?.focus.cellPath.isEmpty == true else { throw ViewerError.invalidReply }
            _ = try viewer.history(false)
            _ = try viewer.select(TextSelection(anchor: anchor, focus: anchor))
            guard try viewer.currentTableProperties().table.address == before.table.address else { throw ViewerError.invalidReply }
            print("AppKit table deletion and undo restored the selected table")
        }
        print("AppKit table properties: HWP and HWPX margins, spacing, page break, header and dimensions (resizable: \(after.table.canResize))")
    }

    if capabilities["pictureObjectProperties"] as? Bool == true, capabilities["insertPicture"] as? Bool == true {
        _ = try startBlankDocument()
        try runPicturePropertySmoke(viewer, directory: directory)
    }

    guard ["createTable", "tableGridEditing", "insertPicture", "insertEquation",
           "characterDecorationFormatting", "documentPdfExport"].allSatisfy({
        capabilities[$0] as? Bool == true
    }) else { return }

    _ = try startBlankDocument()
    let table = try viewer.advancedCommand("createTable", "createTable", fields: ["rows": 2, "columns": 2])
    guard let cell = table.selection?.focus, cell.cellPath.count == 1 else { throw ViewerError.invalidReply }
    let changed = try viewer.editTableGrid(["kind": "insertRowBelow"])
    guard let anchor = changed.selection?.focus else { throw ViewerError.invalidReply }
    let queried = try viewer.editorRequest("tableCellSelection", [
        "page": 0, "fontGeneration": changed.document.fontGeneration, "anchor": encodeRequest(anchor),
    ])
    guard let grid = queried["selection"] as? [String: Any], grid["rowCount"] as? Int == 3,
          grid["columnCount"] as? Int == 2 else { throw ViewerError.invalidReply }
    _ = try viewer.save(to: directory.appendingPathComponent("table.hwpx"))

    _ = try startBlankDocument()
    let equation = try viewer.advancedCommand("insertEquation", "insertEquation", fields: ["script": "x^2 + y^2"])
    guard equation.document.isDirty else { throw ViewerError.invalidReply }
    _ = try viewer.save(to: directory.appendingPathComponent("equation.hwp"))

    _ = try startBlankDocument()
    guard let png = Data(base64Encoded:
        "iVBORw0KGgoAAAANSUhEUgAAAAQAAAACCAIAAADwyuo0AAAAEklEQVR42mN86KbMAANMDEgAAB/8AU6Xru/FAAAAAElFTkSuQmCC"
    ) else { throw ViewerError.invalidReply }
    let image = directory.appendingPathComponent("picture.png")
    try png.write(to: image)
    let picture = try viewer.insertPicture(from: image)
    guard picture.document.isDirty else { throw ViewerError.invalidReply }
    _ = try viewer.save(to: directory.appendingPathComponent("picture.hwpx"))
    try viewer.exportPDF(from: 0, count: picture.document.pageCount,
                         to: directory.appendingPathComponent("document.pdf"), entireDocument: true)
    print("AppKit object editing passed: table and row insertion, equation and picture insertion, whole-document PDF")
}


func runPicturePropertySmoke(_ viewer: NativeViewer, directory: URL) throws {
    let image = directory.appendingPathComponent("property-picture.png")
    let png = Data(base64Encoded: "iVBORw0KGgoAAAANSUhEUgAAAAQAAAACCAIAAADwyuo0AAAAEklEQVR42mN86KbMAANMDEgAAB/8AU6Xru/FAAAAAElFTkSuQmCC")!
    try png.write(to: image)
    // Split a body paragraph around the image so the picture's owning
    // paragraph has no document-start controls.
    _ = try viewer.replaceText("앞뒤")
    let insertion = TextPosition(section: 0, paragraph: 0, scalarOffset: 1, cellPath: [])
    _ = try viewer.select(TextSelection(anchor: insertion, focus: insertion))
    _ = try viewer.insertPicture(from: image)
    let baseline = directory.appendingPathComponent("picture-original.hwpx")
    _ = try viewer.save(to: baseline)
    _ = try viewer.open(baseline)
    func pictureAtCenter() throws -> ViewerPictureProperties {
        guard let document = viewer.document else { throw ViewerError.invalidReply }
        let page = try viewer.page(0, document: document)
        for paragraph: UInt32 in 0...2 {
            let address = DocumentObjectAddress(section: 0, paragraph: paragraph, control: 0)
            let reply = try? viewer.editorRequest("pictureObject", ["page": 0, "address": encodeRequest(address)])
            if let value: ViewerPictureProperties.Picture = try? decodeReply(reply?["picture"]) {
                let center = CGPoint(x: value.bounds.rect.midX, y: value.bounds.rect.midY)
                guard case let .picture(actual)? = try viewer.contextObject(at: center, on: page),
                      actual.picture.address == address else { throw ViewerError.invalidReply }
                return actual
            }
        }
        throw ViewerError.invalidReply
    }
    let context = try pictureAtCenter()
    guard try viewer.contextObject(at: .zero, on: context.page) == nil else { throw ViewerError.invalidReply }
    guard let originalSize = context.picture.properties.originalSize(limit: context.limit) else { throw ViewerError.invalidReply }
    let ratio = PictureAspectRatio(width: Int(context.picture.properties.width), height: Int(context.picture.properties.height))
    guard let scaledHeight = ratio.matching(7200, editingWidth: true, limit: context.limit), scaledHeight == 3600,
          ratio.matching(scaledHeight, editingWidth: false, limit: context.limit) == 7200,
          ratio.matching(context.limit, editingWidth: false, limit: context.limit) == nil else { throw ViewerError.invalidReply }
    let changed = try viewer.resizePicture(context, width: 7200, height: scaledHeight)
    guard changed.document.revision == context.page.document.revision + 1 else { throw ViewerError.invalidReply }
    do {
        _ = try viewer.resizePicture(context, width: 100, height: 100)
        throw ViewerError.invalidReply
    } catch ViewerError.native(_) {}
    for ext in ["hwp", "hwpx"] {
        let path = directory.appendingPathComponent("picture-properties.\(ext)")
        _ = try viewer.save(to: path)
        _ = try viewer.open(path)
        let picture = try pictureAtCenter().picture
        guard picture.properties.width == 7200, picture.properties.height == 3600 else { throw ViewerError.invalidReply }
    }
    let resized = try pictureAtCenter()
    guard let reset = resized.picture.properties.originalSize(limit: resized.limit),
          reset == originalSize else { throw ViewerError.invalidReply }
    _ = try viewer.resizePicture(resized, width: reset.width, height: reset.height)
    for ext in ["hwp", "hwpx"] {
        let path = directory.appendingPathComponent("picture-reset.\(ext)")
        _ = try viewer.save(to: path)
        _ = try viewer.open(path)
        let size = try pictureAtCenter().picture.properties
        guard size.width == reset.width, size.height == reset.height else { throw ViewerError.invalidReply }
    }
    let finalPicture = try pictureAtCenter()
    if finalPicture.canExportOriginal {
        let file = try viewer.originalPicture(finalPicture)
        guard file.fileExtension == "png", file.bytes == png else { throw ViewerError.invalidReply }
        let destination = directory.appendingPathComponent("extracted.png")
        try viewer.saveOriginalPicture(file, from: finalPicture, to: destination)
        try Data().write(to: destination)
        try viewer.saveOriginalPicture(file, from: finalPicture, to: destination)
        guard try Data(contentsOf: destination) == png else { throw ViewerError.invalidReply }
        print("AppKit original picture export and confirmed overwrite preserved the exact PNG")
    }
    if finalPicture.supportsDeletion {
        let deleted = try viewer.deletePicture(finalPicture)
        guard deleted.document.revision == finalPicture.page.document.revision + 1 else { throw ViewerError.invalidReply }
        do {
            _ = try viewer.deletePicture(finalPicture)
            throw ViewerError.invalidReply
        } catch ViewerError.native(_) {}
        _ = try viewer.history(false)
        guard try pictureAtCenter().picture.address == finalPicture.picture.address else { throw ViewerError.invalidReply }
        print("AppKit picture deletion rejected a stale address and undo restored the picture")
    }
    print("AppKit picture properties: aspect ratio and original dimensions persisted in HWP and HWPX")
}
