# 대형 표의 반복 계산과 쪽 경계 검증

[문서 이슈 1094](https://github.com/planet6897/rhwp-issue-docs/issues/1094)의 관세율표와 기존 규제영향분석서 두 건을 비교했다.
[기존 두 문서의 인쇄 기록](../../../../pdf/docs1094/README.md), [관세율표 원본과 자동 간격](../../../../pdf/docs1094/34105.md),
[공유선과 줄 끝](../../../../pdf/docs1094/34105-wrap.md), [편람의 기호 대체](../../../../pdf/docs1094/handbook-272.md)는 단계별 기록이다.
이 문서의 수치는 리베이스 후 다시 측정한 결과다. 기존 기록의 SHA는 리베이스 전의 값이다.

## 시간과 쪽수

Linux에서 기준과 후보를 같은 release-test 설정과 Native Skia로 빌드했다.
각 명령에 원본과 `--json`을 전달하고 SVG는 별도 폴더로 내보냈다. 명령별로 기준과 후보를 차례로 한 번씩 측정했다.
다른 빌드·검증도 진행 중이었으므로 초 단위 경과 시간은 참고값이다. 시각 검증 전용 글꼴 설정은 사용하지 않았다.

| 입력 | 쪽수 | info (초) | export-svg (초) | layout-anomaly (초) |
|---|---:|---:|---:|---:|
| 34105.hwp | 920 → 918 | 341.97 → 121.27 | 1226.86 → 449.78 | 433.69 → 196.48 |
| 73498.hwp | 56 → 56 | 0.62 → 0.63 | 6.26 → 6.33 | 1.68 → 1.68 |
| 82846.hwpx | 20 → 20 | 1.05 → 1.07 | 7.49 → 7.28 | 4.34 → 4.15 |

34105의 SVG는 1~918쪽이 모두 있고, 후보의 빈 쪽·영역 이탈·넘침·겹침 신호는 0건이다. SVG 내보내기에는 한양신명조 웹폰트 준비 경고가 남았다.
73498과 82846의 SVG 76쪽과 두 문서의 이상 진단 JSON은 기준과 바이트 단위로 같다. 각각 1·2·27·28쪽과 1·2쪽에 기존 넘침 신호가 있다.
3107475는 원본을 확보하지 못해 이 이슈를 열어 둔다.

## 측정과 배치

아래 경로는 `src/renderer/` 기준이다. 원본 저장 줄을 보존하는 표가 주 대상이다. 수동으로 만든 줄 정보로 저장값 수용 조건을 넓히지 않았다.

| 확인 항목 | 구현 경로와 반례 | 독립 인쇄본과 대조한 결과 |
|---|---|---|
| 첫 조각과 앞 행의 높이 | `float_placement/stored_span_opening.rs`의 서로 다른 두 열에서 줄이 재시작하는 행을 `height_measurer.rs`와 표 배치에서 사용한다. `layout/table_layout/stored_text_frame_owner.rs`에서 앞 행마다 셀 높이의 최댓값을 한 번만 모은다. 누락된 행과 앞에서 걸친 병합 셀은 인증하지 않는다. | 표를 빌린 동안에만 첫 높이를 재사용한다. 중첩 표와 재조판 여부를 구분한다. 기존 73498·82846의 분할 위치와 출력은 유지됐다. |
| 문단 끝 두 줄 | `layout/table_layout.rs`의 `advance_row_cut_inner`에서 유효한 저장 재시작과 외톨이 줄 보호가 있고 마지막 두 줄을 함께 수용할 수 없을 때 컷을 보존한다. | 34105의 347행 2열(0부터 시작)은 26쪽 12줄과 27쪽 2줄이다. 앞서 800행으로 줄인 진단본의 세 번째 컷은 13 → 12, 소비 높이는 350.133 → 322.400px였다. 원본 27쪽은 ‘0302.91호’로 시작하며 두 번째 줄 뒤에 다음 품목이 이어진다. |
| 병합 셀의 시작과 종료 | `typeset/table/scan/runner/row_step.rs`에서 일반 셀의 `probe_band`와 병합 셀까지 포함한 `stored_complete_source_row_content_fits`가 모두 들어가는 이어진 조각만 수용한다. 내용이 남으면 저장 재시작이 필요하다. 첫 조각은 호스트의 저장 경계를 유지한다. | 64쪽 758행의 선언 높이 70.8px 중 43.28px를 `consumed`와 `end_row_height_override`에 반영한다. 병합 셀 두 곳의 유닛 0을 소비해 65쪽은 1부터 시작한다. ‘번 호’가 반복되지 않고 남은 물리 영역과 ‘호’·‘소호’가 이어진다. |
| 공백과 수용 한계 | `layout/table_layout/empty_line_flow.rs`에서 유일한 공백 한 줄과 안 여백을 계상한다. 개체 뒤 빈 꼬리는 제외한다. 저장 한 줄도 `row_content_fits_page_rest`로 원본 단위의 동일한 경계를 사용한다. | 154쪽 끝은 1300 + 282 HWPUNIT가 남은 1559보다 커서 155쪽으로 이월한다. 366쪽 끝의 1582 HWPUNIT 동률에서도 이월하며 367쪽은 ‘3920 73’으로 시작한다. 918쪽 마지막 ‘기타’와 ‘무세’ 뒤에 빈 쪽이 없다. |
| 종료 행의 높이와 배치 | `layout/table_layout/stored_span_content.rs`에서 현재 끝 행에 닫히는 병합 셀만 기존 순서로 합산한다. 시작 컷이나 시작 높이가 이미 지정된 이어받기 셀은 중복 계산하지 않는다. | 기존 #10185의 마지막 줄, 그림 이월, 빈 영역, 후속 문단과 꼬리말 검사 및 HACCP 72쪽을 대조했다. |
| 공유선과 문자 간격 | `merge_edge_slot`이 우선한 획의 물리 열 좌표를 유지한다. 문단 속성 2의 bit 4·5를 구별하고 `automatic_run_gap`과 `LineWidthEst.wrap_gap`을 줄 채우기·양쪽 정렬·글자 배치에서 사용한다. | 4쪽 품명 위 가로선, 155쪽 ‘제0712호’, 728쪽 ‘제’와 다음 줄 ‘9620호’를 확인했다. 명시적 개행·공백과 영문 단어 내부는 자동 간격에서 제외한다. |
| 기호 대체 | `composer/stored_word_tail.rs`의 공통 시작 위치 사이에서 기호 대체와 실제 경계 이동이 함께 있는 구간만 갱신한다. 줄 수가 바뀌거나 명시적 쪽·단 경계가 있으면 이 경로를 쓰지 않는다. | 편람 272쪽에서 첫 줄 기호를 대체해도 다음 줄은 ‘창구’로 끝나고 ‘마련’은 한 줄로 남는다. |

[규제영향분석서 컷 검사](../../../../tests/cases/docs_1094_reflowed_table_cuts.rs), [관세율표의 문자·가로선 검사](../../../../tests/cases/docs_1094_auto_spacing.rs),
[편람의 대체 글꼴 검사](../../../../tests/cases/issue_8153_glyph_fallback_line_boundary.rs)와 독립 PDF 대조를 함께 사용했다.
관세율표 회귀는 원본의 일부 행을 메모리에서 골라 문자의 순서와 간격·공유선을 검사한다. 실제 918쪽의 경계는 전쪽 비교에서 확인했다.

## 시각 검증 조건

2026년 12월 20일 KST에 Print 96 DPI로 측정했다. 색상 경계를 보정하기 전 2px 실루엣 일치율의 소수 둘째 자리 표시값을 사용했다.
Native는 Skia, fresh WASM은 Docker의 release 빌드와 wasm-opt를 거쳐 Chrome에서 실행했다.
원본·독립 인쇄본·렌더링 쪽수가 일치하고, TSV에 1쪽부터 마지막 쪽까지 빠짐없이 있는지 확인했다.
공통 보호 검사는 `scripts/visual_sweep_contributor.py`, 편람 Native는 `scripts/visual_sweep.py --handbook-gate`를 사용했다.
일반 문서는 다음과 같이 실행했다. 대형 문서는 같은 Visual Sweep의 묶음 크기를 920쪽, 브라우저 통신 제한을 3600초로 늘렸다.

```bash
python3 scripts/visual_sweep.py --silhouette-only --dpi 96 --compat 2022 \
  --hwp tests/fixtures/docs1094/34105.hwp --pdf pdf/docs1094/34105-2020.pdf \
  --key doc34105 --font-environment pdf/docs1094/34105-gulim.json \
  --rhwp-bin "$BIN" --out output/1094/native
# fresh WASM은 --wasm-pkg pkg를 추가하고 --out output/1094/wasm으로 분리한다.
```

- 34105의 영문·기호에는 PDF의 95개 글리프와 대조한 [Gulim 설정](../../../../pdf/docs1094/34105-gulim.json)을 적용했다. 73498·82846은 `samples/docs1094/`의 각 Poppy 설정을 썼다. 글꼴 프로그램은 첨부하지 않았다.
- 편람은 2024 호환으로 KoPub 여섯 글꼴과 한바탕(`HBATANG.TTF`, SHA-256 `35f84328500fc2c3ee0b148aa75de0ed384bf9eee8dee9148c01b0a11a27fe05`)을 공급했다. 정본 TSV의 SHA-256은 `10130670f3ef2b4624d0bf7c8aa5418eac949a90f52f554fa71f14b1e2da36eb`이다.
- 별도 대체 조건은 Native에서 한바탕을 별도로 공급하지 않은 웹폰트 경로, WASM에서 [대체 글꼴 지정](../../../../pdf/docs1094/handbook-fallback.json)을 사용했다. 272쪽은 각각 97.74%와 97.61%에서 100.00%로 개선됐다. 웹폰트만 쓴 Native 258쪽은 U+FF65의 대체로 두 빌드 모두 99.99%다. 한바탕을 공급한 정식 검사에서는 100.00%다.
- 7793·8322·8698은 2024 호환이다. 10528은 KoPub과 로컬 원본 글꼴을 함께 공급했다. 다른 대조 문서는 2022 호환으로 검사했다. 공통 보호 검사 4건은 [공식 입력과 조건](../../../../scripts/data/contributor_visual_gate.json)을 따랐다.

## 리베이스와 대조군

기준에 포함된 #10536·#10538·#10539·#10543·#10545·#10552·#10561의 회귀와 기존 표·줄 경계 검사를 실행했다.
최소 글꼴 조건에서 기준 62개 모듈 227건, 후보 64개 모듈 231건이 통과했다.
8315·8853·10403·10528·7793·8322·8698·9226은 같은 글꼴로 전쪽을 대조했다.
10528의 14~17쪽은 공유선 좌표가 달라져 본문과 선을 확대해 확인했다. 14·16·17쪽의 선 일부가 1px 달라졌고 본문과 전쪽 일치율은 유지됐다.

리베이스 뒤 추가된 devel `25036b860d`와의 로컬 병합본에서 #10562와 기존 경계 검사 18개 모듈 44건이 통과했다.
관세율표는 리베이스 전후 918쪽의 raw 표시값이 두 경로에서 모두 같았다. 100.00%로 표시된 쪽은 Native 900쪽, fresh WASM 904쪽이다.

별도로 과거 [#10185의 진단 기록](../issue_10185/README.md)에 있는 새마을 ODA 보고서의 출력 변화도 조사했다.
이 문서의 기존 159·163쪽 차이는 아래 제출 대상의 최저값에 포함하지 않았다. 163쪽은 표가 없는 단일 조직도 그림이다.

- Native 209쪽의 렌더 트리·PNG가 기준과 동일했다. 95·96쪽은 99.61%·99.98%, 159·163쪽은 97.36%·93.90%다.

- fresh WASM 209쪽의 렌더 트리·PNG가 기준과 동일했다. 95·96쪽은 99.62%·99.98%, 159·163쪽은 97.49%·93.96%다.

## 최종 측정 자료

| 빌드 | 기준 | 후보 |
|---|---|---|
| source | `4c2b23ac86c12319856a49f3b2d947d5c48c139b` | `63f9d186f7b4f9565eec70a0ca27d9113eeaca82` |
| Native SHA-256 | `da787efef3d413cf6616573cf0718db950007a956efa15ef1fedc384ff842882` | `0581fba82465cf39025f419e425f08e9c2c8d81f71a589cf5f162b6e2c115372` |
| rhwp_bg.wasm SHA-256 | `b7412a97a5575e5f277b6268518cd64fe54bbaf8edaef5dc9a4e488263384ee7` | `4428ac8e6bb6b9873e09edf062377e19843fc4221b0cd0654b9ad17797107bcf` |

기준 TSV가 후보와 다른 경우에만 별도 기준 링크를 붙였다. 34105는 기준 920쪽과 PDF 918쪽이 달라 기준 전쪽 TSV의 일대일 비교를 할 수 없다. 공통 보호 검사의 기준은 등록 정본이다.

| 입력과 독립 인쇄본 | 쪽수 | Native 최저 · 전쪽 TSV | fresh WASM 최저 · 전쪽 TSV |
|---|---:|---|---|
| [34105](../../../../tests/fixtures/docs1094/34105.hwp) · [PDF](../../../../pdf/docs1094/34105-2020.pdf) | 918 | [99.10% (357쪽)](native/34105/silhouette.tsv) | [99.11% (357쪽)](wasm/34105/silhouette.tsv) |
| [73498](../../../../samples/docs1094/73498.hwp) · [PDF](../../../../pdf/docs1094/73498-2020.pdf) | 56 | [99.12% (46쪽)](native/73498/silhouette.tsv) | [99.15% (46쪽)](wasm/73498/silhouette.tsv) |
| [82846](../../../../samples/docs1094/82846.hwpx) · [PDF](../../../../pdf/docs1094/82846-2020.pdf) | 20 | [98.80% (4쪽)](native/82846/silhouette.tsv) | [98.80% (4쪽)](wasm/82846/silhouette.tsv) |
| [편람](../../../../samples/2025%20%ED%96%89%EC%A0%95%EC%97%85%EB%AC%B4%EC%9A%B4%EC%98%81%20%ED%8E%B8%EB%9E%8C%28%EC%B5%9C%EC%A2%85%29.hwpx) · [PDF](../../../../pdf/2025%20%ED%96%89%EC%A0%95%EC%97%85%EB%AC%B4%EC%9A%B4%EC%98%81%20%ED%8E%B8%EB%9E%8C%28%EC%B5%9C%EC%A2%85%29-hwpx-kopub-2024.pdf) | 383 | [99.97% (130쪽)](native/handbook/silhouette.tsv) | [99.96% (130쪽)](wasm/handbook/silhouette.tsv) |
| [편람 대체 조건](../../../../samples/2025%20%ED%96%89%EC%A0%95%EC%97%85%EB%AC%B4%EC%9A%B4%EC%98%81%20%ED%8E%B8%EB%9E%8C%28%EC%B5%9C%EC%A2%85%29.hwpx) · [PDF](../../../../pdf/2025%20%ED%96%89%EC%A0%95%EC%97%85%EB%AC%B4%EC%9A%B4%EC%98%81%20%ED%8E%B8%EB%9E%8C%28%EC%B5%9C%EC%A2%85%29-hwpx-kopub-2024.pdf) | 383 | [99.97% (130쪽)](native/fallback/silhouette.tsv) · [기준](native/fallback/base.tsv) | [99.95% (43쪽)](wasm/fallback/silhouette.tsv) · [기준](wasm/fallback/base.tsv) |
| [8315](../../../../samples/issue8315/symbol-slot-hysinmyeongjo.hwpx) · [PDF](../../../../pdf/issue8315/symbol-slot-hysinmyeongjo-2020.pdf) | 1 | [99.96% (1쪽)](native/8315/silhouette.tsv) | [99.96% (1쪽)](wasm/8315/silhouette.tsv) |
| [8853](../../../../samples/issue8853/tac-row-inserted.hwp) · [PDF](../../../../pdf/issue8853/tac-row-inserted-2020.pdf) | 2 | [100.00% (1쪽)](native/8853/silhouette.tsv) | [100.00% (1쪽)](wasm/8853/silhouette.tsv) |
| [10403](../../../../samples/issue10403/D_in2_se_grow_after.hwpx) · [PDF](../../../../pdf/issue10403/corrected/D_in2_se_grow_after-2020.pdf) | 1 | [100.00% (1쪽)](native/10403/silhouette.tsv) | [100.00% (1쪽)](wasm/10403/silhouette.tsv) |
| [10528](../../../../samples/issue10528/self_employed_ecosystem_report.hwp) · [PDF](../../../../pdf/issue10528/self_employed_ecosystem_report-2020.pdf) | 130 | [99.16% (90쪽)](native/10528/silhouette.tsv) | [99.18% (90쪽)](wasm/10528/silhouette.tsv) |
| [7793](../../../../samples/issue7793/7793-cell.hwpx) · [PDF](../../../../pdf/issue7793/7793-cell-2024.pdf) | 1 | [100.00% (1쪽)](native/7793/silhouette.tsv) | [100.00% (1쪽)](wasm/7793/silhouette.tsv) |
| [8322](../../../../samples/issue8322/cell-floating-table.hwpx) · [PDF](../../../../pdf/issue8322/cell-floating-table-2024.pdf) | 1 | [100.00% (1쪽)](native/8322/silhouette.tsv) | [100.00% (1쪽)](wasm/8322/silhouette.tsv) |
| [8698](../../../../samples/issue8698/continuation.hwp) · [PDF](../../../../pdf/issue8698/continuation-2024.pdf) | 2 | [100.00% (1쪽)](native/8698/silhouette.tsv) | [100.00% (1쪽)](wasm/8698/silhouette.tsv) |
| [9226](../../../../tests/fixtures/issue9226/mixed-reset-hancom2020.hwp) · [PDF](../../../../pdf/issue9226/mixed-reset-hancom2020-2020.pdf) | 3 | [100.00% (1쪽)](native/9226/silhouette.tsv) | [100.00% (1쪽)](wasm/9226/silhouette.tsv) |
| [HACCP](../../../../samples/issue10185/haccp_facility_consulting_report.hwp) · [PDF](../../../../pdf/issue10185/haccp_facility_consulting_report-hancom2020.pdf) | 72 | [98.44% (40쪽)](native/haccp/silhouette.tsv) | [98.19% (40쪽)](wasm/haccp/silhouette.tsv) |
| [re-03-latin-only-hancom](../../../../samples/re-03-latin-only-hancom.hwp) · [PDF](../../../../pdf/re-03-latin-only-hancom-hwp-2020.pdf) | 1 | [100.00% (1쪽)](native/re-03-latin-only-hancom/silhouette.tsv) | [100.00% (1쪽)](wasm/re-03-latin-only-hancom/silhouette.tsv) |
| [angle-2400](../issue_8371/angle-narrow/angle-2400.hwpx) · [PDF](../issue_8371/angle-narrow/angle-2400-2020.pdf) | 1 | [100.00% (1쪽)](native/angle-2400/silhouette.tsv) | [100.00% (1쪽)](wasm/angle-2400/silhouette.tsv) |
| [pic-crop-01](../../../../samples/pic-crop-01.hwp) · [PDF](../../../../pdf/pic-crop-01-2022.pdf) | 1 | [100.00% (1쪽)](native/pic-crop-01/silhouette.tsv) | [100.00% (1쪽)](wasm/pic-crop-01/silhouette.tsv) |
| [shape-group-02](../../../../samples/shape-group-02.hwp) · [PDF](../../../../pdf/shape-group-02-hwp-2020.pdf) | 1 | [100.00% (1쪽)](native/shape-group-02/silhouette.tsv) | [100.00% (1쪽)](wasm/shape-group-02/silhouette.tsv) |

## 대표 이미지

| 문서 | 쪽 | Native | fresh WASM |
|---|---:|---|---|
| 34105 | 4 | [review](native/34105/review_004.png) · [overlay](native/34105/overlay_004.png) | [review](wasm/34105/review_004.png) · [overlay](wasm/34105/overlay_004.png) |
| 34105 | 26 | [review](native/34105/review_026.png) · [overlay](native/34105/overlay_026.png) | [review](wasm/34105/review_026.png) · [overlay](wasm/34105/overlay_026.png) |
| 34105 | 27 | [review](native/34105/review_027.png) · [overlay](native/34105/overlay_027.png) | [review](wasm/34105/review_027.png) · [overlay](wasm/34105/overlay_027.png) |
| 34105 | 64 | [review](native/34105/review_064.png) · [overlay](native/34105/overlay_064.png) | [review](wasm/34105/review_064.png) · [overlay](wasm/34105/overlay_064.png) |
| 34105 | 65 | [review](native/34105/review_065.png) · [overlay](native/34105/overlay_065.png) | [review](wasm/34105/review_065.png) · [overlay](wasm/34105/overlay_065.png) |
| 34105 | 357 | [review](native/34105/review_357.png) · [overlay](native/34105/overlay_357.png) | [review](wasm/34105/review_357.png) · [overlay](wasm/34105/overlay_357.png) |
| 34105 | 728 | [review](native/34105/review_728.png) · [overlay](native/34105/overlay_728.png) | [review](wasm/34105/review_728.png) · [overlay](wasm/34105/overlay_728.png) |
| 34105 | 918 | [review](native/34105/review_918.png) · [overlay](native/34105/overlay_918.png) | [review](wasm/34105/review_918.png) · [overlay](wasm/34105/overlay_918.png) |
| 73498 | 32 | [review](native/73498/review_032.png) · [overlay](native/73498/overlay_032.png) | [review](wasm/73498/review_032.png) · [overlay](wasm/73498/overlay_032.png) |
| 82846 | 7 | [review](native/82846/review_007.png) · [overlay](native/82846/overlay_007.png) | [review](wasm/82846/review_007.png) · [overlay](wasm/82846/overlay_007.png) |
| 편람 | 258 | [review](native/handbook/review_258.png) · [overlay](native/handbook/overlay_258.png) | [review](wasm/handbook/review_258.png) · [overlay](wasm/handbook/overlay_258.png) |
| 편람 대체 조건 | 272 | [review](native/fallback/review_272.png) · [overlay](native/fallback/overlay_272.png) | [review](wasm/fallback/review_272.png) · [overlay](wasm/fallback/overlay_272.png) |
| 10528 | 114 | [review](native/10528/review_114.png) · [overlay](native/10528/overlay_114.png) | [review](wasm/10528/review_114.png) · [overlay](wasm/10528/overlay_114.png) |
| re-03-latin-only-hancom | 1 | [review](native/re-03-latin-only-hancom/review_001.png) · [overlay](native/re-03-latin-only-hancom/overlay_001.png) | [review](wasm/re-03-latin-only-hancom/review_001.png) · [overlay](wasm/re-03-latin-only-hancom/overlay_001.png) |
| angle-2400 | 1 | [review](native/angle-2400/review_001.png) · [overlay](native/angle-2400/overlay_001.png) | [review](wasm/angle-2400/review_001.png) · [overlay](wasm/angle-2400/overlay_001.png) |
| pic-crop-01 | 1 | [review](native/pic-crop-01/review_001.png) · [overlay](native/pic-crop-01/overlay_001.png) | [review](wasm/pic-crop-01/review_001.png) · [overlay](wasm/pic-crop-01/overlay_001.png) |
| shape-group-02 | 1 | [review](native/shape-group-02/review_001.png) · [overlay](native/shape-group-02/overlay_001.png) | [review](wasm/shape-group-02/review_001.png) · [overlay](wasm/shape-group-02/overlay_001.png) |

## 원본·PDF·TSV 식별 정보

| 파일 | 바이트 | SHA-256 |
|---|---:|---|
| `mydocs/pr/assets/issue_8371/angle-narrow/angle-2400-2020.pdf` | 10328 | `c6f881cfc1fc0412ae39152526ab8259dc51d4520494bbb8527b08aa2db76712` |
| `mydocs/pr/assets/issue_8371/angle-narrow/angle-2400.hwpx` | 6848 | `16accd1b849e2c8e90071b0979df8d9bbf7ad0b4d265a3a6ad73c40bd32c5de5` |
| `pdf/2025 행정업무운영 편람(최종)-hwpx-kopub-2024.pdf` | 4692840 | `299cb2d994bba8b63f78b681bd74580286e298f25689b4ff4f40c66c54bfa85e` |
| `pdf/docs1094/34105-2020.pdf` | 4647790 | `30bf738734154038f280520d67dcfac8f5c0467b7e186894cb8fdb443d2cb5eb` |
| `pdf/docs1094/73498-2020.pdf` | 602435 | `a5d6129785e3cd10a9dc2d7fa98c1c0610131bf70a274ac9f0d6c1a32e0aa695` |
| `pdf/docs1094/82846-2020.pdf` | 396520 | `91a016223e0cef87238dc70f779942226b8957a88cff98ed7b4a070bc13df1ca` |
| `pdf/issue10185/haccp_facility_consulting_report-hancom2020.pdf` | 1168907 | `73f829beba03ed06eaa960982d7ea7387d4e61e92da64cb57af2796df484fd76` |
| `pdf/issue10403/corrected/D_in2_se_grow_after-2020.pdf` | 13033 | `9e942ebdc7121c60f9c67a09f20e76b59e752aee0951af8ed1f7e3715b679da4` |
| `pdf/issue10528/self_employed_ecosystem_report-2020.pdf` | 1676185 | `0889bf5b01688ebfb42e56c3dde64ba40aff4f1432ce3b2bb4b6c3e245e55396` |
| `pdf/issue7793/7793-cell-2024.pdf` | 11735 | `784270d17634017b53dd94c0ad55a197e38b388c58962211c4b92bc74ba7998e` |
| `pdf/issue8315/symbol-slot-hysinmyeongjo-2020.pdf` | 49510 | `d22801ce4fa5e2b56e72d9df31099a4daaa5d8a692b6c7e6806372e73b2918ef` |
| `pdf/issue8322/cell-floating-table-2024.pdf` | 18508 | `6eec549c083981f221d2313e6d8b3eed2b45746810bb36e468d3f1301e0811a9` |
| `pdf/issue8698/continuation-2024.pdf` | 24173 | `df2ace5559e321ffa2f7b847a90c231b5613838af944acce653da825c65cfad6` |
| `pdf/issue8853/tac-row-inserted-2020.pdf` | 13128 | `0667bb46e1cc9420375901257bc4dd1f76179c50b4fad295da6e7f5d13d71811` |
| `pdf/issue9226/mixed-reset-hancom2020-2020.pdf` | 9866 | `a79f383422595388d31eba0d1ef0d4c38e08597d7091f60aba9b514f5bc395df` |
| `pdf/pic-crop-01-2022.pdf` | 19211 | `4ae5f6f8bc308bedf16fbca139de448c42d29b42bbba22221f4a1acc9694c4d3` |
| `pdf/re-03-latin-only-hancom-hwp-2020.pdf` | 11752 | `d82ea49f681c651d090a11f58ffb9db1a0ae2e37ff71b016400870432f7e53e3` |
| `pdf/shape-group-02-hwp-2020.pdf` | 89651 | `ab759c9c2031f4a6fe64c75381a2c5dbf215777a98b1b0b7cd0243f801662dc7` |
| `samples/2025 행정업무운영 편람(최종).hwpx` | 13639865 | `c6dd7e847a99f219681afc5a29c80a9665c04df9cda4d820a3350d739664fdf6` |
| `samples/docs1094/73498.hwp` | 446976 | `44b1f182f7fb40565eba9df39b4e0c1d5bf1db910fbf864c0b5dffdc69c6c2fe` |
| `samples/docs1094/82846.hwpx` | 119808 | `de63250a41aebc8aee34ccc47a3099cf2a2fce0cd67853cb87d075c223d239cf` |
| `samples/issue10185/haccp_facility_consulting_report.hwp` | 4721664 | `15e498926c2ca111b1cd3fed7d10647977b7a4e0b5592f8c22bd923aaed1efb3` |
| `samples/issue10403/D_in2_se_grow_after.hwpx` | 21109 | `2de1df146e22ea8614a7e032883d1aea7aca547c52ab8bd6b5fb9b324984ce0e` |
| `samples/issue10528/self_employed_ecosystem_report.hwp` | 1134592 | `4d10599fbf30b8cd65fc37e5f1efe34f5de1c62d1a28ca70664f9a72827105ce` |
| `samples/issue7793/7793-cell.hwpx` | 8305 | `426a276710356680e3bed484a0ad56c1e7a9dca46c4b8aaac654d0f763959321` |
| `samples/issue8315/symbol-slot-hysinmyeongjo.hwpx` | 4214 | `f24fd75ec371a5681d6f9d36ed07647e6473723cbf583ac2632fa53d51c351a1` |
| `samples/issue8322/cell-floating-table.hwpx` | 13572 | `f43c72ec73e8ee09390df2cde2191e3a865a357974e9d61387b7b04720b9fccc` |
| `samples/issue8698/continuation.hwp` | 15360 | `3770592e2d53c465772c652c66049c7185f7768ed61c4a67a2abd59278db0395` |
| `samples/issue8853/tac-row-inserted.hwp` | 13824 | `ff7603cfead80ed4b3f9a65676a48d1b71d2ab13cefc890ddebb36b00446b153` |
| `samples/pic-crop-01.hwp` | 131072 | `3b5afbe4cdb18faa49452a9cbed770d5caa27aed2f83b708e9ab8516c65ebf4c` |
| `samples/re-03-latin-only-hancom.hwp` | 9216 | `52b8da3a7cd5625a5e9624aaa532be5faa29d9fc0fc96cc982109729d53cb09f` |
| `samples/shape-group-02.hwp` | 16384 | `12a4b4962a57b4d292d23a1809255ddb7e8400af4dc7884c5bcb7b4767a6628f` |
| `tests/fixtures/docs1094/34105.hwp` | 2287104 | `75aae77be26b1e0ba7dba57192d3ff1d734e6f0245837ea621cafd744ab66de5` |
| `tests/fixtures/issue9226/mixed-reset-hancom2020.hwp` | 18432 | `0db5adf7288de527797c1e74a211b9b298a24dbdb4aa8e5d5a4230b3ca7f4e1b` |
| `native/10403/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `native/10528/silhouette.tsv` | 2710 | `8f8730e8947fe6c98ba2907deb6aa36880a79fb32df3f4055092e9ebedff2513` |
| `native/34105/silhouette.tsv` | 20164 | `cc1ed9beffb034b545a97d10bbf0b832328303ef29dec9d6a48b78221fbdae69` |
| `native/73498/silhouette.tsv` | 1223 | `6074b176a32ee36c05ffb726cb843e7a3947c6942afe88a6716c66b844d2a246` |
| `native/7793/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `native/82846/silhouette.tsv` | 509 | `c279ae93306b85d599f551d40a0f1c735c65e4e0737816ce6b633d5b6bbe9723` |
| `native/8315/silhouette.tsv` | 130 | `719dd9ffd0e95fd0a77dbc2adca026e24a3239c8cffa7f53429ae04bd32db3e9` |
| `native/8322/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `native/8698/silhouette.tsv` | 152 | `75a9bab7c2e3c98ae402a8caf9e39fecf6b6081c5a8aa222f99b01cf9da24690` |
| `native/8853/silhouette.tsv` | 152 | `75a9bab7c2e3c98ae402a8caf9e39fecf6b6081c5a8aa222f99b01cf9da24690` |
| `native/9226/silhouette.tsv` | 172 | `371cf5ea8358d027c470b21e0b8714a382cc0234194d53e1de889f530e9f09af` |
| `native/angle-2400/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `native/fallback/base.tsv` | 8424 | `08ca4b390d685e45cd4a8869b13916482720bdfbcb92b3d933fc97e8161508c5` |
| `native/fallback/silhouette.tsv` | 8426 | `4fec7c41c4418aad4be585a7886d9cb896f16d70762465b48b1519511208f98e` |
| `native/haccp/silhouette.tsv` | 1612 | `85207087132517d70575958d90b50c0809c582f2586921bd913730d65e989017` |
| `native/handbook/silhouette.tsv` | 8428 | `261cbaa3c053a992e7058701416c4b38fb504bef61e8df22e44e5c5e7fb9a590` |
| `native/pic-crop-01/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `native/re-03-latin-only-hancom/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `native/shape-group-02/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `wasm/10403/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `wasm/10528/silhouette.tsv` | 2804 | `84b0e3396aa8cadd4321d6382d7bcdf40beac2f1cdb2fe50d606ff9bcfdd359c` |
| `wasm/34105/silhouette.tsv` | 20172 | `cd95a817c565604bf9d39bfe362b408d9d39ac9a63859caaf7543d2248bee411` |
| `wasm/73498/silhouette.tsv` | 1221 | `5504d74b0e364f4536a36d213bfdbab0a1334e5d2efbb78f74659b35960e17a1` |
| `wasm/7793/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `wasm/82846/silhouette.tsv` | 507 | `960bed08023380ad3267bfc023652ed29e906493396501daa5cb58f192677c92` |
| `wasm/8315/silhouette.tsv` | 130 | `719dd9ffd0e95fd0a77dbc2adca026e24a3239c8cffa7f53429ae04bd32db3e9` |
| `wasm/8322/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `wasm/8698/silhouette.tsv` | 152 | `75a9bab7c2e3c98ae402a8caf9e39fecf6b6081c5a8aa222f99b01cf9da24690` |
| `wasm/8853/silhouette.tsv` | 152 | `75a9bab7c2e3c98ae402a8caf9e39fecf6b6081c5a8aa222f99b01cf9da24690` |
| `wasm/9226/silhouette.tsv` | 172 | `371cf5ea8358d027c470b21e0b8714a382cc0234194d53e1de889f530e9f09af` |
| `wasm/angle-2400/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `wasm/fallback/base.tsv` | 8422 | `009bfa99e56f7285694491824fdd13df0d4284d4bd7d9f0c2503b1490b67ce31` |
| `wasm/fallback/silhouette.tsv` | 8424 | `efcea5f28c709ca7e055565b5262d796983b3561cdbc3b38d87d70f825240a0c` |
| `wasm/haccp/silhouette.tsv` | 1622 | `eec0c78fb3a0eb760f81790f8ccaca0b84b8fff68bf5fb54448c7bf7a30f992e` |
| `wasm/handbook/silhouette.tsv` | 8426 | `0c14c5ac09d5e922b9be82f5ecd35ac32c956a83650cac82e4e6351fdd5a45bb` |
| `wasm/pic-crop-01/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `wasm/re-03-latin-only-hancom/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
| `wasm/shape-group-02/silhouette.tsv` | 132 | `75764217b6231001246ab7d8b934bdc683297f16bd9ca4c983fffc90aa768466` |
