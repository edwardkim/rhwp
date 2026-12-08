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
320쪽의 HCI Poppy 차이와 이 Mac의 WASM 347쪽 점수(97.89%)는 양쪽에서 확인했다.
[워커·글꼴 조건과 PNG 해시](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/wasm-worker-font-isolation.json)

## 최종 공통 검증

비교 기준은 `65f4039b159d20d40ea30e9302c62b0fb2fc2d4e`, Native·fresh WASM 생산 소스는 `fd8dc5b89eddc1ad7eaafa24db6b3b297d4ad2c0`다. 최소 글꼴 환경에서 코드 검증 HEAD `bc9ed7d4471546b01753548d95acfe36259f8c8a`의 전체 회귀 14,806건과 Native Skia 검사를 통과했다. 두 SHA 사이 변경은 테스트 전용 초기값이다. [통합 검증 기록](../assets/integration_20261208_seo_planet_mars_arc/README.md)

## 최종 전쪽 Visual Sweep

Windows 데스크톱 한컴 2020·2024의 Hancom PDF 인쇄본을 사용했다. 아래 표에는 페이지별 보정 전 raw 실루엣의 두 자리 표시값을 기록했다. [원본·기준 PDF·조건·모든 증적](../assets/integration_20261208_seo_planet_mars_arc/claims/index.json)

| 입력 | 검증 경로 | 쪽수 | 최저 raw | 전쪽 TSV | 같은 쪽 review·overlay |
| --- | --- | ---: | ---: | --- | --- |
| `1051000-201000050_mode4_final_report` | Native | 431 | 96.55% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/native/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/native/png/candidate.tsv) | 148쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/native/png/p148/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/native/png/p148/overlay.png) · 320쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/native/png/p320/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/native/png/p320/overlay.png) · 323쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/native/png/p323/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/native/png/p323/overlay.png) · 347쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/native/png/p347/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/native/png/p347/overlay.png) · 362쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/native/png/p362/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/native/png/p362/overlay.png) |
| `1051000-201000050_mode4_final_report` | fresh WASM | 431 | 96.63% | [devel](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/wasm/png/devel.tsv) · [후보](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/wasm/png/candidate.tsv) | 148쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/wasm/png/p148/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/wasm/png/p148/overlay.png) · 320쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/wasm/png/p320/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/wasm/png/p320/overlay.png) · 323쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/wasm/png/p323/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/wasm/png/p323/overlay.png) · 347쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/wasm/png/p347/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/wasm/png/p347/overlay.png) · 362쪽 [review](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/wasm/png/p362/review.png) [overlay](../assets/integration_20261208_seo_planet_mars_arc/claims/10046/1051000-201000050_mode4_final_report/wasm/png/p362/overlay.png) |

### 원 PR head 동일 조건 비교

| 입력·출력 | 쪽수 | 원 제출표 대비 후보 하락 | 같은 Mac의 원 head 대비 후보 하락 |
| --- | ---: | ---: | ---: |
| `1051000-201000050_mode4_final_report · native · png` | 431 | 291 | 0 |
| `1051000-201000050_mode4_final_report · wasm · png` | 431 | 91 | 0 |

[원 head·전쪽 비교·조건](../assets/integration_20261208_seo_planet_mars_arc/claims/original-source-comparison.json)
