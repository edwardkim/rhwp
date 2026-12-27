# PR #11006 검토 — Studio 표 편집과 쪽 나눔 7건, CI 저장소 전송 정체 시 재시도

## 최종 판정

**메인터너 보정 후 승인**. jangster77이 제출한 [통합 PR #11006](https://github.com/edwardkim/rhwp/pull/11006)을 [`e26926e2c9`](https://github.com/edwardkim/rhwp/commit/e26926e2c93443d461f2f1d96bddffe113ecd8ff)에서 `devel`에 병합했다. 착수 시 리뷰어가 없던 6건에 요청받은 [#11004](https://github.com/edwardkim/rhwp/pull/11004)를 더했다. [기여자 커밋 13개와 적용 커밋](../assets/integration_10966_11004_20261228/picks.tsv) · [구현 검토](pr_11006_review_impl.md)

|원 PR|기여자|검토 범위|검토한 원 커밋|최종 판정|
|---|---|---|---|---|
|[#10966](https://github.com/edwardkim/rhwp/pull/10966)|anthem82|Ctrl·Cmd로 표와 그림 복사|[9c51b3d02b](https://github.com/edwardkim/rhwp/commit/9c51b3d02b886098fd2467ea43204b029f71adb7)|[메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/e26926e2c93443d461f2f1d96bddffe113ecd8ff/mydocs/pr/archives/pr_10966_review.md)|
|[#10975](https://github.com/edwardkim/rhwp/pull/10975)|anthem82|본문·중첩 표의 계산식 결과 위치|[fb0cfd8dc0](https://github.com/edwardkim/rhwp/commit/fb0cfd8dc07bb1a7e14b7cfaa7c314562963d37a)|[메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/e26926e2c93443d461f2f1d96bddffe113ecd8ff/mydocs/pr/archives/pr_10975_review.md)|
|[#10976](https://github.com/edwardkim/rhwp/pull/10976)|anthem82|표 안쪽 가로선의 최소 높이|[4770df0169](https://github.com/edwardkim/rhwp/commit/4770df01697bcc60f3f34d4ad39ae0909f099389)|[메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/e26926e2c93443d461f2f1d96bddffe113ecd8ff/mydocs/pr/archives/pr_10976_review.md)|
|[#10983](https://github.com/edwardkim/rhwp/pull/10983)|anthem82|떠 있는 표를 다른 쪽으로 이동|[2d8a80976b](https://github.com/edwardkim/rhwp/commit/2d8a80976bae021143563897ff53b5b1b8353282)|[승인](https://github.com/edwardkim/rhwp/blob/e26926e2c93443d461f2f1d96bddffe113ecd8ff/mydocs/pr/archives/pr_10983_review.md)|
|[#10992](https://github.com/edwardkim/rhwp/pull/10992)|anthem82|표 칸에 한컴 문서 서식 붙여넣기|[44923c8049](https://github.com/edwardkim/rhwp/commit/44923c80494bc647522b9dade2e46112e369413f)|[메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/e26926e2c93443d461f2f1d96bddffe113ecd8ff/mydocs/pr/archives/pr_10992_review.md)|
|[#10994](https://github.com/edwardkim/rhwp/pull/10994)|seo-rii|노동조합 보고서의 마지막 출처 줄|[c9322731c9](https://github.com/edwardkim/rhwp/commit/c9322731c9e5fa9e20af967cac2575a45fff642c)|[승인](https://github.com/edwardkim/rhwp/blob/e26926e2c93443d461f2f1d96bddffe113ecd8ff/mydocs/pr/archives/pr_10994_review.md)|
|[#11004](https://github.com/edwardkim/rhwp/pull/11004)|planet6897|그림·큰 표·겹침 도형 뒤의 빈 쪽|[c8326ef407](https://github.com/edwardkim/rhwp/commit/c8326ef40750b15b3ebb418c40c07dd1e25f9e9f)|[메인터너 보정 후 수용 가능](https://github.com/edwardkim/rhwp/blob/e26926e2c93443d461f2f1d96bddffe113ecd8ff/mydocs/pr/archives/pr_11004_review.md)|

## 검증 범위

- [기준판](https://github.com/edwardkim/rhwp/commit/6bd5ec7e85958a73eb64086b8624e3a4d6e680b6)과 [최종 코드](https://github.com/edwardkim/rhwp/commit/f6c071c43d161d68b77876be982bd470f93eb013)를 대조했다. [검증한 PR 커밋](https://github.com/edwardkim/rhwp/commit/7507f2f176ffbbed008c5faebc5637807f626aba)에는 개별 검토와 증적을 추가했다.
- [로컬 검사](../assets/integration_10966_11004_20261228/local.md)에서 nextest 16,372건 통과, 43건 생략. Native Skia 라이브러리 4,038건과 통합 검사 222건, Studio 단위 검사 3,112건이 통과했다. [Chrome 편집 28건](../assets/integration_10966_11004_20261228/browser/README.md)과 [HWP·HWPX 반복 저장 20건](../assets/integration_10966_11004_20261228/roundtrip/README.md)을 검증했다. WASM은 Mac에서 로컬 잠금 빌드로 만들었다.
- [노동조합 보고서](../assets/integration_10966_11004_20261228/kli/README.md)의 발췌본은 HWPX로 저장하고 다시 저장해도 1쪽이다. [그림·표·도형 세 견본](../assets/integration_10966_11004_20261228/blank-pages/README.md) 5쪽은 Native와 fresh WASM 모두 100.00%로 표시됐다. 로컬 글꼴을 허용한 Studio의 [Canvas2D·CanvasKit·SVG 21개 화면](../assets/integration_10966_11004_20261228/consumers/README.md) 최저는 99.62%였다.
- [보호 문서 24종](../assets/integration_10966_11004_20261228/protected.tsv)의 두 경로 5,264행 중 5,263행이 정본과 같았다. [농업직업교육 보고서 WASM 211쪽](../assets/integration_10966_11004_20261228/agri211/README.md)은 정본 99.85%, 같은 Mac의 기준판과 후보는 모두 99.84%였다. 두 빌드에서 얻은 PNG가 일치해 이 환경에서 해당 쪽에만 같은 기준을 적용했다. 공식 정본은 유지했다.

## GitHub Actions

[통합 CI](https://github.com/edwardkim/rhwp/actions/runs/52158222125) 및 최신 커밋 검사 결과는 성공 34건 · 조건부 생략 7건이다. [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/52158222125/job/161294992676) · [CodeQL Rust](https://github.com/edwardkim/rhwp/actions/runs/52158221921/job/161285121636) · [Canvas 비교](https://github.com/edwardkim/rhwp/actions/runs/52158221928/job/161285070121) · [Adapter](https://github.com/edwardkim/rhwp/actions/runs/52158221954/job/161285055080) · [Proptest](https://github.com/edwardkim/rhwp/actions/runs/52158222028/job/161285060511) · [CI 영향 검사](https://github.com/edwardkim/rhwp/actions/runs/52161447347)

[초기 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/52158220670)은 검사 작업을 생성하지 못했다. 후속 정책 검사가 같은 커밋에서 성공한 뒤 병합했다. [전송 정체 분석과 실패 재현](../assets/integration_10966_11004_20261228/checkout.md)에 원 PR과 통합 검증 조건을 구분했다. Lint와 Archive A 로그에서 저속 감지 설정을 확인했다. 아래 시간은 GitHub의 checkout 단계 기준이며 Archive A~E는 모두 첫 단계가 성공해 후속 두 단계가 생략됐다.

| 작업 | checkout 단계와 소요 시간 |
|---|---|
| [Lint (fmt, clippy, WASM check)](https://github.com/edwardkim/rhwp/actions/runs/52158222125/job/161285157471) | 첫 단계 성공 · 408초 |
| [build-test-archive-a](https://github.com/edwardkim/rhwp/actions/runs/52158222125/job/161285157602) | 첫 단계 성공 · 241초 |
| [test-archive-b-shard-1](https://github.com/edwardkim/rhwp/actions/runs/52158222125/job/161285226919) | 첫 단계 성공 · 173초 |
| [test-archive-c-shard-1](https://github.com/edwardkim/rhwp/actions/runs/52158222125/job/161285227014) | 첫 단계 성공 · 220초 |
| [test-archive-d-shard-1](https://github.com/edwardkim/rhwp/actions/runs/52158222125/job/161285226951) | 첫 단계 성공 · 215초 |
| [test-archive-e-shard-1](https://github.com/edwardkim/rhwp/actions/runs/52158222125/job/161285226999) | 첫 단계 성공 · 173초 |

nextest [게시 로그](https://github.com/edwardkim/rhwp/actions/runs/52161671142)에서 병합 SHA가 일치하고 `published: true`인 것을 확인했다. [실행 시간 자료](https://github.com/edwardkim/rhwp/commit/07954b7d5eaa9d3cd3aea4b6220bec72043be503)가 게시됐다. CI 실행 정의가 바뀌어 검토 문서·오늘할일은 병합 후 옵션 2로 별도 반영한다.

## 후속 처리 범위

[#10965](https://github.com/edwardkim/rhwp/issues/10965) · [#10970](https://github.com/edwardkim/rhwp/issues/10970) · [#10971](https://github.com/edwardkim/rhwp/issues/10971) · [#10972](https://github.com/edwardkim/rhwp/issues/10972) · [#10973](https://github.com/edwardkim/rhwp/issues/10973) · [#10974](https://github.com/edwardkim/rhwp/issues/10974) · [#10982](https://github.com/edwardkim/rhwp/issues/10982) · [#10998](https://github.com/edwardkim/rhwp/issues/10998) 등 8건의 [자동 종료](https://github.com/edwardkim/rhwp/actions/runs/52161671140)를 확인했다. 각 이슈에 병합 근거를 남기고 원 PR 7건에 검토 결과를 게시한 뒤 종료를 확인한다. [#7944](https://github.com/edwardkim/rhwp/issues/7944)의 여러 칸 덮어쓰기·끼워 넣기는 남아 있다. [#10212](https://github.com/edwardkim/rhwp/issues/10212)는 이미 종료된 이슈다.
