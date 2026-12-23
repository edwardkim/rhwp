# 구조를 바꾼 차트의 한컴 데이터 편집기 검증 결과

Issue: #5447

2026-12-24 · [이슈](https://github.com/edwardkim/rhwp/issues/5447) · [선행 실험 보고서](archives/task_m100_5447_report.md) · [계획](../plans/task_m100_5447_editor_impl.md) · [원장 분석](../working/task_m100_5447_editor_stage1.md) · [편집창과 데이터](../working/task_m100_5447_editor_stage2.md)

## 판정

**확인한 7개 차트 표본군에서 기존 참조 수식 때문에 마지막 행이나 계열이 누락된 사례는 없었다.** 묶은 세로 막대의 범주 참조가 `Sheet1!$A$2:$A$5`에 머무는데도 [한컴 편집창의 여섯 번째 줄](../working/assets/issue5447/row-added.png)에 추가항목과 45, 44, 43이 표시됐다. [새 계열](../working/assets/issue5447/series-added.png)도 E열 끝까지 표시됐다. 표제, 범주, 모든 계열 값과 순서를 확인했다.

[이전 보류 사유](https://github.com/edwardkim/rhwp/issues/5447#issuecomment-5966575884)였던 최종 엔진과 Studio의 데이터 적재 확인을 마쳤다. 이슈의 S2에 대해 기존 정책을 유지할 근거가 확보됐다. `c:f`는 보존하고 캐시 점 수와 점 번호를 실제 데이터에 맞추는 제품 코드는 변경하지 않았다. 외부 데이터가 연결된 차트나 모든 한컴 버전으로 결과를 일반화하지 않는다.

## 편집기 실측

한컴오피스 2020 한글 11.0.0.9172에서 편집창을 총 70회 확인했다. 한컴 2022의 기존 실측 두 건과 구분한다.

| 입력 | 확인한 내용 |
| --- | --- |
| [엔진 원장](../../samples/issue5652/MANIFEST.json) 32건 | 대조군 7건, 편집 24건, 형식 변환 1건의 화면과 차트 캐시 일치 |
| Studio 25건 | 12가지 편집의 HWP·HWPX 24건과 HWPX → HWP 1건의 첫 저장본을 한컴에서 확인했다. 첫 저장·재저장 파일 50개 모두 엔진 표본과 차트 XML이 같다. |
| [현재 Native 재생성](../working/assets/issue5447/native-regenerated.tsv) 32건 중 13건 | 19건은 기존 입력과 전체 바이트가 같아 같은 입력의 관측을 재사용했다. 나머지 13건은 별도로 한컴에서 열었고 화면과 차트 XML이 대응 표본과 일치했다. |

현재 Native가 다시 만든 HWPX 12건은 `Contents/header.xml`과 `META-INF/rhwp-byte-alpha`에서 차이가 났다. HWP 변환 1건은 본문·문서 정보·원본 보존 스트림 등이 달랐다. 따라서 32건의 차트 XML 일치와 문서 전체의 동일성을 구분했다. [판독표](../working/assets/issue5447/screens.json)에는 바이트가 같은 화면을 한 번씩 보관했다. 선택 상태 차이를 포함해 PNG 14개다.

## 인쇄본과 검증 도구

인쇄본을 바꿀 때 과거 래스터 해시가 남아 있던 [실험 원장](../../samples/issue5447/MANIFEST.json)과 엔진 원장을 보완했다. 현행 PDF 70개와 한컴 2022 보관본 70개의 경로·파일 해시·화면 해시를 분리했다. 기존 파일, 판정 분포와 대조군별 같음·다름 조건을 유지했다. 도구가 재계산한 값은 기존 PDF에 대한 값이다. 이번에 한컴 인쇄를 새로 실행하지 않았다.

| 검사 | 결과 |
| --- | --- |
| [판정 원장 재계산](../../tools/hancom_chart_judgment_verify.py) | 원장 2개 × 인쇄본 2종 × 파일 검사·PyMuPDF·pdftoppm 3가지 경로 모두 통과 |
| [편집기 검증](../../tools/hancom_chart_editor_verify.py) | `--editor`와 실제 두 회차 파일을 포함하는 `--studio-dir` 모두 통과 |
| [도구 검사](../../tools/test_hancom_chart_judgment_verify.py) | 13건 통과. 원장 중복·누락, 인쇄본 오연결, 화면 손상, 마지막 행 누락, 점 수·번호 오류, 재저장 기록 누락 등을 검사했다. |
| Rust `issue_4100_chart_data_edit` | 최소 글꼴 환경 5종에서 `release-test` 61건 통과. 기본 제외된 생성기 4건 중 이번 대상 `generate_b2_engine_judgment_bundle`을 따로 실행해 통과했다. |
| Chrome | `chart-data-structure-issue6053`과 `issue-4694-chart-data-edit` 두 시나리오 통과 |

기준은 `upstream/devel`의 `319cbad521964140f0c910e7001fca81ef3b2e7f`다. Studio는 `dc603c4fb6` 작업공간의 기존 최적화 WASM을 사용했다. 기준과의 차이는 `mydocs/` 21개 파일뿐이며, 브라우저가 사용한 WASM SHA-256은 판독표의 기록과 같다. 편집·저장·조판 코드를 변경하지 않아 검증 범위를 차트 검사와 원장·증거 검증으로 정했다.

[재실행 안내](../../samples/issue5652/README.md)에 따라 편집기 판독과 인쇄 결과를 각각 대조할 수 있다. 실측한 Studio 저장본은 검증용 로컬 파일로만 보관했다. 원격 제출과 이슈 종료는 이 보고서의 실행 범위에서 제외했다.
