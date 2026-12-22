# #7153 전쪽 실루엣 측정 원본

[입력·인쇄 조건과 대표 쪽 판독](../../../report/assets/issue7153/README.md) · [TSV별 SHA-256과 바이트 수](sources.tsv) · [쪽별 점수와 PNG 해시](../../../report/assets/issue7153/pages.tsv)

기준은 `11cf24faa9`, 보완본의 제품 소스는 `cbea598193`이다. 각 경로에서 10종 113쪽의 원본 TSV를 대조했다. 제보자 로컬 문서 1쪽은 별도로 확인했다. 표의 순서는 기준 Native, 기준 브라우저 WASM, 보완 Native, 보완 브라우저 WASM이다.

| 입력 | 쪽 수 | 기준 Native | 기준 WASM | 보완 Native | 보완 WASM |
|---|---:|---|---|---|---|
| styles-input | 1 | [base · native](base/native/styles-input.tsv) | [base · wasm](base/wasm/styles-input.tsv) | [final · native](final/native/styles-input.tsv) | [final · wasm](final/wasm/styles-input.tsv) |
| styles | 1 | [base · native](base/native/styles.tsv) | [base · wasm](base/wasm/styles.tsv) | [final · native](final/native/styles.tsv) | [final · wasm](final/wasm/styles.tsv) |
| stylesh | 1 | [base · native](base/native/stylesh.tsv) | [base · wasm](base/wasm/stylesh.tsv) | [final · native](final/native/stylesh.tsv) | [final · wasm](final/wasm/stylesh.tsv) |
| matrix | 1 | [base · native](base/native/matrix.tsv) | [base · wasm](base/wasm/matrix.tsv) | [final · native](final/native/matrix.tsv) | [final · wasm](final/wasm/matrix.tsv) |
| matrixh | 1 | [base · native](base/native/matrixh.tsv) | [base · wasm](base/wasm/matrixh.tsv) | [final · native](final/native/matrixh.tsv) | [final · wasm](final/wasm/matrixh.tsv) |
| bulletx | 35 | [base · native](base/native/bulletx.tsv) | [base · wasm](base/wasm/bulletx.tsv) | [final · native](final/native/bulletx.tsv) | [final · wasm](final/wasm/bulletx.tsv) |
| bullet | 35 | [base · native](base/native/bullet.tsv) | [base · wasm](base/wasm/bullet.tsv) | [final · native](final/native/bullet.tsv) | [final · wasm](final/wasm/bullet.tsv) |
| petition | 2 | [base · native](base/native/petition.tsv) | [base · wasm](base/wasm/petition.tsv) | [final · native](final/native/petition.tsv) | [final · wasm](final/wasm/petition.tsv) |
| synam | 35 | [base · native](base/native/synam.tsv) | [base · wasm](base/wasm/synam.tsv) | [final · native](final/native/synam.tsv) | [final · wasm](final/wasm/synam.tsv) |
| old | 1 | [base · native](base/native/old.tsv) | [base · wasm](base/wasm/old.tsv) | [final · native](final/native/old.tsv) | [final · wasm](final/wasm/old.tsv) |
