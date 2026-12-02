import Foundation
import Rhwp

enum ViewerContextObject {
    case editable(ViewerEditableObject)
    case picture(ViewerPictureProperties)
}

struct ViewerEditableObject {
    enum Properties {
        case shape(type: String, width: Int, height: Int, range: ClosedRange<Int>)
        case equation(script: String?, fontSize: Int, range: ClosedRange<Int>, maxScriptBytes: Int)

        func shapeSizeChanges(width: Int, height: Int) throws -> [String: Int] {
            guard case let .shape(_, w, h, range) = self else { throw ViewerError.invalidReply }
            var changes: [String: Int] = [:]
            for (key, previous, value) in [("width", w, width), ("height", h, height)] where value != previous {
                guard range.contains(value) else { throw ViewerError.native("도형 크기가 허용 범위를 벗어났습니다.") }
                changes[key] = value
            }
            return changes
        }
    }

    let page: ViewerPage
    let address: DocumentObjectAddress
    let editable: Bool
    let properties: Properties

    var title: String {
        switch properties {
        case .shape: return "도형 속성"
        case .equation: return "수식 속성"
        }
    }
}

extension NativeViewer {
    func contextObject(at point: CGPoint, on page: ViewerPage, editing: Bool? = nil) throws -> ViewerContextObject? {
        guard document?.matchesEditingContext(page.document) == true else { return nil }
        let caps = try Rhwp.sessionCapabilities()
        if caps["editableObjectAt"] as? Bool != true {
            return try pictureProperties(on: page, lookup: .point(point), capabilities: caps, editing: editing).map(ViewerContextObject.picture)
        }
        let response = try editorRequest("editableObjectAt", ["page": page.index, "x": Double(point.x), "y": Double(point.y)])
        let target = response["target"] as? [String: Any]
        guard response["kind"] as? String == "editableObject", response["page"] as? Int == page.index,
              response["fontGeneration"] as? UInt64 == page.document.fontGeneration,
              target?["documentId"] as? UInt64 == page.document.id,
              target?["revision"] as? UInt64 == page.document.revision else { throw ViewerError.invalidReply }
        if response["object"] is NSNull {
            guard let value = response["pictureAddress"], !(value is NSNull) else { return nil }
            let address: DocumentObjectAddress = try decodeReply(value)
            return try pictureProperties(on: page, lookup: .address(address), capabilities: caps, editing: editing).map(ViewerContextObject.picture)
        }
        guard let object = response["object"] as? [String: Any],
              let editable = object["editable"] as? Bool,
              let properties = object["properties"] as? [String: Any] else { throw ViewerError.invalidReply }
        let address: DocumentObjectAddress = try decodeReply(object["address"])
        let details: ViewerEditableObject.Properties
        switch object["kind"] as? String {
        case "shape":
            guard let type = properties["shapeType"] as? String,
                  let width = properties["width"] as? Int, let height = properties["height"] as? Int,
                  let min = caps["minShapeSize"] as? Int, let max = caps["maxShapeSize"] as? Int,
                  min > 0, min <= max else { throw ViewerError.invalidReply }
            details = .shape(type: type, width: width, height: height, range: min...max)
        case "equation":
            guard let size = properties["fontSize"] as? Int,
                  let min = caps["minEquationFontSize"] as? Int, let max = caps["maxEquationFontSize"] as? Int,
                  let bytes = caps["maxEquationScriptBytes"] as? Int, bytes > 0,
                  min > 0, min <= max else { throw ViewerError.invalidReply }
            let script = properties["script"] as? String
            guard !editable || script != nil else { throw ViewerError.invalidReply }
            details = .equation(script: script, fontSize: size, range: min...max, maxScriptBytes: bytes)
        default: return nil
        }
        return .editable(ViewerEditableObject(page: page, address: address, editable: editable, properties: details))
    }

    func resizeShape(_ object: ViewerEditableObject, width: Int, height: Int) throws -> ViewerEditorState {
        let changes = try object.properties.shapeSizeChanges(width: width, height: height)
        return try updateObject(object, command: "updateShapeObject", key: "shape", changes: changes)
    }

    func editEquation(_ object: ViewerEditableObject, script: String, fontSize: Int) throws -> ViewerEditorState {
        guard case let .equation(previous, size, range, bytes) = object.properties else { throw ViewerError.invalidReply }
        var changes: [String: Any] = [:]
        if fontSize != size {
            guard range.contains(fontSize) else { throw ViewerError.native("수식 글자 크기가 허용 범위를 벗어났습니다.") }
            changes["fontSize"] = fontSize
        }
        if script != previous {
            guard !script.trimmingCharacters(in: .whitespacesAndNewlines).isEmpty, script.utf8.count <= bytes else {
                throw ViewerError.native("수식을 입력하고 길이를 확인해 주세요.")
            }
            changes["script"] = script
        }
        return try updateObject(object, command: "updateEquationObject", key: "equation", changes: changes)
    }

    private func updateObject(_ object: ViewerEditableObject, command: String, key: String, changes: [String: Any]) throws -> ViewerEditorState {
        let info = try currentInfo()
        guard document?.matchesEditingContext(object.page.document) == true else {
            throw ViewerError.native("문서가 바뀌었습니다. 개체 속성을 다시 열어 주세요.")
        }
        guard object.editable else { throw ViewerError.native("이 개체는 읽기 전용입니다.") }
        if changes.isEmpty { return try editorState(committedEdit: false) }
        try beginObjectEditingIfNeeded(info: info, start: objectEditStart(section: object.address.section, document: object.page.document))
        return try execute(command, fields: [key: encodeRequest(object.address), "properties": changes])
    }
}

#if canImport(AppKit)
import AppKit

extension ViewerWindow {
    @objc func showEditableObjectProperties(_ item: NSMenuItem) {
        guard let object = item.representedObject as? ViewerEditableObject,
              document?.matchesEditingContext(object.page.document) == true, window.attachedSheet == nil else { return }
        let alert = NSAlert()
        alert.messageText = object.title
        let fields = NSStackView()
        fields.orientation = .vertical
        fields.alignment = .leading
        fields.spacing = 8
        func field(_ label: String, text: String) -> NSTextField {
            let input = NSTextField(string: text)
            input.setAccessibilityLabel(label)
            input.isEnabled = object.editable
            input.widthAnchor.constraint(equalToConstant: 140).isActive = true
            fields.addArrangedSubview(NSStackView(views: [NSTextField(labelWithString: label), input]))
            return input
        }
        let apply: () throws -> Void
        switch object.properties {
        case let .shape(type, width, height, range):
            alert.informativeText = ["rectangle": "사각형", "ellipse": "타원", "line": "선"][type] ?? "도형"
            let w = field("너비 (mm)", text: DocumentMeasurement.display(width))
            let h = field("높이 (mm)", text: DocumentMeasurement.display(height))
            apply = { [weak self] in
                guard let requestedWidth = DocumentMeasurement.read(w.stringValue, original: width, range: range),
                      let requestedHeight = DocumentMeasurement.read(h.stringValue, original: height, range: range) else {
                    throw ViewerError.native("도형 크기를 허용 범위 안의 숫자(mm)로 입력해 주세요.")
                }
                self?.performEdit(followCaret: false) { try $0.resizeShape(object, width: requestedWidth, height: requestedHeight) }
            }
        case let .equation(script, fontSize, range, _):
            fields.addArrangedSubview(NSTextField(labelWithString: "수식 스크립트"))
            let scroll = NSTextView.scrollableTextView()
            guard let input = scroll.documentView as? NSTextView else { return }
            input.isRichText = false
            input.isEditable = object.editable
            input.allowsUndo = true
            input.isAutomaticTextReplacementEnabled = false
            input.isAutomaticSpellingCorrectionEnabled = false
            input.isContinuousSpellCheckingEnabled = false
            input.isAutomaticQuoteSubstitutionEnabled = false
            input.isAutomaticDashSubstitutionEnabled = false
            input.setAccessibilityLabel("수식 스크립트")
            input.string = script ?? ""
            if script == nil { alert.informativeText = "수식이 길어 스크립트를 표시할 수 없습니다." }
            scroll.widthAnchor.constraint(equalToConstant: 310).isActive = true
            scroll.heightAnchor.constraint(equalToConstant: 90).isActive = true
            fields.addArrangedSubview(scroll)
            let size = field("글자 크기 (pt)", text: DocumentMeasurement.display(fontSize, unitsPerDisplayUnit: 100))
            apply = { [weak self] in
                guard let points = DocumentMeasurement.read(size.stringValue, original: fontSize, range: range,
                                                            unitsPerDisplayUnit: 100) else {
                    throw ViewerError.native("수식 글자 크기를 허용 범위 안의 숫자(pt)로 입력해 주세요.")
                }
                let text = input.string
                self?.performEdit(followCaret: false) { try $0.editEquation(object, script: text, fontSize: points) }
            }
        }
        if !object.editable { alert.informativeText += alert.informativeText.isEmpty ? "읽기 전용" : " · 읽기 전용" }
        fields.frame = NSRect(origin: .zero, size: fields.fittingSize)
        alert.accessoryView = fields
        alert.addButton(withTitle: object.editable ? "적용" : "닫기")
        if object.editable { alert.addButton(withTitle: "취소") }
        alert.beginSheetModal(for: window) { [weak self] response in
            guard response == .alertFirstButtonReturn, object.editable else { return }
            do { try apply() } catch { self?.showEditorError(error) }
        }
    }
}
#endif
