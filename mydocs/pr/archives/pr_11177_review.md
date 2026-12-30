# PR #11177 검토 — 수정: 접힌 축이 1~4HU로 저장된 직선이 90도 회전에서 반대 축으로 눕는 문제 보정

## 최종 판정

**승인 — #11135 해결 범위 검증 완료.**

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11177](https://github.com/edwardkim/rhwp/pull/11177) · @Yongseok-2 · `devel` · 검토자 jangster77
- 원본 `7305cc77d1280ac335f56c00dc3c0d22b2caae52` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `18210e8e1526`, `ace902a49ead` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 종료 요청 [#11135](https://github.com/edwardkim/rhwp/issues/11135)

## 변경과 검토 범위

거의 수평 또는 수직인 선이 90도 회전한 뒤 방향이 바뀌는지, 실제 대각선의 기울기를 잃지 않는지 확인한다.

## 검증 입력과 결과

검사 파일

- [issue_11135_line_axis_rotation.rs](../../../tests/cases/issue_11135_line_axis_rotation.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [line_vertical_rotate90.hwpx](../../../tests/fixtures/issue_11135_line_axis_rotation/line_vertical_rotate90.hwpx) | [line_vertical_rotate90-2020.pdf](../../../pdf/issue11135/line_vertical_rotate90-2020.pdf) | 1 |

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| line_vertical_rotate90-2020 | 1 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11177-line_vertical_rotate90-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11177-line_vertical_rotate90-2020/wasm/review_001.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

- Native 1쪽 중 최저 100.00%는 `11177-line_vertical_rotate90-2020` 1쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 1쪽 중 최저 100.00%는 `11177-line_vertical_rotate90-2020` 1쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.
