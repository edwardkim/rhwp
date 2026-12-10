# PR #10164 검토

**메인테이너 보정 후 수용.** [수용 PR #10164](https://github.com/edwardkim/rhwp/pull/10164)의 코드 후보는 `374b0e3d37ba89c1d6163bbdb1e07f4340806785`이다. 기준 `devel`은 `a1a37d0ad725e53f2ee7827011115d88de57b195`이며 두 원 커밋을 조상으로 보존했다.

| 원 PR | 검토한 제출 커밋 | 반영 범위 |
| --- | --- | --- |
| [#10143](https://github.com/edwardkim/rhwp/pull/10143) | `a6a1cdbd7d5639be4d7655e4437507017b8e425f` | 수식 프레임 결과 캐시와 너비 기준 키. `374b0e3d37`에서 회귀의 전쪽 검증 근거를 보완했다. |
| [#10144](https://github.com/edwardkim/rhwp/pull/10144) | `1197a58c12d61af921ef8926b77dcdd5ae97ee4b` | Native IME 조합 미리보기의 증분 갱신과 스냅샷 공유. 메인테이너 커밋 `e3d661f947`과 `b3379baa04`에서 취소·빈 미리보기 복원과 회귀를 보완했다. |

## 성능과 회귀

- 383쪽 편람 HWP에서 한 음절 조합 중앙값은 직접 API 813.5→13.7ms, 원자 API 837.3→10.8ms였다. 입력 6자, 캐럿, Undo/Redo, HWP·HWPX 두 차례 저장·재열기를 확인했다. 취소는 기준 스냅샷을 복원하며 편람에서 직접 취소 500.8ms, 원자 취소 670.6ms였다.
- 수식 원본 2쪽에서 직접 취소·빈 미리보기·원자 Continue로 미리보기를 지운 경우, 원 PR의 스크린 비교에서 변경된 1,803픽셀이 보완 후 세 경로 모두 0픽셀이 됐다. [취소 전후 대조](../assets/pr10164-edit-performance/ime-cancel-p002-review.png)
- 전체 Rust 회귀 14,873건, Native Skia 라이브러리 4,036건과 공식 Native CI 통합 모듈 21개, Native 편집 집중 35건·수식 캐시 집중 1건·최소 글꼴 preflight 1건을 통과했다. Native·WASM·workspace Clippy, workspace 빌드와 suite 정책 검사를 통과했다.
- 수식 대조군 5개 문서 84쪽의 Native·최적화 브라우저 WASM 점수·PNG가 기준과 같았다. 보호 24개 문서의 두 경로 5,264행에서도 하락·누락·픽셀 변화는 0건이었다. 수치를 보조 근거로 사용하고 실제 줄·수식과 배치를 확대 판독했다. [시각 증거와 전쪽 TSV](../assets/pr10164-edit-performance/README.md)

## 기존 차이와 후속 요청

메인테이너는 2026년 12월 10일 `devel`과 동일하게 재현된 기존 차이를 별도 후속 작업으로 남기고 두 성능 개선을 병합하기로 결정했다. 첫 보호 실행의 정본 미달 621행은 전부 기준과 후보가 같은 행이었다. 농업직업교육 보고서는 지정 대체 글꼴로 재검증해 1,218행이 양쪽에서 같고, 그 공급의 정본 미달은 Native 40행·WASM 9행이었다. 정본 및 글꼴 매니페스트 변경은 포함하지 않았다.

- [#10143](https://github.com/edwardkim/rhwp/pull/10143)에 9월 교육 HWP 7·21·22쪽의 줄바꿈·수식 뒤 기준선, 10월 교육 HWPX WASM 11쪽, `exam_kor.hwp` 17쪽의 옛한글 겹침을 같은 독립 Print로 확인해 별도 개선을 검토해 달라고 요청한다.
- [#10144](https://github.com/edwardkim/rhwp/pull/10144)에 383쪽 편람의 취소와 Undo/Redo 복원 비용을 후속으로 프로파일링해 달라고 요청한다. 후속 최적화의 확인 기준은 스크린·줄 배치 원상복구, 확정·저장 내용, 캐럿과 편집 이력 보존이다.
- Studio 점진 조판은 [#10041](https://github.com/edwardkim/rhwp/issues/10041)에서 추적한다. 연결된 상위 이슈 [#536](https://github.com/edwardkim/rhwp/issues/536)·[#8701](https://github.com/edwardkim/rhwp/issues/8701)도 진행 중이다.

## GitHub 검증

코드 커밋의 CI 회귀 A–E, Native Skia와 lint, Build & Test, Render Diff, CodeQL, Adapter inter-diff, Proptest roundtrip이 통과했다. 최종 정책 감사가 같은 코드 커밋에 성공을 게시했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/48493527742/job/148986628385) · [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/48493527617) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/48493527719) · [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/48498527202)

이 기록의 커밋에서 필수 검사와 최신 `devel` 병합 트리를 확인한 뒤 일반 병합한다. 통합 병합 커밋을 기준으로 원 PR별 기여 반영과 종료 상태를 확인하고 위 후속 요청을 게시한다.
