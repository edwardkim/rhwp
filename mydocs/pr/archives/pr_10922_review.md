# PR #10922 리뷰 — 스타일 상속과 문서·개체 편집, 접근성·양식·태그 PDF 통합

## 최종 판정

**메인터너 보정 후 수용 가능 — 스타일 상속·편집·접근성·태그 PDF의 로컬 검증 완료.** 태그 링크의 공백 영역과 그림 선택 좌표를 보완했습니다. 입력 모듈 분리 뒤에도 양식 포커스와 선택 텍스트 전달을 유지했습니다.

통합 PR의 원격 CI와 병합 결과는 별도로 기록합니다.

## 접수 정보

| 항목 | 기록 |
| --- | --- |
| 원 PR·작성자·대상 | [#10922](https://github.com/edwardkim/rhwp/pull/10922) · @seo-rii · devel · 일반 PR |
| 검토 head의 원 PR 규모 | 99커밋 · 변경 파일 242개 · +36,063 / −2,432줄 |
| 원격 기록 | 2027-01-01 00:02:09 KST · OPEN · 병합 상태 `dirty` · 리뷰어 @jangster77 |
| 원 PR의 당시 검사 | 성공 29 · 건너뜀 43 · 실패 5 |
| 원 base → 검토 head | [`c0fc8c6cfe`](https://github.com/edwardkim/rhwp/commit/c0fc8c6cfe80fc2fa6aa626717eed815ebd336ce) → [`e1b85833db`](https://github.com/edwardkim/rhwp/commit/e1b85833db8fd83f19f5341a2edb3911530a316c) |
| 누적 체리픽 직후 | 11건 중 1번째 · [`3ea9663216`](https://github.com/edwardkim/rhwp/commit/3ea96632168f78807dc09ea1c03ce9fefdbb4364) |
| 비교 기준 devel | [`43babb2e50`](https://github.com/edwardkim/rhwp/commit/43babb2e501b1eccf084cdfd49b014925fb36baa) |
| 제품 보정 → 회귀·입력 추가 | [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) → [`d726da6ad8`](https://github.com/edwardkim/rhwp/commit/d726da6ad8c780cd4dc954d932379546e9041f8c) |
| 통합 검증 대상 | [`433d1be0f7`](https://github.com/edwardkim/rhwp/commit/433d1be0f729e59726faaa54cb5aa686b4f6418a) · 회귀 [`93681000e5`](https://github.com/edwardkim/rhwp/commit/93681000e53e1a7d37466c907396353ed6e7bb0f) · Native 수식 [`cafec37dfc`](https://github.com/edwardkim/rhwp/commit/cafec37dfcc13e31e1951c28c0c5687dfd09f0fc) |
| 관련 이슈 | 참조 · [#8701](https://github.com/edwardkim/rhwp/issues/8701) · [#10643](https://github.com/edwardkim/rhwp/issues/10643) |

<details>
<summary>체리픽 중 충돌을 조정한 8개 파일 · 기록 11건</summary>

| 경로 | 건수 |
| --- | --- |
| `src/native_host/editor.rs` | 4 |
| `src/wasm_api.rs` | 1 |
| `src/native_host/ime_edit.rs` | 1 |
| `src/document_core/tac_host_rows.rs` | 1 |
| `src/document_core/commands/object_ops/picture.rs` | 1 |
| `rhwp-studio/src/core/viewport-document-protocol.ts` | 1 |
| `rhwp-studio/tests/mutation-routing-guard.test.ts` | 1 |
| `src/renderer/layout.rs` | 1 |

</details>

## 변경과 검토 범위

[`cee2c23686`](https://github.com/edwardkim/rhwp/commit/cee2c236867cc829553424895d88bc90669a5279)에서 #11294의 입력 모듈 분리와 중첩 셀의 양식 주소 처리를 함께 유지했습니다. 중첩된 양식에서 포커스를 옮기거나 Enter로 확정하고 Esc로 취소하는 경로를 구분해 검사합니다.

스타일의 상속 관계와 문서에 저장되는 실제 모양을 분리하고, 읽기와 편집이 같은 문단을 가리키도록 연결한 변경입니다. 원 PR에서 확인된 검사 실패와 함께, 칸으로 옮긴 그림의 주소가 사라지거나 편집기 연결 전에 첫 탭이 유실되는 경우를 통합 과정에서 보완했습니다.

머리말·주석·캡션·중첩 칸의 문단 경로와 인라인 개체 앞뒤 위치를 대조했습니다. 읽기 경로를 편집에도 사용할 때는 이동 후 주소와 실제 편집 가능 여부를 다시 확인해야 합니다. 한글 조합 중 다음 글자 모양을 예약하는 단계와 입력을 확정하는 단계를 나누고, 여러 칸의 서식·계산식이나 같은 그룹의 라디오 단추를 바꾼 뒤 한 번에 되돌리는 범위를 살폈습니다.

부모 스타일에서 바뀐 속성은 자손에게 전달하되 자식이 명시한 값은 유지합니다. 글자·문단의 최종 모양은 표준 영역에 남고, 연결 관계는 HWP의 `/RhwpStyleLinks`와 HWPX의 `META-INF/rhwp-style-links.json`에 기록됩니다. 문서 읽기 순서와 태그 PDF가 공유하는 구조도 검토했습니다.

## 통합 보정과 이유

관련 조정 커밋 · [`3ea9663216`](https://github.com/edwardkim/rhwp/commit/3ea96632168f78807dc09ea1c03ce9fefdbb4364) · [`a63888ad22`](https://github.com/edwardkim/rhwp/commit/a63888ad22a3d81fd7da3e548905b14e200608a2) · [`aca921f773`](https://github.com/edwardkim/rhwp/commit/aca921f773fb94b5c8690807f9980bc16d195eb6) · [`508f36cee5`](https://github.com/edwardkim/rhwp/commit/508f36cee5f2ff49bd8037d6ab7950eaa27121f2) · [`e9e5a1c1e9`](https://github.com/edwardkim/rhwp/commit/e9e5a1c1e905a8189be0351c24ff43b52f35cf8a) · [`20d829078c`](https://github.com/edwardkim/rhwp/commit/20d829078c687f18da1cd83d61802a39143e25f5) · [`d60bfa9d23`](https://github.com/edwardkim/rhwp/commit/d60bfa9d23250a160c98b4439f0cf8e42087e380)

인라인 개체가 들어 있는 선택을 자르기 전에 `selection_has_objects`로 검사합니다. 스타일 변경 직전의 문단 모양을 재조판에 전달하고, 기존 본문 검색 검사에서는 `include_stories: false`를 명시했습니다. 편집·상속 검사는 공개 API와 Native FFI에서 재현하도록 옮겼습니다.

AppKit은 그림 편집을 시작할 수 있는 위치와 읽기 전용 조회를 구분합니다. 표 안에서는 맨 앞 그림의 칸 주소만 반환하고, 빈 칸을 누르면 표 뒤 개체가 선택되지 않도록 했습니다. Flutter는 컨트롤러 연결 전에도 읽기 정보를 제공하되 편집 동작은 연결된 뒤 노출합니다. [그림 선택과 첫 탭 분석](../assets/open_20261231/10922-analysis.md)

#11258을 반영한 뒤 Studio 양식·접근성 경고 네 곳을 `log.warn`으로 연결했습니다. 조합 입력을 복원할 때 글자와 선택 위치를 함께 갱신하는 동작도 유지했습니다. [로깅 변경과 충돌 해소](../assets/open_20261231/11258-analysis.md)

이전 구조 검사에서 검색 추출 결과가 `www.hancom. co.kr`로 나왔습니다. [태그 PDF 검사](../../../tests/cases/issue_10643_tagged_pdf.rs)는 쪽과 MCID가 같은 표시 문자열에서 TJ 간격이 만든 한 칸만 제외해 `www.hancom.co.kr`과 정확히 비교합니다. 실제로 인코딩된 내부 공백이나 잘못된 귀속은 이 검사에서 드러납니다. 주석에 기록한 URL도 그대로 비교합니다. 링크 수와 표식 중복, 소유 문단과 주석도 따로 검사합니다.

**검색 문자열 비교의 한계.** [검색용 문자열 비교](../../../tests/cases/issue_10643_tagged_pdf.rs#L627)는 링크 한 건에서 ASCII 공백을 모두 제거한 뒤 대조합니다. 검색 결과만 공백이 달라지는 경우는 이 비교로 검출할 수 없습니다. 실제 글자 사이 간격과 추출 중 어느 단계에서 공백이 생겼는지는 추가로 확인해야 합니다.

 [직접 PDF 검사](../../../tests/cases/direct_pdf_original_pictures.rs)의 E0063은 명령 생성 때 `tagged: false`를 명시해 기존 비태그 동작을 유지했습니다. 태그를 켠 검사도 남겼습니다. [원 PR과의 하락 원인 및 보정 전후 진단](../assets/open_20261231/print-boundary-recheck.md)

## 검증 입력과 결과

[통합 검증과 재사용 범위](../assets/open_20261231/README.md) · [쪽별 결과](../assets/open_20261231/pages.tsv) · [원 PR 동일 조건 대조](../assets/open_20261231/originals.tsv) · [확대 판독 자료](../assets/open_20261231/details.tsv)

관련 보정 커밋은 [`a41f53562a`](https://github.com/edwardkim/rhwp/commit/a41f53562a7feb8d7c42f528d42a88f3d1be908f) · [`cee2c23686`](https://github.com/edwardkim/rhwp/commit/cee2c236867cc829553424895d88bc90669a5279) · [`b7172803ad`](https://github.com/edwardkim/rhwp/commit/b7172803ad0b524c409f438e6a70e751dd5fed1f) · [`6d375a4979`](https://github.com/edwardkim/rhwp/commit/6d375a4979691a23e5e9d4593962f2760e2f1bd1)입니다.

[재열기와 인쇄 14쌍](../assets/open_20261231/print-10922.tsv)의 기준판 및 후보 PNG가 모두 동일했습니다. 최저 98.93%입니다. [잉크 영역](../assets/open_20261231/print-ink-10922.tsv)의 경고 7건도 양쪽이 같았습니다. PDF 가져오기 대조군 #101은 새 독립 Print로 계산하지 않았습니다. 원격의 기존 검사 실패와 통합 후보의 로컬 결과를 구분했습니다.

### 추가 대조 입력 · 2쌍 3쪽

`d726da6ad8`에서 저장소에 추가한 검증 자료는 HWP 10개, HWPX 17개, PDF 28개로 총 55개 파일, 2,573,563바이트입니다. 기존 #8960의 HWPX 한 개를 합쳐 28쌍, 인쇄본 86쪽입니다. 26쌍은 MCP 인쇄 영수증과 입력·PDF 해시, 출력 엔진과 모드를 대조했습니다. #10922의 두 쌍은 기여자의 인쇄 기록과 해시를 사용했습니다. `9d746173fd`는 테스트 코드만 변경해 아래 입력과 인쇄본을 유지합니다. 기존 제출표와 겹친 쪽은 다시 더하지 않습니다. 28개 PDF 중 한글 2020 출력 27개와 한글 2024 출력 1개는 모두 Hancom PDF 1.3.0.550입니다. 빈 문서에서 합성한 두 입력은 [포크의 검토 입력표](https://github.com/seo-rii/rhwp/tree/9cef117da4cffe64c9e9c0b91c00ab56416c556c/mydocs/pr/assets/issue_536/review-20261228-followup/print12)에 근거합니다. 두 건을 이번 MCP 재출력으로 기록하지 않습니다.

<details>
<summary>이 PR에 해당하는 입력과 인쇄본의 출처</summary>

`Hwp 2020 11.0.0.9172` · Hancom PDF 1.3.0.550 · PDF 1.4 · 포크 인쇄 대조

| 구분 | 입력 | 대응 PDF | 쪽수 |
| --- | --- | --- | --- |
| 빈 문서에 스타일 상속 예제 생성 | [`67-inherit.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/pr10922/67-inherit.hwpx) | [`67-inherit-hwpx-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/pr10922/67-inherit-hwpx-2020.pdf) | 1 |
| 빈 문서에 DRAFT 예제 생성 | [`98-100-draft.hwpx`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/tests/fixtures/pr10922/98-100-draft.hwpx) | [`98-100-draft-hwpx-2020.pdf`](https://github.com/edwardkim/rhwp/blob/d726da6ad8c780cd4dc954d932379546e9041f8c/pdf/pr10922/98-100-draft-hwpx-2020.pdf) | 2 |

</details>

### 출력 대조 조건

쪽수가 다른 자료는 기준 대비 증감에서 제외하고 후보와 인쇄본을 직접 대조합니다. 기여자의 원 제출값과 같은 조건으로 다시 실행한 원 PR의 값은 나눠 기록합니다.

Native Skia와 새로 빌드한 WASM Canvas2D는 입력·인쇄본·글꼴·도구 및 실제 렌더러를 고정해 전쪽을 대조합니다. 사용한 한컴 2020·2024 데스크톱 Hancom PDF Print의 제품·빌드·인쇄 기록을 대응시켰습니다. 2022 호환 조판 옵션은 PDF 출력 버전과 무관합니다. 초기 WASM에는 이전 차트 라이브러리가 섞여 최종 증거에서 제외합니다.

<details>
<summary>대조 입력과 인쇄본 17개 파일 · SHA-256 및 검토 커밋 대조</summary>

실문서 대조 목록의 SHA-256과 검토 후보에 포함된 Git 객체를 대조했습니다. ‘포함’은 해당 파일과 검토 커밋의 Git 객체가 같다는 뜻입니다. 출력 결과는 별도입니다.

| 대상 | 저장소 경로 | SHA-256 | 검토 커밋 |
| --- | --- | --- | --- |
| 구조·편집 | [`samples/2025 행정업무운영 편람(최종).hwp`](../../../samples/2025%20%ED%96%89%EC%A0%95%EC%97%85%EB%AC%B4%EC%9A%B4%EC%98%81%20%ED%8E%B8%EB%9E%8C%28%EC%B5%9C%EC%A2%85%29.hwp) | `40d6d05eac4d55bdc4b0c62c42d93af104d5123b447581246f36fd15de7bd46f` | 포함 |
| 구조·편집 | [`samples/21_언어_기출_편집가능본.hwp`](../../../samples/21_%EC%96%B8%EC%96%B4_%EA%B8%B0%EC%B6%9C_%ED%8E%B8%EC%A7%91%EA%B0%80%EB%8A%A5%EB%B3%B8.hwp) | `905454045ca2e236839a7cab59750678116d08af3db31dbf846819af355b8d15` | 포함 |
| 구조·편집 | [`samples/SO-SUEOP.hwp`](../../../samples/SO-SUEOP.hwp) | `b5e410d4972b988240eb79f462c75ab3f92ce3415af6ed7f411906cc7498396c` | 포함 |
| 구조·편집 | [`samples/basic/Textmail.hwp`](../../../samples/basic/Textmail.hwp) | `3ea41d01844dfe689c58c3aebc4193466df449b954b047c65e6289ded3e6f05c` | 포함 |
| 구조·편집 | [`samples/form-01.hwp`](../../../samples/form-01.hwp) | `75b6b8bb9121c6aeebf567aaa158ac7ec95caae597fd8a5ec7d4c84a25b927ac` | 포함 |
| 구조·편집 | [`samples/hwp3-sample11.hwp`](../../../samples/hwp3-sample11.hwp) | `51b743b2823a2df9b6fac243f56aebecedbbd02e2a8baad58ffc2e5a4e695f20` | 포함 |
| 구조·편집 | [`samples/hwpers_test4_complex_table.hwp`](../../../samples/hwpers_test4_complex_table.hwp) | `0f09725e42a361c5695b85a4d5bcb7325b9ae709a13ef6a4e9c7b312883f6e27` | 포함 |
| 구조·편집 | [`samples/hwpx/blank_hwpx.hwpx`](../../../samples/hwpx/blank_hwpx.hwpx) | `cf7291b4aab53f25b48df4fce83e33db636fea8600beed369a5eb34880c803ef` | 포함 |
| 구조·편집 | [`samples/hwpx/form-002.hwpx`](../../../samples/hwpx/form-002.hwpx) | `5ab8f7c368e02538f75f1cd2bd82bbd8de2f925a54ba7b38ec9395b2cdb804d4` | 포함 |
| 구조·편집 | [`samples/issue5599_oracle/3191107_leave_request_form.hwpx`](../../../samples/issue5599_oracle/3191107_leave_request_form.hwpx) | `0b250ddb5a578a6a278cbbc90779d2236fcfa454b9e455124d033bf9cec1df8b` | 포함 |
| 구조·편집 | [`samples/issue9216/regulatory-impact-nested-row-restart.hwp`](../../../samples/issue9216/regulatory-impact-nested-row-restart.hwp) | `cdd92b71a38fd74d6fa49f7a04a982e25698015547698e273e215a12a747d562` | 포함 |
| 구조·편집 | [`samples/kps-ai.hwp`](../../../samples/kps-ai.hwp) | `9b0fceb3d96956f27c893e15a72a1ad94f7ee005bd581381a1aadfcb1f57a7b9` | 포함 |
| 구조·편집 | [`samples/synam-001.hwp`](../../../samples/synam-001.hwp) | `1dce9356ec316407b6c684d5a11190a44bb26da643a7749626763e781ab0c13b` | 포함 |
| 부록 67-inherit | [`tests/fixtures/pr10922/67-inherit.hwpx`](../../../tests/fixtures/pr10922/67-inherit.hwpx) | `2e0c7fc373b373a3333b0a66b8e968eb209f60a534410e8dea5ea606d9106442` | 포함 |
| 부록 67-inherit-hwpx-2020 | [`pdf/pr10922/67-inherit-hwpx-2020.pdf`](../../../pdf/pr10922/67-inherit-hwpx-2020.pdf) | `f1792ec3792884639f719f9041b0510ca8f7afd1e0528aaad0cbe61c83ec1063` | 포함 |
| 부록 98-100-draft | [`tests/fixtures/pr10922/98-100-draft.hwpx`](../../../tests/fixtures/pr10922/98-100-draft.hwpx) | `df6bacbccd975d4c59f5d4365556f0ad50ae33a11b272b3e95e00e4b6de45345` | 포함 |
| 부록 98-100-draft-hwpx-2020 | [`pdf/pr10922/98-100-draft-hwpx-2020.pdf`](../../../pdf/pr10922/98-100-draft-hwpx-2020.pdf) | `dfe9821b927e39d2ce71c8d8ca29a43e44a7d02dee4105b4a3823ddbdc40a92d` | 포함 |

</details>


## 조판 원칙 준수 검토

| 검토 항목 | 검토 후보에서 검토 근거 | 판정 |
|---|---|---|
| 제출 전 로컬 검증과 PR 상태 | 원 PR 상태·고정 SHA, 로컬 명령·환경·종료 코드 | 충족 |
| 기존 이슈·해결 PR의 선행 분석 | #8701·#10643 및 포크별 변경 | 충족 |
| 구현 근거와 일반성 | 스타일 상속·선택과 양식·태그 PDF | 충족 |
| 측정·배치 일관성 | 글자 속성 상속과 그림 선택 영역 | 충족 |
| 리베이스 반영 PR의 기능 보존 | 새 기준판과 후보의 기능·출력 및 반영 PR별 영향 | 충족 |
| 최종 출력 소비 계약 | Native·AppKit·FFI·Flutter·Studio·확장·태그 PDF | 충족 |
| 분할·이어받기 계약 | DRAFT 두 쪽과 개체 편집 | 충족 |
| 줄 소속과 점유 높이 | 본문과 머리글·바탕쪽의 경계 | 충족 |
| 사례와 증거의 독립성 | 한컴 2020 스타일·DRAFT와 2022 PDF 가져오기 분리 | 충족 |
| 기준값 변경 | baseline·golden·허용치 diff 또는 변경 없음 | 충족 |
| 회귀 추가·변경의 선행 조건 | 검사 추가 전 양 경로 측정과 판독, 수정 전 실패·수정 후 통과 | 충족 |
| 90% 통과 후 확대 판독 | 부모·자식·손자와 두 쪽 DRAFT, 의견제출 요지 | 충족 |
| 주장과 검증 범위 | 원 주장별 직접 근거, 남은 차이와 제외 범위 | 충족 |

## 시각 증적과 남은 차이

| 문서 | 경로 | 쪽 | 후보 | 대조 |
|---|---|---:|---:|---|
| 67-inherit | native | 1 | 100.00% | [나란히](../assets/open_20261231/10922/67-inherit-native-001-review.png) · [겹침](../assets/open_20261231/10922/67-inherit-native-001-overlay.png) |
| 67-inherit | wasm | 1 | 100.00% | [나란히](../assets/open_20261231/10922/67-inherit-wasm-001-review.png) · [겹침](../assets/open_20261231/10922/67-inherit-wasm-001-overlay.png) |
| 98-100-draft | native | 1 | 100.00% | [나란히](../assets/open_20261231/10922/98-100-draft-native-001-review.png) · [겹침](../assets/open_20261231/10922/98-100-draft-native-001-overlay.png) |
| 98-100-draft | native | 2 | 100.00% | [나란히](../assets/open_20261231/10922/98-100-draft-native-002-review.png) · [겹침](../assets/open_20261231/10922/98-100-draft-native-002-overlay.png) |
| 98-100-draft | wasm | 1 | 100.00% | [나란히](../assets/open_20261231/10922/98-100-draft-wasm-001-review.png) · [겹침](../assets/open_20261231/10922/98-100-draft-wasm-001-overlay.png) |
| 98-100-draft | wasm | 2 | 100.00% | [나란히](../assets/open_20261231/10922/98-100-draft-wasm-002-review.png) · [겹침](../assets/open_20261231/10922/98-100-draft-wasm-002-overlay.png) |
| 101-fidelity | native | 1 | 98.93% | [나란히](../assets/open_20261231/10922/101-fidelity-native-001-review.png) · [겹침](../assets/open_20261231/10922/101-fidelity-native-001-overlay.png) |
| 101-fidelity | wasm | 1 | 98.95% | [나란히](../assets/open_20261231/10922/101-fidelity-wasm-001-review.png) · [겹침](../assets/open_20261231/10922/101-fidelity-wasm-001-overlay.png) |
| 101-editable | native | 1 | 98.93% | [나란히](../assets/open_20261231/10922/101-editable-native-001-review.png) · [겹침](../assets/open_20261231/10922/101-editable-native-001-overlay.png) |
| 101-editable | wasm | 1 | 98.95% | [나란히](../assets/open_20261231/10922/101-editable-wasm-001-review.png) · [겹침](../assets/open_20261231/10922/101-editable-wasm-001-overlay.png) |
| 101-fidelity-fresh | native | 1 | 98.93% | [나란히](../assets/open_20261231/10922/101-fidelity-fresh-native-001-review.png) · [겹침](../assets/open_20261231/10922/101-fidelity-fresh-native-001-overlay.png) |
| 101-fidelity-fresh | wasm | 1 | 98.95% | [나란히](../assets/open_20261231/10922/101-fidelity-fresh-wasm-001-review.png) · [겹침](../assets/open_20261231/10922/101-fidelity-fresh-wasm-001-overlay.png) |
| 101-editable-fresh | native | 1 | 98.93% | [나란히](../assets/open_20261231/10922/101-editable-fresh-native-001-review.png) · [겹침](../assets/open_20261231/10922/101-editable-fresh-native-001-overlay.png) |
| 101-editable-fresh | wasm | 1 | 98.95% | [나란히](../assets/open_20261231/10922/101-editable-fresh-wasm-001-review.png) · [겹침](../assets/open_20261231/10922/101-editable-fresh-wasm-001-overlay.png) |

### 검토한 항목과 판정 기준

- 구조 검사 입력 13종에서 공개 API, Native FFI, 문단 경로와 읽기 순서, 스타일 상속·해제·재열기, 선택 및 조합 입력, 양식과 undo 단위를 확인합니다.
- Swift·AppKit·Quick Look, Flutter, Studio와 확장 기능은 빌드와 실제 동작 범위를 나눠 기록합니다. 연결 전후 첫 탭과 표 안팎 그림 이동을 재현합니다.
- Native Skia에서 Link의 표시 원문과 검색용 공백 처리, `StructParent`와 태그 on/off, 원본 그림 내보내기를 다시 봅니다. 표준 인쇄 3쪽은 두 경로에서 원본·비교본별 경계 경고도 연결합니다.

- PDFium 96dpi, 2px 이웃 raw 실루엣의 두 자리 표시값을 기준으로 쪽별·경로별 98.00% 이상을 확인합니다. 원 PR보다 낮은 쪽은 차이의 크기와 관계없이 전후 값·원인·보정 내역과 다시 측정한 근거를 남깁니다. devel보다 2%p 넘게 하락한 쪽도 별도 표시합니다.

- 통합 담당자가 [정본 보호 기준](../../manual/verification/visual_verification_governance.md)과 후보를 쪽·경로별로 비교하고 미확인 입력과 하락 여부를 기록합니다. 점수와 별개로 실제 누락이나 잘못된 배치가 남았는지 확인합니다.

## Merge 후 contributor PR comment 계획

병합하면 검토한 원 head에 한국어 존댓말로 정식 COMMENT 리뷰를 남깁니다. 통합 PR, 병합 SHA와 CI URL, 보정 사유와 검사 결과, Visual Sweep 표와 병합 SHA로 고정한 이미지 및 남은 차이를 연결합니다. 게시 후 API로 본문과 표시 상태를 확인하고 개인·팀 리뷰 요청과 원 PR 상태를 정리합니다. 참조한 이슈는 일괄 종료하지 않습니다.

> 스타일 상속과 문서 편집, 접근성 기능을 함께 연결해 주셔서 감사합니다. 제안하신 공용 문단 경로를 유지하면서 그림을 옮긴 뒤에는 새 칸 주소를 사용하고, 편집기가 연결된 시점부터 첫 탭을 받도록 보완했습니다. 자식이 지정한 서식은 유지하며 다른 편집기에서 상속 정보가 사라질 가능성도 검토 기록에 남겼습니다. 태그 PDF에서는 검색할 때 추가될 수 있는 공백과 실제 그린 글자를 나누어 검사하고, 기존 그림 내보내기의 비태그 경로도 다시 확인했습니다.

위 표의 문서, 경로, 쪽 및 수치와 일치하는 이미지 쌍을 병합 커밋에 고정해 연결합니다. 대표 비교는 67-inherit 1쪽, 98-100-draft 1쪽, 98-100-draft 2쪽, 101-fidelity 1쪽, 101-editable 1쪽, 101-fidelity-fresh 1쪽, 101-editable-fresh 1쪽입니다.
