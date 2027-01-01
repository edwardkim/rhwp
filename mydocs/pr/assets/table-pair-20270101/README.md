# 표 붙이기 및 행 분할 통합 검증

2027-01-01 KST에 [#11109 검토](../../archives/pr_11109_review.md)와 [#11114 검토](../../archives/pr_11114_review.md)를 함께 진행했다. 검증한 Rust 코드 후보는 `f9b515af07178842497421b0840b237a66938d24`다. 그 뒤에는 검토 기록과 증적만 추가한다.

## 기준과 재현

- 편집 비교 기준은 `c2f5989a5f7e92fed07464880f28bef6e76f5c1b`이다. #11269의 확장 설정 반영 후 `edf99d495816490330344e90a1c3076bffb9af44`로 재정렬했다. Rust 엔진은 같으며 이 기준으로 출력 도구를 고정했다. 확장 설정 23건, Studio 로그와 설정 12건을 재실행했다.
- 제출 시점의 기준판 `a28e2f40612c93b4f44e0a8951ea05490020f353`까지 추가된 #11285·#11288·#11294·#11299·#11303은 Studio 입력 처리, 공유 TypeScript 및 문서를 변경했다. 병합 시뮬레이션 결과에서 Rust·테스트·검증 입력·스크립트·Cargo 의존성은 후보와 같다. 이 기준의 manifest와 unit-tier 정책 검사도 통과했다.
- macOS arm64, rustc 1.93.1, Native Skia release-test와 새로 빌드한 release 표준 web WASM을 사용했다. Native CLI SHA-256은 `9de8d15f1925df819e7513aa0666cef5b742b6c830c7df70abb2efb8b034020c`, WASM은 `a5a555d67be3c8260eddaef6ca6469fd0584227aec9441dbf54abc268656c8f7`이다.

## 표 편집과 반복 저장

[편집 결과](edits.tsv)의 각 칸은 편집 직후 / Studio 어댑터 HWP / 일반 HWP / HWPX / 일반 HWP 재저장 / HWPX 재저장 순의 쪽수다.
`base`는 기준판, `pair`는 최종 보정본이다. 기대 쪽수는 원 PR에서 제시한 한글 2024 인쇄 결과다.

| 붙이기 | 기준판 | 후보 | 남은 차이 |
| --- | ---: | ---: | --- |
| 편집 직후 | 8/13 | 10/13 | #8352 19/20, #10147 1/2, #10019 22/21 (실제/기대) |
| Studio HWP | 12/13 | 13/13 | 없음 |
| 일반 HWP와 재저장 | 11/13 | 11/13 | #9223 5/4, #10147 1/2 |
| HWPX와 재저장 | 12/13 | 13/13 | 없음 |

후보에서 새 표 삽입과 붙이기의 결과는 문서별로 여섯 경로가 일치한다. #11108의 편집 화면과 일반 HWP에서 남은 기존 쪽수 차이까지 해결했다고 판단하지 않았다.
저장 레코드 구조, Studio 명령 이력 및 사용자 인터페이스는 바꾸지 않았다. 실제 엔진의 편집·저장·재열기와 새 WASM의 스냅샷 저장·복원을 확인했다. 안내서 3행 삽입과 `kps-ai.hwp`·#5699 붙이기에서 이전 상태 복원 및 재적용 후 각각 쪽수와 첫 네 쪽의 SVG가 일치했다. Studio 화면의 키 입력 E2E와 구분한다.

[행 분할 기록](rows.tsv)의 `base`, `pair`, `corrected`는 각각 기준판, 기여자 수정만 적용한 통합판, 최종 보정본이다. `load-base`와 `load-pair`는 다른 시점의 엔진이 저장한 HWP를 여는 경로다. 3행 일반 HWP는 기여자 수정만 적용하면 92쪽·로고 2쪽이고 보정 후 93쪽·로고 3쪽이다.

## 시각 검토

`scripts/visual_sweep.py`의 print, 96 DPI, 색상 경계 보정 전 2px `silhouette_raw_match_percent`를 사용했다. 공개 비교 문서는 compat 2024에서 두 출력 경로의 전쪽 TSV와 별도 전체 비교 패널을 만들었다. [입력·PDF·TSV·manifest·대표 그림 해시](sources.tsv)와 [페이지별 결과](scores.tsv)를 함께 확인했다. 글꼴 집합은 파일 SHA-256을 정렬하고 줄바꿈으로 연결해 해시했다.

| 원 PR | 제출 Native TSV | 제출 WASM TSV | 최종 raw 최저 | 판독 |
| --- | --- | --- | ---: | --- |
| #11109 | [2쪽](../pasted-table-heights/pasted-table-heights-native-silhouette.tsv) | [2쪽](../pasted-table-heights/pasted-table-heights-wasm-silhouette.tsv) | 100.00% | [Native](paste-native-p1.png) · [WASM](paste-wasm-p1.png) |
| #11114 | [2쪽](../rowbreak-empty-host/rowbreak-empty-host-native-silhouette.tsv) | [2쪽](../rowbreak-empty-host/rowbreak-empty-host-wasm-silhouette.tsv) | 100.00% | [Native](empty-native-p1.png) · [WASM](empty-wasm-p1.png) |

제출 TSV 네 파일이 후보와 바이트 단위로 같아 기존 파일을 연결했다. 8개 비교에서 누락·하락·자동 검토 후보는 0건이며 full sweep의 gate가 모두 passed다. 그림에서 표 경계, 글자 순서, 이어받기, 도구의 한글 라벨과 범례를 읽었다. 2px 실루엣의 일치는 픽셀 일치와 구별한다. 글자 획과 테두리 농도 차이가 남아 픽셀 일치율은 95.95~98.22%, 잉크 기준 보조값은 19.33~37.46%다.

### 실물과 대조군

[안내서 저장본과 참조 PDF의 해시](guide-inputs.tsv) · [대조군 전쪽 출력](controls.tsv)

- 안내서는 이전에 같은 편집 절차로 만든 한글 2024 인쇄본의 보존된 쪽별 이미지와 기존 해시를 확인해 보조 대조에 썼다. 이번 저장본을 한글로 다시 인쇄한 결과와 구분한다. 기준판과 최종 후보가 각각 저장한 HWP를 **같은 최종 엔진**으로 열었다. 92+93+93쪽을 두 경로로 대조한 556행에서 각각 출력 PNG가 일치했다. Native 최저 96.03%, WASM 최저 93.01%다. 표지 제목과 날짜의 글자 굵기 차이가 보인다. 첫 행과 다음 쪽의 나머지 행, 날짜와 로고의 순서를 확인했다. 3·4행의 로고가 있는 3쪽은 양쪽 100.00%다.
- #10877의 [원본](../../../../samples/issue10877/cover-reset-footer-logo.hwp)과 [한글 2020 인쇄본](../../../../pdf/issue10877/cover-reset-footer-logo-2020.pdf)은 compat 2022로 기준 엔진과 후보 엔진을 각각 실행했다. 5쪽씩 두 경로 모두 같은 쪽의 출력 PNG가 일치했다. 최소값은 Native 93.44%, WASM 95.54%다. 제목의 둘째 쪽 시작, 꼬리말 그림과 4·5쪽의 번호 7·8을 확인했다.

### 정본 보호

[정본](../visual-protected-baseline/final.tsv)과 [후보 전쪽 비교](protected.tsv)에서 Native·fresh WASM 각각 24개 조건, 2,632쪽을 확인했다. 기준 파일 SHA-256은 `9509514dad1b4aea4917393d58ebfd3c25daf24e35f6db8c624d4b5834652da6`이다. 편람 HWPX Native 383쪽 최저 99.97%, WASM 최저 99.96%다.

[공급 조건](../../../verification/protected-font-supply/manifest.json)에 따라 제외 목록과 수식 글꼴 HYHWPEQ.TTF 1.13을 확인했다. 농업 문서는 MG.TTF 부재로 #10981에서 사용한 공개 문화돋움(`589989a952c1edc6b9942e4064dfd3e91b5573a8602804dbc048aad0086e372f`)을 양쪽에 공급했다. 중첩 표 Native 8쪽의 일반·굵은 HY Junggothic 요청은 모두 시스템 HCR Dotum으로 해석됐다. sample10은 연결 그림 3개와 WASM의 763쪽을 확인했다.

정본 아래인 Native 106행과 WASM 21행만 고정한 devel에서 같은 입력·인쇄본·글꼴·출력 조건으로 따로 측정했다. 127행 모두 후보와 기준판의 raw, 출력 PNG 및 참조 쪽 PNG 해시가 일치했다. 해당 환경의 기준판 하한보다 낮은 쪽은 없다. 나머지 행의 대조 열은 `-`로 표시했다.

## 로컬 실행 결과

개인 글꼴 접근 차단과 공식 Happiness Sans fixture 읽기, 노출 목록 및 `review_font_preflight.py isolated`를 확인했다. 회귀는 최소 글꼴 환경, 인쇄 비교는 문서별 공급 환경에서 진행했다.

| 실행 | 결과 |
| --- | --- |
| `cargo fmt --all -- --check`, `cargo build --locked --workspace`, 기본·WASM lib·workspace all-targets Clippy (`-D warnings`) | 모두 종료 0 |
| `rust-test-suite-manifest.mjs --prepare` 및 `--check --base-ref`, `rust-unit-test-tiers.mjs --check --base-ref` | 종료 0, 3,279개 소스와 48개 integration target, 단위 검사 4,091건 |
| 편집, 재열기, 빈 문단, 표지, 이월 반례 등 집중 검사 | 41건 성공, 실패·제외 0건 |
| `scripts/review_nextest.py`를 통한 `cargo nextest run --locked --cargo-profile release-test --tests --no-fail-fast` | 종료 0, 16,903건 성공, 실패 0건. 목록 16,946건 중 ignored 43건 |
| `cargo test --locked --profile release-test --features native-skia --lib` 및 CI의 `run-rust-test.mjs --cargo-test` 21개 | 모두 종료 0. 라이브러리 4,038건 성공·11건 제외, 통합 224건 성공·제외 0건. [모듈별 수](skia.tsv) |

중간 후보에서 공유 CLI 교체와 겹친 검사 7건과 제목 회귀 2건이 실패했다. CLI를 고정하고 제목 분기를 보정한 뒤 전체를 다시 실행했다. 최종 실행에서 #4149 커서 지연 분해 검사는 성공했지만 nextest가 LEAK로 표시했다. 같은 프로필에서 이 검사만 다시 실행한 결과는 1건 성공, 경고 0건이었다. 두 PR의 신규 검사 5건은 suite 020과 023에서 실제 실행됐다.

## 병합 시뮬레이션

코드 후보와 각 대상의 고정 SHA에 `git merge-tree --write-tree`를 실행했다. 모두 종료 0, 충돌 파일 0개다. 아래에는 각 실행의 출력 트리를 기록했다.

| 대상 | 대상 SHA | 출력 트리 |
| --- | --- | --- |
| devel | `a28e2f40612c93b4f44e0a8951ea05490020f353` | `07dcfa478ae3c87942c1c8e7ff8ff79b4a0b3ab4` |
| #11271 | `6e48933b2f65a68e9c192449f1494fa567bf819b` | `c561553794dbb9094910851d144a547e7a0ebb16` |
| #11256 | `75adce4459143884c3627a0f5939873072488b67` | `7f459fc0cfdae735fe28621a2ef21bb5ca6e3f06` |
