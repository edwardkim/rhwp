import Foundation
import XCTest
@testable import RhwpAppKit

final class RecentDocumentsTests: XCTestCase {
    func testMenuListsFilesInSystemOrderAndDisambiguatesNames() {
        let a = URL(fileURLWithPath: "/A/서식.hwp"), b = URL(fileURLWithPath: "/B/서식.hwp")
        let other = URL(fileURLWithPath: "/B/신청서.hwpx")
        let menu = RecentDocument.menuItems(for: [b, URL(string: "https://example.com/")!, a, other])
        XCTAssertEqual(menu.map(\.url), [b, a, other])
        XCTAssertEqual(menu.map(\.title), ["서식.hwp — /B", "서식.hwp — /A", "신청서.hwpx"])
    }

    func testRemovingOneEntryPreservesOtherRanksAndLeavesFilesIntact() throws {
        let directory = FileManager.default.temporaryDirectory.appendingPathComponent(UUID().uuidString)
        try FileManager.default.createDirectory(at: directory, withIntermediateDirectories: true)
        defer { try? FileManager.default.removeItem(at: directory) }
        let files = ["a.hwp", "b.hwpx", "c.hwp"].map { directory.appendingPathComponent($0) }
        for file in files { try Data(file.lastPathComponent.utf8).write(to: file) }
        var recents = files
        func remove(_ url: URL) {
            RecentDocument.remove(url, from: recents, clear: { recents.removeAll() },
                                  note: { recents.insert($0, at: 0) })
        }
        remove(directory.appendingPathComponent("unused/../b.hwpx"))
        XCTAssertEqual(recents, [files[0], files[2]])
        RecentDocument.remove(files[1], from: recents, clear: { XCTFail("Stale removal cleared history") },
                              note: { _ in XCTFail("Stale removal reinserted history") })
        for file in files { XCTAssertEqual(try Data(contentsOf: file), Data(file.lastPathComponent.utf8)) }
    }
}
