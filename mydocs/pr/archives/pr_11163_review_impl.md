# [#11163](https://github.com/edwardkim/rhwp/pull/11163) 통합 및 후속 처리 계획

## 적용 범위

원 PR 5건을 저자 정보와 함께 유지한다. [원본과 체리픽 대응](../assets/layout5-20261229/picks.tsv) 및 [리베이스된 네 커밋 확인](../assets/layout5-20261229/recheck/11115-patches.tsv)을 따른다. 작업지시자는 글상자 회귀를 보정하고 재검증한 후 통과 시 병합과 원 PR 종료까지 승인했다. 붙여넣기와 빈 문단의 쪽 나눔을 다루는 [#11109](https://github.com/edwardkim/rhwp/pull/11109)와 [#11114](https://github.com/edwardkim/rhwp/pull/11114)는 별도 검토다.

## 적용 순서

| 커밋 | 변경 |
|---|---|
| [7d42faac9bc1](https://github.com/edwardkim/rhwp/commit/7d42faac9bc141fe2035b03a5e9c1f82df244d96) | 문서 #884: 쪽 끝 어울림 그림, 빈 각주, 글상자 글머리표, 가로 막대 차트, 나뉜 걸침 칸을 한글 인쇄본에 맞춘다 |
| [f1f57c818b5b](https://github.com/edwardkim/rhwp/commit/f1f57c818b5bda8264ee901db9031e43391525f7) | 문서 #866: 나뉜 칸의 중첩 표 제목 행을 한 번만 더하고 한 칸 표 조각의 상자와 글자 폭을 한글 인쇄본에 맞춘다 |
| [e6c2e965f0cc](https://github.com/edwardkim/rhwp/commit/e6c2e965f0ccebe7b3e8c2e6290a62fc686bacfa) | 수정: 칸 줄이 쪽 경계에서 되감긴 한 행 표를 나눠 배치 (#11062) |
| [3df77a52c26d](https://github.com/edwardkim/rhwp/commit/3df77a52c26d6a7648843653ce22d39fd5839103) | 문서 #806·#850: 한 문단의 겹친 그림을 아래로 쌓고 쪽 기준 어울림 표의 첫 조각과 끝 조각 뒤 빈 줄을 한글 인쇄본에 맞춘다 |
| [3f02efd4f27a](https://github.com/edwardkim/rhwp/commit/3f02efd4f27a842879e8f985af7322770b29ce84) | 문서 #1230: 낡은 줄 나눔의 수식을 앞 글과 한 줄에 놓고 2024 인쇄의 JPEG 원본 색 조건을 더한다 |
| [d06954bd5607](https://github.com/edwardkim/rhwp/commit/d06954bd5607c344a029291ee1e72bb8432e4c41) | 문서 #806·#850·#1230: 한글 2020 인쇄본으로 기준 PDF를 바꾸고 색 비교와 넘침 기준표를 고친다 |
| [742f267ba342](https://github.com/edwardkim/rhwp/commit/742f267ba342dad71d81ffdeea23048fc1796aa5) | 문서 #806·#850·#1230: 전쪽 측정값과 비교 그림을 남긴다 |
| [2cf1119d0722](https://github.com/edwardkim/rhwp/commit/2cf1119d072258aab2b4c3ce95088ff1484cf634) | fix(layout): 겹침 금지 그림 사이의 빈 공간을 보존한다 (#11115) |
| [ddd67fa81ec6](https://github.com/edwardkim/rhwp/commit/ddd67fa81ec6d6749d5cefe627b9cb2471c93ea8) | fix(chart): 가로 막대 축의 글꼴별 기준선을 적용한다 (#11096) |
| [dd0c2c6945f4](https://github.com/edwardkim/rhwp/commit/dd0c2c6945f43009f758179dc2c125cc390068d8) | fix(layout): 레이아웃 호환 플래그가 없는 워드 대상 문서의 표 뒤에 빈 줄을 더하지 않는다 (#11105) |
| [c43d3de348f0](https://github.com/edwardkim/rhwp/commit/c43d3de348f0e3700878e49ffbaad6174073df7f) | test(visual): 레이아웃 플래그가 없는 워드 대상 문서의 한글 2024 비교 자료를 더한다 (#11105) |
| [7991a2a824e3](https://github.com/edwardkim/rhwp/commit/7991a2a824e37493b5dcf8176ffe33f8e20a5d05) | test(layout): 그림 사이의 빈 공간과 워드 호환 줄 간격을 한글 인쇄본으로 검증한다 |
| [30482525559a](https://github.com/edwardkim/rhwp/commit/30482525559af96f5529079423567bfe898011f5) | merge: #11154 분할 표 함수에서 반복 제목행을 한 번만 예약한다 |
| [2cd70e09a67a](https://github.com/edwardkim/rhwp/commit/2cd70e09a67a3bdac77af285c6e817b698d1e463) | 검토: 조판 원 PR 5건의 통합 대조와 재검증 결과 |
| [0c7d7a233005](https://github.com/edwardkim/rhwp/commit/0c7d7a233005bbfe9e114c6ac99e82d2b3aa22eb) | 검사: 문서 #1230의 본문 넘침 기록을 #885 앞으로 옮겨 #11165의 추가 항목과 충돌 해소 |
| [14a0f1d1c34a](https://github.com/edwardkim/rhwp/commit/14a0f1d1c34a84430033d68d04c87cec2eb9843c) | 병합: 최신 devel의 분할 표 함수에 첫 조각 위치와 중간 칸 높이 판정을 보존 |
| [d08b9f011a00](https://github.com/edwardkim/rhwp/commit/d08b9f011a00c8bd40501f59a3c35f1412c3bedc) | 병합: #11216의 저장 글줄 폭 판정과 표·차트·워드 호환 보정 통합 |
| [e040ff4f0e07](https://github.com/edwardkim/rhwp/commit/e040ff4f0e0785b202c2e361adaa1d9c24764d2f) | 검사: 확대 후 저장한 글상자의 본문 줄과 안내 줄 높이 보존 |

## 병합과 정리

1. 기준판 [32f55760186d](https://github.com/edwardkim/rhwp/commit/32f55760186d68482cc334ac1ddedfa9344b5fec)에 들어온 표 함수 분리와 글상자 폭 판정을 보존했다. 표의 첫 조각은 page_anchored_square_first_fragment_advance_px에서 산출한 높이를 예산과 resolve_partial_opening_y_start에서 함께 쓴다. resolve_partial_center_frames에서 여러 열과 독립 한 칸의 컷 조건을 분리했다. 워드 줄 규칙은 word_line_factors로 판정하고 독립 줄 높이 검사를 유지한다. 차트는 고정 글꼴 수치 대신 저장 캐시와 글꼴별 메트릭을 사용한다.
2. 원 PR별 검토 문서와 [전쪽 대조](../assets/layout5-20261229/recheck/README.md)를 확인했다. [e040ff4f0e07](https://github.com/edwardkim/rhwp/commit/e040ff4f0e0785b202c2e361adaa1d9c24764d2f)에서 성공 34건, 건너뜀 8건, 실패 0건. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52889693395/job/163751069237) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52889693408) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52889693389) · [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52894467101)
3. 기록 커밋과 최신 devel의 병합 트리, 링크 및 필수 검사를 다시 확인한다. 변경 요청이나 회귀가 생기면 중단한다. 통합판만 일반 병합하고 병합 SHA를 확인한다.
4. 실행 시간 자료 게시를 점검하고 devel을 동기화한다. 병합된 증거의 해시를 확인한 뒤 [#11062](https://github.com/edwardkim/rhwp/issues/11062)와 [#11105](https://github.com/edwardkim/rhwp/issues/11105)에 검증 결과를 남기고 해결 상태를 확인한다.
5. 원 PR마다 해당 커밋에 Comment 리뷰로 결과와 이미지, 병합 SHA를 남긴다. 사용자와 팀 리뷰 요청이 비었는지 확인한 뒤 종료한다. 기여자 브랜치는 유지한다. 진행 중인 작업을 보호하며 임시 작업 사본과 검증 파일을 정리한다.

## 되돌림 범위

병합 전에는 원 PR을 열어 두고 잘못된 통합 변경만 고친다. 병합 후에는 문제를 재현하고 병합 커밋의 첫 부모 대비 변경을 기준으로 복구 PR을 검토한다. 이미 devel에 들어온 글상자와 표 변경은 유지한다.
