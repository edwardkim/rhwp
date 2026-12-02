import Foundation

struct RecentDocument {
    let url: URL
    let title: String

    static func menuItems(for urls: [URL]) -> [RecentDocument] {
        let files = urls.filter(\.isFileURL)
        let names = Dictionary(grouping: files, by: \.lastPathComponent)
        return files.map { url in
            let name = url.lastPathComponent
            let directory = url.deletingLastPathComponent().path
            return RecentDocument(url: url, title: names[name]?.count == 1 ? name : "\(name) — \(directory)")
        }
    }

    // AppKit provides operations to clear all recents and to prepend a URL.
    // Replaying the other entries oldest first keeps their original order.
    static func remove(_ url: URL, from current: [URL], clear: () -> Void, note: (URL) -> Void) {
        let removed = url.standardizedFileURL
        let retained = current.filter { $0.standardizedFileURL != removed }
        guard retained.count != current.count else { return }
        clear()
        retained.reversed().forEach(note)
    }
}
