# 제38회 국무회의 모두발언의 본문과 자동 쪽 경계

[문서 이슈 1167](https://github.com/planet6897/rhwp-issue-docs/issues/1167)의 [고정 자료](https://github.com/planet6897/rhwp-issue-docs/tree/ca89d364ff9c2bdf0123ed10622c138ea7f9df7e/oracle1k/0344_156648602_240903_제38회_국무회의_모두발언)에서 원본과 한글 2024 인쇄본을 가져왔다.
2026-12-21 KST에 기준 `69604b1408`과 조판 변경 `500776c965`를 비교했다.

| 파일 | 출처 | SHA-256 |
|---|---|---|
| `samples/docs1167/cabinet.hwpx` | 한컴 2018 10.0.0.9139 저장, 원본 Git blob `9e3321bb85f021027932e14c4bd3acb47ac8492d` | `f060a77122e619720efa469b3289bbf6152846c8e51f8d9ec2644f4b56cfeda1` |
| `pdf/docs1167/cabinet-hwpx-2024.pdf` | 이슈의 한글 2024 13.0.0.564 Print, Hancom PDF, Git blob `9ea2edb4478185944e5eebb4e32cf4907c11a45d` | `97a6e03312012c0c28bb96724ed4ec9833ae406cdf9a8964edae03aaa3ae5d92` |
| `pdf/docs1167/cabinet-hwpx-2020.pdf` | 저장 제품에 따른 한글 2020 11.0.0.9172 Print, [인쇄 영수증](print-receipt.json) | `423bbcdadaf5e58ea4a7c020e8981052727517c90c99107714d8149e1c47824b` |

## 원인과 적용 범위

문단 번호는 0부터 센다. 문단 4의 저장 줄은 5개다. 2024 인쇄본에서는 첫 줄 끝에 ‘합’이 들어가면서 마지막 ‘됩니다.’가 넷째 줄로 올라온다.
기존 엔진도 이 문단을 4줄로 표시했지만 문단 5는 저장 세로 위치 20416 HU에서 시작해 한 줄만큼 비었다.
한 쪽 안에서만 간격을 고치면 문단 9의 마지막 줄과 문단 18의 첫 줄이 이전 자동 쪽 경계에 남았다.

- #10189·#10197의 `a3492be983`·`baacd7e665`와 #10472·#10473의 `8308161d8a`·`98699a828e`가 다룬 저장 제품과 대체 글꼴 조건을 확인했다. 이 문서는 굵은 한글 휴먼명조 HFT와 별도 영문 HCI Poppy를 선언한다.
- `composer/reflow_helpers.inc.rs`의 `stored_advances_changed`로 대체 전진이 확인되는 본문에 한해 `composer/stored_word_tail.rs`에서 같은 본문 폭으로 줄을 구성한다. 이미 다른 투영 결과가 있거나 한 문단이 여러 프레임에 걸치는 경우에는 이 투영을 추가하지 않는다.
- `render_normalization/stored_word_tail.rs`에서 새 줄 수가 다르면 줄과 공백 메트릭을 함께 교체한다. 마지막 줄의 세로 위치·줄 높이·줄 간격으로 구한 전진 차이를 후속 문단에 전달한다. 표시 없이 원점으로 되감긴 저장 줄은 앞줄 끝에서 이어 쪽을 다시 나눈다. 명시적 쪽·단 시작에서는 초기화하고 개체·빈 캐시·편집으로 무효화된 분할에는 자동 이월 연결을 적용하지 않는다.
- `typeset/paragraph/format.rs`의 측정과 `layout/paragraph_layout.rs`의 배치가 갱신된 본문 줄을 사용한다. 2020의 저장 줄 경로와 표 안의 줄은 새 투영 대상에서 제외된다.

## 쪽별 검증

각 값은 96 DPI, Print 프로필, 색상 경계 보정 전 2px 실루엣 일치율(%)이다. 왼쪽부터 1~3쪽이며 원본과 출력은 모두 3쪽이다.
Native Skia와 Docker에서 새로 빌드해 최적화한 WASM Canvas2D로 각각 측정했다.

| 기준 | 출력 | 수정 전 | 수정 후 |
|---|---|---|---|
| 2024, compat 2024 | Native | [65.20 / 54.24 / 61.21](native/before-2024.tsv) | [99.99 / 100.00 / 100.00](native/after-2024.tsv) |
| 2024, compat 2024 | WASM | [65.18 / 54.22 / 61.12](wasm/before-2024.tsv) | [99.97 / 99.99 / 99.99](wasm/after-2024.tsv) |
| 2020, compat 2022 | Native | [99.99 / 100.00 / 99.99](native/before-2020.tsv) | [99.99 / 100.00 / 99.99](native/after-2020.tsv) |
| 2020, compat 2022 | WASM | [99.99 / 100.00 / 99.98](wasm/before-2020.tsv) | [99.99 / 100.00 / 99.98](wasm/after-2020.tsv) |

확대 판독에서 2024의 문단 5 ‘특히’가 바로 이어지고 1쪽이 ‘43조원의 명절 자금도 공급됩니다.’로 끝난다.
2쪽에는 공백 문단의 한 줄이 남고 ‘개최됩’ 다음 ‘니다.’가 3쪽 첫 줄에서 이어진다.
2020은 문단 4의 다섯째 줄 ‘됩니다.’와 2쪽 첫 줄 ‘상공인을’, 3쪽 첫 줄 끝 ‘개최’를 유지한다.
`tests/cases/docs_1167_cabinet_flow.rs`에서 문단별 원문 전체와 출력 텍스트를 순서대로 대조한다.
최소 글꼴 환경에서 기준 커밋은 2024의 줄 간격과 쪽 경계 검사 2건이 실패하고 2020 대조군은 통과했다. 수정 후 3건 모두 통과했다.

한글 2024 13.0.0.4225로 별도 재인쇄한 진단본은 영문·기호에 CID TrueType을 사용하고 문단 4가 5줄이다.
이슈의 13.0.0.564 인쇄본은 해당 글꼴이 Type 3이고 4줄이다. 두 인쇄 환경의 차이를 구분하며 이번 2024 수치는 이슈 첨부본에 한정된다.

## 재현

[글꼴 목록과 해시](fonts.sha256)의 파일을 로컬 디렉터리에 준비한다. 글꼴 파일은 포함하지 않는다.
아래 명령에서 WASM은 `--wasm-pkg "$WASM_PKG"`를 추가한다. 2020은 PDF를 `cabinet-hwpx-2020.pdf`로 바꾸고 `--compat 2022`를 사용한다. 출력 경로는 실행별로 구분한다.

```bash
python3 scripts/visual_sweep.py --silhouette-only --dpi 96 --key cabinet \
  --rhwp-bin "$RHWP_BIN" --font-path "$FONT_DIR" --compat 2024 \
  --hwp samples/docs1167/cabinet.hwpx --pdf pdf/docs1167/cabinet-hwpx-2024.pdf \
  --pages 1-3 --out output/docs1167/native-2024
```

일반 Visual Sweep에서도 위 네 조합의 모든 쪽이 통과했다. 기여자 공통 4문서의 Native와 fresh WASM 결과는 각 출력 폴더의 문서별 하위 폴더에 있다. 모두 100.00%다.
[행정업무운영 편람 Native 383쪽](handbook-native.tsv)은 최저 99.97%이며 381쪽이 100.00%였다.
