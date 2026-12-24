# #10745 표 셀 삭제 조판 대조 입력

[원 이슈](https://github.com/edwardkim/rhwp/issues/10745)의 1×2 표와 원 PR 회귀 테스트의 문장을 사용한 합성 입력이다. [HWP·HWPX](../../../../samples/issue10745)에서 `source-u0`은 낱말, `source-u1`은 글자 단위 줄 나눔이다. 두 형식에서 첫 칸 첫 문단의 0 기반 문자 위치 11부터 12자를 삭제한다. [재현 원문과 결과 문자열](reproduction.json).

`hancom-reference-u0.hwpx`, `hancom-reference-u1.hwpx`에는 삭제 뒤의 같은 문자열을 처음부터 채웠다. 대상 셀의 저장 줄 정보만 제거해 한컴이 직접 줄을 계산한 뒤 한 쪽씩 인쇄했다. [한컴 2024 Print PDF](../../../../pdf/issue10745) · [MCP 영수증](print-receipts.json).

최신 devel의 실제 삭제는 `source-u1.hwpx`에서 줄 시작을 `0, 11, 34, 57, 79, 101`로 저장한다. 새 텍스트를 처음부터 채운 5줄은 `0, 23, 46, 69, 91`이다. 한컴 Print를 기준으로 fresh fill의 Native Skia 출력은 낱말·글자 단위 각각 100.00%다. 후보의 실제 삭제 및 저장·재열기는 별도 전쪽 증적에서 비교한다.

`hancom-fixed-frame-u0.hwpx`와 `hancom-fixed-frame-u1.hwpx`는 같은 원문 표의 외곽 선언 높이 9,282 HWPUNIT을 보존한 뒤 대상 글만 변경하고 저장 줄을 제거한 두 번째 대조군이다. 한컴 2024 출력은 7,682 HWPUNIT의 새로 채운 문서와 각 1쪽의 픽셀 해시가 일치했다. [외곽 높이 대조](fixed-frame-print-comparison.json).
