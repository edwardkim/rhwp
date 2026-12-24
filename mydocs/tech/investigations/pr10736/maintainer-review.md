# PR #10736 메인터너 보정 분석

검토 기준 `d8a585049085767c8d79f60940f26f9c210978ee`, 원 head `aee1a18a754dfc99d7a6b0f8f83cfa89c0719d2a`, 체리픽 `43db8a07129d642124f816370a68c15348a54586`.

## 재현 및 보정 근거

1. HWPX OLE의 `hasMoniker` 속성은 XML boolean `true`와 `1`을 허용해야 한다. 원 PR의 문자열 비교는 `true`를 거짓으로 읽어 편집 후 HWPX 재저장 시 `0`을 기록했다. 실물 `21209039.hwpx`의 속성만 변경한 테스트에서 예상 `1`, 실제 `0`으로 실패했다. 공통 `parse_bool`을 재사용하고 HWP5 bit 8도 검사한다.
2. HML `EQUATION`은 수식 번호 범주를 암시한다. 실제 한컴 저장본 `samples/hml/exambank_math_equations_min.hwpx`의 네 수식은 모두 `EQUATION`이다. 원 PR의 HML 파서는 이 범주를 명시하는 반면, 저장 preflight는 명시적 `NONE`도 받아 재열기에서 범주를 바꾸었다. 최소 HML 입력의 수식 범주를 `NONE`으로 바꾼 테스트는 저장 차단을 기대했으나 성공했다. HML이 표현할 수 없는 `NONE`을 preflight에서 검출하며 암시적 `EQUATION`은 기존처럼 허용한다.

수정 전 검사 `docs1273` 5/6, `hml_serializer` 29/30 통과. 두 실패는 위 반례와 일치한다. 새 속성의 렌더링 사용처와 저장 경로를 조사했으며, 동일 입력의 Native SVG 및 fresh WASM 출력을 기준과 대조해 조판 영향도 확인한다.
