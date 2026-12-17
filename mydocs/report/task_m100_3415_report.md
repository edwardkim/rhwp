# #3415 iOS 폴백 문자 입력 Undo/Redo 복구

Issue: #3415

- 기준: `24b460ac686e2a589c2578eca3c636b857eeba3b`.
- [재현과 보정 원리](../working/task_m100_3415_stage1.md).
- [입력·이력·저장 실측 증적](../pr/assets/issue3415_ios_fallback/validation.json).
- iOS 26.4.1 Safari / Xcode 27.3 Simulator의 실제 한국어 키 입력으로 본문·머리말·꼬리말·각주 후보 모두 원문 복원과 두 음절의 순차 Undo/Redo를 확인했다.
- Chromium 실제 Studio/WASM에서 기준판의 이력 우회 및 후보의 복원을 재현했다. HWP·HWPX 각각 저장/재열기 두 번, 이모지 뒤 scalar 위치 및 머리말/꼬리말 끝 인라인 표 경계가 통과했다. 확정된 앞 문자열을 브라우저가 교정하는 경계도 네 문맥에서 원문과 이력이 복원됐다.
- Studio 전체 npm test 2,982 passed, 0 failed, 2 skipped. TypeScript 및 Studio production 빌드 통과. 로컬 fresh WASM은 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt`로 생성했다.
- Rust 조판·paint·글꼴 공급·저장기 구현은 변경하지 않았다. 편집 명령의 이력 수집과 원문 복원이 변경 범위이므로 보호문서 시각 검증은 해당하지 않는다.
