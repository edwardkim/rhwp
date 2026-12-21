# PR #10576 접수 및 Print 그림 색 전달 원인

원 PR head `3c89bf8b027493021149c6229b0fc9fbd4a23442`, base `69604b1408d2ba01fb7b45e74d67055624ed8fc6`. 기존 12차 후보에 원 PR 커밋 네 개를 충돌 없이 누적 적용했다. 원 PR의 Native 63쪽은 96.40%, WASM 96.39%였다. 원본 141쪽의 모든 조판 수정과 공식 보호 전쪽 검증을 다시 수행한다.

원본은 한글 2018 10.0.0.7888 저장본이며 기준 PDF는 한컴 2020 11.0.0.9172 / Hancom PDF 1.3.0.550 데스크톱 Print 141쪽이다. `pdfimages`와 BinData를 직접 대조했다. 56·59·61·62·63·64·66쪽의 8개 원본은 모두 24비트 RGB BMP이다. PDF는 원래 픽셀 크기의 모든 BMP를 JPEG 4:2:0으로 전달했다. PDF의 실제 양자화 표에서 식별한 품질은 42/72/35/67/49/56/35/51이다. 기존 `requested_quality(width_points, source_width)`와 `quality_for_palette`를 원본 이미지 색 수로 계산한 값과 여덟 개가 모두 일치한다. [원본과 PDF의 압축 조건 대조](bmp-print-contract.json).

이 한컴 인쇄본은 이미 구현된 `--print-bmp-full-color`의 원본 RGB·팔레트 품질 전달 계약에 해당한다. 63쪽만의 기준점 보정으로 처리하지 않으며 같은 옵션으로 원본 전체 141쪽을 Native와 fresh WASM에서 검사한다. 통합 전 동일 Native 실행 파일에서 63쪽의 기본 출력 92.40%, 원본 RGB Print 출력 95.37%를 확인했다. 꼬리말 배치 수정 전이므로 두 점수는 최종 판정값이 아니다. 좌표·실루엣 판정 규칙·기준 PDF는 동일하고 그림 전달 모드만 바꿨다.

통합 후 대표 10쪽의 기본 Native 출력에서 원 PR과 같은 63쪽 96.40%를 재현하였다. 원본 RGB 조건의 Native·fresh WASM 전 141쪽은 각각 최저 99.31%, 99.30%이며 98% 미만은 0쪽이다. 63쪽은 양쪽 모두 99.67%이고 62쪽 99.38%(Native), 27쪽 100.00%(Native), 66쪽 99.99%(Native)이다. [Native 전쪽](final/native/silhouette.tsv) · [WASM 전쪽](final/wasm/silhouette.tsv). 원 PR 제출 TSV와 일부 쪽의 미세 수치 차이는 남아 있어 원 head 자체를 현재와 같은 Mac 및 공급 조건에서 재측정한다.

원 PR `3c89bf8b…`의 WASM을 Ubuntu에서 별도 소스 빌드한 뒤 Mac으로 옮겼다. 통합 후보와 같은 이 Mac의 52개 글꼴 공급 목록·2020 Print RGB 옵션·PDF·DPI·Visual Sweep으로 원 PR 자체의 141쪽을 재출력했다. 두 결과의 최저 99.30%, 페이지별 점수 차이와 PNG SHA-256 차이 모두 0쪽이다. 제출 당시 TSV와 작은 차이는 같은 원 PR의 이 Mac 결과에서도 나타난다. [동일 조건 WASM 전쪽 대조](source-same-condition/wasm-comparison.json).
