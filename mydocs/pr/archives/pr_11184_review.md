# PR #11184 검토 — 수정: 여러 줄 CASES 수식의 위첨자 잘림과 조건식 정렬 보정

## 최종 판정

**승인 — 아래 검토 범위 검증 완료.**

원 PR의 CI는 성공했다. GitHub가 보고한 병합 상태는 `MERGEABLE`이다. [통합 검증](../assets/integration_11148_11193_20261230/README.md)의 코드 `c28c1d7b6e39602f3fee9d26159624b674c04126`를 기준으로 검토했다. 통합 PR의 원격 CI와 병합은 별도 절차다.

## 접수 정보

- [원 PR #11184](https://github.com/edwardkim/rhwp/pull/11184) · @seo-rii · `devel` · 검토자 jangster77
- 원본 `027cda300aea0efe1e46288b702c1c4633f41d47` · 기준 `b0540a9e58e4acf35e74bce091184591ba80a75b`
- 적용 커밋 `e5947a6fc07a`, `79591c33c1e3`, `b682aa717b9e`, `0c2a46094890`, `9c7784fcab80` · 직접 인쇄 대조 빌드 `bfdf013f1f71a48d81718813d0cf9177e6183cec`
- 참조 [#505](https://github.com/edwardkim/rhwp/issues/505), 관련 PR [#507](https://github.com/edwardkim/rhwp/pull/507), 관련 PR [#10953](https://github.com/edwardkim/rhwp/pull/10953)

## 변경과 검토 범위

여러 줄 CASES의 위첨자 끝이 잘리지 않는지, 수식 오른쪽의 조건이 같은 열에서 시작하는지 확인한다.

## 검증 입력과 결과

검사 파일

- [issue_505.rs](../../../tests/issue_505.rs)

| 입력 | 한컴 인쇄본 | 쪽수 |
|---|---|---:|
| [110-landscape.hwpx](../../../mydocs/pr/assets/issue_505/cases-leading/inputs/110-landscape.hwpx) | [110-landscape-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_505/cases-leading/reference/110-landscape-hwpx-2020.pdf) | 4 |
| [110-master.hwpx](../../../mydocs/pr/assets/issue_505/cases-leading/inputs/110-master.hwpx) | [110-master-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_505/cases-leading/reference/110-master-hwpx-2020.pdf) | 4 |
| [110-notes.hwpx](../../../mydocs/pr/assets/issue_505/cases-leading/inputs/110-notes.hwpx) | [110-notes-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_505/cases-leading/reference/110-notes-hwpx-2020.pdf) | 4 |
| [110-varied.hwpx](../../../mydocs/pr/assets/issue_505/cases-leading/inputs/110-varied.hwpx) | [110-varied-hwpx-2020.pdf](../../../mydocs/pr/assets/issue_505/cases-leading/reference/110-varied-hwpx-2020.pdf) | 4 |

[입력·PDF 해시](../assets/integration_11148_11193_20261230/inputs.tsv) · [전쪽 수치](../assets/integration_11148_11193_20261230/scores.tsv) · [원 PR 대조](../assets/integration_11148_11193_20261230/recheck.tsv) · [검증 글꼴](../assets/integration_11148_11193_20261230/fonts.tsv)

| 문서 | 대표 쪽 | Native 최저 | fresh WASM 최저 |
|---|---:|---:|---:|
| 110-landscape-hwpx-2020 | 3 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11184-110-landscape-hwpx-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11184-110-landscape-hwpx-2020/wasm/review_001.png) |
| 110-master-hwpx-2020 | 3 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11184-110-master-hwpx-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11184-110-master-hwpx-2020/wasm/review_001.png) |
| 110-notes-hwpx-2020 | 3 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11184-110-notes-hwpx-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11184-110-notes-hwpx-2020/wasm/review_001.png) |
| 110-varied-hwpx-2020 | 3 | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11184-110-varied-hwpx-2020/native/review_001.png) | [100.00% (1쪽)](../assets/integration_11148_11193_20261230/cases/11184-110-varied-hwpx-2020/wasm/review_001.png) |

인쇄 대조 빌드는 `bfdf013f1f71a48d81718813d0cf9177e6183cec`, Studio의 CanvasKit 준비 보정 빌드는 `e9bbb0bdfd0dbb625f9ddd84dd444385779edd3e`이다.

## 시각 증적과 남은 차이

- Native 16쪽 중 최저 100.00%는 `11184-110-landscape-hwpx-2020` 1쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.
- fresh WASM 16쪽 중 최저 100.00%는 `11184-110-landscape-hwpx-2020` 1쪽이다. 동일 기준판 대비 하락 0쪽, 2%p 초과 하락 0쪽.

## Merge 후 contributor PR comment 계획

[전쪽 판정](../assets/integration_11148_11193_20261230/scores.tsv)과 위 표의 문서별 대표 쪽을 원 PR 주장과 연결한다. 두 출력 경로의 비교·겹침 그림을 `https://raw.githubusercontent.com/edwardkim/rhwp/<merge-commit-sha>/mydocs/pr/assets/integration_11148_11193_20261230/cases/<문서>/<경로>/overlay_NNN.png` 형식으로 고정한다. 병합 뒤 파일 접근을 확인하고 직접 판독한 결과를 `--body-file`로 게시한 뒤 API로 다시 읽어 확인한다.

[원본 수식 문서 대조](../assets/integration_11148_11193_20261230/extra/scores.tsv)의 2024 인쇄본은 MCP에서 스크립트 비활성화가 보고된 [보조 진단 자료](../assets/integration_11148_11193_20261230/extra/505-print.json)다.
