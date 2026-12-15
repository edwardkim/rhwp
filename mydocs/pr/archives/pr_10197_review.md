# PR #10197 재검토 — 신·구조문 대비표의 쪽 경계와 병합 셀 안의 중첩 표

## 최종 판정

**메인테이너 보완 후 병합 완료.** planet6897 님의 [원 PR #10197](https://github.com/edwardkim/rhwp/pull/10197)과 보완을 담은 [수용 PR #10352](https://github.com/edwardkim/rhwp/pull/10352)가 모두 병합됐다. 2026-12-15 13시 36분 KST에 `devel`에 반영한 커밋은 [4f68f1cc8d5d9cd2daad69520623e3b793751025](https://github.com/edwardkim/rhwp/commit/4f68f1cc8d5d9cd2daad69520623e3b793751025)이다.

[최종 검증과 확대 그림](../assets/pr10197-recheck/maintainer/README.md) · [검사별 결과](../assets/pr10197-recheck/maintainer/checks.tsv) · [보완 계획](pr_10197_review_impl.md)

- 원 기여 `1a824f28f039595d6b6c4d0e713d397164c706b4`와 기준 `bb7d231c186acba178ac3467ab24dc684861ddb8`을 모두 포함한다. 최종 제품 소스 `eb91a4367b1f131f585110ae9b259472dd8ddfed`의 병합 시뮬레이션은 충돌이 없었다. 제출 커밋 `8d085cf9de825a677b1c94fe24ae815d1600f03a`의 트리와 실제 병합 트리는 `4dc0e5975643e79d2bc2a6b86969697d8eda7b63`으로 일치했다.
- 기여자가 고친 병합 칸 안의 중첩 표 이월을 유지했다. 첫 글꼴 식별은 `baacd7e665`, 한컴 2024 저장 줄의 공백 보존은 `cdae05532b`, Canvas의 글꼴 설정과 실제 윤곽 일치는 `eb91a4367b`에서 보완했다. 기준 빌드에서 41쪽이던 문서가 기여본과 보완본에서 모두 독립 인쇄와 같은 39쪽이 됐다. 5·14쪽의 제목 줄 경계, 7쪽에 걸친 [여는 괄호 12곳](../assets/pr10197-recheck/maintainer/brackets.png), [15~27쪽의 양 열](../assets/pr10197-recheck/maintainer/continuation.tsv)을 확인했다. 휴먼명조 TTF 명시 시 최저는 Native 98.21%, 최적화 WASM 98.23%다.
- [공급별 234행](../assets/pr10197-recheck/maintainer/target.tsv)에서 같은 조건의 보완 전과 비교해 하락이 없다. 제출자의 TSV와는 별도로 비교했다. 기존 조판 원칙 표에서 지적한 구현 일반성·줄 소속·측정과 출력의 불일치는 해당 반례와 정상 대조군에서 해소됐다. 기존 이체자 선택자와 후속 표의 좌표·소속을 포함해 관련 네 문서 202쪽씩을 대조했다. 전체 회귀 15,215건과 Native Skia 278건, 필수 빌드와 lint를 통과했다.
- [보호 문서 5,264행](../assets/pr10197-recheck/maintainer/protected-summary.tsv)은 같은 환경의 기준과 전부 같은 점수다. 하한 미달 640행 중 639행은 PNG도 동일하다. 농업직업교육 보고서 WASM 247쪽은 양쪽 99.95%로 하한 100.00%에 못 미치며 점 기호 두 곳에서 11픽셀이 다르다. 전체 보호 문서에서 [달라진 WASM 14쪽](../assets/pr10197-recheck/maintainer/wasm-changed.tsv)은 기호 윤곽이 달라졌다. 렌더 트리와 실루엣 점수는 유지됐다.
- 농업직업교육 보고서는 지정된 `MG.TTF`를 구하지 못해 Native와 브라우저에 서로 다른 로컬 파일을 사용했다. 다른 Native 11종은 실제 글꼴 환경과 정본의 조건에 차이가 있다. 추가 대조군 #10330·#10298의 1쪽은 같은 환경의 기준과 PNG가 같지만 98% 미만이다. 이 기존 차이와 글꼴 공급 조건은 이번 수용 PR에 한정해 승인받았다. 정본·허용치는 그대로 유지했다.
- [빌드와 테스트](https://github.com/edwardkim/rhwp/actions/runs/49460548195), [Render Diff](https://github.com/edwardkim/rhwp/actions/runs/49460547989), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/49460548167), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/49460547851), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/49460547847)가 성공했다. [최초 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/49460547123)은 작업 생성 전에 종료됐고, 제출 커밋과 기준 커밋이 같은 [최종 감사](https://github.com/edwardkim/rhwp/actions/runs/49464145663)가 성공했다. 수용 PR 본문에 셀프 리뷰를 기록하고 원 기여를 보존하는 일반 병합을 했다.
- [실행 시간 자료 게시](https://github.com/edwardkim/rhwp/actions/runs/49464440944)에서 `published=true`와 병합 SHA가 일치하는 `sourceMergeSha`를 확인했다. [게시 커밋](https://github.com/edwardkim/rhwp/commit/fb4a7339288aba78bb9cf358ea98b2b646d132e5)은 `fb4a7339288aba78bb9cf358ea98b2b646d132e5`이다.
- [자동 종료 작업](https://github.com/edwardkim/rhwp/actions/runs/49464440863)에서 종료 참조를 찾지 못했다. 수용 PR의 `Refs`로 연결된 [#10187](https://github.com/edwardkim/rhwp/issues/10187)과 [#10189](https://github.com/edwardkim/rhwp/issues/10189)는 병합 직후 열려 있어 증적 반영 후 직접 종료 대상으로 확인했다.

## 기여자 제출본의 보완 전 판정

아래 접수와 검토 항목은 보완 착수 전의 원인과 재현 기록이다. 최종 판단에는 위 보완 결과를 적용한다.

**머지 보류**

이전 요청의 핵심인 15~27쪽 중첩 표의 이월은 개선됐다. 그러나 7개 쪽에 걸친 제목 12곳에서 여는 괄호와 다음 글자가 겹친다. 휴먼명조 TrueType을 선택하면 제7조와 제17조도 한컴 2024의 줄 경계와 다르다. 현재 원 PR은 최신 devel과 충돌한다.

해제 조건은 양쪽 함수의 보존, 괄호 폭과 실제 글리프의 일치, 휴먼명조를 선택해도 유지되는 한컴 2024의 줄 경계, 기존 호환 모드의 보존이다. 변경한 커밋에서 집중 회귀와 대상 39쪽 전체의 두 출력, 관련 반례, 편람·정본 보호 검증 및 필수 검사를 다시 확인한다. 그 뒤 최신 head CI와 병합 가능 여부를 확인한다. 이번 판정에는 기존 차이 수용 예외가 없다.

## 보완 전 접수 정보

| 항목 | 확인 결과 |
| --- | --- |
| PR·작성자·대상 | [#10197](https://github.com/edwardkim/rhwp/pull/10197) · planet6897 · `task/10187-charoverlap-reset-trim` → `devel` |
| 리뷰어 | edwardkim. 2026-12-11 15:23 KST의 요청과 현재 지정을 확인했다. |
| 상태·규모 | 일반 Open PR, 73개 파일, +1,972 / −114. 2026-12-15 조회 기준 `CONFLICTING` 및 `DIRTY` |
| 연결 이슈 | [#10187 겹침 문단](https://github.com/edwardkim/rhwp/issues/10187) · [#10189 병합 칸](https://github.com/edwardkim/rhwp/issues/10189). 원 PR의 종료 대상이며 두 건 모두 열려 있다. |
| 원 head | `1a824f28f039595d6b6c4d0e713d397164c706b4`. [필수 CI](https://github.com/edwardkim/rhwp/actions/runs/49159091811/job/151236734446) 성공 |
| 검토 기준 | 공통 조상 `d7767f694049929ed9eeafd9748301ca71a8bab7`. 실제 기준 빌드의 소스는 `fe343f1ace828dbf96b79bd77b7d81864f515f65` |
| 로컬 검토본 | `d28e0056428552538db663482fb683dbc1e726fb`. 원 PR의 충돌을 해소한 검증용 트리다. |
| 마지막 확인 | 2026-12-15 01:55 KST. `a3a1f0e1527ca49c14a111a7f8e70061f14a9e29`까지 #10334·#10336·#10337이 추가됐다. 원 head의 충돌은 그대로다. 로컬 검토본과 최신 devel의 병합 트리 `1c852739476e552e8e5cd528b4b7dc35d8ddc75e`는 검토본보다 CI 설정·정책과 검사 8개 파일만 다르다. |

## 변경과 검토 범위

[앞선 보완 요청](https://github.com/edwardkim/rhwp/pull/10197#issuecomment-7614686489)은 글자 겹침 문단을 포함한 바깥 표의 쪽수 외에 15~27쪽 병합 칸 안의 중첩 표가 어떤 행에서 이어지는지도 확인하도록 한 것이다. [기여자의 답변](https://github.com/edwardkim/rhwp/pull/10197#issuecomment-7662712461)은 #10189의 이월과 전체 39쪽의 98% 기준을 모두 충족했다고 설명했다. 이 두 가지를 각각 검증했다.

- 원 PR의 `dce52b9262`에서 23쪽은 Native 29.26%, WASM 29.33%였다. 기여자는 `5337868f34`에서 보완하고 `1a824f28f0`에서 두 번째 리베이스를 했다. 본문은 앞 버전의 시각 자료를 재사용했다고 밝힌다.
- 원 PR과 `fe343f1ace`를 합치면 `src/renderer/layout.rs`에 충돌 한 곳이 있다. 검토용 로컬 커밋 `d28e0056428552538db663482fb683dbc1e726fb`은 해당 목록에 기존 이체자 선택자 함수 세 개와 기여자의 글리프 공급 함수 두 개를 모두 남겼다. 나머지 파일은 자동 병합된 트리와 대조했다. 원격 브랜치와 포크에 변경은 없다.
- 기존 회귀 #6714, #6935, #7032에는 새 구조체 필드의 빈 초기값만 추가됐다. 기존 기대값과 허용치에는 변경이 없다. 범위에 저장 형식, Studio UI, CI 정책 수정은 없다.

## 보완 전 시각 증적과 남은 차이

### 휴먼명조의 TrueType 선택

같은 글자와 같은 저장 줄을 대상으로 원본 서식, 실제 선택한 글꼴, 최종 줄의 끝을 비교했다. 기여자가 고친 14쪽 제17조의 규칙은 이 문서에서 굵은 HFT의 옛 전진 폭이 현재 프로그램과 다를 때 한컴 2024가 줄을 다시 나눈다는 것이다. 한컴 PDF의 해당 제목은 휴먼명조 CID TrueType이다.

| 문단 | 한컴 2024 Print | TTF를 명시한 로컬 검토본 | 같은 조건의 devel |
| --- | --- | --- | --- |
| 제7조 첫 두 줄 | 다음 각 / 호의 … 해당 평가 | 5쪽 다음 / 각 호의 … 해당 | 6쪽 다음 / 각 호의 … 해당 |
| 제17조 첫 두 줄 | 장은 본 / 지침의 적용 | 14쪽 장은 / 본 지침의 적용 | 16쪽 장은 / 본 지침의 적용 |

기존 devel도 두 문단에서 같은 줄바꿈을 보인다. 원 PR의 수정 범위 안에 남은 미해결 사례로 분류했다. 실제 휴먼명조 TTF를 단독으로 공급해도 재현했다. Native의 명시적 파일 13개에서 `HMKMM.TTF`만 제외하면 5쪽 99.66%, 14쪽 99.53%이고 같은 위치에 `HMKMM.otf`를 넣으면 99.98%, 99.85%다. 두 대조 실험은 원인을 한정하는 용도다.

[Native의 한컴·TTF·OTF 비교 그림](../assets/pr10197-recheck/typefaces.png)에서 위는 5쪽, 아래는 14쪽이다. [글꼴 SHA-256](../assets/pr10197-recheck/fonts.sha256)의 앞 13개가 명시 공급 순서이고 마지막 파일은 교체 대조용이다. 글꼴 파일은 포함하지 않았다.

### 재현과 코드 경로

`tests/cases/issue_10189_hancom2024_resupplied_glyph_rewrap.rs`의 `core()`는 2024 호환 여부만 선택한다. 별도 검사 사본에서 호환 모드를 정한 직후 아래 설정만 적용했다. 외부 글꼴 파일을 지정할 필요가 없다.

```rust
let env = rhwp::renderer::font_environment::FontEnvironment::from_json(
    r#"{"id":"reproduce-ttf-selection-pr10197","trueTypeFaces":["휴먼명조"],"substitutions":{},"preserveSourceMetrics":true}"#,
).unwrap();
core.set_font_environment(Some(env)).unwrap();
```

같은 Native 라이브러리에 연결한 진단용 검사 사본은 기본 4건 모두 통과했고 선택 시 3건 통과, 1건 실패였다. 실패한 검사는 `hancom2024_rewraps_the_bold_heading_paragraph_stored_with_wider_advances`다. [조건별 실측](../assets/pr10197-recheck/selection.tsv)에 실제 렌더 트리의 스타일과 제목 폭을 기록했다.

1. `src/renderer/style_resolver.rs`의 글꼴 결정은 여러 후보 이름을 쉼표로 이어 붙인다. 명시 TrueType을 선택하면 `font_families_original_glyph_metric_face`가 비워진다. 원본의 HFT 선언은 그대로다.
2. `src/renderer/layout/text_measurement.rs`에서 이 선택이 `TextStyle`로 전달된다. `legacy_font_advances.rs`의 `stored_bold_advance_program_changed`는 원본 메트릭 이름이 없으면 `font_family` 전체를 단일 이름과 비교한다. `휴먼명조,Haansoft Batang`은 이 비교를 통과하지 않는다. 굵은 13pt 제목의 실제 폭은 제7조에서 139.7→150.2px, 제17조에서 130.3→136.9px로 달라졌다.
3. `composer/reflow_helpers.inc.rs`의 `stored_rows_hold_retracked_bold`가 이 두 문단의 저장 줄을 다시 나눌 이유를 놓친다. 같은 글꼴이 첫 후보인지와 보조 후보에만 들어 있는지를 구별해야 한다. 원 프로그램의 HFT 굵기 전진을 유지하는 경우와 한컴 2020의 저장 줄 대조도 유지한다.

권고한 보완은 기존 `style_resolver::primary_font_name`을 활용해 실제 첫 글꼴을 비교하고, 선택 여부에 따른 글줄과 후속 행의 시작을 검사하는 것이다. 이 제안은 제품 코드에 적용하지 않았다. 폴백 목록에 이름이 포함되기만 해도 일치시키거나 특정 쪽 번호에 분기하지 않는다.

### 새 회귀 — 별표 제목의 여는 괄호

한컴 인쇄와 같은 쪽을 놓고 보니 15·22·28·33·37·38·39쪽의 총 12개 제목에서 여는 괄호 `【`와 다음 글자 `별`이 분리되어 보이지 않는다. 닫는 괄호는 보인다. 두 렌더러의 트리에는 여는 괄호가 있다. [인쇄본·Native·WASM 순서의 12개 확대 비교](../assets/pr10197-recheck/brackets.png)와 [장소별 좌표](../assets/pr10197-recheck/brackets.tsv)를 확인했다.

- [devel과 후보의 대응 제목](../assets/pr10197-recheck/bracket-controls.tsv)은 17→15, 24→22, 30→28, 35→33, 39→37, 40→38, 41→39쪽이다. [같은 제목의 전후 그림](../assets/pr10197-recheck/bracket-controls.png)은 첫 6행 Native, 다음 6행 WASM이며 각 행에서 devel과 후보를 두 쌍씩 나란히 놓았다. 기존 devel에서는 여는 괄호가 구분된다.
- [기여자가 제출한 15쪽의 첫 열](../assets/pr10197-recheck/submitted-bracket.png)도 왼쪽 Native와 오른쪽 WASM이 다르다. 제출된 브라우저 그림에서 같은 겹침을 볼 수 있어 로컬 충돌 해소만으로 생긴 차이로 볼 수 없다.
- 한컴 2024 PDF 15쪽의 왼쪽 제목은 `【`가 HCRBatang-Bold x=90.5, `별`이 휴먼명조 x=95.9px다. 검토본의 두 원점은 90.6, 96.1px다. 그런데 y=682~696px의 x=91~95px 구간에 회색조 값이 232 미만인 픽셀 수는 PDF 42개, Native·WASM 각 0개였다. 렌더 트리의 원점만으로는 이 결함을 검출할 수 없다.
- 출력에 쓴 `HANBatangB.ttf`(함초롬바탕 굵게)는 U+3010의 전진이 500/1000em이며 윤곽은 x=88~412다. `HBATANG.TTF`(한컴바탕)는 1024/1024em, x=736~1021이다. 공급 목록에 두 파일이 모두 있다. `layout/text_measurement.rs`의 `hancom2024_resupplies_glyph`는 함초롬바탕의 전진을 선택한다. 이 함수의 직접 소비는 폭 측정과 저장 줄 판정에서 확인됐다. 페인트가 같은 프로그램의 윤곽을 선택하는지는 추가로 확인해야 한다.
- 수정할 때 2024에서 확인된 0.5em 전진과 같은 글꼴의 실제 윤곽을 함께 사용한다. 2020에서 유지해야 할 전각 동작과 동일 문단의 다른 글꼴은 대조군으로 둔다. 괄호를 임의로 밀거나 원래의 전각 전진으로 일괄 환원하면 한컴의 줄 구성을 잃을 수 있다.

## 보완 전 검증 입력과 결과

- 검토본의 `samples/issue10187/pps_design_eval_guideline_comparison.hwp`와 `pdf/issue10187/pps_design_eval_guideline_comparison-2024.pdf`를 사용했다. 기여자가 제출한 한컴 2024 13.0.0.564, Hancom PDF 1.3.0.404의 인쇄본이다. 원 PR이 포함한 두 파일과 실행 사본을 바이트 단위로 대조했다. [대조군 포함 파일 목록과 SHA-256](../assets/pr10197-recheck/inputs.sha256)에 있는 6개 모두 검토 커밋의 Git blob과 일치한다.
- 두 소스 각각에서 `scripts/review_base_tools.py`로 Native Skia `release-test`와 최적화 표준 web WASM을 만들었다. [빌드 해시](../assets/pr10197-recheck/builds.tsv)를 확인했다. 호스트 Chrome의 Canvas2D로 쪽마다 새 캔버스에서 인쇄 프로필을 측정했다. 빌드 도중 종료된 실행의 WASM은 사용하지 않았다.
- `scripts/visual_sweep.py --silhouette-only --compat 2024 --dpi 96`으로 산출한 2px 실루엣 원값이다. [제출본과 공급 조건별 전쪽 비교](../assets/pr10197-recheck/page-comparisons.tsv) · [Native 원본](../assets/pr10197-recheck/native/ttf.tsv) · [브라우저 원본](../assets/pr10197-recheck/wasm/ttf.tsv). devel은 양쪽 모두 41쪽으로 인쇄본 39쪽과 불일치한다. 넘친 두 쪽을 제외해 점수를 산출하지 않았다.

| 조건 | 쪽수 | Native 최저 | WASM 최저 | 98% 미만 | 90% 미만·누락 |
| --- | ---: | ---: | ---: | --- | --- |
| 기여자 제출 TSV | 39 | 98.23% | 98.27% | 없음 | 없음 |
| 검토본, 휴먼명조 TTF | 39 | 91.90% | 92.03% | 양쪽 5·14쪽 | 없음 |
| 같은 검토본, 해당 파일 미지정 | 39 | 98.23% | 98.25% | 없음 | 없음 |
| 같은 검토본, 해당 파일을 OTF로 교체 | 39 | 98.24% | 98.26% | 없음 | 없음 |

| 해당 쪽과 검토 내용 | Native | WASM | 직접 확인 |
| --- | ---: | ---: | --- |
| 5쪽 제7조 | 95.73% | 95.71% | 첫 줄과 둘째 줄의 끝이 다르다. |
| 14쪽 제17조 | 91.90% | 92.03% | 첫 줄의 ‘본’이 둘째 줄로 이월된다. |
| 15쪽 행 경계 | 99.83% | 99.67% | 다음 행의 제목이 들어왔다. 제목의 여는 괄호가 겹친다. |
| 23쪽 두 열 | 99.99% | 99.96% | 양쪽이 ‘붙임’에서 시작한다. |
| 27쪽 마지막 조각 | 99.99% | 99.99% | ‘5. 성과품의 완성도’로 시작하고 마지막 본문이 들어온다. |
| 39쪽 종료 | 98.15% | 98.17% | 오른쪽 검토서 서명란이 남고 추가 쪽이 없다. |

[한컴·Native·WASM 순서의 경계 그림](../assets/pr10197-recheck/continuation.png)은 23쪽 위, 27쪽 위·아래다. [같은 순서의 직접 판독](../assets/pr10197-recheck/print-native-wasm.png)은 5·14·15·29·35·39쪽과 18쪽 산식이다. [양 열의 시작과 아래쪽 경계](../assets/pr10197-recheck/boundary.tsv)에서 15~27쪽 각 열의 첫 일곱 한글·영숫자를 PDF와 대조했다. 두 출력의 52행이 모두 일치했다. 이 비교는 전체 텍스트의 동일성을 주장하지 않는다. 27쪽 두 열의 마지막 글자 상자 하단은 702.4px와 689.7px이고 본문 하단은 718.1px다. 기존 devel 23쪽 왼쪽 열은 ‘5. 지침준수’부터 시작했다.

[대조군 전쪽 기록](../assets/pr10197-recheck/controls.tsv)은 한컴 2020 인쇄본에 해당하는 `--compat 2022`로 측정했다. #10331의 이체자 선택자 문서 5쪽은 Native 최저 99.37%, WASM 99.38%다. #10200의 HACCP 문서 72쪽은 각각 98.44%, 98.19%다. 두 문서의 총 154개 대조 쌍에서 devel과 검토본의 PNG 해시 및 쪽별 점수가 모두 일치했다.

`scripts/rust-test-suite-manifest.mjs --prepare`와 `--check --base-ref fe343f1ace828dbf96b79bd77b7d81864f515f65` 및 Node의 manifest 검사 24건을 통과했다. 격리 환경에서 `fc-list`가 노출한 글꼴은 `ttfs/opensource`의 5개뿐이다. `scripts/review_nextest.py`로 `--locked --cargo-profile release-test`를 지정한 [집중 회귀 94건](../assets/pr10197-recheck/focused.tsv)이 12개 실행 파일에서 모두 통과했다. 이 중 새 검사 13건은 #10187 한 건과 #10189 열두 건이다. 추가로 #10297의 미주 관련 검사, #7445의 원본 프로그램 소유 검사 등을 포함했다. 필터 밖 4,688건은 통과 건수에서 제외했다. 위 94건과 별도로 수행한 명시적 TrueType 진단에서 제17조 검사가 실패했다.

## 조판 원칙 준수 검토 당시의 기록

| 검토 항목 | 관측과 근거 | 판정 |
| --- | --- | --- |
| 제출 전 로컬 검증과 PR 상태 | 원 커밋 CI는 성공했지만 2차 리베이스 뒤 전쪽 증적은 이전 버전에서 가져왔고 최신 기준과 충돌한다. | 미충족 |
| 기존 이슈·해결 PR의 선행 분석 | #10187·#10189의 원 제출과 이전 보완 요청, 두 번의 리베이스, 독립 인쇄와 기존 devel을 대조했다. 기존 줄 경계와 새 괄호 문제를 구분했다. | 충족 |
| 구현 근거와 일반성 | 글자 겹침 제어의 전진과 저장 줄 끝의 간격을 구분했다. 다만 굵은 한글 재조판 조건에 폴백 글꼴 이름이 영향을 준다. | 미충족 |
| 측정·배치 일관성 | `measured_flow_controls`와 저장 줄 판정에서 겹침 글자를 한 칸으로 소비한다. 괄호는 선정한 폭과 화면 잉크가 일치하지 않는다. | 미충족 |
| 리베이스 반영 PR의 기능 보존 | #10331과 #10200 관련 직접 대조 결과는 위와 같다. 현 단계에서 새 기준 전체의 기능 검증까지 완료하지 않았다. | 미검증 |
| 최종 출력 소비 계약 | Native Skia와 Chrome Canvas2D에서 12개 괄호가 후속 글자와 분리되지 않는다. | 미충족 |
| 분할·이어받기 계약 | 대상 표에서 첫 조각은 `stored_plain_opening_row_frame`과 저장 개체 높이로 정해진다. 행의 누적 점유는 `stored_body_frame_row_box`에서 계산하며 첫 조각 뒤의 비끝 조각은 `nested_row_page_band`로 끝 행의 빈 영역을 줄인다. `nested_row_trims_after_fragment`의 결과는 `PageItem::PartialTable`을 거쳐 `table_partial.rs` 및 `table_layout.rs`로 이어진다. 15~27쪽 양 열의 시작, 27쪽 본문 하단, 29·35쪽의 아래 괘선과 39쪽 종료를 대조했다. | 충족 |
| 줄 소속과 점유 높이 | 기본 환경에서 재조판하는 문단이 명시 TrueType 환경에서는 저장 줄을 유지한다. 제17조의 첫 줄 끝에 ‘본’이 들어가지 않는다. | 미충족 |
| 사례와 증거의 독립성 | 공개 원문과 데스크톱 한컴 인쇄 PDF, 실제 TTF·OTF·미지정 조건, 파일 없이 실행하는 재현 검사를 구분했다. | 충족 |
| 기준값 변경 | 정본·golden·허용치의 변경이 없다. | 비해당 |
| 회귀 추가·변경의 선행 조건 | 대상 39쪽은 두 렌더러에서 90% 이상이다. 15~38쪽의 표 경계 고정 검사는 모두 98% 이상인 쪽에 있다. | 충족 |
| 90% 통과 후 확대 판독 | 첫 문단 끝, 괄호, 산식, 양 열의 시작과 마지막 줄을 비교했으며 실제 겹침이 남는다. | 미충족 |
| 주장과 검증 범위 | 실제 TTF를 선택할 때 모든 쪽이 98% 이상이라는 결과를 재현하지 못했다. 두 출력 모두 기존 줄 경계가 두 곳 남는다. | 미충족 |

이 검토는 수정 담당을 정하기 전의 재검토다. 대상 문서의 미해결 사례와 충돌이 있어 승인 절차를 보류했다. 전체 Rust 회귀·lint, 편람과 정본 보호 전쪽 검증은 충돌과 대상 문서를 보완한 최종 소스에서 수행해야 한다. 기여자의 이전 전체 검증을 현재 검토본에 전용하지 않는다.

## Merge 후 contributor PR comment 계획

[원 PR](https://github.com/edwardkim/rhwp/pull/10197)에 기여자의 저장 줄 경계와 병합 칸 보완 결과를 먼저 알린다. 충돌 해소 이후 휴먼명조를 명시했을 때의 5·14쪽 줄바꿈과 12개 여는 괄호에 대한 수정 이유를 구분한다. [한컴 2024 인쇄본](https://github.com/edwardkim/rhwp/blob/4f68f1cc8d5d9cd2daad69520623e3b793751025/pdf/issue10187/pps_design_eval_guideline_comparison-2024.pdf)과 [두 출력의 39쪽 측정표](../assets/pr10197-recheck/maintainer/README.md), 병합 커밋 및 CI 결과를 연결한다.

[Visual Sweep 절차](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따라 원 PR의 대표 1·14·23·35·39쪽과 보완 경계 5·15·27쪽의 Native·WASM 비교 그림 및 겹침 그림을 포함한다. 이 8쪽에서 자동 검토 후보는 각 0쪽이다. 2·3쪽은 글자 겹침 이슈의 비교 근거로 추가한다. [쪽별 픽셀 일치율·내용 픽셀 중심 보조값과 해시](../assets/pr10197-recheck/maintainer/review-pages.tsv)를 함께 제공한다. 1·2·3·35쪽의 그림은 이 후속 기록 커밋에 고정하고, 이미 병합된 그림은 코드 병합 커밋에 고정한다.
