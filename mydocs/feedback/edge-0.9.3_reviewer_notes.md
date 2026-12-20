# Microsoft Edge Add-ons — 0.9.3 심사 안내

## 변경 사항

긴 문서에서 한글 입력과 다음 쪽 갱신을 개선했습니다. 표 손잡이로 크기를 조절하고 글상자를 그린 뒤 바로 입력할 수 있습니다.

[0.9.3 전체 변경과 기여자](https://github.com/edwardkim/rhwp/blob/v0.9.3/mydocs/release/release_notes_v0.9.3.md)

## Reviewer notes

- **No new permissions.** The only manifest change since 0.9.2 is the version number.
- HWP and HWPX documents can be hosted on any website. The `<all_urls>` content script match lets the extension detect document links on those pages and show a preview badge. The corresponding host permission lets the viewer fetch the linked file, including from a different origin.
- Users can click the badge or right-click a document link and choose to open it with rhwp. They can also open a local file in the viewer. Direct access to `file://` URLs depends on the browser's file access setting.
- WebAssembly (WASM) parses and renders documents inside the browser. The extension does not upload documents to a conversion service. This release adds no new external network endpoints.
