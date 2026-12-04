# #8362 문단 첫 낱말 상자가 흐름 본문을 덮던 결함의 검증 자료

- 측정일: 수정 전 2026-12-03, 수정 후 2026-12-04(rebase 뒤 source `4999d4d43f`, base `a4837e45c2`, `--compat 2024`), Windows 11, 96 DPI, raw 2px 내용 실루엣(`scripts/visual_sweep.py --silhouette-only`, PDFium 래스터)
- 원본: `samples/21_언어_기출_편집가능본-2010.pdf`를 `import-pdf --layout editable`로 가져온 HWP 저장본
  - 수정 전 저장본 SHA-256 `fc52a98d24e5199056b4efbde6911c265a174240d203d92f1c33bab10a7ede43`
  - 수정 후 저장본 SHA-256 `a861a8852f4ae9163fa450ccc58f50beb404f3e49ca0ea7c0a4719054683332b`
- 기준 PDF: `pdf/issue8362/editable-import-first-boxed-word-2024.pdf`(수정 후 저장본의 한/글 2024 Print, 16쪽)
  - SHA-256 `aaa99fb45f78187d5b5cda98116a3a3ad5e2301744423b5b6d0abb2382f7f468`
  - MCP engine `2024`, 한/글 `13.0.0.4225`, `pdf_print_method` 0, `hancom2024_pdf_driver_one_up`, job `1ccb5637-d911-46cf-8ca3-b3ebc140a7f7`
  - 저장본은 rhwp가 만든 것이라 `lastSavedWith`가 `null`이며, 같은 이슈의 기존 기준 PDF와 같은 2024 엔진을 썼다.
- Native 실행 파일(`native-skia`) SHA-256: 수정 전 `a820040c…`(release-test, source `4ea53b5747`), 수정 후 `607e3c0f03dab0ff39ae4edff3e8f91ca0d7ee1a6ee70f2f280661fcb68f49a5`(release, source `4999d4d43f`)
- fresh WASM: `rhwp_bg.wasm` SHA-256 `e8d88c53f21c02bc03e6454e01329322973a7327f482bb4d44284bdcebbf3759`

| 쪽 | 수정 전 Native | 수정 후 Native | 수정 후 fresh WASM |
| --- | --- | --- | --- |
| 8 | 99.79 | 99.87 | 99.88 |
| 11 | 99.50 | 99.85 | 99.86 |
| 전 16쪽 최저(1쪽) | 98.76 | 98.79 | 98.33 |

수정 전 값은 rebase 전 source `4ea53b5747`을 `--compat 2022`로 잰 것이다. 수정 후 source도 2022로 재면 1쪽이 98.76이고,
8·11쪽을 뺀 나머지 쪽의 Native 값이 수정 전과 같다. 1쪽의 0.03 차이는 compat 설정 차이다.
수정 전 저장본도 같은 기준 PDF와 비교했다. 최종 source로 다시 가져온 저장본의 SHA-256은 위 수정 후 저장본과 같다.

직접 확대 판독: 8쪽 `<보기>` 첫 줄 「푸코」와 11쪽 「배너지와 뒤플로」가 수정 전에는 빈 상자였고,
수정 후에는 원본 PDF, 한/글 출력, Native, fresh WASM에서 모두 같은 자리에 보인다.
상자 테두리의 굵기는 한/글 래스터와 차이가 있으며, 이번 변경은 상자의 배치 속성만 바꾼다.
머리말의 쪽번호와 「홀수형」 글자는 8·11쪽 overlay에서 세로로 조금 어긋난다. 이번 변경은 머리말을 바꾸지 않는다.
