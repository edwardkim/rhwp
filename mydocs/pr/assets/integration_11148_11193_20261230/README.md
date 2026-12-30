# 표·수식·그림·편집 변경 22건의 통합 검증

## 재현 기준

검증 기준은 `b0540a9e58e4acf35e74bce091184591ba80a75b`이다. [원 커밋별 적용 내역](picks.tsv)에는 그대로 적용한 62건, 충돌을 해소한 6건, 동등한 변경을 확인한 2건, #11163의 작업과 겹쳐 제외한 선행 1건이 있다. 원 PR 번호와 통합판의 수용 범위는 아래 기록에 구분했다.

| 원 PR | 작성자 | 원본 head | 판정 | 검토 기록 |
|---|---|---|---|---|
| [#11148](https://github.com/edwardkim/rhwp/pull/11148) | kyu7002 | `07950adcbce5` | 메인터너 보정 후 수용 가능 | [검토](../../archives/pr_11148_review.md) |
| [#11152](https://github.com/edwardkim/rhwp/pull/11152) | anthem82 | `16ebc93b6e6c` | 승인 | [검토](../../archives/pr_11152_review.md) |
| [#11153](https://github.com/edwardkim/rhwp/pull/11153) | anthem82 | `3097c97195e1` | 승인 | [검토](../../archives/pr_11153_review.md) |
| [#11156](https://github.com/edwardkim/rhwp/pull/11156) | anthem82 | `778bce2632bb` | 승인 | [검토](../../archives/pr_11156_review.md) |
| [#11157](https://github.com/edwardkim/rhwp/pull/11157) | planet6897 | `60eccf794f6d` | 승인 | [검토](../../archives/pr_11157_review.md) |
| [#11160](https://github.com/edwardkim/rhwp/pull/11160) | planet6897 | `ce2c8cea8522` | 승인 | [검토](../../archives/pr_11160_review.md) |
| [#11162](https://github.com/edwardkim/rhwp/pull/11162) | planet6897 | `a21ac42c3e03` | 승인 | [검토](../../archives/pr_11162_review.md) |
| [#11164](https://github.com/edwardkim/rhwp/pull/11164) | planet6897 | `f2d5fa6e16ec` | 메인터너 보정 후 수용 가능 | [검토](../../archives/pr_11164_review.md) |
| [#11166](https://github.com/edwardkim/rhwp/pull/11166) | planet6897 | `ae98f3ea4834` | 메인터너 보정 후 수용 가능 | [검토](../../archives/pr_11166_review.md) |
| [#11169](https://github.com/edwardkim/rhwp/pull/11169) | planet6897 | `3c689df5bffe` | 메인터너 보정 후 수용 가능 | [검토](../../archives/pr_11169_review.md) |
| [#11171](https://github.com/edwardkim/rhwp/pull/11171) | planet6897 | `ca4168bb06e1` | 승인 | [검토](../../archives/pr_11171_review.md) |
| [#11173](https://github.com/edwardkim/rhwp/pull/11173) | planet6897 | `b18083b785fd` | 메인터너 보정 후 수용 가능 | [검토](../../archives/pr_11173_review.md) |
| [#11176](https://github.com/edwardkim/rhwp/pull/11176) | planet6897 | `d81e26f84072` | 메인터너 보정 후 수용 가능 | [검토](../../archives/pr_11176_review.md) |
| [#11177](https://github.com/edwardkim/rhwp/pull/11177) | Yongseok-2 | `7305cc77d128` | 승인 | [검토](../../archives/pr_11177_review.md) |
| [#11180](https://github.com/edwardkim/rhwp/pull/11180) | planet6897 | `9f24a6156b9f` | 메인터너 보정 후 수용 가능 | [검토](../../archives/pr_11180_review.md) |
| [#11181](https://github.com/edwardkim/rhwp/pull/11181) | planet6897 | `045019807a4d` | 메인터너 보정 후 수용 가능 | [검토](../../archives/pr_11181_review.md) |
| [#11183](https://github.com/edwardkim/rhwp/pull/11183) | seo-rii | `5f0bff90fbfd` | 메인터너 보정 후 수용 가능 | [검토](../../archives/pr_11183_review.md) |
| [#11184](https://github.com/edwardkim/rhwp/pull/11184) | seo-rii | `027cda300aea` | 승인 | [검토](../../archives/pr_11184_review.md) |
| [#11186](https://github.com/edwardkim/rhwp/pull/11186) | seo-rii | `d402920bc752` | 메인터너 보정 후 수용 가능 | [검토](../../archives/pr_11186_review.md) |
| [#11187](https://github.com/edwardkim/rhwp/pull/11187) | planet6897 | `d44988ed0bb4` | 승인 | [검토](../../archives/pr_11187_review.md) |
| [#11192](https://github.com/edwardkim/rhwp/pull/11192) | seo-rii | `19c1d622f9c0` | 승인 | [검토](../../archives/pr_11192_review.md) |
| [#11193](https://github.com/edwardkim/rhwp/pull/11193) | seo-rii | `331380378999` | 메인터너 보정 후 수용 가능 | [검토](../../archives/pr_11193_review.md) |

## 실행과 판정

- [빌드 식별자와 검사 기록](validation.json)에 원 PR별 head와 CI 상태를 기록했다. macOS에서 검토용 target을 따로 사용했다. 글꼴 격리 확인 후 release-test nextest 집중 234건, 전체 16,746건이 통과했고 전체 실행에서 43건을 건너뛰었다. native-skia 라이브러리와 23개 검사 묶음에서 4,288건(11건 제외), 문서 예제 8건(3건 제외), Studio 3,137건, 보호 검사 관련 Python 294건이 통과했다. Studio는 2건을 건너뛰었다.
- 포맷, Rust 검사 목록과 계층, 기본·WASM·workspace Clippy, workspace 빌드와 Studio 타입 검사를 통과했다. WASM은 macOS 로컬에서 `scripts/wasm-pack-locked.sh --target web --out-dir pkg --no-opt`로 별도 빌드했다. Docker 최적화 결과는 포함하지 않는다.
- 직접 인쇄 대조는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`다. 이후 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`에서 변경한 Rust 경로는 Studio 레이어 JSON의 선형 채우기 전달이다. 직접 그리는 Native와 WASM 인쇄 경로의 전쪽 대조를 유지하고 Studio에서는 변경한 코드로 화면과 인쇄를 다시 검사했다. [기여자 공통 검사](contributor/README.md)는 해당 기록에 표시된 코드로 두 경로를 빌드했다.
- #11200을 포함한 devel `1d9162a486336d29dbadf3197dd7fd5cad508943`과 코드 후보를 합친 트리는 `8b7f033c990b8f8a3545bb000c543351e6c4acc0`다. 표 배치 파일 두 개의 변화를 반영해 별도 빌드했다. [6,576쪽 대조](merge-11200.tsv)에서 입력·PDF·글꼴 공급·판정 조건을 확인했고 인쇄 점수와 출력 RGB가 모두 같았다.

- 기준판을 합친 뒤 표 앞줄과 휴먼명조의 줄 경계를 보정했다. 최종 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`로 [6,576쪽을 다시 검사](merge-refine.tsv)했다. 중간 빌드와 최종 빌드의 모든 인쇄 픽셀과 점수가 같아 기존 비교 이미지를 사용했다.

## 추가 원본과 반례

[추가 비교 564쪽](extra/scores.tsv)은 캄보디아 보고서 165쪽, 연구 보고서 69쪽, 5G 보도자료 5쪽, 통계청 업무계획 26쪽, 방과후학교 13쪽, 수식 문서 4쪽을 각각 두 경로로 출력했다. [인쇄 대조 조건과 한계](extra/README.md)에 원본과 기준 PDF, 글꼴 공급, 잔차를 기록했다.

## 한컴 인쇄 대조

[입력 102건](inputs.tsv)과 [인쇄본](print-ledger.tsv)은 한컴 2020 101건, 2024 1건이다. 96dpi, Visual Sweep의 2px 이웃 raw 실루엣을 소수 둘째 자리 표시값으로 판정했다. [전쪽 수치](scores.tsv)에서 Native와 fresh WASM은 각각 656쪽이며 최저 98.27%와 98.11%다. [기준판 쪽수 차이](base-page-counts.tsv)는 공통 쪽만 비교하고 없는 쪽은 빈칸으로 두었다. 후보와 인쇄본의 쪽수는 일치했다.

[제출 TSV 154개](submitted.tsv)에서 [제출값보다 낮았던 214건](recheck.tsv)을 [동일 조건의 원 PR 빌드](replayed-pages.tsv)와 비교했다. 같은 조건의 원 PR보다 낮아진 쪽은 없었다. 제출 환경과의 차이는 남아 있다. #11180의 제목 표에서는 가는 세로선 23픽셀이 달랐고 두 출력 모두 99.25%였다. #11181의 [35쪽 공급 실험](docs759/README.md)은 혼합 공급에서 0.02%p 하락한 결과도 포함한다. [검증 글꼴](fonts.tsv), [HY궁서B 검사](h2gsrb.tsv), [그림별 입력과 결과 해시](panels-audit.tsv)를 함께 기록했다.

[보호문서 24종](protected.tsv)의 5,264쪽은 공식 하한과 같은 환경의 기준판을 모두 유지했다. 중첩 표 7행, 농업직업교육 보고서 8행의 [상승분](differences.tsv)을 하한에 반영했다. [검증 집계](protected-validation.json)와 [세로줄 간격 분석](../../../tech/investigations/integration_11148_11193_20261230/agri-vertical.md)을 참조한다.

[구조 검사](structure.tsv)에서 표시한 9개 위치를 [비교 이미지와 겹침 그림](panels-audit.tsv)으로 다시 읽었다. #11160 제목과 개체, #11164 표지 글상자, #11169 본문과 꼬리말, #11180 테두리와 글머리표, #11181 제출문에서 글자가 사라지거나 본문이 겹친 곳은 없었다. [색상과 실루엣 검사](panel-metrics.tsv)를 함께 보존했다.

## Studio 화면과 인쇄의 차이

[Chrome 일반 열기](studio-ramp.json)에서 로컬 글꼴 1,651개를 확인했다. 102건마다 Canvas2D와 CanvasKit 기본·호환을 요청했다. CanvasKit 요청 204회 중 실제 CanvasKit 사용은 190회에서 196회로 늘었다. 필수 위반은 12건에서 0건이 됐다. 남은 8회는 New Gulim 2회, RHWP Hancom Legacy Equation 6회의 글꼴 준비 실패로 Canvas2D를 썼다. [66쪽 반복 검사](studio-11181-repeat.json)와 [sample16 추가 대조](sample16-screen.json)도 실제 경로를 구분했다.

[화면과 인쇄 비교](studio-screen-to-print.tsv)에서 편집 화면을 PDF에 바로 겹친 306건 중 68건은 98% 미만이었다. 이 68건을 모두 포함해 [인쇄 모드 156건](studio-print.tsv)을 따로 확인했다. 기본 환경의 미달은 보정 전 69건에서 11건으로 줄었다. #11180 제목 표 5쪽의 두 CanvasKit 출력은 보정 전 99.11%에서 99.10%가 됐다.

- #11173은 한컴의 그래픽 글꼴 선택을 맞췄다. #11187은 15쪽의 원 PR 선언으로 한컴의 대체 글꼴을 재현했다. #11180은 편집 중 셀 밖 내용을 표시하는 설정을 끄고 인쇄 시 잘림을 적용했다. 이 네 표본의 대조 12건은 99.44~100%였다. 일반 사용자 환경의 11건까지 자동으로 해결됐다는 의미는 아니다.
- #11186의 조직도는 [원본 글꼴과 선형 채우기](../../../tech/investigations/integration_11148_11193_20261230/studio-linear.md)를 구분했다. 원 PR의 편집본 중 제출 수치가 98% 미만이던 두 입력도 [편집·재저장](../../../tech/investigations/integration_11148_11193_20261230/11186.md)과 양쪽 인쇄를 확인했다.
