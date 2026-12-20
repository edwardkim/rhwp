# PR #10472 검토 — 한글 2024 휴먼명조 혼용 줄과 굴림체 한점 리더

## 최종 판정

**승인.** 원 PR의 제품 코드와 회귀 검사를 추가 메인터너 보정 없이 반영했으며 필수 로컬 검증을 완료했습니다. 원격 CI 및 mergeability는 통합 PR의 최신 head에서 확인할 조건입니다.

- [원 PR #10472](https://github.com/edwardkim/rhwp/pull/10472) · 작성자 `planet6897` · reviewer `jangster77`
- 원 head `f4a0e945f506e35c34b16bda9632a5fbd22d442f` · 통합 기준 `f06c703b0a8085b3ed5cd7ebf84b884f74160a7f` · 검증 코드 `7e4e5514cfa2d55f781b5d593f5096e9b5ceb552`

## 체리픽 적용

- `8308161d8a1a331ab91771b722c46a89a3a14c51` → `98699a828ed0b17b5ed571d1068c7335cb7a36fa`
- `dcdaac0267fedf152e3abdaaef1b205dd745fa32` → `08c222b913f2fb49522be3bce50ecde7655c8d96`
- `f4a0e945f506e35c34b16bda9632a5fbd22d442f` → `7e4e5514cfa2d55f781b5d593f5096e9b5ceb552`

## 조판 원칙 준수 및 독립 Print 검증

휴먼명조 HFT 한글과 TrueType 영문을 함께 사용하는 이전 저장 줄의 전진 변경, 2024 Print에서 굴림체 U+2024 한점 리더에 함초롬바탕을 공급하는 경우를 확인했습니다. 공통 `stored_advances_changed`는 저장 줄 유효성 판정과 셀 높이 및 실제 배치에서 같은 조건을 소비합니다. 2024 재저장본, 명확한 한글 전진과 고정폭 낫표·괄호 계약, 2020 호환 출력 및 기존 32·37쪽 표 배치를 보존합니다. 2024 Print 6·33쪽의 글줄 경계를 회귀로 확인했습니다.

독립 한컴 2024 13.0.0.564 Hancom PDF Print(40쪽) 및 기존 한컴 2020 Print(40쪽)와 96 DPI로 대조했습니다. 원본과 PDF SHA, 실제 공급 글꼴을 결과별로 기록합니다. 제출 인쇄 기록의 7종 중 다섯 파일은 SHA까지 일치하며 굴림·바탕 TTC는 Mac 공급본의 버전 차이가 있습니다. 2024의 18·25쪽 제목 영역 차이가 기준판에도 존재하고 후보와 픽셀이 같음을 확인했습니다. 휴먼엑스포 포함 HMFMMUEX.TTC를 추가 공급한 18·25쪽 실측도 98.03%·98.28%로 동일했습니다. 전체 80쪽 및 두 backend에서 98% 이상이고 동일 Mac devel 대비 하락 0쪽입니다.

원 PR 제출 TSV 대비 낮은 값을 동일 조건으로 다시 비교했습니다. 원 head fresh WASM을 새로 빌드해 Mac의 같은 Chromium·입력·font 공급에서 통합과 2024·2020 각 40쪽의 픽셀이 모두 동일했습니다. Native 동일 조건 결과는 Linux x86_64의 한 호스트에서 동일한 일곱 글꼴 프로그램·입력·PDF, 동일한 96 DPI/print/compat 조건으로 각각 fresh Native release를 실행하여 2024·2020 모두 각 40쪽의 PNG SHA-256 및 실루엣 TSV 전쪽이 동일함을 확인했습니다(각 최저 98.03%, 98.28%). 외부 문서 이슈 #1095는 여러 문서의 넓은 표 겹침 문제이므로 이 PR 검증 범위를 원 PR 댓글로 연결합니다.

| 문서 | Native 최저 | WASM 최저 | devel 대비 하락 |
|---|---:|---:|---:|
| acrc-2024 (40쪽) | 98.03% | 98.25% | 0 |
| acrc-2020 (40쪽) | 98.28% | 98.36% | 0 |

- acrc-2024 native [기준 TSV](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/base.tsv) · [후보 TSV](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/submitted.tsv) · [전쪽 비교](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/comparison.json).
  - 6쪽 [review](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/review_006.png) · [overlay](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/overlay_006.png).
  - 12쪽 [review](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/review_012.png) · [overlay](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/overlay_012.png).
  - 18쪽 [review](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/review_018.png) · [overlay](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/overlay_018.png).
  - 25쪽 [review](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/review_025.png) · [overlay](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/overlay_025.png).
  - 32쪽 [review](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/review_032.png) · [overlay](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/overlay_032.png).
  - 33쪽 [review](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/review_033.png) · [overlay](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/overlay_033.png).
  - 37쪽 [review](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/review_037.png) · [overlay](../assets/integration_20261217_10470_10472/10472/native/acrc-2024/overlay_037.png).
- acrc-2024 wasm [기준 TSV](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/base.tsv) · [후보 TSV](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/submitted.tsv) · [전쪽 비교](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/comparison.json).
  - 6쪽 [review](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/review_006.png) · [overlay](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/overlay_006.png).
  - 12쪽 [review](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/review_012.png) · [overlay](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/overlay_012.png).
  - 18쪽 [review](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/review_018.png) · [overlay](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/overlay_018.png).
  - 25쪽 [review](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/review_025.png) · [overlay](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/overlay_025.png).
  - 32쪽 [review](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/review_032.png) · [overlay](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/overlay_032.png).
  - 33쪽 [review](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/review_033.png) · [overlay](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/overlay_033.png).
  - 37쪽 [review](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/review_037.png) · [overlay](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2024/overlay_037.png).
- acrc-2020 native [기준 TSV](../assets/integration_20261217_10470_10472/10472/native/acrc-2020/base.tsv) · [후보 TSV](../assets/integration_20261217_10470_10472/10472/native/acrc-2020/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10470_10472/10472/native/acrc-2020/submitted.tsv) · [전쪽 비교](../assets/integration_20261217_10470_10472/10472/native/acrc-2020/comparison.json).
  - 6쪽 [review](../assets/integration_20261217_10470_10472/10472/native/acrc-2020/review_006.png) · [overlay](../assets/integration_20261217_10470_10472/10472/native/acrc-2020/overlay_006.png).
  - 33쪽 [review](../assets/integration_20261217_10470_10472/10472/native/acrc-2020/review_033.png) · [overlay](../assets/integration_20261217_10470_10472/10472/native/acrc-2020/overlay_033.png).
- acrc-2020 wasm [기준 TSV](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2020/base.tsv) · [후보 TSV](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2020/silhouette.tsv) · [제출 TSV](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2020/submitted.tsv) · [전쪽 비교](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2020/comparison.json).
  - 6쪽 [review](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2020/review_006.png) · [overlay](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2020/overlay_006.png).
  - 33쪽 [review](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2020/review_033.png) · [overlay](../assets/integration_20261217_10470_10472/10472/wasm/acrc-2020/overlay_033.png).

[원 head 동일 조건 WASM](../assets/integration_20261217_10470_10472/10472/source-identity/wasm-comparison.json) · [원 head 동일 조건 Native](../assets/integration_20261217_10470_10472/10472/source-identity/native-comparison.json).

## 공통 검증

[전체 보호 및 회귀 결과](../assets/integration_20261217_10470_10472/README.md).

## Merge 후 contributor PR comment 계획

병합 확인 후 [#10472](https://github.com/edwardkim/rhwp/pull/10472)에 한국어 존댓말로 기여에 감사하고, 2024 Print의 6·33쪽 글줄 경계 복구와 2020 호환 출력 40쪽 보존을 알립니다.

- 한컴 2024 Print의 6쪽 Native 91.66% → 99.98%, WASM 91.60% → 99.99%, 33쪽 Native 96.23% → 99.36%, WASM 96.21% → 99.36%로 개선됐습니다. 두 호환 대조군 전쪽 최저와 모든 기준값 하락 0쪽을 표로 전달합니다.
- 원 head와 통합 후보는 동일 Mac fresh WASM 및 동일 Linux Native에서 각각 80쪽 픽셀이 모두 같았습니다. 제출 환경의 원본 글꼴 프로그램 두 TTC의 버전 차이를 설명하며, 통합에서 추가 제품 코드 보정은 없습니다.
- 병합 SHA에서 검증할 그림은 2024 6·33쪽과 12·18·25·32·37쪽 경계 및 2020 대조군 6·33쪽의 Native/fresh WASM raw·review·overlay입니다. 전쪽 TSV, 원 head 동일 조건 비교와 공통 검사 기록을 함께 게시합니다.
- 관련 외부 이슈는 여러 문서에 대한 보고이므로 이 PR의 10607 문서 검증 결과를 원 PR에 연결합니다. 최신 CI·원 PR reviewer 요청 정리 및 종료를 확인합니다.
