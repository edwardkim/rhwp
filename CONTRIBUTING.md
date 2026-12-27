# Contributing to rhwp

> **PR·push 전에는 [변경 범위별 체크리스트](#pr-전-체크리스트)를 확인하세요.**
> 해당하는 필수 검증이 하나라도 실패하면 수정·재검증 전에는 `git push` / `gh pr create` 하지 마세요.
> Rust source·test/baseline helper 변경에는 전체 fmt와 native·WASM32·workspace Clippy가 필요합니다.
> Studio 단독 변경은 [프런트엔드 검증](#프런트엔드-변경-검증)을 따르고, 혼합 변경은 두 범위를 모두
> 검증합니다. 파생 suite·manifest는 검증 산출물이며 PR에 포함하지 않습니다.

rhwp에 관심을 가져주셔서 감사합니다!

"모두의 한글"은 이름 그대로 모두의 참여로 완성됩니다. 코드 기여, 버그 리포트, 문서 개선, HWP 샘플 파일 제공 — 어떤 형태든 환영합니다.

기여자들과 실시간으로 질문하고 작업 내용을 나누고 싶다면 Slack에도 함께해 주세요.
[Discussion #858의 Slack 가입 안내](https://github.com/edwardkim/rhwp/discussions/858)를 참고해 가입할 수 있습니다.

## 조판 변경 PR의 검증 입력 첨부

**조판·렌더링·페이지 배치에 영향을 주는 PR은 실제 검증할 HWP/HWPX 파일을 반드시 첨부해야
합니다. 입력 파일이 없으면 PR 검토·승인·머지를 보류합니다.** 스크린샷, PDF, TSV, 테스트 코드나
생성 스크립트만으로 검증 입력을 대신할 수 없습니다. 코드에서 문서를 생성한 경우에도 해당 변경의
검증에 사용할 HWP/HWPX를 저장해 함께 제공하세요.

입력 파일은 PR의 검토 대상 commit에 포함하고, PR 본문에 정확한 SHA로 고정한 다운로드 링크와
재현 순서·상태·대응 페이지를 적어주세요. 같은 파일이 이미 저장소에 있으면 기존 경로를 재사용하고
해당 commit의 파일을 직접 연결하면 됩니다. 개인 경로, 파일명만 적은 설명이나 접근할 수 없는
외부 링크는 첨부를 대신하지 않습니다.

원본을 공개할 수 없다면 같은 결함을 재현하는 공개 가능한 HWP/HWPX를 준비해 그 입력으로
수정 전후와 독립 한컴 Print PDF를 검증하세요. 다른 문서로 대체했다면 대체 사실과 검증 범위를
명시하고 원 보고 문서를 직접 검증했다고 쓰지 마세요. 사유를 적거나 자료 전달을 협의하는 것만으로
첨부 의무가 면제되지는 않으며, 재검증 가능한 입력이 제공되기 전까지 보류합니다.

이 조건은 조판에 영향을 주는 PR의 제출 조건입니다. 파일 없이 가능한 버그 신고와는 구분하며,
조판 변경이 없는 순수 단위 계약 검사에 문서 첨부를 일괄 요구하지 않습니다.

## 페이지별 TSV와 PR 재검토 필수 조건

조판·렌더링에 영향을 주는 변경은 **검증 대상 각 문서의 전체 페이지 TSV를 먼저 산출**한다.
`silhouette_raw_match_percent`(색상 경계 보정 전2px 내용 실루엣 일치율)를 페이지별로 확인하며,
**한 페이지라도 90% 미만이면 PR을 재검토한다.** 평균값이나 대표 페이지의 높은 점수로
미달 쪽을 상쇄하지 않는다. 정확히 90%는 자동 검사 하한을 충족한다.

**글꼴로 설명되지 않는 차이가 있으면 Native·fresh WASM 모두 전쪽 98% 이상으로 보정한 뒤
PR을 제출하세요.** 가능한 쪽은 100%까지 개선합니다. 제출 기준은 TSV의 소수 둘째 자리
표시값으로 판정하며 `98.00`부터 충족합니다. 동일한 글꼴을 확보해 적용할 수 없어
그 차이만 남은 쪽은 예외로 검토합니다. 기준 글꼴·실제 사용 글꼴·공급 시도·영향 쪽·확대
비교를 기록하고, 줄바꿈·쪽수·내용·배치 차이가 있으면 먼저 보정합니다.
[페이지별 제출 판정](mydocs/manual/verification/visual_verification_governance.md#페이지별-tsv와-pr-재검토-필수-조건)을 따르세요.

`re_review_required` 상태에서는 새 PR 생성과 열린 PR의 승인·통합을 보류한다.
작성자는 원본·독립 한컴 Print PDF·overlay를 대조해 원인을 수정하고 새 head에서 다시 산출한다.
누락·측정 불가·전체 쪽수 불일치도 보류 조건이다. 모든 페이지가 90% 이상이어도
변경 영역의 수식·미세 간격을 확대 판독한 뒤 완료 여부를 판단한다.

명령·저장 위치는 [「실루엣 보조값만 빠르게 TSV 산출」](mydocs/manual/verification/visual_sweep_guide.md#실루엣-보조값만-빠르게-tsv-산출)을 따른다.
기여자는 전체 페이지 **Native TSV와 fresh WASM TSV 원본 모두 및 대표 PNG**를 제출한다.
검토자의 Native/fresh WASM 검증은 해당 역할의 절차를 따른다. 해결 불가능한 실제 글꼴 차이는
[정식 글꼴 예외 계약](mydocs/manual/verification/visual_sweep_guide.md#해결-불가능한-글꼴의-pr-제출-예외)의 증거와 gate 판정으로만 처리한다.

## 처음 참여하시나요?

### 1. 프로젝트 체험하기

코드를 보기 전에 먼저 사용해보세요:

- **[온라인 데모](https://edwardkim.github.io/rhwp/)** — 브라우저에서 바로 HWP 파일 열기
- **[VS Code 확장](https://marketplace.visualstudio.com/items?itemName=edwardkim.rhwp-vscode)** — VS Code에서 HWP 미리보기
- **[npm 패키지](https://www.npmjs.com/package/@rhwp/editor)** — 3줄로 HWP 에디터 임베드

### 2. 개발 환경 설정

```bash
# 클론
git clone https://github.com/edwardkim/rhwp.git
cd rhwp
cargo build --locked
```

위 빌드는 컴파일만 수행하며 파생 integration suite가 없어도 실행할 수 있습니다.
테스트·전체 포맷 검사는 [Rust 검증 worktree 준비와 실행](#rust-검증-worktree-준비와-실행)을 따라 별도
작업공간에서 시작하세요. 깨끗한 clone에는 전체 테스트·포맷 검사에 필요한 파생 integration suite가 없습니다.
Studio를 실행하려면 [프런트엔드 변경 검증](#프런트엔드-변경-검증)의 의존성·WASM 준비를 먼저 마친 뒤
그 절의 개발 서버 명령을 사용하세요. 실제 기여는 아래 Fork 흐름을 따릅니다.

### 3. 첫 기여 찾기

- [`good first issue`](https://github.com/edwardkim/rhwp/labels/good%20first%20issue) 라벨이 붙은 이슈
- 렌더링 불일치 제보 (한컴과 비교하여 스크린샷 첨부)
- 문서 오타/개선
- [Discussions](https://github.com/edwardkim/rhwp/discussions)에서 질문/아이디어 제안

### 4. 업스트림에 기여할지 먼저 판단하기

rhwp는 모든 파생 제품을 한 저장소에서 직접 만들지 않습니다. 공통 엔진, 공용 Web/WASM API,
CLI·MCP 계약과 현재 공식 배포 대상의 개선은 rhwp 업스트림에 기여합니다. 특정 운영체제의 데스크톱·
모바일 앱, 사내 뷰어, Google Docs 연계, 조직별 인증·배포·업무 화면은 별도 다운스트림 프로젝트에서
구현하는 것을 기본으로 합니다.

두 범위가 섞여 있다면 제품 구현은 다운스트림에 두고, 여러 프로젝트가 재사용할 결함 수정이나 공용
확장점만 작은 이슈와 PR로 분리해 주세요. 자세한 판단 기준과 공식 배포 범위는
[프로젝트 로드맵의 업스트림과 다운스트림 경계](ROADMAP.md#업스트림과-다운스트림의-경계)를
참고하세요.

## 기여 방법

### 버그 리포트

문서 표시 오류나 rhwp 동작 문제를 알려주세요:

1. [이슈 생성](https://github.com/edwardkim/rhwp/issues/new/choose)에서 문제에 맞는 폼 선택
2. 사용 경로·버전과 재현 순서, 기대 결과·실제 결과 입력
3. 문서 표시 문제라면 가능할 때 원본 문서와 같은 페이지의 한컴/rhwp 비교 화면 첨부

원본을 공개할 수 없으면 제공 불가 사유를 적어주세요. 한컴 PDF나 파일 첨부가 없어도
신고할 수 있습니다. 첨부 자료에서는 개인정보를 제거해주세요. 사용법 질문은
[Discussions](https://github.com/edwardkim/rhwp/discussions)를 이용해주세요.

디버깅 정보를 함께 제공하면 수정이 빨라집니다 (아래 "디버깅 가이드" 참고).

### 코드 기여 — Fork & PR 워크플로우

조판 코드를 추가·수정·삭제할 때는 [조판 책임 경계와 변경 지도](mydocs/tech/typesetting_architecture.md)에서
담당 모듈·상태 소유자·결과 소비자와 기존 계약을 먼저 찾습니다. 검증 게이트는 아래 체크리스트를 따릅니다.

컨트리뷰터는 **Fork 기반**으로 작업합니다. 저장소에 직접 push할 수 없으며, PR을 통해 코드를 제출합니다.

```
[본인 Fork]                              [edwardkim/rhwp]

1. Fork (GitHub UI)
   edwardkim/rhwp → myid/rhwp

2. Clone + upstream 등록 (최초 1회)
   git clone https://github.com/myid/rhwp.git
   cd rhwp
   git remote add upstream https://github.com/edwardkim/rhwp.git

3. 브랜치 생성 + 작업 — 반드시 최신 upstream/devel 기준
   git fetch upstream
   git switch -c task/123-short-description upstream/devel
   (코드 수정 + 관련 focused 테스트)

4. 제출할 원본 파일만 stage + commit
   git add <수정한 원본 파일들>
   git commit -m "fix: 변경 설명"
   (생성 harness·manifest·빌드 산출물은 포함하지 않음)

5. 해당 commit 검증
   (PR 전 체크리스트의 변경 범위 적용)
   (Rust 검증은 별도 review worktree에서 suite 준비 후 실행)

6. 검증 SHA와 source branch HEAD가 같은지 확인한 뒤 Push (본인 Fork에)
   git push origin fix/issue-123

7. PR 생성 (GitHub UI)                   ──→ devel 브랜치로 PR
                                              CI 자동 실행 (빌드+테스트+Clippy)
                                              메인테이너 코드 리뷰
                                              승인 후 merge
```

**중요:**
- PR 대상 브랜치는 **`devel`** 입니다 (`main` 아님)
- PR을 생성하면 CI가 자동으로 빌드 + 테스트 + Clippy를 실행합니다
- CI가 통과하지 않으면 merge할 수 없습니다
- 메인테이너의 코드 리뷰 승인 후 merge됩니다
- Issue와 PR은 같은 번호 공간을 쓰며, PR 번호는 **PR 생성이 성공한 시점**에 채번됩니다.
  생성 전에 다음 번호를 예측하거나, 번호만 확보하기 위해 Draft PR을 만들지 마세요.
- **PR 제출 전에 [로컬 사전 검증](mydocs/manual/pr_review/local_validation.md) 4.3과 해당 보조
  절차의 변경 범위별 필수 검증을 빠짐없이 완료하세요.** 아래 공개 체크리스트와 함께 적용하며,
  실행 SHA·명령·환경·결과를 PR 본문에 기록하세요. 실패·미실행을 PR CI에 넘겨 대신하지 마세요.
- 일반 제출은 검증을 완료한 **Open PR**입니다. 특별한 사유 없는 Draft 제출은 금지합니다.
  미완성 설계 논의·WIP의 조기 피드백이 필요한 예외에만 목적·미완료 항목·완료 계획을 본문에
  명시하세요. 번호 확보·CI 시작·대기나 필수 검증 실패·미완료 자체는 예외 사유가 아닙니다.
  에이전트는 작업지시자의 명시적 Draft 지시가 있을 때만 생성하며, Ready 전환 전에는 필수 검증을
  모두 완료해야 합니다.
- **하나의 PR에 여러 fix를 담을 때는 이슈별로 커밋을 분리**해주세요. 여러 수정이 한 커밋에
  섞이면 회귀 추적·선별 반영·리뷰가 어려워져 머지가 지연됩니다.
- **외부 기여자는 `mydocs/orders/YYYYMMDD.md`를 PR에 포함하지 마세요.** 이 파일은 저장소 운영 기록입니다.
  승인된 collaborator self PR의 번호 기반 기록은 아래 역할별 예외를 따릅니다.

### 새 PR 생성 전에 확인할 항목

본인 계정의 열린 PR을 먼저 확인하세요. **이미 리뷰어가 지정된 PR은 우선 처리 대상에서
제외**하며 임의로 rebase·커밋·push하지 마세요. 메인터너의 보정 요청이 있으면 해당 요청
범위의 추가 커밋 규칙을 따르세요.

나머지 기존 PR의 **lint를 포함한 모든 CI 실패·오류를 신규 PR보다 먼저 해결**하세요.
빌드·테스트·WASM·시각 검증·패키징 등에서 실패한 job과 step의 로그를 확인하고,
원인 보정과 필요한 재검증 후 같은 PR의 최신 head CI가 성공했는지 확인하세요. 충돌·base 문제로
머지되지 못한 PR은 최신 `upstream/devel`로 rebase하고, 충돌 해소·필요한 보정을 커밋한 뒤
필수 lint·회귀와 최신 head CI를 확인하세요. 수정은 기존 PR의 같은 branch에 반영하고,
실패·충돌을 남긴 채 새 PR으로 우회하지 마세요. 원격 push·PR 생성·merge의 승인도 지키세요.
조회 방법·예외·재개 조건은
[문서·Git 워크플로우](mydocs/manual/codex/docs_and_git_workflow.md#새-pr-생성-전에-확인할-항목)를 따릅니다.

### 기존 이슈와 해결 PR부터 확인

기존 이슈를 수정하거나 회귀 테스트가 실패하면 코드·기대값·골든을 바꾸기 전에 그 이슈의
원 해결 PR과 통합·후속 보정 커밋을 찾아 읽어 주세요. 본문·리뷰·전체 논의·diff에서 원래 원인,
보호하려던 동작, 독립 기대값과 검증 범위를 확인한 뒤 현재 base/head의 실제 결과와 대조합니다.
여러 실패는 각각 확인하며 과거 PR의 통과나 이슈 종료만으로 현재 정상이라고 판단하지 않습니다.
[선행 분석 절차](mydocs/manual/codex/docs_and_git_workflow.md#기존-이슈와-해결-pr의-선행-분석)를 따르고,
찾은 PR·커밋과 현재 판정은 기존 PR 설명·검증 기록에 연결하세요. 메인터너 전용 문서 제출을
요구하는 절차는 아닙니다.
필수 근거를 확보하고 원인 보정·실제 재검증을 완료한 뒤 PR을 제출하세요. `미검증`이라고
기록하는 것만으로 제출할 수 없으며, 미해결 필수 항목은 제출 전에 해결해야 합니다.

### 리뷰어 지정 후 추가 커밋 제한

**리뷰어가 지정된 뒤에는 해당 PR 브랜치에 임의로 추가 커밋을 push하지 마세요.** 지정 시점의
head SHA가 검토 대상입니다. 코드·테스트뿐 아니라 문서 추가, devel 병합·리베이스,
amend·force-push도 이 제한에 포함합니다. 리뷰어 지정을 임의로 해제해 우회하지 마세요.

**메인터너가 머지를 보류하고 보정·재작업을 요청했다면, 요청 범위의 추가 커밋을 같은 PR에
push할 수 있습니다.** 기여자와 그 대행 자동화 모두 적용하며, 별도의 커밋·push 허가를
다시 받지 않아도 됩니다. 보정에 필요한 코드·테스트·문서·검증 증적, devel 동기화·충돌 해소와
필요한 rebase·amend·force-push도 포함합니다. 요청 링크, 변경 전후 SHA, 보정·충돌 해소 내용과
새 head의 검증 결과를 PR 설명이나 응답 댓글에 남겨 주세요. 새 head는 다시 검토하며,
보정 요청만으로 승인·merge된 것으로 보지 않습니다.

이 제한은 기여자와 그 대행 자동화에 적용합니다. 위 요청 범위를 벗어난 추가 수정은 검토
담당자에게 먼저 알리세요. 메인터너·콜라보레이터는 기존 권한·승인 절차에 따라 보정·검토 기록·trailing
커밋을 추가할 수 있으며, 변경 전후 SHA와 새 head의 검증 결과를 기록합니다.
리뷰어 지정 전 제출에 필요한 코드·검증·TSV·대표 이미지를 준비하세요. 세부 절차는
[reviewer 지정 후 커밋 규칙](mydocs/manual/pr_review/intake_and_review.md#211-리뷰어-지정-후-추가-커밋-제한)을 따릅니다.

### 병합 후 검토 결과 확인과 다음 PR에 반영

**본인의 PR이 병합되면 반드시 원 PR에 남겨진 리뷰와 최종 검토 결과를 확인하세요.**
체리픽으로 통합된 경우에는 원 PR의 종료 리뷰에서 통합 PR과 병합 커밋을 찾아 확인하세요.
검토 문서가 연결되어 있으면 `mydocs/pr/archives/pr_<원 PR 번호>_review.md`도 읽어 주세요.
검토 결과가 아직 게시되지 않았다면 게시된 뒤 다시 확인하세요.

메인터너가 보정한 경우에는 제출한 코드와 최종 병합 내용을 비교해 **어떤 조건에서 문제가
발생했는지, 왜 보정했는지, 어떤 검사로 해결을 확인했는지** 파악하세요. 다음 PR을 제출하기
전에 같은 실수를 반복하지 않도록 해당 조건을 사전 점검에 반영하고, 관련 회귀 검사나 재현
절차를 직접 실행하세요. 예를 들어 저장 후에만 드러난 문제라면 편집 직후와 저장·재열기 후를
모두 확인하고, 그 결과를 다음 PR의 검증 항목에 적어 주세요.

### 편집·저장·열기 기능과 반복 저장 검증

**일반 기여자를 포함한 모든 PR 작성자에게 적용합니다. 리베이스하지 않은 PR도 확인하세요.**
변경한 기능의 실제 편집 API·저장 API·파서를 호출해 결과를 확인하세요. 내부 모델 값이나
컴파일·전체 CI 통과만으로 실제 동작 검증을 대신하지 마세요.

저장 결과에 영향을 주는 변경은 대표 입력에서 **편집 → 저장 → 다시 열기 → 재저장 → 다시 열기**를
검증하세요. 변경한 속성·내용뿐 아니라 함께 있는 기존 개체·목록·참조 관계가 유지되는지도
확인하세요. 지원하는 HWP/HWPX 저장 형식을 각각 검사하고, 형식 간 저장 경로를 변경했다면
해당 교차 저장도 포함하세요. 처음 저장한 파일을 한 번 열어 보는 것만으로 완료하지 마세요.

**저장 파서·직렬화기에서 파일의 필드나 레코드 배치를 바꾸면, 이전 rhwp 릴리스가 저장한 파일과
새 코드로 저장한 파일을 각각 검증하세요.** 영향을 받는 이전 저장 배치가 여러 가지면 각 배치의
대표 입력을 사용하세요. 이전 저장본을 새 코드에서 열어 값을 확인하고, 편집·재저장·재열기 뒤에도
보존되는지 검사하세요. 원래 저장한 버전 또는 커밋과 검증한 필드를 PR 본문에 기록하세요.

중요한 경계는 실제 제품 진입점을 호출하는 회귀 테스트로 남기세요. PR 본문에 입력·호출 경로·
검증한 SHA·명령·결과를 기록하면 되며, 별도 메인터너 review 문서를 작성할 필요는 없습니다.
저장 결과에 영향이 없다면 실제 소비 경로에 근거한 비해당 사유를 적어 주세요.
상세 기준은 [일반 기능·반복 저장 검증](mydocs/manual/pr_review/local_validation.md#편집저장열기-기능의-실제-경로와-반복-저장-검증)을 따릅니다.

### 리베이스 후 기존 기능 확인

리베이스로 새 devel의 PR을 반영했다면, 작업 중인 문제의 개선과 함께 해당 PR의 기능도
유지되거나 개선되는지 확인하세요. 새 devel과 후보를 같은 입력·환경으로 실행하고, 반영 PR의
기존 재현 사례·중요한 경계·실제 사용 경로를 대조하세요. 충돌 없이 적용되거나 컴파일·CI가
통과했다는 사실만으로 기능이 유지됐다고 판단하지 마세요.

기능이나 출력이 후퇴하면 원인을 보정한 뒤 현재 작업과 반영 PR 양쪽을 다시 검증하세요.
다른 부분의 개선으로 후퇴를 상쇄하지 않으며, 후퇴·필수 증거 부족이 남아 있으면 PR 생성·갱신을
보류하세요. 유지·개선과 필수 검증을 확인하면 다음 단계로 진행하세요. PR 본문에 반영 PR,
새 base·후보 SHA, 입력·명령·결과와 보정 후 재검증을 기록하면 됩니다. 별도 내부 review 문서는
요구하지 않습니다. 렌더링에는 전쪽 Native/fresh WASM TSV와 직접 판독 기준도 함께 적용합니다.
상세 기준은 [리베이스 후 기능 보존 검증](mydocs/manual/pr_review/local_validation.md#리베이스로-반영한-pr의-기능-보존-검증)을 따릅니다.

### 메인터너 검토 기록과의 구분

외부 기여자의 제출 절차는 이 문서의 **코드 기여**, **PR 전 체크리스트**, **회귀 테스트 가이드**가
전부입니다. 저장소에 함께 있는 다음 문서는 메인터너가 접수·보정·병합 후속 처리를 할 때 쓰는 내부
운영 기록이므로 외부 기여자가 같은 기록을 새로 작성·첨부할 의무는 없습니다.
다만 이 문서가 연결하는 조판·시각 검증 규칙은 작성자와 reviewer에게 공통 적용됩니다.

- `AGENTS.md` 및 AI 도구별 부트스트랩 파일
- `mydocs/manual/pr_review_workflow.md`와 `mydocs/manual/pr_review/` 하위 문서
- `mydocs/pr/`의 review 기록, `mydocs/pr/archives/`, `mydocs/orders/` 하위 파일

`mydocs/pr/assets/`의 원 PR 시각 증적은 아래 제출 의무에 따라 기여자가 직접 포함합니다.

특히 `pr_N_review.md`, `pr_N_review_impl.md`, 오늘할일, 메인터너 검토용 비교 이미지와 병합·후속처리
기록은 **메인터너 또는 승인된 collaborator**가 역할별 절차에 따라 작성합니다. 기여자는 재현 명령, 테스트 결과, 공개 가능한 fixture와 필요한
스크린샷을 PR 본문에 적거나 첨부하면 충분합니다. **렌더링·조판·페이지 배치 변경의 원 PR을 생성하거나
code head를 갱신할 때는**, 해당 head의 영향 페이지를 한컴 기준 PDF와 Native/fresh WASM
Visual Sweep으로 비교하세요. 대표 review·overlay PNG를
`mydocs/pr/assets/issue_<N>_<topic>/` 또는 동등한 안정 경로에 커밋하고, 원 PR 본문에
head repository·정확한 SHA로 고정한 raw URL의 실제 Markdown 이미지로 표시하세요.
입력·기준 PDF·페이지·실행 명령·결과·남은 차이도 본문에 적고, 게시 후 본문과 이미지가
PR 화면에 표시되는지 확인하세요. 이미지가 빠졌으면 PR을 완료 상태로 표시하지 말고
보완하세요. 이는 메인터너 review 기록 작성 의무가 아니라 기여자의 제출 의무입니다.
메인터너가 특정 기록 파일의 추가를 명시적으로 요청한 경우에만 그 요청 범위에서 예외로 합니다.

**기여자 PR 본문의 증적 배치:** [PR #7551의 Native/fresh WASM 증적](https://github.com/edwardkim/rhwp/pull/7551)처럼
먼저 검증 환경과 입력별 Native/fresh WASM 전체 TSV 요약을 적고, 대표 쪽마다
`### 입력명 · 기준 PDF pN ↔ rhwp pN` 소제목을 만드세요. 각 소제목 아래 한 표에
Native/fresh WASM 두 행과 review/standalone overlay 두 열의 실제 Markdown 이미지를 나란히 표시하세요.
쪽별 일치율, 직접 확인한 표·문단·그림 경계와 남은 차이는 해당 표 바로 아래에 적습니다.
첨부할 대표 입력·쪽이 여러 개면 이 묶음을 반복하며, 이미지 설명에 입력명·쪽·출력 경로를 표시하세요.
**전체 페이지의 PNG 생성·커밋·본문 첨부는 필요하지 않습니다.** 변경 효과와 주요 경계를 보여주는
대표 페이지만 첨부하고, 검증 대상 전체 페이지의 **Native TSV와 fresh WASM TSV 원본을 모두** 함께 제출하세요.
같은 쪽의 두 출력 경로와 두 이미지 종류를 본문에서 바로 대조할 수 있어야 합니다.
작성 예시는 [PR 본문 직접 증적 정본](mydocs/manual/verification/visual_sweep_guide.md#pr-body-visual-evidence)과
[PR 템플릿](.github/pull_request_template.md)을 따릅니다.
기여자는 **PR 생성 전에 PR 번호를 알 필요가 없습니다.** PNG를
`mydocs/pr/assets/issue_<이슈번호>_<주제>/<입력명>-p<쪽>-<native|wasm>-<review|overlay>.png`에
커밋하세요. 연결된 이슈가 없으면 주제 이름을 안정 경로로 사용합니다. PNG를 포함한 제출 head의
SHA를 `git rev-parse HEAD`로 확인해 실제 head 저장소에 push한 뒤, 그 저장소와 SHA의 raw URL을
PR 생성 시 본문의 `![설명](URL)`에 넣습니다. PR 번호가 나온 뒤 파일명을 바꾸거나 증적 경로를
다시 만드는 단계는 필요하지 않습니다.
아래의 `OWNER/REPOSITORY/HEAD_SHA/ISSUE_OR_TOPIC/INPUT/pNNN`을 자신의 실제 값으로 치환하세요.
외부 기여자는 자신의 fork 저장소를 사용하며 `ISSUE_OR_TOPIC`에는 이슈 번호·주제 또는 주제 이름을 넣습니다.

```markdown
![문서명 pN fresh WASM review](https://raw.githubusercontent.com/OWNER/REPOSITORY/HEAD_SHA/mydocs/pr/assets/ISSUE_OR_TOPIC/INPUT-pNNN-wasm-review.png)
```

대표 이미지의 통과와 전체 검증 범위의 통과를 구분하세요. 입력별·출력 경로별 최저값과
98% 미만/누락/측정 불가 쪽을 확인합니다. **글꼴로 설명되지 않는 98% 미만 쪽, 누락·측정 불가,
필수 Native/fresh WASM 경로 미실행이 있으면 PR 생성·제출 갱신·검토 요청을 보류합니다.**
시간 제약·기존 차이·부분 개선·추후 검증 등의 사유를 적어도 제출 조건을 충족하지 못합니다.
그 사유와 실패 결과는 제출 전 로컬 작업 기록에 남기고, 자기 branch에서 수정·재실행해 통과한 뒤
본문을 완성합니다. 이미 열린 PR도 해당 상태에서는 승인·통합하지 않습니다.
해결 불가능한 실제 글꼴 문제는 아래의 정식 예외 계약으로만 판정하며 일반적인 사유 기재와 구분합니다.

공식 비교 자료는 **Windows 데스크톱 한컴 2020 또는 2024에서 `Hancom PDF` 프린터를 선택해
인쇄(Print)한 PDF만** 제출해 주세요. 제출 전 로컬에서 다음 명령을 실행해 `Creator`,
`Producer`, 페이지 수를 확인합니다.

```bash
pdfinfo "<비교 기준 PDF 경로>"
```

**`Producer`가 `cairo`이면 공식 비교 기준에서 제외합니다.** 웹한글기안기,
`Microsoft Print to PDF`, PDF 저장·내보내기, 한컴 2022 등 다른 제품 버전의 출력도
참고 자료로 표시합니다. `Creator`에 제품 연도가 표시되지 않으면 실제 인쇄 기록으로 2020 또는
2024를 확인해 주세요. PR에는 실제 출력 제품·버전, 프린터 이름, 출력 방법과 대응 원본을 적습니다.

일반 기여자는 한컴 2020 또는 2024에서 직접 인쇄한 PDF를 첨부하면 됩니다. 메인터너는 Cairo PDF를
원본 저장 제품에 맞는 MCP 엔진으로, `Creator: Hwp 2022` PDF를 MCP 2024로 재출력합니다.
[공식 기준 PDF와 기존 첨부본의 출처 확인](mydocs/manual/pr_review/visual_fixture_evidence.md#35-시각-검증-원칙)을 따르세요.

저장소에 보존된 독립 한컴 Print를 사용할 때는 [Print 영수증 색인](tools/oracle_public/print_receipt_index.json)에서
기록을 찾을 수 있습니다. 같은 Git 커밋의 영수증과 실제 원본·PDF를 대조해 두 SHA-256, 출력 빌드·인쇄 조건,
쪽 범위를 확인하세요. [색인 확인과 독립 Print 감사 명령](tools/oracle_public/README.md#보존된-print-영수증-찾기)은
기록을 등록하거나 재사용할 때 실행할 수 있습니다.

**페이지별 TSV 산출 명령과 저장 위치:** [「실루엣 보조값만 빠르게 TSV 산출」](mydocs/manual/verification/visual_sweep_guide.md#실루엣-보조값만-빠르게-tsv-산출)의 Native/fresh WASM 예제를 각각 실행하세요.
검증 대상 전체 페이지의 Native/fresh WASM `silhouette.tsv`에서 비교 쪽수·최저값과
98% 미만/누락 쪽을 확인하고, 해당 쪽과 구조 차이·대표 경계는 일반 모드의 PNG로 직접 판독합니다.
전체 페이지의 review/overlay PNG를 일률 생성하거나 첨부할 필요는 없습니다.
**PR 본문에는 대표 페이지 이미지와 전체 TSV 원문을 넣으세요. 본문 크기 제한에 걸리면 원본 다운로드 링크로 제출할 수 있습니다.**
제출용 TSV는 **Native와 fresh WASM 둘 다 필수**입니다. 파일명·출력 경로를 명시한
`tsv` 코드 블록에 header와 전체 페이지 원문을 그대로 넣을 수 있습니다. 본문 크기 제한에 걸리면
압축하지 않은 원본을 `mydocs/pr/assets/issue_<이슈번호>/<문서이름>_silhouette.tsv` 등에
바이트 그대로 복사해 커밋하고 정확한 head SHA의 raw 다운로드 링크로 제출하세요. Native/fresh WASM과
base/후보는 하위 폴더나 파일명으로 구분합니다. 요약 표·최저값·로컬 output 경로만으로 원본을 대신하지 않습니다.
입력·출력 경로·실제 검증 source 및 binary/WASM SHA·페이지·TSV SHA-256을 명시하세요.
[TSV 원본 보존·링크 예시](mydocs/manual/verification/visual_sweep_guide.md#tsv-원문-본문-삽입과-저장소-링크)를 따릅니다.
GitHub CLI의 파일 첨부 기능이나 외부 Gist 없이 저장소 asset 링크로 제출할 수 있습니다.
실루엣 계산 방법, 이진화 원값과 색상 경계 대조 픽셀 수도 함께 기록하세요.
색상 경계 대조는 실제 흰 배경의 그림 누락·위치 차이를 제외하는 근거가 아닙니다.
기존 PNG 재사용은 원 실행의 코드·빌드·글꼴 조건을 확인하며 새 head 검증으로 표시하지 않습니다.
TSV 산출 exit0 또는 `not_evaluated`는 승인 판정이 아닙니다. 90% 이상이어도 각주 수량·문단 소속,
내용 누락·중복과 전체 쪽수가 PDF와 다르면 원인을 수정하고 다시 검증합니다.

이 Visual Sweep에서 검증 대상 전체 페이지의 TSV와 대표 review PNG의 2px 이웃 관용 내용
실루엣 일치율은 모두 90% 이상이어야 합니다. `scripts/visual_sweep.py`가 `re_review_required`를 기록하거나 non-zero로 끝나면
PR을 제출하지 말고 본인 branch에서 PDF·overlay 원인을 재검토·수정한 뒤 새 head에서 gate를 통과할 때만
PR을 생성·갱신합니다. **90% 미만은 자동 검사에서 보류**됩니다. 제출 전 전쪽 TSV에서
98% 미만 쪽을 확인해 글꼴로 설명되지 않는 차이는 보정·재실행합니다.
작업 중 TSV·실행 로그·중간 JSON은 ignored `output/pr-review/<id>/`에 보존합니다.
본문에 원문을 넣거나, 크기 제한 시 최종 TSV 원본만 위 asset 경로에 커밋해 링크합니다. 실행 로그·중간 JSON은 커밋하지 않습니다.
사용자가 승인한 메인터너 보정도 같은 기준을 충족해야 합니다. 한컴 PDF와 rhwp의 실제 글꼴 차이는
양쪽 font family와 확인 방법을 적은 UTF-8 증거를 `--font-mismatch-evidence`로 기록할 수 있지만
확인한 해결 불가능한 글꼴 문제는 [PR 제출 예외 계약](mydocs/manual/verification/visual_sweep_guide.md#해결-불가능한-글꼴의-pr-제출-예외)의
UTF-8 JSON 증거로 `font_mismatch_exception`을 받아 **90% 미만이어도 제출할 수 있습니다**.
측정 불가·쪽수 불일치·배치 차이는 면제하지 않습니다. 표 괘선·문단 시작·그림 경계의 PDF 대비 좌표를 확인합니다. 위치가
다르면 글꼴 차이가 있더라도 배치를 수정해 다시 캡처합니다(#7359 p14). 기준 PDF 재산출처럼 renderer 출력을 주장하지 않는 변경은 Visual Sweep PNG 대신 fixture의
원본성·소비 경로를 검증합니다.
PDF와 비교하는 캡처에는 [인쇄 프로필](mydocs/manual/verification/visual_sweep_guide.md#pdf와-같은-인쇄-프로필)을
사용합니다. 빈 누름틀 안내문은 인쇄 PDF에 없으므로 출력 단계에서 제외하고, 실제 입력된 본문은
비교합니다. 이 차이를 가리기 위해 비교 PNG의 영역을 임의로 마스킹하지 않습니다.
같은 원본과 출력 환경에 대응하는 **한컴 PDF 전체 페이지 수와 rhwp 전체 페이지 수**도 비교합니다.
영향 쪽만 선택해 비교했더라도 전체 페이지 수가 다르면 PR을 재검토하고, 누락·추가된 쪽의 시작
경계와 앞뒤 내용을 확인해 원인을 수정한 뒤 새 head에서 다시 검증합니다. 선택한 쪽의 Visual Sweep
점수나 글꼴 예외가 통과해도 페이지 수 차이를 승인 근거로 바꾸지 않습니다.
`RHWP_FONT_PATH`를 사용할 때에는 설정한 모든 디렉터리가 실제로 존재하고 입력 문서의 face를 제공하는지
먼저 확인합니다. 존재하지 않는 과거 경로 때문에 fallback face가 선택된 경우에는 예외로 제출하지 않고,
올바른 글꼴 공급으로 다시 실행합니다.

차트가 OLE에 들어 있어도 먼저 HWPX `Chart/chartN.xml`과 중첩 CFB
`OOXMLChartContents`의 편집 가능한 데이터를 확인합니다. OOXML `c:chartSpace`가 있으면
일반 OOXML 차트 경로로 그리며, 미리보기 그림을 값·레이블의 정본으로 쓰지 않습니다.
레거시 `Contents`만 있으면 별도 파서의 지원 범위로 분류합니다. 차트 변경 PR은
값축·범주·계열·누적/백분율·데이터 레이블과 차트 뒤 캡션 위치를 한컴 PDF에서
직접 대조하고, 값 변경 후 낡은 미리보기가 남는 반례도 확인합니다.
분류와 폴백의 상세 기준은 [차트 OLE v1 경계](mydocs/tech/chart_ole_v1_boundary.md)를 따릅니다.

collaborator 자신의 PR은 작업지시자의 push·PR 생성 승인 후 번호가 확정되면,
[collaborator self 절차](mydocs/manual/pr_review/collaborator_self_merge.md#821-pr-채번과-오늘할일-생성갱신-시점)에
따라 review·오늘할일을 같은 PR의 후속 commit에 포함합니다. 이 운영 예외는 외부 기여자의 제출 의무가 아닙니다.

### Claude·Codex capability 기여

재사용할 Claude 에이전트·Claude Skill·Codex Skill을 추가하거나 변경하기 전에는
[에이전트 capability 카탈로그](mydocs/manual/agent_capability_registry.md)를 읽어 기존 기능과 중복되지
않는지 확인해주세요.

- 같은 사용자 산출물·권위 문서·비범위면 새 기능을 만들지 않고 기존 capability에 어댑터만 추가합니다.
- 새 capability면 전용 Issue를 먼저 만들고 `CAP-<Issue 번호>`를 사용합니다. 로컬 순번을 임의로
  정하지 않습니다.
- 진입점·권위 문서·상태 변경은 같은 PR에서 카탈로그에 반영하고, Codex Skill은 카탈로그의 검증 절에
  따라 `quick_validate.py`를 실행합니다.

### PR 전 체크리스트

변경 파일과 동작을 기준으로 아래에서 해당하는 검증을 모두 선택하세요. Rust 검증을 위한 파생 suite는
원본을 커밋한 뒤 [별도 review worktree에서 준비](#rust-검증-worktree-준비와-실행)합니다.
이 worktree는 기여자 본인이 제출 전 검증을 위해 만들 수 있습니다. source 제출 checkout과 분리하는
절차이지, maintainer만 생성기를 실행할 수 있다는 뜻이 아닙니다.

| 변경 범위 | 제출 전 필수 검증 |
| --- | --- |
| 편집·저장·열기 기능 (리베이스 여부 무관) | 실제 제품 경로를 검증. 저장 결과 영향 시 **편집 → 저장 → 다시 열기 → 재저장 → 다시 열기**로 변경 내용과 기존 내용·참조 보존 확인. 지원 저장 형식·변경한 교차 저장과 중요한 경계의 회귀 검사를 포함 ([상세 절차](#편집저장열기-기능과-반복-저장-검증)) |
| 조판·렌더링 영향 (파일 경로와 무관) | **실제 검증할 HWP/HWPX를 commit에 포함하고 본문에 다운로드 링크 제공. 입력 미첨부 시 PR 보류.** 아래 소스별 검증에 Native/fresh WASM Visual Sweep·전체 검증 범위의 TSV·대표 review/overlay 직접 판독을 추가. 글꼴로 설명되지 않는 98% 미만 쪽이나 측정 불가 쪽은 자기 branch에서 수정 후 재실행 |
| Rust parser/model/CLI source | 아래 Rust lint 묶음, 관련 focused 회귀, `release-test` 전체 integration |
| Rust test/baseline helper | Rust lint 묶음, 관련 focused 회귀와 해당 snapshot 결정성 확인. 테스트만 바꿔도 fmt·세 Clippy를 생략하지 않음 |
| Rust renderer/layout/typeset/WASM source | Rust lint 묶음, 관련 focused 회귀, `release-test` 전체 integration, Native Skia 3종(lib·누락 이미지·직접 PDF 회귀), fresh WASM build와 [시각 검증](#렌더링-pr-자가-검증-도구-한컴-없이-가능) |
| Studio 테스트 전용 (`rhwp-studio/tests/**`만 변경) | [프런트엔드 검증](#프런트엔드-변경-검증)의 unit 경로: CI unit 설정 TypeScript 검사·단위 테스트. WASM·production build 생략 |
| 그 외 Studio 단독 (Rust 검증 입력 변경 없음) | [프런트엔드 검증](#프런트엔드-변경-검증)의 package 경로: fresh dev WASM, TypeScript·단위 테스트·production build, 브라우저 동작 변경 시 관련 E2E·실제 브라우저 확인 |
| `npm/editor` public API·transport·type·package manifest | [프런트엔드 검증](#프런트엔드-변경-검증)의 package 계약 검사, iframe RPC·기본 옵션·WASM 초기화 변경 시 embed E2E |
| Rust와 Studio 등 혼합 변경 | 해당하는 모든 행의 검증. 프런트엔드 검증이 Rust 검증을 대체하지 않음 |
| 기존 fixture/golden/baseline data만 변경 | 관련 focused 회귀와 해당 snapshot 결정성 확인. Rust helper도 바꾸면 Rust lint 묶음 추가 |
| CI workflow·archive label·trusted post-merge reuse | [정본 범위 표와 추가 계약 검사](mydocs/manual/pr_review/local_validation.md#43-변경-범위별-기본-검증), [운영 변경 등급별 검증](mydocs/manual/github_operations.md) |
| 문서만 변경 | 아래 commit 범위 공백 검사, 변경 문서의 링크·내용 정합성. 실행 절차를 바꿨다면 해당 절차의 실제 동작 확인 |

`Cargo.toml`, `Cargo.lock`, Rust toolchain·빌드 설정도 Rust 검증 입력입니다. 이런 파일을 함께 바꾸면
Studio 단독으로 분류하지 않고 Rust lint·관련 회귀와 영향을 받는 프런트엔드 검증을 수행하세요.
이 공개 표는 [로컬 검증 정본 §4.3](mydocs/manual/pr_review/local_validation.md#43-변경-범위별-기본-검증)의
기여자용 안내입니다. 새 sample·fixture 등 표 밖의 변경은 정본에서 해당 범위를 확인하세요. 위 표는 로컬 검증의
범위이며 CI job의 skip을 보장하지 않습니다. 모든 PR은 최신 head의 GitHub required checks를 충족해야 합니다.

검증한 commit SHA와 실제 명령·결과를 PR 본문에 기록하세요. 범위상 해당하지 않아 실행하지 않은 검사는
그 사유를 적고, 실행 실패나 미완료를 PASS로 표시하지 않습니다.

#### 모든 범위의 commit 공백 검사

원본 commit 후 source checkout에서 다음을 실행합니다. `upstream`은 앞서 등록한 원본 저장소 remote입니다.
기준 devel SHA와 제출 HEAD를 결과에 함께 기록하세요. 깨끗한 트리의 `git diff --check`만으로는 이미
commit한 공백 오류·충돌 마커를 검사할 수 없으므로 PR 범위 검사도 수행합니다.

```bash
(
  set -eu
  git fetch upstream devel
  git rev-parse upstream/devel HEAD
  git diff --check upstream/devel...HEAD
  git diff --check
  test -z "$(git status --porcelain)"
)
```

### Rust 검증 worktree 준비와 실행

검증이 필요한 원본 파일을 source branch에서 먼저 commit하세요. **로컬 commit → 그 commit의 별도
worktree 검증 → 같은 commit push** 순서입니다. 필수 검증 실패 상태의 로컬 commit을 만드는 것은 가능하지만
push·PR 생성은 검증을 통과한 뒤에 합니다. 생성 harness·manifest는 commit하지 않습니다.

다음 예제는 macOS/Linux의 Bash·Zsh 또는 Windows Git Bash용입니다. Git, Node.js, Rust/rustup을 설치하고,
저장소 루트에서 `rustup show`로 `rust-toolchain.toml`의 toolchain·rustfmt·Clippy·WASM target을 준비하세요.
Rust 회귀를 실행할 환경에는 nextest도 필요합니다(`cargo nextest --version`으로 확인하고, 없으면
`cargo install cargo-nextest --locked`). PowerShell/cmd에서는 POSIX 변수·줄 연장 문법을 그대로 쓰지 말고
Git Bash에서 아래 준비·검증을 실행하거나 같은 SHA·worktree 순서를 해당 셸 문법으로 적용하세요.

#### 1. 검증 worktree 준비와 포맷 검사

source checkout의 저장소 루트에서 실행합니다. 먼저 위 commit 공백 검사로 최신 devel을 가져오세요.
작업 중 변경이 남아 있으면 원본 commit을 마치세요.
아래 worktree 경로가 이미 있으면 `-rust-review` 접미사를 새 이름으로 바꾸고, 기존 작업공간을 덮어쓰지
마세요. 이후 블록은 **같은 셸에서**, 이 블록이 성공한 뒤 실행합니다. 괄호 안의 `set -eu`는 실패 시 해당
블록을 즉시 중단하며, 어느 블록이든 실패하면 다음 블록·push로 넘어가지 않습니다.

```bash
rhwp_source_dir="$(git rev-parse --show-toplevel)" &&
rhwp_review_sha="$(git rev-parse HEAD)" &&
rhwp_review_base_sha="$(git rev-parse upstream/devel)" &&
rhwp_review_dir="${rhwp_source_dir}-rust-review" &&
rhwp_review_target_dir="${rhwp_source_dir}/target/pr-review" &&
(
  set -eu
  git -C "$rhwp_source_dir" status --short
  test -z "$(git -C "$rhwp_source_dir" status --porcelain)"
  git -C "$rhwp_source_dir" diff --check "$rhwp_review_base_sha...$rhwp_review_sha"
  git -C "$rhwp_source_dir" worktree add --detach "$rhwp_review_dir" "$rhwp_review_sha"
  cd "${rhwp_review_dir:?먼저 1번 준비 블록을 실행하세요}"
  test "$(git rev-parse HEAD)" = "${rhwp_review_sha:?}"
  git rev-parse HEAD
  node scripts/rust-test-suite-manifest.mjs --prepare
  cargo fmt --all -- --check
)
```

이후 정책 검사는 준비 단계의 `rhwp_review_base_sha`를 `--base-ref`로 전달합니다. `--check` 단독은
PR base 대비 증가를 검사하지 않아 CI와 동등하지 않습니다. base/head SHA를 검증 결과에 기록하고,
CI의 실제 PR base가 바뀌면 새 base로 정책 비교를 다시 실행합니다. source branch의 불필요한
merge/rebase는 하지 않습니다.

기여자 본인도 이 worktree에서 `--prepare`를 실행할 수 있습니다. 기본 명령은 generated suite·manifest만
만들고 root `Cargo.toml`을 바꾸지 않습니다. `tests/generated/regression_suite_*.rs`가 없다는 오류는
검사 준비 부족으로 인한 실패이며, 실제 포맷 diff와 구분해 기록합니다. source checkout의 이 실패를
PASS로 바꾸지 말고 준비된 worktree에서 같은 검사를 다시 실행하세요. 실제 포맷 diff가 나오면 아래
[포맷 정책](#포맷-정책)에 따라 원본을 보정하고 새 commit을 다시 검증합니다.

target은 macOS·Linux·Windows 모두 기본 rhwp 작업공간의 공용 절대 경로 `target/pr-review` 한 곳에 둡니다.
위 준비 블록은 그 기본 작업공간에서 실행하며, 이미 다른 worktree에 있으면 기본 작업공간으로 돌아가
준비하세요. `target/pr-review/<issue>`나 `target/pr-<번호>`, worktree별 target을 만들지 않습니다. worktree 이름을 바꾸는
재검증에서도 `rhwp_review_target_dir`가 같은 공용 cache를 가리키도록 하며, issue별·검토별 target
디렉터리를 새로 만들지 않습니다. 모든 Cargo `--target-dir`과 host WASM의 `CARGO_TARGET_DIR`가 같은
경로를 가리켜야 합니다. 환경변수만 바꿔도 명시된 `--target-dir`은 바뀌지 않습니다. 캐시는 이전 검증
결과를 재사용하는 근거가 아니며 새 SHA의 필수 검사는 다시 실행합니다. 공유 경로를 삭제·초기화하기 전에는
실행 중인 Cargo/Rust 작업과 소유자를 확인합니다.

#### 2. Rust lint

위 표에서 Rust lint가 필요한 변경은 세 Clippy를 모두 통과해야 합니다. 1번의 전체 fmt check와 함께
CI의 Format check·native·WASM cfg·workspace lint에 대응합니다. native Clippy 하나만으로는 충분하지
않습니다. 같은 worktree·target의 Cargo 명령을 동시에 실행하지 않습니다.

```bash
(
  set -eu
  cd "${rhwp_review_dir:?먼저 1번 준비 블록을 실행하세요}"
  test "$(git rev-parse HEAD)" = "${rhwp_review_sha:?}"
  cargo clippy --locked --target-dir "${rhwp_review_target_dir:?}" -- -D warnings
  cargo clippy --locked -p rhwp --lib --target wasm32-unknown-unknown \
    --target-dir "${rhwp_review_target_dir:?}" -- -D warnings
  cargo build --locked --workspace --target-dir "${rhwp_review_target_dir:?}"
  cargo clippy --locked --workspace --all-targets --target-dir "${rhwp_review_target_dir:?}" -- -D warnings
)
```

#### 3. 해당 정책 검사와 회귀

Rust integration test source를 변경한 경우에는 배정 규칙의 계약 검사도 실행합니다.

```bash
(
  set -eu
  cd "${rhwp_review_dir:?먼저 1번 준비 블록을 실행하세요}"
  test "$(git rev-parse HEAD)" = "${rhwp_review_sha:?}"
  node --test scripts/tests/rust-test-suite-manifest.test.mjs
)
```

`src/**` 또는 `crates/*/src/**`의 `#[cfg(test)]`를 변경한 경우에만 다음 무생성 정책 검사를 추가합니다.

```bash
(
  set -eu
  cd "${rhwp_review_dir:?먼저 1번 준비 블록을 실행하세요}"
  test "$(git rev-parse HEAD)" = "${rhwp_review_sha:?}"
  node scripts/rust-unit-test-tiers.mjs --check --base-ref "${rhwp_review_base_sha:?검증할 PR base SHA를 먼저 고정하세요}"
)
```

관련 focused 회귀는 실제 test source의 확장자를 뺀 이름으로 선택합니다. 아래 `TEST_SOURCE_NAME`을 바꿔
실행하세요. wrapper가 현재 suite와 filter를 찾고 `--locked`를 적용하므로 suite 번호를 고정하지 않습니다.

```bash
(
  set -eu
  cd "${rhwp_review_dir:?먼저 1번 준비 블록을 실행하세요}"
  test "$(git rev-parse HEAD)" = "${rhwp_review_sha:?}"
  node scripts/run-rust-test.mjs TEST_SOURCE_NAME -- \
    --cargo-profile release-test --target-dir "${rhwp_review_target_dir:?}"
)
```

분할·이어받기 변경은 전체 integration 회귀 전에 작은 경계 검사와 영향 페이지의
[Visual Sweep](mydocs/manual/verification/visual_sweep_guide.md)을 먼저 확인합니다.
필요한 Native CLI는 같은 검증 worktree·SHA에서
`cargo build --locked --profile release-test -p rhwp-cli --target-dir "${rhwp_review_target_dir:?}" --bin rhwp`로 만듭니다.
이 선행 Native 진단과 아래 최종 fresh WASM 시각 검증을 구분해 기록하세요.

범위 표에서 전체 integration 회귀가 필요한 변경은 다음도 실행합니다.

```bash
(
  set -eu
  cd "${rhwp_review_dir:?먼저 1번 준비 블록을 실행하세요}"
  test "$(git rev-parse HEAD)" = "${rhwp_review_sha:?}"
  node scripts/with-test-cli.mjs cargo nextest run --locked \
    --cargo-profile release-test --target-dir "${rhwp_review_target_dir:?}" --tests --no-fail-fast
)
```

- `release-test` 프로필은 PR CI와 같은 기준이며 debug 대비 수 배 빠릅니다.
- nextest는 현재 host에 맞는 기본 동시성을 사용합니다. 기본값을 먼저 쓰고, CPU·메모리·동시 작업을
  확인해 조정할 때만 `--test-threads <현재 환경에 맞는 값>`을 추가하세요. 문서의 고정 수치를 복사하지
  마세요.
- CLI를 쓰는 통합 검사는 `node scripts/run-rust-test.mjs <case>`로 실행하세요. 전체 실행도 위의
  `with-test-cli.mjs`가 필요합니다. 새 검사에서는 `test_cli!("rhwp")`처럼 실제 명령 이름으로 경로를 읽습니다.
- `cargo test --lib`만으로는 통합 테스트 회귀를 잡지 못합니다 — `--tests` 를 포함해주세요.

Rust renderer/layout/typeset/WASM 변경은 같은 worktree에서 Native Skia 3종을 추가합니다.

```bash
(
  set -eu
  cd "${rhwp_review_dir:?먼저 1번 준비 블록을 실행하세요}"
  test "$(git rev-parse HEAD)" = "${rhwp_review_sha:?}"
  cargo test --locked --profile release-test --target-dir "${rhwp_review_target_dir:?}" --features native-skia --lib
  node scripts/run-rust-test.mjs issue_2225_missing_picture_placeholder -- \
      --cargo-profile release-test --target-dir "${rhwp_review_target_dir:?}" --features native-skia
  node scripts/run-rust-test.mjs render_p37_direct_pdf_export -- \
      --cargo-profile release-test --target-dir "${rhwp_review_target_dir:?}" --features native-skia
)
```

그 뒤 WASM을 준비하고 [시각 검증](#렌더링-pr-자가-검증-도구-한컴-없이-가능)을 진행하세요.
**Docker 설치는 필수 조건이 아닙니다.** 검증 worktree의 저장소 루트에서 실행 환경에 맞는
경로 하나를 선택하세요. Docker·Compose와 daemon 접근이 정상이라면 아래 서비스를 사용할 수
있습니다. 최초 환경 파일만 준비하고 기존 파일은 덮어쓰지 않습니다.

```bash
(
  set -eu
  cd "${rhwp_review_dir:?먼저 1번 준비 블록을 실행하세요}"
  test "$(git rev-parse HEAD)" = "${rhwp_review_sha:?}"
  if [ ! -f .env.docker ]; then cp .env.docker.example .env.docker; fi
  mkdir -p "${rhwp_review_target_dir:?}"
  docker compose --env-file .env.docker run --rm \
    --user "$(id -u):$(id -g)" \
    --env HOST_UID="$(id -u)" --env HOST_GID="$(id -g)" \
    --env CARGO_TARGET_DIR=/review-target \
    --volume "${rhwp_review_target_dir}:/review-target" wasm
)
```

Docker의 `/review-target`는 호스트의 같은 물리적 `target/pr-review`입니다. 별도 named volume을
공용 캐시로 간주하지 않습니다. bind mount가 Cargo hard-link·읽기/쓰기를 지원하지 않으면 호스트
경로를 사용하세요.

Docker 미설치·daemon 접근 불가 환경에서는 Linux/macOS의 같은 worktree 루트에서
호스트 빌드를 실행하세요. 이 명령은 최적화를 포함한 정식 로컬 검증 경로입니다.

```bash
CARGO_TARGET_DIR="${rhwp_review_target_dir:?}" scripts/wasm-pack-locked.sh --target web --out-dir pkg
```

Windows PowerShell의 locked wrapper·Studio 동기화 예시는
[환경별 fresh WASM 검증](mydocs/manual/pr_review/local_validation.md#환경에-따른-fresh-wasm-검증)을 따릅니다.
Docker와 호스트 경로 모두 source SHA·명령·환경·실제 결과 및 pkg/public 해시를 확인하고 같은 fresh
package로 브라우저·시각 검증을 완료하세요. `--no-opt`는 원인 분리용 진단이며 제출 전 최적화 포함
빌드를 대신하지 않습니다. 같은 commit으로 이미 이 검증을 마쳤다면 Docker 여부만을 이유로
다시 빌드할 필요는 없습니다.

비교 도구가 최신 실행 파일을 보도록 `cargo build --locked --profile release-test --target-dir "${rhwp_review_target_dir:?}"`로
검증 worktree의 `rhwp` 바이너리를 만들 수 있습니다. 이 빌드는 테스트를 실행하지 않으므로 위 회귀를
대체하지 않습니다. 혼합 변경의 frontend 검사도 마친 뒤 다음 최종 확인으로 넘어갑니다.

#### 4. manifest 확인과 검증한 원본 제출

적용되는 검증을 모두 통과한 뒤 실행합니다. 이 블록의 성공만으로 앞서 실패하거나 실행하지 않은 검사가
통과한 것은 아닙니다. `git status` 확인은 검증 중 tracked 원본에 변경이 생겼는지도 검사합니다.

```bash
(
  set -eu
  cd "${rhwp_review_dir:?먼저 1번 준비 블록을 실행하세요}"
  test "$(git rev-parse HEAD)" = "${rhwp_review_sha:?}"
  node scripts/rust-test-suite-manifest.mjs --check --base-ref "${rhwp_review_base_sha:?검증할 PR base SHA를 먼저 고정하세요}"
  git diff --check "${rhwp_review_base_sha:?}...${rhwp_review_sha:?}"
  git diff --check
  git status --short
  test -z "$(git status --porcelain)"
)
```

검증 SHA와 결과를 PR 본문용으로 기록하세요. `tests/suites/suite-policy.json`과
`tests/suites/unit-test-tier-policy.json`은 추적 정책이고, `tests/generated/`·`tests/suites/manifest.json`은
검증 worktree의 ignored 산출물입니다. 생성해 검사할 수 있지만 source checkout에 복사하거나 stage하지
않습니다. 일반 `git restore`는 ignored 파일을 지우지 않습니다. 증적을 보존한 뒤 검증 worktree를
정리할 때도 해당 작업공간만 대상으로 하며, source checkout이나 다른 작업의 산출물을 지우지 마세요.

일반 기여는 새 integration 원본을 `tests/cases/`에만 둡니다. 배정 정책 변경·`--rebalance`와
`--sync-cargo-targets`는 별도 maintainer 작업입니다. 후자는 통합 불가 예외 target registry가 바뀌는
경우의 Cargo marker 블록 동기화에만 사용하며 일반 검증 준비에는 필요하지 않습니다.

**모든 해당 검증이 통과했을 때만** source branch에서 아래를 실행합니다. HEAD가 검증 SHA와 다르거나
미커밋 변경이 있으면 중단됩니다. 수정·추가 commit이 생겼다면 그 commit으로 준비와 검증을 다시 수행하세요.
앞서 저장한 `rhwp_review_sha`를 새 HEAD로 바꾸는 것만으로 검증 결과를 갱신할 수는 없습니다.

```bash
(
  set -eu
  cd "${rhwp_source_dir:?}"
  test -n "$(git branch --show-current)"
  test "$(git rev-parse HEAD)" = "${rhwp_review_sha:?}"
  test -z "$(git status --porcelain)"
  git push -u origin HEAD
)
```

위 명령은 본인 Fork의 `origin`에 현재 작업 branch를 push합니다. 이후 `devel` 대상 PR을 만들고 최신
head의 required checks를 확인하세요.

#### 5. 검증 worktree 정리

증적을 worktree 밖에 보존하고 실행 중인 검사·개발 서버가 없을 때만 정리합니다. 이 명령은 검증 실패 후
보정 파일을 source에 반영한 뒤에도 사용할 수 있습니다. ignored 산출물도 함께 삭제되므로 아래 목록을
먼저 확인하세요. 기록할 원본 변경이 남았거나 Git이 제거를 거부하면 원인을 확인하고 강제 삭제하지 않습니다.

```bash
(
  set -eu
  cd "${rhwp_source_dir:?}"
  test "${rhwp_review_dir:?}" != "$rhwp_source_dir"
  git -C "$rhwp_review_dir" status --short --ignored
  test -z "$(git -C "$rhwp_review_dir" status --porcelain)"
  test "$(git -C "$rhwp_review_dir" rev-parse HEAD)" = "${rhwp_review_sha:?}"
  git worktree remove "$rhwp_review_dir"
)
```

source checkout과 공용 `rhwp_review_target_dir`는 보존됩니다. 보정 commit은 같은 셸에서도 **1번 준비부터**
다시 시작하세요. 정상 제거 뒤에는 `git worktree prune`을 추가로 실행할 필요가 없습니다.

### 프런트엔드 변경 검증

Studio 단독 변경은 아래 프런트엔드 검증을 수행합니다. Rust source·test/baseline helper·Cargo 설정 등
Rust 검증 입력도 바꿨다면 [변경 범위별 체크리스트](#pr-전-체크리스트)의 Rust 검증을 함께 수행하세요.
Studio 단독 변경에 Rust 전체 fmt·Clippy·integration 회귀를 추가로 요구하지는 않습니다.
`npm/editor/`나 WASM과 Studio의 연결 코드 변경은 아래의 해당 package·embed 검사도 확인하세요.

메인터너용 PR review 문서를 읽거나 저장소에 검토 기록을 추가할 필요는 없습니다. PR 본문에 검증한
commit SHA, 실제 명령·결과, 수동 확인한 동작과 사용한 공개 sample을 적어주세요.

모든 frontend 블록의 실행 위치는 **Studio 단독이면 원본 commit의 clean source checkout 루트**,
**혼합 변경이면 Rust를 검사한 동일 SHA의 review worktree 루트**입니다. 혼합 변경은 위 셸에서
`cd "${rhwp_review_dir:?}"`로 이동하고 `git rev-parse HEAD`가 `rhwp_review_sha`와 같은지 확인하세요.
Windows native shell도 동일한 절대 경로로 이동하고 SHA를 확인합니다. 다른 checkout의 `pkg/`를 복사하지 않습니다.
아래부터 끝까지 선택한 트리를 유지하고, 새 셸에서는 실행 경로·SHA 확인을 다시 수행하세요.

먼저 Node.js/npm을 준비하고 선택한 루트에서 원본 commit·clean 상태를 확인한 뒤 의존성을 설치합니다.

```bash
(
  set -eu
  git rev-parse --show-toplevel HEAD
  test -z "$(git status --porcelain)"
  npm --prefix rhwp-studio ci
)
```

#### Studio 테스트 전용

변경 전체가 `rhwp-studio/tests/**` 안에만 있는 경우 CI `frontend-unit-gates`와 같은 검사를 실행합니다.
Rust·production source·package·설정·E2E를 함께 바꿨다면 이 분기를 단독으로 적용하지 않습니다.
이 경로에는 Rust toolchain·WASM package·production build가 필요하지 않습니다.

```bash
(
  set -eu
  (cd rhwp-studio && npx tsc --project tsconfig.ci-unit.json --noEmit)
  npm --prefix rhwp-studio test
)
```

검사 후 아래 최종 SHA·clean 확인과 commit 공백 검사를 마치면 package 경로를 생략할 수 있습니다.

#### Studio package·브라우저 검증

신규 메뉴·툴바·명령·대화상자·상태 및 오류 메시지의 표시 문자열은 한국어와 영어 카탈로그에
동일 PR로 추가하고 두 언어의 실제 화면과 명령 동작을 검증하세요.
[i18n 지침](rhwp-studio/src/i18n/README.md#신규-메뉴ui-추가-시-필수-검토)을 따릅니다.

그 외 Studio source·package·브라우저 변경은 같은 선택 루트에서 진행합니다. 저장소의
`rust-toolchain.toml`에 지정된 Rust toolchain·WASM target과 `wasm-pack`을 추가로 준비하세요.

**타입 검사·build·브라우저 검증 전에 해당 commit의 WASM package를 새로 만드세요.** 깨끗한 checkout에는
`pkg/`가 없으며, 다른 commit의 WASM을 복사하면 현재 변경을 검증한 것이 아닙니다. CI의 frontend package
gate와 같이 `--dev`로 fresh WASM을 먼저 만듭니다. Studio production bundle 검사는 아래에서 별도로
실행합니다. 이 준비는 Studio가 사용할 WASM 산출물을 만드는 단계로,
Studio 단독 변경에 Rust 전체 lint·회귀를 요구하는 것과는 구분합니다.

렌더링 출력·성능이나 release WASM을 검증할 때는 Rust 절의 환경별 최적화 포함 빌드·시각 검증을 적용합니다.
`--dev` 성공을 최적화된 release WASM의 검증으로 기록하지 않습니다. 동일 SHA로 이미 요구되는 WASM을
준비했다면 package 검사를 위해 재빌드하지 않습니다.

macOS/Linux에서는 raw `wasm-pack build` 대신 아래 wrapper를 사용합니다. 아래 명령과 alias는 반드시
**저장소 루트**(`scripts/`, 루트 `pkg/`, `rhwp-studio/`가 함께 있는 곳)에서 실행합니다. `rhwp-studio/`
디렉터리 안에서 실행하면 wrapper를 찾지 못하고, 그 안의 `pkg/`는 Studio 개발 서버가 읽는 package가 아닙니다.
`wasm-pack`의 사전 metadata
호출까지 `--locked`로 고정하므로, 검증 과정에서 루트 `Cargo.lock`이 갱신되는 것을 막습니다.

```bash
CARGO_TARGET_DIR="${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" scripts/wasm-pack-locked.sh --target web --out-dir pkg --dev
```

이 wrapper는 성공한 기본 web package의 `pkg/rhwp.js`와 `pkg/rhwp_bg.wasm`을
`rhwp-studio/public/`에도 자동 동기화합니다. 따라서 개발 서버 검증을 위해 별도 `cp`를 실행하지
마세요. `npx vite --host 0.0.0.0 --port 7700`으로 확인할 때는 두 경로의 SHA-256이 같은지 확인하고,
브라우저를 새로고침한 뒤 실제 변경 흐름을 검사합니다. Rust target만 만들거나 wrapper 밖에서 `pkg/`만
갱신한 결과는 Studio 반영 검증이 아닙니다.

위 native WASM 예제도 [고정 review target 준비](mydocs/manual/pr_review/local_validation.md#고정-review-target과-실행-환경)를
먼저 수행합니다. 혼합 변경에서도 `rhwp_review_target_dir`는 기본 작업공간의 같은 `target/pr-review`를 가리킵니다.
worktree에서 명령을 실행할 때는 상대 경로 대신 `CARGO_TARGET_DIR="${rhwp_review_target_dir:?}"`를
지정합니다. 반복 실행용 alias도 **저장소 루트에서만** 사용하세요. 최적화된 엔진을 Studio 개발 서버에서
직접 확인할 때는 `--dev` 없이 아래 표준 alias를 사용합니다.

```bash
alias rhwp-wasm-build='CARGO_TARGET_DIR="${rhwp_review_target_dir:?기본 작업공간에서 공용 target 경로를 먼저 고정하세요}" scripts/wasm-pack-locked.sh --target web --out-dir pkg'
rhwp-wasm-build
```

Windows에서는 native wrapper를 사용합니다.

```powershell
if (-not $rhwpReviewTargetDir) { throw '기본 작업공간에서 공용 target 경로를 먼저 고정하세요' }
$env:CARGO_TARGET_DIR = $rhwpReviewTargetDir
.\scripts\wasm-pack-locked.ps1 --target web --out-dir pkg --dev
Remove-Item Env:CARGO_TARGET_DIR
```

`cmd.exe`에서는 아래처럼 `doskey` macro를 현재 세션에 등록할 수 있습니다. macro는 세션 종료 시 사라집니다.

```bat
doskey rhwp-wasm-build=scripts\wasm-pack-locked.cmd --target web --out-dir pkg --dev $*
if not defined RHWP_REVIEW_TARGET_DIR exit /b 1
set "CARGO_TARGET_DIR=%RHWP_REVIEW_TARGET_DIR%"
rhwp-wasm-build
set "CARGO_TARGET_DIR="
```

WASM 준비가 성공한 뒤 Studio의 타입·단위·번들을 순차 확인합니다. 각 명령이 실패하면 원인을 수정하고
다시 실행한 결과를 기록하세요. 생성된 `pkg/`·빌드 산출물은 PR에 포함하지 않습니다.

```bash
(
  set -eu
  (cd rhwp-studio && npx tsc --noEmit)
  npm --prefix rhwp-studio test
  npm --prefix rhwp-studio run build
)
```

사용자 상호작용, Canvas, 선택·입력·저장, bridge, plugin 등 브라우저 동작을 바꿨다면
[`rhwp-studio/e2e/MANIFEST.md`](rhwp-studio/e2e/MANIFEST.md)에서 변경 기능에 대응하는 E2E를 골라 함께
실행합니다. 예를 들어 `e2e/`에 새 회귀를 추가했다면 manifest와 package script도 함께 갱신하고,
해당 script를 PR 본문에 기록합니다. 편집 command·Undo/Redo 변경은
[편집 Command/Undo 체크리스트](mydocs/manual/edit_command_review_checklist.md)도 사용하세요.
headless Chrome을 실행할 수 없다면 미실행 사유와 체크리스트의 수동 확인 결과를 기록하고 검토자에게
대체 증적을 제시합니다. 체크리스트만으로 필수 E2E·required check를 통과했다고 표시하지 않습니다.

```bash
# 예: 수정한 기능에 맞는 한 가지 이상의 E2E를 선택한다.
npm --prefix rhwp-studio run e2e:undo

# 실제 브라우저 수동 확인이 필요한 UI 변경은 개발 서버를 외부 인터페이스에도 열어 실행한다.
npm --prefix rhwp-studio run dev -- --host 0.0.0.0 --port 7700
# 브라우저에서 http://localhost:7700 을 열어 수정한 흐름을 확인한 뒤 서버를 종료한다.
```

`npm/editor`의 public API, transport, 선언 파일 또는 package manifest를 바꿨다면 Studio test만으로 끝내지
말고 package 계약도 확인합니다. iframe RPC·기본 옵션·WASM 초기화가 바뀌면 fresh WASM build 뒤 관련 embed
E2E까지 실행합니다.

```bash
npm --prefix npm/editor test
node --test scripts/frontend-wasm-bindings.test.mjs scripts/frontend-editor-embed.test.mjs
(cd rhwp-studio && npx tsc --ignoreConfig --noEmit --skipLibCheck ../npm/editor/index.d.ts)
(cd npm/editor && npm pack --dry-run --json)
# 위 Docker 또는 호스트 경로 중 하나로 fresh WASM 빌드·Studio 동기화를 마친 뒤 실행한다.
VITE_URL=http://127.0.0.1:7700 npm --prefix rhwp-studio run e2e:embed
```

브라우저 화면·영상·개인정보가 포함된 sample은 저장소에 커밋하지 않고 PR 본문에 공개 가능한 범위로 첨부합니다.
렌더링 또는 페이지네이션을 바꿨다면 이 절차에 더해 아래의 시각 검증 안내를 따릅니다.

#### frontend 최종 확인

선택한 source 또는 review 루트에서 다시 `git rev-parse HEAD`와 `git status --short`를 확인하고 시작 SHA와
같은지 대조합니다. [commit 공백 검사](#모든-범위의-commit-공백-검사)도 수행하세요. 혼합 변경은 같은 셸에서
Rust 절의 manifest·원본 제출 확인으로 돌아갑니다. Studio 단독도 미커밋 변경이나 새 commit이 생기면
새 SHA로 해당 검증을 다시 수행하고, 검증한 source HEAD를 제출합니다.

### 성능 검증 책임

PR을 제출하기 위해 컨트리뷰터가 특정 로컬 환경의 **절대 성능 수치**, 비공개 코퍼스 또는
메인테이너 전용 벤치마크를 통과할 필요는 없습니다. 하드웨어·OS·폰트·브라우저 상태에 따라 달라지는
수치는 공통 제출 기준으로 사용할 수 없으며, 통제된 환경의 최종 성능 판정은 메인테이너가 수행합니다.

성능에 영향을 줄 수 있는 PR은 가능한 범위에서 다음을 적어주세요. 측정 환경이 없으면 `미측정`이라고
명시해도 PR을 제출할 수 있습니다.

- 예상 영향: 개선, 회귀 가능성, 영향 없음 또는 미확인
- 재현 절차와 사용한 공개 sample
- 측정했다면 환경과 변경 전후 관측값 — 단일 실행의 절대 시간보다 같은 환경의 상대 비교를 권장

이 정책은 성능 회귀를 면제하지 않습니다. 저장소에 공개된 결정적 성능 회귀 테스트와 GitHub required
checks는 기존과 같이 merge gate입니다. 추가 환경 검증에서 심각한 회귀를 발견해 merge를 보류할 때는
메인테이너가 공개 가능한 재현 절차·fixture 또는 자동 래칫을 제공하고 보정 범위를 함께 설명합니다.
비공개 자료나 특정 메인테이너 장비에서만 재현되는 수치 자체를 컨트리뷰터의 수정 의무로 돌리지 않습니다.

### 회귀 테스트 가이드

버그 수정 PR 에서 리뷰가 가장 먼저 확인하는 항목입니다. 아래 관례를 따르면 검토와 merge 가
크게 빨라집니다.

전체·집중 회귀 테스트는 [최소 글꼴 환경](mydocs/manual/pr_review/local_validation.md#회귀-테스트의-최소-글꼴-환경)에서
실행하고 실제로 노출된 글꼴을 기록하세요. 특정 시스템 글꼴의 설치 여부에 따라 통과하거나
검사를 건너뛰어서는 안 됩니다. 독립 PDF와의 시각 검증은 필요한 실제 글꼴 환경을 별도로 기록합니다.
OTF를 포함한 글꼴 파일은 출처·라이선스·재배포 권한과 필요한 고지 절차를 확인하기 전에는
저장소나 배포물에 포함하지 마세요. 시스템에 설치됐다는 사실은 재배포 허가가 아닙니다.

실물 문서의 회귀 검사는 **어느 쪽·영역에 어느 문단·표·그림이 속하는지**, 내용의 순서·누락·중복,
자동번호 치환 등 의미를 기대값으로 정하세요. 나중에 정상 조판이 개선될 수 있으므로 화면의 절대
픽셀 좌표나 전체 SVG 해시로 배치를 고정하지 않습니다. 배치 결함은 셀 내부 포함·앞뒤 순서·겹침
여부 등 관계로 검사하고, 실제 위치·글꼴·선의 모양은 독립 PDF와 Visual Sweep으로 확인합니다.
기존 핀을 재검토할 때도 현재 PR을 막는 범위에서 잘못된 기대값의 근거를 남긴 뒤 의미 검사로
바꿉니다. 시각 점수와 회귀 검사의 의미 충족은 각각 기록합니다.

기존 회귀 테스트가 실패하면 **그 테스트의 원본 입력 출력을 먼저 보정 → 버전에 맞는 독립 한컴
Print PDF와 Native/fresh WASM Visual Sweep에서 관련 모든 페이지가 90% 이상인지 확인 →
독립 기대값에 따라 필요한 검사 변경** 순서로 진행하세요. 쪽수 검사는 전체 페이지를 비교합니다.
90% 미만·측정 불가이면 기대값·baseline 갱신을 보류하세요. **검증 기준으로 SHA를 고정한
`upstream/devel`에서 이미 90% 미만인 원본에 등록되어 있던 회귀 검사**가 부적합한 경우에만
같은 원본·증상의 기존 이슈 등록 여부를 먼저 확인하고 해당 검사와 HWP/HWPX/PDF를 활성 검증 경로에서 제거·이관하세요.
같은 원본·독립 Print PDF로 base와 현재 head를 비교하고, 현재 수정으로 생긴 회귀는 구현을
고치세요. base의 미달 근거가 없으면 이관 대상으로 판정하지 않습니다. 해당 이슈에서 출력 보정·
90% 이상·확대 판독을 충족한 뒤 관계형 회귀를 복원하세요.
[별도 이슈 이관](mydocs/manual/pr_review/visual_fixture_evidence.md#90-미만-회귀-대상의-별도-이슈-이관)을 따릅니다. 기존 px 고정 검사를 바꾸는
경우에도 이 선행 조건을 충족한 뒤 문단·줄·개체의 소유·순서·보존·포함·겹침 관계로 검사하세요.
관계 검사를 기본으로 하되, **완료된 페이지**의 Native/fresh WASM `silhouette_raw_match_percent`(색상 경계 보정 전2px 실루엣 일치율)이
각각 **98% 이상**이고 독립 PDF와 직접 확대 판독을 마쳤으면 해당 쪽의 독립 기대 좌표를
**±2px** 허용 오차로 고정할 수 있습니다. 좌표 검사 자격은 해당 페이지에서 판정하며 관계 검사도
유지하세요. PR 제출에는 [전쪽 시각 기준](#페이지별-tsv와-pr-재검토-필수-조건)이 적용됩니다.
[페이지별 px 회귀 조건](mydocs/manual/pr_review/visual_fixture_evidence.md#완료-페이지의-98-이상-실루엣과-px-좌표-회귀)을 따릅니다.
고정한 쪽은 양쪽98% 이상을 유지해야 합니다. 100%로 개선은 허용하며 한쪽이라도98% 미만이면
회귀로 판정하고 구현을 보정하세요.

현재 브랜치에서 전쪽 Native/fresh WASM 최저 90% 이상·독립 PDF 쪽수 일치·직접 판독을
확인한 문서는 실패 검사를 먼저 재검토하세요. **쪽수 검사도 포함**하며, 잘못된 px·고정 영역·과거
쪽수 핀은 문단·줄·개체 소속, 내용 순서·보존·포함·겹침 관계로 수정하세요. 정확한 독립 기대값은
유지하고 구현을 고치세요. 이미 보정한 문서는 과거 base 미달이나 이슈 등록만으로 제거하지 마세요.

전쪽 Native/fresh WASM 검증과 직접 판독을 마친 **현재 보정 대상 문서**는 기존 회귀가
통과 중이어도 그 문서를 사용하는 절대 px 좌표·고정 영역 검사를 확인하고 관계 검사로
바꾼다. 위 페이지별 98% 이상·직접 판독 조건을 충족한 쪽의 ±2px 좌표 검사는 유지·추가할 수 있다.
대상 문서의 원본 경로를 따라 검사·공용 corpus 참조를 확인하며 다른 문서로 범위를
확장하지 않는다. 기존 검사 함수 안에서 쪽 소속·내용 순서·누락·중복·포함·겹침을 보호하고,
독립 PDF 쪽수 대조에는 대응 내용 보존을 함께 검사한다. 원본 글자모양·셀 속성에서 계산한
크기와 실제 줄·개체의 포함 또는 비율 관계는 유지할 수 있다. 소스 단위를 px로 환산했다는
이유만으로 이 원본 계약을 제거하지 않는다. 변경 보고에는 기존에 이미 관계 검사였던 범위,
실제로 교체한 핀, 새로 보완한 내용 관계와 재사용한 시각 증거를 구분해 기록한다.

미달 문서는 **같은 원본·같은 미해결 범위가 기존 이슈에 등록되어 있는지 먼저 확인**하세요.
등록되어 있으면 해당 회귀 함수·assertion·baseline/manifest 및 자동 수집 참조를 제거한 뒤
남은 검증을 계속하세요. 원본·PDF와 범위 밖의 정상 검사는 보존하세요. 관련 이슈가 없을 때만
별도 이슈를 등록하세요. **개인의 작업 이슈를 공통 이관 대상으로 자동 지정하지 마세요.**
상세 판정·기록은 [기존 기대값 재검토](mydocs/manual/pr_review/visual_fixture_evidence.md#기존-회귀-테스트의-기대값-재검토)와
[기존 이슈 확인·처리](mydocs/manual/pr_review/visual_fixture_evidence.md#90-미만-회귀-대상의-별도-이슈-이관)를 따르세요.

렌더링·조판·페이지 배치 변경에서는 **새 회귀 테스트 또는 fixture/golden을 추가하기 전에** 같은
원본·독립 한컴 PDF의 Native/fresh WASM Visual Sweep을 완료하세요. 관련 모든 페이지·fixture·출력
경로 중 최저 `silhouette_raw_match_percent`가 90% 이상이어야 합니다. 쪽수 검사는 전체 페이지를
비교합니다. 최저값 90% 미만 또는 측정 불가이면 새 회귀 테스트를 추가하지 않고 실제 출력을 먼저
개선하세요. 평균값·글꼴 예외·CI 성공으로 대신하지 않습니다. 기존 검사·파일의 제거와 이관은 위
별도 이슈 절차에 따라 실패 근거와 복원 조건을 남겨 처리하세요.
최저 페이지·backend·source SHA와 직접 판독 증거를
[회귀 추가 선행 조건](mydocs/manual/pr_review/visual_fixture_evidence.md#렌더링-회귀-테스트-신규-추가의-시각-검증-선행-조건)에 따라 연결하세요.

**90% 이상이어도 미세한 모양·간격을 직접 확인하세요.** 독립 한컴 Print PDF와 변경 전·후
Native/fresh WASM의 같은 영역을 같은 배율로 확대해 수식의 기호·장평·정체/이탤릭·기준선·첨자·
화살표·장식, 관계 기호 양쪽 여백과 앞뒤 본문·보기 번호·탭·줄 사이 간격을 대조하세요.
변경 영역·알려진 차이·사용자가 지적한 영역을 포함하고 점수와 직접 판독 결과를 구분해 기록하세요.
확인된 결함은 출력 보정·재검증 후 회귀 추가/변경·완료 여부를 판정하세요. 90% 통과를 이유로
결함을 정상 기대값으로 고정하지 마세요. 상세 절차와 증적은
[90% 통과 후 확대 판독](mydocs/manual/pr_review/visual_fixture_evidence.md#90-통과-후-수식간격의-확대-판독)을 따릅니다.

1. **red→green 회귀 테스트 동봉** — 수정 전 결함을 재현·고정하는 테스트를 함께 제출합니다.
   Rust 파일명 관례: `tests/cases/issue_{이슈번호}_{짧은_설명}.rs`. Studio 회귀는 변경에 맞는 단위 테스트나
   `rhwp-studio/e2e/`에 둡니다. 수정을 되돌리면 실패하고, 수정을 적용하면 통과해야 합니다.

   새 Rust integration 파일은 `tests/cases/`에만 만듭니다. PR에는 원본 `.rs`만 포함하고 suite를 직접
   선택하지 않습니다. 기여자 또는 검토자가 별도 review worktree에서, 또는 CI가 `--prepare`를 실행하면
   생성기가 source weight를 계산해 기존 integration suite 중 가장 가벼운 곳에 자동 배정합니다.

   `tests/generated/*.rs`, `tests/suites/manifest.json`은 **PR에 포함하지 않습니다.** 이 파일들은 검토·CI
   checkout에서만 만드는 파생 산출물입니다. 이를
   커밋하면 독립 PR끼리 같은 harness·manifest를 수정해 불필요한 충돌을 만들므로 CI가 거부합니다.
   `Cargo.toml`의 generated test target 블록도 일반 PR에는 포함하지 않습니다. 단, 통합 불가 예외 target이
   바뀐 메인터너 전용 registry 동기화 PR은 `--sync-cargo-targets`로 해당 marker 블록만 갱신할 수 있습니다.
   `#[path]`·root `mod`·feature-gated test처럼 module harness와의 호환성을 판단해야 하는 원본은 일반 기여자가 registry를
   늘리지 않습니다. 기존 source의 module 호환성이 확인된 경우에만 메인터너가 `suite-policy.json`의 좁은
   `moduleIntegrationOverrides`에 blocker 이름을 명시해 suite 배정을 허용합니다.
   원본을 이름 변경·삭제해도 PR에는 `tests/cases/` 변경만 제출합니다. `--rebalance`는 일반 기여
   절차에 포함하지 않으며, 배정 정책 자체를 바꾸는 메인터너 전용 별도 작업에서만 검토합니다.

   원본 commit 뒤 [Rust 검증 worktree 준비와 실행](#rust-검증-worktree-준비와-실행)을 따릅니다.
   prepare → fmt·lint·해당 회귀 → manifest check 순서이며, source 제출 checkout에서는 파생 파일을
   준비하지 않습니다. 생성 파일은 review worktree의 검증 증적일 뿐 stage하지 않습니다.

   제품 소스의 `#[cfg(test)]`에는 새 테스트 모듈이나 test support 항목을 추가하지 않습니다. 공개 API로
   재현할 수 있는 테스트는 `tests/cases/`에 작성하고, 기존 소스 테스트의 차등 이동 상태는 다음 명령으로
   확인합니다. root `src/`와 내부 `crates/*/src/`가 모두 검사 대상입니다. private 구현 불변식을 검증해야
   하는 예외나 새 내부 crate 경계는 별도 단계에서 근거와 기준선 변경을 함께 검토합니다.

   ```bash
   node scripts/rust-unit-test-tiers.mjs --check --base-ref "${rhwp_review_base_sha:?검증할 PR base SHA를 먼저 고정하세요}"
   ```

   위 명령은 [검증 worktree 준비](#rust-검증-worktree-준비와-실행)에서 고정한 base SHA를 사용합니다.
   CI는 PR base와 현재 source를 다시 비교하고, unit-tier inventory도 source에서 메모리로 재계산한다.
   커밋된 generated harness·manifest는 거부한다. Cargo generated block은 명시적 registry 동기화에서 marker
   블록만 바꾼 경우에만 허용한다. 새 integration source는 `tests/cases/`만 허용하며, source-side 테스트는 Git
   rename으로 확인되는 순수 crate 이동처럼 개수가 늘지 않는 경로 변경만 허용한다.
2. **수정 전 실패 증명 (권장)** — "수정 커밋만 원복한 상태에서 신규 테스트가 실제로 FAIL"
   함을 PR 본문에 기록해주세요. 테스트가 결함을 판별한다는 증명이 되어 리뷰 신뢰도가
   높아집니다. 다만 **조판 변경에서 결함 검출을 주장하는 테스트**는
   [구현 주장과 검증 증거의 대조](AGENTS.md#구현-주장과-검증-증거의-대조)에 따라 수정 전후를
   확인해야 합니다. 수정 전에도 통과하거나 빌드·환경 문제로 실패한 결과는 결함 검출 증거가
   아닙니다. 실행 환경·입력을 확보해 수정 전후 검증을 완료하세요. 원복 대조는 별도 검증 worktree에서
   수행하고 사용자·다른 작업의 변경을 되돌리지 않습니다.
3. **기존 기대값(잠정 핀) 변경 시** — 페이지 수 등 잠정 핀 수치를 바꾸는 PR 은 다음을
   지켜주세요. 임의 갱신은 받지 않습니다.
   실패한 렌더링·페이지 검사는 먼저 같은 원본과 독립 PDF의 Visual Sweep으로 테스트와 픽스쳐의
   적절성을 검증합니다. 관련 각 페이지가 90% 이상이어야 하며 쪽수 검사는 전체 페이지를 비교합니다.
   90% 미만이면 기대값·baseline을 갱신하지 않습니다. 고정한 `upstream/devel`에서 이미
   90% 미만인 원본에 등록되어 있던 부적합한 회귀 검사만
   [별도 이슈 이관](mydocs/manual/pr_review/visual_fixture_evidence.md#90-미만-회귀-대상의-별도-이슈-이관)으로 검사와 HWP/HWPX/PDF를
   활성 검증에서 제거하고, 해당 이슈에서 출력 개선과 관계형 회귀 복원을 진행합니다.
   검사가 정확하면 기대값을 유지하고 구현을 수정합니다. 자세한 순서는
   [기존 회귀 테스트의 기대값 재검토](mydocs/manual/pr_review/visual_fixture_evidence.md#기존-회귀-테스트의-기대값-재검토)를 따릅니다.
   - 기존 테스트 자체의 적절성도 [기대값 재검토](mydocs/manual/pr_review/visual_fixture_evidence.md#기존-회귀-테스트의-기대값-재검토)에 따라 동일 입력의 기준 PDF와 수정 전·후 Visual Sweep으로 확인해주세요. 실제 회귀·잘못된 기대값·미검증을 구분합니다.
   - 정답지 방향 근거 명시 (예: "PDF 정답 315 방향 +3, 잔여 −3")
   - 테스트 주석에 갱신 이력을 누적 (어떤 이슈의 어떤 정정으로 값이 왜 변했는지 —
     `tests/issue_2070_rowbreak_density.rs` 의 3단 이력 주석이 모범 사례)
   - "핀 미만/초과 시 의심 지점" 안내 메시지 유지
4. **인접 핀 무회귀 확인** — 수정 영역 주변의 알려진 핀 테스트(예: 페이지네이션이면
   byeolpyo 계열)가 유지되는지 `--no-fail-fast` 로 전체 실행하여 확인해주세요.

### 포맷 정책

rhwp는 저장소 루트의 `rust-toolchain.toml`과 `rustfmt.toml`을 기준으로 Rust 포맷을 관리합니다.
Rust 검증이 필요한 변경은 [준비된 review worktree](#rust-검증-worktree-준비와-실행)에서 확인합니다.

```bash
cargo fmt --all -- --check       # 준비된 review worktree에서 CI와 같은 전체 포맷 검사
```

generated suite의 `does not exist` 오류는 준비 부족에 의한 검사 실패입니다. 포맷 위반 여부를 확인한
것이 아니며, prepare 후 같은 check를 통과해야 합니다. 실제 포맷 diff가 나오면 다음 순서로 보정하세요.

1. 검증 worktree에서 `cargo fmt --all`로 포맷을 적용한 뒤 `git diff`로 원본 변경을 확인합니다.
2. 이 PR에 필요한 원본 파일의 포맷 보정만 source branch에 반영하고 새 commit을 만듭니다. generated
   harness·manifest를 복사하거나 stage하지 않습니다. 범위 밖 대량 포맷 diff가 있으면 최신 devel과의
   차이를 확인하고, 전체 정규화 변경은 별도 포맷 이슈·브랜치로 분리합니다.
3. 새 원본 commit에서 별도의 깨끗한 review worktree를 만들어 prepare부터 해당 검증을 다시 실행합니다.
   포맷을 적용한 dirty worktree에서 check가 통과해도, 보정 전 source commit을 검증한 결과가 아닙니다.

전체 포맷 **검사**와 포맷을 적용하는 명령의 실행은 허용하지만, 기능 PR에 무관한 전체 포맷 **변경**을
섞지 않습니다. 이 구분에 따라 다음 원칙을 유지합니다.

- 기능 변경과 전체 포맷 정규화는 같은 커밋에 섞지 않습니다.
- rustfmt 옵션이나 Rust toolchain 버전을 바꾸는 작업은 별도 이슈로 분리합니다.

### 일반 기여자의 버전별 한컴 PDF 첨부

일반 기여자는 메인터너 전용 HWP 변환 MCP를 사용할 수 없습니다. MCP 접근이나 호출을
기여자의 검증 전제로 요구하지 않습니다. 기준 PDF가 필요한 렌더링 변경은 기여자가 직접
한컴 2020 또는 2024에서 원본 HWP/HWPX를 열어 **`Hancom PDF` 프린터로 인쇄**하고 PR 또는 관련 issue에
원본과 함께 첨부해주세요. **50 MiB(52,428,800바이트) 이상 PDF는 로컬에만 보관하고 PR에 포함하지 않습니다.**
대용량 PDF는 아래 fixture 정책의 출처·해시·전쪽 검증 기록으로 확인합니다. 파서 구조만을 검증하는 변경에
PDF 요구를 일괄 적용하지는 않습니다.

[기준 PDF 인쇄 계약](mydocs/manual/mcp_hwp2024Convert_usage.md#기준-pdf-인쇄-계약)을 따릅니다.
PDF로 저장/내보내기 대신 파일 → 인쇄 → PDF 출력을 사용하고 원본 용지·100%·1-up·전체 문서를
기본으로 기록합니다. MCP 보완의 엔진 선택은 위 인쇄 계약을 따릅니다. 직접 출력본은 실제
출력 제품 버전으로 이름 붙입니다. 편집 동작도 같은 편집 저장본을
Print 출력해 비교하며, 기준 PDF 부족을 Visual Sweep 비해당 사유로 쓰지 않습니다.

- 한컴 2020과 2024를 비교할 때는 각 제품에서 실제 인쇄한 PDF를 확보합니다.
  50 MiB 미만 PDF는 첨부하고, 이상인 PDF는 아래 로컬 보관 규칙을 적용합니다.
- 기준 PDF 파일명은 실제 인쇄 제품에 따라 `원본stem-2020.pdf` 또는
  `원본stem-2024.pdf`로 지정합니다.
- PR 본문에 한컴 제품 버전/빌드, OS, 폰트, PDF 출력 방법과 대응 원본을 기록합니다.
  PDF 1.4/1.6 같은 파일 형식 버전은 한컴 제품 버전이 아닙니다.
- 같은 원본과 대상 버전의 유효한 한컴 PDF가 이미 첨부되어 있다면 재사용하고 출처를 명시합니다.
  검증을 위해 동일 PDF를 다시 출력하거나 중복 커밋하지 않습니다.
- 필요한 제품 버전이 없다면 해당 버전은 미검증으로 표시합니다. 다른 버전의 출력이나
  파일명 변경으로 검증을 대신하지 않습니다. 메인터너의 MCP 보완 검증은 별도로 진행합니다.

저장소에 보존하는 기준 PDF는 아래 fixture 정책에 따라 실제 인쇄 제품에 맞는
`pdf/{원본 stem}-2020.pdf` 또는 `pdf/{원본 stem}-2024.pdf` 경로에 둡니다.
공개할 수 없는 원본은 첨부하지 않으며, 공개 가능한 재현 자료 또는 별도 자료 전달 방법을 협의합니다.
다만 조판 변경 PR은 [검증 입력 첨부 조건](#조판-변경-pr의-검증-입력-첨부)을 충족해야 합니다.
공개 가능한 재현 HWP/HWPX를 제공하지 않은 채 PDF만 첨부하거나 협의 중이라는 사유로 제출·승인하지 않습니다.

### 한컴 PDF 와의 일치 검증에 대해

조판 영향 PR은 변경 문서의 검증에 더해 최종 head에서 편람 HWPX Native 383쪽과
[기여자 공통 보호 검사](mydocs/manual/verification/visual_sweep_guide.md#기여자-공통-보호-검사)를
확인해주세요. 동일 조건의 정본 보호 전쪽 결과를 제출할 수 있으면 그 TSV를 사용합니다.
해당 결과가 없으면 `--handbook-gate`를 실행해주세요. 공통 검사는 저장소에 있는 원본·Print PDF를 재사용하고
공개 웹폰트와 OS 로컬 글꼴을 사용할 수 있습니다. 비공개 한컴 OTF나 MCP 접근은 요구하지 않습니다.
준비한 Native Skia 실행 파일과 같은 source의 fresh 최적화 WASM package를 전달하면
4개 문서의 두 경로 전체 TSV와 대표 review·overlay가 생성됩니다. 전쪽 결과와 대표 이미지 두 종류를
PR 본문에 제출하고, 실행 실패·누락·쪽수 차이·정본 표시값 하락이 있으면 먼저 재검토하세요.
이 공통 표본의 통과만으로 본인이 변경한 문서의 검증을 생략할 수는 없습니다.

> **한컴 PDF는 생성 환경을 확인해 사용하는 기준 출력입니다.**
>
> 동일 HWP 파일도 한컴 환경 (버전 / 폰트 설치 / OS / 출력 방법) 에 따라 PDF 결과가 다릅니다. 페이지 분할까지 환경별로 달라지는 사례가 발견되었습니다 (PR #360 정황). 따라서 **"한컴 PDF 와 일치"** 만을 PR 검증 기준으로 제출하셔도 머지가 보장되지 않습니다.

렌더링 영향 변경의 검증 기준 (각 항목의 실제 실행 범위는 [체크리스트](#pr-전-체크리스트) 적용):

1. **결정적 자동 검증** (필수):
   - Rust 렌더링 source 변경은 위 Rust lint·전체 `node scripts/with-test-cli.mjs cargo nextest run`·Native Skia 회귀
   - SVG snapshot은 전체 integration 회귀에 포함되며, 실패 원인 확인·결정성 확인 시 준비된 worktree에서
     `node scripts/run-rust-test.mjs svg_snapshot -- --cargo-profile release-test --target-dir "${rhwp_review_target_dir:?}"`로 선택 실행
   - Studio 렌더링 UI 변경은 해당 frontend·E2E 회귀와 fresh WASM 검증

2. **실제 조판 영향의 직접 시각 검증** (필수):
   - 한컴 Print PDF와 Native/fresh WASM Visual Sweep·TSV 비교 — **본인 환경 명시 필수** (한컴 버전/빌드, OS, 폰트, Print 설정 등)
   - 편집 command·parser·model·serializer가 조판 속성/저장 정보를 바꾸면 renderer 파일을 바꾸지 않아도 적용
   - 화면 전용 UI는 별도 화면 검증도 수행. 화면 캡처·Skia·OVR·SVG 자기 비교는 Print PDF Sweep을 대체하지 않음
   - 유효한 기존 PDF를 재사용하고, 내용으로 대응시킨 변경 전후 페이지·영역을 직접 확인
   - 자동 검사 통과는 직접 비교를 대체하지 않으며, 메인터너 재검증 예정이라는 이유로 작성자 검증을 생략하지 않음

3. **변경 결과를 소비하는 출력 경로 검증** (해당 경로 필수):
   - [출력 백엔드 소비 경로 검증](mydocs/manual/verification/renderer_backend_verification.md)에 따라
     공통 조판/paint 결과와 실제 Canvas·SVG·Native PNG 등의 소비 경로를 연결합니다.
   - 같은 tree 생성 함수를 호출해도 metric context·font resource·glyph fallback·DOM 합성이
     다르면 최종 출력이 달라질 수 있습니다. 영향받는 경로의 실제 화면/파일과 정상 대조군을 확인하세요.
   - backend 자기 비교는 한컴 PDF Sweep을 대체하지 않습니다. 미실행 경로는 미검증이며,
     해당되지 않는 경로는 호출 경로의 근거를 적습니다. 모든 backend를 매번 전수 실행하는 조건은 아닙니다.

### 페이지 분할 / 페이지네이션 영향 PR 의 경우

페이지 분할 변경은 아래 근거를 PR 본문 또는 연결된 증적에 기록하세요.

1. PR 본문에 검증 환경 명시 (한컴 버전, OS, 폰트, 출력 방법)
2. [공통 분할·이어받기 계약](AGENTS.md#분할이어받기-변경의-입증)의 호출 경로·컷 소유·요구/예약 높이와
   예산 실패·종료 처리 근거. 적용되는 경계 테스트와 앞뒤 조각·다음 내용의 직접 비교
3. 회귀 테스트 동봉 — 위 "회귀 테스트 가이드" 절의 관례를 따르고 수정 전 실패·수정 후 결과를 구분

작은 경계 테스트와 영향 페이지의 Visual Sweep으로 보정 방향을 먼저 확인한 뒤 전체 검증을 진행하세요.
이 선행 진단은 최종 commit의 필수 검증을 줄이는 예외가 아닙니다. 범위상 필수인 증거를 확보하지
못하면 완료로 표시하지 말고 부족한 입력·환경·검사를 적습니다. 일반 기여자에게 메인터너 전용 MCP나
내부 review 문서 작성을 요구하지 않으며, 기존 입력·PDF를 이름만 바꿔 다시 커밋하지 않습니다.

### 렌더링 PR 자가 검증 도구 (한컴 없이 가능)

아래 도구는 보조 진단입니다. 조판 영향 변경의 필수 Native/fresh WASM Visual Sweep·TSV와
독립 한컴 Print PDF 대조는 위 제출 절차대로 수행합니다. 한컴 없이 이 도구들만 실행한 결과를
한컴 일치 검증 완료로 표시하지 않습니다.

렌더링·레이아웃을 수정하는 PR 은 제출 전 아래 도구로 자가 검증하면 리뷰 왕복이 크게
줄어듭니다. 모두 **한컴 설치 없이** (macOS/Linux 포함) 실행할 수 있습니다.
재사용 가능한 Rust 도구 source는 `tools/diagnostics/`, fixture 생성기는
`tools/fixture_generators/`에 둡니다. 루트 `Cargo.toml`에 명시적으로 등록된 도구만
`cargo run --example <이름>`으로 실행하며, 이슈 전용 probe는
`mydocs/tech/investigations/issue-####/probes/`에서 해당 이슈의 근거로 관리합니다.

```bash
# 개체(표·그림) geometry 무회귀 — 원커맨드: devel 을 worktree 빌드해 baseline 자동 생성 후
# 현 트리와 대조, PR 본문용 markdown 요약(output/ovr/ovr_diff.md)까지 출력
python tools/object_visual_regression.py --preset ovr5 -o output/ovr --diff-against devel

# (수동 3단계 흐름도 그대로 동작 — 수정 전 baseline 저장, 수정 후 비교)
python tools/object_visual_regression.py <샘플.hwp> -o output/ovr --no-hwp --save-baseline
python tools/object_visual_regression.py <샘플.hwp> -o output/ovr2 --no-hwp --baseline output/ovr/baseline.json

# 편집-스윕 — 편집 경로 PR(vpos·pagination·undo)의 가짜 페이지 변동 검출
# devel 과 브랜치에서 각각 스윕 → 공통/해소/신규 분류 리포트 (신규 존재 시 exit 1)
cargo run --release --example edit_sweep -- samples -o output/sweep/branch.tsv
cargo run --release --example edit_sweep -- --compare output/sweep/devel.tsv output/sweep/branch.tsv -o output/sweep/report.md

# 라운드트립 시각 기하 회귀
cargo run --release --bin rhwp -- render-diff <샘플.hwp>

# HWPX→HWP 변환 페이지네이션 정합
python tools/roundtrip_fidelity_harness.py --files <샘플.hwpx> --workdir output/rtf -o output/rtf/result.tsv
```

- OVR(개체 시각 회귀)로 "변경 범위 밖 문서의 개체가 움직이지 않았음"을 결과와 함께
  PR 본문에 적어주시면 리뷰가 빨라집니다 — `--diff-against devel` 이 출력하는
  `ovr_diff.md` 표를 그대로 붙여넣으면 됩니다 (git 상태 전환·baseline 관리 불필요).
- 어떤 PR 에 어떤 시각 증거가 필요한지는
  [시각 검증 거버넌스](mydocs/manual/verification/visual_verification_governance.md)를 참고하세요 —
  조판 영향 변경은 반드시 Visual Sweep·TSV를 실행합니다. 실제 소비 경로로 적용 여부를 판단하고,
  수정 목적에 맞춰 입력·페이지 범위를 정합니다. 쪽수·페이지 분할 변경은 전체 페이지를 비교합니다.
- 전체 CLI 도구는 [cli_commands.md](mydocs/manual/cli_commands.md) 참조.
- 자가 검증 통과는 실행한 입력·경로·검사 범위에서의 결과입니다. 검사하지 않은 컷 경계나 본문
  점유까지 안전하다는 증명이 아니며, 전체 회귀가 통과해도 직접 시각 비교의 결함을 해소해야 합니다.

### HWP 샘플 파일 제공

다양한 HWP 파일로 테스트할수록 렌더링 품질이 올라갑니다. 개인정보가 없는 공공 문서나 테스트용 파일을 제공해주시면 큰 도움이 됩니다.

- **스크린샷·비교 이미지**는 개인정보·대형 원본·탐색용 중간 산출물을 저장소에 커밋하지 말고 PR 본문에
  첨부해주세요. 렌더링 변경의 공개 가능한 대표 Visual Sweep review·overlay PNG는
  `mydocs/pr/assets/issue_<N>_<topic>/` 또는 동등한 안정 경로에 보존하고, PR head SHA 고정 raw URL을
  PR 본문 Markdown 이미지로 표시합니다. output 전체·원시 raster·로그·JSON은 포함하지 않습니다.
- **기준 PDF를 제공할 때**는 한컴 2020 또는 2024에서 `Hancom PDF` 프린터로 인쇄하고
  `pdf/{원본 stem}-2020.pdf` 또는 `pdf/{원본 stem}-2024.pdf`로 저장합니다.
  PR 본문에 실제 인쇄 제품 버전을 명시해 주세요. 50 MiB 미만 기준 PDF는 `pdf/**`에 일반 Git blob으로 커밋하며
  `pdf-2020/`, `pdf-large/` 같은 최상위 분리 폴더와 Git LFS pointer를 사용하지 않습니다.
  **50 MiB(52,428,800바이트) 이상 PDF는 로컬에만 보관하고 commit·push·PR 첨부에서 제외합니다.**
  저장소 밖의 안정적인 로컬 경로에 보관하고, 저장소 안에 둘 경우 `.git/info/exclude`에 정확한 경로를
  등록하세요. 출처·바이트 수·SHA-256·전체 쪽수·Print/검증 명령과 전쪽 Native/fresh WASM TSV·대표 PNG를
  PR에 기록합니다. 크기 제한을 피하려고 전쪽 PDF를 분할해 올리거나 커밋 예외 승인을 요청하지 않습니다.
  실제 PDF 검증은 생략하지 않으며, [대용량 PDF 보존](mydocs/manual/pr_review/visual_fixture_evidence.md#원본-fixture와-기준-pdf-보존)을 따릅니다.
  재현 fixture는 가능하면 1~2페이지로 축소해 `samples/`에 포함합니다.

  ```bash
  python3 scripts/check_pdf_repository_policy.py
  ```

  `samples/**` 입력 fixture, `mydocs/**/assets` 검토 증적, 도구의 tiny test fixture처럼 역할이 다른
  PDF는 각 소유 경로를 유지합니다. 이 파일을 한컴 정본 오라클로 사용할 때만 `pdf/**` 규칙을
  적용합니다.

## 브랜치 규칙

이슈 작업 브랜치는 **`task/<이슈번호>-<영문 설명>`** 형식을 사용합니다.
예: `task/8153-handbook-raw100`. 설명은 소문자 영문·숫자와 하이픈으로 작성하고,
이슈 번호를 생략하거나 날짜로 대체하거나 임의 접두사를 사용하지 않습니다.
세부 적용 범위는 [브랜치 명명 규칙](mydocs/manual/codex/docs_and_git_workflow.md#branch-and-pr-rule)을 따릅니다.

외부 PR 단독 검토·체리픽은 `review/pr-<원 PR번호>-<설명>`, 다수 PR 통합은
`review/integration-<대표 이슈번호>-<설명>`을 사용합니다. 대표 이슈가 없는 통합은 이슈 번호 대신
`YYYYMMDD`를 사용합니다. 원 PR의 원격 head는 유지하며,
[체리픽 통합 브랜치 명명](mydocs/manual/codex/docs_and_git_workflow.md#외부-pr-검토와-체리픽-통합-브랜치-명명)을 따릅니다.

| 브랜치 | 용도 | 보호 규칙 |
|--------|------|----------|
| `main` | 릴리즈 (안정 버전) | PR 필수 + CI 통과 + 리뷰 1명 |
| `devel` | 개발 통합 (PR 대상) | CI 통과 필수 |

- 컨트리뷰터 PR → `devel`
- 릴리즈 시 `devel` → `main` + 태그

## 디버깅 가이드

렌더링 버그를 조사할 때 코드 수정 없이 사용할 수 있는 3종 도구:

```bash
# 1. 문단/표 식별 (디버그 오버레이)
cargo run --bin rhwp -- export-svg sample.hwp --debug-overlay

# 2. 페이지 배치 목록
cargo run --bin rhwp -- dump-pages sample.hwp -p 3

# 3. 특정 문단 상세 (ParaShape, LINE_SEG, 표 속성)
cargo run --bin rhwp -- dump sample.hwp -s 0 -p 45
```

디버그 오버레이는 문단/표에 라벨을 표시합니다:
- 문단: `s{섹션}:pi={인덱스} y={좌표}`
- 표: `s{섹션}:pi={인덱스} ci={컨트롤} {행}x{열} y={좌표}`

이 정보를 이슈에 첨부하면 버그 수정이 빨라집니다.

## 프로젝트 구조

```
src/
├── model/          ← 순수 데이터 구조 (의존성 없음)
├── parser/         ← HWP/HWPX 파일 → 모델 변환
├── document_core/  ← 편집 명령 + 조회 (CQRS)
├── renderer/       ← 레이아웃, 페이지네이션, SVG/Canvas
├── serializer/     ← 모델 → HWP 파일 저장
└── wasm_api.rs     ← WASM 바인딩

rhwp-studio/        ← 웹 에디터 (TypeScript + Vite)
```

의존성 방향: `model` ← `parser` ← `document_core` ← `renderer` ← `wasm_api`

## 코드 스타일

- Rust 변경은 [Rust 검증 절차](#rust-검증-worktree-준비와-실행)의 fmt·native/WASM32/workspace Clippy 통과 (경고 0건)
- `unwrap()` 최소화
- 모든 문서는 한국어로 작성
- **소스 포맷 분기**: HWP3/HWPX 등 원본 포맷에 따른 레이아웃 분기가 필요하면
  boolean 전달이나 포맷 이름 비교 대신 `Document::layout_profile()` 질의를
  사용합니다 (`mydocs/tech/parser_architecture.md` 의 "소스 출처와 레이아웃
  호환 정책" 참조). 새 판별이 필요하면 profile 질의를 추가하는 방식으로
  엽니다.

## 문서 작성 규칙

rhwp는 코드뿐 아니라 **작업 과정의 기록**도 프로젝트의 일부입니다(Hyper-Waterfall 방법론). PR에 문서를 포함하시는 경우 아래 규칙을 지켜주세요.

> **문서 거버넌스**: 절차의 권위는 canonical 문서에 단일 기록됩니다 — 진입점은
> [`mydocs/README.md`](mydocs/README.md)(문서 지도·manifest)이고, 이 문서의 표는 요약입니다.
> 충돌 시 canonical 문서가 우선합니다.
>
> **AI 도구를 쓰신다면**: 일부 도구는 저장소 루트의 [`AGENTS.md`](AGENTS.md)를 자동으로
> 읽을 수 있습니다. 그러나 외부 기여 PR의 제출 범위와 절차는 이 `CONTRIBUTING.md`가 우선합니다.
> `AGENTS.md`에 있는 메인터너 운영 절차를 따라 review 문서·오늘할일·병합 기록을 PR에 추가하지
> 마세요. 위 **메인터너 검토 기록과의 구분**을 따릅니다.

### 폴더 구조 (`mydocs/` 하위)

> 폴더 역할의 canonical 은 [`docs_and_git_workflow.md`](mydocs/manual/codex/docs_and_git_workflow.md) 의 Folder Roles 입니다. 아래 표는 기여자 관점 요약입니다.

| 폴더 | 용도 |
|------|------|
| `orders/` | 메인터너 전용 일일 운영 기록 (`yyyymmdd.md`만 허용, 외부 기여자 PR에서는 수정하지 않음) |
| `plans/` | 수행 계획서, 구현 계획서 |
| `working/` | 단계별 완료 보고서 (`_stage{N}.md`) |
| `report/` | 최종 결과보고서 (`_report.md`) **— 최종 보고서는 반드시 여기** |
| `feedback/` | 피드백, 코드 리뷰 의견 |
| `tech/` | 기술 조사·분석 (스펙 정오표, 라이브러리 발견 등) |
| `manual/` | 사용자/개발자 매뉴얼 |
| `troubleshootings/` | 트러블슈팅 (재발 방지용 해결 기록) |
| `pr/` | **PR 검토 기록** (메인테이너·collaborator가 관리, 외부 기여자는 작성 불필요) |

### 단계별 작업과 커밋 순서

작업은 **분석 → 코드 수정·검증 → 결과보고 → 커밋**을 한 회차로 반복합니다.

1. **분석**: 해당 단계의 변경 목적, 원인, 수정 범위와 검증 계획을 먼저 기록합니다. 분석 문서는 현재 작업 트리의 변경 사항으로 유지하며, 분석만 작성한 상태에서 해당 단계를 완료 처리하거나 별도로 커밋하지 않습니다.
2. **코드 수정·검증**: 기록한 분석을 바탕으로 코드를 수정하고 필요한 검증을 수행합니다. 실패하면 같은 회차에서 원인을 분석하고 보정·재검증합니다.
3. **결과보고**: 해당 단계 문서에 실제 변경 내용, 실행한 검증과 결과, 미실행 항목 및 잔여 문제를 기록합니다. 계획이나 이전 단계의 검증 결과를 현재 수정의 검증 완료로 표현하지 않습니다.
4. **커밋**: 해당 회차의 분석·코드 수정·검증 결과보고를 함께 커밋합니다. 잔여 문제가 있으면 해결된 것으로 표현하지 않고 명시합니다.
5. **다음 회차**: 커밋 이후 추가 분석이 필요하면 다음 단계 문서를 현재 작업 트리에 작성하고 같은 순서를 반복합니다. 다음 단계의 분석을 이전 단계 커밋에 미리 포함하지 않습니다.

`working/`의 `_stage{N}.md`는 작성 중에는 해당 회차의 분석과 진행 기록을 담고,
커밋 시에는 실제 결과를 포함한 단계별 보고서가 되어야 합니다. 작업지시자가 분석 문서만의
제출·커밋 등 별도 순서를 명시적으로 요청한 경우에는 그 지시를 따릅니다.

### 문서 메타데이터 (front matter)

`mydocs/manual/`, `mydocs/tech/`, `mydocs/troubleshootings/` 에 문서를 추가·수정할 때는
**front matter 4필드가 필수**입니다:

```markdown
---
kind: investigation        # canonical | guide | reference | investigation | decision | snapshot | memory
status: active             # active | historical | superseded
canonical: mydocs/manual/codex/docs_and_git_workflow.md   # 이 문서가 따르는 권위 문서 경로
last_verified: 2026-07-17  # 역할·canonical 관계를 마지막으로 확인한 날짜
---
```

로컬 검사 (CI 미실행 — 필요 시 실행):

```bash
python3 scripts/check_document_metadata.py   # front matter 4필드 검사
python3 scripts/check_markdown_links.py      # 상대 링크 검사
```

`plans/`, `working/`, `report/`, `orders/` 의 타스크 문서에는 front matter가 필요 없습니다.

### 파일명 규칙

타스크 관련 문서는 다음 형식을 따릅니다:

- 수행 계획서: `task_{milestone}_{이슈번호}.md` (예: `task_m100_235.md`)
- 구현 계획서: `task_{milestone}_{이슈번호}_impl.md`
- 단계별 보고서: `task_{milestone}_{이슈번호}_stage{N}.md` (`working/`)
- 최종 보고서: `task_{milestone}_{이슈번호}_report.md` (`report/`)

**주의 사항:**

- `task_` 접두어 고정 (`task_bug_`, `task_feat_` 등은 사용하지 않음)
- 마일스톤은 `m{숫자}` 형식 (예: `m100`). 생략·약식 금지
- 후속 수정: `_v2`, `_v3` 버전 접미어 사용 (`_fix`, `_hotfix` 금지)
- `orders/` 에는 `yyyymmdd.md` 외의 파일을 두지 않습니다. 이슈 상세 조사는 `troubleshootings/` 또는 `tech/` 로
- 최종 보고서(`_report.md`)는 반드시 `report/` 폴더에 위치 (`working/` 아님)

### 기여자가 작성해야 하는 문서 범위

기여자는 본인 작업 범위(내부 타스크 문서: `plans/`, `working/`, `report/`, `tech/`, `troubleshootings/` 등)만 작성합니다.
`orders/`는 병합 뒤 상태를 기록하는 메인터너 전용 운영 문서이므로, 외부 기여자 PR에서 만들거나 갱신하지
않습니다.

**`pr/` 폴더는 메인테이너와 collaborator가 PR을 검토한 기록을 남기는 전용 공간**이므로,
외부 기여자는 직접 작성할 필요가 없습니다. PR 생성으로 번호가 확정된 뒤 메인테이너나 collaborator가
`pr_{번호}_review.md`, `pr_{번호}_report.md` 등을 해당 PR branch의 후속 commit으로 생성합니다. 이 파일들은
나중에 **PR 처리 이력으로 공개**되므로, 본인 PR이 어떻게 검토되었는지 추적 가능합니다.

### 이 규칙이 애매하다면

애매한 상황이 있다면 PR 코멘트로 질문해주세요. 메인테이너가 안내드리고, 필요하면 이 문서를 보완합니다. (이 규칙 자체가 PR 리뷰 과정에서 지속적으로 다듬어지고 있습니다.)

## HWP 단위 참고

- 1 inch = 7,200 HWPUNIT
- 1 mm ≈ 283.465 HWPUNIT

## 소통

- **[Discussions](https://github.com/edwardkim/rhwp/discussions)** — 질문, 아이디어, 기술 토론
- **[Issues](https://github.com/edwardkim/rhwp/issues)** — 버그 리포트, 기능 요청

## Notice

본 제품은 한글과컴퓨터의 한글 문서 파일(.hwp) 공개 문서를 참고하여 개발하였습니다.

## License

이 프로젝트는 [MIT License](LICENSE)로 배포됩니다. 기여하신 코드도 동일한 라이선스가 적용됩니다.

## LLM/에이전트 보조 기여

이 저장소는 AI 에이전트도 기여 도구로 사용할 수 있다. Claude Code·Copilot·Cursor·Codex·
Gemini CLI·Windsurf·Cline은 도구별 지침 파일을 자동으로 읽을 수 있다. 다만 외부 기여자가
PR에 포함할 파일과 검증 범위는 이 문서가 정하며, 자동 로딩된 내부 지침은 메인터너의 접수·검토·
병합 운영을 외부 PR에 복제하라는 의미가 아니다.

| 도구 | 자동 로딩 파일 |
|---|---|
| Claude Code | `CLAUDE.md` → `AGENTS.md` (+ `.claude/skills/` 자동 발견 — 기여 절차는 `rhwp-contributor`) |
| Codex | `AGENTS.md` |
| GitHub Copilot | `.github/copilot-instructions.md` |
| Cursor | `.cursor/rules/rhwp.mdc` |
| Gemini CLI | `GEMINI.md` |
| Windsurf / Cline | `.windsurfrules` / `.clinerules` |
| AGENTS.md 표준 진영 — Codex·OpenCode·Jules·Amp·Zed·Devin·Antigravity·Grok Build·Kimi CLI·Pi 등 | `AGENTS.md` (도구 공통 표준) |
| 오케스트레이터(ADE) — Orca 등 워크트리 병렬 진영 | 자체 파일 없음 — 부리는 각 에이전트(Claude Code·Codex·OpenCode 등)의 파일이 그대로 적용 |
| AWS Kiro (Amazon Q 후계) | `.kiro/steering/` |
| Qwen Code | `QWEN.md` |
| Aider 계열(컨벤션 파일) | `CONVENTIONS.md` |
| Zed 계열(.rules) | `.rules` |
| Goose | `.goosehints` |
| Replit Agent | `replit.md` |
| RooCode / Kilo Code | `.roo/rules/` / `.kilocode/rules/` |
| JetBrains Junie | `.junie/guidelines.md` |
| Trae / Amazon Q(일몰 예정·Kiro 승계) / Augment / Continue | `.trae/rules/` · `.amazonq/rules/` · `.augment/rules/` · `.continue/rules/` |
| llms.txt 소비 도구 | `llms.txt` |

**모델이 무엇이든 같은 길** — DeepSeek·GLM·Llama·Qwen·MiMo·MiniMax 등 어떤 모델(무료 모델 포함)을
쓰든, 그 모델을 부리는 위 CLI/IDE 가 이 파일들을 자동으로 읽으므로 결국 같은 규약에 도착한다.
저장소 파일을 읽지 않는 도구(영상·미디어 생성형 등)는 이 표의 범위 밖이다.

에이전트 보조로 작업했다면 사용한 도구, 재현 명령, 테스트 결과를 PR 본문에 간단히 적어주세요.
메인터너 운영용 capsule·review archive·오늘할일 파일은 첨부 대상이 아닙니다.
