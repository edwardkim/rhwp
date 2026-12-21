import Foundation

enum InsertPaletteKind {
    case symbols, equations
}

struct InsertPalette {
    struct Entry: Equatable {
        let label: String
        let detail: String
        let value: String
    }

    private struct Catalog: Decodable {
        struct Symbols: Decodable { let group, characters: String }
        struct Equations: Decodable {
            struct Template: Decodable { let label, script: String }
            let group: String
            let templates: [Template]
        }
        let symbols: [Symbols]
        let equations: [Equations]
    }

    private struct Group {
        let title: String
        let entries: [Entry]
    }

    static let shared = Result { try Self(data: Data(PackageResources.InsertPalette_json)) }

    private let symbols: [Group]
    private let equations: [Group]

    private init(data: Data) throws {
        let catalog = try JSONDecoder().decode(Catalog.self, from: data)
        symbols = catalog.symbols.map { Group(title: $0.group, entries: $0.characters.unicodeScalars.map(Self.symbol)) }
        equations = catalog.equations.map { group in
            Group(title: group.group, entries: group.templates.map { Entry(label: $0.label, detail: $0.script, value: $0.script) })
        }
    }

    func groups(_ kind: InsertPaletteKind) -> [String] {
        (kind == .symbols ? symbols : equations).map(\.title)
    }

    func entries(_ kind: InsertPaletteKind, group: Int, query: String) -> [Entry] {
        let groups = kind == .symbols ? symbols : equations
        let text = query.trimmingCharacters(in: .whitespacesAndNewlines)
        if text.isEmpty { return groups.indices.contains(group) ? groups[group].entries : [] }
        let scalar = Self.scalar(text)
        if kind == .symbols { return scalar.map { [Self.symbol($0)] } ?? [] }
        return equations.flatMap { $0.entries.filter { entry in
            entry.label.localizedCaseInsensitiveContains(text) || entry.value.localizedCaseInsensitiveContains(text) ||
                scalar.map { entry.label.unicodeScalars.contains($0) } == true
        } }
    }

    /// The field editor reports UTF-16 offsets, including when the selection follows an emoji.
    static func templateCursor(in script: String) -> Int {
        let text = script as NSString
        let slot = text.range(of: "{}")
        return slot.location == NSNotFound ? text.length : slot.location + 1
    }

    private static func scalar(_ query: String) -> Unicode.Scalar? {
        let lower = query.lowercased()
        let prefixed = lower.hasPrefix("u+") || lower.hasPrefix("0x")
        let hex = prefixed ? String(lower.dropFirst(2)) : lower
        let scalar: Unicode.Scalar?
        if (prefixed ? 1...6 : 4...6).contains(hex.utf8.count),
           hex.utf8.allSatisfy({ (48...57).contains($0) || (97...102).contains($0) }) {
            scalar = UInt32(hex, radix: 16).flatMap(Unicode.Scalar.init)
        } else {
            scalar = query.unicodeScalars.count == 1 ? query.unicodeScalars.first : nil
        }
        guard let scalar else { return nil }
        switch scalar.properties.generalCategory {
        case .control, .format, .surrogate, .unassigned, .lineSeparator, .paragraphSeparator: return nil
        default: return scalar
        }
    }

    private static func symbol(_ scalar: Unicode.Scalar) -> Entry {
        let value = String(scalar)
        let label: String
        switch scalar.properties.generalCategory {
        case .nonspacingMark, .spacingMark, .enclosingMark: label = "◌" + value
        case .spaceSeparator: label = "공백"
        default: label = value
        }
        return Entry(label: label, detail: String(format: "U+%04X", scalar.value), value: value)
    }
}

extension NativeViewer {
    func insertPaletteValue(_ value: String, kind: InsertPaletteKind, at expected: ViewerDocument) throws -> ViewerEditorState {
        guard document?.matchesEditingContext(expected) == true else {
            throw ViewerError.native("선택한 문서가 변경되었습니다.")
        }
        switch kind {
        case .symbols: return try replaceText(value)
        case .equations: return try advancedCommand("insertEquation", "insertEquation", fields: ["script": value])
        }
    }
}
