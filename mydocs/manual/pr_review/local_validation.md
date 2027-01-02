---
kind: guide
status: active
canonical: mydocs/manual/pr_review_workflow.md
last_verified: 2026-11-22
---

# 로컬 사전 검증

이 가이드는 PR의 코드·sample·frontend 변경을 로컬에서 확인하는 절차다. **PR 제출 전에 4.3의
변경 범위별 필수 검증과 해당 역할의 보조 절차를 빠짐없이 완료한다.** 일반 기여자의 제출 검증과
통합 담당 collaborator·maintainer의 추가 검증을 구분한다. 실행 head·base SHA, 명령·환경·실제 결과와 증적을 PR 본문 또는 기존 검증
기록에 연결한다. 비해당 항목은 변경 범위와 소비 경로를 근거로 구분하며, 실패·미실행 항목을
비해당으로 바꾸거나 새 PR의 CI에 넘겨 제출 전 검증을 대신하지 않는다. 정본에서 허용한 동일
code head의 기존 CI·증적 재사용은 그 조건을 확인해 기록한다.

| 적용 역할 | 검증 책임 |
| --- | --- |
| 일반 사용자·외부 contributor | 변경 범위에 따른 일반 검증과 Native/fresh WASM 시각 증적 제출. 조판 영향 PR의 편람 HWPX Native 383쪽 통과도 포함한다. 비공개 기준 글꼴 보유나 정본 보호 TSV 전체의 특별 하락 금지 검증은 제출 조건이 아니다. |
| 통합 담당 collaborator·maintainer | 위 일반 검증에 더해 조판·렌더링 영향 PR의 정본 보호 TSV 전체에 대한 특별 하락 금지 검증을 완료한다. 이 특별 검증의 원본 글꼴 확보·환경 정합·보정·재검증도 통합 담당자의 책임이다. 보호문서 일괄 실행 계획에는 실제 연결 그림 공급도 이관하고, `sample10` WASM 첫 쪽의 그림 세 개를 [연결 그림 공급 절차](../verification/visual_sweep_guide.md)에 따라 전쪽 실행 전에 확인한다. |

**조판에 영향을 주는 변경이 포함된 PR은 일반 기여자를 포함하여 제출 전 최종 head에서
행정업무운영 편람 HWPX Native 383쪽을 정본에 대조해 통과해야 한다.**
정본 보호 전쪽 검증에서 같은 head의 Native Skia로 같은 HWPX·기준 Print PDF·조판 세대·96 DPI·2px raw
실루엣을 사용해 383쪽 전부의 90% 하한과 페이지별 정본 표시값을 확인했다면, 해당 TSV와 실행 기록을
편람 증적으로 사용한다. 이 경우 `--handbook-gate`를 다시 실행할 필요가 없다.
동등한 전쪽 결과가 없으면 저장소 루트에서
`venv/bin/python scripts/visual_sweep.py --handbook-gate --out output/pr-review/<검증명>`을
실행한다. 다른 Visual Sweep 실행에 같은 옵션을 추가해도 된다. 지원 웹폰트 공급을 사용할 수 있다.
어느 경로든 하한 미달·정본 대비 하락·누락·쪽수 불일치는 제출 보류다. 실행 head·명령·결과와
전체 TSV를 기록한다.
편람 gate와 별도로, [정본 보호 TSV 전체의 특별 하락 금지 검증](../verification/visual_verification_governance.md#정본-보호-tsv의-공식-표시값-보존)은
통합 담당 collaborator·maintainer만 수행한다. 고정한 devel에서도 재현되는 글꼴 차이는 위 절의 환경별 리뷰 하한으로 판정한다. 일반 기여자에게 비공개 기준 글꼴 설치나 이 특별 검증의 재현을 요구하지 않는다.
기본 검증 환경에서 Native·fresh WASM 전쪽을 확인하며 추가 OS 실행은 위 절의 적용 조건과 영향 범위를 따른다.
일반 시각 검증의 자동 90% 하한과 쪽수·내용 보존을 확인한다. 제출 전 조판·렌더링 차이는
Native·fresh WASM 양쪽 모두 전쪽 98% 이상으로 보정하고, 가능한 경우 100%까지 개선한다.
동일한 글꼴을 확보해 적용할 수 없어 그 차이만 남은 쪽의 예외와 별도의 px 회귀 자격은
[페이지별 제출 판정](../verification/visual_verification_governance.md#페이지별-tsv와-pr-재검토-필수-조건)을 따른다.

체리픽 통합 담당자는 조판·렌더링 변경을 제출하기 전에 원 PR별 Native·fresh WASM 전쪽 TSV를
최종 후보와 같은 조건으로 쪽마다 비교한다. 원 PR보다 낮은 쪽이 하나라도 있으면 원인을 확인하고
해결한 뒤 전쪽을 다시 검증한다. 하락이나 증적 누락이 남으면 제출·승인·병합을 보류한다.
[원 PR 대비 시각 하락 확인](multi_pr_update_branch.md#원-pr-대비-시각-하락-확인)을 따른다.

조판 영향 PR은 편람 검사와 함께 **기여자 공통 보호 검사**도 제출 전 최종 head에서 실행한다.
공개 웹폰트로 재현을 확인한 4개 문서의 Native/fresh WASM을 한 번에 검사하며,
입력·기존 Print PDF·측정 조건을 자동 선택한다. 한컴 설치·MCP·비공개 기준 글꼴는 필요하지 않다.
[공통 검사 명령과 제출물](../verification/visual_sweep_guide.md#기여자-공통-보호-검사)을 따른다.
두 경로의 전쪽 TSV와 대표 review·overlay를 제출하고, 실행 실패·누락·쪽수 불일치 또는
해당 문서의 정본 raw 표시값 하락이면 제출을 보류한다. 이 검사는 변경 대상 문서 자체의
시각 검증과 통합 담당자의 정본 전체 특별 검증을 대체하지 않는다.

Native와 fresh WASM 시각 검증에서 원본 글꼴을 고를 때는
[시각 검증의 글꼴 선택 순서](../verification/visual_sweep_guide.md#시각-검증의-글꼴-선택-순서)를 따른다.
보호 문서의 글꼴 조건은 [공식 공급 자료](../../verification/protected-font-supply/README.md),
실행·재검증은 [공급 재현 절차](../verification/visual_sweep_guide.md#정본-보호-문서의-글꼴-공급-재현)를 따른다.
보호 시각 비교에는 필요한 기준 글꼴을 공급하고, Rust 회귀에는 아래 최소 글꼴 환경을 사용한다.

일반 제출은 **검증을 완료한 Open PR**로 한다. Draft는 미완성 설계·WIP의 조기 논의처럼 특별한
목적을 명시한 경우에만 사용하며, 에이전트는 작업지시자의 명시적 Draft 지시가 있어야 생성한다.
단순한 PR 생성 승인, 번호 확보, CI 시작·대기 또는 필수 검증 실패·미완료는 Draft 예외 사유가 아니다.
예외 Draft도 목적·미완료 항목·완료 계획을 본문에 적고 Ready 전환 전에 필수 검증을 모두 마친다.

선택한 검증과 정본이 허용한 재사용·비해당 사유를 PR별 검증 기록에 남긴다.
같은 checkout·target·Cargo cache를 공유하는 Cargo 계열 명령은 **반드시 하나가 끝난 뒤 다음
명령을 실행**한다.

로컬 검증 로그(`*.log`)는 저장소의 ignored `output/pr-review/<review-id>/logs/`에 기록한다.
`/private/tmp`이나 추적되는 문서·asset 경로에 로그를 만들거나 커밋하지 않는다. PR review 문서에는
실행 head·명령·결과와 필요한 증적의 위치를 요약한다. 검토 종료 뒤에는 **`output/pr-review` 전체**의
불필요한 산출물을 점검·정리한다. 검토별 저장 경로가 정리 범위를 제한하지 않는다. 삭제 전 사용·소유·
증적 보존 확인, 활성 작업·공유 캐시의 보존과 정리 결과 기록은
[merge 후속 처리](post_merge.md#77-branch-worktree-검토-전용-target-정리)를 따른다.

기존 회귀 실패는 [해결 PR의 선행 분석](../codex/docs_and_git_workflow.md#기존-이슈와-해결-pr의-선행-분석)으로
원 이슈·원 PR·실제 통합 및 후속 보정의 원인·기대값·검증 범위를 먼저 확인한다. 실패 항목마다
현재 base/head와 대조하며, 리베이스로 반영한 기능의 실패도 같은 순서로 조사한다.
필수 근거 부족·미해결 항목을 `미검증`으로 기록한 채 PR을 제출하지 않는다. 승인된 작업 범위는
근거 확보·원인 보정·실제 재검증까지 완료하며, 그 전에는 PR 생성·승인·통합을 보류한다.

기존 렌더링 회귀가 실패하면 검사부터 바꾸지 않는다. **원본 입력 출력 보정 → 독립 한컴 Print PDF와
Native/fresh WASM의 관련 모든 페이지에서 90% 이상 확인 → 독립 기대값에 따라 필요한 검사 변경**
순서로 진행한다. 새 회귀의 추가도 같은 90% 선행 조건을 따른다. 실물 배치는 절대 px 좌표·고정 px
영역으로 선택하지 않고 문단·줄·개체의 소유·순서·보존·포함·겹침 관계로 검사한다. 다만 완료된
해당 페이지의 Native/fresh WASM `silhouette_raw_match_percent`가 각각98% 이상이고 독립 PDF와 직접 판독을 마쳤으면
±2px 좌표 고정도 허용한다. 문서 전체98% 이상은 요구하지 않는다.
[페이지별 px 회귀 조건](visual_fixture_evidence.md#완료-페이지의-98-이상-실루엣과-px-좌표-회귀)을 따른다. 상세 절차는
[시각 선행 조건](visual_fixture_evidence.md#렌더링-회귀-테스트-신규-추가의-시각-검증-선행-조건)과
[기존 기대값 재검토](visual_fixture_evidence.md#기존-회귀-테스트의-기대값-재검토)를 따른다.

현재 브랜치에서 전쪽 Native/fresh WASM 최저 90% 이상·독립 PDF 쪽수 일치·직접 판독을
확인한 문서는 실패 검사를 먼저 재검토한다. **쪽수 검사도 포함**하며, 잘못된 px·고정 영역·과거
쪽수 핀은 문단·줄·개체 소속, 내용 순서·보존·포함·겹침 관계로 수정한다. 정확한 독립 기대값은
유지하고 구현을 고친다. 이미 보정한 문서는 과거 base 미달이나 이슈 등록만으로 제거하지 않는다.

전쪽 Native/fresh WASM 검증과 직접 판독을 마친 **현재 보정 대상 문서**는 기존 회귀가
통과 중이어도 그 문서를 사용하는 절대 px 좌표·고정 영역 검사를 확인하고 관계 검사로
바꾼다. 위 페이지별 98% 이상·직접 판독 조건을 충족한 쪽의 ±2px 좌표 검사는 유지·추가할 수 있다.
대상 문서의 원본 경로를 따라 검사·공용 corpus 참조를 확인하며 다른 문서로 범위를
확장하지 않는다. 기존 검사 함수 안에서 쪽 소속·내용 순서·누락·중복·포함·겹침을 보호하고,
독립 PDF 쪽수 대조에는 대응 내용 보존을 함께 검사한다. 원본 글자모양·셀 속성에서 계산한
크기와 실제 줄·개체의 포함 또는 비율 관계는 유지할 수 있다. 소스 단위를 px로 환산했다는
이유만으로 이 원본 계약을 제거하지 않는다. 변경 보고에는 기존에 이미 관계 검사였던 범위,
실제로 교체한 핀, 새로 보완한 내용 관계와 재사용한 시각 증거를 구분해 기록한다.

미달 문서는 **같은 원본·같은 미해결 범위가 기존 이슈에 등록되어 있는지 먼저 확인**한다.
등록되어 있으면 제거 전 검사 모듈 전체를 helper와 함께 `.rs.txt`로 보존하고, source commit·Git blob·
SHA-256·이전/보존 경로·활성 유지/제거 목록·복원 조건을 기록한다. 입력·PDF·검증 근거를 해당 이슈에
연결한 뒤 해당 회귀 함수·assertion·baseline/manifest 및 자동 수집 참조를 제거하고 남은 검증을 계속한다. 원본·PDF와 범위 밖의 정상 검사는 보존한다. 관련 이슈가 없을 때만
별도 이슈를 등록하며, **개인의 작업 이슈를 공통 이관 대상으로 자동 지정하지 않는다.**
상세 판정·기록은 [기존 기대값 재검토](visual_fixture_evidence.md#기존-회귀-테스트의-기대값-재검토)와
[기존 이슈 확인·처리](visual_fixture_evidence.md#90-미만-회귀-대상의-별도-이슈-이관)를 따른다.

**SHA를 고정한 `upstream/devel`에서 이미 90% 미만인 원본에 등록되어 있던 회귀 검사**가
부적합한 경우에만
[별도 이슈 이관](visual_fixture_evidence.md#90-미만-회귀-대상의-별도-이슈-이관)에 따라 기존 이슈 등록 여부를 먼저 확인하고
해당 회귀 검사와 HWP/HWPX/PDF를 활성 검증 경로에서 제거·이관한다. 별도 이슈에서
보정·90% 이상·확대 판독 후 관계형 회귀를 복원한다.
같은 원본·독립 Print PDF의 base/head 비교로 기존 미달을 입증한다. 현재 수정으로 생긴 회귀는
구현을 고치며, base가 미검증이면 이관 판정을 보류한다. 이관 범위와 현재 PR의 완료 범위를 구분한다.

90% 이상이어도 [수식·간격 확대 판독](visual_fixture_evidence.md#90-통과-후-수식간격의-확대-판독)을
수행한다. 변경 영역·알려진 차이·사용자 지적 영역을 같은 배율로 대조해 수식 모양·장평·미세 간격을
확인하고, 결함이 보이면 전체 회귀를 반복하기 전에 출력 보정과 새 source의 시각 재검증을 진행한다.

모든 PR review Cargo 실행은 기본 증분 빌드를 사용한다. macOS·Linux·Windows 모두 각 host의 **기본 rhwp
작업공간 아래 `target/pr-review` 한 곳**을 Native·WASM·lint·회귀에 재사용한다. review worktree가 바뀌어도
동일한 물리 경로를 절대 경로로 전달한다. `target/<issue>`, `target/pr-<번호>`, `target/pr-review/<issue>`나
worktree 안의 별도 `target/pr-review`를 새로 만들지 않는다. Cargo의 캐시를 재사용하더라도 실제
산출물의 소유와 최종 head 검증을 확인한다.

같은 target에서 기준과 후보를 번갈아 빌드하면 공통 경로의 실행 파일이나 `deps/librhwp.rlib`가
직전에 다른 소스로 만든 산출물로 덮일 수 있다. 산출물의 소유가 의심되면 해당 소스의 **라이브러리와
실행 파일을 함께** 다시 빌드해 상세 로그로 두 소스 unit의 재컴파일을 확인한다. 실제 변경 경계에
해당하는 대표 입력을 실행해 기준과 후보의 동작을 확인한다. 잘못된 산출물로 비교했다면 실제 후보로
다시 수행한다.

`target/pr-review`는 **이동하거나 이름을 바꾸지 않는다**. 최초 생성부터 최종 경로를 지정하고
다음 검토에도 같은 경로를 사용한다. 실행을 옮겨야 할 때는 아래의 nextest 아카이브와 CLI 묶음을 함께 옮긴다.

Cargo 검증을 시작하기 전에는 target 하위 directory와 실행 중인 Cargo/Rust 작업을 확인한다.
`target/pr-review`와 shared target/debug, target/release, target/release-test,
target/wasm32-unknown-unknown, 다른 작업의 산출물은 삭제 대상으로 가정하지 않는다.
다만 검증·후속 처리 종료 시에는 기본 작업공간의 `target/pr-review/debug` 전체를
[종료 정리 절차](post_merge.md#771-검토-전용-target)에 따라 삭제한다. 실행 중인 빌드·테스트가
없음을 확인하며, 공유 target 루트와 다른 profile은 재사용한다.

디스크 공간이 부족하면 공유 빌드 캐시를 정리하기 전에 종료된 검증용 Chromium/Puppeteer
임시 프로필의 삭제를 검토한다. 기본 후보는 24시간 이상 지난 항목이며 실행 중인 프로세스의
경로·열린 파일 참조와 잠금 PID를 확인한 뒤 정확한 임시 경로만 정리한다. 현재 프로필·일반
사용자 프로필·검증 증적은 보존하고 삭제 목록·확인 근거·전후 여유 공간을 로그에 남긴다.
Linux Snap 경로와 상세 절차는 [디스크 공간 정리](../dev_environment_guide.md#디스크-공간이-부족할-때)를 따른다.

`target/pr-review`의 종료된 오래된 증분 캐시도 디스크 정리 후보로 권장한다. 공유 target을
사용하는 Cargo·rustc·wasm-pack·wasm-opt 작업이 모두 종료된 뒤 사용하지 않는 정확한
`incremental` 하위 캐시 경로만 삭제한다. target 전체·프로필 디렉터리·실행 파일·`deps`·
`.fingerprint`와 다른 작업의 산출물은 보존하고, 삭제 경로·확인 근거·전후 여유 공간을 기록한다.
이 증분 캐시 정리와 검토 종료 후의 `target/pr-review/debug` 전체 삭제는 별개 절차다.

~~~bash
find "${rhwp_review_source_dir:?기본 작업공간 경로를 먼저 고정하세요}/target" -mindepth 1 -maxdepth 1 -type d -exec du -sh {} \;
pgrep -alf '(^|/)(cargo|rustc|wasm-pack)( |$)' || true
~~~

### 편람 130쪽의 WMF 렌더링 차이

여기서 130쪽은 TSV의 `page=130`, 즉 PDF의 130번째 쪽이며 지면에 인쇄된 쪽 번호는
122다. 2026-11-07 완료한 전쪽 검증(96 DPI, 색상 경계 보정 전 2px 실루엣)의 실제 값은
다음과 같다.

| 원본 | Native raw | fresh WASM raw | 경계 보정 후 보조값 |
| --- | ---: | ---: | ---: |
| 편람 HWP | 99.96% | 99.96% | 양쪽 99.97% |
| 편람 HWPX | 99.96% | 99.96% | 양쪽 99.97% |

HWP/HWPX의 Native·fresh WASM 네 결과 모두 **나머지 382쪽은 raw 100.00%**다.
일반 기여자에게도 적용되는 편람 검사는 이 중 HWPX Native의 383쪽을 선택하여
나머지 382쪽의 100.00%와 130쪽의 raw 99.96% 대비 하락이 없는지 확인한다. 필요한 글꼴은
지원 웹폰트 공급 경로를 사용할 수 있다. HWP·fresh WASM 및 다른 문서까지 정본 전체를
대조하는 특별 하락 금지 검증은 통합 담당 collaborator·maintainer가 별도로 수행한다.

행정업무운영 편람의 이 쪽에는 알려진 WMF 렌더링 차이가 있다. 이 WMF 영역을 독립 한컴
Print와 100% 일치시키는 보정을 이번 PR 검증의 완료 조건으로 요구하지 않으며, 100%를
강제하는 회귀 기대값도 추가하지 않는다. 130쪽은 전쪽 TSV에 포함하고 실제 raw와
review·overlay에서 확인한 WMF 차이를 그대로 기록한다.

### 공용 빌드 대기와 검토 SHA 재확인

아래에서 [공용 target](#고정-review-target과-실행-환경)을 먼저 지정한다. 같은 target에 접근하는
모든 로컬 리뷰 작업에서 Cargo·Clippy·WASM·nextest 명령을 `python3 scripts/review_guard.py --`
뒤에 둔다. 명령 전체가 끝나면 다음 작업 사본으로 실행 차례가 넘어간다. 프로세스 종료 시 OS가
잠금을 회수한다. 대기 중에는 target의 `.rhwp-review.lock` 파일을 지우거나 교체하지 않는다.
기존에 직접 실행한 명령은 이 잠금을 모르므로 사용 여부를 먼저 확인한다. 뒤의 OS별 예시 등에서
실행 옵션만 보여 주는 원래 명령도 정식 검토에서는 아래처럼 감싼다.

대기열을 거치는 로컬 통합 검사에서는 Cargo가 보고한 세 CLI의 실행 파일을
`output/pr-review/` 아래에 해당 명령 전용으로 복사한다. 복사 중 원본 교체, 사본의 실행 권한과
SHA-256을 검사한다. 검사가 성공하면 사본 해시를 다시 대조한다. 명령 종료 시 그 사본만
정리한다. 다른 작업이 공용 실행 파일을 교체해도 진행 중인 검사는 검증한 사본을 계속 사용한다.
macOS에서는 같은 볼륨의 파일 복제를 먼저 시도한다. 복제를 지원하지 않는 환경에서는 일반 복사를
사용한다. 공용 실행 파일과 하드 링크로 연결하지 않으며 사본 검사는 동일하다.

대기열을 거치는 `with-test-cli.mjs cargo nextest run --locked ... --tests`의 로컬 빌드도
실행 중에 다른 사본이 바꿀 수 있다. 따라서 [nextest의 빌드 재사용 절차](https://nexte.st/docs/ci-features/archiving/)로
이번 명령의 테스트 실행 파일도 고정한다.

- `cargo metadata`와 `cargo nextest list --list-type binaries-only`에 `--locked`를 적용한다.
  Cargo 프로필·대상·기능은 목록을 빌드할 때 전달한다. 공용 target을 하나만 사용한다.
- 이번 실행 전용 폴더에 테스트 실행 파일의 독립 사본을 둔다. 원본 경로와 교체 여부, 사본의
  SHA-256·실행 권한을 검사하고 새 목록의 실행 경로만 바꾼다. `nextest run`은 같은 작업 사본에서
  필터, 스레드, `--no-fail-fast` 등을 유지해 검사를 새로 실행한다. 사본·목록 변경은 성공으로
  처리하지 않는다. 명령 종료 시 전용 폴더를 정리한다.
- nextest가 성공하고 사본과 목록이 그대로면 실행 파일만 현재 작업 사본의
  `output/pr-review/.review-nextest.noindex/`에 보관한다. 공용 target의 실제 경로와 바이너리 ID별로
  한 개만 둔다. 다음 명령은 새로 빌드한 목록에 있는 사본을 실행 전용 폴더로 옮긴 뒤 원본과
  SHA-256을 대조한다. 파일이 없거나 내용이 다르면 새 원본을 독립 복사해 검사한다.
  심볼릭 링크·하드 링크는 거절한다. 기존 목록이나 테스트 결과는 재사용하지 않는다.
  보관한 사본도 [검토 종료 정리](post_merge.md#77-branch-worktree-검토-전용-target-정리)의
  `output/` 정리 대상이다.
- 외부 아카이브와 이미 제공한 메타데이터의 실행은 기존 경로를 유지한다.
  단일 `--test`나 `--lib`를 지정한 경우에도 공용 target은 순차 사용한다.

검토할 커밋을 확정할 때 후보와 `upstream/devel`, 원 PR **각각**의 전체 SHA를 기록한다.
긴 회귀·최적화 빌드·시각 검증 직전에는 이 기록으로 대조한다. 방금 조회한 값을 기대값으로
다시 설정하지 않는다. 다음 예시는 Bash에서 원 PR 하나를 검토하는 경우다. 아래 전체 회귀는
[최소 글꼴 환경](#회귀-테스트의-최소-글꼴-환경)에서 사전 검사를 통과한 뒤 실행한다.

~~~bash
export CARGO_TARGET_DIR="${rhwp_review_target_dir:?공용 target 경로}"
rhwp_guard_args=(--expect-head "${rhwp_review_candidate_sha:?후보 SHA}" \
  --expect-base "${rhwp_review_base_sha:?devel SHA}" \
  --pr "${rhwp_original_number:?원 PR 번호}=${rhwp_original_sha:?원 PR head SHA}")
# 통합 후보라면 나머지 원 PR마다 rhwp_guard_args+=(--pr "번호=전체SHA")를 추가한다.
python3 scripts/review_guard.py "${rhwp_guard_args[@]}" -- \
  node scripts/with-test-cli.mjs cargo nextest run --locked --cargo-profile release-test \
  --target-dir "$CARGO_TARGET_DIR" --tests --no-fail-fast
~~~

기존 실행의 격리·스레드·필터·기능 옵션을 유지한다. PowerShell에서는 같은 인자를 배열
`$rhwpGuardArgs`에 담아 `python3 scripts/review_guard.py @rhwpGuardArgs -- ...`로 전달한다.
원 PR이 없는 로컬 후보만 `--pr`를 생략한다. 커밋 전 개발 중에는 SHA 옵션 없이 대기열만 쓸 수 있다.
기본 원격은 `upstream`이며 필요하면 `--remote`로 변경한다.

- 실행 차례가 오면 한 번의 `git ls-remote`로 devel과 원 PR들을 조회하고 로컬 HEAD와 미커밋
  변경도 확인한다. 성공 직후 같은 검사를 반복한다. 누락·불일치·조회 실패 시 진행을 보류한다.
  원인을 확인해 기준과 후보를 다시 확정하고 [기능 보존](#리베이스로-반영한-pr의-기능-보존-검증)을
  포함해 영향받은 검증을 수행한다. 실패한 명령은 종료 코드와 함께 실패로 남긴다.
- Cargo를 쓰지 않는 시각 검증에는 시작 직전과 완료 직후
  `python3 scripts/review_guard.py "${rhwp_guard_args[@]}" --check-only`를 실행한다.
  결과를 채택하기 전 기존 PR 상태·CI·승인 확인은 그대로 수행한다.
- `review_nextest.py`, `review_font_preflight.py isolated --target-dir ...`,
  `review_base_tools.py`는 대기열을 직접 사용한다. 중첩 실행하지 않고 동일한 옵션을 해당
  스크립트에 전달한다. 기준판의 `--expect-head`는 `--source`의 실제 HEAD이며 `--ref`가 가리키는
  기준 SHA는 `--expect-base`와 같아야 한다. 격리 환경에서 원격 조회가 안 될 때는
  원격 확인이 가능한 프로세스에서 `review_guard.py`로 격리 명령과 그 안의 원래 실행 명령
  (예를 들어 `node scripts/with-test-cli.mjs cargo nextest run ...`)을 함께 감싼다.
  대기열이 내장된 계측 도구를 이 안에 다시 넣지 않는다.

### 최신 devel 비교용 빌드 보존

`git fetch upstream devel` 후 로컬 `devel`의 SHA가 `upstream/devel`과 같으면, 기본 rhwp 작업공간에서
`devel`을 빌드해 비교용 산출물을 확보한다. 작업 트리가 깨끗하고 실행 중인 빌드·테스트가 없는지
확인한 뒤 수행하며, 이 경우 비교용 임시 worktree 생성을 생략한다. 새 리뷰는 후보 브랜치로 전환하기
전에 기준 빌드를 확보한다.

공용 `target/pr-review`에서 완성한 Native 실행 파일과 WASM 패키지를 후보 빌드 전에
`output/pr-review/<검토명>/base-tools/` 아래에 고정한다. 기준 source SHA, 빌드 명령·옵션,
실행 파일과 WASM의 JS·바이너리 SHA-256을 같은 검토 디렉터리에 기록한다. 이미 같은 SHA·빌드
조건으로 고정한 산출물이 있고 해시가 일치하면 재사용한다. 시각 비교는 이 실행 파일을 `--rhwp-bin`,
WASM 패키지를 `--wasm-pkg`로 지정한다. 후보 역시 별도 output 경로에 고정한다.

후보 브랜치에서 실행 중인 검증이나 미커밋 변경이 있으면, 같은 SHA로 이미 고정한 기준 산출물을
사용하거나 해당 작업이 끝난 뒤 기준을 준비한다. `devel` 동기화로 기준 SHA가 달라졌다면 그 SHA를
빌드하고 보존한다.

#### 평소 리뷰

변경 범위에 따른 4.3의 검증과 기존 OS별 격리 절차를 따른다. 기준판 비교가 필요한 리뷰에서는
최신 `upstream/devel`과 일치하는 깨끗한 checkout에서 다음 명령으로 기준판을 고정하거나 재사용한다.

~~~sh
python3 scripts/review_base_tools.py
~~~

기본 기준 ref는 `upstream/devel`이다. 이미 지정된 `CARGO_TARGET_DIR` 또는 Cargo에 설정된
별도 target을 사용한다. Cargo가 일반 `target/`을 사용하는 환경에서는 Git 기본 작업공간의
`target/pr-review`를 사용한다. 기본 출력은 같은 기본 작업공간의
`output/pr-review/<기준 커밋의 전체 SHA>/base-tools/`다. 검토명이 주어지지 않은 경우 SHA를
검토명으로 사용하므로 연결된 worktree에서도 같은 기준판을 찾는다. 기존의 검토명 디렉터리를
사용하려면 `--out output/pr-review/<검토명>/base-tools`를 지정한다. 다른 공용 target은
`--target-dir`, 다른 기준 커밋은 `--ref`로 각각 바꿀 수 있다. 명시한 상대 경로는 실행 위치 기준이다.

새 `--out`을 지정하면 기본 SHA 디렉터리에 빌드 조건이 일치하는 기준판이 있는지 먼저 확인한다.
별도 경로의 기준판은 `--reuse-from <기준판>`으로 지정한다. 일치한 경우 Native·최적화한 WASM과
빌드 근거만 독립 복사하고 사본의 해시·도구·선택한 probe를 다시 검사한다. 명시한 기준판이
불일치하거나 파일이 바뀌면 중단한다. 이전 검사 결과와 브라우저 소비 증거는 가져오지 않는다.
동일한 출력 경로에 있는 기존 기준판의 검사도 유지한다.

최초 실행은 Native Skia CLI와 표준 release web 패키지를 전용 임시 위치에 빌드한 뒤 한 번에
공개한다. Cargo가 보고한 실행 파일과 설치본의 해시, Native·WASM 의존 파일에 기록된
소스 경로도 확인해 공용 target의 다른 checkout 산출물이 섞이면 중단한다. 같은 명령을 다시 실행하면 기준 SHA, 빌드 조건, 도구 및 고정 파일의 해시를 검사한다.
기준판을 만든 checkout의 도구·Cargo 설정으로 재사용하려면 다른 worktree에서도
`--source <기준-checkout>`을 지정할 수 있다. 빌드 조건을 의도적으로 바꾼 경우에는 새 출력 경로를 지정한다. 알려진 수정 전 증상이 있는 경우 실제 입력과 독립적으로 확인한
결과를 사용한다. 결정적인 CLI 출력은 `--probe <JSON>`의 `args` 배열과 `stdout_sha256`으로
빌드·재사용 직후 확인할 수 있다. 그림·편집 동작은 기존 재현 절차로 확인한다.
비교 시 고정한 `rhwp`(Windows는 `rhwp.exe`)와 `pkg`를 지정한다. Studio 또는 직접 WASM PNG
검증의 `RHWP_WASM_BUILD_MANIFEST`에 `base-tools/wasm/build.json`을 지정하면 실제 브라우저 초기화
응답 해시를 대조한다. 후보를 실행할 때는 후보의 manifest로 바꾼다.

#### 글꼴 환경이 바뀐 경우

- **전체 회귀를 시작하기 전과 격리 환경이나 임시 폴더가 바뀔 때** 전체 회귀에 사용할 동일한 격리
  프로세스 안에서 `python3 scripts/review_font_preflight.py isolated --binary <release-test-libtest>`로
  합성 글꼴 검사 한 건을 먼저 실행한다. 바이너리를 아직 준비하지 않았으면 `--binary` 대신
  `--target-dir <공용-target>`을 사용한다. 파일 접근을 차단하는 격리 방식은 호스트에서
  읽히는 개인 글꼴을 `--blocked-font <파일>`로 지정해 차단을 확인한다. 컴파일이나 합성 검사 전에
  Happiness Sans·Skia·통합 검사 fixture를 읽고, Rust 임시 디렉터리와
  `output/pr-review/regression-temp`에서 TTF·하위 디렉터리의 OTF를 생성·재열기·삭제한다.
  실제 회귀에 사용할 임시 경로를 명시하고 접근이 거절되면 해당 환경부터 바로잡는다. 실제 노출 목록과
  집중·전체 회귀는 기존 [최소 글꼴 환경 절차](#회귀-테스트의-최소-글꼴-환경)에 따라 확인한다.
- **보호 문서의 시각 검증에 쓰는 글꼴 공급이 바뀐 경우**에는
  [대표 쪽 글꼴 진단](../verification/visual_sweep_guide.md#글꼴-공급이-바뀐-경우의-대표-쪽-진단)에 따라
  `review_font_preflight.py visual`로 해당 backend의 선택 기록을 대조한 뒤, 기존의 동일 조건
  기준판·후보 전쪽 비교와 판독을 진행한다.

#### nextest 성능을 조사하는 경우

평소에는 [대기열](#공용-빌드-대기와-검토-sha-재확인)에서 `node scripts/with-test-cli.mjs cargo nextest run`을 실행한다. 단계별 시간이 필요할 때만 같은 격리 환경에서
아래처럼 실행한다. `--` 뒤에는 평소 쓰던 `cargo nextest run`의 인자 전체를 그대로 넣는다.
필터·스레드 수·프로필도 원래 실행에 맞춘다. `--timing`은 이번 실행의 새 파일 경로다.

~~~bash
python3 scripts/review_nextest.py "${rhwp_guard_args[@]}" \
  --timing "${rhwp_review_output:?이번 검토의 출력 디렉터리}/nextest-time.json" -- \
  --locked --cargo-profile release-test --target-dir "${rhwp_review_target_dir:?공용 target 경로}" \
  --tests --no-fail-fast
~~~

JSON은 Cargo 완료, 목록 수집 후 실행 시작, 첫 결과, 최종 집계와 종료 시각을 기록한다.
전체 통합 회귀에서 Cargo 완료부터 실행 시작까지는 실행 파일 고정과 테스트 목록 수집이 포함된다.
첫 테스트 시작은 결과 수신 시각과 개별 실행 시간에서 구한 추정값이다. 출력에서 확인할 수
없는 경계는 생략한다. 대기 시간은 표준 오류에 별도로 표시한다. SHA를 지정하면 종료 후 대조까지
완료해야 성공이며 `checking`이나 `blocked`는 통과 근거로 쓰지 않는다.

### 리베이스로 반영한 PR의 기능 보존 검증

리베이스 뒤에는 현재 작업의 개선과 **새 기준에서 들어온 PR의 기능 유지·개선**을 함께 확인한다.
충돌 없는 자동 적용도 포함한다. 작성자·reviewer·메인터너 보정·collaborator self PR에 같은 기준을 적용한다.

1. 리베이스 전 base, 새 `upstream/devel`, 리베이스 후 후보의 SHA를 고정한다. 두 base 사이의
   commit과 병합 PR을 확인하고, 각 PR의 본문·실제 diff·회귀 검사에서 제공하는 기능과 기대 동작을
   파악한다. 충돌을 해소한 파일만으로 대상을 정하지 않는다.
2. 들어온 PR별로 후보 변경과의 공통 호출 경로·데이터·조건·backend를 대조한다. 기존 재현 입력과
   정상 대조군, 중요한 적용·비적용 경계를 골라 **새 devel과 리베이스 후 후보를 같은 조건에서 실행**한다.
   원래 작업 대상의 검증도 유지한다. 기능상 영향이 없는 PR은 실제 diff·소비 경로를 근거로 비해당
   사유를 적으며, 시험하지 않았다는 이유로 비해당 처리하지 않는다.
3. 기능의 실제 소비 지점까지 확인한다. 해당 PR이 다루는 편집·저장·열기·Native ABI·브라우저 동작 등은
   그 실행 경로에서 검증한다. 조판·렌더링은 같은 원본·독립 한컴 Print PDF의 전쪽 Native/fresh WASM
   TSV와 review·overlay 직접 판독을 대조한다. 컴파일·전체 CI 성공이나 코드가 남아 있다는 사실만으로
   기능 보존을 판정하지 않는다.
4. **기존 기능이 유지되거나 개선되고 현재 작업의 필수 검증도 충족하면 다음 단계로 진행한다.**
   기능·내용 보존·배치·출력 품질이 하나라도 후퇴하면 구현이나 충돌 해소를 보정하고, 영향받은
   원래 작업과 반영 PR 양쪽을 새 후보에서 다시 검증한다. 다른 입력의 개선·평균값으로 후퇴를
   상쇄하거나, 기존 검사·baseline·허용치를 완화해 통과시키지 않는다. 시각 판정은
   [devel 대비 페이지별 하락 기준](../verification/visual_verification_governance.md#upstream-devel-대비-페이지별-실루엣-하락-재검토)과
   90%·쪽수·내용 보존·확대 판독 조건도 함께 적용한다.
5. 기존 PR 본문 또는 검토 기록에 `반영 PR/기능 → 새 base/후보 SHA → 입력·명령·실제 결과 →
   유지/개선/후퇴/미검증 → 보정·재검증 결과`를 연결한다. 리베이스 전 실행은 출처 기록이며 새
   후보의 검증으로 표시하지 않는다. 실행으로 확인한 후퇴와 필수 증거 부족을 구분하고, 어느 쪽이든
   해소 전에는 준비 완료·새 PR 생성·승인·통합을 보류한다. 별도 보고서 파일을 중복 작성할 필요는 없다.

collaborator·maintainer는 이 기능 보존 검증에
[정본 보호 TSV의 공식 두 자리 표시값 보존](../verification/visual_verification_governance.md#정본-보호-tsv의-공식-표시값-보존)도
적용한다. 일반 사용자·외부 contributor에게 기준 글꼴 설치나 이 특별 보호 검증의 재현을 요구하지 않는다.
수용한 최종 전쪽 검증에서 공식 표시값이 상승하면 위 정본 절차에 따라 보호 하한도 상향하고,
이후 검증에 갱신한 TSV와 manifest를 사용한다.

### 고정 review target과 실행 환경

각 OS의 [빌드 병렬도 예시](../dev_environment_guide.md#빌드-병렬도)는 `CARGO_BUILD_JOBS`의
시작값으로 **논리 CPU 수 − 2, 최소 1개**를 권장한다. 강제값은 아니며 Native·WASM·테스트
컴파일의 메모리·동시 작업·빌드 성능에 맞게 조절한다. 테스트 실행 스레드와 구분하며,
fresh WASM의 `codegen-units=16`도 환경에 따라 조절할 수 있는 권장값이다. WASM용 설정은
해당 빌드 명령 범위에만 적용한다.

먼저 **기본 작업공간의 저장소 루트에서**, review worktree로 이동하기 전에 절대 경로를 고정한다.
이 변수는 같은 셸에서 이후 검증 전체에 유지한다. 이미 review worktree에 있다면 기본 작업공간으로 돌아가
준비하며, 그 worktree의 `git rev-parse --show-toplevel`을 공용 cache의 기준으로 사용하지 않는다.

macOS·Linux 및 POSIX 셸:

```bash
rhwp_review_source_dir="$(git rev-parse --show-toplevel)"
rhwp_review_target_dir="${rhwp_review_source_dir}/target/pr-review"
export CARGO_TARGET_DIR="$rhwp_review_target_dir"
```

PowerShell(운영체제와 무관하게 동일):

```powershell
$rhwpReviewSourceDir = (Get-Item -LiteralPath (git rev-parse --show-toplevel)).FullName
$rhwpReviewTargetDir = Join-Path $rhwpReviewSourceDir 'target/pr-review'
$env:CARGO_TARGET_DIR = $rhwpReviewTargetDir
```

Windows cmd에서는 기본 작업공간에서 `RHWP_SOURCE_DIR`를 절대 경로로 고정하고
`RHWP_REVIEW_TARGET_DIR=%RHWP_SOURCE_DIR%\target\pr-review`를 유지한다. 대화형 cmd의 준비 예시는 다음과
같으며 `.cmd` 파일에서는 `%R` 대신 `%%R`을 사용한다.

```bat
for /f "delims=" %R in ('git rev-parse --show-toplevel') do set "RHWP_SOURCE_DIR=%R"
set "RHWP_REVIEW_TARGET_DIR=%RHWP_SOURCE_DIR%\target\pr-review"
set "CARGO_TARGET_DIR=%RHWP_REVIEW_TARGET_DIR%"
```

모든 Cargo `--target-dir`와
WASM의 `CARGO_TARGET_DIR`는 위에서 고정한 같은 경로를 사용한다. 명시한 `--target-dir`는 환경변수보다
우선하므로 환경변수만 설정한 뒤 상대 target 옵션을 그대로 쓰지 않는다. 공유 cache를 쓰는 다른 Cargo
작업이 있으면 종료·소유를 먼저 확인하고 순차로 실행한다. 별도 경로는 사용자 명시 지시가 있을 때만 쓴다.

전체 Rust 회귀의 기본 명령은 다음과 같다. 같은 `target/pr-review`를 사용하는 Cargo 계열 명령은 반드시
앞 명령의 종료를 확인한 뒤 실행한다.

검토 명령에는 `--locked`를 넣어 Cargo가 검토 checkout의 `Cargo.lock`을 갱신하지 못하게 한다.
`run-rust-test.mjs`도 이를 기본 적용한다. lockfile 자체를 의도적으로 바꾸는 의존성 갱신 작업만 별도
검증에서 이 규칙을 벗어날 수 있다.

새 검사는 기존 자동 수집·suite·Native 실행 경로에서 실제로 실행되는지 먼저 확인한다.
`ci.yml`에 불필요한 개별 호출을 추가하지 않으며, 실행 누락으로 추가가 필요한 경우에는
[CI 테스트 호출 추가 기준](../github_operations.md#531-ci-테스트-호출-추가-기준)을 따른다.

`wasm-pack`은 Cargo build 전에 별도 metadata를 실행하므로, WASM 검증은 raw `wasm-pack build` 대신
아래 wrapper를 사용한다. wrapper는 두 Cargo 호출 모두에 `--locked`를 적용한다.

```bash
CARGO_TARGET_DIR="${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" scripts/wasm-pack-locked.sh --target web --out-dir pkg
```

반복 검증에는 macOS/Linux 셸에서 다음 alias를 사용할 수 있습니다.

```bash
alias rhwp-wasm-build='CARGO_TARGET_DIR="${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" scripts/wasm-pack-locked.sh --target web --out-dir pkg'
rhwp-wasm-build
```

Windows PowerShell에서는 native wrapper를 사용합니다.

```powershell
if (-not $rhwpReviewTargetDir) { throw '기본 작업공간에서 공용 target 경로를 먼저 고정하세요' }
$env:CARGO_TARGET_DIR = $rhwpReviewTargetDir
.\scripts\wasm-pack-locked.ps1 --target web --out-dir pkg
Remove-Item Env:CARGO_TARGET_DIR
```

`cmd.exe`에서는 아래 `doskey` macro로 같은 native wrapper를 현재 세션에 등록할 수 있습니다. 새 `cmd.exe`를
열면 다시 등록해야 합니다.

```bat
doskey rhwp-wasm-build=scripts\wasm-pack-locked.cmd --target web --out-dir pkg $*
if not defined RHWP_REVIEW_TARGET_DIR exit /b 1
set "CARGO_TARGET_DIR=%RHWP_REVIEW_TARGET_DIR%"
rhwp-wasm-build
set "CARGO_TARGET_DIR="
```

문서의 명령은 고정 `--test-threads` 값을 쓰지 않는다. nextest 기본 동시성을 먼저 사용하고, 현재
host의 논리 CPU·메모리·동시 작업을 확인한 뒤에만 `--test-threads <현재 환경에 맞는 값>`으로 조정한다.
논리 CPU 확인은 macOS `sysctl -n hw.logicalcpu`, Linux `getconf _NPROCESSORS_ONLN`, PowerShell
`[Environment]::ProcessorCount`를 사용한다. CPU 수를 그대로 쓰는 것도 의무가 아니며, 메모리가
부족하거나 다른 작업이 있으면 더 낮은 값을 선택하고 실제 실행 시간을 기록한다.

~~~bash
node scripts/with-test-cli.mjs cargo nextest run --locked \
  --cargo-profile release-test \
  --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" \
  --tests --test-threads <현재_환경에_맞는_값> --no-fail-fast
~~~

`cargo test --profile release-test --tests`는 이 전체 integration 회귀의 대체 명령이 아니다.
unsharded libtest 경로는 nextest 우선순위, `--no-fail-fast`, 고정 review target 계약을 따르지
않으므로 전체 integration 검증에는 반드시 위 `node scripts/with-test-cli.mjs cargo nextest run --locked` 명령을 사용한다.
`cargo test`는 이 문서가 정확한 test target 또는 Native Skia lib 범위를 지정한 focused 명령에만
쓴다. 실수로 전체 `cargo test`를 시작했다면 중지하고, 그 실행을 검증 결과로 기록하지 않는다.

### 정책 검사의 base 고정

PR 제출·검토의 manifest 및 unit-tier 검사는 `--check`만 실행하지 않고 비교 base SHA를 함께
전달한다. 단독 검사는 현재 정책 정합성을 확인하지만 PR base 대비 증가를 모두 검출하지 않는다.
CI와 같은 비교 범위를 사용하도록 검증 전에 최신 대상 branch를 fetch하고 SHA를 고정한다.

~~~bash
git fetch upstream devel
rhwp_review_base_sha="$(git rev-parse upstream/devel)"
git rev-parse "$rhwp_review_base_sha" HEAD
~~~

아래 정책 명령은 같은 셸에서 이 준비 후 실행한다. 이미 열린 PR의 base가 다르면 실제 PR base
SHA를 fetch해 사용하고, 검증 기록에 base/head SHA를 남긴다. CI의 PR base가 전진했으면 새 base로
정책 비교를 다시 수행한다. 단순 base 확인을 위해 source branch를 merge/rebase하지 않는다.
manifest `--check`는 아래처럼 파생 상태를 준비한 review worktree에서만 실행하고, unit-tier는
무생성 검사다. 기여자는 [CONTRIBUTING의 worktree 준비](../../../CONTRIBUTING.md#rust-검증-worktree-준비와-실행)에서
고정한 `rhwp_review_base_sha`를 그대로 사용한다. 정책 실패를 감추기 위해 비교 base를 HEAD로
바꾸거나 기준선·테스트 assertion을 완화하지 않는다.

### integration test source 추가와 자동 sharding

새 회귀·계약 테스트는 `tests/cases/issue_<번호>_<설명>.rs` 또는
`tests/cases/<계약명>.rs`로 작성한다. 기여 PR은 이 원본만 포함한다. 기여자의 일반 branch checkout에서는
`--prepare`와 `--check`를 실행하지 않는다. `--check`는 준비된 파생 상태를 검사하므로 새 원본만 있는
정상 PR checkout에서는 manifest 누락을 보고한다. Cargo는 이 원본 파일을 개별 binary로 자동 발견하지
않으므로, **PR review 전용 worktree에서만** 다음 준비 단계를 실행한다. 이 단계는 삭제·이름변경을
동기화하고 신규 source를 현재 weight가 가장 낮은 suite에 배정한 뒤 harness를 작업 checkout에만 만든다.
기본 `--prepare`는 `Cargo.toml` registry를 바꾸지 않는다. 매번 원본을 조사해 manifest와
harness를 다시 계산하고 검사한다. 기존 파일과 바이트가 같을 때만 쓰기를 생략해 수정 시각을
유지한다. 원본·의존성이 달라졌을 때의 재컴파일은 기존대로 Cargo가 판정한다.

~~~bash
node scripts/rust-test-suite-manifest.mjs --prepare
node scripts/rust-test-suite-manifest.mjs --check --base-ref "${rhwp_review_base_sha:?검증할 PR base SHA를 먼저 고정하세요}"
node scripts/run-rust-test.mjs issue_1234_short_description \
  -- --cargo-profile release-test --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}"
~~~

`tests/generated/*.rs`, unit-tier inventory, manifest는 직접 편집하거나 PR에 stage하지 않는다. Cargo generated
block은 통합 불가 예외 target이 바뀐 메인터너 전용 PR에서만 `--sync-cargo-targets`로 marker 블록만 동기화한다.
검증이 끝나면 이 파생 변경은 review worktree에서 복원한다. `--prepare`가 이름 변경·삭제와 신규 source를
함께 처리하므로 일반 PR에 `--generate`·`--sync`·`--rebalance` 결과를 포함하지 않는다. 기여자가
PR 전 검증으로 실행할 명령은 `node --test scripts/tests/rust-test-suite-manifest.test.mjs`와 변경 범위의
Rust test이며, source-side `#[cfg(test)]`를 바꾼 경우에는 `node scripts/rust-unit-test-tiers.mjs --check --base-ref "${rhwp_review_base_sha:?검증할 PR base SHA를 먼저 고정하세요}"`도
실행한다. 이 unit-tier 검사는 파생 파일을 만들지 않는다. 반면 manifest 파생 파일 일치 검사는 review
worktree와 CI의 책임이다. 경로·crate-root·feature-gated 의존성이 탐지된 source는 기본적으로 singleton
exception으로 보존한다. module harness 호환성을 실제 실행으로 확인한 경우에만 메인터너가
`suite-policy.json`의 좁은 `moduleIntegrationOverrides`로 필요한 blocker만 허용해 suite에 배정한다.

제품 소스의 `#[cfg(test)]`는 root `src/`와 내부 `crates/*/src/`의 기존 모듈별 테스트 수와 test
support 항목을 기준선으로 관리한다.
`integration_ready`는 공개 integration test 이동 후보, `test_support`는 제한된 지원 API가 필요한 후보,
`white_box`는 private 구현 불변식으로 남길 후보이다. 다음 검사는 새 모듈·지원 항목 또는 기존 모듈의
테스트 증가를 실패시키며, 단계적으로 `tests/cases/`로 옮겨 감소하는 변경은 허용한다.

~~~bash
node --test scripts/tests/rust-unit-test-tiers.test.mjs
node scripts/rust-unit-test-tiers.mjs --check --base-ref "${rhwp_review_base_sha:?검증할 PR base SHA를 먼저 고정하세요}"
~~~

PR CI는 `github.event.pull_request.base.sha`의 integration manifest를 읽어 현재 source와
비교한다. unit-tier inventory는 PR base와 현재 source에서 메모리로 재계산한다. 새 최상위 `tests/*.rs`는 generated manifest에 등록해도 실패하며 새 source는
`tests/cases/` 아래만 허용한다. `--accept-baseline`은 crate 이동에 따른 로컬 경로 기준선 갱신
도구이지 테스트 수 증가 승인 수단이 아니다. CI는 Git rename으로 확인되는 순수 이동만 대응시키고
base 대비 module·support item·총 테스트 수 또는 최대값 증가를 실패시킨다.

로컬 전체 nextest와 CI nextest archive는 manifest에서 생성된 root Cargo `[[test]]` target을 사용한다.
내부 `crates/*`의 lib test는 로컬 workspace `default-members`와 CI의 `Test internal Rust crates` gate가
실행한다. 따라서 새 일반 test source는 integration binary 수를 늘리지 않고, private white-box test는
production crate 경계와 함께 독립 binary로 점진 분리할 수 있다.

정상 입력의 parse→serialize→reparse (IrDiff-0, #2740) 는 cargo-fuzz 범위가 아니다.
그 공백은 M04 property 계층이다. CI 전용 싼 job 은
`.github/workflows/proptest-roundtrip.yml` 이고, 로컬은 다음으로 같은 필터를 돌린다.

~~~bash
node scripts/rust-test-suite-manifest.mjs --prepare
node scripts/run-prop-roundtrip.mjs --cargo-test
~~~

`prop_roundtrip_ci` 는 항상 돈다. `prop_edit_plan` / `prop_hwpx_roundtrip` /
`prop_hwp5_roundtrip` / `prop_m04f_*` 원본이 `tests/cases/` 에 없으면 skip 하고,
있으면 집는다. 기본 8 cases. 전체 화력은 `PROPTEST_CASES`. 정규 nextest archive
도 같은 원본을 자동 실행한다. M04-f 변형·스킵 정직 표는
`tests/fixtures/proptest_m04f/` (`python tools/proptest_roundtrip/gen_m04f_catalogs.py`).

### 시각 대조용 최신 바이너리 준비는 별도다

renderer/layout 변경을 한컴 기준 PDF와 비교할 때는 비교 하네스가 수정 후 바이너리를 실행하도록 다음
명령을 먼저 쓸 수 있다.

~~~bash
cargo build --profile release-test --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}"
RHWP_BIN="${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}/release-test/rhwp" \
  venv/bin/python tools/fidelity_compare/fidelity_compare.py <키> <시작쪽> <끝쪽> \
  --out-dir output/pr-review/<review-id>/fidelity-<키>
~~~

위 `--target-dir`의 공용 `target/pr-review`는 **Cargo 컴파일 캐시**이며 모든 검토에서 재사용한다.
반면 `--out-dir output/pr-review/<review-id>/fidelity-<키>`는 **해당 실행의 비교 증적 저장 위치**다.
TSV·PNG·보고서를 검토별로 구분하므로 공용 빌드 캐시 재사용과 충돌하지 않는다. 증적을 나누기 위해
별도 Cargo target을 만들지 않으며, 서로 다른 head·입력·실행의 증적을 같은 경로에 덮어쓰지 않는다.

`cargo build`는 **컴파일 전용 준비 단계**이며 테스트를 실행하지 않는다. 시각 보정 중에는 이 명령으로
빠르게 최신 SVG를 확인하되, code head가 바뀐 뒤 PR 검증을 완료하려면 위의 전체 `node scripts/with-test-cli.mjs cargo nextest run
... --tests --test-threads <현재_환경에_맞는_값> --no-fail-fast`를 다시 성공시켜야 한다. 하네스 옵션과 기준 PDF provenance는
[`tools/fidelity_compare/README.md`](../../../tools/fidelity_compare/README.md)를 따른다.

2026-08-09 Linux 검증 호스트(`ubuntu-ted`, Intel Xeon E5640 16 vCPU, RAM 15 GiB)에서 이 명령의 fixed
target cold run은 build 포함 17분 42초였다. 같은 target을 그대로 쓴 warm run은 compile 0.96초·전체 8분
27초였고, 최신 priority 설정을 포함한 재검증은 compile 0.75초·5,470/5,470 통과·전체 7분 56초였다.
test 자체의 실행 시간은 host 부하에 따라 달라지므로, 이 수치는 재컴파일 제거 효과와 해당 시점의 측정값을
분리해 읽는다.

macOS도 POSIX 명령은 동일하다. 과거의 `--test-threads 12` 측정값은 해당 host의 증적일 뿐 기본값이
아니다. `sysctl -n hw.logicalcpu`와 `sysctl -n hw.memsize`로 현재 환경을 확인하고, 기본 동시성 또는
사용자가 선택한 값을 쓴다.

Windows는 cargo-nextest가 설치되어 있고 PowerShell 또는 cmd에서 Windows 경로만 일관되게 사용하면 같은
방식으로 가능하다. 2026-08-09 `win10-ted`의 cmd 환경(4 logical CPU, RAM 8 GiB)에서
`cargo-nextest 0.9.140`과 `target\\pr-review`를 실제로 검증했다. 긴
`overflow_cell_baseline` 선택 실행은 cold build 포함 18분 55초(build 12분 27초, test 363.036초), 같은
target을 재사용한 warm 실행은 6분 11초(build 2.74초, test 359.563초)로 통과했다. Windows 전체 `--tests`
실행 명령도 아래와 같지만, 이 확인에서는 target 재사용을 직접 검증할 수 있는 장시간 baseline만 실행했다.
이 host의 4 thread 측정값은 역사적 증적이며, 다른 Windows host의 기본값이나 상한이 아니다.

~~~powershell
# 준비한 같은 셸에서 review worktree의 루트로 이동한 뒤 실행한다.
if (-not $rhwpReviewTargetDir) { throw '공용 target 준비가 필요합니다' }
node scripts/with-test-cli.mjs cargo nextest run `
  --locked `
  --cargo-profile release-test `
  --target-dir $rhwpReviewTargetDir `
  --tests --test-threads <현재_환경에_맞는_값> --no-fail-fast
~~~

PowerShell의 `target/pr-review`는 Windows에서 정상 경로로 해석된다. WSL 경로와 Windows 경로, 또는 서로
다른 shell의 환경 변수 문법을 같은 명령에 섞지 않는다.

### 장시간 baseline의 조기 실행

`overflow_cell_baseline::overflow_cell_lines_do_not_grow`는 samples 전수를 자체 worker로 검사해 60초를
넘길 수 있다. `.config/nextest.toml`은 generated suite 안의 이 module에 `priority = 100`을 적용한다. nextest는 개별 테스트를
별도 프로세스로 스케줄하므로, 동일한 nextest run의 시작 시점에 이 long-running baseline을 먼저 배치하면서도
별도 Cargo 프로세스·별도 target을 병렬로 열지 않는다. `SLOW` 행은 시작 로그가 아니라 60초 경과 알림이므로
출력 순서만으로 시작 순서를 판단하지 않는다. 2026-08-09 전체 run에서 이 baseline은 시작 뒤 다른 3,923개
테스트 완료와 겹쳐 실행됐고, 최종 472.343초에 통과했다.

이 설정은 OS thread를 추가하는 방식이 아니라 nextest의 test-process 우선순위 lane이다. 해당 baseline은
내부 worker를 이미 사용하므로, host마다 고정 `threads-required`를 강제하면 작은 Windows host나 CI runner의
전체 병렬도를 오히려 낮출 수 있다. 새로 60초 이상으로 반복 확인된 baseline은 실행 시간 근거와 함께 같은
override에 추가한다. 임의의 모든 느린 테스트를 정적 목록으로 넣지 않는다.

## 4.1 PR branch fetch

~~~bash
git fetch upstream pull/N/head:local/prN
~~~

## 4.1.1 devel 정합 가시성 검토 branch

사용자가 터미널·VS Code에서 진행을 보거나 외부 PR을 실제 merge 대신 누적 체리픽으로 검토하면,
PR head를 기본 작업트리에 바로 checkout하지 않는다. 먼저 clean한 기본 작업트리에서 현재 PR head를
포함한 가시성 branch를 만든다. 시작 전에 `upstream/devel`이 PR head의 조상인지 확인해, VS Code 그래프에서
`devel` 위의 contributor 변경과 이후 메인터너 보정이 함께 보이게 한다.

~~~bash
git status --short
git fetch upstream devel pull/N/head:refs/remotes/upstream/prN-head
git merge-base --is-ancestor upstream/devel upstream/prN-head
git switch -c review/<contributor>-<yyyymmdd> upstream/prN-head
git status --short --branch
~~~

- 사용자 또는 다른 도구의 변경이 있으면 중단하고 보고한다.
- 시작·적용·conflict·검증 상태 보고에 검토 branch명, 기준 devel SHA, 원 PR 번호와 적용 SHA를 적는다.
- 검토 산출물과 메인터너 보정은 이 branch에만 연속해서 쌓고, devel에는 직접 commit하지 않는다. 보정 단계가
  시작됐다고 `review/prN-maintainer` 같은 두 번째 local branch를 만들거나 checkout하지 않는다.
- PR head가 최신 `upstream/devel`의 조상이 아니면 여기서 억지 merge나 rebase를 하지 않는다. 오래된 base
  처리로 전환해 source head를 다시 고정한 뒤, 같은 가시성 branch에서 후속 단계를 이어간다.
- CI 또는 승인 대기 중에는 branch를 유지한다. 종료 뒤 cleanup은 [merge 후속 처리](post_merge.md)의
  branch/worktree/target 정리 게이트를 따른다.

## 4.2 merge simulation

새 PR 제출 후보는 최신 base와의 병합뿐 아니라 **리뷰어가 지정되지 않은 본인 계정의 기존
열린 PR 전체와의 병합도 생성 전에 시뮬레이션한다.** 이미 리뷰어가 지정된 PR은 작업 중이므로
제외하고 근거를 기록한다. 리뷰어 미지정 Draft는 포함하며 각 대상 PR의 최신 head를 fetch해
고정하고 후보와 개별 비교한다. 함께 통합할 대상 PR은 예정 순서의 누적 결과도 확인한다.
대상 조회·갱신·제출 보류 조건은
[제출 전 병합 시뮬레이션](../codex/docs_and_git_workflow.md#4-제출-후보와-본인-열린-pr의-병합-시뮬레이션)을 따른다.

현재 작업 트리와 원 PR branch를 건드리지 않는 기본 경로는 다음과 같다. `head SHA`가
가리키는 정확한 commit을 사용하며, 기존 PR을 실제로 merge하거나 push하는 명령이 아니다.

~~~bash
# 후보와 최신 base, 각 기존 PR의 fetch·SHA 확인 후 실행한다.
rhwp_merge_log_dir="output/pr-review/<review-id>/logs"
mkdir -p "$rhwp_merge_log_dir"
git merge-tree --write-tree \
  "${rhwp_review_base_sha:?최신 base SHA를 먼저 고정하세요}" \
  "${rhwp_review_candidate_sha:?제출 후보 SHA를 먼저 고정하세요}" \
  > "$rhwp_merge_log_dir/candidate-base-merge-tree.log" 2>&1

# 본인의 리뷰어 미지정 열린 PR마다 반복한다. 각 실행의 종료 코드를 확인하고 기록한다.
git merge-tree --write-tree \
  "$rhwp_review_candidate_sha" \
  "${rhwp_existing_pr_head_sha:?기존 PR 최신 head SHA를 먼저 고정하세요}" \
  > "$rhwp_merge_log_dir/pr-${rhwp_existing_pr_number:?기존 PR 번호를 먼저 지정하세요}-merge-tree.log" 2>&1
~~~

종료 코드 0은 충돌 없음, 1은 병합 충돌이며 그 밖의 실패도 제출을 막는다. 첫 검사부터
결과를 판정하고 실패한 상태에서 다음 명령으로 덮어쓰지 않는다. 로그에 기록된 tree SHA만
보고 성공으로 처리하지 않는다. PR별 SHA·명령·종료 코드·충돌 파일·로그를 기존 검토 기록에
남기고, 생성 직전 목록이나 SHA가 바뀌면 영향을 받는 검사를 다시 실행한다.

실제 merge 상태와 결과 tree를 더 조사해야 할 때만 작업 전용 임시 worktree에서 다음 경로를
사용한다. 현재 구현·검증 작업 트리에서 직접 실행하지 않는다.

~~~bash
git switch -c prN-merge-test upstream/devel
git merge local/prN --no-commit --no-ff
git status
~~~

devel 위에 PR head를 합친 결과 tree와 conflict를 확인한다. 승인된 보정 범위에서는 양쪽 기능을
보존해 충돌을 해소하고 영향 검증과 시뮬레이션을 다시 수행한다. 원격 변경과 범위 밖의 추가
조치는 기존 승인 절차를 따른다. 여러 PR의 누적 검토는
[다수 PR과 update branch](multi_pr_update_branch.md)를 따른다.

## 4.3 변경 범위별 기본 검증

**Rust source 또는 Rust test/baseline helper를 한 줄이라도 바꾼 PR은 아래 lint 묶음이 실패하면 생성하지
않는다.** 테스트 전용 변경이나 기존 baseline 분할도 예외가 아니다. #6390처럼 test/baseline만
바꾼 경우에 `fmt`와 focused nextest만 실행하고 Clippy를 GitHub CI에 넘기는 해석이 가능했던 것이
기존 절차의 결함이었다.

```bash
# PR review worktree에서만 실행: 파생 suite는 검증 뒤 stage하지 않는다.
node scripts/rust-test-suite-manifest.mjs --prepare
cargo fmt --all
cargo fmt --all -- --check
cargo clippy --locked --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" -- -D warnings
cargo clippy --locked -p rhwp --lib --target wasm32-unknown-unknown \
  --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" -- -D warnings
cargo build --locked --workspace --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}"
cargo clippy --locked --workspace --all-targets --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" -- -D warnings
node scripts/rust-test-suite-manifest.mjs --check --base-ref "${rhwp_review_base_sha:?검증할 PR base SHA를 먼저 고정하세요}"
```

이 묶음은 CI `Lint (fmt, clippy, WASM check)`의 Format check, native root Clippy, WASM32
Clippy, workspace all-target Clippy와 대응한다. CI에만 있는 Node/Python 계약 검사는 변경 범위가
해당할 때 아래 표와 workflow 전용 절차에 따라 추가한다. `cargo fmt --check` 또는 native
`cargo clippy` 하나만 실행하면 각각 Format check 또는 WASM·workspace lint 오류를 놓친다.

`src/**` 또는 `crates/*/src/**`의 `#[cfg(test)]`를 변경했을 때만 다음 policy 검사를 위 묶음 뒤에
추가한다. 이 검사는 파생 파일을 만들지 않는다.

```bash
node scripts/rust-unit-test-tiers.mjs --check --base-ref "${rhwp_review_base_sha:?검증할 PR base SHA를 먼저 고정하세요}"
```

`--prepare`가 만든 `tests/generated/`와 `tests/suites/manifest.json`은 검증 증적일 뿐 source PR에
stage하지 않는다. 검증 뒤 review worktree에서만 복원한다.

`PR 준비` 지시는 이 절에서 해당 변경 범위에 지정한 검증을 실제로 실행하는 승인이다. PR 본문 초안,
review 문서, 오늘할일만 작성하고 이 표의 필수 회귀 게이트를 남겨 두면 준비 완료로 보고하지 않는다.
사용자가 검증을 명시적으로 축소·생략했을 때만 실행하지 않은 명령과 사유를 PR 기록에 남긴다. 이 승인은
remote push, PR 생성, ready 전환, merge 승인과는 별개다.

| 변경 범위 | 기본 검증 |
| --- | --- |
| mydocs만 변경 | git diff --check, 문서 경로·링크·변경 범위 확인. Cargo 생략 |
| Rust parser/model/CLI | 모든 Rust lint 묶음, focused test, release-test 전체. 단, 4.3.0의 검토 재사용 조건이면 focused test와 GitHub 전체 CI 근거 |
| renderer/layout/typeset/WASM | focused test, release-test 전체, [CI와 같은 Native Skia 사전 검사](#ci와-같은-native-skia-사전-검사), wasm-pack build, 시각 증적. 단, 4.3.0의 검토 재사용 조건이면 focused test, WASM·시각 증적과 GitHub 전체 CI 근거 |
| rhwp-studio만 변경 | TypeScript 검사, npm test, 실제 browser 동작 |
| npm/editor public API·transport·type | 아래 package 검증 |
| CI workflow | [GitHub 저장소 운영 매뉴얼](../github_operations.md)의 변경 등급에 따른 workflow 구문·정책 테스트·required check 영향·최신 GitHub Actions 결과 |
| Rust test/baseline helper | 모든 Rust lint 묶음, 관련 focused test, snapshot 결정성, 최신 PR head CI |
| 기존 golden/baseline/fixture data만 변경 | 관련 focused test, snapshot 결정성, 최신 PR head CI. Rust helper도 함께 바꾸면 바로 위 행의 lint 묶음을 추가 |

렌더링 baseline·golden·래칫 허용치 변경은 위 테스트 통과만으로 수용하지 않는다.
[조판 규칙과 기준값 변경 증거](visual_fixture_evidence.md#조판-규칙과-기준값-변경-증거)를 확인하고,
역할에 관계없이 [공통 준수 검토](intake_and_review.md#27-조판-원칙-준수-검토)에 근거와 판정을 남긴다.
정본 보호 `final.tsv`를 갱신하면 `manifest.json`의 `table_sha256`, `scripts/visual_sweep_handbook.py`의
`BASELINE_SHA`, `scripts/data/contributor_visual_gate.json`의 `baseline_sha256`를 같은 실측 SHA-256으로
함께 갱신한다. 해당 PR을 제출하기 전에 CI의 `Validate Visual Sweep PNG contracts`와 같은
`python -m unittest discover -s scripts/tests -p 'test_visual_sweep*.py'`를 CI에 고정된 Python 의존성으로 실행한다.

분할·이어받기 변경은 [공통 입증 절차](../../../AGENTS.md#분할이어받기-변경의-입증)의 작은 경계
검사와 영향 페이지 Visual Sweep을 먼저 수행해 수정 방향을 확인한다. 그 뒤 위 범위별 필수 검증을
완료한다. 이 순서는 필수 검사를 줄이거나 4.3.0의 exact head CI 재사용 조건을 바꾸지 않는다.
Native 선행 진단과 최종 fresh WASM 출력은 구분하고, 보정 코드가 바뀌면 영향 경계·시각 증적도 갱신한다.

공통 조판·paint·font/resource 또는 실제 출력 소비 경로를 바꾸면
[출력 백엔드 소비 경로 검증](../verification/renderer_backend_verification.md)에 따라 영향받는
Canvas·SVG·Native PNG 등의 실제 산출물과 정상 대조군을 추가로 확인한다. 기본 PNG 경로의
Visual Sweep은 Native Skia와 fresh WASM Canvas에서 직접 출력한다. 별도로 선택한 SVG 진단
경로의 래스터 PNG는 Canvas·Native Skia의 실제 소비 경로 검증을 대신하지 않는다.
공통 함수 이후 context·font 선택·합성 경로도 추적하며, 모든 backend 전수 검증 대신 변경한 값의
실제 소비 경로로 범위를 정한다. 기존 renderer baseline의 report-only 결과와 필수 게이트를 구분한다.

archive label 또는 trusted post-merge reuse topology를 바꾸면, 일반 workflow 계약 검사에 더해
아래 두 묶음을 PR 전에 모두 실행한다. Studio E2E나 OS resource-limit처럼 이 변경 범위와
무관한 Node 테스트까지 glob으로 섞지 않는다.

~~~bash
node --test \
  scripts/tests/ci-impact-classifier.test.cjs \
  scripts/tests/ci-impact-policy.test.cjs \
  scripts/tests/verify-trusted-postmerge-ci-reuse.test.mjs \
  scripts/tests/verify-trusted-postmerge-ci-reuse-squash.test.mjs
python3 -m unittest discover -s scripts/tests -p 'test_*workflow.py'
~~~

이 묶음은 archive consumer, CI impact, CodeQL, adapter, proptest, reusable workflow의
상호 계약을 함께 검사한다. 따라서 새 archive label이나 reusable input을 추가한 PR은
GitHub CI에서가 아니라 PR을 열기 전에 누락된 consumer를 발견해야 한다.

### 편집·저장·열기 기능의 실제 경로와 반복 저장 검증

이 절은 **일반 기여자·메인터너·콜라보레이터 모두에게, 리베이스 여부와 관계없이 적용한다.**
새 기능과 기존 기능 보정 모두 변경한 제품 진입점에서 실제 동작을 검증한다. 내부 helper나 모델 값,
컴파일·전체 CI 통과만으로 편집·저장·열기 경로의 검증을 대신하지 않는다.

- 저장 결과에 영향을 주는 API·파서·직렬화·편집 변경은 대표 입력에서
  **편집 → 저장 → 다시 열기 → 재저장 → 다시 열기**를 실행한다. 최초 저장의 재로드뿐 아니라
  재로드한 모델을 다시 저장한 뒤에도 변경한 속성·내용과 기존 개체·목록·참조 관계가 보존되어야 한다.
- 지원하는 HWP/HWPX 저장 형식을 각각 확인한다. 형식 간 저장 경로를 변경했다면 해당 교차 저장도
  포함한다. 같은 저장 영역이나 자원을 공유하는 기능은 함께 사용한 입력과 정상 대조군을 확인한다.
- 파서·직렬화기의 저장 필드나 레코드 배치를 바꾸면, 새 코드 생성본과 이전 rhwp 릴리스 저장본을
  각각 검증한다. 영향을 받는 기존 배치별 대표 입력을 새 코드로 열어 값을 확인하고, 편집·재저장·재열기
  뒤에도 보존되는지 검사한다. 이전 저장본의 저장 버전 또는 커밋과 확인한 필드를 PR 본문에 적는다.
- 중요한 경계는 실제 공개 API·저장기·파서를 호출하는 자동 회귀 검사로 남긴다. 기대값은 독립 형식
  계약이나 유효한 저장본에서 정하며, 구현의 현재 출력을 그대로 기대값으로 복사하지 않는다.
- PR 본문 또는 기존 검증 기록에 입력·실행 경로·source SHA·명령·결과와 내용 보존 판정을 적는다.
  일반 기여자에게 별도 내부 review 문서 작성을 요구하지 않는다. 저장에 영향이 없는 변경은 실제
  소비 경로를 근거로 비해당 사유를 기록한다. 조판 영향이 있으면 기존 시각 검증도 함께 완료한다.

[리베이스로 반영한 PR의 기능 보존 검증](#리베이스로-반영한-pr의-기능-보존-검증)은 여기에 더해
새 devel에서 들어온 기능과 현재 변경의 공존을 확인하는 추가 절차다.

### 4.3.0.0 상수·정책·호출 경로 변경의 동작 기반 회귀 검증

상수의 출처, 예산·축출 정책, fallback 또는 bridge·setter 같은 실제 호출 경로를 변경할 때는
소스 문자열·정규식 검사만으로 기능 검증을 대체하지 않는다. 소스 가드는 선언·배선의 보조 계약이며,
핵심 동작은 변경된 제품 진입점을 직접 호출해 확인한다. 테스트 안에 제품 구현을 복사한 대역만
실행하거나 입력 상수 자체의 순서를 검사한 결과를 제품 경로 검증으로 기록하지 않는다.

- 입력값이 바뀌면 결과가 계약대로 달라지는지 검사한다. 예산은 서로 다른 정상 상한에서
  실제 execute/undo/redo와 축출·최근 참조 보존·복원 결과를 확인한다.
- 조회 불가·구형 API fallback, 경계값, 실패 뒤 상태와 기존 정상 동작 보존을 함께 확인한다.
  대역을 사용한 범위와 실제 WASM·브라우저를 실행한 범위를 구분한다.
- 기존 결함 또는 최소 잘못된 구현으로 되돌리면 해당 검사가 실패하는 음성 대조를 남긴다.
  격리된 임시 사본이나 메모리 내 변이를 사용하고 사용자의 작업 트리를 되돌리지 않는다.
- 기존 source guard를 삭제·대체할 때는 새 동작 검사가 같은 실패 계급을 실제로 검출함을 확인한다.
  CI가 녹색이라는 이유만으로 삭제 전 보호 범위가 유지됐다고 추정하지 않는다.
- 예: 스냅샷 상한 100·50·조회 불가 fallback에서 제품 history 경로를 실행해 축출과 복원을 검사한다.
  폰트 체인 수정은 파서만이 아니라 실제 치환 함수 또는 설치된 canvas font setter의 출력 순서를 검사한다.
- 명령, 정상/음성 대조 결과, 미실행 범위는 테스트가 완료된 뒤 개별 PR review에 기록한다.
  실행 전 문서는 계획 또는 잠정 검토로만 취급하며 완료·승인 결과를 미리 작성하지 않는다.

### 4.3.0 PR 검토의 GitHub Full CI 재사용

이 표의 기본 검증은 새 code head를 만들거나 아직 GitHub 전체 검증이 없는 PR에 적용한다. 이미
GitHub Full CI가 완료된 code head를 maintainer가 재검토할 때는
[통합 워크플로우의 3.2.2절](../pr_review_workflow.md#322-녹색-github-code-head의-중복-로컬-전체-회귀-생략)의
네 조건을 모두 만족하면, 해당 code head에서 이미 성공한 `release-test` 전체와 Native Skia 광범위
회귀를 로컬에서 반복하지 않는다.

- 이 예외는 source·test·fixture·workflow·baseline·asset 보정이 전혀 없고, current-base merge가
  clean 또는 `mydocs/` 한정 bridge인 경우에만 사용한다.
- maintainer가 Rust source·test·baseline helper 보정을 새 code head에 추가한 경우에는 이전 녹색 CI를
  lint 생략 근거로 재사용하지 않는다. 위 Rust lint 묶음과 변경 범위 검증을 새 head에서 먼저
  끝내고 PR을 만든다.
- focused test, `git diff --check`, 변경 문서 링크 검사, renderer의 실제 WASM/브라우저 시각 검증은
  생략하지 않는다.
- Docker 사용 여부는 필수 검증의 생략 조건이 아니다. 아래 [환경별 WASM 검증](#환경에-따른-fresh-wasm-검증)에서
  실제 사용 가능한 경로를 선택하고 명령·환경·산출물과 결과를 기록한다.
- candidate SHA와 녹색 run, 생략한 명령과 사유를 PR review 문서에 적고, 최신 trailing 문서 head의
  aggregate 상태는 merge 직전에 다시 확인한다.

### 4.3.0.1 컨트리뷰터 PR의 성능 검증 책임

공개 제출 계약은 [CONTRIBUTING의 성능 검증 책임](../../../CONTRIBUTING.md#성능-검증-책임)을 따른다.
컨트리뷰터에게 특정 로컬 장비의 절대 시간, 비공개 코퍼스 또는 메인테이너 전용 브라우저 계측의 통과를
PR 제출 조건으로 요구하지 않는다. 성능 영향 PR에는 가능한 범위의 재현 절차와 동일 환경 전후 관측값을
요청할 수 있지만, 측정 환경이 없다는 이유만으로 접수 자체를 막지 않는다.

merge 판단에서는 다음 경계를 적용한다.

- 공개된 결정적 성능 회귀 테스트와 GitHub required checks는 일반 정확성 gate와 같이 유지한다.
- CI job timeout은 runner hang을 실패로 드러내는 상한이며, 별도 계약이 없는 한 제품 성능 목표나
  컨트리뷰터의 로컬 통과 수치로 해석하지 않는다.
- 환경 의존 성능은 메인테이너가 통제된 환경에서 재검증한다. 절대 시간보다 같은 환경·같은 입력의
  변경 전후 비교와 호출 횟수·repaint·long task 같은 결정적 관측을 우선한다.
- 성능 회귀로 merge를 보류하려면 공개 가능한 sample·명령·환경·관측 결과를 review에 남긴다. 가능하면
  최소 공개 fixture와 자동 래칫을 마련한다. 비공개 자료에서만 발견한 경우 자료 자체나 식별 파일 목록을
  공개하지 않고, 재현 가능한 최소 사례 또는 비식별 집계 근거로 전환한다.
- 심각한 회귀가 확인되더라도 특정 메인테이너 장비나 비공개 자료의 수치 재현을 컨트리뷰터의 단독 수정
  의무로 돌리지 않는다. 메인테이너 보정, 공개 재현 제공 또는 후속 issue 분리 중 처리 경로를 명시한다.

### CLI를 사용하는 통합 검사

자동 배정된 검사는 `test_cli!("rhwp")`, `test_cli!("rhwp-q")` 또는 `test_cli!("rhwp-agent")`로
경로를 읽는다. 독립 검사는 [예시](../../../tests/cli_exit_codes.rs)처럼 공통 모듈을 연결한다.
[실행기](../../../scripts/with-test-cli.mjs)는 Cargo가 보고한 패키지·bin·소스·빌드 프로필과 실제 경로를
대조하고 `RHWP_TEST_CLI`로 전달한다. 직접 환경 변수를 지정하거나 `PATH`에서 실행 파일을 찾지 않는다.

- 집중 검사는 `node scripts/run-rust-test.mjs <case> -- --cargo-profile release-test`로 실행한다.
- 전체 회귀는 위의 `node scripts/with-test-cli.mjs cargo nextest run` 명령을 사용한다.
  `--lib`만 실행하는 경우에는 실행 파일이 필요하지 않다.
- 아카이브를 만들 때와 옮긴 뒤 실행할 때 모두 같은 실행기를 사용한다. 저장소 루트에서
  `node scripts/with-test-cli.mjs cargo nextest archive --locked --cargo-profile release-test --tests --archive-file output/check.tar.zst`로
  생성하고 `check.tar.zst`와 `check.tar.zst.cli/`를 함께 옮긴다. 같은 소스의 루트에서
  `node scripts/with-test-cli.mjs cargo nextest run --archive-file <옮긴 파일> --workspace-remap .`로 검사한다.
  같은 이름의 기존 묶음이 있으면 새 이름을 사용한다. 실행 전 아카이브와 세 실행 파일의 SHA-256을 대조한다.

### 회귀 테스트의 최소 글꼴 환경

전체 회귀와 변경 범위의 집중 회귀는 별도로 설치한 상용 글꼴이나 개인 글꼴을 볼 수 없는
**최소 글꼴 환경**에서 실행한다. 운영체제 동작에 필요한 기본 글꼴, 저장소의 라이선스 확인된
기본 fallback과 검사가 명시적으로 공급하는 라이선스 확인 fixture만 허용한다. OS 기본 글꼴은
그 종류를 기록하며 특정 시스템 글꼴이 있어야 테스트가 통과하도록 기대값을 만들지 않는다.
글꼴 프로그램 자체를 검사할 때도 필요한 fixture를
명시하며 시스템 설치 여부로 건너뛰지 않는다. 같은 조건에서 CI도 재현할 수 있어야 한다.
실제 노출된 글꼴 파일 목록, 격리 방법, 실행 명령과 결과를 기록한다. 이 환경의 회귀 결과와
독립 한컴 Print PDF에 맞는 글꼴을 공급한 Visual Sweep 결과는 별도로 보고한다.

`FONTCONFIG_FILE`만 설정해 `fc-list`를 줄이는 것으로 격리를 판정하지 않는다. Native 코드는
시스템 글꼴 디렉터리를 직접 탐색할 수 있고, `RHWP_FONT_PATH`, 명시적 경로 또는 브라우저의
로컬 글꼴 접근도 별도 공급 경로다. 격리된 컨테이너나 OS의 파일 시스템 격리에서 이 경로들을
함께 제한하고, 환경별 실제 탐색 경로와 목록을 확인한다. Docker는 필수가 아니다. Windows·macOS도
같은 조건의 격리 환경을 사용한다. 격리할 수 없으면 회귀 검증을 완료한 것으로 기록하지 않는다.

Ubuntu에서 `bwrap`을 사용할 수 있고 사용자 글꼴 경로가 아래와 같은 경우의 예시는 다음과 같다.
실제 경로가 다르거나 추가 글꼴 디렉터리가 있으면 해당 경로도 숨긴다. 이 예시는 공용
`target/pr-review`를 그대로 사용한다. Fontconfig 목록뿐 아니라 명시 경로와 fixture도 확인한다.

~~~bash
rhwp_minfont_dir="$PWD/output/pr-review/minimal-font"
mkdir -p "$rhwp_minfont_dir/cache"
cat > "$rhwp_minfont_dir/fonts.conf" <<EOF
<?xml version="1.0"?>
<!DOCTYPE fontconfig SYSTEM "urn:fontconfig:fonts.dtd">
<fontconfig><dir>$PWD/ttfs/opensource</dir><cachedir>$rhwp_minfont_dir/cache</cachedir></fontconfig>
EOF
bwrap --ro-bind /usr /usr --symlink usr/bin /bin --symlink usr/lib /lib --symlink usr/lib64 /lib64 \
  --ro-bind /etc /etc --proc /proc --dev /dev --ro-bind /sys /sys --bind /tmp /tmp \
  --dir "$HOME" --bind "$PWD" "$PWD" --bind "$HOME/.cargo" "$HOME/.cargo" \
  --ro-bind "$HOME/.rustup" "$HOME/.rustup" \
  --tmpfs /usr/share/fonts --tmpfs /usr/local/share/fonts --setenv HOME "$HOME" \
  --setenv FONTCONFIG_FILE "$rhwp_minfont_dir/fonts.conf" --unsetenv RHWP_FONT_PATH \
  --chdir "$PWD" sh -c 'fc-list -f "%{file}\n"; exec "$@"' sh \
  node scripts/with-test-cli.mjs cargo nextest run --locked --cargo-profile release-test \
  --target-dir "${rhwp_review_target_dir:?공용 target 경로를 먼저 고정하세요}" \
  --tests --test-threads <현재_환경에_맞는_값> --no-fail-fast
~~~

위 예시는 Ubuntu의 `/usr`·Rust 설치 위치를 전제로 하며 홈의 사용자 글꼴과 `/opt`를 노출하지
않는다. 다른 도구 설치 위치나 OS 구조가 다르면 필요한 경로만 추가하고 글꼴이 함께 노출되지
않는지 확인한다. 집중 검사와 Native Skia 검사에도 같은 격리를 적용하고, 실제 글꼴 프로그램을
시험하는 fixture는 별도 명시한다.
스크립트나 테스트가 시스템 디렉터리의 파일을 직접 공급한다면 목록 확인만으로 통과시키지 않고
해당 공급 경로를 수정하거나 격리한다.

#### macOS

개인 Mac의 글꼴을 비활성화하거나 삭제하지 않는다. 현재 Mac에서 검증 프로세스에 한정해
추가 설치 글꼴과 로컬 글꼴 접근을 차단하는 격리 환경을 사용할 수 있다. 가상 머신이나 검증 전용
계정은 선택 사항이다. 계정만 분리하면 `/Library/Fonts`의 공유 글꼴은 그대로 보이므로 실제
접근 범위를 확인한다. `/System/Library/Fonts` 등 OS 기본 글꼴은 보존하고 목록에 기록한다.
`system_profiler`의 결과를 기준 목록과 대조해 한컴·개인 글꼴이 없음을 확인한다. Fontconfig
목록만으로 CoreText가 볼 수 있는 글꼴이 격리됐다고 판단하지 않는다.

~~~bash
mkdir -p output/pr-review/minimal-font
system_profiler SPFontsDataType -json > output/pr-review/minimal-font/macos-fonts.json
env -u RHWP_FONT_PATH python3 scripts/review_guard.py "${rhwp_guard_args[@]}" -- \
  node scripts/with-test-cli.mjs cargo nextest run --locked --cargo-profile release-test \
  --target-dir "${rhwp_review_target_dir:?공용 target 경로}" --tests --test-threads <현재_환경에_맞는_값> --no-fail-fast \
  > output/pr-review/minimal-font/macos-nextest.log 2>&1
~~~

Native Skia와 집중 검사도 이 격리 환경에서 같은 target을 순차 재사용한다. 최소 글꼴
브라우저 검사는 로컬 글꼴 접근을 거부한 상태에서 기본 동작과 대체 경로를 확인한다.
CanvasKit의 로컬 글꼴 소비가 검토 범위에 들면 준비·선택과 실제 화면은
[CanvasKit 글꼴 준비와 실제 화면 확인](../verification/renderer_backend_verification.md#canvaskit-글꼴-준비와-실제-화면-확인)을
따라 별도로 검증한다.

현재 계정의 프로세스 파일 sandbox를 격리 환경으로 사용할 때도 같은 검증이 필요하다.
`~/Library/Fonts`·`/Library/Fonts`와 추가 탐색 경로, 허용 fixture 이외의 `ttfs` 및 이전 글꼴
캐시를 차단하고 새 캐시를 사용한다. **파일 접근 차단만으로는 충분하지 않다.** CoreText가
개인 글꼴 별칭을 계속 열거하면서 실제 프로그램은 LastResort로 바꾸면, Chrome이 해당 글꼴을
존재하는 것으로 오인해 한글과 UI 문자를 대체 기호로 출력할 수 있다.

따라서 해당 macOS에서 검증한 `sandbox-exec` 프로필을 사용할 경우 개인 Font Registry의
`com.apple.fonts`·`com.apple.fonts.atsbridge` 조회도 프로세스에 한정해 차단하고, CoreText와
`system_profiler`에서 개인 글꼴이 실제로 제외되는지 확인한다. OS 글꼴의 목록 순서는 달라질
수 있으므로 이름 순서만 비교하지 않고 파일 해시·실제 프로그램과 기본 한글 표시를 대조한다.
일반 사용자 프로세스의 등록·표시가 바뀌지 않았다는 대조 결과도 남긴다. 개인 글꼴을 삭제하거나
비활성화하는 방식으로 대체하지 않는다. 격리 프로필·허용 파일·실제 목록·환경별 결과를 기록한다.
OS 버전이나 프로필 차이로 격리를 확인하지 못한 범위는 검증 결과에 명시하며, 확인한 범위만
최소 글꼴 환경의 검증 결과로 보고한다. 이를 이유로 VM 생성이나 계정 분리를 필수로 요구하지 않는다.

**격리 프로필 사전 검증과 테스트 fixture 허용.** 전체 Cargo/nextest 컴파일 전에 소스의
`include_bytes!` 및 명시적인 파일 로드가 사용하는 저장소 내 라이선스 확인 글꼴 fixture를
대조한다. 예를 들어 `tests/cases/issue_4969_shaping_glyph_lowering.rs`는 컴파일 중
`ttfs/redistributable/happiness-sans/HappinessSansVF.ttf`를 읽는다. 이 파일은 테스트 목적으로
읽을 수 있어야 하며 자동 시스템 글꼴 공급 목록에는 추가하지 않는다. `ttfs/redistributable`
전체를 차단하여 `Operation not permitted`로 컴파일이 실패하는 일을 반복하지 않는다.
동일한 격리 프로필에서 실제 fixture 읽기와 개인 글꼴 읽기 차단을 함께 확인하고,
CoreText/Fontconfig 노출 목록과 `review_font_preflight.py isolated`의 실제 테스트 성공을 기록한다.
격리 설정 오류로 실패하면 허용 fixture 경계를 수정한 후 해당 사전 검사와 실패한 Cargo 검증을
재실행한다. 성공한 동일 head의 검증 결과와 빌드 산출물은 재사용한다.

#### Windows

개인 PC의 글꼴을 삭제하지 않는다. 한컴·사용자 글꼴을 추가하지 않은 깨끗한 Windows 가상
머신이나 Windows Sandbox를 사용한다. Windows 기본 글꼴은 보존하고 목록·해시를 기록하며,
사용자별 글꼴 등록과 명시적 글꼴 경로도 확인한다. DirectWrite가 보는 글꼴을 Fontconfig
목록으로 대신하지 않는다. Windows 작업공간에 checkout과 공용 `target/pr-review`를 둔다.

~~~powershell
New-Item -ItemType Directory -Force output/pr-review/minimal-font | Out-Null
Get-ChildItem "$env:WINDIR\Fonts" -File | Get-FileHash -Algorithm SHA256 |
  Export-Csv output/pr-review/minimal-font/windows-fonts.csv -NoTypeInformation -Encoding UTF8
Get-ItemProperty 'HKCU:\Software\Microsoft\Windows NT\CurrentVersion\Fonts' -ErrorAction SilentlyContinue |
  ConvertTo-Json | Set-Content output/pr-review/minimal-font/windows-user-fonts.json -Encoding UTF8
Remove-Item Env:RHWP_FONT_PATH -ErrorAction SilentlyContinue
node scripts/with-test-cli.mjs cargo nextest run --locked --cargo-profile release-test --target-dir target/pr-review `
  --tests --test-threads <현재_환경에_맞는_값> --no-fail-fast *> output/pr-review/minimal-font/windows-nextest.log
if ($LASTEXITCODE -ne 0) { throw '최소 글꼴 전체 회귀 실패' }
~~~

운영체제 기본 목록과 별도 설치 글꼴을 구분하고, 사용자 글꼴 등록이 없다는 결과도 확인한다.
Native Skia와 집중 검사는 같은 Windows 격리 환경에서 순차 실행한다. 각 OS의 결과는 서로
대체하지 않으며, 실제로 실행한 OS와 환경을 명시한다.

글꼴 파일을 저장소·배포 패키지·테스트 fixture에 넣기 전에 출처, 해당 파일과
파생물의 라이선스 및 재배포 권한을 확인하고 라이선스가 요구하는 전문·저작권 고지를 함께
제공한다. 해당되는 서드파티 리소스는 `THIRD_PARTY_LICENSES.md`에도 기록한다. 절차가 끝나지
않은 글꼴은 배포하지 않는다. 로컬 설치·시각 검증에서 사용했다는 사실은 배포 권한이 아니다.

일반 Rust 검증 명령은 위 최소 글꼴 격리 안에서 실행한다. 명령은 같은 checkout에서 동시에 실행하지 않는다.

~~~bash
node scripts/with-test-cli.mjs cargo nextest run --locked \
  --cargo-profile release-test \
  --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" \
  --tests --test-threads <현재_환경에_맞는_값> --no-fail-fast
cargo fmt --all -- --check
cargo clippy --locked --all-targets -- -D warnings
~~~

### CI와 같은 Native Skia 사전 검사

렌더러·조판·글꼴 공급·Native 출력 경로 또는 해당 Skia 회귀를 바꾼 제출 후보는 같은 head의
[CI 정의](../../../.github/workflows/ci.yml)에서 `Native Skia tests` 단계의 `release-test` 명령을 확인한다.
최소 글꼴 환경에서 `native-skia` 라이브러리와 그 단계가 호출하는 통합 모듈을 모두 순차 실행한다.
일반 nextest와 누락 그림·직접 PDF 집중 검사만 실행하면 `native-skia` 기능 전용 모듈이 빠질 수 있다.
예를 들어 쪽별 인쇄 글꼴 준비를 바꾸면 `skia_native_glyph_replay`의 실제 PNG 연속 그림자 검사도 실행한다.

검증 기록에 head·OS·글꼴 격리 조건과 각 모듈의 실행 건수·결과를 남긴다. 모듈이 0건을 실행했다면
성공으로 집계하기 전에 `--prepare`로 현행 suite를 생성했는지, 모듈명 필터가 실제 suite를
선택했는지 확인한다. 각 OS의 결과는 그 OS에서 수집한 항목에 적용한다. 변경이 여러 OS 전용 경로에
걸치면 그 경로를 각 대상 OS에서 실행하거나 같은 head의 해당 OS CI 근거를 확인한다.
4.3.0의 같은 head CI 재사용 조건은 그대로 적용한다.

#### macOS의 Native Skia 실행

위 macOS 절에 따라 CoreText에서 추가 설치 글꼴을 차단한 검증 프로세스 안에서 아래
POSIX 명령을 실행한다. `sandbox-exec`를 사용한다면 `--prepare`와 Cargo를 모두 확인한
프로필 안에서 실행한다. macOS 전용 `cfg`의 실제 수집 건수도 확인한다.

#### Linux의 Native Skia 실행

위 Ubuntu 예시처럼 `bwrap` 또는 검증한 격리 환경에서 글꼴 직접 탐색 경로와 Fontconfig 공급을
제한한 뒤 아래 POSIX 명령을 실행한다. 배포판에 맞는 Fontconfig·FreeType 개발용 링크 파일도
확인한다. Debian·Ubuntu는 `libfontconfig-dev`와 `libfreetype-dev`를 사용하며, 릴리스에 따라
`libfontconfig1-dev`와 `libfreetype6-dev` 패키지명으로 제공될 수 있다. Linux 전용 검사가
실제로 수집되는지 확인한다.

#### macOS·Linux 공통 실행 명령

격리 환경의 저장소 루트에서 실행한다. 이 명령과 아래 Windows 명령은 현재 CI 정의에서 동일한
통합 모듈 목록을 읽는다. CI의 실행 형식이 바뀌면 실제 명령을 확인해서 전체 목록을 실행한다.
정식 검토에서는 [검토 SHA 배열](#공용-빌드-대기와-검토-sha-재확인)을 먼저 설정한다. 아래 Bash와
PowerShell의 `--review-batch`는 같은 후보·옵션에서 suite 목록과 CLI만 한 번 준비한다.
각 모듈은 종전과 같은 필터로 개별 실행하며 알 수 없는 이름, 중복 지정, 0건, 실패, 검토용 CLI 변조를 거절한다.
라이브러리와 통합 검사의 로그를 실행 순서대로 함께 보존하고 모듈별 건수를 확인한다. 묶음에 전달하지 않은
모듈의 누락은 `node scripts/native-skia-ci.mjs verify <합친-로그>`로 [CI 검사 목록](../../../scripts/native-skia-ci.mjs)과 대조할 수 있다.

~~~bash
(
  set -e
  export CARGO_TARGET_DIR="${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}"
  rhwp_skia_cases="$(awk '
    /^      - name: Native Skia tests$/ { step = 1 }
    step && /^[[:space:]]+release-test\)$/ { profile = 1; next }
    profile && /^[[:space:]]+;;$/ { exit }
    profile && $1 == "node" && $2 == "scripts/run-rust-test.mjs" && $3 == "--cargo-test" { print $4 }
  ' .github/workflows/ci.yml)"
  test -n "$rhwp_skia_cases"
  node scripts/rust-test-suite-manifest.mjs --prepare
  python3 scripts/review_guard.py "${rhwp_guard_args[@]}" -- \
    cargo test --locked --profile release-test --features native-skia --lib
  modules=()
  while IFS= read -r module; do modules+=("$module"); done <<< "$rhwp_skia_cases"
  python3 scripts/review_guard.py "${rhwp_guard_args[@]}" -- \
    node scripts/run-rust-test.mjs --cargo-test --review-batch "${modules[@]}" -- \
    --profile release-test --features native-skia
)
~~~

#### Windows의 Native Skia 실행

위 Windows 절에 따라 시스템 및 사용자 글꼴을 확인한 최소 글꼴 환경에서 PowerShell을 연다.
아래 명령은 같은 검증용 target을 재사용한다. Windows 전용 DirectWrite 검사도 실제 수집되는지 확인한다.

~~~powershell
if (-not $rhwpReviewTargetDir) { throw '공용 target 경로를 먼저 고정하세요' }
$env:CARGO_TARGET_DIR = $rhwpReviewTargetDir
Remove-Item Env:RHWP_FONT_PATH -ErrorAction SilentlyContinue
$workflow = Get-Content -Raw .github/workflows/ci.yml
$nativeStep = [regex]::Match($workflow, '(?m)^      - name: Native Skia tests\r?$')
if (-not $nativeStep.Success) { throw 'CI의 Native Skia 검사 단계를 찾지 못했습니다' }
$releaseBlock = [regex]::Match($workflow.Substring($nativeStep.Index), '(?ms)^\s+release-test\)\r?\n(.*?)^\s+;;\r?$')
if (-not $releaseBlock.Success) { throw 'Native Skia의 release-test 명령을 찾지 못했습니다' }
$modulePattern = '(?m)^\s+node scripts/run-rust-test\.mjs --cargo-test ([a-z0-9_]+) --'
$modules = [regex]::Matches($releaseBlock.Groups[1].Value, $modulePattern)
if ($modules.Count -eq 0) { throw 'Native Skia 통합 모듈을 찾지 못했습니다' }
node scripts/rust-test-suite-manifest.mjs --prepare
if ($LASTEXITCODE -ne 0) { throw 'Rust suite 생성 실패' }
python3 scripts/review_guard.py @rhwpGuardArgs -- cargo test --locked --profile release-test --features native-skia --lib
if ($LASTEXITCODE -ne 0) { throw 'Native Skia 라이브러리 검사 실패' }
$cases = @($modules | ForEach-Object { $_.Groups[1].Value })
python3 scripts/review_guard.py @rhwpGuardArgs -- node scripts/run-rust-test.mjs --cargo-test --review-batch @cases -- --profile release-test --features native-skia
if ($LASTEXITCODE -ne 0) { throw 'Native Skia 통합 검사 실패' }
~~~

fresh WASM은 아래 환경별 경로 중 하나를 완료한다. Docker 설치 여부와 관계없이 Native Skia와
WASM·브라우저·시각 검증의 적용 범위는 동일하다.

`native-skia`가 Cargo feature이고 `skia`는 feature가 아니다. 따라서
`cargo test --features native-skia skia --lib`의 `skia`는 test filter가 되어 전체 회귀를 실행하지 않는다.
libtest 동시성을 현재 host에 맞춰 조정해야 하면 Cargo 옵션 뒤의 test harness 인자로
`cargo test ... --features native-skia --lib -- --test-threads <현재 환경에 맞는 값>`을 쓴다.

개별 Rust 통합 fixture는 `tests/generated/regression_suite_*.rs`에 묶이므로, 이전처럼 파일명을
`cargo test --test`에 직접 넘기지 않는다. `run-rust-test.mjs`가 manifest에서 실제 suite와 테스트
필터를 해석한다.

### 환경에 따른 fresh WASM 검증

**Docker는 필수 설치 조건이 아니다.** Docker·Compose 명령과 daemon 접근이 정상인 환경에서는
컨테이너 경로를, Docker 미설치·daemon 접근 불가·컨테이너 실행 제한 환경에서는 호스트 경로를 쓴다.
Docker 설치·권한·daemon 설정 변경을 검증의 선행 의무로 만들지 않는다.

| 환경 | 수행할 빌드 | 공용 캐시 |
| --- | --- | --- |
| Docker에서 공용 target 마운트·읽기/쓰기·hard-link 가능 | Compose `wasm` 서비스에 호스트 공용 target을 연결해 최적화 포함 빌드 | 호스트의 동일한 물리적 `target/pr-review` 재사용 |
| Docker 실행 불가 | 해당 OS의 locked wrapper로 호스트에서 최적화 포함 빌드 | 기본 작업공간의 고정 `target/pr-review` 절대 경로 재사용 |
| 원인 분리를 위한 `--no-opt` 실행 | 진단 결과로만 기록; 제출 전에는 위 두 경로 중 하나의 최적화 포함 빌드를 완료 | 해당 실행 환경의 기존 캐시 재사용 |

Docker 사용 가능 여부는 `docker compose version`과 `docker info`의 성공으로 확인한다. CLI만
설치되어 있거나 daemon 권한이 없는 상태를 사용 가능한 환경으로 기록하지 않는다. 호스트 경로는
Rust의 `wasm32-unknown-unknown` target과 `wasm-pack`을 준비하며, 버전·옵션과 최적화 종료 결과를
기록한다. 도구 준비·OS별 설명은 [개발 환경 가이드](../dev_environment_guide.md#wasm-빌드)를 따른다.

**A. Docker에서 공용 캐시를 사용할 수 있는 환경 — Linux 등 POSIX 셸의 저장소 루트에서 실행:**

~~~bash
if [ ! -f .env.docker ]; then cp .env.docker.example .env.docker; fi
mkdir -p "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}"
docker compose --env-file .env.docker run --rm \
  --user "$(id -u):$(id -g)" \
  --env HOST_UID="$(id -u)" --env HOST_GID="$(id -g)" \
  --env CARGO_TARGET_DIR=/review-target \
  --volume "${rhwp_review_target_dir}:/review-target" wasm
~~~

컨테이너의 `/review-target`는 **호스트의 기존 `target/pr-review`를 가리키는 마운트 경로**이며
별도 target이나 캐시가 아니다. 호스트 UID/GID로 실행해 공용 캐시의 소유권도 유지한다.
Compose 기본 설정의 `/build-target` named volume은 별도 캐시이므로 로컬 PR 검증에서는 위
명령으로 `CARGO_TARGET_DIR`을 덮어쓴다. 옵션 없는 `docker compose ... run --rm wasm`을
공용 캐시 재사용 명령으로 기록하지 않는다.

Windows Docker Desktop 등의 bind mount에서 Cargo hard-link나 같은 공용 target 접근을
지원하지 않으면 **아래 호스트 경로를 선택한다.** 별도 named volume으로 캐시를 분리하거나
공유 target을 비우거나 옮겨 우회하지 않는다. 호스트와 컨테이너의 Cargo 작업도 동시에 실행하지 않는다.

**B. Docker 실행 불가 환경 — Linux/macOS의 저장소 루트에서 실행:**

~~~bash
CARGO_TARGET_DIR="${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" \
  scripts/wasm-pack-locked.sh --target web --out-dir pkg
~~~

**B. Docker 실행 불가 환경 — Windows PowerShell의 저장소 루트에서 실행:**

~~~powershell
if (-not $rhwpReviewTargetDir) { throw '기본 작업공간에서 공용 target 경로를 먼저 고정하세요' }
$rhwpPreviousTargetDir = $env:CARGO_TARGET_DIR
try {
    $env:CARGO_TARGET_DIR = $rhwpReviewTargetDir
    .\scripts\wasm-pack-locked.ps1 --target web --out-dir pkg
    if ($LASTEXITCODE -ne 0) { throw 'fresh WASM 빌드 실패' }
} finally {
    if ($null -eq $rhwpPreviousTargetDir) {
        Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue
    } else {
        $env:CARGO_TARGET_DIR = $rhwpPreviousTargetDir
    }
}
~~~

어느 경로든 종료 코드·source SHA와 `pkg/`의 실제 산출물을 확인한다. Studio가 실제로 받은 JS·WASM의
해시를 해당 `pkg/`와 대조하고, 같은 fresh package로 해당
브라우저 동작·Native/fresh WASM Visual Sweep을 완료한다. 컨테이너 빌드 성공만으로 이 검증을
대신하지 않는다. 호스트에서 최적화까지 성공한 빌드도 정식 로컬 검증으로 인정하며 Docker를
추가 실행할 필요는 없다. `--no-opt` 결과나 과거 package를 최종 fresh 산출물로 제출하지 않는다.
최적화 실패 시 잔재·실행 프로세스·도구 환경을 조사해 보정한 뒤 다시 실행하며 검증을 생략하지 않는다.

`public/`을 직접 제공하는 경로를 검증할 때는 빌드 성공 뒤 [명시적 동기화](../dev_environment_guide.md#wasm-빌드)로
JS·WASM·타입 선언을 복사하고 해당 경로의 실제 응답을 대조한다.

## 4.3.1 새 HWP/HWPX fixture의 baseline 등록 — 코퍼스 래칫 일곱

samples 아래 HWP 또는 HWPX fixture를 새로 추가·교체·이동하면 renderer 변경 여부와 무관하게 PR 생성 또는
draft 해제 전에 코퍼스 래칫을 확인한다. 래칫은 일곱이고, 그중 **다섯은 `samples/` 를 스스로 훑기 때문에
파일을 놓는 순간 "신규 발생(baseline 없음)" 으로 실패한다.**

| 래칫 | fixture | 대상 선정 | 새 sample 이 즉시 걸리나 |
| --- | --- | --- | --- |
| `ir_field_sweep_baseline` | `tests/fixtures/ir_field_sweep_baseline.tsv` | `samples/` 전수 | **예** |
| `overflow_cell_baseline` | `tests/fixtures/overflow_cell_baseline.tsv` | `samples/` 전수 | **예** |
| `off_canvas_baseline` | `tests/fixtures/off_canvas_baseline.tsv` | `samples/` 전수 | **예** |
| `text_overlap_baseline` | `tests/fixtures/text_overlap_baseline.tsv` | `samples/` 전수 | **예** |
| `body_overflow_baseline` | `tests/fixtures/body_overflow_baseline.tsv` | `samples/` 전수 | **예** |
| `oracle_page_count_baseline` | `tests/fixtures/oracle_page_count_baseline.tsv` | 그 TSV 의 행만 순회 | 아니오 (아래 참조) |
| `clipping_baseline` | `tests/fixtures/clipping_baseline.tsv` | `tests/fixtures/render_page_controlset.tsv` | 아니오 (아래 참조) |

다섯을 한 번에 돌리는 필터다. `oracle_page_count` 도 함께 걸어 두면 쪽수 회귀를 같이 본다.

~~~bash
node scripts/with-test-cli.mjs cargo nextest run --locked --cargo-profile release-test --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" --tests --no-fail-fast -E \
 'test(/ir_field_sweep_does_not_regress|overflow_cell_lines_do_not_grow|off_canvas_does_not_grow|text_overlaps_do_not_grow|body_overflow_does_not_grow|oracle_page_count/)'
~~~

> ⚠ **`clipping_gate.py` 는 클론만으로는 아무것도 검사하지 못한다.**
> `render_page_controlset.tsv` 의 92개 행이 모두 저장소 밖 문서를 가리키므로 실행하면
> `ERR/누락=92 baseline없음=92 회귀=0` 으로 **exit 0** 이 된다. 이 exit 0 은
> "이상 없음" 이 아니라 **"검사 대상 0"** 이다 — 게이트 통과로 적지 말고, 검사하지
> 못했다는 사실을 그대로 적는다. 그 문서들이 있는 환경에서만 의미가 있다.
>
> ~~~bash
> python tools/clipping_gate.py --check tests/fixtures/clipping_baseline.tsv \
>   --exe "${rhwp_review_target_dir:?공용 target 준비가 필요합니다}/release/rhwp"
> # 출력 마지막 줄의 `ERR/누락` 과 `baseline없음` 을 반드시 읽는다.
> ~~~

> ⚠ **IR sweep 과 overflow-cell 둘만 돌리고 "게이트 통과" 로 판단하지 않는다.**
> `off_canvas` 와 `text_overlap` 은 `samples/` 를 같은 방식으로 훑으므로 새 fixture 가
> 0 이 아닌 값을 가지면 반드시 실패한다. 로컬에서 둘만 확인하고 올렸다가 CI 에서 그 둘에
> 걸린 사례가 있다(PR #6804 · #6796).

### 신규 행은 "내 수정 탓인가" 부터 가른다

새 fixture 가 0 이 아닌 값을 갖는다고 곧바로 baseline 에 싣지 않는다. **그 수정이 없는
빌드를 대조군으로 같은 fixture 를 다시 재서**, 값이 수정 때문에 생긴 것인지 문서 고유의
것인지 먼저 가른다. 두 값이 같으면 fixture 가 코퍼스에 처음 들어와 래칫이 켜진 것이고,
수정 후가 더 크면 회귀이므로 **원인을 고친다**.

- `rhwp layout-anomaly <문서> --json` 의 `offCanvasCount` · `textOverlapCount` 가 곧
  그 두 원장의 값이다. **0 이면 행을 만들지 않는다.**
- 기존 문서의 수치 **증가**는 회귀다 — baseline 으로 숨기지 않는다.
- 감소·해소는 통과다. 다만 브랜치 base 가 `devel` 보다 뒤처져 있으면 그 수치가 devel 에서도
  같다는 보장이 없으므로, **리베이스 없이 감소분으로 래칫을 조이지 않는다.** 실측만 PR 에 적는다.
- 행을 추가·갱신하면 문서 경로·SHA-256·수치·판정 근거를 review 문서에 적는다.

### `samples/` 를 훑는 다섯의 dump 재생성

`off_canvas`·`overflow_cell`·`text_overlap`·`body_overflow` 는 16개 partition test 가 병렬로 dump 를 쓰므로,
지정한 경로가 아니라 `<경로>.part00-of16` 부터 `.part15-of16` 까지를 이어 붙여 비교한다.
파일 안의 행 순서는 판정에 영향이 없다(래칫이 경로→건수 map 으로 읽는다).

| 래칫 | dump 환경변수 |
| --- | --- |
| `ir_field_sweep_baseline` | `RHWP_IR_SWEEP_DUMP` (상세는 `RHWP_IR_SWEEP_DETAIL`) |
| `overflow_cell_baseline` | `RHWP_OVERFLOW_CELL_DUMP` |
| `off_canvas_baseline` | `RHWP_OFF_CANVAS_DUMP` |
| `text_overlap_baseline` | `RHWP_TEXT_OVERLAP_DUMP` |
| `body_overflow_baseline` | `RHWP_BODY_OVERFLOW_DUMP` |

### 정답지 PDF 를 함께 넣었다면 — `oracle_page_count_baseline`

이 래칫은 `samples/` 를 훑지 않고 **자기 TSV 에 이미 있는 행만** 순회한다. 따라서
`pdf/` 에 한/글 정답지를 새로 넣어도 그 문서는 자동으로 쪽수 축의 보호를 받지 못한다.
정답지를 추가했으면 픽스처를 재생성해 그 문서를 원장에 넣는다.

~~~bash
python tools/oracle_page_count/regenerate.py --rhwp "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}/release-test/rhwp.exe"
~~~

모아 찍기(`printMethod` 4·5) 문서는 한/글이 한 장에 여러 쪽을 실으므로 이 축의 대상이
아니다 — 재생성 단계에서 제외된다. `rhwp info --json` 의 `printMethodImpliesNup` 으로 확인한다.

### 새 sample 보안 검사 입력도 별도로 전달한다

위 여섯 layout/시각 래칫을 통과했다고 새 문서의 보안 코퍼스 검사까지 완료한 것은 아니다.
`security_corpus_regression::new_sample_documents_are_clean_across_all_three_detectors`는
`RHWP_SECURITY_SWEEP_SAMPLES_JSON`으로 전달한 문서를 검사한다. 환경변수 없이 전체 회귀를
실행한 결과만으로 새 문서의 hidden text·prompt injection·unicode deception 검사 통과를
주장하지 않는다. 입력 없이 반환된 테스트의 성공과 실제 문서 검사를 구분한다.

검토 base 대비 `samples/`의 추가·복사·수정·이동 문서를 확인하고, 해당 HWP/HWPX/HML의
현재 경로를 JSON 배열로 전달한다. 검증 중에는 아직 커밋하지 않은 이 작업 소유 fixture도 목록에 포함한다.
수용 판정 전에는 [공통 입력 커밋 확인](intake_and_review.md#28-검증-입력-커밋-확인)에 따라 해당 파일을
검토 대상 commit에 포함하고 실제 검증한 내용과 동일함을 확인한다. 검증 중 입력 허용을 미커밋 상태의 수용으로 해석하지 않는다.
아래 경로는 예시이므로 실제 검토 대상 전체로 교체한다. 공백·한글이 있는 경로도 JSON 문자열로
보존하며 셸 공백 분할로 목록을 만들지 않는다.

~~~bash
RHWP_SECURITY_SWEEP_SAMPLES_JSON='["samples/issue6697/80550-agricultural-machinery-act-amendment.hwpx"]' \
  node scripts/with-test-cli.mjs cargo nextest run --locked --cargo-profile release-test \
  --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" --tests --no-fail-fast \
  -E 'test(/security_corpus_regression/)'
~~~

- 대상이 없으면 `신규/변경 sample 없음: 해당 검사 입력 대상 없음`으로 기록한다. 빈 목록이나
  환경변수 누락을 새 문서 검사 통과 증적으로 쓰지 않는다.
- 결과에는 입력 경로·문서 수와 실제 실행한 테스트 결과를 함께 기록한다. 기존 fixture로 입력
  전달 경로만 점검했다면 신규 fixture 검사와 구분한다.
- 탐지가 발생하면 정상 자료 여부와 탐지 신호를 조사한다. 통과시키기 위해 검사 목록에서 빼거나
  탐지기를 비활성화하거나 일괄 allowlist/baseline에 넣지 않는다.
- 새 sample 보안 검사는 위 여섯 래칫과 별도 게이트다. 둘 중 하나로 다른 검사를 대체하지 않는다.

### IR field sweep

~~~bash
RHWP_IR_SWEEP_DUMP=/tmp/ir_field_sweep_current.tsv \
  node scripts/run-rust-test.mjs ir_field_sweep_baseline -- \
  --cargo-profile release-test --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}"
diff -u tests/fixtures/ir_field_sweep_baseline.tsv /tmp/ir_field_sweep_current.tsv
~~~

`ir_field_sweep_baseline.rs`는 standalone Cargo test target이 아니라 generated regression suite에
포함된다. suite 번호는 manifest 재생성마다 달라질 수 있으므로 고정 번호를 쓰지 않고
`run-rust-test.mjs`가 현재 manifest에서 module filter를 해석하게 한다. generated suite 파일 자체는
review 산출물이므로 수정하거나 stage하지 않는다.

- baseline은 fixture 목록이 아니라 관측된 비영 왕복 발산의 래칫이다. 발산이 없으면 행을 억지로 추가하지 않는다.
- 새 발산은 먼저 RHWP_IR_SWEEP_DETAIL로 원본값·재생성값을 확인한다. 의도된 정규화임을 증명한 경우에만
  lane, 상대경로, 필드경로, 실측 건수를 사전순 TSV 행으로 추가한다.
- 원인을 모르는 증가분을 baseline으로 숨기지 않는다.
- TSV 행을 추가하면 fixture 경로·SHA-256·lane·필드·건수·상세 값 변화·판정 근거를 review 문서에 적는다.
- 마지막으로 이 문서 상단의 `release-test` 전체 `node scripts/with-test-cli.mjs cargo nextest run`이 통과해야 한다.

### overflow-cell 원장 (#3668)

새 fixture 에 **쪽 밖 소실 줄**(셀 안 줄의 윗변이 쪽 하단 밖 — `LAYOUT_OVERFLOW_CELL`)이
있으면 `overflow_cell_baseline` 게이트가 "신규 발생"으로 실패한다. 절차는 IR sweep 과 같은
래칫 규약이다:

~~~bash
RHWP_OVERFLOW_CELL_DUMP=/tmp/overflow_cell_current.tsv \
  cargo test --locked --profile release-test --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" \
  --test overflow_cell_baseline -- --nocapture
LC_ALL=C cat /tmp/overflow_cell_current.tsv.part??-of16 | \
  LC_ALL=C sort > /tmp/overflow_cell_current.tsv
diff -u tests/fixtures/overflow_cell_baseline.tsv /tmp/overflow_cell_current.tsv
~~~

`overflow_cell_baseline`은 16개 partition test가 병렬로 dump를 쓰므로, 지정한 경로 자체가 아니라
`<경로>.part00-of16`부터 `.part15-of16`까지를 사전순 병합한 파일을 비교한다.

- 원장은 0 이 아닌 문서만 `상대경로\t줄수` 사전순으로 기록한다. 0 인 문서는 행을 만들지 않는다.
- **원인 정정이 원칙이다** — 소실 줄은 사용자에게 보이지 않는 콘텐츠(#3236 계열)이므로,
  fixture 가 의도적으로 그 결함을 재현하는 경우(회귀 fixture)에만 행을 추가한다.
  페이지별 발생 위치는 `rhwp export-svg <파일> -o <dir> --json` 의 `overflowCellLines` 로 좁힌다.
- 기존 문서의 수치 **증가**는 렌더 회귀다 — baseline 으로 숨기지 않는다. 감소·해소는
  diff 로 확인한 뒤 래칫을 조인다(행 갱신·삭제).
- 행을 추가·갱신하면 문서 경로·줄수·판정 근거를 review 문서에 적는다.

## 4.3.2 @rhwp/editor package 검증

npm/editor의 public API, transport, index.d.ts, README 또는 package manifest 변경은 Studio test만으로 끝내지 않는다.

~~~bash
npm --prefix npm/editor test
node --test scripts/frontend-wasm-bindings.test.mjs scripts/frontend-editor-embed.test.mjs
(cd rhwp-studio && npx tsc --ignoreConfig --noEmit --skipLibCheck ../npm/editor/index.d.ts)
(cd npm/editor && npm pack --dry-run --json)
~~~

iframe RPC 완료 시점이나 기본 옵션이 바뀌면 fresh WASM build와 실행 중인 Vite 또는 새 Vite를 사용해
embed E2E를 추가한다. 기본값 변경은 옵션을 생략한 smoke에서도 loadFile 완료와 페이지 수를 기록한다.

~~~bash
# 위 환경별 경로 중 하나로 fresh WASM 빌드를 완료한 뒤 실행한다.
VITE_URL=http://127.0.0.1:7700 npm --prefix rhwp-studio run e2e:embed
~~~

대형 복합 변경 또는 승인된 전체 검증은 build, release lib, release-test, CI와 같은 Native Skia 사전 검사, fmt,
diff check, clippy, doc test, TypeScript, npm test, 환경에 맞는 fresh WASM build를 이 순서로 실행한다.
마지막 WASM 단계는 위 Docker 또는 호스트 경로 중 하나를 완료하며, Docker 사용 불가를 생략
사유로 삼지 않는다.

~~~bash
cargo build --locked --release --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}"
cargo test --locked --release --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" --lib
node scripts/with-test-cli.mjs cargo nextest run --locked \
  --cargo-profile release-test \
  --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" \
  --tests --test-threads <현재_환경에_맞는_값> --no-fail-fast
# 위 'CI와 같은 Native Skia 사전 검사'의 라이브러리와 통합 모듈을 모두 실행한다.
cargo fmt --all -- --check
git diff --check
cargo clippy --locked --all-targets --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" -- -D warnings
cargo test --locked --doc --target-dir "${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}"
(cd rhwp-studio && npx tsc --noEmit)
npm --prefix rhwp-studio test
# 이어서 위 환경별 fresh WASM 절의 Docker 또는 호스트 빌드 중 하나를 완료한다.
~~~

각 명령은 앞 명령이 끝난 뒤 실행한다. 실패하면 뒤 명령으로 건너뛰어 전체 통과처럼 기록하지 않는다.

svg_snapshot은 release-test 전체에 포함된다. 렌더 영향 PR에서 golden 실패를 좁히거나 재생성 결정성을
확인할 때만 다음을 추가한다. golden은 원 PR merge 전에 별도 commit으로 반영하고 최신 CI를 다시 확인한다.

~~~bash
cargo test --test svg_snapshot
UPDATE_GOLDEN=1 cargo test --test svg_snapshot
cargo test --test svg_snapshot
git add tests/golden_svg/
git commit -m "test(svg_snapshot): regenerate golden after #N (...)"
# 작업지시자 push 승인 뒤
git push <PR-head-remote> HEAD:<PR-head-branch>
~~~

시각 검증 판정을 받은 PR은 Cargo 성공 뒤에도 [시각·fixture 증적](visual_fixture_evidence.md)의
대표 page·asset 기록을 완료해야 merge 판단으로 넘어갈 수 있다.

## 4.4 merge simulation 정리

~~~bash
git merge --abort
git fetch upstream devel
git switch devel
git merge --ff-only upstream/devel
git branch -D prN-merge-test
~~~

merge가 시작되지 않았거나 Already up to date면 abort는 생략한다. 이 절은 simulation branch만 정리한다.
fetch branch, review branch, docs-only branch, worktree와 `output/pr-review` 전체의 불필요한 산출물은 review 종료 뒤
[merge 후속 처리](post_merge.md)의 최종 종료 게이트에서 정리한다.

## 4.5 전체 Rust 회귀 sharding 실측

2026-08-16 macOS에서 `target/pr-review`, release-test profile, test thread 8개로 weighted
sharding 전체 회귀를 실행했다. `CARGO_INCREMENTAL=0`은 지정하지 않았다.

- integration target: 40개(32개 generated suite와 singleton exception 8개)
- 전체 Rust suite: 44개(lib/bin 4개 포함)
- 컴파일: 3분 39초
- 전체 wall time: 407.56초
- `nextest list`: 6,541개, ignored 38개, runnable 6,503개
- 전체 실행: 종료 코드 0, 실패 0건
- warm `nextest list`: 0.19초

페이지별 일치율 수집은 [TSV 전용 절차](../verification/visual_sweep_guide.md#실루엣-보조값만-빠르게-tsv-산출)를 우선 사용한다.
검증 대상 전체 페이지를 Native/fresh WASM으로 비교해 쪽수·최저값·90% 미만/누락 쪽을 기록한다.
낮은 점수·구조 차이·대표 경계는 별도 output의 일반 모드 PNG로 직접 판독한다.
TSV 측정 성공/`not_evaluated`는 PR 승인이나 fixture 적합성 통과가 아니며,
각주 수량·문단 소속·내용 누락/중복·전체 쪽수를 별도로 검증한다. 기존 PNG 재사용의 원 실행과
최신 head 재출력을 혼동하지 않는다. 상세 명령과 증적은 위 정본을 따른다.

렌더링 변경의 신규 회귀는 [시각 검증 선행 조건](visual_fixture_evidence.md#렌더링-회귀-테스트-신규-추가의-시각-검증-선행-조건)을 먼저 충족한다.
관련 모든 페이지·fixture·Native/fresh WASM 출력의 최저 일치율이 90% 미만이거나 측정 불가이면
추가하지 않는다. 쪽수 검사는 전체 페이지를 비교하며 실제 출력을 개선한 뒤 새 코드로 재검증한다.

신규 회귀 test source는 `tests/cases/`에만 추가한다. PR review는
`node scripts/rust-test-suite-manifest.mjs --prepare`로 기존 suite에 자동 배정한 뒤 검증하며,
generated 파일은 커밋하지 않는다.
