# PR #11142 검토 — 표·그림 배치와 글꼴 간격, CanvasKit 재생

## 최종 판정

**승인**. [통합 PR #11142](https://github.com/edwardkim/rhwp/pull/11142)의 작성자 겸 검토자는 jangster77이다. planet6897 님의 원 PR 여섯 건에서 [커밋 21개](../assets/integration_11117_11128_20261229/picked.tsv)를 적용했다. 기준 devel은 `00760157ba0ecaeef5ccdbd3857438ebd6e03cfe`, 로컬 검증 코드는 `56ff248701d05bdbc2c2b958cfc1c25feb8d7bfc`, 개별 검토와 증적을 포함한 최종 head는 `a29f1c0539611a7a7c74bf53cab747a3328a5404`다. [병합 커밋 `606626851756b4d3aac897d85ec118608d93315c`](https://github.com/edwardkim/rhwp/commit/606626851756b4d3aac897d85ec118608d93315c).

| 개별 검토 | 원 head | 판정 | 확인한 범위 | Native / WASM 최저 |
|---|---|---|---|---|
| [#11117](pr_11117_review.md) | `0c94890e67` | 메인터너 보정 후 승인 | 분할 표 다음 글줄과 다단 배치, 대체인력 보고서의 WMF·차트 재생 | 98.46% / 98.47% |
| [#11121](pr_11121_review.md) | `4afd191fc9` | 메인터너 보정 후 승인 | 다단의 그림 위치와 글상자 글머리표, 꺾은선 차트 | 98.17% / 98.06% |
| [#11124](pr_11124_review.md) | `32d6c65dc7` | 메인터너 보정 후 승인 | 신명 태명조의 첫 하이픈 폭과 참조 괄호 보존 | 99.92% / 99.87% |
| [#11125](pr_11125_review.md) | `150e4650e2` | 메인터너 보정 후 승인 | 표의 저장 행 경계, 그림과 주석 위치, 한점 리더의 윤곽 | 98.70% / 98.75% |
| [#11127](pr_11127_review.md) | `cb10ac29a4` | 메인터너 보정 후 승인 | 우편법 시행규칙 6·7쪽의 표 행 높이와 글꼴 공급 | 99.72% / 99.76% |
| [#11128](pr_11128_review.md) | `6b3017bca8` | 승인 | 보도자료의 연락처 표 아래 로고 위치 | 99.01% / 99.01% |

## 근거와 남은 차이

- [선행 코드 분리와 보정](../assets/integration_11117_11128_20261229/dependencies.md) 과정에서 한 칸 표의 분할 조건과 글상자 목록을 복원했다. 첫 하이픈의 폭만 조정하고 다른 문서의 참조 괄호와 한점 리더는 원래 글꼴을 유지했다. #11133의 함수 분리를 반영한 뒤 일반·보호 출력 6,936건에서 RGB 변화가 없었다.
- [전체 검사](../assets/integration_11117_11128_20261229/README.md)에서 회귀 16,536건 통과와 43건 제외, Native Skia 라이브러리 3,856건 통과와 대상 21개 실행 성공, Studio 3,116건 통과와 2건 제외를 확인했다. Rust 형식, Clippy, 워크스페이스, 문서 테스트, 아카이브 정책 31건도 통과했다.
- [전쪽 대조](../assets/integration_11117_11128_20261229/claims.tsv)는 836쪽씩 1,672건 모두 98% 이상이었다. 제출값보다 낮았던 419건은 원 head와 같은 조건으로 다시 측정했다. 417건은 RGB가 같았고 대체인력 39쪽의 두 출력은 한점 리더 7픽셀이 달랐으나 위치와 점수는 같았다. [보호문서](../assets/integration_11117_11128_20261229/protected.tsv) 24종 5,264건에서 공식 하한 미달은 없었다.
- [그림 검증](../assets/integration_11117_11128_20261229/canvaskit.md)에서 대체인력 208쪽 검사를 마치고 명시한 기본 CanvasKit으로 WMF 2개와 차트 47개를 표시했다. 자동 선택은 73쪽 수식의 제약이 남는다. [Studio](../assets/integration_11117_11128_20261229/studio.json)의 CanvasKit 요청 58건 중 실제 사용은 43건에서 45건으로 늘었다. 글꼴 8건과 다른 그림 형식 5건은 Canvas2D로 전환됐다. 중견기업 46·107쪽의 기호 차이와 대체인력 106쪽의 2.3px 차이도 남는다.

## 공통 조판 원칙

| 검토 항목 | 판정 | 확인 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 원 PR head를 고정한 뒤 해당 범위를 새로 빌드했다. 통합본의 원격 CI 성공을 확인했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 개별 검토의 관련 항목과 적용 SHA를 대조했다. [선행 변경 분리](../assets/integration_11117_11128_20261229/dependencies.md)와 기준판의 출력을 검토했다. |
| 구현 근거와 일반성 | 충족 | 저장 좌표, 표의 남은 높이, 언어 슬롯과 실제 그림 형식을 사용한다. |
| 측정·배치 일관성 | 충족 | 인쇄본과 같은 쪽수에서 두 경로의 위치와 폭을 대조했다. 경고와 남은 차이는 아래에 기록한다. |
| 리베이스 반영 PR의 기능 보존 | 충족 | #11133을 병합한 뒤 [전쪽 픽셀](../assets/integration_11117_11128_20261229/claims-integration-check.tsv)과 [보호문서](../assets/integration_11117_11128_20261229/protected-integration-check.tsv)를 비교했다. |
| 최종 출력 소비 계약 | 충족 | Native Skia와 WASM Canvas2D의 PNG를 검사하고 Studio의 요청·실제 경로를 구분했다. CanvasKit의 미지원 경로는 전환 결과로 남겼다. |
| 분할·이어받기 계약 | 충족 | 표와 이전 글줄의 실제 점유 영역과 저장한 줄 좌표를 함께 검사한다. |
| 줄 소속과 점유 높이 | 충족 | 행 경계와 첫 글줄 또는 그림의 기준점을 인쇄본과 비교했다. |
| 사례와 증거의 독립성 | 충족 | 원 입력과 독립된 한컴 인쇄본을 사용하고 원 PR의 TSV를 같은 글꼴 조건의 실측과 대조했다. |
| 기준값 변경 | 충족 | 공식 보호값을 낮추지 않았다. 새 입력의 검사 항목과 기존 하한을 구분했다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 입력별 차이를 확인한 뒤 집중 회귀 62건과 전체 회귀를 실행했다. |
| 90% 통과 후 확대 판독 | 충족 | [주장별 그림과 측정값](../assets/integration_11117_11128_20261229/panels.tsv)에서 낮은 쪽과 경계를 따로 확인했다. |
| 주장과 검증 범위 | 충족 | 여섯 PR이 다룬 26종의 전쪽을 두 경로로 비교했다. |

## GitHub Actions와 후속 처리

[첫 Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52508923576/job/162449858016)는 화면 비교 전에 기존 rawSvg 전면 금지 검사에서 실패했다. [추가 커밋](https://github.com/edwardkim/rhwp/commit/a29f1c0539611a7a7c74bf53cab747a3328a5404)에서 차트 준비와 재생, 다른 조각의 미지원 기록을 따로 검사했다. 로컬에서 해당 단계와 이미지 테스트 14건을 통과했고 반례 3개를 검출했다. 제품 코드는 그대로다. [백엔드 검증 §5](../../manual/verification/renderer_backend_verification.md#studio-렌더러-변경-시-제출-전-검사)에 두 검사와 반례를 추가했다.

- [Cancel stale PR runs](https://github.com/edwardkim/rhwp/actions/runs/52514687163) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/52514687215) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/52514687245) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/52514687335) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52514687200) · [CI](https://github.com/edwardkim/rhwp/actions/runs/52514687371) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52514687264)
- 동일 저장소의 이전 실행 취소 작업은 pull_request 경로에서 성공했다. 최종 head의 상태 집계는 성공 35건, 생략 7건, 중립 0건이다. [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/52514686001)의 pull_request_target 실행은 시작 단계에서 실패했다. [Cancel stale PR runs](https://github.com/edwardkim/rhwp/actions/runs/52514684411)의 pull_request_target 실행은 시작 단계에서 실패했다. [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52521250980)가 같은 head에 성공을 게시했고 병합 직전 충돌이 없었다.
- 아카이브 내려받기의 저속 허용 시간 변경이 있어 옵션 2로 운영 기록을 분리했다. [실행 시간 자료](https://github.com/edwardkim/rhwp/actions/runs/52521509688)는 병합 SHA와 일치하며 [`ff7066ab14`](https://github.com/edwardkim/rhwp/commit/ff7066ab147389591f5173d648faee158d6a6a30)에 게시됐다.
- 관련 이슈는 [#11019](https://github.com/edwardkim/rhwp/issues/11019) · [#11020](https://github.com/edwardkim/rhwp/issues/11020) · [#11021](https://github.com/edwardkim/rhwp/issues/11021) · [#11022](https://github.com/edwardkim/rhwp/issues/11022) · [#11023](https://github.com/edwardkim/rhwp/issues/11023) · [#11024](https://github.com/edwardkim/rhwp/issues/11024) · [#11025](https://github.com/edwardkim/rhwp/issues/11025) · [#11116](https://github.com/edwardkim/rhwp/issues/11116)이다. [자동 종료](https://github.com/edwardkim/rhwp/actions/runs/52521509782) 후 8건 모두 닫혔음을 확인했다. 운영 기록 반영 뒤 이슈별 증적을 게시한다. 원 PR은 개별 검토 계획에 따라 고정 주소의 비교 그림과 검토 결과를 게시하고 리뷰 요청을 확인한 뒤 종료한다.
