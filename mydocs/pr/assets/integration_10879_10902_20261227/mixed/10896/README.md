# PR #10896 · HML 바탕쪽 저장 계약

[기준판](base.json)·[통합판](candidate.json)은 새 WASM을 Node에서 직접 호출한 4종 HML 저장 결과다. 각 HML의 Git 경로와 해시, 사용한 JS·WASM 해시를 함께 기록했다.

1. 원본 HML을 열고 `getHmlSaveState`와 `exportHml`로 저장 가능 상태와 실제 저장을 확인한다.
2. `createMasterPage`로 양쪽 바탕쪽을 만든다. 반환된 `applyTo`에 `insertTextInHeaderFooter`로 ‘바탕글자’를 삽입한다.
3. 기존판은 성공한 HML 저장본을 열어 바탕쪽과 문구의 누락을 확인한다. 후보는 `HML_UNSUPPORTED_IR` 구역 경로와 실제 HML 내보내기의 오류를 대조한다.
4. 별도로 `exportHwpx`의 바탕쪽 XML에서 문구를 확인한다. 저장본을 다시 열어 바탕쪽 수를 검사한다.
5. `deleteMasterPage` 뒤 HML로 저장해 다시 연다. 각 구역의 문단 순서와 본문 텍스트를 처음 연 문서와 대조한다.
