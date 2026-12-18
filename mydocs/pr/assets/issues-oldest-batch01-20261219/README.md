# 오래된 열린 이슈 10건 — 현행 검토와 쪽수 회귀 원장 정비

검증 기준은 `upstream/devel@11078aa600ff34219c5c9b3894cec379f3f91f62`이다. 2026-12-19 현재 열린 이슈를 최초 등록 일시 오름차순으로 정렬한 첫 10건의 본문, 담당자, 후속 댓글, 관련 병합 PR을 검토했다. 현재 재현된 결함과 장기 추적 범위의 일부 해결을 구분한다.

| 이슈 | 검토 판단과 근거 |
| --- | --- |
| [#536](https://github.com/edwardkim/rhwp/issues/536) | Native·Skia·Flutter 등 플랫폼 지원 총괄. 담당자 지정 상태이며 개별 재현 결함의 종료 조건 없음. |
| [#3202](https://github.com/edwardkim/rhwp/issues/3202) | 메인테이너의 PyPI 운영 결정과 소스 래퍼 제안. Native 빌드 결함은 #3664로 분리 후 종료. 원 이슈 담당자 지정 상태. |
| [#3683](https://github.com/edwardkim/rhwp/issues/3683) | 기존 차트 편집의 단계별 채택 및 검증 추적. 담당자 지정 상태이며 B1·B2 구현과 B3 등 남은 범위가 구분되어 있다. |
| [#4279](https://github.com/edwardkim/rhwp/issues/4279) | 공통 재귀 레이아웃 설계 제안. #4755의 부분 병합은 확인했으나 재현 가능한 단일 제품 결함이 명시되지 않았다. |
| [#4599](https://github.com/edwardkim/rhwp/issues/4599) | 저장 사다리 대비 242문서 총괄. #7543 관련 축소본의 본문 꼬리·표 소유 회귀, #7330 관련 좌표 계약 및 #8185 관련 반복 머리행과 끝 조각의 기존 회귀가 현행 코드에서 통과했다. 비공개 원장 전수의 최종 해결은 확인되지 않았다. |
| [#5447](https://github.com/edwardkim/rhwp/issues/5447) | #5647 스파이크와 #6001·#6209 구현이 반영됐으며, 실제 한컴 편집기 행·열 검증의 종료 범위를 확정할 때까지 OPEN 유지한다는 후속 판단이 있다. |
| [#5585](https://github.com/edwardkim/rhwp/issues/5585) | 현행 페이지 수 원장의 기존 미일치 6건 재측정. 아래에 독립 PDF와 실제 쪽수 대조 및 원장 정비 계획을 기록한다. 462문서 총괄 전체 완료로 판정하지 않는다. |
| [#5852](https://github.com/edwardkim/rhwp/issues/5852) | 편집기 UI 영문화 전체 추적. #10056까지의 메뉴 구현 후 툴바·대화상자 잔여 번역 범위가 남는다. 단일 재현 결함이 특정되지 않았다. |
| [#5890](https://github.com/edwardkim/rhwp/issues/5890) | raw 캐시 구조 비용 추적. #6806, #6807, #6388, #6740은 종료됐으며 인벤토리 현행 회귀도 통과했다. 커넥터의 독립 재현 자료는 확인되지 않았다. |
| [#5959](https://github.com/edwardkim/rhwp/issues/5959) | pageSetup/pageMargin 역연산 최적화의 보류 전제는 현재도 `page_def_property_pair_does_not_converge_reflow_remains` 검사로 확인된다. 현행 Undo는 스냅샷 정책을 유지한다. |

## #5585 원장 정비의 원인과 범위

현행 `oracle_page_count_baseline.tsv`의 정답지와 rhwp 쪽수가 다른 6행을 독립적으로 재측정했다. 4행은 이미 기존 정답지 쪽수와 일치하며 과거 rhwp 값이 남아 있어 이후의 재발을 허용한다. 기존 네 정답지의 쪽수에는 손대지 않고 직접 측정한 rhwp 값으로만 조인다. 온새미로 두 변환본은 기존 원장 47쪽과 달리 보관 PDF 및 현행 rhwp가 모두 46쪽이다. 기존 PDF 메타데이터가 Hwp 2022이므로 같은 입력을 한컴 2024 Hancom PDF 1-up으로 재인쇄했다. 두 진단 출력은 46쪽으로 확인되었으나 MCP 응답이 `input_preprocess: scripts_disabled`여서 공식 Print pair의 무전처리 조건을 충족하지 않는다. 원장 47쪽의 정답지 변경은 보류하고 두 행을 유지한다. [진단 결과](diagnostic-page-count.json).

렌더러의 페이지 수 계산, 저장 파일, 글꼴 공급 및 실루엣 판정 코드는 변경하지 않는다. 기존 수용 범위의 정확한 쪽수 회귀를 보호한다. 후보의 원장 전체 분할 회귀를 실행한다. 기존 정답지 및 기준 파일은 그대로 사용하며 진단 PDF는 정식 자료로 등록하지 않는다.

## 초기 검증

- Native 빌드 `release-test`, `native-skia` 성공(3분 31초). 실제 선택한 코드 SHA는 위 기준과 같다.
- Mac 최소 글꼴 프로필에서 CoreText 패밀리 911개 → 175개. 공유·사용자 글꼴 경로와 CoreText font service 조회를 차단한 상태의 집중 nextest 27 PASS, 0 FAIL. 기존 검사 범위 밖 2,800건은 실행하지 않았다.
- #4599 최소 재현은 한컴 2020 PDF와 같은 1쪽이며 꼬리 두 줄이 그림 아래에 유지된다. 현재 Native raw 96.46%, 이미지 보간 및 글꼴의 차이가 관측된다. 전체 추적 이슈 종료의 근거로 사용하지 않는다.
- #5585 `148776468_search_ad_terms_press_release.hwp`는 독립 Print와 17쪽 일치. Native 전17쪽 최저 99.62%, 실제 주장 경계인 14·15·16쪽은 각각 100.00%. 현재 조각 소유 검사도 통과했다.

## 원장 변경

| 원본 | 독립 기준 쪽수 | 기존 rhwp 기준 | 현재 실측 및 갱신 |
| --- | ---: | ---: | ---: |
| `issue2063_huge_cellbreak_table.hwp` | 162 | 161 | 162 |
| `36341511_masked.hwpx` | 8 | 9 | 8 |
| `148776468_search_ad_terms_press_release.hwp` | 17 | 18 | 17 |
| `table_giant_cell_overfill.hwp` | 48 | 47 | 48 |

- [쪽수 재측정 6개 원본](page-count-current.json) · [Native 전17쪽 TSV](ordinary-row-native.tsv) · [15쪽 원본 출력](ordinary-row-p015-raw.png) · [한컴 PDF PNG](ordinary-row-p015-pdf.png) · [review](ordinary-row-p015-review.png) · [overlay](ordinary-row-p015-overlay.png).
- 동일 후보의 최소 글꼴 원장 전체 회귀 17 PASS, 0 FAIL 및 같은 명령 반복 17 PASS, 0 FAIL. Rust 테스트 소스와 제품 소스는 변경하지 않았으므로 이 PR은 기존 baseline data의 조임에 해당한다. 이번 PR에서 조판·렌더링 경로가 바뀌지 않아 보호문서 검증이나 fresh WASM 생산 변경은 적용되지 않는다.
