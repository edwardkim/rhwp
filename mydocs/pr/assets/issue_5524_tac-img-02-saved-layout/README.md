# tac-img-02.hwpx 인쇄 배치 검증

- 기준 devel `b120fedb4f5ef4e2251215f3182517e12be47b63`, 검증 소스 `92eeb60b54f8c9f49338b021159ff1bd5df2d00c`
- 원본 `samples/tac-img-02.hwpx` · SHA-256 `aefaf3913470056723e8e58e0fb8f8ae4054cb57b31bc764a6dba5d6c8df2975`
- 한컴 2024 Print PDF `pdf/tac-img-02-hwpx-2024.pdf` · SHA-256 `ac09959a062b0d71f41ddd51f30c190e55995f5c4af2edc13e8f55ea0904604c`
- Print · compat 2024 · PDFium · 96 DPI · raw 2px 실루엣
- TSV는 측정 산출물 그대로 보존했습니다. 대표 review와 overlay는 검증한 두 래스터로 생성했습니다.

| 출력 | 원본과 기준 PDF | 후보 최저 | 19쪽 | 21쪽 | 45쪽 | 46쪽 | 53쪽 |
| --- | --- | --- | --- | --- | --- | --- | --- |
| native | 66쪽 | 97.77% | 99.91% | 99.85% | 99.99% | 99.99% | 99.98% |
| wasm | 66쪽 | 95.16% | 99.99% | 99.90% | 99.99% | 100.00% | 99.99% |
