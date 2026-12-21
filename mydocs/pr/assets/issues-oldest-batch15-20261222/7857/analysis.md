# #7857 혼재한 저장 LINE_SEG의 오래된 페이지 경계

제보자의 ZIP에 담긴 HWPX 4건을 SHA-256으로 원본 확인했다. 기준 Native의 원본은 6쪽, A/B/C 변형은 각 5쪽이다. 원본의 쪽수 차이는 제보 취지와 일치한다. 원본은 MCP 한컴 2024의 변경·손상 경고와 한컴 2020의 열기 거부로 독립 PDF가 아직 없다. 기준 CLI로 별도 재패키지하고 `--verify --verify-pages`를 실행했으며 원본의 6쪽 상태를 유지했다. 새 입력의 한컴 2024 인쇄를 별도로 검증했다.

`stored_body_reset_fragment_matches_current_flow` 및 혼재 저장 줄 합성 로직에서 저장 경계의 현재 흐름 소유 조건을 추적한다. 독립 출력과 현재 배치의 실물 시각 기준을 비교했다.

기준: `upstream/devel` `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60`. 현재 검증 브랜치 `review/integration-20261222-batch15`의 원 PR 적용 head는 `ab98d865872e2602cbb58fa0212fe36231a43fbb`이다.

추가 독립 검증: 기준판 재패키지본을 한컴 2024 13.0.0.4225 Hancom PDF 1.3.0.550으로 인쇄하는 데 성공했다. 5쪽으로 출력되었으며 기준판은 동일 입력에서 6쪽이다.

한컴 재저장 원본에서 동일한 혼재 저장 줄 조건을 복원한 `samples/issue7857/hancom-origin-mixed-lines.hwpx`를 별도로 한컴 2024에서 직접 인쇄했다. Native 전 5쪽 100.00·100.00·100.00·99.85·100.00%. 제보 원본과 3개 변형의 5쪽 회귀 검사도 통과했다. 기존 재패키지본은 원래 선언된 Yoon 가변 윤고딕·윤명조 및 Frutiger Neue 등의 프로그램 부재와 오래된 저장 줄·표 높이 때문에 별도 출력에서 60~67%대 미달이 남았다. 이 차이는 새로 만든 독립 비교 입력의 성적과 분리하여 보존한다.

최종 후보 fresh WASM에서도 제보 원본과 A/B/C 변형 모두 5쪽이다. 새 독립 인쇄 입력의 전체 5쪽은 Native와 WASM 모두 최저 99.85%이다. [Native 전쪽 TSV](mixed-lineseg/native/silhouette.tsv) · [WASM 전쪽 TSV](mixed-lineseg/wasm/silhouette.tsv).
