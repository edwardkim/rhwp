#if canImport(AppKit)
import AppKit

private final class CellAppearanceControls: NSObject {
    let grid = NSGridView()
    private let fill = NSPopUpButton(), scope = NSPopUpButton(), style = NSPopUpButton(), width = NSPopUpButton()
    private let fillColor = NSColorWell(), lineColor = NSColorWell()
    private let changeColor = NSButton(checkboxWithTitle: "선 색 변경", target: nil, action: nil)
    private var edgeChoices: [(key: String, button: NSButton)] = []
    private static let styles = ["없음", "실선", "파선", "점선", "일점쇄선", "이점쇄선", "긴 파선", "원형 점선", "이중 실선",
                                 "가는 선·굵은 선", "굵은 선·가는 선", "가는 선·굵은 선·가는 선", "물결", "이중 물결",
                                 "굵은 입체선", "굵은 입체선 반전", "가는 입체선", "가는 입체선 반전"]
    private static let widths = ["0.1", "0.12", "0.15", "0.2", "0.25", "0.3", "0.4", "0.5", "0.6", "0.7",
                                 "1", "1.5", "2", "3", "4", "5"]
    private static let scopes = ["each", "outer", "inner", "asOne"]

    init(_ appearance: ViewerCellAppearance) {
        super.init()
        let values = appearance.values
        grid.columnSpacing = 12
        grid.rowSpacing = 6
        func row(_ title: String, _ control: NSView) {
            control.setAccessibilityLabel(title)
            grid.addRow(with: [NSTextField(labelWithString: title), control])
        }
        var currentFill = values.fillType ?? "혼합"
        if currentFill == "none" { currentFill = "없음" }
        if currentFill == "solid" { currentFill = values.fillColor ?? "단색 · 색 혼합" }
        row("현재 배경", NSTextField(labelWithString: currentFill))
        fill.addItems(withTitles: ["기존 배경 유지", "단색", "채우기 없음"])
        fill.target = self
        fill.action = #selector(updateControls)
        row("배경", fill)
        fillColor.color = Self.color(values.fillColor) ?? .white
        row("단색 배경색", fillColor)

        let titles = [("borderLeft", "왼쪽", values.borderLeft), ("borderRight", "오른쪽", values.borderRight),
                      ("borderTop", "위", values.borderTop), ("borderBottom", "아래", values.borderBottom)]
        var summaries = [String]()
        for (key, name, border) in titles {
            let button = NSButton(checkboxWithTitle: name, target: nil, action: nil)
            button.state = .on
            button.setAccessibilityLabel("\(name) 테두리")
            edgeChoices.append((key, button))
            let line = border?.type.flatMap { Self.styles.indices.contains($0) ? Self.styles[$0] : nil } ?? "혼합"
            if border?.type == 0 {
                summaries.append("\(name)  없음")
            } else {
                let thickness = border?.width.flatMap { Self.widths.indices.contains($0) ? "\(Self.widths[$0]) mm" : nil } ?? "굵기 혼합"
                summaries.append("\(name)  \(line), \(thickness), \(border?.color ?? "색 혼합")")
            }
        }
        row("현재 테두리", NSTextField(labelWithString: summaries.joined(separator: "\n")))
        scope.addItems(withTitles: ["각 셀", "선택 범위의 바깥쪽", "선택 범위의 안쪽", "선택 범위를 한 셀처럼"])
        row("테두리 적용 범위", scope)
        let edges = NSStackView(views: edgeChoices.map(\.button))
        row("변경할 선", edges)
        style.addItems(withTitles: ["기존 선 모양 유지"] + Self.styles)
        width.addItems(withTitles: ["기존 굵기 유지"] + Self.widths)
        row("선 모양", style)
        row("선 굵기 (mm)", width)
        lineColor.color = Self.color(values.borderLeft?.color) ?? .black
        lineColor.setAccessibilityLabel("새 테두리 색")
        changeColor.target = self
        changeColor.action = #selector(updateControls)
        let colors = NSStackView(views: [changeColor, lineColor])
        row("선 색", colors)
        if !appearance.editable {
            for control: NSControl in [fill, scope, style, width, changeColor] { control.isEnabled = false }
            for choice in edgeChoices { choice.button.isEnabled = false }
        }
        updateControls()
        grid.frame = NSRect(origin: .zero, size: grid.fittingSize)
    }

    @objc private func updateControls() {
        fillColor.isEnabled = fill.isEnabled && fill.indexOfSelectedItem == 1
        lineColor.isEnabled = changeColor.isEnabled && changeColor.state == .on
    }

    func patch() throws -> (scope: String, properties: [String: Any]) {
        var properties = [String: Any]()
        if fill.indexOfSelectedItem == 1 {
            properties["fillType"] = "solid"
            properties["fillColor"] = try Self.hex(fillColor.color)
        } else if fill.indexOfSelectedItem == 2 {
            properties["fillType"] = "none"
        }
        var line = [String: Any]()
        if style.indexOfSelectedItem > 0 { line["type"] = style.indexOfSelectedItem - 1 }
        if width.indexOfSelectedItem > 0 { line["width"] = width.indexOfSelectedItem - 1 }
        if changeColor.state == .on { line["color"] = try Self.hex(lineColor.color) }
        if line.isEmpty { return ("each", properties) }
        let selected = edgeChoices.filter { $0.button.state == .on }
        guard !selected.isEmpty else { throw ViewerError.native("변경할 테두리 방향을 선택해 주세요.") }
        for choice in selected { properties[choice.key] = line }
        return (Self.scopes[scope.indexOfSelectedItem], properties)
    }

    private static func color(_ hex: String?) -> NSColor? {
        guard let hex, hex.count == 7, hex.first == "#", let rgb = UInt32(hex.dropFirst(), radix: 16) else { return nil }
        return NSColor(srgbRed: CGFloat(rgb >> 16) / 255, green: CGFloat((rgb >> 8) & 255) / 255,
                       blue: CGFloat(rgb & 255) / 255, alpha: 1)
    }

    private static func hex(_ color: NSColor) throws -> String {
        guard let rgb = color.usingColorSpace(.sRGB) else { throw ViewerError.native("RGB 색을 선택해 주세요.") }
        let channels = [rgb.redComponent, rgb.greenComponent, rgb.blueComponent].map { Int((min(1, max(0, $0)) * 255).rounded()) }
        return String(format: "#%02x%02x%02x", channels[0], channels[1], channels[2])
    }
}

extension ViewerWindow {
    @objc func showCellAppearance(_ sender: Any?) {
        guard window.attachedSheet == nil, settleComposition() else { return }
        do {
            let block = try owner.performAndWait { try $0.currentCellBlock() }
            chooseCellRange(block)
        } catch { showEditorError(error) }
    }

    private func chooseCellRange(_ original: ViewerCellBlock) {
        let selection = original.selection
        let range = selection.gridRange
        let alert = NSAlert()
        alert.messageText = "서식을 적용할 셀 범위"
        alert.informativeText = "\(selection.rowCount)행 × \(selection.columnCount)열 · 병합된 셀은 전체가 포함됩니다."
        let grid = NSGridView()
        grid.columnSpacing = 12
        grid.rowSpacing = 6
        func field(_ title: String, _ value: Int) -> NSTextField {
            let field = NSTextField(string: String(value + 1))
            field.setAccessibilityLabel(title)
            field.widthAnchor.constraint(equalToConstant: 82).isActive = true
            return field
        }
        let startRow = field("시작 행", range.startRow), startColumn = field("시작 열", range.startColumn)
        let endRow = field("끝 행", range.endRow), endColumn = field("끝 열", range.endColumn)
        grid.addRow(with: [NSGridCell.emptyContentView, NSTextField(labelWithString: "행"), NSTextField(labelWithString: "열")])
        grid.addRow(with: [NSTextField(labelWithString: "시작"), startRow, startColumn])
        grid.addRow(with: [NSTextField(labelWithString: "끝"), endRow, endColumn])
        grid.frame = NSRect(origin: .zero, size: grid.fittingSize)
        alert.accessoryView = grid
        alert.addButton(withTitle: "다음")
        alert.addButton(withTitle: "취소")
        cellFormattingPreview = original
        alert.beginSheetModal(for: window) { [weak self] response in
            guard let self else { return }
            self.cellFormattingPreview = nil
            guard response == .alertFirstButtonReturn else { return }
            do {
                func index(_ field: NSTextField, max: Int) throws -> Int {
                    guard let n = Int(field.stringValue.trimmingCharacters(in: .whitespacesAndNewlines)),
                          n > 0, n <= max else { throw ViewerError.native("표에 있는 행과 열 번호를 입력해 주세요.") }
                    return n - 1
                }
                let requested = try CellGridRange(startRow: index(startRow, max: selection.rowCount),
                                                  startColumn: index(startColumn, max: selection.columnCount),
                                                  endRow: index(endRow, max: selection.rowCount),
                                                  endColumn: index(endColumn, max: selection.columnCount))
                let (block, appearance) = try self.owner.performAndWait { worker in
                    let block = try worker.cellBlock(original, range: requested)
                    return (block, try worker.cellAppearance(block))
                }
                self.showCellFormatSheet(block, requested: requested, appearance: appearance)
            } catch { self.showEditorError(error) }
        }
    }

    private func showCellFormatSheet(_ block: ViewerCellBlock, requested: CellGridRange, appearance: ViewerCellAppearance) {
        let selected = block.selection
        let alert = NSAlert()
        alert.messageText = "셀 테두리와 배경"
        var details = "\(selected.gridRange.display) · 셀 \(selected.selectedCellCount)개"
        if selected.gridRange != requested { details += " · 병합 셀까지 범위 확장" }
        else if selected.focusMerged { details += " · 병합 셀 포함" }
        if !appearance.editable { details += "\n이 범위에 보호된 셀 또는 표가 있어 읽기 전용입니다." }
        alert.informativeText = details
        let form = CellAppearanceControls(appearance)
        alert.accessoryView = form.grid
        alert.addButton(withTitle: appearance.editable ? "적용" : "닫기")
        if appearance.editable { alert.addButton(withTitle: "취소") }
        cellFormattingPreview = block
        alert.beginSheetModal(for: window) { [weak self] response in
            guard let self else { return }
            self.cellFormattingPreview = nil
            guard response == .alertFirstButtonReturn, appearance.editable else { return }
            do {
                let patch = try form.patch()
                if !patch.properties.isEmpty {
                    self.performEdit(followCaret: false) { try $0.formatCells(block, scope: patch.scope, properties: patch.properties) }
                }
            } catch { self.showEditorError(error) }
        }
    }
}
#endif
