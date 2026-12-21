# PR #10622 리뷰 — 연결 글상자·WMF·보충 PUA 글리프

## 최종 판정

**메인터너 보정 후 수용 가능.** 공식 한컴 인쇄 전쪽 시각 검증, 보호문서 및 최종 일반 회귀·Native Skia 사전 검사를 완료했다. 통합 PR #10633 코드 head의 GitHub CI 성공 35개·생략 7개·실패 0개를 확인했다. [CI 결과](../assets/issues-oldest-batch15-20261222/code-ci.json). trailing 검증 뒤 병합한다.

## 접수 정보

| 항목 | 값 |
|---|---|
| 원 PR·작성자·base | [#10622](https://github.com/edwardkim/rhwp/pull/10622) / planet6897 / devel |
| 원 head | `28572dfba87c8abf1a31982bb779fe634f354c36` |
| 최신 기준 | `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60` |
| 통합 검토 브랜치 | `review/integration-20261222-batch15` |
| 최종 렌더링 소스 | `8397026e2cd8947b60c21fa40da54c5d38563b2d` |
| 리뷰어 | jangster77 |

| 원 커밋 | 체리픽 커밋 |
|---|---|
| `5592cf59eaaf3e6056dbeafdd74a737eea85b77e` | `a24581d7d116f692c381ca3670c4b192b66bd66e` |
| `a1b317eb0cea5f4cda9206b12cb85419a5abde45` | `ec73746edad055f4ea582dfa49e4165e30e2227f` |
| `42e731f0bfbba1a870fe1a596dd9444841879236` | `697a14135c9cfa1fd7ba9c2441f23f14c1137202` |
| `cdb3874b1893abf40c11b5bfb9317bbf0113506c` | `5af7f2e0a0f189045eba67e76a48642d27cdfbb6` |
| `6f5ccec0a4045c9b4094a780372c182197dc79ac` | `210638ec3969f5df7f9a8bbfd5779e31560262d2` |
| `28572dfba87c8abf1a31982bb779fe634f354c36` | `07c64cbc39678a3abe8d720812cdbc82c76adb2c` |

## 변경과 검토 범위

원 PR #10577·#10580·#10582의 수정과 IP 통계 보고서 202쪽을 검증한다. 원 PR의 WMF PATBLT 장치 좌표, 구형 글머리표의 폭과 캡션 사이 저장 줄간격, 거의 전체 JPEG 소스 창에 대한 한컴 2020 압축의 차이를 메인터너 보정했다. 보호 화학물질 보고서 91쪽의 반례에 따라 글머리표 적용 조건을 한정했다.

## 검증 입력과 결과

[메인터너 보정 분석](../assets/issues-oldest-batch15-20261222/pr10622/analysis.md) · 보정 커밋 `43a4e59574`, `278974501d`, `fb34028b3c`, `4fcc4f5e53`.

한컴 2020 Print 전 202쪽에서 Native 최저 98.58%, WASM 최저 98.62%, 두 경로의 98% 미만 0쪽이다. 원 제출 최저는 92.37%, 92.88%였다. 동일 환경 체리픽 직후와 비교해 Native 20쪽, WASM 21쪽이 상승했다. Native 하락은 0쪽이다. WASM 76쪽은 99.47%에서 99.46%로 0.01%p 차이가 생겨 별도 원인 검사를 했다. PDF 내장 이미지와 최종 후보 Print의 JPEG는 712×917 픽셀의 RGB 데이터가 완전히 같고 물리 프레임도 0.001px 이내로 일치한다. 이 값은 원본과 생성 이미지의 실제 정확한 대조에서 확인한 래스터 표본 차이이다.

원 제출 수치와 직접 비교하면 Native 54쪽, WASM 89쪽이 0.01~0.11%p 낮다. 현재 공급 글꼴 프로그램 해시가 원 제출과 다르며, 각 행에서 같은 환경 원 PR과 최종 후보의 차이를 함께 기록했다. [Native 202쪽 비교](../assets/issues-oldest-batch15-20261222/pr10622/native/comparison.tsv) · [WASM 202쪽 비교](../assets/issues-oldest-batch15-20261222/pr10622/wasm/comparison.tsv) · [공급 조건 및 메인터너 보정 분석](../assets/issues-oldest-batch15-20261222/pr10622/analysis.md).

| 쪽·변경 | Native 증적 | WASM 증적 |
|---|---|---|
| 76쪽 JPEG | [비교](../assets/issues-oldest-batch15-20261222/pr10622/native/review/review_076.png) | [비교](../assets/issues-oldest-batch15-20261222/pr10622/wasm/review/review_076.png) |
| 90쪽 JPEG | [비교](../assets/issues-oldest-batch15-20261222/pr10622/native/review/review_090.png) | [비교](../assets/issues-oldest-batch15-20261222/pr10622/wasm/review/review_090.png) |
| 93쪽 캡션 표 | [비교](../assets/issues-oldest-batch15-20261222/pr10622/native/review/review_093.png) | [비교](../assets/issues-oldest-batch15-20261222/pr10622/wasm/review/review_093.png) |
| 98쪽 JPEG | [비교](../assets/issues-oldest-batch15-20261222/pr10622/native/review/review_098.png) | [비교](../assets/issues-oldest-batch15-20261222/pr10622/wasm/review/review_098.png) |
| 127쪽 글상자 | [비교](../assets/issues-oldest-batch15-20261222/pr10622/native/review/review_127.png) | [비교](../assets/issues-oldest-batch15-20261222/pr10622/wasm/review/review_127.png) |
| 133쪽 글머리표 | [비교](../assets/issues-oldest-batch15-20261222/pr10622/native/review/review_133.png) | [비교](../assets/issues-oldest-batch15-20261222/pr10622/wasm/review/review_133.png) |
| 151쪽 WMF | [비교](../assets/issues-oldest-batch15-20261222/pr10622/native/review/review_151.png) | [비교](../assets/issues-oldest-batch15-20261222/pr10622/wasm/review/review_151.png) |
| 179쪽 보충 PUA | [비교](../assets/issues-oldest-batch15-20261222/pr10622/native/review/review_179.png) | [비교](../assets/issues-oldest-batch15-20261222/pr10622/wasm/review/review_179.png) |


## 시각 증적과 남은 차이

위 전쪽 비교표·대표 이미지와 최종 공통 검증을 함께 사용한다.

## 최종 공통 검증

[공통 분석](../assets/issues-oldest-batch15-20261222/README.md) · [보호문서](../assets/issues-oldest-batch15-20261222/protected-validation.json) · [최종 산출물 동일성](../assets/issues-oldest-batch15-20261222/final-routing-identity.json).

- 공식 대조 Native·fresh WASM 각각 전 247쪽, 98% 미만 0쪽.
- 보호문서 24문서·48 데이터셋·5,264행, 하락 및 누락 0행, 2행 상승.
- 최종 수식 라우팅 보정 뒤 원 PR의 모든 직접 비교 입력에서 전쪽 페이지 항목 동일성을 확인했다. 수식 재현의 각 3쪽 Native·fresh WASM PNG와 TSV도 바이트가 같다.
- 수정된 관계 회귀 focused 60건 통과. Studio TypeScript 검사와 npm test 3004건(기존 skip 2건), 실제 E2E 통과. Native Skia 라이브러리 2건과 CI 대응 21개 그룹 220건은 전부 통과했다. 공용 실행 파일 경합을 배제한 단독 전체 회귀 15,793건 모두 통과(기존 skip 43건). 모든 lint·release·workspace 빌드 통과. [최종 검증 기록](../assets/issues-oldest-batch15-20261222/local-validation.json).

## Merge 후 contributor PR comment 계획

원 기여자에게 반영 범위 및 보정 사유, 실제 한컴 인쇄본과 양쪽 전쪽 비교 결과를 한국어 존댓말로 설명한다. 통합 merge SHA 고정 이미지 및 CI 링크를 연결한다.
