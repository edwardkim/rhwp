import Foundation
import Rhwp

enum DocumentMeasurement {
    static func display(_ units: Int, unitsPerDisplayUnit: Double = 7200 / 25.4) -> String {
        let format = NumberFormatter()
        format.numberStyle = .decimal
        format.usesGroupingSeparator = false
        format.maximumFractionDigits = 4
        return format.string(from: NSNumber(value: Double(units) / unitsPerDisplayUnit))!
    }

    static func read(_ text: String, original: Int, range: ClosedRange<Int>, unitsPerDisplayUnit: Double = 7200 / 25.4) -> Int? {
        let value = text.trimmingCharacters(in: .whitespacesAndNewlines)
        if value == display(original, unitsPerDisplayUnit: unitsPerDisplayUnit) { return original }
        let scanner = Scanner(string: value)
        scanner.locale = Locale.current
        guard let number = scanner.scanDouble(), scanner.isAtEnd, number.isFinite, number >= 0,
              let units = Int(exactly: (number * unitsPerDisplayUnit).rounded()) else { return nil }
        return units == original || range.contains(units) ? units : nil
    }
}

struct ViewerPictureProperties {
    struct Picture: Decodable {
        struct Properties: Decodable {
            let width, height, originalWidth, originalHeight: UInt32

            func originalSize(limit: Int) -> (width: Int, height: Int)? {
                let range = 1...limit
                let w = Int(originalWidth), h = Int(originalHeight)
                return range.contains(w) && range.contains(h) ? (w, h) : nil
            }
        }
        let address: DocumentObjectAddress
        var canResize: Bool
        var canDelete: Bool?
        let properties: Properties
        let bounds: PageBounds

        mutating func requireEditStart(_ start: TextPosition?) {
            guard start == nil else { return }
            canResize = false
            canDelete = false
        }
    }
    let page: ViewerPage
    let picture: Picture
    let limit: Int
    let editStart: TextPosition?
    let canExportOriginal: Bool
    let supportsDeletion: Bool
}

struct OriginalPictureFile {
    let bytes: Data
    let fileExtension: String
}

struct PictureAspectRatio {
    let width: Int
    let height: Int

    func matching(_ units: Int, editingWidth: Bool, limit: Int) -> Int? {
        guard width > 0, height > 0, (1...limit).contains(units) else { return nil }
        let numerator = editingWidth ? height : width
        let denominator = editingWidth ? width : height
        let result = (Double(units) * Double(numerator) / Double(denominator)).rounded()
        guard let matched = Int(exactly: result), (1...limit).contains(matched) else { return nil }
        return matched
    }
}

enum PictureLookup {
    case point(CGPoint)
    case address(DocumentObjectAddress)
}

extension NativeViewer {
    func pictureProperties(on page: ViewerPage, lookup: PictureLookup, capabilities: [String: Any], editing: Bool?) throws -> ViewerPictureProperties? {
        guard capabilities["pictureObjectProperties"] as? Bool == true,
              let limit = capabilities["maxPictureObjectSize"] as? Int, limit > 0 else { return nil }
        let response: [String: Any]
        switch lookup {
        case .point(let point):
            response = try editorRequest("pictureObjectAt", ["page": page.index, "x": Double(point.x), "y": Double(point.y)])
        case .address(let address):
            response = try editorRequest("pictureObject", ["page": page.index, "address": encodeRequest(address)])
        }
        let target = response["target"] as? [String: Any]
        guard response["kind"] as? String == "pictureObject", response["page"] as? Int == page.index,
              response["fontGeneration"] as? UInt64 == page.document.fontGeneration,
              target?["documentId"] as? UInt64 == page.document.id,
              target?["revision"] as? UInt64 == page.document.revision else { throw ViewerError.invalidReply }
        if response["picture"] is NSNull { return nil }
        var picture: ViewerPictureProperties.Picture = try decodeReply(response["picture"])
        if case .address(let address) = lookup, picture.address != address { throw ViewerError.invalidReply }
        let deletion = capabilities["deleteTableAndPictureObjects"] as? Bool == true
        var start: TextPosition?
        if picture.canResize || (deletion && picture.canDelete == true) {
            let active = try editing ?? (currentInfo()["editing"] as? Bool == true)
            if !active {
                // Keep inspection and export available when the picture's own section is view-only.
                start = try? objectEditStart(section: picture.address.section, document: page.document)
                picture.requireEditStart(start)
            }
        }
        return ViewerPictureProperties(page: page, picture: picture, limit: limit, editStart: start,
                                       canExportOriginal: capabilities["exportPictureOriginal"] as? Bool == true,
                                       supportsDeletion: deletion)
    }

    func originalPicture(_ original: ViewerPictureProperties) throws -> OriginalPictureFile {
        guard original.canExportOriginal, document?.matchesEditingContext(original.page.document) == true else {
            throw ViewerError.native("문서가 바뀌었습니다. 그림을 다시 선택해 주세요.")
        }
        let reply = try editorRequest("exportPictureOriginal", [
            "address": encodeRequest(original.picture.address), "maxOutputBytes": DocumentFile.byteLimit,
        ])
        guard let buffer = reply["buffer"] as? UInt64 else { throw ViewerError.invalidReply }
        defer { try? Rhwp.sessionBufferRelease(buffer: buffer) }
        let target = reply["target"] as? [String: Any]
        guard reply["kind"] as? String == "pictureOriginal",
              target?["documentId"] as? UInt64 == original.page.document.id,
              target?["revision"] as? UInt64 == original.page.document.revision,
              let ext = reply["extension"] as? String, (1...16).contains(ext.utf8.count),
              ext.utf8.allSatisfy({ (48...57).contains($0) || (65...90).contains($0) || (97...122).contains($0) }),
              let length = reply["byteLength"] as? Int, (1...DocumentFile.byteLimit).contains(length)
        else { throw ViewerError.invalidReply }
        return OriginalPictureFile(bytes: try Rhwp.sessionBufferCopy(buffer: buffer, byteLength: length), fileExtension: ext)
    }

    func saveOriginalPicture(_ file: OriginalPictureFile, from context: ViewerPictureProperties, to destination: URL) throws {
        guard document?.matchesEditingContext(context.page.document) == true else {
            throw ViewerError.native("문서가 바뀌었습니다. 그림을 다시 선택해 주세요.")
        }
        guard destination.pathExtension.caseInsensitiveCompare(file.fileExtension) == .orderedSame else {
            throw ViewerError.native("원본 그림의 확장자는 .\(file.fileExtension)입니다.")
        }
        guard destination.standardizedFileURL != source?.url else { throw ViewerError.destinationChanged }
        let existing = FileManager.default.fileExists(atPath: destination.path) ? try DocumentFile.read(destination, allowEmpty: true) : nil
        _ = try DocumentFile.publish(file.bytes, to: destination, replacing: existing)
    }

    func deletePicture(_ original: ViewerPictureProperties) throws -> ViewerEditorState {
        let info = try currentInfo()
        guard document?.matchesEditingContext(original.page.document) == true,
              original.supportsDeletion, original.picture.canDelete == true else {
            throw ViewerError.native("이 그림을 삭제할 수 없습니다. 그림을 다시 선택해 주세요.")
        }
        try beginObjectEditingIfNeeded(info: info, start: original.editStart)
        return try execute("deletePictureObject", fields: ["picture": encodeRequest(original.picture.address)])
    }

    func resizePicture(_ original: ViewerPictureProperties, width: Int, height: Int) throws -> ViewerEditorState {
        let info = try currentInfo()
        guard document?.matchesEditingContext(original.page.document) == true else {
            throw ViewerError.native("문서가 바뀌었습니다. 그림 속성을 다시 열어 주세요.")
        }
        guard original.picture.canResize else { throw ViewerError.native("이 그림의 크기는 읽기 전용입니다.") }
        guard (1...original.limit).contains(width), (1...original.limit).contains(height) else {
            throw ViewerError.native("그림 크기가 허용된 범위를 벗어났습니다.")
        }
        let size = original.picture.properties
        if width == Int(size.width), height == Int(size.height) { return try editorState(committedEdit: false) }
        try beginObjectEditingIfNeeded(info: info, start: original.editStart)
        return try execute("resizePictureObject", fields: [
            "picture": encodeRequest(original.picture.address), "width": width, "height": height,
        ])
    }

    func objectEditStart(section: UInt32, document: ViewerDocument) throws -> TextPosition? {
        let reply = try editorRequest("pageSetup", ["section": section])
        let target = reply["target"] as? [String: Any]
        guard reply["kind"] as? String == "pageSetup",
              target?["documentId"] as? UInt64 == document.id, target?["revision"] as? UInt64 == document.revision,
              let setup = reply["pageSetup"] as? [String: Any], setup["section"] as? UInt32 == section
        else { throw ViewerError.invalidReply }
        if setup["startPosition"] is NSNull { return nil }
        let position: TextPosition = try decodeReply(setup["startPosition"])
        guard position.section == section, position.cellPath.isEmpty else { throw ViewerError.invalidReply }
        return position
    }

    func beginObjectEditingIfNeeded(info: [String: Any], start: @autoclosure () throws -> TextPosition?) throws {
        if info["editing"] as? Bool != true {
            guard let position = try start() else { throw ViewerError.native("개체를 편집할 본문 위치가 없습니다.") }
            _ = try select(TextSelection(anchor: position, focus: position))
        }
    }
}

#if canImport(AppKit)
import AppKit
import UniformTypeIdentifiers

@MainActor
private final class PictureSizeEditor: NSObject, NSTextFieldDelegate {
    let view = NSStackView()
    let width: NSTextField
    let height: NSTextField
    let keepAspect = NSButton(checkboxWithTitle: "가로세로 비율 유지", target: nil, action: nil)
    private let original: ViewerPictureProperties
    private var aspect: PictureAspectRatio
    private var editingWidth = true

    init(_ original: ViewerPictureProperties) {
        self.original = original
        let size = original.picture.properties
        aspect = PictureAspectRatio(width: Int(size.width), height: Int(size.height))
        width = NSTextField(string: DocumentMeasurement.display(Int(size.width)))
        height = NSTextField(string: DocumentMeasurement.display(Int(size.height)))
        super.init()
        view.orientation = .vertical
        view.alignment = .leading
        view.spacing = 6
        for (label, field) in [("너비 (mm)", width), ("높이 (mm)", height)] {
            field.setAccessibilityLabel(label)
            field.widthAnchor.constraint(equalToConstant: 140).isActive = true
            field.isEnabled = original.picture.canResize
            field.delegate = self
            view.addArrangedSubview(NSStackView(views: [NSTextField(labelWithString: label), field]))
        }
        keepAspect.isEnabled = original.picture.canResize && size.width > 0 && size.height > 0
        keepAspect.state = keepAspect.isEnabled ? .on : .off
        keepAspect.target = self
        keepAspect.action = #selector(toggleAspect)
        view.addArrangedSubview(keepAspect)
        let restore = NSButton(title: "원본 크기로", target: self, action: #selector(restoreSize))
        restore.isEnabled = original.picture.canResize && size.originalSize(limit: original.limit) != nil
        view.addArrangedSubview(restore)
        view.frame = NSRect(origin: .zero, size: view.fittingSize)
    }

    @objc private func restoreSize() {
        guard let size = original.picture.properties.originalSize(limit: original.limit) else { return }
        width.stringValue = DocumentMeasurement.display(size.width)
        height.stringValue = DocumentMeasurement.display(size.height)
        aspect = PictureAspectRatio(width: size.width, height: size.height)
        editingWidth = true
    }

    @objc private func toggleAspect() {
        guard keepAspect.state == .on else { return }
        if let w = read(width), let h = read(height), w > 0, h > 0 {
            aspect = PictureAspectRatio(width: w, height: h)
        }
        updateMatchingDimension()
    }

    func controlTextDidChange(_ notification: Notification) {
        guard let field = notification.object as? NSTextField else { return }
        editingWidth = field === width
        updateMatchingDimension()
    }

    private func read(_ field: NSTextField) -> Int? {
        let size = original.picture.properties
        let initial = field === width ? size.width : size.height
        return DocumentMeasurement.read(field.stringValue, original: Int(initial), range: 1...original.limit)
    }

    private func updateMatchingDimension() {
        guard keepAspect.state == .on, let units = read(editingWidth ? width : height) else { return }
        let other = editingWidth ? height : width
        if let value = aspect.matching(units, editingWidth: editingWidth, limit: original.limit) {
            other.stringValue = DocumentMeasurement.display(value)
        } else {
            other.stringValue = ""
        }
    }

    func values() -> (Int, Int)? {
        guard let w = read(width), let h = read(height), w > 0, h > 0 else { return nil }
        return (w, h)
    }
}

extension ViewerWindow {
    @objc func savePictureOriginal(_ sender: NSMenuItem) {
        guard let original = sender.representedObject as? ViewerPictureProperties,
              original.canExportOriginal, document?.matchesEditingContext(original.page.document) == true,
              window.attachedSheet == nil else { return }
        owner.perform({ try $0.originalPicture(original) }) { [weak self] result in
            guard let self, self.window.isVisible, self.window.attachedSheet == nil,
                  self.document?.matchesEditingContext(original.page.document) == true else { return }
            do {
                let file = try result.get()
                let panel = NSSavePanel()
                if let type = UTType(filenameExtension: file.fileExtension) { panel.allowedContentTypes = [type] }
                panel.nameFieldStringValue = "그림." + file.fileExtension
                panel.beginSheetModal(for: self.window) { [weak self] response in
                    guard response == .OK, let self, let destination = panel.url else { return }
                    self.owner.perform({ try $0.saveOriginalPicture(file, from: original, to: destination) }) { [weak self] result in
                        if case .failure(let error) = result { self?.showEditorError(error) }
                    }
                }
            } catch { self.showEditorError(error) }
        }
    }

    @objc func deletePictureObject(_ sender: NSMenuItem) {
        guard let original = sender.representedObject as? ViewerPictureProperties, window.attachedSheet == nil else { return }
        performEdit(followCaret: false) { try $0.deletePicture(original) }
    }

    @MainActor @objc func showPictureProperties(_ sender: NSMenuItem) {
        guard let original = sender.representedObject as? ViewerPictureProperties,
              document?.matchesEditingContext(original.page.document) == true,
              window.attachedSheet == nil else { return }
        let picture = original.picture
        let alert = NSAlert()
        alert.messageText = "그림 속성"
        alert.informativeText = picture.canResize ? "그림 크기" : "그림 크기 · 읽기 전용"
        let fields = PictureSizeEditor(original)
        alert.accessoryView = fields.view
        alert.addButton(withTitle: picture.canResize ? "적용" : "닫기")
        if picture.canResize { alert.addButton(withTitle: "취소") }
        alert.beginSheetModal(for: window) { [weak self] response in
            guard let self, response == .alertFirstButtonReturn, picture.canResize else { return }
            guard let (w, h) = fields.values() else {
                self.showEditorError(ViewerError.native("그림의 너비와 높이에 허용 범위 안의 양수(mm)를 입력해 주세요."))
                return
            }
            self.performEdit(followCaret: false) { try $0.resizePicture(original, width: w, height: h) }
        }
    }
}
#endif
