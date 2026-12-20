# #10272 네이티브 편집 이력과 IME 조합

#8701 · #536 · #9591의 후속이다. #9616의 이력 공유와 #10144의 접힌 조합 갱신을
유지하며 한 문단에서 복원 가능한 범위를 넓혔다. 제출 기준은 #10269의
`e29333e7e3c4fb2d00b15a9a7a5610e9a20e93c4`이다. 구현 커밋은 `d485d67f9d6199602edf7bea3ccce91d12ae5a26`이며 제출 SHA와 별도 작업 트리의 검증 결과는
PR 본문에 기록한다.

## 작업량과 보존 검사

Linux x86_64, Rust 1.93.1에서 한 스레드의 `WorkCounters`를 구간별로 비교했다.
표의 스냅샷은 ㅎ·하·한 미리보기를 취소한 뒤 같은 조합을 다시 확정한 구간이다.
문단 수는 해당 입력 한 번에 다시 조판한 본문 문단 수다.

| 입력 | 항목 | 대조 | 변경 |
| --- | --- | ---: | ---: |
| `samples/basic/issue2007_nested_cell_pagination_42065.hwp` | 문서 스냅샷 | 3 | 0 |
| `samples/issue5599_oracle/3191107_leave_request_form.hwpx` | 문서 스냅샷 | 3 | 0 |
| 3쪽 합성 본문에 123456789한 삽입 | 재조판 문단 | 6 | 0 |
| 한 칸 표에 한 글자 삽입 | 재조판 문단 | 2 | 0 |
| 같은 본문과 셀에 각각 한 120자 삽입 | 재조판 문단 | 6, 2 | 6, 2 |

동일 입력에서 외부 스냅샷을 보유한 편집기를 기존 문서 복원 경로의 대조군으로
사용했다. 두 공개 문서에서 확정·실행 취소·다시 실행 후 저장 바이트를 대조했고
확정본을 두 차례 저장하고 다시 열어 확인했다. 합성 입력에서는 쪽 수, 전쪽 SVG,
캐럿과 선택 영역, HWP와 HWPX 바이트가 일반 코어 편집과 같았다.
`samples/exam_kor.hwp`의 다구역 실행 취소도 20쪽 전체 SVG를 대조했다.

## 범위와 한계

- [문단 기록](../working/task_m100_10272_stage1.md)과 [이력 예산](../working/task_m100_10272_stage2.md)은
  문단, 종속 글줄·표의 위치와 저장 원본을 함께 보관한다. 구조 변경과 외부 스냅샷
  보유 시에는 문서 스냅샷을 유지한다. 기본 보관 한도 128 MiB는 추정치이고 RSS는 미측정이다.
- [조합](../working/task_m100_10272_stage3.md)은 미리보기와 확정을 구분한다. 거절된
  입력에서 취소 토큰이 유효한지 확인한다. 직접 조합과 일괄 입력에 4,096스칼라·16 KiB
  제한을 적용한다. Windows 실기기 입력부터 화면 표시까지의 시간은 미측정이다.
- [부분 조판](../working/task_m100_10272_stage4.md)은 문단·행 높이와 쪽을 검증할 수 있을 때만 쓴다.
  중첩 셀의 문단 이력과 조판 조건은 별개다. 긴 입력이나 표 구조가 바뀌면 일반 조판을 유지한다.
- [좌표 조회](../working/task_m100_10272_stage5.md)는 일반 텍스트의 hit-test와 본문·셀 선택
  사각형을 직접 전달한다. 특수 개체의 hit-test와 별도 캐럿 조회는 기존 경로를 남겼다.

## 재현

```bash
node scripts/rust-test-suite-manifest.mjs --prepare
for t in issue_10272_range_history issue_10272_local_text issue_10272_native_geometry issue_536_native_editor issue_536_native_ime_edit issue_536_native_save; do
  node scripts/run-rust-test.mjs --cargo-test "$t" -- --profile release-test --features native-skia
done
cargo build --locked --lib --bin rhwp -p rhwp -p rhwp-native-ffi --features rhwp/native-skia,rhwp-native-ffi/native-skia
python3 -B bindings/Native/examples/benchmark_cell_typing.py --baseline-library "$PARENT_LIBRARY" --library "$CARGO_TARGET_DIR/debug/librhwp_native_ffi.so" --rounds 4 --render-patch --worker-operations
```

두 커밋의 작업 트리에서 같은 빌드 명령과 각각의 독립 출력 경로를 사용한다.
`PARENT_LIBRARY`에는 부모 커밋의 라이브러리를 지정한다. 문서별 네 번의 새 프로세스로
확정 작업 24회씩을 비교한다. 시간 기준 단언은 없다. 공개 입력의 렌더링 비교에는
[전쪽 대조 절차](task_m100_10231_report.md#출력-비교-재현)를 사용한다.

## 빈 문서의 이력 대조

[단계 6](../working/task_m100_10272_stage6.md)에서 #10231의 연속 입력 검사를
두 이력에 모두 적용했다. 호출자 소유 스냅샷이 있는 경우 첫 입력 2회와 두 번째 입력
1회를 보존했다. 기본 빈 문서에서는 두 입력 모두 문서 전체 스냅샷 0회였다.
두 경우에 오래된 요청을 거부하고 실행 취소와 다시 실행으로 같은 내용을 얻었다.

## 리뷰 보정 · 독립 인쇄본

[4단계의 편집 결과](../working/task_m100_10272_stage4.md#독립-인쇄본과-편집-결과-대조)를
HWPX 네 파일로 보존하고 한컴 2020에서 인쇄했다. Native Skia와 fresh WASM Canvas2D에서
각각 8쪽을 대조했다. 양쪽 모두 96 DPI, 2픽셀 허용 거리의 raw 실루엣 최저값은
100.00%였다. [쪽별 결과](task_m100_10272/pages.tsv)에는 농도와 획 경계 차이를
포함한 픽셀 지표도 기록했다. 메모리 안의 배치와 캐럿 비교는 기존 검사를 유지했다.
