# Unicode Last Resort 회귀 자원

## LastResortHE-Regular.ttf

Unicode Consortium이 공개한 [17.000 배포본](https://github.com/unicode-org/last-resort-font/releases/tag/17.000)의
Last Resort High-Efficiency Regular 원본이다. SHA-256은
`3a936fe2379e9e164a8f9819095cbf53d9305a2d08532d9be5b496f4be45bcde`다.

Plane 15 전용 영역에 배포본의 공통 글리프가 대응한다. 테스트에서는 이 글리프의 전진과 원래 PUA를 실제
공급 경로에서 보존하고, 공급을 해제하면 표준 Unicode 표시로 돌아오는지 확인한다.
문서의 한컴 원본 윤곽은 해당 문서의 독립 Print 결과로 검증한다.

© 2020–2025 Unicode, Inc. [SIL Open Font License 1.1](OFL.txt)

## LastResort-Regular.ttf

[18.000 배포본](https://github.com/unicode-org/last-resort-font/releases/tag/18.000)의
일반판 원본이다. SHA-256은
`ca7df8948cec84240f19508a17a74de037c98ba3a54e1aaa50ea6edbbdc37f64`다.

[#10138 수식 검사](../../../cases/issue_10138_font_glyph_source_fallback.rs)에서
U+E042·E058·E059·E05A·F8FF에 글리프가 있는 글꼴을 재현한다.
Linux에서 FreeType이 HE판의 빈 format 4 문자표를 선택하면 Skia가 이 다섯 글리프를 찾지 못한다.
일반판은 format 4와 format 12 모두에 다섯 글리프를 제공한다.
이 파일은 검사에만 사용한다. 수식의 실제 모양은 한컴 인쇄본과 별도로 대조한다.

© 2020–2026 Unicode, Inc. [SIL Open Font License 1.1](OFL.txt)
