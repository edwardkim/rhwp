# 장기 이슈 4차 검증 기록

2026-12-30 기준판 `c0fc8c6cfe80fc2fa6aa626717eed815ebd336ce`과 [후보 빌드](builds.tsv)를 같은 입력과 글꼴로 비교했다.
Rust 코어는 `0d4169ac00c6cd7be06c300281c4740f7e61cc08`, Studio는 `49574189d1c2bcadd999060f29c2fa85f5c4dbff`이다.
macOS에서 Native Skia와 새로 빌드한 웹 WASM을 사용했다. WASM은 로컬
`scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt` 결과다.
시각 검증에서는 실제 글꼴을 공급했다. Rust 회귀의 개인 글꼴 격리와 구분한다.

## 편집과 글꼴

- [#11141 문단 끝 서식](11141-copy.tsv)에서 두 원본의 219자에 대한 본문과 칸의 차이가 각각 0자다.
- [#7944 거절한 HTML 표](../../../tech/investigations/oldest4_20261230/7944.md)는 세 가지 경로에서 문서 자원과 변경 표시를 보존했다.
- [#10851 그림 크기](../../../tech/investigations/oldest4_20261230/10851.md)는 실제 Chrome 조작 65개 검사를 통과했다.
- [#9663 반복 입력](9663-edits.tsv)은 수식 앞에 한 글자씩 두 번 입력하고 80자를 추가해 줄을 넘겼다. 같은 입력을 전체 조판했을 때의 SVG·수식 위치 및 HWP·HWPX 출력과 일치했다.
- [#9732 동명 서체 선택](9732-coverage.tsv)은 서로 다른 범위의 기존 시험 글꼴로 확인했다. [시험지 두 공급 순서](9732-order.tsv)의 첫 쪽은 [영문 파일 먼저](9732/en-hg/review_001.png)와 [한글 파일 먼저](9732/hg-en/review_001.png) 모두 100.00%다. 현재 시험지용 두 프로그램의 문자표는 동일해 제보 당시 조합과 조건이 다르다.
- [#5585 쪽수 원장](../../../tech/investigations/oldest4_20261230/5585.md)은 온새미로 HWPX와 독립 출력본을 다시 연결했다. 확인된 원본과 인쇄본 235쌍의 참조를 읽었다.

## 출력 대조

[수식 문서 전쪽 표](9663-pages.tsv)는 96 DPI, 한컴 2024 인쇄본, 2px 이웃 raw 실루엣의 표시값이다.
두 원본 모두 23쪽이며 기준판과 후보판의 PNG 92쌍이 일치했다. 표의 링크는 최저인 7쪽이다.

| 원본 | Native 검토 | 겹침 | fresh WASM 검토 | 겹침 |
| --- | ---: | --- | ---: | --- |
| 9월 교육 HWP | [98.18%](9663-education/native/review_007.png) | [보기](9663-education/native/overlay_007.png) | [98.12%](9663-education/wasm/review_007.png) | [보기](9663-education/wasm/overlay_007.png) |
| 9월 교육 HWPX | [98.34%](9663-education-hwpx/native/review_007.png) | [보기](9663-education-hwpx/native/overlay_007.png) | [98.28%](9663-education-hwpx/wasm/review_007.png) | [보기](9663-education-hwpx/wasm/overlay_007.png) |

[보호문서 24종](protected.tsv)에서 Native 2,632쪽과 fresh WASM 2,632쪽 모두 정본 및 기준판보다 낮은 쪽이 없다.
최저는 issue7905 native 2쪽 98.81%다.
편람 HWP·HWPX가 포함된다. sample10은 세 연결 그림을 공급하고 WASM 첫 쪽의 로고, 구성도, 인물 그림을 확인했다.
[기여자 공통 4종](common/)은 두 경로에서 모두 통과했다. 각 문서와 경로 아래에 전쪽 표, 검토 그림, 겹침 그림을 기록했다.
[Chrome 실제 화면](studio.tsv) 10개 사례에서 Canvas2D, CanvasKit 호환과 기본 모드 각각 요청한 경로로 동작했고 총 30쌍의 화면이 일치했다.

## 조사에 그친 항목

[#6662 그림 좌표](6662-images.tsv), [#10137 인쇄본 차이](../../../tech/investigations/oldest4_20261230/10137.md),
[#10823 공동 앵커](../../../tech/investigations/oldest4_20261230/10823.md),
[#11138 다단 빈 문단](../../../tech/investigations/oldest4_20261230/11138.md)는
원인 조사만 포함한다. 특히 #10823은 290쪽을 복구한 실험에서도 35쪽이 98% 미만이어서 해당 코드를 제외했다.

## 같은 점수를 받은 쪽의 색상 차이

[Native 198쪽](protected-rgb.tsv)에서는 기준판과 후보판의 RGB 값이 일부 달랐다.
이 쪽들의 렌더 트리 해시와 공식 raw 실루엣 표시값은 모두 동일했다.
표의 changed는 RGB 중 한 채널이라도 다른 픽셀 수, over_32는 차이가 32를 초과한 수,
peak는 최대 채널 차이다. dark는 모든 채널이 128 미만인 픽셀 수다.
흰색과 한 채널이라도 32를 초과해 다른 점을 잉크로 세어 두 그림의 한쪽에만 있는
점을 셌다. 마지막 두 열은 같은 방식으로 PDF와 대조한 픽셀 수다.
이 진단에는 이웃 허용을 적용하지 않았다. 2px 이웃을 허용하는 공식 점수는 그대로 유지했다.
