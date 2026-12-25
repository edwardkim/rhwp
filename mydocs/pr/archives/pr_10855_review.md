# PR #10855 리뷰 — Rust 검사와 Studio 빌드의 임시 파일 정리

## 최종 판정

**승인**. 각 검사와 빌드가 만든 경로는 정상 종료와 오류 반환 뒤에 모두 정리됐다.
동시 쓰기 방지와 배포 파일의 내용이 유지됐고, 코드 제출본의 필수 CI와 정책 감사가 통과했다.
이 기록을 추가한 커밋의 검사 결과와 최신 `devel` 병합 가능성을 확인한 뒤 일반 병합한다.

## 접수 정보

| 항목 | 확인 결과 |
| --- | --- |
| PR 및 이슈 | [#10855](https://github.com/edwardkim/rhwp/pull/10855) · Refs [#10852](https://github.com/edwardkim/rhwp/issues/10852) |
| 작성자·검토자 | `edwardkim` 셀프 리뷰. 별도 리뷰어 요청 없음 |
| 기준과 작업 브랜치 | `devel`의 `15a3eb77d2b487ac5af96bdea0e809982eb4d738` → `task/10852-test-build-temp-cleanup`에서 작업 |
| 로컬에서 검증한 코드 | `ddd6de918ec9c0afac7b9216289e9b8540ea867c` |
| 제출본 | `5f58d93f2f654e4ec0dfafd5a1504fe0b9b4efcc` · 커밋 5개, 파일 18개, 654행 추가, 398행 삭제 |
| 2026년 12월 26일 00시 50분 KST | Open, 일반 PR, `mergeable=true`, `clean`. 검사 성공 30건, 조건부 생략 8건, 중립 1건 |

제출 직전 00시 23분 16초에 Draft를 포함해 작성자의 다른 열린 PR을 조회했다.
비교 대상과 리뷰어 지정으로 제외된 PR은 모두 0건이었다. 기준과 제출본을 합친 트리
`1f9e1c771f17b16143a3a4b0e9c231406e02071a`는 제출본과 같았다.
GitHub의 임시 병합 커밋에서도 부모 두 개의 순서와 트리가 일치했다.

## 변경과 검토 범위

- [DocLang](../../../tests/doclang_export.rs)의 입력 사본과 링크, PDF 관측 결과와 렌더 트리 JSON은
  검사별 `TempDir`에서 생성한다. 임시 링크를 제거해도 링크가 가리키는 원본은 유지된다.
- [CLI 실행 도우미](../../../tests/helpers/cli_temp.rs)는 자식에만 임시 경로를 지정한다.
  [동시 쓰기 검사](../../../tests/run_plan_cas_contract.rs)에서는 두 자식이 같은 잠금과 시작 신호를 공유한다.
  두 실행을 마칠 때까지 폴더를 보존한다. 실제 CLI의 잠금 파일 생성과 해제 방식은 유지했다.
- [Studio 검사](../../../rhwp-studio/tests/helpers/load-compiled-engine.ts)는 컴파일과 모듈 로드를 함께 감싸
  테스트 등록 전 오류에도 출력을 지운다. [PWA 빌드](../../../rhwp-studio/build/isolated-pwa.ts)는
  [서비스 워커 생성](../../../rhwp-studio/build/pwa-worker.mjs)에 별도 임시 경로를 지정하고 워커 종료 후 회수한다.

## 검증 입력과 결과

[수정 전 재현과 원인](../../working/task_m100_10852_stage1.md) 및
[반복 검증 명령과 결과](../../report/task_m100_10852_report.md)를 대조했다.

| 검사 | 결과 |
| --- | --- |
| Rust 집중 회귀 | 다섯 모듈 33건씩 두 번, 두 프로세스 병렬 66건 통과. 기존 파일·링크·잠금의 내용과 inode가 유지됐고 새 잔여 항목은 0개였다. |
| 오류와 잠금 | 자식 실행 실패, PDF 두 개 생성 직후 실패에도 종료 코드 101을 유지하면서 정리했다. debug 잠금 검사 15건이 통과했고 동시 저장 두 번 모두 한쪽만 성공했다. |
| Studio | 웹·Node WASM 생성 후 `npm test` 3,080건 전부 통과. 컴파일 실패와 모듈 로드 실패에서도 임시 경로가 남지 않았다. |
| 배포본 | 기본·HwpCtrl 제외·Pages 빌드의 파일 129개·128개·129개가 각각 기준과 경로·SHA-256까지 같았다. Chrome에서 사전 캐시 76개와 WASM 캐시, 오프라인 편집기 재진입을 확인했다. |
| 빌드와 정책 | 포맷, 호스트·WASM32·워크스페이스 Clippy, 워크스페이스 빌드, TypeScript 검사, Rust 정책 36건과 배포 정책 25건 통과 |
| [CI](https://github.com/edwardkim/rhwp/actions/runs/51806547867) | [사전 판정](https://github.com/edwardkim/rhwp/actions/runs/51806547867/job/160161647033)은 Rust와 Studio 패키지·단위 검사 범위를 선택했다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51806547867/job/160170801269)에서 Rust 5개 묶음의 예상·실행 합계가 각각 15,900건이었다. lint와 프런트엔드 패키지 검사가 성공했다. |
| 개별 검사 | [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51806547689), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51806547709), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/51806547708) 성공 |

[CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51806547731)은 Rust와 JavaScript·TypeScript 분석에 성공했다.
Python과 Actions는 선별 실행 범위에서 빠져 GitHub의 종합 비교는 `neutral`이었다.
[최초 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/51806547598)은 작업 시작 전에 끝났다.
검사 완료 후 [자동 감사](https://github.com/edwardkim/rhwp/actions/runs/51809881117)가 성공했고,
코드 제출본에 `CI Impact Policy`가 `success`로 게시됐다. 판정은 `mode=selective`, `ql=js,rs`였다.

### 검증 입력 커밋 확인

저장소의 공개 입력 7개는 기준과 제출본의 Git 객체가 각각 같았다.
제출본에서 읽은 바이트와 작업 폴더의 파일이 일치함을 확인했다.

| 입력 | SHA-256 |
| --- | --- |
| [samples/para-001.hwp](../../../samples/para-001.hwp) | `bab4561ceb02cdfa184a1689be9619c08e18d6021cdbc423486b848bc14d267e` |
| [samples/table-001.hwp](../../../samples/table-001.hwp) | `7238f63629ca1c9af1419324a2ad10c031634c5b182398742eaf67179d6b5223` |
| [samples/hwpx/para-001.hwpx](../../../samples/hwpx/para-001.hwpx) | `3feded11906a573dda366b4299428bce2de573a153d11059fa8e1e26b6fc354d` |
| [samples/rnote/labnote-001.hwp](../../../samples/rnote/labnote-001.hwp) | `8401e778edc386f0a87a0df4120a2cf0733aee36c84070ddc864499bde73a1af` |
| [samples/hwp_table_test.hwp](../../../samples/hwp_table_test.hwp) | `dc3e57d7577447ae4b47f59bdb0f499a5ac29066b62af8a650bcdd8d70eee32a` |
| [samples/basic/issue2007_nested_cell_pagination_42065.hwp](../../../samples/basic/issue2007_nested_cell_pagination_42065.hwp) | `bebd4ce3691246b0fb3ae332e1d40bc51d9035cddb9fc3d378466b6a8a2b5626` |
| [samples/exam_kor.hwp](../../../samples/exam_kor.hwp) | `0315576fb25dd29ad3b6b188ee2539d0e8d31c15b74847be801c2186a97aac69` |

## 조판 원칙과 검증 한계

문서 조판·렌더링 코드와 검사의 기존 기대값은 그대로다. #6757에서 생성한 PDF는 정리 여부를
확인하는 출력이다. 한컴 기준 PDF를 사용하는 시각 판정과 Native Skia 검사는 이 변경에 적용하지 않았다.
#6494의 선택적 비공개 원본을 필요로 하는 본문 검사 3건은 로컬 통과 수에서 제외했다.
공개 표본 `exam_kor.hwp`로 5쪽 렌더 트리 JSON을 실제로 생성하고 정상 종료와 오류 반환 뒤 정리를 확인했다.

강제 종료와 전원 중단 후의 잔여물은 이번 정리 범위에서 제외한다. 향후 PWA에 함수형 설정이나
`pwaAssets`를 도입하면 워커에 전달할 설정과 자산 생성 순서를 다시 검토한다.

## 병합 후 처리

작성자 본인의 PR이므로 별도 기여자 안내 대상은 없다. 실행 시간 자료 게시 결과를 확인하고
병합 커밋과 검증 근거를 #10852에 남긴 뒤 종료 상태를 확인한다.
