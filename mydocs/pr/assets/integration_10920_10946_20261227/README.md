# 표 경계·그림·연속 입력·숨은 탭 통합 검증

## 범위와 재현 조건

`upstream/devel` `5b180ce8d7772227a3bf285ff3c542149c748371`에서 원 PR 6건의 13커밋을 순서대로 적용했다. [커밋과 트리 대응](applied.tsv)에서 각 단계의 체리픽 결과와 충돌 시뮬레이션의 트리 일치를 확인했다. [원 head와 산출물 SHA-256](conditions.json)에 입력, 독립 PDF, 글꼴 공급 순서와 바이너리를 기록했다. 두 Draft와 착수 후 생긴 PR은 제외했다.

| 원 PR | 검토한 동작과 반례 |
| --- | --- |
| [#10920](../../archives/pr_10920_review.md) | 숨겨진 탭의 진행률 대기, 대기 중 숨김 전환, 보이는 탭의 두 프레임 또는 50ms 완료, 리스너 해제 |
| [#10941](../../archives/pr_10941_review.md) | 한 칸 부모 표 안에서 줄 위치가 되감기는 행의 분할, 이어지는 행의 위치, 앞쪽에 남은 공백 줄, 링크 유무에 따른 첫 공백 |
| [#10942](../../archives/pr_10942_review.md) | OLE 채움, 그림 위 여백, 캡션 시작점, [초기 한글 문서의 글머리표 전진 보정](analysis.md) |
| [#10943](../../archives/pr_10943_review.md) | 본문 첫 조합 취소 시 구역 재사용과 전체 복원 대조, 본문 구역이 불분명한 경우의 기존 경로 |
| [#10944](../../archives/pr_10944_review.md) | 기존 본문 앞 연속 입력 때 같은 미주 배치 재사용, 단 너비·소유자·분할이 달라질 때의 재계산 |
| [#10946](../../archives/pr_10946_review.md) | 본문 서식 예약, 한글 미리보기·확정·취소, 교정 범위, 실행 취소와 저장·재열기, 셀의 빈 선택 거부 |

## 원 PR과 대조

두 HWP 모두 저장소의 데스크톱 한컴 2020 Hancom PDF 인쇄본을 사용했다. 96 DPI, 조판 세대 2022, 2px 이웃, 색상 경계 보정 전 `silhouette_raw_match_percent`의 소수 둘째 자리 표시값으로 비교했다. 두 쪽을 한 장에 인쇄할 수 있는 문서도 이 비교에서는 독립 1-up 인쇄본의 쪽수와 전쪽 실루엣으로 대응을 검증했다. 프로그램을 명시한 전용 글꼴 경로를 사용했고 최소 글꼴 회귀 환경을 시각 검증에 사용하지 않았다.

| 문서 | 쪽수 | Native 최저 | fresh WASM 최저 | 원 head 동일 조건 대비 하락 |
| --- | ---: | ---: | ---: | ---: |
| [도로 위계](../../../../samples/docs873/road-hierarchy.hwp) · [인쇄본](../../../../pdf/docs873/road-hierarchy-2020.pdf) | 96 | [51쪽 98.71%](road-native.tsv) | [51쪽 98.70%](road-wasm.tsv) | 0 / 0 |
| [한 칸 중첩 표](../../../../samples/issue10914/one-cell-row-list-table.hwp) · [인쇄본](../../../../pdf/issue10914/one-cell-row-list-table-2020.pdf) | 10 | [3쪽 98.61%](table-native.tsv) | [3쪽 98.58%](table-wasm.tsv) | 0 / 0 |

[Visual Sweep 원본 TSV 12개와 해시](tsv-inventory.tsv)를 보존했다. 비교표의 devel, submitted, same_host_original, candidate 열은 각각 고정 기준판, 작성자 제출값, 동일 Mac에서 원 PR head를 단독 빌드해 측정한 값, 통합 결과다. 제출값보다 낮았던 쪽을 원 head와 동일 조건으로 다시 비교했다. [제출표보다 낮아 재검사한 116건](rechecked.tsv)은 도로 Native 48건과 WASM 66건, 중첩 표 WASM 2건이다. 같은 조건에서 원 PR과 통합 결과의 PNG가 116건 모두 일치했다. 원격의 정확한 글꼴 프로그램과 브라우저 환경 차이 중 어느 항목에서 달라졌는지는 특정하지 못했다.

- 도로 보고서는 제출값보다 Native 48쪽과 WASM 66쪽이 낮았다. 두 경로 모두 원 head를 같은 환경에서 재측정하자 15쪽을 제외한 95쪽의 PNG가 통합본과 바이트 단위로 일치했다. 15쪽은 제출 92.65 / 92.78%, 같은 환경 원 head 92.87 / 93.00%, 통합 99.74 / 99.82%다. 21쪽의 제출 Native 97.54%는 기준판·원 head·통합본 모두 99.17%로 재현됐다. Native 45·46쪽은 그림의 틀과 위치가 맞고 본문 괄호 주변에 미세한 픽셀 차이가 남았다.
- 한 칸 중첩 표 7쪽은 기준판 29.11 / 29.05%에서 두 경로 모두 100.00%가 됐다. WASM 1·10쪽은 제출 100.00 / 99.52%, 같은 환경 원 head와 통합본은 모두 98.95 / 99.44%다. 두 경로 모두 전쪽 PNG가 원 head와 일치했다. 10쪽의 이어진 행에 약 1.9px 높이 차이가 남는다는 원 보고를 기록한다. 별도 빌드에서 두 원 PR의 CLI 해시가 같아진 최초 결과를 폐기하고 #10941의 라이브러리와 CLI를 새로 컴파일한 뒤 재측정했다.
- [추가 SVG 비교](supplement.tsv)는 공개 견본의 원문과 그림 위치가 바뀐 문서 7개를 확인한 결과다. 표 원문은 13쪽에서 12쪽이 됐고, 그림 문서는 7개 모두 쪽수가 유지됐다. 원 head와 통합본 사이 SVG 차이는 없었다. 이 추가 검사는 독립 Print 점수에 포함하지 않았다. 비공개 원문은 게시하지 않았다.

## 보정 경계와 검증 순서

1. `1fc909bc87`에서 U+2022 전진을 고쳤다. 첫 적용 때 #8856의 전각 유지 검사 2건과 #8483의 문장 분리 검사가 실패했다. #8483은 92쪽 끝 ‘관’이 93쪽으로 밀렸다. `29de188815`에서 장평 축소와 양의 자간이 함께 있는 경우로 한정했다. 92·93쪽은 기준판·원 PR·보정본의 SVG 해시가 각각 같아졌으며 기존 회귀 기대값은 유지했다.
2. `6b3a18fbfd`에서 내부 폭 선택 정보를 JSON에서 제외하고 실제 글머리표의 직렬화 회귀를 보강했다. 보호 전쪽 검사는 조판 코드 `29de188815`의 두 빌드를 사용했다. 이후 제품 코드 차이는 직렬화 속성 한 줄이다. 새 Native·WASM 빌드로 주장 문서 212쪽 PNG와 TSV가 모두 일치하는지 재검사했다. 같은 이미지의 review·overlay는 기존 상세 실행에서 가져왔다.
3. 첫 전체 회귀와 Skia CLI 빌드를 겹쳐 실행했을 때 기본 기능을 전제한 #8150 두 검사와 #10231 한 검사에서 실행 파일이 바뀌었다. 이후 기본 회귀 중에는 같은 경로의 CLI 빌드를 분리했다. 인쇄본 등록 후 모아 찍기 선언을 확인하는 검사가 실패해 `0f13ebb2ab`에서 두 TSV와 해시를 연결했다. 기준을 낮추지 않고 17개 쪽수 검사와 전체 회귀를 다시 실행했다.

## 보호문서

[보호 전쪽 5,264행](protected.tsv)은 [공식 표](../visual-protected-baseline/final.tsv)의 24개 문서에 대해 입력·PDF·조판 세대·DPI와 [글꼴 공급 조건](../../../verification/protected-font-supply/manifest.json)을 대조했다. HWP·HWPX 편람은 각각 383쪽이며 Native 최저 99.97%, WASM 최저 99.96%다. 두 원 PR이 제출한 편람 Native 383쪽의 값도 모두 일치했다. 중복 편람 검사는 생략했다. sample10 WASM에는 oracle.gif, rdb02.gif, s1.jpg 연결 자료를 지정했다.

- 5,263쪽은 공식값과 같고 상승은 없다. 농업직업교육 보고서 WASM 211쪽은 정본 99.85%, [고정 devel](agri-194-257-base.tsv) 99.84%, [후보](agri-194-257-final.tsv) 99.84%다. 전쪽·194~257쪽·단쪽의 211쪽 PNG 해시가 같았다. [환경별 판정 절차](../../../manual/verification/visual_verification_governance.md)에 따라 리뷰 하한만 99.84%를 적용하고 정본은 유지했다. [기준판 대조](agri-base-review-211.png) · [보정본 대조](agri-final-review-211.png) · [겹쳐 보기](agri-final-overlay-211.png).
- 사양서 Native에서 자동 글꼴 공급이 Hancom Sans SemiBold에 한컴바탕을 추가하여 환경 JSON 검사에 걸렸다. 정본의 열 개 글꼴만 순서대로 지정하고 별도 매핑 없이 `export-png --profile print --dpi 96 --scale 1.0 --compat 2022`로 71쪽을 직접 출력했다. 자동 공급본과 전쪽 PNG 해시가 일치하고 최저 99.92%였다. 기존 한컴 공식 PDF와 글꼴 등록 자료를 유지했다.

## 로컬 검증과 재현

- 코드 후보는 `6b3a18fbfdc27afd693715f12775093b2fa25c0e`다. 인쇄 근거를 연결한 `0f13ebb2ab`까지 반영한 뒤 기본 기능의 전체 검사를 마쳤다. macOS의 검토 전용 Cargo 경로에서 최소 글꼴 격리 사전 검사 1건, 관련 검사 115건, 독립 쪽수 검사 17건, 인쇄 근거 도구 18건이 통과했다.
- `cargo fmt --all -- --check`, Rust 검사 목록 준비와 기준판 대비 확인을 거쳤다. 격리 환경에서 `cargo nextest run --locked --cargo-profile release-test --tests --test-threads 6 --no-fail-fast`를 실행해 16,281건 통과, 43건 제외, 실패 0건을 확인했다.
- 시각 검증은 `cargo build --profile release-test --locked --features native-skia --bin rhwp`와 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt`의 로컬 빌드를 사용했다. Docker 최적화 빌드는 실행하지 않았다.
- `samples/3-11월_실전_통합_2022.hwp`를 Node에서 WASM으로 열고 첫 문단 맨 앞에 ‘가’, 다시 맨 앞에 ‘나’를 삽입했다. 기준판은 1,102.347 / 819.279ms, 통합본은 797.624 / 2.047ms였다. 처음과 두 편집 직후 모두 21쪽이며 두 번째 입력 후 21쪽의 SVG 해시가 기준판과 일치했다. 빌드와 병행한 단발 측정이다.
- Studio의 `npm test`에서 3,089건 통과, 2건 제외를 확인했다. 이후 들어온 #10952를 포함한 `63b45df711f4c6dd42805ca0a313eba2854337f6`과 `0f13ebb2ab`의 병합 트리 `c160248f2506e292da04f51e7d092504538e368e`에는 충돌이 없었다. 공통 파일 `rhwp-studio/src/main.ts`에서 문서 교체 이벤트와 진행률 대기의 변경 지점이 분리돼 있다. 이 트리에서 TypeScript 기본·단위검사 설정과 Studio 검사 3,108건이 통과했다. 2건은 제외됐다. Chrome 159에서 숨김 상태를 모의한 50회 호출의 추가 애니메이션 프레임과 타이머는 모두 0건이었다.


## 이미지 판독 보조값

[쪽별 원시 지표](diagnostics.tsv)에서 flagged는 표 두 경로 각각 0/10, 도로 두 경로 각각 0/96이다. 평균 pixel match와 visual_accuracy_proxy_percent는 표 Native 96.90402%·51.11885%, WASM 97.06353%·53.12323%, 도로 Native 96.42037%·40.86349%, WASM 96.46725%·42.39997%다. 이 두 지표는 자동 비교의 보조값이다. 판정은 위 raw 실루엣과 쪽별 행 소속, 그림 틀, 본문 간격을 대조한 결과에 따랐다.
- 새 입력 두 문서 `samples/docs873/road-hierarchy.hwp`와 `samples/issue10914/one-cell-row-list-table.hwp`를 `RHWP_SECURITY_SWEEP_SAMPLES_JSON`으로 명시하여 security_corpus_regression을 별도로 실행했다. 6 tests run: 6 passed, 16318 skipped

## 나머지 실행 결과

- 최소 글꼴 환경에서 CI의 Native Skia 라이브러리와 21개 대상 필터를 순서대로 실행했다. 합계 4,260건 통과, 11건 제외, 실패 0건이다. 별도 문서 검사는 8건 통과, 3건 제외다.
- `cargo clippy --locked -- -D warnings`, wasm32 라이브러리 Clippy, `cargo build --locked --workspace`, workspace 전체 대상 Clippy를 통과했다. 단위 검사 계층은 4,091건, 검사 목록은 3,154개 소스와 48개 대상이다.
- 독립 PDF 두 파일의 pdfinfo에서 Creator는 Hwp 2020 11.0.0.9172, Producer는 Hancom PDF 1.3.0.550이었다. Visual Sweep에 `--compat 2022 --dpi 96 --embed-fonts=full --font-path`로 문서별 글꼴 경로를 전달했다. 렌더 트리의 기호와 본문 관계를 검사하며 기존 쪽수·전각 회귀의 기대값을 낮추지 않았다.
