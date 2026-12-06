# PR #9655 검토 — 서로 다른 쪽의 개체 묶기

## 최종 판정

**메인터너 보정 후 수용 가능 — 서로 다른 쪽 개체의 묶기 방지 범위의 로컬 검증 완료.** 같은 쪽의 그림과 일반 도형은 묶어 저장할 수 있다. 쪽을 확인할 수 없는 차트가 포함된 요청은 문서 보존을 위해 거절한다. 수용 PR #9672의 CI와 셀프 리뷰를 완료하고 일반 병합했다.

## 접수와 기준

| 항목 | 확인값 |
| --- | --- |
| 원 PR·기여자 | [#9655](https://github.com/edwardkim/rhwp/pull/9655) · turbobit |
| 원 커밋·리뷰어 | `848da684cde71a18062d4245165ea91ec61a4008` · `edwardkim` 리뷰 요청 지정 확인 |
| 검토 기준 | 최신 `upstream/devel` `0a9750ae810a9c552e20759e5cbb774016ad4b33` |
| 최신 기준 병합 | 단독 트리 `793e4a5df7ad7d173c0d8339bf0d3bbbae68dd5e`. #9657까지 이어 붙인 진단 후보 `63cd22adc7ce8a8aa45e5c0013622f3f632c0f1a` |
| 연결 이슈 | PR 본문에 종료 대상 없음 |
| 원 커밋 CI | [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46353637529) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46353637451) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/46353637437) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/46353637560) · [정책 검사](https://github.com/edwardkim/rhwp/actions/runs/46364209213) 성공 |

## 원 커밋 검증

검토 당시 기준과의 단독·누적 병합 시뮬레이션과 `git diff --check`를 통과했다. Rust 1.93.1의 최소 글꼴 환경에서 누적 후보의 집중 검사 2건을 통과했다. 사각형·직선의 서로 다른 쪽 요청은 선택 순서와 관계없이 거절하고, 2쪽에서 정상 묶은 사각형·직선은 HWP와 HWPX를 각각 두 차례 저장·재열기해 같은 쪽에 남았다.

독립 진단은 두 쪽짜리 합성 HWP를 만든 뒤 저장하고 다시 읽어 실행했다. 편집기의 개체 위치 조회 결과는 2쪽 그림을 `type: image, missing: true`로 알린다. 1쪽 사각형과 이 그림을 `group_shapes_native`에 넘기면 두 선택 순서 모두 성공을 반환했다. 그림은 2쪽의 개체 목록에서 빠졌고 저장된 HWP 바이트도 바뀌었다. 2쪽의 차트를 사용한 진단에서는 차트 표시가 1쪽으로 이동했다. 두 진단의 입력은 로컬 공개 편집 API와 문서 모델로 만들었다. 로컬 기록은 `output/pr-review/turbobit-20261130/`의 `cumulative-focused.log`, `group_missing_picture.log`, `group_placeholder_chart.log`다.

## 보완 경계

[묶기 명령](../../../src/document_core/commands/object_ops/shape.rs)은 그림과 도형을 받지만, 쪽 번호 조회는 일부 렌더 노드만 인식하고 `flatten()`으로 쪽을 찾지 못한 대상을 버린다. 이미지 미지정 그림의 대체 노드는 기존에 선택에 필요한 원본 개체 주소를 갖는다. 이미 있는 주소로 쪽을 비교하고, 쪽을 확정할 수 없는 대상은 어떤 개체도 수정하기 전에 처리해야 한다. 서로 다른 쪽에서 거절했을 때 저장 바이트와 양쪽 배치가 보존되는지, 같은 쪽에서 유효하게 묶을 수 있는 대상은 저장·재열기 뒤에도 남는지 확인한다.

변경은 기존 쪽 배치의 소비와 편집 명령의 입력 검사에 있다. 렌더러와 저장기가 바뀌지 않았으므로 독립 Print 및 전쪽 시각 검증 항목은 비해당이다. 전체 Rust 회귀와 lint는 원 커밋의 GitHub CI 결과를 사용했다. 보정은 적용하지 않았다.

## 메인테이너 보완과 재검증

수정 커밋은 `63d55a9d2b`이며 원 기여 커밋 `848da684cd`를 조상으로 보존했다. #9657은 이 후보와 독립적인 PR이다. 별도 worktree에서 `devel`의 최신 의존성을 포함한 코드 `04ee9e2ef7`를 검증했다.

- 기존 배치 트리의 문서 경로를 사용해 묶기 대상과 본문 개체의 주소를 대조한다. 표·글상자·묶음 내부 주소와 머리말·꼬리말·바탕쪽의 주소는 본문 선택에 사용하지 않는다.
- 이미지 미지정 그림은 대체 노드에 이미 들어 있는 원본 그림 주소로 실제 쪽과 외곽을 확인한다. 모든 대상의 실제 쪽이 한 쪽으로 확정된 경우에만 기존 묶기 기하 계산에 전달한다.
- 수정 전 같은 쪽에 있는 사각형과 legacy 차트를 묶은 결과를 HWP로 저장해 다시 열면 묶음이 차트 하나로 파싱돼 사각형이 남지 않았다. 이 차트는 본문 개체 주소를 배치 노드에 제공하지 않으므로 쪽을 확정할 수 없다는 오류를 내고 원본을 보존한다.
- 회귀는 공개 편집 명령이 만든 두 쪽 문서와 HWP 재열기 입력을 사용한다. 수정 전 집중 검사 5건 중 2건이 실패했다. 이미지 미지정 그림·차트의 다른 쪽 묶기가 성공을 반환했고, 같은 쪽 차트가 섞인 묶기도 거절하지 않았다. 수정 뒤 집중 검사 5건이 통과했다. 실제 `rhwp edit group-shapes`도 다른 쪽의 그림이 포함된 HWP에서 오류와 종료 코드 1을 반환했고, 입력의 SHA-256이 같았으며 출력 파일을 만들지 않았다. 로그는 `output/pr-review/turbobit-20261130/`의 `maintainer-focused.log`와 `maintainer-cli.log`다.

렌더 트리·페이지 배치·저장 형식을 생산하는 코드는 보완에 포함되지 않았다. CLI 사용 설명에도 실제 쪽의 확인과 거절 조건을 반영했다.

최소 글꼴 환경의 전체 `release-test` nextest는 14,334건 통과, 검사 설정에 따라 45건 제외였다. 첫 실행에서 검토 worktree의 sparse checkout에 기존 표본이 빠져 35건이 파일 읽기 오류를 냈다. 해당 저장소 자료를 모두 checkout한 뒤 같은 소스로 전체 검사를 다시 실행해 그 35건도 통과했다. `maintainer-full-first-run.log`와 `maintainer-full-0a9750ae.log`에 기록했다.

검증 중 [#9665](https://github.com/edwardkim/rhwp/pull/9665)와 그 기록 [#9669](https://github.com/edwardkim/rhwp/pull/9669)가 병합돼 `devel`이 `cf99980861e1e9453b3b9f1a4e6735e28edf1be0`로 이동했다. 새 기준에는 ZIP과 CRC 등 의존성 변경이 있다. 충돌 없이 반영한 후보 `04ee9e2ef7a326b66a811e52093918989465219e`에서 전체 회귀와 필수 검사를 다시 완료했다. 이전 기준에서 실행 중이던 Clippy는 중단했다.

최신 의존성을 포함해 다시 빌드한 라이브러리에서도 집중 회귀 5건을 통과했다. 이미지 미지정 그림의 같은 쪽 묶음을 HWPX로 저장·재열기한 추가 진단도 통과했다. `maintainer-focused.log`와 `maintainer-missing-picture-hwpx.log`에 기록했다.

최신 후보의 nextest도 14,334건 통과, 45건 제외였다. 정식 suite 안의 집중 회귀도 5건 모두 통과했다. 후보의 새 CLI로 선택 순서를 바꿔 다른 쪽 묶기를 요청했을 때도 종료 코드 1, 원본 HWP SHA-256 일치, 출력 파일 미생성을 확인했다. 로그는 `maintainer-full.log`와 `maintainer-cli-current.log`다.

포맷, 테스트 manifest, 네이티브 Clippy, WASM32 Clippy, 워크스페이스 빌드 및 전체 대상 Clippy가 모두 통과했다. 검증 당시 최신 `devel`과의 병합 트리를 다시 확인했다. 묶기 요청은 기존 배치를 소비하므로 별도 렌더러·시각 검증 항목은 비해당이다.

## 수용 PR #9672 병합

- 제출 커밋 `4890131e9627472bdfab1e00070339d6abcc37b2`에서 Build & Test, lint, CodeQL Rust, Adapter, Proptest와 최종 정책 감사가 성공했다. [수용 PR](https://github.com/edwardkim/rhwp/pull/9672) · [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46381986892/job/141736986008) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/46381986867) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/46381986722) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/46381986699) · [정책 감사](https://github.com/edwardkim/rhwp/actions/runs/46386213109)
- 병합 직전 `devel` `cf99980861e1e9453b3b9f1a4e6735e28edf1be0`과 병합을 시뮬레이션했다. 충돌이 없고 결과 tree가 제출 tree와 같았다. `edwardkim`의 셀프 리뷰를 같은 커밋에 남긴 뒤 merge commit `3dd8457ae794e4cdc5eb41aeca4ddca37595b2eb`로 병합했다. [병합 커밋](https://github.com/edwardkim/rhwp/commit/3dd8457ae794e4cdc5eb41aeca4ddca37595b2eb)
- 원 PR #9655는 GitHub에서 `MERGED`로 확인했다. 원 기여 커밋 `848da684cde71a18062d4245165ea91ec61a4008`이 `devel`에 포함됐고 fork 브랜치도 같은 SHA로 확인됐다. 원 PR과 수용 PR에 종료 연결 이슈가 없다. [원 PR](https://github.com/edwardkim/rhwp/pull/9655)
- 병합 후 nextest 실행 시간 자료가 `ci-metrics/nextest-target-durations`의 `ed41862eaea03695e432044d248cabe36bd1151d`에 게시됐다. [실행 시간 갱신](https://github.com/edwardkim/rhwp/actions/runs/46386433741)

## Merge 후 contributor PR comment 계획

검토 기록을 `devel`에 반영한 뒤 원 PR에 첫 기여에 대한 감사, 수용 PR과 병합 SHA, 이미지 미지정 그림과 차트의 처리 근거 및 실제 로컬·GitHub 검증을 남긴다. 검토는 합성 HWP/HWPX의 편집·저장 계약을 검사했으며 시각 비교에는 의존하지 않았다.
