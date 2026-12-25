# #3587 Stage 24 — 선택적 Gym 연구노트 시뮬레이션

- 승인: D3 완료 후 메인테이너의 “시작합니다.” 지시.
- 시작 기준: `74f2415c8`, 제품/테스트 기준 `9acd8d54f`.
- 역할: 메인테이너 감사 모드. 에이전트의 미지 과제 탐색 능력 점수로 사용하지 않는다.
- 범위: 공개 `samples/rnote/labnote-001.hwp`와 그 rhwp 파생 HWPX에서 기존 CLI
  제품 API로 내용 채우기 → 표 3개 묶음 두 번 복사 → 복사본별 채우기 → 저장·재열기.
  입력 파일, 앞뒤 문단 구조·용지 설정, 지정 셀 내용과 표 수를 확인한다.
- Gym `score_task`와 기존 check만 소비하는 조사용 시나리오다. 공개 pack/채점기/기준풀이,
  제품 코드, CI/배포 의존성은 변경하지 않는다. 전수 벤치마크나 리더보드 등록이 아니다.
- 양성 결과와 무편집 입력/복사만 수행/마지막 채우기 생략의 음성 결과를 분리한다.
  한컴 시각 판정은 별도이며 자체 직렬화/채점 성공으로 대체하지 않는다.
- `output/3587/gym-stage24-r3/`에 최종 증적·HWP/HWPX를 보존한다.
  기존 제출물과 review worktree를 건드리지 않는다. 외부 push/PR/댓글은 범위 밖이다.

## 결과

**단일 시나리오 자동 실행 완료, 메인테이너의 HWP/HWPX 한컴 정상 판정 완료.**
알려진 별도 Studio 이슈 #7065/#7084/#7090은 수정하지 않았다.

1. 원형 문단 pi=12의 제목 표(컨트롤 0, 셀 1)와 본문 표(컨트롤 1, 셀 5)에 실험 1 기록을 채움.
2. 같은 문단의 표 3개 묶음을 두 번 복사하여 pi=13/14로 삽입.
3. 복사본의 제목/본문을 실험 2/3의 서로 다른 기록으로 교체.
4. 각 호출은 대상 SHA precondition, dry-run 무출력, preview/apply 결과 일치를 확인.
5. HWP와 파생 HWPX를 각각 저장한 뒤 Gym의 기존 `score_task`가 실제 CLI로 다시 열어 채점.

| 검사 | HWP | 파생 HWPX |
| --- | --- | --- |
| Gym 양성 검사: 표 수, 3건 제목/본문, 앞쪽 원본 표 6개 | 13/13 PASS | 13/13 PASS |
| 무편집 입력 제출 | 거부 | 거부 |
| 첫 기록만 채우고 복사 생략 | 거부 | 거부 |
| 복사 후 마지막 개별 채우기 생략 | 거부 | 거부 |
| 앞쪽 12개 문단 구조, 용지 설정 | PASS | PASS |
| 전체 표 수 / 고유 표 ID | 15/15 | 15/15 |
| 원본 파일 SHA 불변 | PASS | PASS |

마지막 채우기 생략은 표가 15개 있어도 실험 2/3의 제목·본문 4칸이 달라 거부된다.
단순 파일 존재/표 개수만으로 성공시키지 않았다. 무편집/복사 생략은 표가 9개여서
부재 복사본 주소에 `path-eval: IndexError`도 나온다. 이는 예상한 구조 누락이며,
표 수·존재하는 셀의 내용 불일치도 함께 확인했다. 다른 도구 오류는 허용하지 않는다.

### 구조 비교의 정확한 범위

양 형식의 저장본을 같은 공개 `export-hwpx` 경로로 다시 열어 section0 XML을 비교했다.
문단/자식 트리, 텍스트, 서식 참조와 속성을 비교하되 재부여되는 `id`/`instid`와 저장 줄 캐시
`linesegarray`만 비교에서 제외했다. 표 ID 중복 여부는 따로 검사했다.
이는 원시 HWP 바이트 또는 모든 컨트롤 ID의 독립 검증이 아니다.

**이 원본은 본문 문단 13개이고 pi=12가 마지막이다. 삽입 뒤 기존 문단은 0개다.**
따라서 후행 부분 비교는 빈 목록 동일성일 뿐, 실제 후행 문단 보존 사례를 새로 검증한 것은 아니다.
실행 중 “앞뒤 문단 보존”이라고 요약한 표현은 이 제한으로 정정한다. 앞쪽은 실물 12개를 비교했다.
실제 후행 문단이 있는 계약은 이전 B/D 검증 근거를 재사용하며 이 Gym 점수로 대신하지 않는다.
파생 HWPX 및 재열기 결과는 독립 한컴 정답지가 아니다.

## 재현 및 신원

[당시 실행한 검사](https://github.com/edwardkim/rhwp/blob/dd02c9d02b92115294c81d1a57dc735cced24d2e/mydocs/tech/investigations/issue-3587/probes/gym-labnote.py)는 Gym 종료 전 버전이다.

```bash
python3 mydocs/tech/investigations/issue-3587/probes/gym-labnote.py \
  target/pr-review/release-test/rhwp output/3587/gym-stage24-r3
```

새 output 경로를 지정해야 하며 기존 폴더는 거부한다. `python -O`는 허용하지 않는다.
본 조사용 소비자는 제품·Gym 코드 수정 없이 실행한다. root에서 실행하며 공개 pack 등록,
기준풀이 생성, 전수 세 축 감사, HTML seal, 리더보드 등록은 하지 않는다.
`gym/submissions/`나 기존 review worktree를 수정하지 않았다.

- source HEAD: `74f2415c817c9e3970962034195f6578eb1ec649` (제품 기준은 D3와 동일).
- 실행 바이너리 SHA: `97714d3147ddcc1117a445fa20473bc478916aa7491a9362bdff8fd23844f7f0`.
- 조사 스크립트 SHA: `8937e9d50dd6978037209366a24243d2f2855d723a67a51e53dadd0ea563b33c`.
- source/runner/checker/환경 지문: `identity.json`. 생성 명령 20개의 종료/시간/stdout/stderr는
  `command-*.json`, 단계 계획·저널은 각 형식의 `LN01/`에 보존했다.
- Gym 실제 관측은 `<형식>/positive.json` 및 각 음성 폴더 `score.json`, 구조 원자료는
  `<형식>/structure.json`, 요약은 `result.json`이다. 자동 명령 수 20은 Gym 내부 재독 호출을 제외한 수다.
- 기존 Gym runner 계약: `python3 -m unittest scripts.tests.test_gym_score
  scripts.tests.test_gym_score_runner` — **177 PASS**.
- 구조 감사: `python3 gym/tools/audit.py --json` — `ok=true`, `issueCount=0`, `toolFailed=false`.
- `git diff --check` PASS. Rust/제품/테스트/Gym 채점 소스는 바꾸지 않았으므로 D3 전체 Rust 검증을
  같은 코드에 다시 수행하지 않았다.

첫 실행은 제가 구성한 `cell_text_eq`의 `path: tables` 누락으로 채점 경로 오류였다.
두 번째는 표 부재 음성 대조의 IndexError까지 도구 장애로 취급한 조사 실행기 오류였다.
각 원자료는 `gym-stage24/`, `gym-stage24-r2/`에 남기고, 수정 후 새 폴더 r3에서 양 형식 전체를
재실행했다. 제품 결함이나 검증 성공으로 잘못 분류하지 않으며 기대 셀 값은 바꾸지 않았다.

## 메인테이너 확인 파일

- HWP: `output/3587/gym-stage24-r3/hwp/LN01/labnote-filled.hwp`
  (`ed63c8da2595d7f205be32eaf534e200f58969b490dda601ff831925ddc883f4`).
- HWPX: `output/3587/gym-stage24-r3/hwpx/LN01/labnote-filled.hwpx`
  (`9cd132770cf3b9ffda967e0e7510ed7dd04c78e0404627f6fdb16ed43375abf8`).

원본 개요 페이지 뒤에 실험 1/2/3의 제목 및 온도 21/22/23도 기록이 각각 나오는지,
표 3개 묶음의 배치와 정상 열림을 한컴에서 확인 요청한다. 자동 채점은 시각 성공을 선언하지 않는다.
시각 판정 이후 #3587 전체 최종 보고·PR 준비로 이어간다. 원격 작업은 수행하지 않았다.

### 메인테이너 최종 판정

메인테이너가 위 두 생성물에 대해 **“한컴에디터에서 모두 정상 판정입니다.”**라고 확인했다.
앞 절의 확인 요청은 이 판정으로 해소되었다. 파일 SHA는 위 기록과 일치함을 재확인했다.
따라서 Stage 24의 연구노트 채우기·복사 시뮬레이션은 자동 검증과 한컴 정상 판정을 모두 마쳤다.

이 판정은 명시된 HWP/HWPX 생성물에 한정한다. 모든 템플릿·다른 용지 조건의 조판 보증,
Gym 전수 벤치마크 완료, 별도 Studio 이슈 #7065/#7084/#7090의 해결로 확대하지 않는다.
다음 절차는 #3587 최종 결과보고서 작성과 PR 제출 준비다. 원격 push·PR 생성·병합은 수행하지 않았다.
