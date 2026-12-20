# #10416 가운데 선과 이중 물결선의 보존 검증

2026-12-16 · [이슈](https://github.com/edwardkim/rhwp/issues/10416) · [계획](../plans/task_m100_10416_impl.md)

## 재현과 판정

[기여자의 #10390](https://github.com/edwardkim/rhwp/pull/10390)은 비활성 모양의 취소선을 켜서 저장하는 문제를 해결했다.
병합 직전 `89a59ab8cf`과 병합 후 `11684e841d`에서 가운데 선과 이중 물결선을 잃는 HWPX 변환 경로는 같았다.
이번 보완은 병합 결과를 유지한다. 별도로 확인한 [#1402의 열거값 차이](https://github.com/edwardkim/rhwp/issues/1402#issuecomment-4692889254)와
[#10078의 HWP 5 취소선](https://github.com/edwardkim/rhwp/issues/10078)을 함께 검토했다.

[시험용 HWPX](../../samples/issue10416/character-lines.hwpx)는 빈 문서에 `가나다라마바사아자차`를 열 문단 입력한 뒤
글자 모양 참조와 선 속성을 나눠 설정한 합성 문서다. 한/글 2024에서 열어 [독립 인쇄](../../pdf/issue10416/character-lines-2024.pdf)와 HWP 변환을 했다.
이 문서를 열고 서식을 건드리지 않고 다시 저장해 `Contents/header.xml`을 대조했다.

| 글자 속성 | 원본 | devel 재저장 | 수정본 두 번째 저장 |
| --- | ---: | ---: | ---: |
| 가운데 선 `CENTER` | 2 | 0 | 2 |
| 밑줄과 취소선의 `DOUBLEWAVE` | 4 | 0 | 4 |
| 이전 rhwp가 쓴 별도 대조본의 `DOUBLE_WAVE` | 4 | 4 | `DOUBLEWAVE` 4 |

## 읽기와 표시, 저장

- HWPX 위치와 선 모양을 공통 변환표에서 읽는다. `CharShape`에 가운데 선과 취소선을 독립적으로 보존한다.
  두 선을 겹쳐 지정하면 화면용 `TextStyle`을 만드는 단계에서만 가운데 선을 우선한다. 가운데 선을 꺼도 원래 취소선의 모양과 색이 남는다.
  글자의 폭, 줄 높이, 쪽 나눔 계산은 변경하지 않았다.
- [한컴 변환 HWP의 글자 모양 레코드](../../tests/fixtures/char_shapes/issue_10416_hancom_records.bin)는
  DocInfo의 0부터 센 글자 모양 7~16을 레코드 헤더와 함께 순서대로 발췌한 780바이트다.
  [판정 근거](../tech/hwp_spec_errata.md#character-lines)에 따라 위치 2에서 비활성 모양과 복제된 취소선을 제외한다.
  한/글이 같은 위치에 두 속성을 동일한 모양과 색으로 합친 경우 원래의 두 편집 의도를 구분할 수 없다.
  rhwp가 명시적으로 두 선을 지정해서 저장한 경우는 다시 열어 각각 끌 수 있다.
- 한/글에서 추가로 선 모양 10종을 HWP로 변환하고 HWPX로 재저장했다.
  [글자 모양의 대응](../tech/owpml_conformance_observations.md)에 따라 HWP 모양 1은 `DOT`, 2는 `DASH`로 처리한다.
  3번 문단 앞 다섯 글자의 가운데 선을 껐을 때 나타나는 빨간 취소선에서 HWP와 HWPX 재인쇄 결과의 차이가 62픽셀에서 0픽셀로 줄었다.
  이중 물결선은 두 표기를 읽고 `DOUBLEWAVE`로 쓴다.
- Studio의 글자 모양 창에서 가운데 위치와 이중 물결선을 선택할 수 있다. Chrome에서 창을 열고 그대로 적용한 10건은 변경 속성이 비어 있었다.
  가운데 선 위에 취소선 지정, 가운데 선 해제, 가운데 이중 물결선 지정, 독립 취소선 해제 4건은 앞 다섯 글자만 바꾼 뒤 HWPX로 다시 열어 확인했다.
  이 검사는 실제 대화상자와 최적화 WASM을 연결해 실행했다.

## 반복 저장

[저장본별 대조표](assets/issue10416/roundtrip.tsv)의 입력 5종은 시험용 HWPX(input), 한컴 변환 HWP(hancom),
한컴 재저장 HWPX(hancomx), 기준 커밋이 이전 표기로 저장한 HWPX(legacy), 가운데 선과 취소선의 조합을 바꾼 HWPX(center)다.
각각 편집 없이 저장하거나(copy) 각 문단의 앞 다섯 글자만 편집한 뒤(edit) HWP와 HWPX로 두 번씩 저장하고 매번 재개방했다.
2·3·4·7번 문단의 선을 개별적으로 편집하고 5번 문단의 굵기 변경, 10번 문단의 취소선 켜기를 함께 확인했다.

- Native와 Chrome WASM 각각 40개 저장본에서 10개 문단의 0·5 위치를 비교했다. 위치, 켜짐 여부, 활성 모양, 색과 굵기 800건씩 모두 일치했다.
- 두 실행 환경 사이에서 40쌍의 글자 속성과 HWP의 글자 모양 레코드 20쌍, HWPX의 XML 글자 모양 20쌍이 같았다.
  HWPX 저장본은 본문이 실제로 참조하는 XML의 위치·모양·색도 환경별로 400곳씩 대조했다.
- 시험용 HWPX의 두 번째 무편집 저장본은 두 형식 모두 한컴 인쇄 기준과 픽셀 차이가 없었다.
  부분 편집본은 같은 편집을 한 HWP와 HWPX를 같은 한컴에서 인쇄한 뒤 96 DPI RGB로 비교했다.

## 화면 비교

[전쪽 TSV](assets/issue10416/pages.tsv)에서 원본(lines), 한컴 변환본(hancom·hancomx), 무편집 저장본(saved·savedx),
편집 저장본(edit·editx)은 모두 각 1쪽이다. Linux Native Skia와 Chrome 156의 최적화 WASM Canvas에서 각각 7쪽을 검사했다.
96 DPI에서 색상 경계 보정 전 2px 실루엣 일치율은 14행 모두 100.00%였다. 글꼴은 함초롬바탕
`HANBatang.ttf`(SHA-256 `c5d544769d832477d48b7318222b9c3c2eced25455f7ba9acb23060dcecac104`)을 사용했다.

| 대조 | Native Skia | WASM Canvas |
| --- | --- | --- |
| 원본 | [비교 그림](assets/issue10416/native-lines.png) | [비교 그림](assets/issue10416/wasm-lines.png) |
| 앞 다섯 글자 편집 | [비교 그림](assets/issue10416/native-editx.png) | [비교 그림](assets/issue10416/wasm-editx.png) |

확대하면 한컴의 이중 물결선이 더 촘촘하고 진하다. 두 선의 위치·종류·색과 편집 경계를 확인했으며 이 실루엣 점수는 픽셀 일치를 보장하지 않는다.
원본은 한/글 2024 13.0.0.4225 Hancom PDF 한 면에 한 쪽 인쇄이며 [영수증](assets/issue10416/print-receipts.json)의 전처리 값은 `none`이다.
한컴 변환 HWP와 재저장 HWP를 인쇄한 작업에는 `scripts_disabled`가 기록돼 그 결과는 보조 대조로만 사용했다.
정식 기준은 원본 HWPX의 독립 인쇄본이다.

## 기존 그림 밑줄의 회귀와 재검증

[#10238](https://github.com/edwardkim/rhwp/pull/10238)과 [수용 PR #10372](https://github.com/edwardkim/rhwp/pull/10372)의
[검토 기록](../pr/archives/pr_10238_review.md)을 확인했다. 보완 커밋 `4fe3629eea`는 그림이 있는 줄에 한해 HWP의 선 번호 1과 2를 서로 바꿨다.
`8e8219917c`에서 HWPX 입력도 HWP와 같은 번호로 읽게 되면서, HWPX 그림의 짧은 점선이 긴 파선으로 바뀌었다.
처음 실행한 전체 회귀 15,256건 중 [#10202의 재조판 검사](../../tests/cases/issue_10202_tac_picture_underline.rs)가 이 차이를 검출했다.
이때도 Native의 혼합 그림 문서 실루엣은 100.00%였으므로 선의 반복 간격을 따로 측정했다.

- `11601183d3`에서 그림이 있는 줄은 글자와 그림에 동일한 하강 거리만 전달하게 했다.
  선 번호는 그대로 공통 장식 계산에 전달한다. 위쪽 선과 그림이 있는 줄의 아래쪽 선은 한컴의 HWP 번호에 맞춰 펜을 선택한다.
  기존 검사와 허용치는 유지했다.
- [반복 간격](assets/issue10416/repeat.tsv)은 그림 밑줄 영역에서 청색과 적색의 차를 세로로 합산하고 96 DPI 가로 신호의 지배 주기를 구한 결과다.
  HWPX는 첫 보완 시 양쪽 7.452px에서 최종 2.400px가 됐다. HWP는 전후 2.400px였고 한컴 2020 출력은 두 형식 모두 2.399px였다.
  [확대 이미지](assets/issue10416/picture-underline.png)는 위에서부터 한컴, 첫 보완 Native, 최종 Native, 최종 WASM 순서다.
- [이전 검증과 동일한 글꼴 19개](../pr/assets/pr10238/target-fonts.tsv)를 지정 순서대로 공급했다.
  공고문 7쪽과 `qr-static.hwp`·`qr-mixed.hwpx` 각 1쪽은 [기존 Native](../pr/assets/pr10238/supply-native.tsv) 및
  [기존 WASM](../pr/assets/pr10238/supply-wasm.tsv)에서 확인한 점수와 PNG 해시가 모두 같았다.
  `qr-patterns.hwpx`의 최저값은 두 경로 모두 99.93%였다.
- 별도의 [위·아래 선 확대](assets/issue10416/top-bottom.png)는 왼쪽부터 한컴, Native, WASM 순서다.
  두 표본은 시험 문서의 모양을 `DOT`, `DASH`, `DASH_DOT`, `DASH_DOT_DOT`, `LONG_DASH`, `CIRCLE`,
  `DOUBLE_SLIM`, `SLIM_THICK`, `THICK_SLIM`, `SLIM_THICK_SLIM` 순으로 설정하고 취소선에도 같은 모양을 지정했다.
  한컴 2024 PDF에서 첫 두 줄의 파란 선은 위와 아래 모두 각각 약 2.879pt와 0.600pt 길이였다.
  [최종 대조표](assets/issue10416/controls.tsv)는 두 경로별로 기본 7쪽, 그림 10쪽, 위·아래 선 2쪽을 담는다.
  위·아래 선의 굵기와 간격 등 세부 렌더링에는 차이가 있다.

## 실행 환경과 자동 검사

기준 `11684e841d`에서 분기했다. 원본·영수증은 `84ba578456`, 서식 보존과 회귀 검사는 `8e8219917c`, 최종 제품 소스는 `11601183d3`이다.
Rust 1.93.1에서 빌드했다. 검증한 Native Skia 실행 파일 SHA-256은 `72380c90d0f124533f217b340a393001b6f61cfb54fedf1a4f2ec2a5562e1320`,
최적화된 브라우저 WASM은 `8a99f9878f2a42de728bf17ecc2df19f898bdca32c7f6c93a659cbcd97394876`이다.
회귀는 공개 글꼴 5개만 보이게 격리했다. 위의 한컴 글꼴 공급은 시각 대조에만 사용했다.

- [새 관계형 검사](../../tests/cases/issue_10416_character_lines.rs) 5건, #10390 선 켜기 4건, HWP 5 비활성 선 2건, #3500 글자 모양 12건, #10202 그림 밑줄 4건이 통과했다.
- Studio 전체 2,942건을 통과하고 TypeScript와 Vite 배포 빌드를 완료했다.
- 최초에 테스트 배정표가 달라 6개 모듈의 실행 수가 0건으로 집계됐다. 최종 소스에서 배정표를 다시 생성하고 모듈별 실행 수를 검증했다.
  Native Skia 라이브러리 4,037건, 통합 모듈 21개에서 220건이 통과했다. 테스트 배정 정책 24건과 단위 검사 개수 정책도 통과했다.
- 최종 `cargo nextest run --locked --cargo-profile release-test --tests --test-threads 8 --no-fail-fast`에서 55개 바이너리의 15,256건이 통과했다.
  기본 실행에서 제외된 46건은 빌드한 검사 바이너리의 `--ignored --list`와 건수가 같다.
  nextest 0.9.137은 권장 버전 0.9.140보다 낮고 CI 시간 관측 프로필의 `report-skipped` 설정을 읽지 못한다. 이번 실행에는 기본 프로필을 사용했다.
- `cargo fmt --all -- --check`, 호스트의 `cargo clippy --locked --all-targets -- -D warnings`와
  `cargo clippy --locked -p rhwp --lib --target wasm32-unknown-unknown -- -D warnings`가 통과했다.
- `cargo clippy --locked -- -D warnings`, `cargo build --locked --workspace`, `cargo clippy --locked --workspace --all-targets -- -D warnings` 및 최종 테스트 배정표 검사도 통과했다.
- [한컴 독립 인쇄 기록](assets/issue10416/control-print-receipts.json) 4건을 추가로 확인하고 영수증 색인·등록·검증 검사 20건을 통과했다.

## 2026-12-17 제출 전 검증

[기여자에게 별도 이슈를 안내](https://github.com/edwardkim/rhwp/pull/10390#issuecomment-7767942234)하고 #10390의 병합 상태를 유지했다.
[후보 검증 기록](../pr/assets/issue_10416_character_lines/README.md)에 실행 파일과 실제 저장본, 대조 자료 및 정본 판정을 기록했다.
원본 HWPX의 가운데 선 2개와 이중 물결선 4개는 Native와 브라우저에서 모두 보존됐다.

보호 문서 24종의 Native와 브라우저 각 2,632쪽은 `devel`과 후보의 점수와 PNG가 모두 같다.
정본 대비 기존 미달은 Native 430쪽과 브라우저 210쪽이다. 농업직업교육 보고서에는 두 빌드 모두 같은 대체 글꼴을 썼다.
[하한 조정 없는 판정](../pr/assets/issue_10416_character_lines/numeric-review.json)은 `re_review_required`다.
정본과 허용 목록을 변경하지 않았다.
