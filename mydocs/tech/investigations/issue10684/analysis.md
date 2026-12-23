# #10684 인라인 글상자의 여러 줄 높이

## 재현과 원인

#10678은 저장 줄 없는 좁은 글상자의 실제 글줄 폭을 최소 1,440 HU로 보정했다. 그 이후에도 여러 줄이 필요한 내용에서는 내부 그리기 상자만 커지고, 원래 1,356 HU의 호스트 줄이 다음 문단을 위에 배치한다. `samples/issue10684/multiline-inline-box.hwpx`는 앞선 fixture에서 첫 세 글상자 폭과 내부 텍스트를 변경했으며 마지막 두 개의 한 줄 글상자는 대조군이다. [생성 코드](create_fixture.py)로 재현할 수 있다.

소스 모델의 `flow_height_hu()`는 저장 프레임과 실제 저장 높이를 사용하는데, 내부 저장 줄이 없다면 여러 줄의 새 조판 높이를 아직 알 수 없다. HWPX에서 합성 글줄을 가진 본문 host를 대상으로, 순수 가로 인라인 사각형의 실제 글줄 폭을 기존 `cell_inner_text_width`와 공통 문단 재조판에서 가져온다. 여러 줄의 끝 높이로 표시용 사본의 개체 크기와 호스트 줄을 함께 갱신한다. 후속 문단은 기존 프레임 투영 경로의 세로 이동 규칙을 소비한다. 저장된 줄, 크기 보호, 회전·변형, 묶음 또는 기존 높이 소유권이 다른 프레임은 기존 경로를 유지한다. 원본 직렬화 속성은 투영 과정에서 변경하지 않는다.

## 독립 한컴과 전쪽 비교

한컴 2024 13.0.0.4225, Hancom PDF 1.3.0.550, 96 DPI, compat 2024. [MCP 영수증](mcp-status.json). 입력 SHA-256 `d14357245f69866ec4eae0304a4a09391ec205b512e6985b0656aa99d0beb825`, PDF SHA-256 `eb4cf5fffc219b6b09861c60aa2ab703407d7de46d5272207be336d58438ca9e`. 함초롬바탕 `HANBatang.ttf` SHA-256 `c5d544769d832477d48b7318222b9c3c2eced25455f7ba9acb23060dcecac104`를 두 경로에 공급했다. 변경 전 제품은 `55d3055af8`의 Native `7f15716fa2f7e1dfe9744ec3e596e7c0deb31aadec2060d80e6a4e175c7fa9ef`, WASM `094f9ecb338e012bb69a8782cb2e9e9719e69054ffa52719f66603791257a2a2`이다. 새 기준 `319cbad521`으로 리베이스한 뒤 첫 #10684 보정의 소스 diff SHA-256 `2e032d04001f42135c19405ecb275180af1eed9c1497b3f491b59ebcdf05326a`, Native `a41da4eca6960f7dbc3a3b82e6f12f5487e7f4799f9e711f5f3d447135a2720c`, fresh WASM `16bf8bcda8482a8ede02c999b5322709984a323fc4ea9cc6e9516355698affad`를 사용했다. Native는 로컬 release-test native-skia, WASM은 로컬 새 dev 빌드다.

| 경로 | 전 1쪽 기준 → 첫 보정 | 증적 |
| --- | ---: | --- |
| Native Skia | 36.26% → 100.00% | [기준 TSV](native/before.tsv), [보정 TSV](native/v1.tsv), [기준 review](native/before-review-001.png), [보정 review](native/v1-review-001.png) |
| fresh WASM | 36.23% → 100.00% | [기준 TSV](wasm/before.tsv), [보정 TSV](wasm/v1.tsv), [기준 review](wasm/before-review-001.png), [보정 review](wasm/v1-review-001.png) |

독립 PDF에서 각 사각형의 높이는 34.68, 55.94, 55.94, 18.06, 18.06px이다. 소스 폭 및 원본 줄 부재를 유지하며 후보 사각형과 뒤 문단의 좌표는 독립 96 DPI 좌표의 ±1px 이내다. 이번 증적은 첫 보정에 대한 실제 측정이다. 통합 최종 head의 회귀·보호 문서 및 시각 판정은 별도 최종 검증 기록을 따른다.

# 회귀 결과

새 보정의 `multiline_inline_box_grows_the_host_row_and_following_paragraph` 및 #10678의 기존 3개 글상자 회귀 테스트를 실행했다. nextest 4건 모두 통과했다.
