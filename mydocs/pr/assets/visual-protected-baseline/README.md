# 정본 시각 보호 기준

이 자산은 수용된 최종 전쪽 검증을 통합한 품질 하한이다. 현재 개발 후보의 검증 결과나 통과 선언이 아니다.
적용 역할과 판정은 [시각 검증 거버넌스](../../../manual/verification/visual_verification_governance.md#정본-보호-tsv의-공식-표시값-보존)를 따른다.
**통합 담당 collaborator·maintainer만 이 특별 보호 검증을 수행한다.** 일반 사용자·외부 contributor에게
비공개 원본 OTF 보유·설치나 이 기준 전체의 재현을 제출 조건으로 요구하지 않는다.
조판 영향 PR의 `--handbook-gate` 실행·통과는 일반 기여자도 준수하며, 필요한 글꼴은 지원 웹폰트를 사용할 수 있다.
기존 편람 gate도 이 TSV에서 편람 HWPX·기준 PDF·backend가 일치하는 383쪽만 선택한다.
이 연결은 다른 문서 전체의 자동 강제 실행을 추가하지 않는다.

## 정본 파일

- [final.tsv](final.tsv): 입력·기준 PDF·backend·페이지별 공식 두 자리 raw 보호값.
- [manifest.json](manifest.json): 입력/PDF SHA-256·크기·측정 조건·전쪽 수·출처 commit/TSV/열/해시와 중복 제거 내역.
- TSV SHA-256: `32a05c9ff56f2baca27bf79a09b12aafc5e6c712a62ae51b8a9979b7665a06c5`.
- 입력 24개, Native/fresh WASM 각 24개 데이터셋·2,632쪽, 총 48개 데이터셋·5,264행.
- 최초 통합 당시 수용 자료 56개 데이터셋 중 중복 20개를 정리했다. 이전 자료보다 공식 표시값이 낮아진 페이지는 0쪽이다.

## 문서별 범위

HWP와 HWPX는 같은 제목이어도 별도 입력이다. 아래 최저값은 요약이며 판정은 전쪽 각 행으로 한다.
파일명은 탐색용이며 실제 비교는 manifest의 입력/PDF SHA·조건과 TSV의 document_id·backend·page를 사용한다.

| 입력 | 쪽수 | Native 최저 | fresh WASM 최저 |
| --- | ---: | ---: | ---: |
| [agri_vocational_education_report.hwp](<../../../../samples/issue9833/agri_vocational_education_report.hwp>) | 609 | 99.28% | 99.29% |
| [angle-2400.hwpx](<../issue_8371/angle-narrow/angle-2400.hwpx>) | 1 | 100.00% | 100.00% |
| [jongbu_law.hwpx](<../legal_hwpx_cellsz_host_line/input/jongbu_law.hwpx>) | 6 | 98.81% | 98.82% |
| [2025 행정업무운영 편람(최종).hwp](<../../../../samples/2025 행정업무운영 편람(최종).hwp>) | 383 | 99.97% | 99.96% |
| [2025 행정업무운영 편람(최종).hwpx](<../../../../samples/2025 행정업무운영 편람(최종).hwpx>) | 383 | 99.97% | 99.96% |
| [issue2007_nested_cell_pagination_42065.hwp](<../../../../samples/basic/issue2007_nested_cell_pagination_42065.hwp>) | 17 | 99.61% | 99.82% |
| [hwp3-sample10.hwp](<../../../../samples/hwp3-sample10.hwp>) | 763 | 99.57% | 99.57% |
| [hwp3-sample16-hwp5-2022.hwp](<../../../../samples/hwp3-sample16-hwp5-2022.hwp>) | 64 | 99.44% | 99.97% |
| [hwp3-sample16-hwp5-2024.hwp](<../../../../samples/hwp3-sample16-hwp5-2024.hwp>) | 64 | 99.43% | 99.97% |
| [hwp3-sample16-hwp5.hwpx](<../../../../samples/hwp3-sample16-hwp5.hwpx>) | 64 | 99.43% | 99.97% |
| [20099369_yeongwol_forms.hwp](<../../../../samples/issue5699/20099369_yeongwol_forms.hwp>) | 4 | 100.00% | 100.00% |
| [pic-crop-01.hwp](<../../../../samples/pic-crop-01.hwp>) | 1 | 100.00% | 100.00% |
| [exam-social-insert-delete.hwp](<../../../../samples/pr8040/exam-social-insert-delete.hwp>) | 4 | 99.99% | 99.79% |
| [exam-social-insert.hwp](<../../../../samples/pr8040/exam-social-insert.hwp>) | 4 | 99.99% | 99.79% |
| [re-03-latin-only-hancom.hwp](<../../../../samples/re-03-latin-only-hancom.hwp>) | 1 | 100.00% | 100.00% |
| [shape-group-02.hwp](<../../../../samples/shape-group-02.hwp>) | 1 | 100.00% | 100.00% |
| [issue3307_outline_number.hwpx](<../../../../samples/task3307/issue3307_outline_number.hwpx>) | 9 | 100.00% | 100.00% |
| [body-list-typed-hwp.hwp](<../../../../tests/fixtures/issue_8109_saved_fonts/body-list-typed-hwp.hwp>) | 1 | 100.00% | 100.00% |
| [control-styles-hwp.hwp](<../../../../tests/fixtures/issue_8109_saved_fonts/control-styles-hwp.hwp>) | 1 | 100.00% | 100.00% |
| [1480000-201900042-chemical-labeling-standards.hwp](<../../../../samples/issue6782/1480000-201900042-chemical-labeling-standards.hwp>) | 103 | 99.65% | 99.65% |
| [한글문서파일형식_5.0_revision1.3.hwp](<../../../../samples/한글문서파일형식_5.0_revision1.3.hwp>) | 71 | 99.92% | 99.92% |
| [outline_navigation_panel_demo.hwpx](<../../../../samples/pr4093/outline_navigation_panel_demo.hwpx>) | 3 | 100.00% | 100.00% |
| [78494-virtual-convergence-industry-decree.hwpx](<../../../../samples/issue6776/78494-virtual-convergence-industry-decree.hwpx>) | 74 | 99.98% | 99.98% |
| [outline_navigation_table_cell_number.hwpx](<../../../../samples/pr4093/outline_navigation_table_cell_number.hwpx>) | 1 | 100.00% | 100.00% |

`exam-social-insert.hwp`와 `exam-social-insert-delete.hwp`는 캡처 전에
[#8040 신그래픽체 공급 절차](../../../manual/verification/visual_sweep_guide.md#8040-삽입삽입-삭제-보호-문서의-신그래픽체-공급)를 확인한다.

## 2026-11-15 PR #9075 검토의 상승분 반영

동일한 최종 제품 소스 `43adf3f7fe412e71797456887e2be44b8ef8d14f`의 Native/fresh WASM
36개 전쪽 데이터셋·3,542행을 수용했다. 기존 하한보다 Native 15쪽·WASM 15쪽이 상승했고,
하락·누락은 0쪽이다. [최종 수용 조건](../issue_9060/final/protected-validation.json)과
[전체 TSV](../issue_9060/final/protected/README.md)를 먼저 `44ec0fa4ec5d3332100406f6b4779a299a022ee0`에 고정했다.
[갱신 영수증](updates/pr9075-20261115.json)에 이전/새 TSV 해시와 상승 30행의 값을 남긴다.
이전 source·previous_source는 source_history와 acceptance_sources에도 보존한다.
페이지별 최댓값을 조합하지 않았고 기존 입력·독립 PDF·공급 조건·2px raw 비교 방법은 유지한다.
편람 HWPX Native 383쪽의 보호값은 이전과 같으며, gate의 정본 해시 연결만 함께 갱신했다.
로컬 수용 완료 기록이며 원격 CI·병합 완료를 뜻하지 않는다.

## 2026-11-14 상승 버전 반영

사용자 지시에 따라 [최종 전쪽 검증](../planet6897_integration_20261114/protected-validation.json)의 36개 데이터셋 전체를 새 보호값으로 수용했다. Native58쪽·fresh WASM56쪽이 상승했고 하락은0쪽이다. 입력·PDF·측정 조건과 2px raw·공식 두 자리 비교는 그대로다. 페이지별 최대값을 조합하지 않았으며 [갱신 영수증](../planet6897_integration_20261114/protected-baseline-update.json)에 이전/현재 TSV 해시와 상승114행을 기록했다. 이전 출처는 manifest의 previous_source와 acceptance_sources에 보존한다. CI·병합 완료를 뜻하지 않는다.

## 출처 통합과 판정

최초 통합은 PR #8389와 #8397의 수용된 병합 commit을 사용했다. 현재 보호값은 위 2026-11-15 최종 전쪽 결과로 갱신했으며, 두 PR 번호는 과거 출처다. 새 검증의 선택 기준은 이 정본 TSV와 manifest이고 원래 자료는 삭제하거나 덮어쓰지 않는다.

1. 같은 입력 SHA·독립 Print PDF SHA·compat·DPI·인쇄 프로필·계산 조건·backend가 겹칠 때 최신 수용본을 선택한다.
2. 같은 수용 시점의 중간 표와 최종 재출력이 겹치면 명시된 최종 전쪽 표를 선택한다. 반복된 동등 대조 표는 하나로 정리한다.
   기존 편람·sample16·편집 입력은 최종 전쪽 재검증을 사용하고, 같은 법령 입력의 별도 표와 편람의 SEO 대조 표는 중복으로 기록했다.
   sample10·기존 회귀 입력·각도 대조군·나머지 SEO 입력은 각각 최종 수용 자료를 보존했다.
3. 원본 TSV에 공식 두 자리 값이 있으면 그대로 사용한다. 정밀 최종 재검증 표만 있는 경우 한 번 두 자리로 표시하며,
   기존 TSV 작성기의 `.2f`와 동일함을 확인했다. 원본 TSV SHA·페이지/값 열·문서 필터를 manifest에 남겼다.
4. 각 문서·backend·페이지의 후보 표시값을 공식 정본값과 비교한다. 고정한 devel에서도 같은 글꼴 차이로 정본값을 밑도는 쪽은
   [글꼴 환경에 따른 리뷰 하한](../../../manual/verification/visual_verification_governance.md#정본-보호-tsv의-공식-표시값-보존)에 따라 판정한다. 적용되는 하한보다 0.01%p라도 낮으면 미달이다.
   일반 90%·98% 기준과 devel 대비 하락 판정에는 기존 정밀값을 사용한다. 다른 쪽의 개선·평균·CI 성공으로 면제하지 않는다.
5. 이 표는 글꼴 프로그램을 제공하지 않는다. 출처 commit의 condition_evidence와 그 SHA를 통해 수용 당시 조건·생산 기록을 확인한다.
   현재 설치 글꼴이나 임의 대체 글꼴이 원래 조건과 같다고 가정하지 않는다. 통합 담당자가 원본 공급 조건을 확인하고 맞춘다.
   새 수용 기록에는 문서·backend별 실제 공급 파일, SHA-256·face index·선택 프로그램 및
   설정을 재현할 수 있는 경로를 남긴다. [글꼴 공급·선택 확인 절차](../../../manual/verification/visual_sweep_guide.md#동명-글꼴과-실제-사용-글리프-확인)
6. 검증을 완료해 수용한 최종 전쪽 결과에 상승한 공식 표시값이 있으면 **보호 하한도 반드시 상향한다.**
   새 결과와 입력/PDF·생산·글꼴 증거를 확보하고, 환경별 리뷰 하한과 별도로 갱신 전 공식 정본 대비 하락 0쪽·누락 0쪽을 확인한다.
   같은 최종 검증본의 전쪽 결과에서 상승한 행은 상향하고 동등한 행은 유지한다.
   TSV·manifest·갱신 영수증·위 문서별 요약을 함께 검토·커밋한다. 영수증에는 이전/새 TSV 해시·
   출처 및 생산 SHA·상승한 문서/backend/페이지별 이전값·새 값과 상승 행 수를 기록한다.
   이후 검증은 상향된 하한을 사용한다. 중간 진단·일부 페이지 출력이나 실행별 페이지 최댓값을
   이어 붙이지 않으며, 현재 미달 후보로 보호값을 낮추지 않는다.

## 자료 무결성 확인

현재 선택한 전 5,264행을 수용 commit의 원본 TSV와 대조한다. 중복 키·쪽 누락·범위 밖 값이 없어야 하며,
입력 24개와 대응 PDF의 SHA·전체 쪽수, 양 backend의 페이지 범위를 확인한다. 선택 전의 중복 표에도 같은 검사를
적용하여 원래 보호값이 낮아지지 않았는지 확인한다. 실행 로그·임시 생성/검사 스크립트는 ignored output에만 보관한다.
이 무결성 확인은 제품의 최신 head 재출력·회귀 검사·시각 판독을 대체하지 않는다.

## PR #9075 최종 source의 수용 출처

최종 제품 `c95f9ade4e8acf9d901c01136ef2b9bacd60c497`의 36개 데이터셋·3,542행도 상향된 하한을 모두 유지했다. 추가 상승·하락·누락은 각각 0행이다. 보호 값과 표 해시 `8f073dddd67cf8f44bea7c0315c3f9950ba73641e9393747cdbc52d24b33f9a1`은 바꾸지 않고, 최신 [완료 증적](../issue_9060/final/protected-validation.json)을 수용 출처로 연결했다. [최종 검증 영수증](updates/pr9075-20261115-final-validation.json)과 앞선 [30행 상향 영수증](updates/pr9075-20261115.json)을 구분한다. 원격 CI·병합 상태는 별도 PR review를 따른다.

## 2026-11-15 PR #9070–#9072 검토의 상승분 반영

최종 제품 `8ad1c5c08aa4cd68accbd2af6b9c60bc458d8992`의 Native/fresh WASM 각 1,771쪽·36개 데이터셋을 수용했다. 같은 전쪽 실행에서 상승한 19행만 상향했고 하락·누락은 0쪽이다. [검증 원본](../jinho-von-choi-20261114/final-source-8ad/protected-validation.json)과 [갱신 영수증](updates/pr9070-9072-20261115.json)에 생산자·이전/새 해시·개별 상승값을 기록했다. 중간 실행의 페이지별 최댓값을 합치지 않았으며 이전 출처도 보존했다. CI·원격 병합 완료를 뜻하지 않는다.

## #7732 후속의 이전 상승 기록 보존

리베이스 전 제품 `2c90fa288bb4d48764eb82dbb025df4a12637ea9`의 상승 6행은
[이전 검증 영수증](updates/issue7732-20261115.json)에 보존한다. 최신 devel의
보호 표는 이전 표의 모든 3,542행 이상이며, 이 브랜치의 이전 6개 상승값도 이미 포함한다.
따라서 현행 표·manifest·검사 해시는 최신 devel의 값을 그대로 유지하고, 이전 값으로 내리지 않는다.
[충돌 해소 보고서](../issue7732_split_span_20261115/rebase-4e0b20d2/conflict-resolution.md)를 따른다.

## 2026-11-16 분할 셀 후속 보정의 상승분 반영

같은 조건의 최종 36개 데이터셋·3,542행에서 하락·누락 0쪽을 확인했습니다. 상승이 있는
중첩 표 Native/fresh WASM 각 전17쪽 TSV만 수용하여 14행을 상향했고, 다른 34개 데이터셋의
출처는 유지했습니다. [갱신 영수증](updates/issue7732-20261116.json)에 이전/새 해시와 생산 소스,
전쪽 증거 및 상승값을 기록했습니다. 페이지별 최댓값을 조합하지 않았습니다.

## 2026-11-17 #9104 후속의 말미 공백 보완

최종 제품 `1da7afbd64bbc59d9338a187ebcd21860ddc0842`의 Native/fresh WASM 각 1,771쪽,
총 3,542행과 정확한 devel 전쪽을 대조했다. 하락·누락은 0행이며 중첩 표 10쪽은 양쪽 모두
100.00%다. 같은 전 17쪽 생산본의 상승 2행만 하한에 반영하고 다른 34개 데이터셋 출처와
모든 편람 행은 유지했다. [전쪽 검증](../../../working/assets/issue9104/final/visual-validation.json)과
[갱신 영수증](updates/issue9104-20261117.json)에 source·고정 증거 commit·이전/새 해시를 남긴다.
페이지별 최댓값을 조합하거나 별도 수용 예외를 적용하지 않았다. 편람/기여자 gate는 고정
표 해시 연결만 갱신하며 비교 규칙·대상·한도는 같다. 로컬 검증의 수용 기록이고 원격 CI·병합
완료를 뜻하지 않는다.

## 2026-11-18 #7733·#7735–#7738의 다섯 원본 등록

사용자 지시에 따라 개선한 다섯 원본의 Native/fresh WASM 전 252쪽씩, 총 504행을 추가했다.
이전 18개 문서의 3,542행은 바이트 단위로 그대로 보존했다. 신규 문서의 각 페이지는 등록된
공식 두 자리 raw 표시값 이상이어야 한다. 98%를 일괄 하한으로 삼지 않으며 다른 페이지의
상승이나 평균으로 하락을 상쇄하지 않는다.

[전쪽 TSV와 대표 판독](../issues7733_7738_20261117/final-efe954/README.md),
[입력·PDF·실제 공급 조건](../issues7733_7738_20261117/final-efe954/protected-font-conditions.json),
[등록 영수증](updates/issues7733-7738-20261118.json)에 출처를 연결한다. 사양 문서의
기준은 기존 한컴 공식 원문 PDF이며 재산출하지 않았다. 나머지는 기록된 데스크톱 한컴의
Hancom PDF Print 기준을 사용하며 웹한글기안기 출력으로 대체하지 않는다.

실제 전쪽 이미지 생산 소스는 `e63992fb2f4fbedb9c58569232b176ae91b98331`이며,
렌더링 입력 객체가 같은 리베이스 후 `efe9540bd4f1cbaddd89bf018771ef1de20389c8`에서
재사용한 근거를 구분한다. raw·PDF PNG·review·overlay와 Native 27쪽·WASM 26쪽의
대표 판독을 보존하며 2px 실루엣 100%를 픽셀 완전 동일로 해석하지 않는다. 글꼴 바이너리는
커밋하지 않는다. 이 등록은 통합 담당 collaborator·maintainer의 특별 보호 검증 대상이며
일반 기여자 공통 4개 문서 검사나 편람 383쪽의 실행 범위를 확대하지 않는다.

최종 제품 `0fee3421a4ca0fd6e9484b67e4da0b2f4c5e44b0`로 Native/fresh WASM **4,046행**을 대조했다. 하락·누락은 0행이며 상승 0행을 반영했다. 전쪽 조건과 산출물은 [최종 보호 검증](../issues7733_7738_20261117/hy-hanyang-font-identity/protected-validation.json)에 기록했다.

## 2026-11-20 #7739–#7743 최종 검증의 상승분 반영

같은 제품 소스의 46조건·4,046행을 대조하여 하락·누락 없이 상승한 1행을 반영했다. 상승한 문서의 해당 백엔드 전쪽 결과를 수용했다.
[전쪽 검증](../issues7739_7743_20261119/protected-validation.json) · [갱신 영수증](updates/issues7739-7743-20261120.json)

## 2026-11-20 원 PR 네 건 통합의 보호 하한 상향

최종 제품 `3901aa782d`에서 정본과 동일한 조건으로 Native·fresh WASM
46조건·4,046쪽을 대조했다. 하락과 누락은 0쪽이며, 공식 두 자리 값이 상승한
4쪽을 새 하한으로 반영했다.
[최종 전쪽 검증](../integration_open_prs_20261120/final-protected/validation.json) ·
[갱신 영수증](updates/integration-open-prs-20261120.json).

## 2026-11-21 조판 PR 9건 통합 검토

46조건 4,046쪽에서 하락·누락 0쪽을 확인하고 화학 문서의 Native 17쪽과 fresh WASM 13쪽을 상향했다. 중첩 표와 sample10은 원본 및 독립 Print에 맞춘 기호 공급으로 고정 기준과 후보의 전쪽 출력을 비교했다. [검증 결과](../planet6897_9208_9236_20261121/final-protection/validation.json) · [갱신 영수증](updates/planet6897-9208-9236-20261121.json).

## 2026-11-21 semanticist21 편집 PR 17건

보호 23종의 Native와 fresh WASM 총 4,046행을 다시 측정했다. 모든 행이 기존 하한 이상이며 상승한 75행을 반영했다. [전쪽 결과](../semanticist21-20261121/validation/final/protected-pages.tsv) · [변경한 행](updates/semanticist21-20261121.json)

## 2026-11-23 저장 조판 통합 검토의 상승분 반영

중첩 표의 fresh WASM 3쪽과 화학 문서의 양쪽 backend 각 2쪽을 상향했다. 46개 데이터셋의 4,046쪽을 갱신 전 정본과 대조하여 하락·누락 0쪽을 확인했다. [전쪽 검증](../planet6897_stored_layout_20261123/protected-validation.json) · [갱신 영수증](updates/planet6897-stored-layout-20261123.json)

## 2026-11-24 중첩 표 Native 보호 하한 상향

같은 입력·한컴 Print·측정 조건에서 정본 글꼴 21개로 중첩 표 Native 17쪽을 재검증했다.
2·7·17쪽이 100.00%로 올라 세 행을 상향했다.
[전쪽 결과](../issue_9326/20261124/protected/README.md) · [갱신 영수증](updates/issue9326-20261124.json)

## 2026-11-25 시행령·중첩 표 Native 보호값 개별 조정

사용자 승인에 따라 시행령 9·32·50·66쪽과 중첩 표 1·2·5–10·16·17쪽의 Native 보호값을 실측 표시값으로 조정했다. 같은 입력·Print PDF·Mac 글꼴 공급으로 보정 전후 91쪽을 다시 생성했으며 PNG와 점수는 전부 일치했다. 이 조정은 승인된 14행에 적용한다.

[전쪽 검증과 대표 판독](../planet6897_20261125/protected-native-mac/README.md) · [이전값·조정값과 해시](updates/planet6897-mac-native-20261125.json)

## 2026-11-25 시행령 Native 휴먼고딕 검증과 보호값 복원

원본 및 한컴 Print에서 확인한 휴먼고딕 `HMKMG.TTF`를 Native에 공급하자 시행령의 9·32·50·66쪽이 100.00%로 복원됐다. 기존 PDF에 대한 시행령 74쪽이 조정 전 정본값과 모두 일치했다. 중첩 표 Native 10쪽에는 개별 승인한 값을 적용한다.

[전쪽 검증](../planet6897_20261125/protected-native-mac/decree-ttf/README.md) · [복원 영수증](updates/planet6897-decree-hmkmg-20261125.json)

## 2026-11-25 화학물질 표시 기준의 브라우저 출력

보호 문서 23종의 Native·fresh WASM 4,046행에서 하락과 누락이 없었다. 화학물질 표시 기준의 브라우저 26쪽을 99.99%에서 100.00%로 상향했다. [최신 기준과 후보의 전쪽 대조](../hyunmyungjanelee-20261125/maintainer/current-9415/protection-pages.tsv) · [갱신 영수증](updates/pr9352-9384-9407-20261125.json)

## 2026-11-26 화학물질 표시 기준의 한컴 Print 교체

사용자 승인에 따라 화학물질 표시 기준의 PDF를 한컴 2020 11.0.0.9172의 한 쪽씩 인쇄본으로 교체했다.
103쪽의 이전·새 인쇄본에서 픽셀이 달라진 19·20·21·91·92쪽의 Native·fresh WASM 보호값을
각각 99.93·99.86·99.89·99.65·99.99%로 조정했다. 새 PDF를 기준으로 같은 Mac 글꼴 조건의
devel과 후보 Native·WASM 출력은 206행 모두 픽셀이 같았다. 26쪽 WASM은 새 인쇄본과
이전 인쇄본이 픽셀 단위로 같았고, Mac에서는 두 버전이 모두 99.99%였다.

[새 한컴 Print](../../../../pdf/issue6782/mcp-11.0.0.9172/1480000-201900042-chemical-labeling-standards-2020.pdf) · [전쪽 비교](../issue_6782/mcp-print-20261126/page-comparison.tsv) · [갱신 영수증](updates/issue6782-mcp-print-20261126.json)

사용자 승인에 따라 같은 PDF와 Mac 글꼴로 대조한 WASM 26쪽 한 행의 하한을
100.00%에서 99.99%로 조정했다. 기준 devel과 통합 후보는 WASM 103쪽의 점수와
PNG 해시가 모두 일치했다.

[승인 하한 103쪽](../issue_6782/mcp-print-20261126/wasm-floor-mac-approved.tsv) · [26쪽 갱신 영수증](updates/issue6782-wasm-p26-20261126.json)

## 2026-11-27 sample16 수식 6쪽 보호값 개별 조정

사용자 승인에 따라 sample16 HWP 2022·HWP 2024·HWPX의 Native·fresh WASM 6쪽만 한컴 설치본 HYHWPEQ.TTF 1.13의 실측 표시값으로 조정했다. 같은 원본과 독립 한컴 Print를 사용한 devel·#9306 병합 후보의 384쪽은 PNG 해시가 모두 같았다. HWP 2022 Native는 99.96%, 나머지 다섯 행은 각각 99.97%를 적용한다.

[전쪽 비교와 공급 조건](../issue_7114/sample16-mac-protection-20261127/README.md) · [갱신 영수증](updates/issue7114-sample16-mac-20261127.json)

## 2026-11-27 교차 OS 보호값

macOS, Windows, Linux 대표 환경에서 같은 입력과 독립 한컴 Print PDF의 Native 및 fresh WASM 전체 페이지를 비교했다. 각 환경의 4,046행을 합쳐 12,138개 실측을 확인했다. 사용자 승인에 따라 기존 하한보다 낮게 측정된 193행에 세 환경의 두 자리 실측 최저값을 적용했다. 96 DPI와 2px raw 측정 조건을 유지했다. 편람 HWP·HWPX의 WASM에는 함초롬바탕 TTF 두 파일을 같은 해시로 추가 공급했다. [페이지별 실측](updates/cross-os-20261127/page-floors.tsv) · [실행 조건과 소스 신원](updates/cross-os-20261127/conditions.json)

## 2026-11-30 편집·도형 API 통합의 최종 전쪽 검증

생산 커밋 `06657984e1533076787c7e08cc0c08196f7a3d8b`의 Native와 fresh WASM 4,046행에서 하락·누락이 각각 0행이었다. 같은 최종 실행에서 Native 28행과 fresh WASM 102행을 상향했다. [실행 조건과 전쪽 증거](../issue_9593/maintainer/protection/validation.json) · [갱신 영수증](updates/integration-9593-20261130.json)

## 2026-12-02 Mac의 단일 글꼴 공급으로 전쪽 보호값 갱신

`rhwp-hft-v3`를 우선하고 같은 파일명에는 Native·fresh WASM에서 같은 SHA-256을 공급했다.
보호 문서 23개를 두 경로에서 각각 2,023쪽씩 비교했다. 사용자 승인에 따라 같은 실행의 전쪽
표시값을 새 보호 기준으로 채택했다. 상승 72쪽·하락 43쪽·동일 3,931쪽이며 누락은 0쪽이다.
후속 검증에서는 새 기준의 각 행을 하한으로 적용한다.

[전쪽 실측](updates/mac-font-priority-20261202/observed-pages.tsv) ·
[상승·하락 115쪽](updates/mac-font-priority-20261202/changed-pages.tsv) ·
[하락 43쪽 이미지 목록](updates/mac-font-priority-20261202/declined-images.tsv) ·
[측정 조건](updates/mac-font-priority-20261202/conditions.json) ·
[갱신 영수증](updates/mac-font-priority-20261202/update.json)

## 2026-12-02 macOS rhwp-hft-v4 보호값 갱신

개선 OTF `rhwp-hft-v4`와 보완 글꼴 `hancom-windows-font`를 사용해 보호문서 23개를
Native와 fresh WASM에서 각 2,023쪽 비교했다. 사용자 요청에 따라 이 실행의 상승·하락을
정본에 반영했다. 상승 7쪽, 하락 32쪽, 동일 4,007쪽이며
누락은 0쪽이다.

[전쪽 실측](updates/mac-hft-v4-20261202/observed-pages.tsv) ·
[상승·하락 39쪽](updates/mac-hft-v4-20261202/changed-pages.tsv) ·
[하락 쪽 이미지 목록](updates/mac-hft-v4-20261202/declined-images.tsv) ·
[측정 조건](updates/mac-hft-v4-20261202/conditions.json) ·
[하락 원인 분석](updates/mac-hft-v4-20261202/decline-analysis.json) ·
[이전 글꼴·실행 파일 대조](updates/mac-hft-v4-20261202/decline-controls.tsv) ·
[갱신 기록](updates/mac-hft-v4-20261202/update.json)

## Windows와 바탕·맑은 고딕 공급을 일치시킨 보호값

두 Windows 호스트에서 해시가 일치한 바탕 TTC 5.02와 맑은 고딕 3종 6.68을 macOS와
Linux 사용자 글꼴에 적용했다. 새 공급으로 보호문서 23개를 Native와 fresh WASM에서
각 2,023쪽 재실행하고 사용자 요청에 따라 새로운 실측값을 정본에 반영했다. 상승 0쪽, 하락 0쪽, 동일 4,046쪽이며
누락은 0쪽이다.

[전쪽 실측](updates/mac-windows-font-alignment-20261202/observed-pages.tsv) ·
[상승·하락 0쪽](updates/mac-windows-font-alignment-20261202/changed-pages.tsv) ·
[하락 쪽 이미지 목록](updates/mac-windows-font-alignment-20261202/declined-images.tsv) ·
[측정 조건](updates/mac-windows-font-alignment-20261202/conditions.json) ·
[갱신 기록](updates/mac-windows-font-alignment-20261202/update.json)

## 2026-12-05 종합부동산세법의 한컴 2020 Print

원본 HWPX를 한컴 2020 `11.0.0.9172`의 Hancom PDF로 한 쪽씩 인쇄했다. 기존 한컴 2018
PDF에서 이름 없는 Type 3으로 기록된 글자 중 2,492자는 새 PDF에서 원본이 요청한
한양신명조 CID TrueType으로 기록된다. 6쪽의 쪽 크기와 추출 텍스트가 일치한다.
새 기준에 대한 고정 devel과 통합 후보의 Native·fresh WASM PNG는 양쪽 모두 6쪽이 동일하다.
새 PDF 기준 최저는 2쪽 Native 98.81%, fresh WASM 98.82%다.
기존 PDF와 하한의 출처는 갱신 영수증에 남긴다.

[한컴 Print](../../../../pdf/issue7905/mcp-11.0.0.9172/jongbu_law-2020.pdf) · [글꼴·전쪽 검증](../issue7905/mcp-print-20261205/validation.json) · [갱신 영수증](updates/issue7905-mcp-print-20261205.json)

## 2026-12-08 농업직업교육 보고서 등록

동일 원본과 데스크톱 한컴 2020의 Hancom PDF Print에 대한 Native와 fresh WASM 609쪽씩을
등록했다. 기존 4,046행은 그대로 보존했다. 등록된 페이지별 두 자리 표시값을 하한으로 적용한다.
[등록 영수증](updates/agri-vocational-20261208.json) ·
[입력·실제 글꼴 공급 조건](../planet_arc_10013_20261207/agri-protected-conditions.json)

## 2026-12-08 농업직업교육 보고서 WASM 211쪽 조정

보호문서 24종의 Native·fresh WASM 5,264행을 검증했다. 같은 Mac에서 동일한 원본,
독립 한컴 2020 Print, 글꼴 프로그램 52개, 96 DPI와 호환 세대 2022를 사용한
고정 devel과 후보의 WASM 211쪽은 모두 99.84%였으며 PNG SHA-256도 일치했다.
유지보수자 지시에 따라 이 한 행을 99.85%에서 99.84%로 조정했다. 다른 5,263행과
비교 방식은 그대로다. [갱신 영수증](updates/agri-vocational-wasm-p211-20261208.json) ·
[조건과 전쪽 대조](../integration_20261208_seo_planet_mars_arc/protected/comparison.json)

## 2026-12-09 sample10 제목의 하이픈 위치 보정

같은 HWP3 원본과 한컴 2020 Hancom PDF Print를 Native와 fresh WASM으로
763쪽씩 비교했다. 729쪽은 두 경로 모두 97.56%에서 100.00%로, 전쪽 최저는
99.57%로 올라갔다. 총 46행의 하한을 상향했다.
[새 전쪽 표와 공급 조건](../integration_20261209_edit_sample10/protected/sample10-conditions.json) ·
[변경 쪽과 값](updates/sample10-20261209.json)

농업직업교육 보고서의 fresh WASM 609쪽도 같은 보호 조건으로 확인했다.
211쪽 하한을 99.84%에서 99.85%로 상향했다.
[전쪽 표와 공급 조건](../integration_20261209_edit_sample10/protected/agri-wasm-conditions.json) ·
[갱신 영수증](updates/agri-wasm-20261209.json)

## 2026-12-14 편집·조판 통합의 보호값 상승 반영

코드 `4459c8b62a5f4aae6cf3a7a91b1709bcb2c1bf55`의 Native·fresh WASM 48개 데이터셋 5,264쪽을 같은 조건에서 검사했습니다. 하락·누락은 각각 0쪽이며 상승 2쪽의 공식 표시값을 상향했습니다. 원본과 독립 Print PDF, 비교 조건을 유지했습니다. [전쪽 검증](../integration_render_repair_20261213/protected-validation.json) · [갱신 영수증](updates/integration-render-repair-20261213.json).

## 2026-12-17 기여 PR 10건 통합 보호값 상승

코드 `04c9a39052cf34864d211d4e3edb5f68f77b7e71`에서 48개 데이터셋 5,264행 검증을 완료했다. 하락과 누락은 각각 0행이며 중첩 표 5·8·9쪽, 농업직업교육 보고서 84·312·577쪽의 Native·WASM 12행을 상향했다. [전쪽 검증](../integration_20261217_10442_10453/protected-validation.json) · [변경 영수증](updates/integration-20261217-10442-10453.json).


## 2026-12-21 오래된 이슈 13차 보호 기준 상향

동일 원본과 한컴 Print를 대상으로 Native·fresh WASM 5,264행을 검증해 하락·누락 0행, 2행의 상승을 확인했다.

- `agri-vocational` native 196쪽 99.73% → 99.74%.
- `agri-vocational` wasm 196쪽 99.74% → 99.75%.

[전쪽 검증](../issues-oldest-batch13-20261221/protected-validation.json) · [갱신 영수증](updates/issues-oldest-batch13-20261221.json).

## 2026-12-22 오래된 이슈 15차 보호 기준 상향

동일 원본과 한컴 Print의 Native·fresh WASM 5,264행에서 하락·누락 0행, 농업직업교육 보고서 582쪽의 두 backend 각각 99.98% → 100.00%를 확인했다. [전쪽 검증](../issues-oldest-batch15-20261222/protected-validation.json) · [갱신 영수증](updates/issues-oldest-batch15-20261222.json).

## 2026-12-24 오래된 이슈 28차 보호 기준 상향

동일 원본과 한컴 Print의 Native·fresh WASM 5,264행에서 하락·누락 0행, 2행의 상승을 확인했다.

- `agri-vocational` native 28쪽 99.96% → 100.00%.
- `agri-vocational` wasm 28쪽 99.96% → 100.00%.

[전쪽 검증](../issues-oldest-batch28-20261224/protected-validation.json) · [갱신 영수증](updates/issues-oldest-batch28-20261224.json).

## 2026-12-31 중첩 표와 농업직업교육 보고서

검증 코드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`의 Native와 fresh WASM 전쪽을 대조했다.
중첩 표는 Native 5·8·9·10쪽과 WASM 5·8·9쪽, 농업직업교육 보고서는 양쪽 모두
245·246·331·332쪽이 올랐다. 5,264행 중 15행을 상향하고 나머지 5,249행은 유지했다.
하락과 누락은 없었다.

[전쪽 비교](../integration_11148_11193_20261230/protected.tsv) · [상승값](../integration_11148_11193_20261230/differences.tsv) · [갱신 영수증](updates/integration-11148-11193-20261230.json)

## 2026-12-31 인쇄 경로의 보호값 상향

검증 코드 `2d5bd6fc4127c7e92c62e4734fad8b2637677b1a`의 Native와 fresh WASM 전쪽을 대조했다.
5,264행 중 4행을 상향하고 나머지 5,260행은 유지했다.
하락과 누락은 없었다.

[전쪽 비교](../integration_11194_11220_20261231/protected.tsv) · [상승값](../integration_11194_11220_20261231/differences.tsv) · [갱신 영수증](updates/integration-11194-11220-20261231.json)

## 2027-01-02 인쇄 경로의 보호값 상향

Native 수식 보정 `cafec37dfcc13e31e1951c28c0c5687dfd09f0fc`와 기존 검증본 `433d1be0f729e59726faaa54cb5aa686b4f6418a`에서 경로별 생산 이력을 구분했다. 농업직업교육 보고서의 101쪽과 196쪽이 두 경로에서 모두 상승했다.
5,264행 중 4행을 상향하고 나머지 5,260행은 유지했다.
하락과 누락은 없었다.

[전쪽 비교](../open_20261231/protected.tsv) · [상승값](../open_20261231/differences.tsv) · [갱신 영수증](updates/open-20261231.json)
