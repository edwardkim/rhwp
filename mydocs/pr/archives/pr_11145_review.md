# PR #11145 리뷰 — 설치형 Native Skia의 원형 기호 공급

## 최종 판정

**승인**

일반 설치 경로를 격리한 Linux에서 원형 두 개와 PDF 글꼴 포함 여부를 확인했다. 원 PR 검토 판정과 통합 PR의 원격 CI는 별도로 확인한다.

## 접수 정보

| 항목 | 확인한 내용 |
| --- | --- |
| PR·작성자 | [#11145](https://github.com/edwardkim/rhwp/pull/11145) · seo-rii · devel. 기존 기여 이력이 있다. |
| 원 PR 검증 기준·제품 코드 | `00760157ba0ecaeef5ccdbd3857438ebd6e03cfe` → `08333008f0d2b9bd4fbecf5a59366bb0945b7665` |
| 원 head·규모 | `ccfb18b2bd48d4ce8713b80f5f3887d11bde4c13` · 4커밋 18파일, +771/−4 |
| 체리픽 순서 | `284a84dcd53a` → `a337a68d1144` → `181b11fe1c6c` → `46594b188d30` |
| 접수와 이슈 | 일반 PR, MERGEABLE, 리뷰어 미지정 후 jangster77 지정. 원 PR은 [#11112](https://github.com/edwardkim/rhwp/issues/11112) 종료를 요청했다. |

[구 head의 manifest 오류](https://github.com/edwardkim/rhwp/actions/runs/52517690756/job/162479216849) 이후 원 기여자가 회귀를 Native 통합 검사로 옮겼다. 최신 head의 [Native Skia](https://github.com/edwardkim/rhwp/actions/runs/52525200484/job/162504734298)와 [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/52525200481)는 성공했다. [프런트엔드 패키지 검사 재실행](https://github.com/edwardkim/rhwp/actions/runs/52525200484/job/162541213517)도 성공했다. 통합 PR의 CI와 병합 조건은 별도 확인한다.

## 변경과 검토 범위

충북 보육교직원 보수교육 일정 안내의 1쪽 ‘2026년 주요 변경사항’ 앞 기호 두 개는 U+F06D에서 표시용 U+1F53E로 매핑된다. 설치형 CLI에 Noto Sans Symbols2가 없으면 원 대신 교차한 네모가 나왔다. 저장소 안에서는 외부 글꼴이 공급될 수 있어 전쪽 수치만으로 설치형 문제를 판단할 수 없다.

원 변경은 사용자 경로·설치 패밀리·번들에 후보가 모두 없을 때만 기존 Noto Sans Symbols2 TTF를 메모리에서 읽고 캐시한다. Native Skia와 Direct PDF가 같은 선택을 사용한다. Cargo 포함 목록과 두 패키지 정책 파일에서 TTF가 선언되고 `assets/fonts/licenses/NotoSansSymbols2-OFL.txt`도 라이선스 패턴에 포함된다. 기호 수급이 없는 설치 환경에만 적용하므로 원 변경을 채택할 근거가 있다. 별도 제품 코드 보정은 하지 않았다.

- C1 Linux `release-test`·`native-skia`에서 `issue_8153_symbol_fallback` 세 검사가 모두 통과했다. 이 중 격리 자식 프로세스는 U+1F53E, U+1F878, U+1F8AD를 대조한다.
- 첫 검사는 Fontconfig에서 해당 글꼴을 숨겼어도 `strace`에서 PNG와 PDF 모두 시스템 TTF 열기 9회가 확인돼 설치형 판정에서 제외했다.
- Linux에서 시스템 글꼴 경로를 격리한 뒤 저장소 밖 작업 디렉터리에서 웹폰트를 끄고 1쪽을 `export-png`와 `export-pdf --backend direct`로 내보냈다. 기호 파일 열기는 PNG·PDF 모두 0회였고, `--font-path`를 준 대조에서는 각각 5·6회였다. 두 PNG의 SHA-256은 `85ce894ef9687aa88389108a1c4b251c093bb5e675e0101098c6218070d9bb51`로 같았다. 두 직접 PDF에서 Noto Sans Symbols2가 내장됐고 U+1F53E가 각각 두 개 추출됐다.
- 격리 실행의 다른 한글 글꼴 준비 경고는 남았다. 아래 전쪽 표에는 별도 글꼴 공급을 사용했다. C1의 Native·WASM과 한컴 인쇄에서 위쪽 회색 상자의 첫 두 줄 앞은 원형이고 아래 ‘교육과정’·‘교육구분별’ 앞은 네모다. 원의 획 굵기와 일부 ‘붙임’의 글꼴 무게 차이는 남았다.

## 전쪽 시각 검증

- [chungbuk-childcare-schedule-2026.hwpx](../../../samples/hwpx/korean-public-institutions/chungbuk-childcare-schedule-2026.hwpx) SHA-256 `6a9a14ff62f383e1bddc198a1b57dba2afb0a51d8e17bde564bf44dec18d17ca`
- [chungbuk-childcare-schedule-2026-hwpx-2020.pdf](../../../pdf/hwpx/korean-public-institutions/chungbuk-childcare-schedule-2026-hwpx-2020.pdf) SHA-256 `e01ba0b29d88e548a7c135ad8dd90ad095bc2c027220a480af179b1849004924`
- 위 두 파일은 검토 트리에 포함됐다. [원 PR의 비교 기록](../assets/issue_11112/comparison.json)과 파일 해시를 대조했다. PDF는 `pdfinfo` 기준 Hwp 2020 11.0.0.9172, Hancom PDF 1.3.0.550, 6쪽이다.
- Print, 조판 세대 2022, 96 DPI, 2px 이웃의 raw 실루엣(%)을 썼다. 각 쪽은 같은 번호끼리 대응한다. 쪽별 JSON에서 raw 열을 두 자리로 기록했다. 같은 Mac에서 글꼴 31개를 지정하고 `scripts/visual_sweep.py --file-target chungbuk-childcare-schedule-2026 <HWPX> <PDF> --compat 2022 --dpi 96 --page-workers 2 --embed-fonts=full`에 Native의 `--rhwp-bin`, WASM의 `--wasm-pkg`를 버전별로 고정했다. WASM은 로컬 `--no-opt` 빌드다.
- 통합 기준은 `7acbe9e8bfa7bffbaae3a022d18a38016ab0e3b1`, C1은 원 PR들을 체리픽한 `7f5733bd4d931564ec60ea7857ce62196c42d9e3`의 제품 코드다. C2는 C1에 후속 수정을 포함한 중간 빌드다. 빌드 시작 시 Rust 변경분의 SHA-256은 `8257163a3ab6aab7a341a14e46ee81c4d3feda2b5dddb1ceb8ba3e1fc7fb1352`다.

| 원 PR 1쪽 증거 | 제출 TSV | 나란히 보기 | 겹쳐 보기 |
| --- | --- | --- | --- |
| Native | [전쪽](../assets/issue_11112/native/silhouette.tsv) | [review](../assets/issue_11112/native/p001-review.png) | [overlay](../assets/issue_11112/native/p001-overlay.png) |
| WASM | [전쪽](../assets/issue_11112/wasm/silhouette.tsv) | [review](../assets/issue_11112/wasm/p001-review.png) | [overlay](../assets/issue_11112/wasm/p001-overlay.png) |

## 통합 검증

기준판 `7acbe9e8bf`와 통합 후보 `f03abe846985e78789bd5e01d53982329dcc611f`를 비교했다. [검사별 결과](../assets/integration_11130_11146_20261229/README.md)에서 실제 실행한 경로와 범위를 확인할 수 있다.

[쪽별 결과](../assets/integration_11130_11146_20261229/claims.tsv) · [원본과 한컴 인쇄본, 글꼴 공급 해시](../assets/integration_11130_11146_20261229/inputs.json) · [검토 그림 목록](../assets/integration_11130_11146_20261229/panels.tsv) · [보호문서 대조](../assets/integration_11130_11146_20261229/protected.tsv)

| 경로 | 쪽수 | 최저 일치율 | 확인 쪽 | 통합 기준 | 통합 후보 | 그림 |
| --- | ---: | --- | ---: | ---: | ---: | --- |
| [Native Skia](../assets/integration_11130_11146_20261229/images/native/chungbuk-childcare-schedule-2026/silhouette.tsv) | 6 | 5쪽 99.93% | 1 | 99.97% | 99.97% | [나란히](../assets/integration_11130_11146_20261229/images/native/chungbuk-childcare-schedule-2026/review_001.png) · [겹쳐서](../assets/integration_11130_11146_20261229/images/native/chungbuk-childcare-schedule-2026/overlay_001.png) |
| [fresh WASM Canvas2D](../assets/integration_11130_11146_20261229/images/wasm/chungbuk-childcare-schedule-2026/silhouette.tsv) | 6 | 1쪽 99.89% | 1 | 99.89% | 99.89% | [나란히](../assets/integration_11130_11146_20261229/images/wasm/chungbuk-childcare-schedule-2026/review_001.png) · [겹쳐서](../assets/integration_11130_11146_20261229/images/wasm/chungbuk-childcare-schedule-2026/overlay_001.png) |

## 공통 조판 원칙

| 검토 항목 | 판정 | 근거 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 충족 | 일반 PR. 위 head와 접수 이력 및 [통합 검증 기록](../assets/integration_11130_11146_20261229/README.md)을 대조했다. |
| 기존 이슈·해결 PR의 선행 분석 | 충족 | 위 접수 정보의 원 PR, 관련 이슈, 기준판·후보 관찰을 대조했다. |
| 구현 근거와 일반성 | 충족 | 기존 공급 후보가 없을 때만 패키지의 글꼴을 사용한다. 명시 경로 공급을 별도 대조했다. |
| 측정·배치 일관성 | 충족 | 공통 글꼴 선택을 쓰는 Native Skia와 직접 PDF의 기호를 확인했다. |
| 리베이스 반영 PR의 기능 보존 | 비해당 | 이 변경은 해당 경로를 수정하지 않는다. |
| 최종 출력 소비 계약 | 충족 | [실행 경로](../assets/integration_11130_11146_20261229/studio.json)와 아래 출력별 검증을 분리했다. |
| 분할·이어받기 계약 | 비해당 | 이 변경은 해당 경로를 수정하지 않는다. |
| 줄 소속과 점유 높이 | 비해당 | 이 변경은 해당 경로를 수정하지 않는다. |
| 사례와 증거의 독립성 | 충족 | [입력 해시](../assets/integration_11130_11146_20261229/inputs.json)와 한컴 인쇄본을 사용했다. |
| 기준값 변경 | 비해당 | 공식 하한과 허용치를 유지했다. |
| 회귀 추가·변경의 선행 조건 | 충족 | 위 기준판의 실패와 대조한 검사 묶음은 `issue_8153_symbol_fallback`다. |
| 90% 통과 후 확대 판독 | 충족 | 첫 두 줄의 동그라미 두 곳을 표 아래 사각형 기호와 구별했다. |
| 주장과 검증 범위 | 충족 | 일반 설치 경로를 격리한 Linux에서 원형 두 개와 PDF 글꼴 포함 여부를 확인했다. |

## 범위와 병합 후 처리

동명 설치 글꼴에 특정 글리프만 빠진 경우는 이 분기에 들어가지 않는다. WASM에 기호 글꼴을 따로 주지 않을 때의 기존 네모도 이번 Native 수정 범위 밖이다. Cargo 패키지 목록에서 TTF와 OFL 문서가 모두 확인됐다. Linux에서 `cf9cb8f55a`의 세 회귀와 글꼴 격리 검사를 통과했다. 이후 Rust 변경은 WMF 변환기 `xor_mask.rs` 한 파일에 한정되어 글꼴 공급 경로의 Linux 결과를 재사용했다.

병합 후 원 head에 추가 변경이 없는지 확인하고 기여자에게 병합 커밋, CI, 같은 커밋에 고정한 비교표와 review·overlay를 연결해 확인한 범위와 남은 차이를 설명한다. 원 PR과 #11112의 종료 여부는 각각 확인한다.

## Merge 후 contributor PR comment 계획

[Visual Sweep 게시 기준](../../manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 chungbuk-childcare-schedule-2026 1쪽, chungbuk-childcare-schedule-2026 5쪽을 대상으로 Native·fresh WASM의 [쪽별 값](../assets/integration_11130_11146_20261229/claims.tsv)과 [원본 검토 그림 및 수치](../assets/integration_11130_11146_20261229/panel-metrics.tsv)를 제시한다. 이 문서의 원 PR 성과와 보정 여부를 먼저 설명한다. 통합 PR, 병합 SHA, CI와 함께 실루엣·픽셀 일치율·시각 정확도 근사값, 98% 미만 쪽수와 육안 판정을 적는다.

병합 SHA로 고정한 review와 overlay의 바이트와 표시를 확인한다. 지정 리뷰어가 원 PR에 Comment 리뷰로 게시하고 API와 화면에서 본문과 이미지를 다시 확인한다.

## 통합 PR 검사

[통합 PR #11159](https://github.com/edwardkim/rhwp/pull/11159)의 [코드와 검토 기록](https://github.com/edwardkim/rhwp/commit/bbcba8899502151888f206b2edb948b90fc955b5)에서 성공 35건, 건너뜀 7건, 중립 0건을 확인했다. [CI 실행 범위 판정](https://github.com/edwardkim/rhwp/actions/runs/52574326233)도 성공했다. [전체 검토 기록](pr_11159_review.md)에 개별 실행과 병합 후 처리 범위를 기록했다.
