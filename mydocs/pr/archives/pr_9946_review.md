# PR #9946 리뷰 — 대형 보고서 표의 저장 프레임과 쪽 소속

## 최종 판정

**메인터너 보정 후 수용 가능 — #9833 해결 범위의 로컬 검증 완료.** 로컬 통합 후보 `b5285f2331bd`에서 원 PR의 변경을 검증했습니다.

## 접수 정보

| 항목 | 값 |
| --- | --- |
| 원 PR | [#9946](https://github.com/edwardkim/rhwp/pull/9946) · `planet6897` · devel |
| 원 head | `33b861db7210cb812dbdc64c092bd3442fbb77c3` |
| 기준 devel | `13aec302fce22bc112653673261fb83279268e7d` |
| 로컬 통합 검증 코드 | `b5285f2331bdfc0b98c9486a89994f4cdebd71b2` |
| 관련 이슈 | [#9833](https://github.com/edwardkim/rhwp/issues/9833) |

## 변경과 검토 범위

- 농업직업교육 보고서에서 빈 표 호스트 줄의 공간을 뒤 문단에 반영한다. 여러 줄인 셀 호스트의 중첩 표는 첫 줄 앞만 닫는다.
- 나뉜 행의 예약 공간과 실제 배치 컷을 보존하여 한컴 PDF와 같은 609쪽을 만들고, 표나 문단의 누락·중복을 확인한다.
- 기존 수정으로 맞춰진 고용형태 보고서 5·12·32쪽과 농업직업교육 보고서 5·590쪽의 공간 및 소유 관계를 유지한다.

## 체리픽과 보정

| 원 커밋 | 통합 커밋 |
| --- | --- |
| `ed414dbf3e389d80b28d85756a372226117bb192` | `e23781cdaea40f46aa44a425d121824b82428953` |
| `feefce9777b8e46be3aaf9f8ad5a44bd4bcd16d6` | `fc75e66ee33b07fee38c062470b7729811684822` |
| `33b861db7210cb812dbdc64c092bd3442fbb77c3` | `8f7cf88ec2c4e63ea1966582308956789dd59d97` |

## 최신 devel 재현

농업직업교육 보고서는 Native와 WASM에서 모두 610쪽이다. 609쪽 PDF와 쪽 번호가 같아도 뒤 구간의 내용이 한 쪽 밀릴 수 있다.

## 검증 입력과 결과

- 원본 `samples/issue9833/agri_vocational_education_report.hwp` · SHA-256 `de0e41d50fda20cee6f3b20ab5fd093b4017ea89ed13f68dc3453515599a9887`
- 독립 기준 `pdf/issue9833/agri_vocational_education_report-2020.pdf` · SHA-256 `0202c2246246adcbdd54df13e51f5c63476dc610d449dbdbeca61e251ae5ba94`
- 데스크톱 Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 Print · 609쪽
- 주장 확인 쪽 1,5,486,504,516,590 · Native/fresh WASM Print 96 DPI

- 원본 `samples/issue9833/employment_status_0254.hwp` · SHA-256 `34b8ecb5a131bfbebe6d75b2ce9db6c596b18844b1db40d13ed0160afbcdb737`
- 독립 기준 `pdf/issue9833/employment_status_0254-2020.pdf` · SHA-256 `f2893e4c106b4400ac7b0226010b41542f985cb37a7cd2e5d1c3c82ab4558990`
- 데스크톱 Hwp 2020 11.0.0.9172 · Hancom PDF 1.3.0.550 Print · 32쪽
- 주장 확인 쪽 5,12,32 · Native/fresh WASM Print 96 DPI



## 현재 코드 실측

- 농업직업교육 보고서는 609쪽, 고용형태 보고서는 32쪽이다. 저장된 표 원점과 쪽 이동의 보정은 실제 Native 및 fresh WASM 인쇄 경로에서 확인한다.
- 시설오염 연구 보고서 126쪽의 기존 원본은 58.22%였다. 통합 초기 한 줄 표 호스트에 이전 문단 간격 660 HWPUNIT가 중복 반영되어 55.84%로 내려갔다. 여러 줄 호스트에만 간격을 복원하도록 좁힌 뒤 126쪽 Native PNG는 devel과 같은 SHA-256이다. 농업직업교육 원본 PDF 167쪽의 다섯 줄 호스트는 100.00%를 유지했다.

## 메인터너 보정과 확인

- 여러 줄 표 호스트와 각주·묶음 제목의 쪽 소속, 표 마지막 줄의 예약 공간을 보존했습니다. 한 줄 호스트에서 이전 문단 간격이 중복되던 범위를 좁혀 시설오염 연구 보고서 126쪽 출력을 기준과 동일하게 복원했습니다.
- 굴림을 공급한 인쇄 경로에서 한양신명조의 저장 자간과 작은따옴표 전진을 보존했습니다. 한컴바탕 한점 리더는 윤곽을 공급하고 원본 전각 폭을 유지했습니다.
- 로컬 글꼴을 사용하는 Studio에서는 원래 패밀리와 실제 프로그램을 우선하고, 한양신명조 영문에 인쇄용 굵기 전진이 중복되던 경로를 고쳤습니다. 자른 BMP의 출력 또는 캐시가 원본 영역과 파생 자원을 혼동하지 않도록 보완했습니다.
- 270쪽의 가운데 정렬 셀에서 가시 글줄이 말미 전각 공백 폭의 절반만큼 왼쪽으로 밀렸습니다. 말미 공백을 정렬 폭에서 제외하고 원문의 글자와 전진을 유지했습니다.
- 농업 보고서의 제목에서 한글 MDotum과 영문 한컴바탕을 분리했습니다. 321쪽에서 괄호는 영문 슬롯에 배치하고, 한글 음절은 MDotum이 선언한 전각 고정폭 격자를 사용했습니다. 438쪽의 아래 따옴표에는 해당 글리프를 공급한 돋움의 전진폭을 적용했습니다.
- 표·쪽 흐름은 `e9403a4b77`부터 `5b3ad0b080`까지 보정했습니다. 인쇄 자간·윤곽과 Studio 글꼴 선택은 `238a6f5ad3`, `cb543560af`, `e6f3ee170d`, `a6d40005b2`, `b9393be1a1`, `2236e7b06a`에 기록했습니다. 인쇄 이미지 보정은 `f1b7686036`, `eb7574477a`, `2236e7b06a`에 있습니다.
- 개요 번호의 한양신명조 기호는 `c18d248a54`에서 원래 윤곽을 보존했고, 270쪽 말미 전각 공백은 `b5285f2331bd`의 셀 글줄 폭 계산에서 확인했습니다.
- 72·89·318쪽의 문체부 돋음체는 한컴 PDF의 MDotum과 글리프 윤곽·전진폭 106개를 확인한 실제 `MG.TTF`로 공급했습니다. [MDotum 대조 기록](../assets/planet_arc_10013_20261207/agri-mdotum-provenance.json) · [한컴 전각 고정폭 실측](../assets/planet_arc_10013_20261207/agri-mdotum-fixed-pitch-provenance.json)

## 원 PR head와 통합 후보의 Visual Sweep

| 입력 | 경로 | 측정 쪽수 | 최저 | 원 PR 재현본 대비 하락 | 전체 TSV |
| --- | --- | ---: | --- | ---: | --- |
| agri-vocational | native | 609/609 | 99.28% (576쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/silhouette.tsv) · [원 PR 재현본](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/original-head-silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/comparison.json) |
| agri-vocational | wasm | 609/609 | 99.29% (36·576쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/silhouette.tsv) · [원 PR 재현본](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/original-head-silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/comparison.json) |
| employment-status | native | 32/32 | 99.58% (3쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/employment-status/native/silhouette.tsv) · [원 PR 재현본](../assets/planet_arc_10013_20261207/claims/employment-status/native/original-head-silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/employment-status/native/comparison.json) |
| employment-status | wasm | 32/32 | 99.59% (3쪽) | 0 | [통합 후보](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/silhouette.tsv) · [원 PR 재현본](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/original-head-silhouette.tsv) · [대조 기록](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/comparison.json) |

### 같은 쪽의 직접 증적

- `agri-vocational` 1쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-001.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-001.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-001.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-001.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-001.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-001.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-001.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-001.png)
- `agri-vocational` 5쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-005.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-005.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-005.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-005.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-005.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-005.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-005.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-005.png)
- `agri-vocational` 62쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-062.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-062.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-062.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-062.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-062.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-062.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-062.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-062.png)
- `agri-vocational` 72쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-072.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-072.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-072.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-072.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-072.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-072.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-072.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-072.png)
- `agri-vocational` 80쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-080.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-080.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-080.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-080.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-080.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-080.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-080.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-080.png)
- `agri-vocational` 237쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-237.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-237.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-237.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-237.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-237.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-237.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-237.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-237.png)
- `agri-vocational` 270쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-270.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-270.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-270.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-270.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-270.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-270.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-270.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-270.png)
- `agri-vocational` 321쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-321.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-321.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-321.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-321.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-321.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-321.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-321.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-321.png)
- `agri-vocational` 438쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-438.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-438.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-438.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-438.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-438.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-438.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-438.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-438.png)
- `agri-vocational` 486쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-486.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-486.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-486.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-486.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-486.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-486.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-486.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-486.png)
- `agri-vocational` 499쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-499.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-499.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-499.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-499.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-499.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-499.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-499.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-499.png)
- `agri-vocational` 500쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-500.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-500.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-500.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-500.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-500.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-500.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-500.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-500.png)
- `agri-vocational` 504쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-504.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-504.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-504.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-504.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-504.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-504.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-504.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-504.png)
- `agri-vocational` 516쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-516.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-516.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-516.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-516.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-516.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-516.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-516.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-516.png)
- `agri-vocational` 590쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/raw-590.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/pdf-590.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-590.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-590.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/raw-590.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/pdf-590.png) · [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-590.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-590.png)
- `employment-status` 12쪽 · native [raw](../assets/planet_arc_10013_20261207/claims/employment-status/native/raw-012.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/employment-status/native/pdf-012.png) · [review](../assets/planet_arc_10013_20261207/claims/employment-status/native/review-012.png) · [overlay](../assets/planet_arc_10013_20261207/claims/employment-status/native/overlay-012.png) · wasm [raw](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/raw-012.png) · [한컴 PDF](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/pdf-012.png) · [review](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/review-012.png) · [overlay](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/overlay-012.png)

## 통합 후보의 로컬 검사

최소 글꼴 환경의 Rust 회귀와 Native Skia 검사 결과입니다. [검증 기록](../assets/planet_arc_10013_20261207/rust-validation.json)

## 실제 Studio 화면

Chrome에서 로컬 글꼴 face 1,633개를 감지했습니다. 255쪽은 97.65%에서 99.45%로 올랐고 확인한 7쪽의 최저값은 98.56%였습니다. [Studio TSV](../assets/planet_arc_10013_20261207/studio/agri-silhouette.tsv) · [보정 전 review](../assets/planet_arc_10013_20261207/studio/agri-255-before-review.png) · [보정 전 overlay](../assets/planet_arc_10013_20261207/studio/agri-255-before-overlay.png) · [보정 후 review](../assets/planet_arc_10013_20261207/studio/agri-255-review.png) · [보정 후 overlay](../assets/planet_arc_10013_20261207/studio/agri-255-overlay.png)

## Merge 후 contributor PR comment 계획

- 원 head와 **메인터너 보정 후 수용 가능** 판정을 본문의 체리픽·검증 기록과 함께 확인합니다. 통합 PR 링크, 실제 병합 SHA, 통과한 검사, 원 기여에 대한 감사를 남깁니다.
- 한컴 Print와 동일 쪽을 확인한 결과를 설명하고, 아래 review·overlay를 실제 병합 SHA로 고정한 Markdown 이미지로 게시합니다.

| 입력 | 경로 | 페이지 | raw 실루엣 | review · overlay |
| --- | --- | ---: | ---: | --- |
| agri-vocational | native | 1 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-001.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-001.png) |
| agri-vocational | native | 5 | 99.99% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-005.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-005.png) |
| agri-vocational | native | 62 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-062.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-062.png) |
| agri-vocational | native | 486 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-486.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-486.png) |
| agri-vocational | native | 499 | 99.99% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-499.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-499.png) |
| agri-vocational | native | 500 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-500.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-500.png) |
| agri-vocational | native | 504 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-504.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-504.png) |
| agri-vocational | native | 516 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-516.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-516.png) |
| agri-vocational | native | 590 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/review-590.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/native/overlay-590.png) |
| agri-vocational | wasm | 1 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-001.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-001.png) |
| agri-vocational | wasm | 5 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-005.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-005.png) |
| agri-vocational | wasm | 62 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-062.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-062.png) |
| agri-vocational | wasm | 486 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-486.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-486.png) |
| agri-vocational | wasm | 499 | 99.99% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-499.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-499.png) |
| agri-vocational | wasm | 500 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-500.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-500.png) |
| agri-vocational | wasm | 504 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-504.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-504.png) |
| agri-vocational | wasm | 516 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-516.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-516.png) |
| agri-vocational | wasm | 590 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/review-590.png) · [overlay](../assets/planet_arc_10013_20261207/claims/agri-vocational/wasm/overlay-590.png) |
| employment-status | native | 5 | 99.60% | [review](../assets/planet_arc_10013_20261207/claims/employment-status/native/review-005.png) · [overlay](../assets/planet_arc_10013_20261207/claims/employment-status/native/overlay-005.png) |
| employment-status | native | 12 | 99.86% | [review](../assets/planet_arc_10013_20261207/claims/employment-status/native/review-012.png) · [overlay](../assets/planet_arc_10013_20261207/claims/employment-status/native/overlay-012.png) |
| employment-status | native | 32 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/employment-status/native/review-032.png) · [overlay](../assets/planet_arc_10013_20261207/claims/employment-status/native/overlay-032.png) |
| employment-status | wasm | 5 | 99.60% | [review](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/review-005.png) · [overlay](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/overlay-005.png) |
| employment-status | wasm | 12 | 99.86% | [review](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/review-012.png) · [overlay](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/overlay-012.png) |
| employment-status | wasm | 32 | 100.00% | [review](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/review-032.png) · [overlay](../assets/planet_arc_10013_20261207/claims/employment-status/wasm/overlay-032.png) |
- 메인터너 보정과 확인 절의 원인과 보정 SHA를 함께 알립니다.
