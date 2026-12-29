# PR #11159 검토 — 통합: 분할 표와 그림 출력 등 원 PR 9건과 장기 이슈 10건 개선

## 최종 판정

**메인터너 보정 후 수용 가능**. 문서 기록을 포함하는 마지막 커밋의 검사와 최신 devel 병합 가능 여부를 확인하고 병합한다. 통합 브랜치 작성자는 jangster77이다.

| 원 PR과 검토한 head | 기여자 | 변경 | Native / WASM 최저 | 최종 판정 |
| --- | --- | --- | --- | --- |
| [#11130](https://github.com/edwardkim/rhwp/pull/11130) · `fcd4dc8158` | qetqet910 | 단일 그림의 모서리 비율 | Studio 조작 | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/archives/pr_11130_review.md) |
| [#11131](https://github.com/edwardkim/rhwp/pull/11131) · `6eabc15ed6` | planet6897 | WMF의 XOR 띠와 투명 그림 | 98.88% / 98.88% | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/archives/pr_11131_review.md) |
| [#11132](https://github.com/edwardkim/rhwp/pull/11132) · `83d78f35b5` | planet6897 | 분할 표 뒤의 표, 두 단 칸과 개행 | 99.84% / 99.84% | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/archives/pr_11132_review.md) |
| [#11134](https://github.com/edwardkim/rhwp/pull/11134) · `ab2c48bae2` | seo-rii | 가로 반전한 머리말의 글자 방향 | 100.00% / 100.00% | [승인](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/archives/pr_11134_review.md) |
| [#11137](https://github.com/edwardkim/rhwp/pull/11137) · `46db7a0897` | planet6897 | 세 쪽 이상 이어진 표의 마지막 조각 | 99.36% / 99.37% | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/archives/pr_11137_review.md) |
| [#11140](https://github.com/edwardkim/rhwp/pull/11140) · `84a544ed15` | turbobit | 표를 삽입한 HWP 다시 열기 | 99.93% / 99.93% | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/archives/pr_11140_review.md) |
| [#11144](https://github.com/edwardkim/rhwp/pull/11144) · `330a72be83` | seo-rii | 겹친 첫 글자의 HWP 저장 | 100.00% / 100.00% | [승인](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/archives/pr_11144_review.md) |
| [#11145](https://github.com/edwardkim/rhwp/pull/11145) · `ccfb18b2bd` | seo-rii | 설치형 Native 기호 글꼴 | 99.93% / 99.89% | [승인](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/archives/pr_11145_review.md) |
| [#11146](https://github.com/edwardkim/rhwp/pull/11146) · `60e168272d` | planet6897 | 중첩 표 행 사이에서 나뉜 칸의 가운데 정렬 | 99.71% / 99.67% | [메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/archives/pr_11146_review.md) |

## 검증 범위

체리픽 기준 `7acbe9e8bfa7bffbaae3a022d18a38016ab0e3b1`에 [원 커밋 22개](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/assets/integration_11130_11146_20261229/picks.tsv)를 반영했다. [#11154](https://github.com/edwardkim/rhwp/pull/11154) 병합 후 기준 `1914278813`과 통합한 결과도 별도로 빌드해 [기존 검사와 196건을 대조](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/assets/integration_11130_11146_20261229/merge-11154.tsv)했다. 과업지시서의 마스크 경계와 Studio 그림, 글자 겹치기, 단 전환, 삽입한 표의 저장 위치와 마지막 조각을 보정했다.

집중 회귀 151건 통과, 16,468건 제외, 전체 회귀 16,576건 통과, 43건 제외입니다. 보호문서 24종의 두 경로 5,264건에서 같은 환경의 기준판보다 내려간 쪽은 없습니다. [빌드·회귀·시각 증거](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/assets/integration_11130_11146_20261229/README.md)와 [브라우저 화면·인쇄 검사](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/pr/assets/integration_11130_11146_20261229/studio-images/README.md)에 실제 렌더러, 직접 재생 불가 조건, 보호문서 대조 및 제외한 검사를 기록했다.

## GitHub Actions

첫 검사에서 [브라우저 색조 대조 5건](https://github.com/edwardkim/rhwp/actions/runs/52561240391/job/162629094899)이 실제 색조 모듈을 불러오지 못했다. [검사 서버 보정](https://github.com/edwardkim/rhwp/commit/bbcba8899502151888f206b2edb948b90fc955b5) 뒤 같은 조건에서 5건을 포함한 30건 모두 통과했다. [원인과 재현 방법](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/tech/investigations/integration_11130_11146_20261229/10825.md)은 별도로 기록했다.

[통합 PR #11159](https://github.com/edwardkim/rhwp/pull/11159)의 [코드와 검토 기록](https://github.com/edwardkim/rhwp/commit/bbcba8899502151888f206b2edb948b90fc955b5)에서 성공 35건, 건너뜀 7건, 중립 0건을 확인했다. [CI 실행 범위 판정](https://github.com/edwardkim/rhwp/actions/runs/52574326233)도 성공했다.

- [CI Impact Policy Controller](https://github.com/edwardkim/rhwp/actions/runs/52566553292) startup_failure
- [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/52566551661) success
- [CI](https://github.com/edwardkim/rhwp/actions/runs/52566551665) success
- [Cancel stale PR runs](https://github.com/edwardkim/rhwp/actions/runs/52566551218) startup_failure
- [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/52566551377) success
- [Cancel stale PR runs](https://github.com/edwardkim/rhwp/actions/runs/52566551330) success
- [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/52566551384) success
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52566551300) success
- [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52566551338) success

처음 호출된 정책 컨트롤러는 작업을 생성하기 전에 `startup_failure`로 종료됐다. 이 실행은 통과에 포함하지 않았다. 이후 같은 코드 SHA에 [최종 정책 상태](https://github.com/edwardkim/rhwp/actions/runs/52574326233)가 성공으로 게시된 것을 확인했다.

오래된 실행 정리는 같은 저장소 PR에 해당하는 `pull_request` 실행이 성공했다. 포크용 `pull_request_target` 실행은 시작 오류로 작업이 없었고 성공으로 집계하지 않았다.

## 이슈별 판정

| 이슈 | 검증 내용 | 범위 |
| --- | --- | --- |
| [#5890](https://github.com/edwardkim/rhwp/issues/5890) | [연결선 이동과 원본 복원](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/tech/investigations/integration_11130_11146_20261229/5890.md) | 다른 개체와 미해석 필드의 복원 비용은 남아 있습니다. |
| [#6821](https://github.com/edwardkim/rhwp/issues/6821) | [가로 스크롤 시 눈금자 동기화](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/tech/investigations/integration_11130_11146_20261229/6821.md) | 실물 트랙패드와 다른 브라우저의 합성 동작은 추가 확인이 필요합니다. |
| [#7944](https://github.com/edwardkim/rhwp/issues/7944) | [여러 칸 붙여넣기](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/tech/investigations/integration_11130_11146_20261229/7944.md) | 한컴오피스와 Excel의 모든 클립보드 형태는 검증하지 않았습니다. |
| [#8992](https://github.com/edwardkim/rhwp/issues/8992) | [HwpCtrl 표 칸에서 쪽 이동](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/tech/investigations/integration_11130_11146_20261229/8992.md) | 나머지 업무 스크립트 동작은 계속 추적합니다. |
| [#9663](https://github.com/edwardkim/rhwp/issues/9663) | [미주 편집 때 중복 조판 감소](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/tech/investigations/integration_11130_11146_20261229/9663.md) | 전체 재조판으로 전환하는 조건이 남아 있습니다. 시간은 다른 검사와 병행한 참고값입니다. |
| [#10797](https://github.com/edwardkim/rhwp/issues/10797) | [겹친 그림의 저장 순서](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/tech/investigations/integration_11130_11146_20261229/10797.md) | 종료 대상 |
| [#10820](https://github.com/edwardkim/rhwp/issues/10820) | [외부 웹폰트 없이 숫자 폭 유지](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/tech/investigations/integration_11130_11146_20261229/10820.md) | 종료 대상 |
| [#10825](https://github.com/edwardkim/rhwp/issues/10825) | [그림 밝기·대비와 투명도](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/tech/investigations/integration_11130_11146_20261229/10825.md) | 종료 대상 |
| [#10826](https://github.com/edwardkim/rhwp/issues/10826) | [표 안 글자 서식과 저장 높이](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/tech/investigations/integration_11130_11146_20261229/10826.md) | 종료 대상 |
| [#10890](https://github.com/edwardkim/rhwp/issues/10890) | [구형 차트 정수 셀과 범례](https://github.com/edwardkim/rhwp/blob/bbcba8899502151888f206b2edb948b90fc955b5/mydocs/tech/investigations/integration_11130_11146_20261229/10890.md) | 종료 대상 |

이미 해결된 [#10891](https://github.com/edwardkim/rhwp/issues/10891#issuecomment-8187408017)은 근거를 게시한 뒤 닫았다. 이번 개선 10건에 포함하지 않았다.

## 병합 후 처리

종료할 이슈 12건은 병합 SHA·CI·관련 화면과 재현 범위를 게시하고 종료 상태를 확인한다. 부분 해결한 6건에는 남은 조건을 기록한다. 원 PR 9건은 검토한 head와 실제 반영 범위를 대조하고 각각 검토 의견과 증거를 게시한 뒤 리뷰 요청을 정리하고 닫는다.
