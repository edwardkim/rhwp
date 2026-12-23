# samples/issue5652 — #5652 B2 엔진 구조 편집 한컴 판정 입력

**이 폴더는 일반 fixture 가 아니다.** [#5652](https://github.com/edwardkim/rhwp/issues/5652)
B2-엔진 본구현에서 **엔진(`set_chart_data_by_index_native`, `structure:true`)이 만들어 한컴에서
판정한 32개 산출**이다. 현행 기준 PDF 는 원본의 저장 제품 메타데이터로 engine을 결정한
[`pdf/issue5652/`](../../pdf/issue5652/)의 `-2020.pdf` 또는 `-2024.pdf`이며,
판정 원장은 이 폴더의 [`MANIFEST.json`](MANIFEST.json), 결론은
[`mydocs/report/task_m100_5652_report.md`](../../mydocs/report/archives/task_m100_5652_report.md) 다.
[#5447](https://github.com/edwardkim/rhwp/issues/5447) 스파이크 자산([`samples/issue5447/`](../issue5447/))의
후속이다 — 그쪽은 손으로 만든 변종, 이쪽은 **엔진이 만든 바이트**다.

## 회귀 코퍼스로 승격하지 말 것

- **`c:f` 참조 범위·③ 레거시 `Contents`·④ EMF 프리뷰는 설계대로 갱신하지 않았다**(#5447 확정 전제).
  행을 늘려도 `c:f` 는 옛 범위 그대로다.
- 계열 삭제 두 종류는 #6053에서 다시 만들었다. 현재 두 형식 모두 중간 계열을 삭제하면
  ‘계열 1’과 ‘계열 3’이 남는다. [판정 지시표](PANJEONG.md)와 편집창을 함께 확인한다.
- `samples/` 를 훑는 기존 게이트는 전부 비재귀이고 `samples/chart` 만 명시적으로 합류하므로 이 폴더는
  어디에도 잡히지 않는다. 그 상태를 유지한다.

## 구성 — 32 파일

| 역할 | 수 | 무엇 |
|---|---|---|
| 대조군 | 7 `.hwpx` | `samples/chart/**` 원본 무편집 사본. 변종이 쓰는 기준 문서마다 하나 |
| 변종 | 12 × 2포맷 = 24 | 행추가 ×4(묶은세로·묶은가로·표식꺽은선·3D묶은세로)·행삭제·계열추가·계열삭제 ×2(묶은세로·누적세로)·계열명변경·라벨변경·분산형 점추가·특이케이스 점추가 — 전부 `csv-to-chart --structure` 와 같은 코어 경로 |
| 변환본 | 1 `.hwp` | `묶은세로막대형-행추가` 를 HWPX 에서 엔진으로 편집한 뒤 HWP5 로 변환 (①이 ②로 접힌다) |

표본을 제작할 당시에는 원형 계열 추가와 주식형 계열 삭제를 제외했다. #6037 이후에는
원형에 계열을 추가할 수 있고, 주식형은 캔들 양끝을 보존하는 가운데 계열 편집이 가능하다.
[현재 검사](../../tests/issue_4100_chart_data_edit.rs)에서 각각
`pie_series_add_is_allowed_and_keeps_the_original_first`, `stock_candle_anchor_is_guarded_at_both_ends`,
`stock_middle_series_edits_are_allowed`를 확인한다.

`PANJEONG.md` 는 이 꾸러미와 함께 작업지시자에게 보낸 **판정 지시표**다.

## 원장과 재계산

`MANIFEST.json` 이 32행 각각에 대해 원본 경로·SHA-256, 한컴 PDF 경로·SHA-256, 144dpi 래스터 해시
2축(PyMuPDF·poppler), 판정을 적어 둔다. **파일별 전체 SHA-256 은 이 원장이 유일한 정본**이다.

```bash
python tools/hancom_chart_judgment_verify.py --manifest samples/issue5652/MANIFEST.json                      # PyMuPDF
python tools/hancom_chart_judgment_verify.py --manifest samples/issue5652/MANIFEST.json --rasterizer pdftoppm
python tools/hancom_chart_judgment_verify.py --manifest samples/issue5652/MANIFEST.json --rasterizer none    # 해시만
```

CI 트립와이어 `b2_engine_judgment_assets_match_the_manifest`(`tests/issue_4100_chart_data_edit.rs`)가
원장 ↔ B2 원본·원본 메타데이터로 확인한 engine의 현행 PDF 32건 SHA-256 과 등재 누락을 상시로
본다. 이 B2 판정 자산을 더하거나 빼면 그 테스트와 원장을 한 커밋에서 같이 옮긴다. 같은
`pdf/issue5652/`의 `-2022.pdf`는 이전 판정 PDF로 보관하되 현행 B2 원장 기준에는 속하지 않는다.

## 한컴 편집창과 보관본 대조

기본 인쇄본의 화면은 PyMuPDF 1.28.2와 Poppler 24.02.0으로 측정했다. `--edition 2022`는
`archive_2022`의 별도 PDF와 당시의 해시를 사용한다. 원본에 대한 편집기 관측은 인쇄본 선택과
독립적이다. 이번 관측은 한컴오피스 2020에서 수행했다.

```bash
# 저장소 루트에서 실행한다. 편집기 대조에는 Python의 olefile이 필요하다.
python3 tools/hancom_chart_judgment_verify.py --manifest samples/issue5652/MANIFEST.json --edition 2022
python3 tools/hancom_chart_judgment_verify.py --manifest samples/issue5652/MANIFEST.json --editor --rasterizer none
python3 -m unittest tools.test_hancom_chart_judgment_verify
```

`editor_observation`은 데이터 행 수, 계열 수, 편집창과 차트 XML 해시를 연결한다.
데이터 행 수에서 제목 행을, 계열 수에서 범주 또는 X 열을 제외한다. `--editor`는
[편집창 판독표](../../mydocs/working/assets/issue5447/screens.json)와 PNG의 무결성을 검사하고,
엔진 문서에서 다시 읽은 전체 격자를 판독표 및 Studio의 저장·재저장 기록과 대조한다.
한컴을 새로 실행하거나 이미지의 문자를 자동 판독하는 명령은 아니다.

실측 당시의 Studio 파일이 있으면 `--studio-dir 경로`를 추가한다. 그 아래 `saved/`와
`resaved/`에 원장의 `name`과 같은 이름으로 둔다. 이 경우 두 저장본의 파일 해시와 실제
차트 XML도 검사한다. 실측한 파일만 해당 해시를 갖는다. 새로 만든 파일은 별도 관측으로 기록한다.
