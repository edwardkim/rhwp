# [PR #10632](https://github.com/edwardkim/rhwp/pull/10632) 셀프 리뷰 — 두 표기로 쓴 옛한글 찾기와 바꾸기

## 최종 판정

**승인** — [#10629](https://github.com/edwardkim/rhwp/issues/10629)의 본문 검색과 치환에서 원문 위치와 서식을 보존했다. 작성자 `edwardkim`이 직접 검토했다. 작업지시자가 CI 성공 후 셀프 리뷰와 병합을 승인했다. 이 문서와 오늘할일을 추가한 커밋에서도 필수 검사와 정책 판정, 최신 `devel`과의 병합 가능 여부를 확인한 뒤 일반 병합한다.

## 검토 범위

- 기준 `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60`과 제출 커밋 `4649e4e5c11ec42c5cb2c3b7badc99180a4ac205`의 병합 시뮬레이션 결과는 제출 트리 `0ccabbada86c537ce38cab7cce29671ad1721996`과 일치했다. 구현 `af2b3be498` 이후 제품 코드와 검사 소스가 그대로인 것을 확인했다.
- [공통 검색](../../../src/document_core/queries/search_query.rs)에서 한양 PUA를 비교할 때만 첫가끝으로 펼친다. 펼친 한 글자의 일부만 일치하면 해당 PUA를 선택하지 않는다. `grep`, 각주·미주 및 Native 분할 검색도 원문 기준 위치와 길이를 받는다. 대소문자 변환으로 늘어난 문자와 겹치는 결과를 점검했다.
- [찾기 대화상자](../../../rhwp-studio/src/ui/find-dialog.ts)와 [Ctrl+L](../../../rhwp-studio/src/command/commands/edit.ts)은 선택의 끝에서 바로 시작하는 낱말까지 순서대로 찾는다. 역방향 검색의 기준점은 유지했다.
- 조판 원칙을 검토했다. 검색 범위와 선택 시작점만 바뀌며 원문을 읽을 때의 글꼴, 줄 구성, 배치와 직렬화는 그대로다. 한컴 인쇄 대비 페이지별 조판 검증은 적용하지 않았다. Chrome에서 찾기 입력란의 `U+F53A`는 네모로 보였다. 본문에서는 [첫 낱말](../../report/assets/issue10629/hwp-pua.png)과 [둘째 낱말](../../report/assets/issue10629/hwp-jamo.png)이 모두 표시되고 선택됐다. [상위 이슈 #7153](https://github.com/edwardkim/rhwp/issues/7153)의 기호 출력은 별도 범위다.

## 검증 입력과 결과

- 제출 커밋에 포함된 [합성 HWP·HWPX 8개](../../../tests/fixtures/issue_10629/manifest.tsv)의 SHA-256을 실행 파일과 대조했다. [검색과 치환 36건](../../report/assets/issue10629/search.tsv)에서 기준의 실패 24건이 모두 해소됐다. 혼용 본문은 어느 검색어로도 원문 범위 `(0, 2)`, `(5, 4)`가 잡혔다.
- [WASM 192건](../../report/assets/issue10629/wasm-roundtrip.tsv)과 [Chrome 40건](../../report/assets/issue10629/studio-roundtrip.tsv)의 저장·재열기 결과표는 제출 입력으로 재실행한 결과와 바이트 단위로 같았다. 한 곳 치환 후 다른 낱말의 코드와 굵기, 전체 치환 및 실행 취소를 확인했다.
- [로컬 검증](../../report/task_m100_10629_report.md)에서 최소 글꼴 Rust 15,787건(집중 6건 포함, 기본 제외 43건), Studio 3,006건, Chrome 4건을 통과했다. fmt, Native·wasm32·전체 대상 Clippy, 워크스페이스 빌드, 최적화 WASM, TypeScript와 Studio 배포 빌드를 확인했다.

## GitHub 검사

코드 커밋에서 검사 32개가 성공하고 7개가 조건에 따라 생략됐다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/50875471831), Native Skia, 프런트엔드 패키지, [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50875471692), [Canvas](https://github.com/edwardkim/rhwp/actions/runs/50875471416), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50875471597), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50875471624)가 통과했다. [초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/50875471168)은 시작에 실패했다. 이후 [최종 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/50880774871)가 같은 코드 커밋과 기준에서 `CI Impact Policy` 성공을 기록했다.

기록 커밋에 대한 [최종 검사](https://github.com/edwardkim/rhwp/pull/10632/checks)와 실제 재사용 판정은 셀프 리뷰 댓글에 남긴다.
