# PR #10328 리뷰 — 표의 마지막 줄에서 아래 방향키 이동

## 최종 판정

**승인.** 본문 뒤에 글이 있으면 그 줄로 이동하며, 표가 문서의 마지막 개체이면 마지막 칸의 캐럿을 유지합니다. 다음 표 진입 열과 표 첫 줄에서 위 방향키를 누르는 기존 규칙은 원 PR이 명시한 검토 범위에 따릅니다.

[원 PR](https://github.com/edwardkim/rhwp/pull/10328) · [관련 이슈 #9748](https://github.com/edwardkim/rhwp/issues/9748)

## 접수와 적용

- 작성자 `anthem82`, 원 head `4827f9f541d9957450b63498dce336f577e953b4`
- 최신 `devel` `a3a1f0e1527ca49c14a111a7f8e70061f14a9e29` 위의 첫 번째 체리픽 `3a11beabbb564ade64fdd6981bc3799c34af239d`
- 브라우저 검증 코드 `9e825952a01db7ba7ad6f612488cf313e68009e3`. 각 브라우저의 패키지 SHA와 실제 HTTP 응답 바이트가 일치하는지 확인한 뒤 문서 초기화 완료를 기다렸습니다.

## 검증

| 견본 | `devel`에서 클릭 후 ↓ | 최종 후보에서 클릭 후 ↓ | 평면 API 검증 |
| --- | --- | --- | --- |
| `down_flow_text.hwpx` | 마지막 줄의 왼쪽 칸에 머묾 | 뒤 본문 첫 줄로 이동 | 기준·후보 모두 뒤 본문으로 이동 |
| `down_flow_end.hwpx` | 마지막 줄의 왼쪽 칸에 머묾 | 같은 칸과 문자 위치 유지 | 기준에서 구역 처음으로 이동, 후보는 같은 칸 유지 |
| `down_tac_end.hwpx` | 마지막 줄의 왼쪽 칸에 머묾 | 같은 칸과 문자 위치 유지 | 기준에서 구역 처음으로 이동, 후보는 같은 칸 유지 |

같은 Chrome에서 마우스로 `t21`을 클릭하고 실제 ↓ 키를 보냈습니다. 별도의 평면 API 조회는 키보드로 진입해 칸 경로가 없는 상태의 경계를 확인합니다. 원 PR의 중첩 칸과 저장·재열기 검사는 `issue_9748_table_down_exit`로 확인합니다. 이 변경은 이미 배치된 표의 커서 이동에 적용됩니다.

[기준 조회·키 입력 결과](../assets/integration_10298_10330_duration/10328/base.json) · [후보 조회·키 입력 결과](../assets/integration_10298_10330_duration/10328/candidate.json) · [문서 끝 표 캐럿](../assets/integration_10298_10330_duration/10328/candidate-flow_end-after.png) · [문서 끝 인라인 표 캐럿](../assets/integration_10298_10330_duration/10328/candidate-tac_end-after.png)

| 기준 · 마지막 칸에 남은 캐럿 | 후보 · 뒤 본문으로 이동한 캐럿 |
| --- | --- |
| ![기준 끝 칸](../assets/integration_10298_10330_duration/10328/base-flow-text-after.png) | ![후보 뒤 본문](../assets/integration_10298_10330_duration/10328/candidate-flow_text-after.png) |

리베이스 후 테스트 head는 `9935f4852205554d26598afbb4aea09adc7e5869`입니다. [증적 재사용 확인](../assets/integration_10298_10330_duration/final-rebase-identity.json)

## Merge 후 contributor PR comment 계획

검토 당시 head를 재조회한 뒤 표 마지막 칸에서 본문 진입과 문서 끝에서의 캐럿 보존을 게시합니다. 실제 Studio 화면 전후 증적과 키 입력 결과를 병합 SHA 고정 URL로 이어서 표시합니다. `--body-file`로 게시한 뒤 API에서 본문을 재확인합니다.

- `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10298_10330_duration/10328/base-flow-text-after.png`
- `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_10298_10330_duration/10328/candidate-flow_text-after.png`
