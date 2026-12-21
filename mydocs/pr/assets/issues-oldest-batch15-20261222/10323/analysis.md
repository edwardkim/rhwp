# #10323 내장 그림 자산의 참조 무결성 진단

원 이슈의 MIT 표기 합성 스크립트를 검토한 후 `python-hwpx 7.3.1`로 정상 HWP와 PNG 스트림만 제거한 HWP를 다시 생성했다. 기준 CLI의 `export-hwpx --verify --json`은 모두 종료 0, `verify.identical=true`, `diffCount=0`이었다. 정상 HWPX는 `image1` → `BinData/image1.png`를 가지지만 결손 HWPX는 동일 참조와 빈 `href`, `isEmbeded=0`만 가진다. 입력에서 이미 손실된 자산과 변환에서 사라진 자산을 구별해야 한다.

`serializer/hwpx/context.rs`는 누락 원본을 보존하기 위해 빈 외부 항목을 만들며, `package_check.rs`는 외부 참조를 ZIP 엔트리 검사에서 제외한다. IR 동일성 검사는 의도된 보존 계약이다. CLI 검증 응답에 별도의 자산 참조 진단을 추가하는 방향으로 검토한다. 정상 내장 그림, 입력 결손, 실제 외부 링크, 빈 참조의 placeholder를 서로 구별하고 기존 IR 검증 의미를 보존해야 한다.

기준: `upstream/devel` `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60`. 현재 검증 브랜치 `review/integration-20261222-batch15`의 원 PR 적용 head는 `ab98d865872e2602cbb58fa0212fe36231a43fbb`이다.

최종 실제 CLI의 정상 입력은 내장 참조 1개/미해결 ID 0개, 결손 입력은 내장 참조 0개/미해결 ID `image1`로 각각 보고하고 기존 `verify.identical` 값은 그대로 유지했다. 새 `imageAssets` 필드를 CLI·MCP 선언과 지식지도 필드 사전에도 등록했다.
