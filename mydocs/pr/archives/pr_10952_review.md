# PR #10952 셀프 리뷰 — 문단 개수와 편집 설정, 문서 교체와 Safari 미리보기

## 최종 판정

**메인터너 보정 후 수용 가능**. 2026-12-27 KST에 `edwardkim`이 [통합 PR #10952](https://github.com/edwardkim/rhwp/pull/10952)의 코드 제출본 `688d1becef7f199003839762f71d3fc605e8af54`을 검토했다. 기준 `devel`은 `5b180ce8d7772227a3bf285ff3c542149c748371`이다. [적용 순서와 기여자 커밋](../assets/dragonnite1221-20261227/reviewed.tsv)을 확인했다. 기여자 브랜치에 쓰지 않고 각 원 커밋을 통합 이력에 보존했다. 한국어·영어 카탈로그에서 두 용지 변경의 키를 함께 유지했다.

[#10927](pr_10927_review.md) · [#10928](pr_10928_review.md) · [#10929](pr_10929_review.md) · [#10930](pr_10930_review.md) · [#10931](pr_10931_review.md) · [#10932](pr_10932_review.md) · [#10933](pr_10933_review.md)

## 보완과 확인 결과

- UTF-16 길이 검사는 바이트 수 변환을 확인한 다음 읽기 위치를 바꾼다. 정상 문자열과 읽을 수 없는 두 길이를 검사했다. Safari 미리보기는 페이지 속성·배경 추출·캐시가 같은 입력 검사를 거친다. WKWebView에서 이미지를 확인했고, Safari 앱에서 설치와 권한 처리는 검사하지 않았다.
- HWP 문단의 글자 모양·범위 태그·줄 정보는 메모를 포함해 새로 내보낼 레코드로 개수를 확인한다. 저장에서 제외된 줄은 세지 않는다. 65,535개는 실제 헤더 및 데이터와 일치했고 65,536개에서는 네 개의 문서 저장 API가 오류를 반환했다. 원본 스트림 재사용과 오류를 반환하지 않는 저수준 구역 함수는 기존 동작을 유지한다.
- 파일 메뉴의 편집 용지 조회 실패 뒤 F7 재시도, 잘못된 여백 입력과 명시한 0의 구분, 단 수만 변경할 때 간격 보존을 확인했다. 새 문서의 검색 결과가 준비되기 전에도 이전 문서의 매치를 폐기한다. 교체 직후와 초기화 완료 후를 나눠 HWP·HWPX를 두 번씩 저장하고 다시 열었다.
- [최종 검증 자료](../assets/dragonnite1221-20261227/correction/README.md)에 실행 명령, 보완 전 실패, 새 WASM의 해시와 한국어·영어 화면을 남겼다. Rust 전체 실행 16,280건과 Studio 3,105건, 브라우저 160건이 통과했다. 기존 입력의 저장 파일 18쌍이 바이트까지 같았다. 용지와 단 정의를 엔진에 넘기는 시점을 다룬다. 조판기와 인쇄 경로, HWP 레코드 배치를 바꾸지 않았다.

## 코드 제출본의 GitHub 검사

- [CI](https://github.com/edwardkim/rhwp/actions/runs/52077614917)의 `Build & Test`, [Adapter 비교](https://github.com/edwardkim/rhwp/actions/runs/52077614981), [Proptest 왕복](https://github.com/edwardkim/rhwp/actions/runs/52077614947)이 성공했다. [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52077614906)는 사전 분류가 성공하고 Canvas 비교는 대상에서 제외됐다.
- [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/52077614920)은 성공했다. GitHub가 만든 병합 커밋 `41ff212f8243305482bb9e9ad8fdbb3514c410ab`의 트리 `77c3250d2f77fd37f72b1499f732a3257c5fee9d`가 로컬 병합 결과와 같다. 해당 커밋의 Rust 및 JavaScript/TypeScript 분석 결과는 각 0건이었다. 기준 브랜치의 Actions·Python 분석은 선택되지 않아 [코드 스캐닝 요약](https://github.com/edwardkim/rhwp/runs/161031224990)이 `neutral`이며, PR 병합 참조의 열린 경고는 0건이었다.
- [초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/52077614900)은 `startup_failure`로 남았다. 선행 검사 완료 후 [정책 감사](https://github.com/edwardkim/rhwp/actions/runs/52080798410)가 같은 코드 제출본에 `CI Impact Policy` 성공을 게시했다. GitHub에서 `MERGEABLE / CLEAN`과 검사 집계 성공을 확인했다.

문서 커밋의 검사와 정책 감사, 최신 기준 병합 결과, 원 PR별 커밋과 검사 상태를 병합 직전에 다시 확인한다. 작업지시자가 승인한 일반 병합으로 원 커밋을 보존하고 연결 상태를 조회한다. 자동 종료 대상 이슈는 없다.
