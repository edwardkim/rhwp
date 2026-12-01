import Foundation
import Rhwp

enum DocumentMeasurement {
    static func display(_ units: Int) -> String {
        let format = NumberFormatter()
        format.numberStyle = .decimal
        format.usesGroupingSeparator = false
        format.maximumFractionDigits = 4
        return format.string(from: NSNumber(value: Double(units) * 25.4 / 7200))!
    }

    static func read(_ text: String, original: Int, range: ClosedRange<Int>) -> Int? {
        let value = text.trimmingCharacters(in: .whitespacesAndNewlines)
        if value == display(original) { return original }
        let scanner = Scanner(string: value)
        scanner.locale = Locale.current
        guard let mm = scanner.scanDouble(), scanner.isAtEnd, mm.isFinite, mm >= 0,
              let units = Int(exactly: (mm * 7200 / 25.4).rounded()), range.contains(units) else { return nil }
        return units
    }
}

struct ViewerPictureProperties {
    struct Picture: Decodable {
        struct Properties: Decodable {
            let width, height: UInt32
        }
        let address: DocumentObjectAddress
        let canResize: Bool
        let properties: Properties
        let bounds: PageBounds
    }
    let page: ViewerPage
    let picture: Picture
    let limit: Int
}

extension NativeViewer {
    func pictureProperties(at point: CGPoint, on page: ViewerPage) throws -> ViewerPictureProperties? {
        let cap = try Rhwp.sessionCapabilities()
        guard cap["pictureObjectProperties"] as? Bool == true,
              let limit = cap["maxPictureObjectSize"] as? Int, limit > 0,
              document?.matchesEditingContext(page.document) == true else { return nil }
        let response = try editorRequest("pictureObjectAt", ["page": page.index, "x": Double(point.x), "y": Double(point.y)])
        let target = response["target"] as? [String: Any]
        guard response["kind"] as? String == "pictureObject", response["page"] as? Int == page.index,
              response["fontGeneration"] as? UInt64 == page.document.fontGeneration,
              target?["documentId"] as? UInt64 == page.document.id,
              target?["revision"] as? UInt64 == page.document.revision else { throw ViewerError.invalidReply }
        if response["picture"] is NSNull { return nil }
        let picture: ViewerPictureProperties.Picture = try decodeReply(response["picture"])
        return ViewerPictureProperties(page: page, picture: picture, limit: limit)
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
        if info["editing"] as? Bool != true {
            let reply = try editorRequest("pageSetup", ["page": original.page.index])
            let setup = reply["pageSetup"] as? [String: Any]
            let position: TextPosition = try decodeReply(setup?["startPosition"])
            _ = try select(TextSelection(anchor: position, focus: position))
        }
        return try execute("resizePictureObject", fields: [
            "picture": encodeRequest(original.picture.address), "width": width, "height": height,
        ])
    }
}

#if canImport(AppKit)
import AppKit

extension ViewerWindow {
    @objc func showPictureProperties(_ sender: NSMenuItem) {
        guard let original = sender.representedObject as? ViewerPictureProperties,
              document?.matchesEditingContext(original.page.document) == true,
              window.attachedSheet == nil else { return }
        let picture = original.picture
        let alert = NSAlert()
        alert.messageText = "그림 속성"
        alert.informativeText = picture.canResize ? "그림 크기" : "그림 크기 · 읽기 전용"
        let fields = NSStackView()
        fields.orientation = .vertical
        fields.alignment = .leading
        fields.spacing = 6
        func dimension(_ name: String, _ units: UInt32) -> NSTextField {
            let field = NSTextField(string: DocumentMeasurement.display(Int(units)))
            field.setAccessibilityLabel(name)
            field.isEnabled = picture.canResize
            field.widthAnchor.constraint(equalToConstant: 140).isActive = true
            let row = NSStackView(views: [NSTextField(labelWithString: name), field])
            fields.addArrangedSubview(row)
            return field
        }
        let width = dimension("너비 (mm)", picture.properties.width)
        let height = dimension("높이 (mm)", picture.properties.height)
        fields.frame = NSRect(origin: .zero, size: fields.fittingSize)
        alert.accessoryView = fields
        alert.addButton(withTitle: picture.canResize ? "적용" : "닫기")
        if picture.canResize { alert.addButton(withTitle: "취소") }
        alert.beginSheetModal(for: window) { [weak self] response in
            guard let self, response == .alertFirstButtonReturn, picture.canResize else { return }
            let range = 1...original.limit
            guard let w = DocumentMeasurement.read(width.stringValue, original: Int(picture.properties.width), range: range),
                  let h = DocumentMeasurement.read(height.stringValue, original: Int(picture.properties.height), range: range)
            else {
                self.showEditorError(ViewerError.native("그림의 너비와 높이에 허용 범위 안의 양수(mm)를 입력해 주세요."))
                return
            }
            self.performEdit { try $0.resizePicture(original, width: w, height: h) }
        }
    }
}
#endif
