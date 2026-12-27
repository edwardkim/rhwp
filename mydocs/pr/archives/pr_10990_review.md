# PR #10990 셀프 리뷰 — Rust 라이브러리와 제품 CLI의 패키지 분리 설계

## 최종 판정

**승인.** 세 실행 파일을 묶는 A안의 선택 근거와 이관 순서를 확인했다. 실제 이관 전에 기존 설치 명령의 버전 고정 안내와 테스트 경로 전환이 필요하다. 이 기록을 포함한 최종 커밋의 CI와 정책 감사, 최신 `devel` 병합 결과를 확인한 뒤 병합한다.

## 접수 정보

| 항목 | 검토 시점의 값 |
| --- | --- |
| PR과 담당 | [#10990](https://github.com/edwardkim/rhwp/pull/10990), `edwardkim`의 셀프 리뷰, 별도 리뷰어 없음 |
| 기준 | `devel`, `459b81bd16e189cff2e0bf623b572d94583b47c7` |
| 최초 제출본 | `06b39a3ce5df8ffa26acc4f16ac18b8c6e8897cd`, 6개 커밋, 문서·증적 35개 파일 추가, +4,232줄 |
| 관련 이슈 | [#10883](https://github.com/edwardkim/rhwp/issues/10883) 참조. 패키지 분리 설계와 실험을 다룬다. |
| 상태 | Open, 일반 PR, GitHub 병합 가능. 제출 전에 작성자의 다른 열린 PR은 없었다. |

## 변경과 검토 범위

- [설계 보고서](../../report/task_m100_10883_report.md)와 [포장 원장](../../report/assets/issue10883/packages.tsv)의 크기를 대조했다. 두 분리안에서 엔진의 Cargo 패키지는 662,344바이트 줄었다. A안은 세 도구를 한 번에 설치할 수 있고, 엔진과 CLI를 모두 받으면 현행 대비 25,477바이트 늘어난다.
- [설치 전환](../../report/assets/issue10883/transition.tsv)에서 버전 없는 기존 설치 명령이 최신 엔진에서 실패하고 구판 고정과 별도 경로를 통한 복구가 가능함을 확인했다. 새 패키지의 이름과 게시 버전은 이관 전에 확인한다.
- [경로 조사](../../report/assets/issue10883/paths.md)에서 이동 시 Native Skia 검사 대상에서 빠지는 파일 6개 중 3개는 Render Diff 대상에서도 빠졌다. 두 경로를 함께 등록하는 단계를 코드 이동보다 앞에 뒀다. [기존 차트와의 차이](../../report/assets/issue10883/source-parity.tsv)도 새 버전으로 검증했다.
- 추가한 4개 패치는 검증 재현용 자료다. 변경 경로와 실험 패치의 적용 대상을 구분했다. 저장소의 실행 코드, Cargo 매니페스트, 워크플로우, 테스트와 배포 파일은 그대로다.

## 검증 입력과 결과

- `184c850965`에서 실험한 [명령 156건](../../working/task_m100_10883_stage2.md)과 [독립 소비 Rust 9건·Chrome WASM 6건](../../working/task_m100_10883_stage3.md)의 범위를 확인했다. 입력은 [공개 표본의 경로와 해시](../../report/assets/issue10883/inputs.tsv)로 식별한다. 기존 형식 변환의 수식·링크 손실 진단은 세 구성에서 같았다.
- #10981 병합 후 기준에서 재검증한 범위는 A안의 적용과 Git 소스 포장이다. 현행 14개·A안 15개 패키지의 소스 검사가 통과했다. 엔진 압축본은 9,790,916바이트에서 9,126,522바이트로 줄었다.
- `git diff --check`, 변경된 Markdown 8개 링크, 실험 원장 23개의 항목과 해시 대조를 통과했다. 전체 문서의 기존 메타데이터 오류 96건과 링크 오류 1건은 초기 대조 결과와 일치했다.
- `git merge-tree --write-tree` 결과는 `ec8f31b5f48a926208585c9bb08887a2aba8aaf8`이었다. GitHub 시험 병합 `9da260f2f9326ef1d1970ff73aac4c2c45aee0cf`의 트리와 같고, 기준과의 차이는 `mydocs/`에 한정됐다.
- 조판 규칙, 저장 경로, 렌더러, 글꼴과 회귀 입력의 변경이 없어 제출본에 대한 Rust 전체 회귀·lint, Native Skia와 새 WASM의 시각 검증은 적용하지 않았다. 실험 결과를 제품의 시각 개선 근거로 사용하지 않았다.

## 최초 제출본의 GitHub 검사

- [CI 사전 검사](https://github.com/edwardkim/rhwp/actions/runs/52125354667/job/161179607432)는 `all-review-only-no-code-impact`를 선택했다. [필수 Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52125354667/job/161179681952)가 성공했다.
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52125354663), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/52125354669), [Adapter 비교](https://github.com/edwardkim/rhwp/actions/runs/52125354615)의 사전 검사도 문서 전용 범위를 확인했고 각 워크플로우가 성공했다. 생략된 작업은 회귀 검사 실행 수에 포함하지 않았다.
- [최초 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/52125354518)은 작업을 시작하기 전에 `startup_failure`로 끝났다. 선행 워크플로우 완료 후 [정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52125448844)가 제출 SHA와 위 기준에 대해 `CI Impact Policy` 성공을 게시했다.
