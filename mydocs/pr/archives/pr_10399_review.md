# PR #10399 Canvas 시각 검사 체크아웃 검토

## 최종 판정

**승인.** postmelee의 [PR #10399](https://github.com/edwardkim/rhwp/pull/10399)는 작업지시자 승인과 [작성자 자체 검토](https://github.com/edwardkim/rhwp/pull/10399#pullrequestreview-6363047603)를 거쳐 2026-12-16 09시 59분 20초(KST)에 devel로 병합했다. 당시 리뷰 요청과 미해결 스레드는 없었다. CI 변경이므로 옵션 2에 따라 후속 기록을 분리했다.

| 항목 | 검토 기록 |
|---|---|
| 기준 | `5fbac7659b9040bce86594aa5fa86ec54e35b519` |
| 검증한 코드 | `c803a617d0a8e30d214c3c1b54e7a085525419f7`, 파일 2개, 19줄 추가 |
| 병합 | [5a3497d5162e55dc82561b3c2799dcd77670e51e](https://github.com/edwardkim/rhwp/commit/5a3497d5162e55dc82561b3c2799dcd77670e51e) |
| 검증 트리 | `75ba7154a2874c9e9c36b39f092ed9aed2f9ea6f`, 로컬 병합 시뮬레이션·PR 산출물·병합 결과 일치 |

## 입력과 영향 범위

Canvas visual diff의 checkout에서만 non-cone 패턴 `/*`와 `!/mydocs/pr/assets/**/*.png`를 적용했다. 기존 워크플로 정책 검사에 두 패턴을 고정했다. 수동 입력, 트리거, preflight, 캐시, Native CLI와 WASM 빌드, 보호 문서와 시각 판정은 유지했다. 제품의 조판·렌더링·저장 로직 변경은 없다.

로컬에서 추적 경로 135,393개를 NUL 구분으로 확인했다. 이전 집계에서 따옴표로 감싼 경로 32개가 빠져 제외 수를 39,495개에서 39,527개로 바로잡았다. 이 PNG만 제외됐고 같은 폴더의 HWP·HWPX 1,102개와 public/samples 파일을 유지했다. Canvas와 PDF의 실제 선택 함수로 기본 3개, 전체 11개, 명시한 HWP·HWPX와 전체 쪽 옵션을 확인했다. 잘못된 경로와 확장자는 거부했다. 모든 수동 조합을 렌더링한 것은 아니다. actionlint와 공백 검사, 워크플로 정책 검사 371건을 통과했다.

## 시각 결과와 시간

[포크 실험](https://github.com/postmelee/rhwp/actions/runs/49640907731)은 `8ef3b7808e9f`에서 같은 CPU 모델과 캐시 미적중 조건으로 실행했다. [전체](https://github.com/postmelee/rhwp/actions/runs/49640907731/job/152887242073)와 [PNG 제외](https://github.com/postmelee/rhwp/actions/runs/49640907731/job/152887241682)에서 제외 대상 PNG를 열지 않았다. 두 실행의 파일 접근 기록을 최신 후보에 대조했다. 정책 검사 단계에서 변경된 CI 정의 두 파일과 정책 검사 한 파일을 제외하고 읽은 입력의 해시가 일치했다. 체크아웃은 347초에서 155초로, 전체 작업은 2,027초에서 1,823초로 줄었다. 각각 한 번의 관측이다.

[실제 PR 작업](https://github.com/edwardkim/rhwp/actions/runs/49683915851/job/153040673432)의 체크아웃은 101초, 전체는 22분 39초였다. [산출물](https://github.com/edwardkim/rhwp/actions/runs/49683915851/artifacts/16949735936)을 전체 체크아웃 대조군과 비교했다. WASM·JS·Native CLI와 PNG 90개, 보호 문서 4개의 Native·WASM TSV 8개가 바이트 단위로 일치했다. Canvas 3/3쪽, 직접 PDF 3/3쪽, CanvasKit 8/8개를 통과했고 브라우저 참고 경고는 0/4쪽이었다. 페이지별 결과와 판정 지표도 동일했다.

검사 33건이 성공했고 6건은 조건부 생략됐다. PR 생성부터 [필수 집계](https://github.com/edwardkim/rhwp/actions/runs/49683916012/job/153054952507) 완료까지 27분 28초가 걸렸다. [#9911](https://github.com/edwardkim/rhwp/issues/9911)에서 후속 표본으로 실제 대기 시간과 러너 사용량을 평가한다.

[실행 시간 자료 게시](https://github.com/edwardkim/rhwp/actions/runs/49688561508/job/153056127508)에서 `published=true`를 확인했다. `sourceMergeSha`는 병합 SHA `5a3497d5162e55dc82561b3c2799dcd77670e51e`와 일치하며 [자료 커밋](https://github.com/edwardkim/rhwp/commit/e1f39f223be0702ac5d6b01a7f4ddac4a41986ef)에 반영됐다.
