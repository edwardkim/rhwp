---
kind: guide
status: active
canonical: mydocs/manual/pr_review/intake_and_review.md
last_verified: 2026-11-22
---

# PR #N 리뷰 — 변경 요약

## 최종 판정

**머지 보류 — 검증 진행 중.** 완료되지 않은 검증과 해제 조건을 한 문장으로 쓴다.
검증이 끝나면 [공통 판정 용어](../pr_review_workflow.md#11-최종-판정-용어와-원격-조치의-분리)의
`승인`, `머지 보류`, `메인터너 보정 후 수용 가능` 중 정확히 하나로 고친다. 원 head와 보정
head를 혼동하지 않는다. 최신 head CI와 mergeability 같은 merge 전 조건은 판정 아래에 구분한다.

collaborator self PR은 [8.2.1절](collaborator_self_merge.md#821-pr-채번과-오늘할일-생성갱신-시점)에 따라
PR 채번과 code head CI 성공 뒤 이 review와 오늘할일을 문서-only trailing commit으로 기록한다.
검증한 code SHA·CI run URL·결과와, 아직 확인 전인 trailing head의 CI·merge 조건을 구분한다.

메인터너 보정의 모든 필수 로컬 검증이 완료되면 첫 문장은
`메인터너 보정 후 수용 가능 — #이슈번호 해결 범위의 로컬 검증 완료.`로 통일한다.
이슈가 없으면 `#이슈번호 해결 범위`를 실제 검증 범위로 바꾼다.
미실행·실패·필수 증거 부족이 남아 있으면 이 완료 문구를 쓰지 않는다.
이어지는 문장에는 해결 범위와 남은 차이를 적고, 원격 CI·push·merge 완료 여부는
별도로 기록한다. 형식의 예시는 [PR #7491 최종 판정](../../pr/archives/pr_7491_review.md#최종-판정)이다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| PR·작성자·base | #N / 작성자 / devel |
| 원 head·검토 후보 | 두 SHA와 역할 |
| 관련 이슈 | 링크와 닫기 또는 참조 여부 |
| reviewer·작성 시점 상태 | reviewer, draft·mergeability·CI 참고값 |

PR 접수 정보와 검증 결과의 초안은 저장해 둔 증거로 채울 수 있다.

```sh
mkdir -p output/review
gh pr view "$PR" --json baseRefOid,headRefOid,statusCheckRollup > output/review/pr.json
python3 scripts/review_evidence.py output/review/pr.json
```

검증한 실행의 nextest 로그와 Visual Sweep의 `silhouette_manifest.json`이 있으면
`--nextest-log 경로`, `--sweep-manifest 경로`를 각각 반복해 전달한다. 입력별 결과와 SHA·CI 링크를
옮기고 각 로그·manifest가 해당 후보와 실행에 속하는지 대조한다. `null`은 근거 없음이다.
누락 쪽 목록은 요청한 범위에만 해당하므로 전체 문서 쪽수와 함께 확인한다.
독립 PDF의 적합성, 직접 판독, 예외 승인과 최종 판정은 검토자가 기록한다.

## 변경과 검토 범위

핵심 동작, 영향받는 입력·호출 경로, 범위 밖 변경과 의존 PR을 적는다.

## 검증 입력과 결과

리베이스가 있으면 [반영 PR의 기능 보존 검증](local_validation.md#리베이스로-반영한-pr의-기능-보존-검증)에
따라 이전/새 base·후보 SHA, 들어온 PR과 제공 기능, 실제 실행 경로·입력·명령·결과를 연결한다.
현재 작업의 개선과 반영 PR의 유지·개선을 함께 판정하며, 후퇴하면 보정과 새 후보의 양쪽 재검증을
기록한다. 충돌 없음·CI 성공만으로 충족 처리하지 않는다. 후퇴는 미충족, 필수 증거 부족은 미검증으로
구분하고 해소 전에는 준비 완료·승인으로 쓰지 않는다. 비해당은 실제 diff·소비 경로 근거를 적는다.

조판·렌더링 영향 PR은 고정한 최신 upstream/devel SHA와 후보 SHA의 전쪽 Native/fresh WASM
TSV를 같은 조건·페이지로 비교한 증거를 적는다. 원본/PDF·producer·글꼴·backend·쪽수와
페이지별 기준/후보/하락폭, 2%p 초과 하락한 쪽 목록을 연결한다. 한 쪽이라도 2%p 초과 하락하면
90% 이상·평균 개선·CI 성공과 관계없이 재검토다. 기준 TSV가 없으면 미검증으로 기록한다.
[상세 비교 기준](../verification/visual_verification_governance.md#upstream-devel-대비-페이지별-실루엣-하락-재검토)을 따른다.

체리픽 통합의 개별 검토 문서에는 원 PR head의 제출 TSV와 최종 통합 후보 TSV를 연결하고, 같은 페이지·출력
경로의 비교 결과를 적는다. 하락하면 하락폭에 관계없이 페이지·전후 수치·원인·보정 및 재검증 증적을 기록한다.
하락과 증적 누락을 해소한 뒤 통합 PR 제출·승인·병합을 진행한다.
[원 PR 대비 시각 하락 확인](multi_pr_update_branch.md#원-pr-대비-시각-하락-확인)을 따른다.

collaborator·maintainer의 조판·렌더링 PR review에는
[정본 보호 TSV 비교](../verification/visual_verification_governance.md#정본-보호-tsv의-공식-표시값-보존)도 기록한다.
공식 두 자리 표시값의 페이지별 하락은 허용하지 않는다. 일반 사용자·외부 contributor에게 이 검증이나
기준 글꼴 설치를 제출 의무로 요구하지 않으며, 통합 담당자가 보호 기준·후보 TSV와 실제 결과를 연결한다.

실제 사용한 HWP/HWPX·한컴 기준 PDF의 저장소 경로, 출처·SHA-256·검토 commit 포함
여부를 적는다. 실행한 명령과 대상 head·통과/실패/미실행 범위를 구분한다. 조판 원칙,
focused·전체 회귀·lint·Native/WASM·시각 검증 중 적용되는 것을 기록한다.
공식 기준 PDF에는 데스크톱 한컴 2020·2024의 `Hancom PDF` Print 출처를 적는다.
기존 웹한글기안기·Cairo·`Hwp 2022` PDF가 있으면
[재출력과 출처 확인](visual_fixture_evidence.md#35-시각-검증-원칙)에 따라 공식 판정에 사용한
새 PDF와 동일 입력의 재검증 결과를 연결한다. 출력 제품·빌드와 MCP 영수증 또는 수동 인쇄 기록을 적는다.
50 MiB 이상 PDF는 PR에서 제외하고 로컬 경로·바이트 수·SHA-256·출처·전체 쪽수와
[대용량 PDF 로컬 보관 확인](intake_and_review.md#28-검증-입력-커밋-확인)을 기록한다.

렌더링 회귀를 추가·변경했다면 관련 모든 페이지의 Native/fresh WASM 최저 일치율 90% 이상을
먼저 확인한 source SHA·TSV·직접 판독 증거를 연결한다. 실패한 기존 회귀는 원본 출력 보정 후
90% 이상 확인을 거쳐 필요한 검사만 변경했는지, 절대 px 좌표·고정 px 영역 대신 문단·줄·개체의
소유·순서·보존·포함·겹침 관계를 검사하는지 기록한다. 미달·미검증이면 완료 문구를 쓰지 않는다.

## 시각 증적과 남은 차이

입력·기준 PDF·쪽 대응, Native/fresh WASM review와 overlay의 안정 경로, 실제 지표와
사람이 직접 판독한 결론을 쓴다. 예외는 정본의 글꼴 증거 요건에 맞춰 별도로 증명한다.

90% 이상이어도 변경 영역·알려진 차이·사용자 지적 영역을 같은 배율로 확대해 수식의 모양·장평·
기준선·첨자·장식과 관계 기호 양쪽·본문·보기 번호·탭·줄 사이 간격을 독립 Print PDF와 대조한다.
Native/fresh WASM의 내용 식별자·확대 증거·원인·처리 결과를 기존 증적에 연결하고 점수 통과와
직접 판독을 구분한다. 미해결 결함이나 미검증이 있으면 해당 범위를 완료로 쓰지 않는다.

## Merge 후 contributor PR comment 계획

시각 검증을 판정에 사용했다면 최종 merge SHA와 CI URL, Visual Sweep 정본 링크,
merge SHA 고정 raw image URL, 남은 차이, `--body-file` 게시와 API 재조회를 계획한다.
기여자에게 게시할 문안은 한국어 존댓말로 준비한다. 메인터너 보정이 있으면 원 기여가 해결한
문제와 추가 보정이 필요했던 이유·범위를 구분해 설명하고 반말이나 책임 전가 표현을 쓰지 않는다.
원 PR이 웹한글기안기 PDF를 제시한 경우 코멘트에도 판정 제외와 실제 데스크톱 한컴
Print 제품·버전·영수증을 적는다. 리뷰 문서에만 기록하고 코멘트에서 생략하지 않는다.

이 파일은 작성 예시다. 각 review에 해당하지 않는 절은 이유를 적고, 실제 검증 전에는
예시 문장을 완료 사실로 옮기지 않는다. 필수 기록과 실행 순서는
[PR 접수와 리뷰 기록](intake_and_review.md)이 정한다.
