# PR #10881 셀프 리뷰 — 긴 문서의 호환 PDF 내보내기

## 최종 판정

**승인**. [통합 PR #10881](https://github.com/edwardkim/rhwp/pull/10881)의 제출본 `61e132eb94e41bb4534188e6cc257f216c68d0ba`에서 공백 보존과 메모리 제한을 확인했다. 검토 기록을 추가한 최종 커밋에서 필수 검사, 정책 감사와 최신 devel 병합 결과를 다시 확인한 뒤 일반 병합했다.

## 원 기여와 보완

- `edwardkim`이 [dicebattle 님의 PR #10848](https://github.com/edwardkim/rhwp/pull/10848)을 통합했다. 원 커밋 `b7caf5641b616023e75322dd7cf1a3f2dfdfb36b`을 보존한다. 원 PR을 그대로 병합하면 [#10841](https://github.com/edwardkim/rhwp/pull/10841)과 충돌한다. [원안의 검토와 재검증](pr_10848_review.md)을 참고한다.
- 앞쪽 트리를 해제하기 전에 다음 쪽의 인쇄 순서를 확정하고 PDF 전용 글자층을 넘긴다. 워커는 작은 SVG를 처리하며 실제로 선택한 글꼴을 전부 공유할 수 있는 쪽만 병렬로 PDF에 삽입한다. 다른 파일이 섞인 쪽은 호출 스레드가 입력 순서대로 처리한다. 기여자가 구현한 순서 보존, 부분 선택과 대기열 제한을 유지했다.
- `d85e4de9b6`에서 공백을 복구했고 `cefc0f18f4`에서 동시 복제를 제한했다. 혼합 글꼴 회귀를 포함한 검증 소스는 `aa1467fa146691b01379c154cbd62f7f2b59a6f6`이다. 이후 제출본까지의 변경은 검토 기록과 [실측 자료](../assets/issue_10409_pdf_export/maintainer-10848/)뿐이다.

## 제품 동작과 검증

- 노동력조사 첫 3쪽의 공백 251개, 384쪽의 공백 46,080개를 복구했다. 67쪽 표식 문서로 링크·그림·중복 선택·반복 내보내기를 확인했다. 384쪽과 2,219쪽 문서는 HWP와 HWPX 각각 devel과 바이트까지 같은 PDF를 생성했다.
- 조판과 저장 규칙을 바꾸지 않고 인쇄 트리의 사용 시점과 호환 PDF의 글꼴 처리만 바꿨다. [입력 19개](../assets/issue_10409_pdf_export/maintainer-10848/inputs.tsv)를 Git 객체와 대조했다. 두 HWPX의 Native·fresh WASM·실제 PDF는 한컴 2020 인쇄 대비 2,603쪽 모두 2px 내용 실루엣이 100.00%였다. [대표 쪽 판독](../assets/issue_10409_pdf_export/maintainer-10848/detail.tsv)에서 줄과 문단 위치는 같고 획의 가장자리 차이가 남는다.
- [3회 측정](../assets/issue_10409_pdf_export/maintainer-10848/performance.tsv)에서 공유 가능한 글꼴을 지정한 2,219쪽의 중앙값은 69.21초에서 34.96초로 줄었다. 384쪽 자동 선택 한컴바탕은 워커 상한 4개에서 원 PR 351.05 MiB에서 132.11 MiB로 줄었지만 14.67초에서 18.38초로 늘었다. 383쪽 편람은 메모리만 개선됐다.
- 로컬 Rust 회귀 16,144건, [Native Skia 4,259건](../assets/issue_10409_pdf_export/maintainer-10848/skia-count.tsv), 빌드·포맷·Clippy와 패키지 계약 43건이 통과했다. 배포 전에는 실제 소스 압축본 10,162,696바이트의 용량 초과를 해소하고 `rhwp-svg2pdf 0.13.0-rhwp.2`의 선행 게시·소비를 확인해야 한다.

## 제출 커밋의 CI

- [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/51917848569/job/160525998472)가 성공했다. Rust 5개 묶음의 예상·실행 건수는 모두 15,950건이다. [Native Skia](https://github.com/edwardkim/rhwp/actions/runs/51917848569/job/160518063564)는 라이브러리 필터 58건과 통합 검사 221건을 통과했다.
- [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/51917848510), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51917848507), [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/51917848670), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/51917848539), [인쇄 영수증](https://github.com/edwardkim/rhwp/actions/runs/51917848479)이 성공했다.
- [초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/51917848354)은 공개 저장소의 `pull_request_target` 제한으로 작업을 시작하지 못했다. [완료 후 감사](https://github.com/edwardkim/rhwp/actions/runs/51921138850)는 기준 `87049403ba`에서 전체 검사 성공을 확인했다. 제출본의 검사 33건이 성공했고 7건이 조건부 생략됐다.

## 병합 후 안내 계획

[원 PR의 안내 계획](pr_10848_review.md)에 따라 기여에 감사드리고 통합 커밋, 공백 보완과 메모리·처리 시간 변화, 대표 쪽의 측정값과 실제 비교 그림을 원 PR에 남긴다. 참조한 [이슈 #10409](https://github.com/edwardkim/rhwp/issues/10409)는 이미 완료 상태다.

## 최종 병합과 후속 확인

- 셀프 리뷰와 오늘할일을 추가한 `92d2dcd4febc35b9296223e1a1b56352a18574c6`에서 [필수 검사](https://github.com/edwardkim/rhwp/actions/runs/51921373312)와 [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/51921373251)이 녹색 제출본 `61e132eb94`의 결과를 재사용했다. 12개 검사가 성공했고 적용 대상에서 빠진 25개는 생략됐다.
- 공개 저장소의 `pull_request_target` 제한으로 초기 실행 2건은 시작되지 않았다. [PR 이벤트의 이전 실행 정리](https://github.com/edwardkim/rhwp/actions/runs/51921373194)와 [완료 후 정책 감사](https://github.com/edwardkim/rhwp/actions/runs/51921498156)는 성공했다. [셀프 리뷰](https://github.com/edwardkim/rhwp/pull/10881#pullrequestreview-6513369769)를 게시하고 GitHub 본문과 리뷰의 비교 그림 32개가 표시되는지 확인했다.
- [일반 병합 커밋](https://github.com/edwardkim/rhwp/commit/f603b991e002e9f92a1d1b97fb1aa266dc4559da)에서 두 부모와 트리 `08f495b028845e32c364c38f6c082cdca001854d`가 로컬 모의 병합과 일치했다. 원 기여를 포함하는 [#10848](https://github.com/edwardkim/rhwp/pull/10848)도 병합 상태로 전환됐다. 기여자 포크는 유지한다.
- [nextest 실행 시간 자료 갱신](https://github.com/edwardkim/rhwp/actions/runs/51921794604/job/160530539218)의 `sourceMergeSha`가 `f603b991e002e9f92a1d1b97fb1aa266dc4559da`이고 결과가 `published`임을 확인했다. [실행 시간 자료](https://github.com/edwardkim/rhwp/commit/b15a75ea7a0a430b71dea4db30610a75941f5027)의 커밋은 `b15a75ea7a0a430b71dea4db30610a75941f5027`이다. 게시 확인 후 후속 기록을 직접 반영한다.
