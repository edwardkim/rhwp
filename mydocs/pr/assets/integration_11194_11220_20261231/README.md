# 표·그림·수식과 편집 후 쪽 나눔 검증

[8개 PR의 원본과 적용 커밋 40개](picks.tsv) · [원인과 반례](../../../tech/investigations/integration_11194_11220_20261231/README.md) · [#11235 반영 전후의 검증 범위](reuse.md)

## 인쇄 비교

[입력·독립 한컴 인쇄본·제출 TSV와 해시](inputs.tsv)와 [전쪽 비교표](scores.tsv)에서 문서, 출력 경로, 쪽 번호로 대조할 수 있다. 측정값은 Visual Sweep의 2px 이웃 raw 실루엣을 소수 둘째 자리로 표시한 값이다. 인쇄 경로 2개에서 공개 견본과 변형본 28종 각 1,236쪽을 비교했다. Native 최저 98.05%, fresh WASM 최저 98.04%다. 98% 미만은 없다.

- `submitted`는 제출 당시 수치다. 2,364행 중 567행이 통합 환경에서 더 낮았다. 나머지 108행은 #11223의 95·105 HU 변형본에 대한 추가 검사다. 제출 TSV가 없는 곳은 빈칸으로 남겼다.
- `devel`은 기준판 `548f943d06`, `source_same_environment`는 각 원 PR head를 별도로 빌드한 값, `integration`은 인쇄 후보 `2d5bd6fc41`이다. 같은 조건의 원 PR과 비교하면 29행 상승, 2,441행 동일, 2행 하락이다. 비교 누락은 없다. 기준판과 비교한 10행의 하락폭은 최대 0.07%p이며 10행 모두 같은 환경의 원 PR과 값이 같다.
- #11215의 upgrade 31쪽만 Native 99.92→99.91%, WASM 99.76→99.75%다. [두 출력의 픽셀 대조](upgrade31.json)에서 달라진 그림 화소 27,237개가 모두 PDF와 일치했다. 2px 이웃을 벗어난 글머리 기호의 차이는 각각 33개와 94개로 위치까지 같았다. 실루엣 합집합이 2,113개 작아져 비율이 바뀌었다. 점수나 보호 하한을 조정하지 않았다. [Native 31쪽](panels/11215/upgrade/native/review_031.png)과 [WASM 31쪽](panels/11215/upgrade/wasm/review_031.png)을 함께 확인했다.
- 주파수 표의 [HCI Poppy](frequency-font-environment.json)와 5G 자료의 [2024 빌드 4225 설정](keep-poppy.json)은 비교 양쪽에 같은 조건으로 적용했다. 가이드라인 3종에는 나눔고딕·나눔명조 각 세 굵기를 공급했다. 기여자가 별도로 조사한 비공개 원본, 255쪽 문서 전체나 외부 조사 집합은 이 28종에 포함되지 않는다.
- [대표 쪽 183건](panels/panels.tsv)의 원본 PNG 해시와 review·overlay 경로를 기록했다. [pixel match와 visual_accuracy_proxy_percent](panels/metrics.tsv)는 색과 획 굵기에도 민감한 자동 보조값이다. 실제 결함은 쪽 경계, 개체 누락, 겹침 및 저장 전후를 함께 보고 판단했다.

## 화면과 편집

[화면별 실측](studio.tsv)은 로컬 글꼴이 허용된 Chrome에서 공개 표본 58개를 Canvas2D 및 CanvasKit 소프트웨어 기본·호환 모드로 각각 열어 확인한 결과다. 기준판은 글꼴 측정값이 바뀐 시점에 중단된 뒤 완료한 33개를 보존하고 나머지 25개를 글꼴 준비 후 별도 측정했다. 통합판 `6f5ba01e4e`은 한 번에 174건을 마쳤다.

- CanvasKit 요청 116건 중 기준판 114건, 통합판 116건이 요청 경로로 표시됐다. 통합판에서 숨은 Canvas2D 덧그리기는 없었다. 기준판과 통합판 모두 5개 표본의 두 모드에서 본문 `textRun:scriptTextRequiresShaping` 진단이 남았다. 백엔드 선택 성공과 전체 연산 지원 여부를 구분했다.
- 꺾은선 2쪽은 [기준판](devel-canvaskit-default.png)에서 전환됐으나 [기본](integration-canvaskit-default.png)과 [호환](integration-canvaskit-compat.png) 모두 차트·눈금·범례와 네모 숫자를 표시했다. 두 모드에서 미지원 연산은 없다.
- 겹분수 2쪽은 [기본](integration-fraction-canvaskit-default.png)과 [호환](integration-fraction-canvaskit-compat.png)에서 대괄호·등호가 모두 보인다. 원본 수식 글꼴이 없고 설치된 HyhwpEQ가 있을 때 ASCII 숫자와 위 세 기호에만 적용한다.
- [실제 WASM 표 삽입과 재열기](edit.json) 6건 중 기준판은 5건에서 쪽수가 달라졌다. 통합판은 편집 직후와 재열기 뒤 모두 6건의 기대 쪽수와 같다.

## 보호문서

[24종 전쪽 비교](protected.tsv) 5,264건에서 정본 미달, 기준판보다 하락, 미측정, 98% 미만이 모두 0건이다. [변동 4행](differences.tsv)은 농업직업교육 보고서의 518·524쪽이다. 518쪽은 두 경로 모두 99.96→100.00%, 524쪽은 Native 99.96→99.97%, WASM 99.96→99.98%로 보호 하한을 올렸다. [검증 기록](protected-validation.json)에 기준과 측정 조건을 보존했다.

## 로컬 검사

- Rust 측정 커밋 `692c029670` 이후 Rust 소스와 테스트에는 차이가 없다. 격리 글꼴 사전 검사, 집중 225건, release-test 전체 16,898건이 통과했다. 전체 검사에서 제외한 43건은 성공으로 세지 않았다.
- Native Skia 라이브러리 4묶음에서 4,038건이 통과했고 11건은 제외됐다. 별도 23개 모듈에서 252건을 통과했다. SVG 스냅숏은 전체 회귀에 포함됐다.
- 포맷, 기본·WASM·워크스페이스 Clippy, 워크스페이스 빌드, 문서 테스트를 통과했다. 보호 기준 상향 이후 Visual Sweep 관련 Python 시험 294건도 통과했다.
- Studio 타입 검사, 글꼴 공급 시험 22건, 전체 3,141건이 통과했다. 별도 pkg-node가 필요한 2건은 실행하지 않았다. WASM은 macOS에서 저장소의 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt`로 빌드했다. Docker 최적화 빌드는 수행하지 않았다.
