# [PR #10648](https://github.com/edwardkim/rhwp/pull/10648) 셀프 리뷰 — Chrome 찾기·바꾸기 입력란의 한양 옛한글

## 최종 판정

**승인** — [#10632](https://github.com/edwardkim/rhwp/pull/10632)에서 확인한 입력란의 네모 표시를 해결했다. 한양 PUA를 옛한글로 표시하면서 검색어와 치환 문자열의 문자 수, 선택 범위와 클립보드 값을 보존했다. 작성자 `edwardkim`이 검토했고 작업지시자가 CI 성공 후 셀프 리뷰와 일반 병합을 승인했다. 검토 기록이 포함된 최종 커밋에서도 필수 검사와 정책 판정, 병합 가능 여부를 확인한다.

## 검토 범위

- 제출 기준은 `962a25fa1499cf9fce808042050c692f27bca713`, 검증한 코드 커밋은 `d2d83fd09903ea5315665f776bb8a589ecd891dd`다. #10626과 #10649를 포함한 `devel`의 `02f7c52404c486d5f1e96bf14dac6257ca424ff4`와 병합한 트리 `2f9811157521a14386e403bf589c9ac35f3d6e1f`에서 충돌이 없었다. Studio, 확장, 엔진, 표본과 글꼴이 검증본과 같고 새 npm 캐시 절차도 유지된다.
- [생성 스크립트](../../../scripts/build-find-old-hangul-font.py)가 [한양 변환표](../../../src/renderer/pua_oldhangul.rs)의 첫가끝을 기존 RHWP Old Hangul로 조형한다. [찾기 대화상자 CSS](../../../rhwp-studio/src/styles/find-dialog.css)의 다섯 구간과 WOFF2 문자표, [글리프 대조표](../../report/assets/issue10629/find-display/glyphs.tsv)가 같은 5,660자를 포함한다. 모든 글리프의 윤곽과 전진 폭이 원본 조형 결과와 일치했다.
- 두 HTML 입력란에만 적용된다. 문서 본문의 글꼴 공급·줄 구성·배치, 검색 엔진과 직렬화가 유지되므로 문서 조판의 한컴 인쇄 대조는 적용하지 않았다. 브라우저 자체 찾기 창과 [#7153](https://github.com/edwardkim/rhwp/issues/7153)의 전용 기호는 이번 범위에 포함하지 않는다.

## 원문 보존과 비용

- [혼용 표본](../../../tests/fixtures/issue_10629/manifest.tsv)의 SHA-256은 `mixed.hwp`가 `677f11bf3b54aafc49e8fdae41e6ee9e640f26df5caeb6948a730be19d53d40a`, `mixed.hwpx`가 `62b207a2a37add69542a2acfcd2b5d65ea858da0f3ccd3300d015139520326c9`다.
- [수정 전](../../report/assets/issue10629/find-display/base-find.png)과 [수정 후](../../report/assets/issue10629/find-display/final-find.png)를 비교했다. U+F53A가 옛한글로 표시되고 두 음절인 U+E231도 원문 한 문자로 선택된다. [32개 조합](../../report/assets/issue10629/find-display/fields.tsv)에서 값과 선택 범위가 유지됐다. 첫가끝·현대 한글·영문·U+F06C·U+E000의 화면은 전과 같았다. [저장·재열기 40건](../../report/assets/issue10629/studio-roundtrip.tsv)의 결과도 선행 검증과 일치했다.
- [로컬 검사](../../report/task_m100_10629_find_display_report.md)에서 Studio의 자동 저장 지연 검사 1건이 처음에 실패해 코드 변경 없이 해당 파일 17건과 전체 3,006건을 다시 실행해 통과했다. 타입 검사와 Chrome 집중 검사 3건도 통과했다. WSL의 Chrome 159에서 [배포용 두 입력란](../../report/assets/issue10629/find-display/extension-dialog.png)의 화면과 복사한 U+F53A U+AE00을 확인했다. Windows와 macOS는 별도로 실행하지 않았다.
- [측정 중앙값](../../report/assets/issue10629/find-display/performance.tsv)에서 일반 한글 입력 처리는 전후 모두 0.4ms였다. 첫 PUA 입력부터 글꼴 준비까지 Studio 36.9ms, Chrome 확장 39.2ms가 걸렸다. 첫 표시에서 글꼴 전환이 보일 수 있고 Studio 초기 캐시 대상은 224,868바이트 늘었다.

## GitHub 검사와 고지 보완

[첫 프런트엔드 검사](https://github.com/edwardkim/rhwp/actions/runs/50966635217/job/157341966705)에서 WOFF2의 고지 목록 누락을 확인했다. [글꼴 목록](../../../assets/fonts/licenses/font-notices.json)과 [설명](../../../assets/fonts/licenses/README.md)에 출처와 용도를 등록했다. 글꼴의 SHA-256은 `f2739830eed6c374ef06f34e905766f34ba63ee4636ccb5552d80f38325477b8`이며 원본의 저작권과 OFL을 유지했다. Studio·Chrome·Firefox·VS Code를 다시 빌드하고 글꼴 8건, 확장 배포 3건, VS Code 6건을 통과했다.

코드 커밋에서 검사 34개가 성공하고 7개가 조건에 따라 생략됐다. [프런트엔드](https://github.com/edwardkim/rhwp/actions/runs/50970524219/job/157354745461)와 Native Skia를 포함한 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/50970524219/job/157366738814), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50970523970), [Canvas](https://github.com/edwardkim/rhwp/actions/runs/50970523885), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50970523974), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50970550706), [Print 영수증](https://github.com/edwardkim/rhwp/actions/runs/50970524010)이 통과했다. [초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/50970522575)은 시작에 실패했고 [최종 감사](https://github.com/edwardkim/rhwp/actions/runs/50974494359)가 같은 코드 커밋에 `CI Impact Policy` 성공을 기록했다. 기록 커밋의 [검사](https://github.com/edwardkim/rhwp/pull/10648/checks)와 재사용 결과는 PR의 셀프 리뷰에 남긴다.
