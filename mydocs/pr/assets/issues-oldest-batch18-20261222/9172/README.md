# #9172 한컴 클립보드 꼬리말 보존

앞선 #10539와 #10650에서 누름틀, 각주·미주, 자동번호, 머리말, 수식, 책갈피, 글자 겹치기, 감추기 및 메모의 문서모델 변환을 반영했다. 이번에는 남은 꼬리말까지 실제 한컴 클립보드 원본으로 재현했다.

## 원본 확보와 원인

win10-ted의 데스크톱 한글 2020 `11.0.0.9172`에서 [한컴 자동화 ParameterSet](https://raw.githubusercontent.com/hancom-io/devcenter-archive/main/hwp-automation/ParameterSetObject.pdf) 및 [HeaderFooter 제어](https://forum.developer.hancom.com/t/topic/1708)의 양쪽·짝수·홀수 꼬리말을 각각 사용해 합성 문서를 작성했다. 전체 선택·복사 후 Windows CF_HTML의 원본 바이트를 취득했다. 같은 한글 인스턴스가 저장한 HWP를 MCP의 한컴 2020 엔진에서 HWPX와 Hancom PDF로 변환했다. [원본 해시 및 구조](capture-receipt.json).

| 적용 범위 | 원본 제어 | 원본 `fo.ap` | 실제 subList |
|---|---|---:|---|
| 양쪽 | `foot` / 1718579060, cc=16 | 0 | `BOTTOM`, 폭 42520 HU, 높이 4252 HU |
| 짝수 | `foot` / 1718579060, cc=16 | 1 | 동일 |
| 홀수 | `foot` / 1718579060, cc=16 | 2 | 동일 |

원본 `cs`의 `fo` 객체가 `id`, `ap`, `so`를 연결한다. 기존 변환기는 `head`만 지원해 꼬리말이 있는 클립보드 문서모델에서 미지원 제어 오류가 발생했고, Studio 사전 검사는 해당 입력을 HTML 경로로 보냈다. 기존 머리말과 공유되는 서브 리스트 변환을 꼬리말에도 적용하고 Studio 문서모델 허용 목록을 갱신했다.

## 검증

- 실제 CF_HTML 세 종을 포함한 Studio guard 9건 통과.
- 원본 HWP Native와 MCP 한컴 2020 Print 각 1쪽, 세 문서 100.00%.
- 각 원본의 독립 HWPX에서 `footer` 속성, 적용 쪽, BOTTOM 정렬, 폭·높이 및 본문을 대조한다. Native 실제 문서모델 붙여넣기·HWP/HWPX 저장·재열기에서 각 꼬리말의 속성과 텍스트가 원본과 일치했다. 관련 변환·보안·쪽수 회귀 33건과 Studio 전체 단위 3,009건을 통과했다. 실제 Chrome Studio에서 클립보드 이벤트를 보내 문서모델의 `pasteHwpJson` 호출을 각 1회 확인했다. 세 적용 범위에서 실제 HWP와 HWPX를 각각 두 번 저장하고 재열어 본문과 꼬리말 속성이 유지됐다.

## 실제 붙여넣기 저장본 시각 대조

새 WASM으로 Studio에서 붙여넣고 내보낸 HWP·HWPX 각 3개를 독립 한컴 2020 PDF와 대조했다. Native와 fresh WASM 각각 6쪽, 총 12쪽 raw 실루엣 100.00%이며 직접 오버레이에서도 본문과 꼬리말의 위치 및 적용 범위를 확인했다. 짝수 모드는 원본 1쪽에서도 꼬리말이 표시되지 않으며 저장·재열기 후 적용 범위와 텍스트가 보존된다. [12쪽 판정표](pasted/silhouette.tsv) · [해시와 실행 기록](pasted/results.json) · [오버레이 전체](pasted/montage.png).
