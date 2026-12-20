# #9248 HWP 변경 이력 스트림의 저장 보고

`samples/issue5169_viewtext_changetracking.hwp`에서 원본 ViewText는 편집하지 않은 저장에 보존되어야 한다. 편집 뒤 원본 이력의 재사용이 불가능하면 저장 과정에서 ViewText가 제외된다는 사실을 명확하게 보고해야 한다.

원본 section provenance에 ViewText 출처를 기록하고 무편집 시 원본 이력을 그대로 보존한다. 실제 편집 뒤에는 현행 본문 스트림을 저장하고 재사용 불가한 이력은 `ReviewHistory/MetadataReduced`로 반환한다. Studio 경고와 공개 API 타입에도 이 분류를 연결했다. `tests/cases/issue_9248_viewtext_loss_report.rs`로 무편집 보존, 수정 후 이력 손실 보고, 재열기와 본문 보존을 확인했다. 집중 검사 및 실제 CLI 경고 확인 완료.

최종 fresh WASM의 실제 exportHwpWithReport 호출에서 무편집 시 ViewText 보존, 편집 시 reviewHistory/metadataReduced 1건 보고 및 재열기 본문을 확인했다. [API 기록](../wasm-api-probes.json) · [CFB 검사](../wasm-storage-check.json).
