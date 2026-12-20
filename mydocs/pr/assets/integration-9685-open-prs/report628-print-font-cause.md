# 재해병사 보고서 85쪽의 기호 공급 확인

- 입력은 원 PR #10488의 `report-628-original.hwp`이며, 비교 PDF는 원 PR에 포함된 한컴 2024 Print `report-628-original-2024.pdf`다.
- 85쪽의 `한양신명조` 문서 기호 슬롯(5, fontId 10)은 PDF의 CID TrueType F9(xref 131)로 출력된다. PDF의 이름은 `한양신명조`지만, 실제 내장 U+3000과 U+2219의 윤곽·전진폭·left side bearing은 설치된 `HBATANG.TTF`와 모두 일치한다. 각 전진폭은 512/1024em이다. [글리프 검증](report628-p85-glyph-identity.json)
- 설치된 `HGSMJ.otf`에는 두 글자가 없고 `SPMJ.otf`의 U+2219는 1000/1000em이다. 이 프로그램으로 결측 기호를 보완하면 양쪽 정렬의 나머지 글자도 밀린다.
- 기존 원 PR의 굴림체 공급 선언은 유지하고, 확인된 기호 슬롯에서 결측 글리프 공급자 `Haansoft Batang`을 우선한다. [공급 환경](report628-print-font-environment.json)의 `documentGlyphFallbacks`는 해당 슬롯의 결측 글리프에만 적용된다. 글꼴 바이너리는 추가하지 않는다.
- 동일한 후보 Native의 85쪽 raw 97.75% → 98.78%를 확인했다. 2쪽 99.91%, 122쪽 99.88%, 124쪽 99.98%도 집중 검증했다. 전체 Native 195쪽의 최저는 98.78%이며, 85쪽과 86쪽(98.90% → 99.96%)만 개선되고 다른 쪽의 하락은 0건이다. fresh WASM 195쪽 최저는 98.92%이며 85쪽(98.01% → 98.92%), 86쪽(99.02% → 99.97%)만 개선됐다. 다른 쪽의 하락은 0건이다.
