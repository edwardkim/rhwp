# 미주 재생과 수식 공유 검증

2026-12-13~14 KST에 [#10268 수식 공유](../../archives/pr_10268_review.md)와 [#10278 미주 판정](../../archives/pr_10278_review.md)을 함께 대조했다. 두 원 PR 모두 #10177의 일부를 다룬다.

수식의 공유 여부와 미주의 재사용 판정이 달라질 수 있는 입력을 검사했다. 기준판과 비교한 결과 목표 318행과 보호 5,264행에서 점수 하락, 출력 PNG 차이, 쪽 누락은 각각 0건이다. 한컴 인쇄 기준을 충족하지 못한 기존 쪽과 농업직업교육 보고서의 글꼴 공급은 최신 devel의 같은 쪽에서 동일한 수치와 PNG를 확인해 이번 통합에만 한정 수용했다.

## 검증한 트리

| 구분 | 커밋 | 확인 사항 |
| --- | --- | --- |
| 최신 devel | `ea761a992105d61f8c4f0fd513a65d6666f5dff2` | #10285·#10271·#10293 반영. #10260 화살표 회귀 포함 |
| [#10268](https://github.com/edwardkim/rhwp/pull/10268) | `738c710f25` → `7dc9bb9b99` | 원 커밋을 병합한 뒤 최근 추가된 화살표 검사의 타입 오류 두 곳을 재현 |
| [#10278](https://github.com/edwardkim/rhwp/pull/10278) | `bac19fa6bf` → `54ff119b6c` | 앞 병합 결과에 추가했고 별도로 기준판에 합친 트리도 검사 |
| 제품 보완 | `85112ea2ed33786438d1e248cacc5432ab93e9ba` | 공개 Rust 필드 [이전 안내](../../../../CHANGELOG.md), 화살표 검사와 인쇄 시 복제 시점 보완 |
| 최초 보완본 | `5f358fd4f0e79ad2f0a15bbe9ebb889024c89ba2` | 제품 보완 뒤 [수식 공유 검사](../../../../tests/cases/issue_10177_equation_paint_sharing.rs)와 실측 근거만 추가 |
| 최종 검사 대상 | `6fdd8ce2a1fc4293b121f5ca2cc6f0ee6826dac4` | 원 커밋 두 개를 보존한 채 최신 devel을 병합하고 전체 검증을 다시 실행 |

두 빌드의 CLI·WASM·JS 해시와 수식 직렬화 결과는 [binaries.tsv](binaries.tsv)에 기록했다. 기준판과 보완판에 각각 `scripts/review_base_tools.py`를 사용했다. Native Skia는 `release-test`, 웹은 새로 만든 최적화 release 패키지다. 원 PR 변경 목록에는 비교할 쪽별 시각 TSV가 없었다. 기여자의 SVG 비교와 별도로 같은 입력·독립 PDF를 사용해 기준판과 보완판을 각각 측정했다.

[렌더링 보완 PR #10285](https://github.com/edwardkim/rhwp/pull/10285)의 13개 대조 입력을 추가로 확인했다. 두 빌드의 Native와 브라우저 각각 100쪽은 점수와 PNG가 모두 같았다. 최근 병합의 동작을 확인하는 대조군으로 두 빌드에 같은 로컬 글꼴을 적용했다. 이 PR이 올린 농업직업교육 보고서 541쪽의 두 하한과 WASM의 추가 수식 글꼴을 적용했다. 기존 허용 대상 518행 중 61행이 하한을 충족했고 새 미달은 없었다. Archive B 변경이 포함된 최신 기준에서 workflow 검사 285건과 벤치마크 도구 검사 94건을 통과했다.

공유 빌드 경로에서 후보의 첫 WASM 컴파일이 기준판 산출물을 재사용해 해당 실행을 중단했다. 해당 크레이트의 빌드 지문만 무효화하고 후보 경로에서 실제 컴파일과 최적화를 확인했다. 두 빌드의 최적화된 WASM은 서로 다른 SHA-256으로 기록했다. 임시 웹 글꼴이 기록된 Native 입력은 각각 별도 실행으로 공급 목록을 재확인했다.

## 한컴 인쇄와 대조

[원본과 독립 PDF](inputs.tsv)의 경로·SHA-256·호환 설정·전체 쪽수를 확인했다. 이전 [미주 검증](../turbobit-20261213/inputs.tsv)과 [수식 검증](../pr10260/inputs.tsv)에 사용한 한컴 인쇄본이다. 기준판과 후보의 [원본·PDF Git 객체](input-provenance.tsv)는 각각 동일하고, PDF 8개의 제작 도구는 Hancom PDF 1.3.0.550으로 확인했다. 호환 설정은 인쇄기 버전과 다를 수 있다. `scripts/visual_sweep.py --silhouette-only --dpi 96`으로 PDFium과 Native Skia 또는 Chrome 156.0.8078.47 Canvas2D의 색상 경계 보정 전 2px 실루엣을 비교했다. 수식 글꼴로 `HYHWPEQ.TTF` 1.13(`a3a3cd99…`)과 `HancomEQN.ttf`(`c249c422…`)를 공급했다.

[목표 전쪽 결과](targets.tsv)와 [보호 전쪽 결과](protected.tsv)의 각 행은 문서·렌더러·쪽 조합이다. `raw_devel`과 `raw_candidate`는 반올림 전 측정값이고 `below`는 공식 소수 둘째 자리 값이 하한보다 작을 때 1이다. 각 쪽의 두 출력 SHA-256이 같음을 확인한 뒤 공통 해시와 기준 PDF의 래스터 해시를 기록했다. [대표 비교 그림](panels.tsv)은 쪽별 측정값과 PNG 해시를 함께 기록했다.

| 대상 | 쪽수 | Native 최저 | WASM 최저 | 비교 그림 |
| --- | ---: | ---: | ---: | --- |
| 2022년 10월 교육 HWPX | 18 | 98.10% | 97.87% | 11쪽 [Native](oct-2022-hwpx-11-native.png) · [WASM](oct-2022-hwpx-11-wasm.png), 17쪽 [Native](oct-2022-hwpx-17-native.png) · [WASM](oct-2022-hwpx-17-wasm.png) |
| 2022년 11월 실전 HWP | 21 | 98.68% | 98.75% | 18쪽 [Native](nov-2022-hwp-18-native.png) · [WASM](nov-2022-hwp-18-wasm.png) |
| 2022년 9월 교육 HWPX | 23 | 50.96% | 51.17% | 20쪽 [Native](sep-2022-hwpx-20-native.png) · [WASM](sep-2022-hwpx-20-wasm.png) |
| 2024년 9월 미주 사이 20 HWP | 24 | 96.71% | 95.44% | 21쪽 [Native](sep-2024-gap-hwp-21-native.png) · [WASM](sep-2024-gap-hwp-21-wasm.png) |
| 미주 대조 HWP | 5 | 97.58% | 99.94% | 3쪽 [Native](endnote-control-hwp-3-native.png) · [WASM](endnote-control-hwp-3-wasm.png) |
| 수식 명령 모음 | 66 | 98.53% | 98.35% | 56쪽 [Native](equation-command-catalog-56-native.png) · [WASM](equation-command-catalog-56-wasm.png), 59쪽 [Native](equation-command-catalog-59-native.png) · [WASM](equation-command-catalog-59-wasm.png) |
| 백분율 기호 | 1 | 100.00% | 100.00% | [Native](equation-cc9-modern-percent-1-native.png) · [WASM](equation-cc9-modern-percent-1-wasm.png) |
| #7593 수식 | 1 | 99.74% | 99.63% | [Native](issue7593-1-native.png) · [WASM](issue7593-1-wasm.png) |

- 목표 문서에서 98% 미만은 Native 14행과 WASM 14행이다. 두 경로의 같은 쪽을 한 번만 세면 16쪽이다. 두 렌더러에서 모두 90%에 못 미친 2022년 9월 7·9·13·16·19·20·21쪽은 재검토 대상이다. 20쪽은 왼쪽 23번과 오른쪽 27번이 한컴 인쇄보다 위에 있다. 2024년 9월 21쪽 오른쪽 아래에도 기존 위치 차이가 있다. 기준과 보완판의 쪽별 PNG는 모두 같다.
- 10월 11쪽 16번의 분수·로그의 첨자, 17쪽 28번의 벡터 화살표와 관계 기호를 확대했다. 수식의 분자·분모와 첨자 소속을 유지한다. 17쪽 일부 글자 굵기 차이가 남는다.
- 수식 모음 56쪽의 구조식과 59쪽의 관계 화살표 끝·선·위아래 표지를 대조했다. `buildrel`의 표지 글자가 한컴과 다른 기울기로 표시되는 기존 차이가 있고, 두 빌드 사이에 새 선 누락이나 이동은 없다.

## 보호 문서와 글꼴

[정본](../visual-protected-baseline/final.tsv) 24종을 렌더러마다 2,632쪽씩 확인했다. 편람 HWPX Native 383쪽은 최저 99.97%로 전쪽 하한을 충족했다. 24종 중 하한 미달은 Native 246행, WASM 211행으로 총 457행(중복을 뺀 문서별 259쪽)이며, 모두 같은 조건의 기준과 수치·픽셀이 같다. 이 가운데 농업직업교육 보고서가 186행과 192행으로 378행이다. 보호 TSV에는 90% 미만이 없다.

- [문서별 글꼴 규칙](../../../verification/protected-font-supply/manifest.json)에 비추어 [공급 순서와 프로그램 해시](supply.tsv) 1,784행을 대조했다. 1,704행이 지정 SHA와 같고 78행이 등록된 허용 쌍이다. 나머지 두 행은 한 문서의 Native와 WASM에 각각 한 번씩 적용한 아래의 진단 조건이다. 정본, 허용 쌍과 하한은 변경하지 않았다.
- 농업직업교육 보고서의 `MG.TTF`(`7a91c5c5…`)를 확보하지 못해 두 빌드 모두 52번째 공급 위치에 `MunhwaGothicStd-Regular.otf`(`2a21cc8f…`)를 제공했다. 양쪽 609쪽 전체가 렌더러별로 일치한다. 이 문서의 브라우저 카탈로그 10개 구간에 해당 프로그램이 있으나 실제 등록 목록에는 없었다. 27쪽 ‘농’의 Native 대체 기록은 두 빌드 모두 `HY Sinmyeongjo` 요청에 `Haansoft Batang`이었다. 브라우저의 해당 문자 관측 요청은 비어 있었다. 두 단일 쪽 검사의 PNG는 전쪽 검사와 일치했다. 대체 OTF가 그 문자를 그렸다는 근거는 없다.
- 두 빌드의 브라우저 글꼴 카탈로그와 로드된 프로그램·서체·굵기·스타일을 목표 9구간과 보호 57구간에서 대조했다. 제외된 프로그램이 없었고 양쪽 등록 집합이 같았다. `sample10`의 WASM은 [외부 그림 3개](linked-images.tsv)를 명시하고 763쪽 전체를 두 빌드에서 측정했다.

## 이어 하기와 편집·저장

1. [Native SVG](replay.tsv)는 미주가 있는 31개 문서와 용지 높이를 바꾼 13개 입력에서 `RHWP_ENDNOTE_REPLAY_RESUME=off`와 `check`로 각각 `rhwp export-svg`를 실행했다. 변형은 10월·9월 HWPX의 `Contents/section0.xml` 첫 `hp:pagePr`의 `height`만 파일명에 적힌 값으로 바꿨다. 44종 1,928쪽에서 모드와 빌드 간 결과가 같았다. 출력 쪽 순서로 각 SVG의 SHA-256 바이트를 이어 붙인 뒤 다시 SHA-256을 계산했다.
2. [브라우저 SVG와 렌더 트리](web-replay.tsv)는 같은 44종을 2022 호환으로 열고 `renderPageSvgWithProfile`의 인쇄 결과와 `getPageRenderTree`를 비교했다. 쪽별 SHA-256을 16진 문자열로 연결한 뒤 다시 해시했다. 두 빌드의 결과가 모두 같아 표 하나에 기록했다.
3. [편집과 재열기](roundtrip.tsv)는 앞 5종의 첫 문단 맨 앞에 미주를 넣고 ‘검증가나다’를 입력했다. 각 형식으로 두 번 연속 저장·재열기하고 스냅샷도 복원했다. 35개 상태의 전쪽 렌더 트리·쪽수·표지 문자열이 있는 쪽을 두 빌드에서 대조했다. 편집·저장본은 문자열이 각각 한 쪽에서 검출됐고 복원한 문서는 원본과 해시가 같았다.
4. [10월 교육 문서의 짧은 용지 7종](oct-short.tsv)은 기여자가 명시한 원본의 첫 `hp:pagePr` 높이를 12,000부터 30,000 HWPUNIT까지 3,000씩 늘려 만들었다. 61~364쪽으로 기여자의 쪽수 범위와 같다. 이 추가 1,007쪽도 Native의 두 재생 모드와 [브라우저 SVG·트리](web-oct-short.tsv)를 각각 대조했다. 9월 변형도 유지해 총 51종 2,935쪽을 확인했다.

## 검사와 병합 대조

- Linux x86_64, Rust 1.93.1, wasm-pack 0.15.0을 사용했다. 회귀 검사는 별도 마운트 공간에서 공개 글꼴 5개만 보이는지 확인했다. Noto Sans KR 두 굵기, Noto Sans Symbols 2, RHWP 옛한글과 공개 바탕을 사용했다. 실제 굵은 글꼴을 포함하는 SVG 검사도 통과했다. 격리 확인에는 rhwp의 라이브러리 테스트 실행 파일을 지정했다. 작업 공간의 마지막 라이브러리를 자동으로 선택하면 다른 크레이트가 잡혀 실행 건수가 0이 되므로 해당 결과를 제외했다. 한컴 인쇄 대조는 문서별 글꼴을 공급한 별도 실행이다.
- `cargo nextest run --locked --cargo-profile release-test --tests --test-threads 10 --no-fail-fast`에서 15,100건 통과, 실패 0건이다. 실행 파일 55개의 nextest 목록 총 15,145건에서 기본 제외 45건을 확인했다. 설치된 nextest 0.9.137이 권장 버전 0.9.140과 CI 시간 수집용 JUnit 설정에 대해 경고했으며, 기본 프로필의 검사는 끝까지 실행했다.
- Native Skia 집중 89건과 전체 회귀에 포함된 SVG 스냅샷 4건이 통과했다. [CI와 동일한 Native Skia 검사](skia.tsv)는 라이브러리 4,037건과 통합 모듈 21개의 220건, 합계 4,257건이 통과했다. 라이브러리에서 기본 제외된 12건은 합계에서 뺐다. 검사 경로별로 겹치는 건수가 있어 전체 회귀와 별도로 집계했다.
- `cargo fmt --all -- --check`, 루트·wasm32 라이브러리·워크스페이스 모든 타깃 Clippy(`-D warnings`), `cargo build --locked --workspace`, 테스트 목록과 단위 테스트 분류, `git diff --check`를 통과했다. 신규 회귀는 기존 자동 수집 경로에서 실행됐다. 판정 하한, 기존 스냅샷과 workflow는 유지했다.
- 두 원 커밋은 모두 로컬 후보의 조상이다. `git merge-tree --write-tree`로 기준판에 합친 검사 커밋의 트리는 `334a9de34a3f3ae51acbf8bd3634f8180c29e43e`로 검사한 트리와 같다. 이 결과는 원격 통합 PR의 CI와 별도로 기록한다.

## 문서 열기 시간

[실행별 값](time-runs.tsv)과 [중앙값](time-summary.tsv)은 각 입력과 빌드마다 준비 실행 1회를 제외한 6회 측정 결과다. 실행마다 두 빌드의 순서를 바꿨다. Native는 별도 프로세스로 `rhwp info --json`을 호출해 시작과 파일 읽기를 포함했다. Chrome은 모듈과 입력을 미리 읽은 다음 `new HwpDocument`에서 `pageCount()`를 얻기까지 측정했다. 아래 시간의 단위는 ms다. 감소율이 음수이면 더 오래 걸린 경우다.

| 문서 | 실행 환경 | devel | 보완판 | 감소율 |
| --- | --- | ---: | ---: | ---: |
| oct-2022-hwpx | native | 637.565 | 516.526 | 18.98% |
| nov-2022-hwp | native | 759.173 | 667.094 | 12.13% |
| sep-2022-hwpx | native | 972.333 | 803.907 | 17.32% |
| sep-2024-gap-hwp | native | 965.635 | 810.319 | 16.08% |
| oct-2022-hwpx | chrome | 568.200 | 485.450 | 14.56% |
| nov-2022-hwp | chrome | 729.350 | 647.150 | 11.27% |
| sep-2022-hwpx | chrome | 976.950 | 829.800 | 15.06% |
| sep-2024-gap-hwp | chrome | 977.800 | 833.500 | 14.76% |

두 원 PR과 보완을 포함한 통합 결과로, 개별 변경의 효과를 분리한 수치는 아니다. 실제 Studio 화면 표시나 키 입력 지연은 측정 범위에 포함하지 않았다.
