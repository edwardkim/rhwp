# PR #11375 셀프 리뷰 — Windows Chrome CDP 연결과 Lighthouse 임시 프로필

## 최종 판정

**승인.** Windows Chrome에서 CDP 연결과 편집 동작을 확인했다. Git은 Windows 경로가
폴더 이름에 포함된 Lighthouse 프로필도 제외한다. 검토 기록을 추가한 최종 커밋의 필수 검사,
정책 판정과 최신 `devel` 병합 가능 여부를 확인한 뒤 일반 병합한다.

## 접수 정보

- [PR #11375](https://github.com/edwardkim/rhwp/pull/11375)는 `edwardkim`이 `devel`로 제출했다.
  제출·검토 커밋은 `4512ad84d566605515928f83da9c51dbe35c80c3`,
  기준은 `72afb8b66c5ecf7c65b0da8a0b70229a7d619dfb`다.
- 2027-01-02 23:58 KST 제출 직전 열린 PR 45건 중 같은 계정의 PR은 0건이었다.
  `git merge-tree --write-tree`는 종료 코드 0으로 `e5d6af6283efc2828d4eea598668c6ccedaa944b`를
  반환했다. 제출 커밋의 트리와 같았다.
- [본인 PR 절차](../../manual/pr_review/collaborator_self_merge.md)에 따라 별도 리뷰어 없이
  [접수](../../manual/pr_review/intake_and_review.md)와 [로컬 검증](../../manual/pr_review/local_validation.md)을
  마쳤다. #11352, #11361, #11365, #11307은 관련 작업으로 참조한다.

## 변경과 검토 범위

[에이전트 지침](../../../AGENTS.md)에서 [CDP 가이드](../../manual/e2e-cdp.md)로 연결했다.
Windows에서 전용 프로필을 사용하고 WSL2에서 `curl.exe`로 연결을 확인한 뒤
`WSLENV`로 두 주소를 `node.exe`에 전달한다. 화면 확인과 headless 실행, 개발 서버(7700)와
Lighthouse 측정용 배포 서버(7701)를 구분했다.

**조판 원칙 준수 검토**에서 변경 범위를 확인했다. Git 제외 규칙과 Markdown 문서만 바뀌었다.
문서 읽기·조판·저장·렌더링 경로와 검사 실행 코드는 그대로여서 별도 Visual Sweep은 적용하지 않았다.

## 검증 입력과 결과

| 검증 | 결과 |
| --- | --- |
| Git 제외 규칙 | 임시 저장소에서 `git check-ignore`와 `git add --all`을 대조했다. Windows 경로형 프로필 3개는 스테이징 3개에서 0개로 줄었다. 일반 프로필 2개는 계속 제외됐고 설정 파일 등 대조군 7개는 모두 추가됐다. |
| 호스트 연결 | Chrome 159.0.8154.113에서 Windows의 `curl.exe`가 디버깅 주소를 확인했고 Linux의 `curl`은 같은 주소에서 시간 초과됐다. Windows용 Node.js 26.12.1로 연결하고 기존 탭 1개를 보존했다. |
| 편집·조판·글꼴 | Windows host와 Linux headless에서 각각 편집 49개 통과·실패 0개·이미지 삽입 1개 생략, 인라인 표 18개 통과. Windows에서 KoPub바탕체 Light 검사 9개 통과. |
| Studio | CI와 같은 Node.js 22.18.0에서 기본 설정과 `tsconfig.ci-unit.json`의 타입 검사, `npm test` 3,194개가 통과했다. Node.js 26.15.1은 일부 자식 프로세스의 `--experimental-transform-types` 옵션을 거부했다. |
| 문서 | 공백 검사와 실제 병합 트리 문서 7개의 내부 링크 117개, 새 앵커 13개, Bash 블록 13개를 확인했다. 변경 매뉴얼 5개의 메타데이터는 정상이다. `mydocs/tech` 기존 60개 파일의 오류 240건은 기준과 동일하다. |
| E2E 목록 | [목록](../../../rhwp-studio/e2e/MANIFEST.md)에 기존 PDF 분리 모듈 검사 한 행을 추가한 뒤 `python3 scripts/check_e2e_manifest.py`에서 273개가 일치했다. |

**검증 입력 커밋 확인**을 위해 PDF 가져오기 테스트의 [1쪽 입력](../../../pdf/lseg-06-multisize-2022.pdf)을
제출 커밋과 실행 복사본에서 대조했다. 두 파일은 34,811바이트이고 SHA-256은
`480d89e7fb8424d0a33093fe83d77cafa722ecc507b5d5198e2ecefc93864e9b`로 같았다.
편집과 표 조판은 새 문서에서 실행했다.

## 시각 증적과 남은 차이

- [편집 검사 16번](https://github.com/edwardkim/rhwp/blob/4512ad84d566605515928f83da9c51dbe35c80c3/rhwp-studio/e2e/edit-pipeline.test.mjs#L698)은
  `insertPicture`의 네 번째 인자인 셀 경로를 빠뜨려 두 모드 모두 건너뛰었다.
  임시 복사본에 본문 경로 `'[]'`를 넣은 Linux 대조 실행은 52개가 통과했다. 이 변경은 제출하지 않았다.
- PDF 분리 모듈 검사는 기존 7700 서버에서 `supportsPdfImport` 호출 중 초기화 오류가 났다.
  별도로 시작한 Vite 서버에서 같은 스크립트로 10개 검사를 통과했다.
- [자동 비교](https://github.com/edwardkim/rhwp/pull/11375#issuecomment-8310029097)에서 직접 PDF와 Canvas가
  각각 3쪽 모두 통과했다.

## CI와 병합 조건

제출 커밋의 [CI](https://github.com/edwardkim/rhwp/actions/runs/53314054914),
[CodeQL](https://github.com/edwardkim/rhwp/actions/runs/53314054832),
[렌더링 비교](https://github.com/edwardkim/rhwp/actions/runs/53314054854),
[Adapter](https://github.com/edwardkim/rhwp/actions/runs/53314055037),
[Proptest](https://github.com/edwardkim/rhwp/actions/runs/53314054916),
[정책 검사](https://github.com/edwardkim/rhwp/actions/runs/53314055041)가 성공했다.
2027-01-03 00:26 KST에 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/53314054914/job/165116829491)와
`CI Impact Policy` 성공, 상태 검사 33개 성공·7개 조건부 생략, 병합 가능 상태를 두 차례 확인했다.
문서 추가 후 [검사 재사용 여부](../../manual/pr_review/review_only_fast_pass.md)를 새 커밋에서 확인한다.
본인 PR로 외부 기여자에게 별도로 요청할 사항은 없다.
