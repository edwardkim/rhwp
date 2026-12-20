# #10363 Native Skia TextRun

[기준 재현](../working/task_m100_10363_stage1.md)과 같은 공개 글꼴을
64px로 그려 원점 주변의 112×112 픽셀을 대조했다.

| 입력 | 변경 전 다른 픽셀 | 변경 후 다른 픽셀 |
| --- | ---: | ---: |
| 라오어 뒤 긴 공백 | 1,356 | 0 |
| 4,096번째 글자에서 시작하는 라오어 결합 | 1,356 | 0 |
| 4,097자 문자소 뒤 라오어 | 1,356 | 0 |
| 키릴 А + U+0486 | 981 | 0 |

라오어 입력이 한도에 걸려도 [원문 위치와 결합 경계](../working/task_m100_10363_stage2.md)를
보존한다. 단일 문자소가 상한을 초과하면 그 문자소만 개별 재생한다.
[결합 위치](../working/task_m100_10363_stage3.md)는 글꼴 프로그램을
사용한 대조 결과다. 합성 입력에 대한 검사로 한컴 인쇄물과의 일치율은 미측정이다.
[적용 범위](../working/task_m100_10363_stage4.md)에 남은 검증을 기록했다.

```bash
node scripts/rust-test-suite-manifest.mjs --prepare
cargo clippy --locked -p rhwp --lib --features native-skia -- -D warnings
for t in issue_10363_shaped_spans native_skia_public_paint_contract issue_7503_kerning_glyph_caret_cost; do
  node scripts/run-rust-test.mjs "$t" -- --features native-skia
done
```
