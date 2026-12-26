# PR #10845 리뷰 — Rust와 Studio 테스트의 임시 폴더 정리

## 최종 판정

**승인**. 테스트가 만든 임시 폴더와 파일을 같은 테스트가 정리한다. 반복 실행과 실패 시 정리를 확인했고,
기존 파일과 잠금도 보존했다. 코드 제출본의 필수 검사와 정책 감사가 성공했다.
이 기록을 추가한 최종 커밋의 CI 결과, 기존 검사 재사용 여부와 최신 `devel` 병합 가능성을 다시 확인한 뒤 일반 병합한다.

## 접수 정보

| 항목 | 확인 결과 |
| --- | --- |
| PR과 이슈 | [#10845](https://github.com/edwardkim/rhwp/pull/10845) · Refs [#10839](https://github.com/edwardkim/rhwp/issues/10839) |
| 작성자와 검토자 | `edwardkim`이 작성하고 셀프 리뷰했다. 별도 리뷰어 요청은 없다. |
| 기준 | `devel` · `def3f766ef6a39df01d65184fea8bb56a32d8af9` |
| 로컬 코드 검증본 | `4e087a1d68b34d81e101daabb355505bcf308b48` |
| 문서 포함 제출본 | `c8a50475ce759155303d75535454c87536e3d4cf` · 커밋 5개, 파일 31개, 481행 추가, 527행 삭제 |
| 2026년 12월 25일 22시 41분 KST | Open, 일반 PR, `mergeable=true`, `clean`. 검사 32건 성공, 조건에 따른 생략 7건 |

제출 직전 22시 16분 18초와 23초에 작성자의 다른 열린 PR을 Draft까지 조회했다. 기존 PR과 리뷰어 지정으로
제외한 PR이 모두 0건이어서 추가 병합 대조 대상이 없었다. 기준과 제출본의 병합 시뮬레이션은 충돌 없이 끝났고
결과 트리 `7cd1a660dbe0ec4a81ae0944a8ea25da9040fe80`는 제출본과 같았다.

## 변경과 검토 범위

- [위협 검사](../../../tests/threat_scan_contract.rs)를 포함한 Rust 테스트 소스 24개에서 `TempDir`이 생성한 폴더를 소유한다.
  [스캔 검사](../../../tests/scan_contract.rs)는 병렬 실행 중 다른 테스트의 입력이 지워지지 않도록 검사마다 별도 사본을 둔다.
- [출처 검사](../../../tests/provenance_contract.rs)는 자식 CLI의 임시 경로를 격리하고 자식 종료와 결과 확인까지 폴더를 유지한다.
  제품에서 쓰는 경로 잠금과 기존 파일을 해제하거나 삭제하지 않는다.
- [Studio 검사](../../../rhwp-studio/tests/subsecond-runtime.test.ts)는 임시 저장소를 만든 직후 `t.after`를 등록한다.
  두 번째 파일 쓰기가 실패해도 이미 만든 파일과 폴더를 정리한다.
- [원자적 파일 저장](../../../src/atomic_file.rs)의 변경은 테스트 모듈에 한정된다. 기존 간접 의존성 `tempfile` 3.27.0을
  개발 의존성으로 명시했다. Native와 WASM에서 실행 패키지와 버전 목록의 변화가 없다.

## 검증 입력과 결과

[수정 전 재현과 소스별 근거](../../working/task_m100_10839_stage1.md)와 [재검증 방법 및 결과](../../report/task_m100_10839_report.md)를 대조했다.
수정 전후 동일한 Linux 환경에 공개 글꼴 5개를 노출하고 같은 검사 목록을 두 번씩 실행했다.

| 검사 | 확인한 동작 |
| --- | --- |
| Rust 132건과 Studio 버전 고정 검사 1건 | 수정 전 두 번 누적 폴더 161개, 파일 834개(폴더 안 815개, 루트 18개, 잠금 1개). 수정 후 매회 폴더와 파일 모두 0개 |
| 병렬 실행과 실패 유도 | 스캔 10건을 스레드 8개로 세 번 통과했다. Rust 단언 실패와 Node 파일 쓰기 실패 후에도 대조 파일과 폴더만 남았다. |
| 기존 경로와 잠금 | 동명 파일과 inode가 유지됐다. 독립 CLI는 잠금 해제를 기다린 뒤 해시 불일치로 코드 3을 반환하고 출력을 만들지 않았다. |
| Rust 빌드와 검사 배정 | 포맷, Native·WASM32·워크스페이스 Clippy, 워크스페이스 빌드, 정책 검사 24건과 12건이 통과했다. 최종 소스로 검사 묶음을 다시 생성한 뒤 대상 132건을 재확인했다. |
| Studio | 웹·Node WASM을 빌드한 뒤 3,078건 모두 통과했다. 두 TypeScript 검사와 배포 빌드를 통과했고 Chrome 일반 편집기에서 `samples/field-01.hwp` 3쪽과 캔버스 3개를 확인했다. |
| [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/51790957035) | [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51790957035/job/160121098277) 성공. Rust 5개 묶음의 예상·실행 집계가 각각 15,900건이었다. Native Skia, 프런트엔드, lint가 성공했다. |
| 별도 검사 | [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51790956775), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51790956711), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51790956679), [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/51790956830) 성공. CodeQL에서 변경 코드의 신규 경고는 없었다. |

[최초 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/51790956776)은 `pull_request_target` 시작 단계에서 작업 없이 끝났다.
검사 완료 후 [자동 감사](https://github.com/edwardkim/rhwp/actions/runs/51793873078)가 성공했고,
제출본에 기록된 `CI Impact Policy`의 최종 상태가 `success`이며 전체 검사 모드임을 확인했다.

## 조판 원칙 준수 검토와 시각 증적

범위는 검사에 쓰는 경로의 생성과 정리 시점이다. 문서 입력, 조판과 렌더링 경로, 기존 회귀 검사의 기대값,
시각 기준 자료를 변경하지 않아 별도 쪽별 실루엣 비교는 적용하지 않았다.
아래 PDF는 출처 검사에서 읽었다. 화면 일치율을 판정하는 데 사용하지 않았다.

## 검증 입력 커밋 확인

Rust 132건을 다시 실행해 읽기 경로를 추적했다. 저장소에서 읽은 문서 33개 모두 기준과 제출본의 Git 객체가 같았고,
실제 파일과 제출본의 바이트도 일치했다. 이 실행 후 남은 임시 항목은 0개였다.

<details>
<summary>제출본 c8a50475ce의 입력 경로와 SHA-256</summary>

| 저장소 경로 | SHA-256 |
| --- | --- |
| `pdf/issue5875/nested_table_text_caption-2020.pdf` | `6308671fc56b1bfd9e72660edd6edf574a4e16f75e84e0bf35399339d9ce3702` |
| `samples/2022년 국립국어원 업무계획.hwp` | `ab59c95dde8cd42e490f7b9a3deb13a9142969706e784053237bf9dc625150e9` |
| `samples/HWP5-password-123456.hwpx` | `93e7a62565e0f3efa4feee2812aaf518347dbbcc09d2f26a0d9385f9a4e26060` |
| `samples/chart/기타/시가고가저가종가.hwpx` | `2d4eb6c11e6f32787c10515ad3e91b09ea3f4f5cda01ef2c9473bf8e9e1bac6e` |
| `samples/chart/분산형/직선이있는분산형.hwpx` | `87c0daf4c05b4c4deed8c6e5bff4d78a698b5ad951f2d4108eb72f570fa60996` |
| `samples/chart/세로막대형/묶은세로막대형.hwpx` | `e8ffa2ef81e630b5ac7e0a230c101924b96bd4d61be958cf608161bfe9a7365a` |
| `samples/chart/원형/원형대원형.hwpx` | `157cd5abf270194ecc36da948a2b983df0ea5c44b342135a71e2d6e0558d36b9` |
| `samples/field-01.hwp` | `518cb939079e6e0640a5f813597f744e2528a17ca52ee418929f1c8f4b5380c0` |
| `samples/form-01.hwp` | `75b6b8bb9121c6aeebf567aaa158ac7ec95caae597fd8a5ec7d4c84a25b927ac` |
| `samples/hml/aligns.hml` | `c0f05b2ff380ce2f64fce41c8c318d1c94b6d5caf395ac6ff2a7681adc8a1708` |
| `samples/hml/formatting_table.hml` | `177b93de7c79462bef7850e15b018dbc8138fbe713b9c7e045b6125cc7527d35` |
| `samples/hwp3-sample.hwp` | `645525c8cd5ec11b1742ba7cfc759f68622861916233b5e982385cdb12f0ced2` |
| `samples/hwpers_test4_complex_table.hwp` | `0f09725e42a361c5695b85a4d5bcb7325b9ae709a13ef6a4e9c7b312883f6e27` |
| `samples/hwpx_sample2.hwpx` | `188bdfe21f89e117d8897f4102aa6f741962b23a3019ad2aaf7bdc222d90fdb2` |
| `samples/issue1891/76076_regulatory_analysis.hwpx` | `49bbcc491b75eb18fea7cd1453de8e261749e2ff9b20793b54aa202e015192d7` |
| `samples/issue1892_hwp3_drawing_group_roundtrip.hwp` | `ab6bb4e80c4b0f4228e62bbb3d180229e5cef5f52b20fddee8849bf1c7b4c438` |
| `samples/issue1893_clickhere_field_roundtrip.hwpx` | `4f079abf122b2b3e20b552348e17b1a0e378d885b1e87dde43edc283171bb678` |
| `samples/issue2006/1790387_prep_final_report.hwpx` | `c68baed24096386f9041930d24d39409b61ac99463bf04dfd242440dfdeb739f` |
| `samples/issue4514/sample1-repro.hwp` | `72d3be39c8af8779387e7657cb9cd5823fda62dff1c8700ab1bfe73592baf793` |
| `samples/issue6145/worklife_balance_index_156607916.hwpx` | `7778e5373baf7371a7c643cf4cca73defb065a92ecc941a3e55fff34fcdd2d17` |
| `samples/issue6284/child_policy_top_caption_charts.hwpx` | `2e7c0b2701105814e60f670d46a813ea344e39b60416ac14729aec7d364b4c8b` |
| `samples/issue6298/copay_cap_tac_table_leading.hwpx` | `fa00fae4aec5f80175898734ea4d06b82f4c80df7e32b69a7370328c770ab60f` |
| `samples/issue6442/access_pass_form.hwp` | `c00794514373a323749cf5354a572748666d84b15c39172cc9069ff35753603a` |
| `samples/issue6443/research_project_design_form.hwpx` | `d3e22d6d0b0c587692244e5a2fbe7de7fa2aa26302607acda977e59e02b78329` |
| `samples/issue6451/underline_run_fragments.hwpx` | `f2840bce8be1461ad4764158560ca97d132886345b2fb9747c13374f15cac85f` |
| `samples/issue6465/press_release_footer_logos.hwpx` | `89ec9065432547ae141328dfb957981a26f9dd1b17b9bba9d721e5ae4fbbf5fa` |
| `samples/para-001.hwp` | `bab4561ceb02cdfa184a1689be9619c08e18d6021cdbc423486b848bc14d267e` |
| `samples/pr-1674.hwp` | `e8b4027cbb6cbec47ccaa70de4aa4111dbb39bcdcce6b8399386d5e28974524c` |
| `samples/re-align-center-hancom.hwp` | `3c2382348e74412a662ede17e12c36449206d33b3eb335d05778bcec40fa5513` |
| `samples/table-001.hwp` | `7238f63629ca1c9af1419324a2ad10c031634c5b182398742eaf67179d6b5223` |
| `samples/tac-host-spacing.hwpx` | `a467f038345ab5aacbe3efac39fdf5d08018bc019249af64866b55ae4b82badd` |
| `samples/task2137/156618554_petfood_press.hwp` | `c9e2b516124634319d3150d79dd6d3596c0fe07a556448aa6c807c0f8c8ba516` |
| `samples/한셀OLE.hwpx` | `e9d1b0b79021f47743f56e1e162c0226fbc4e83865d4443cb9e0ce8af3e4cc8a` |

</details>

## 남은 위험과 후속 처리

강제 종료로 정리 코드가 실행되지 않는 경우와 기존 호스트 임시 폴더 일괄 정리는 범위에서 제외했다.
Linux에서 #6494의 외부 입력과 Swift 도구를 사용할 수 없어 통과 건수에 포함하지 않았다.
전체 문서 검사에서 확인한 링크 오류 1건과 메타데이터 오류 96건은 기준에도 있었다.
작성자가 직접 제출한 PR이므로 외부 기여자에게 별도 안내할 대상은 없다. 병합 후 실행 시간 자료 게시와 #10839의 상태를 확인한다.
