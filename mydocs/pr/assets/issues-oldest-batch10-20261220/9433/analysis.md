# #9433 반복 Native PDF 내보내기의 글꼴 목록 재사용

원 이슈가 사용한 공개 `render_pages_pdf_native_with_options`는 호출마다 시스템 글꼴 DB를 구축하고 `native_webfonts::prepare`도 원장과 설치 글꼴 목록을 다시 읽는다. 상주 서비스에 명시적인 `PdfExportContext`와 `NativeWebfontInventory`를 제공해 글꼴 DB와 설치 목록을 호출자 수명 동안 공유한다. 옵션이나 설치 글꼴이 바뀌면 새 context/inventory를 생성한다. 원장 JSON은 불변 내장 데이터이므로 프로세스 내 OnceLock을 사용한다. 기존 공개 진입점과 옵션 구조를 유지하며 문서별 공급 및 PDF 객체 그래프는 매번 생성한다.

회귀 검사는 서로 다른 문서를 독립 호출과 동일 context로 내보낸 PDF 바이트 및 설치 목록 재사용 전후 공급 결과를 비교한다. 실제 Mac 실행 시간 측정은 최종 검증 후 이 기록에 추가한다.

Mac 최소 글꼴 집중 검사 PASS (`current-focused-v2.log`).

Mac 사용자 글꼴 환경에서 동일한 1쪽을 5회 PDF로 내보내는 비교를 실행했다. 최초 context 준비 1179.8ms, inventory 252.6ms. 호출별 PDF 중앙값 79.8ms → 25.5ms, 공급 준비 중앙값 134.2ms → 약 0.001ms. PDF 바이트는 매번 일치했다. 공급 측정은 빈 요구 목록으로 설치 프로그램 탐색 비용만 비교했으며 네트워크 다운로드 비용을 포함하지 않았다. 로그 `output/pr-review/issues-oldest-batch10-20261220/logs/9433-bench.log`.
