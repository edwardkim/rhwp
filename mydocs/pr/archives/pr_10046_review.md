# PR #10046 검토 — #8481 mode4 최종보고서 431쪽을 한/글 2024 Print 와 맞춘다 (표 앵커·나뉜 행·끝 행·음수 오프셋 여백)

## 최종 판정

**메인터너 보정 후 승인**

| 항목 | 값 |
| --- | --- |
| 원 PR | [#10046](https://github.com/edwardkim/rhwp/pull/10046) · planet6897 |
| 원 head | `d86fe39f9efa9001482175f90cac37d7b78fc0e7` |
| 비교 기준 | `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e` |
| 체리픽 | `0782469c268bd9cefcb61fd9d6ccde51464f3be7`, `9af41005b43776ec9ccc3bf96db20f19f4aa9c44`, `d4736e92464102bf9e4c283952acdbb29679d090`, `436b49031b84d6eb533b044e679c256122195920`, `85de9f264eecb893d9b74b3c79baf5882e16d780`, `0e2cb667c01058609e0f194a2127a322a67d3cdc`, `f887a1f1134ea2d3713e9239b01f55390df0b99c`, `ea8f32bca3a76c7d921621c8768c423ddd40301a`, `5b2d872cd125dc93384f0474afcdab3e71484809`, `066926d60b1dc0e078f191da0fe5e3d548d466dc`, `6af584ef2e7391e7e21aa920d132092aaa5810d3`, `3f81095c34d7b8210ed46998ecb9a49abe225628`, `af194353de4b645b0608750d6a0bf02de9128bf5`, `8466ff01aaf617cae13e5df7d48debd6f635b131`, `799d974a550e7c67e688e7fc92f49e294488235f`, `08db80f72867e1fe9a69213572cbf0fbd38651e1`, `6e1225d8f599f63e85739ce475a883dff654a587`, `664b0e0eada125bc209d44e6e9e2f7796cf1dfee`, `985e3d3f610f1886822331cda9324c0accd44548`, `0a3922e0942c8566f2acf76352de871b6ababcab`, `6284e39b0182da249a42675dedac2dc42f12fc60`, `92c5f2bc7c1b81794dfb9bab0bdc7d6b63723cc8`, `2f85a9f204873990a50c509a6e5dd4670cee9857` |
| 1차 Native·WASM | `572317d6c8fe7f6816b0f8efccec7e3e7a90c35b` |

## 변경과 검증

표 앵커, 행 분할과 끝, 음수 오프셋, 굵은 휴먼명조 전진을 한컴 2024 Print와 비교했다. 중첩 표의 한컴 2020 경계까지 바뀐 원인을 확인해 호환 세대를 공통 글자 측정까지 전달했다. 보정 후 Native에서 중첩 표 전 17쪽이 devel PNG와 일치했고 mode4 362쪽은 보정 전 후보 PNG와 일치했다. mode4는 같은 Mac의 원 head를 다시 빌드하여 양쪽 출력 431쪽씩을 대조했다.

1차 최소 글꼴 전체 회귀에서 이 PR의 명시 회귀 16건이 통과했다.

같은 Chrome·호환 세대·페이지별 실행 그룹으로 재측정한 결과, 원 head 대비
Native·fresh WASM 하락은 모두 0쪽이다. WASM 워커 그룹 수가 4개와 3개로 달랐을
때는 브라우저가 그룹의 글꼴 사용 요청을 합쳐 로드하면서 7쪽의 PNG가 달랐다.
같은 그룹과 실제 등록한 face에서 해당 7쪽의 PNG SHA-256이 모두 일치했다.
[워커·글꼴 조건과 PNG 해시](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/wasm-worker-font-isolation.json)

## 98% 미달 보정

초기 후보에서 Native 320쪽 96.55%, fresh WASM 320쪽 96.63%와 347쪽 97.89%를
확인해 병합을 보류했다. 원 PR은 320쪽의 98% 미달을 HCI Poppy 공급 차이로 설명했다. 같은 Mac의 Print 확대 대조에서 표 하단 위치 차이도 확인했다. 347쪽에서는 굵은 제목의 글자 간격이 한컴 Print보다 좁았다.
원본 HWP와 독립 한컴 2024 Print PDF를 보존한 상태에서 제품 소스 `0abebdb47de76f360cc2d37b58bc064121e0b919`를 보정했다.

- **320쪽 표 하단.** 마지막 저장 줄과 실효 상하 안 여백이 개체 높이 9,602HU를
  정확히 닫는다. 저장 칸 높이 9,288HU를 쓰던 경로에서 표 아래선이 약 4px 위로 올라왔다.
  자리차지 1칸 표의 닫힌 저장 프레임을 높이와 내용 정렬에 함께 적용했다.
- **347쪽 제목.** 원본이 요청한 태 가는 헤드라인T의 굵은 제목이 WASM에서 좁게 모였다.
  한컴 PDF의 53개 인접 한글 원점 간격 중앙값은 14pt·장평 93% 보정 후 1.05069em이었다.
  같은 원 글꼴 프로그램의 기존 굵은 전진 계약에 해당 family를 포함했다.
  [한컴 Print 글자 원점과 전진](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/p347-type3-advance.json)

## 최종 전쪽 Visual Sweep

| 출력 | 쪽수 | 초기 최저 | 보정 후 최저 | 98% 미달 | 동일 환경 원 PR 대비 하락 | 전쪽 TSV |
| --- | ---: | ---: | ---: | ---: | ---: | --- |
| Native | 431 | 96.55% | 98.47% | 0 | 0 | [이전](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/previous.tsv) · [원 PR](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/original-head.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/candidate.tsv) |
| fresh WASM | 431 | 96.63% | 98.42% | 0 | 0 | [이전](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/previous.tsv) · [원 PR](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/original-head.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/candidate.tsv) |

두 경로에서 같은 원본·기준 PDF·96 DPI·호환 2024 및 공급 글꼴로 비교했다.
WASM은 같은 Chrome과 페이지 워커별 등록 글꼴을 확인했다. Native 1쪽과 WASM 10쪽이
개선됐고, 기존 통합 후보와 원 PR을 같은 Mac에서 다시 측정한 값에 대한 하락은 0쪽이다.
[페이지별 비교와 개선값](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/comparison.json)

| 쪽 | Native | fresh WASM |
| --- | --- | --- |
| 320 | 96.55% → **99.91%** · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p320/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p320/overlay.png) | 96.63% → **99.93%** · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p320/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p320/overlay.png) |
| 347 | 99.63% · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p347/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p347/overlay.png) | 97.89% → **99.72%** · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p347/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p347/overlay.png) |

최소 글꼴 환경의 Native Skia 집중 회귀 17건이 통과했다. 320쪽은 마지막 저장 줄과 실효 안 여백이
그려진 표 높이를 닫는 관계를 회귀로 고정했다.

## 원 PR 대표 페이지의 최종 증적

| 쪽 | 주장 경계 | Native | fresh WASM |
| --- | --- | --- | --- |
| 333 | 분할 표 첫 조각 위 여백 | 99.91% · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p333/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p333/overlay.png) | 99.94% · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p333/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p333/overlay.png) |
| 356 | 부록 5 제목 뒤 표 앵커 | 99.97% · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p356/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p356/overlay.png) | 99.96% · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p356/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p356/overlay.png) |
| 394 | 예산 컷 끝 행 | 100.00% · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p394/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p394/overlay.png) | 99.98% · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p394/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p394/overlay.png) |
| 404 | 넘치는 블록 머리 조각 | 99.99% · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p404/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p404/overlay.png) | 99.99% · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p404/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p404/overlay.png) |

## 최종 소스 회귀와 보호문서

최종 소스의 최소 글꼴 전체 회귀는 **14,807건 통과, 45건 제외**였다. CI와 같은 Native Skia 검사에서 라이브러리와 21개 통합 모듈의 4,251건을 통과했다.
보호문서 24종의 두 출력 경로, 총 **5,264행**이 보호값을 유지했다.
[최종 회귀](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/latest-validation.json) · [최종 보호문서](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/protected-audit.json)

## Merge 후 contributor PR comment 계획

원 head d86fe39f9efa9001482175f90cac37d7b78fc0e7의 변경을 확인하고 통합 PR #10082의 병합 SHA와 [정확한 코드 후보의 CI](../assets/integration_20261208_seo_planet_mars_arc/code-ci.json)를 연결한다.
최종 판정에 명시한 메인터너 보정의 이유와 보정 SHA를 함께 적는다.

같은 쪽의 raw PNG·한컴 PDF PNG·review·overlay를 본문에서 보이게 첨부한다.

- Native 320쪽 raw 99.91% · [raw](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p320/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p320/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p320/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/native/p320/overlay.png)
- fresh WASM 320쪽 raw 99.93% · [raw](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p320/raw.png) · [한컴 PDF PNG](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p320/pdf.png) · [review](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p320/review.png) · [overlay](../assets/integration_20261208_seo_planet_mars_arc/mode4-threshold-repair/wasm/p320/overlay.png)
347쪽 굵은 제목의 fresh WASM 99.72%와 원 PR의 333·356·394·404쪽도 review·overlay를 첨부한다.
