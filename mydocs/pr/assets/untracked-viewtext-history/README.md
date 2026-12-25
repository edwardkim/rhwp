# 변경 추적이 꺼진 HWP에 남은 ViewText 이력

수정 전 엔진은 `dd02c9d02b92115294c81d1a57dc735cced24d2e`의 `src`로 빌드했다. PR base `d1591e7363`까지 `src`에서 바뀐 것은 임시 파일과 MCP 코드 네 파일이다. 측정은 2026-12-26, `scripts/visual_sweep.py --silhouette-only`, 96 DPI, 호환 세대 2022, 공개 웹폰트 조건이다. 값은 `silhouette_raw_match_percent`다.

## 실물

- 입력: 한국은행 보도자료(2026-11-10) [게시물](https://www.bok.or.kr/portal/bbs/B0000502/view.do?nttId=11066408&menuNo=201263)의 [HWP](https://www.bok.or.kr/fileSrc/portal/c404cd715af5436baeac882c67ec4976/1/c8218d5a932c4eb3bb2a7182c6eb6943.hwp), SHA-256 `f1fc258c97c490c445a93b70f8219a70e2f209cfc380434e562dbb9e70770b85`
- 기준: 같은 게시물의 [PDF](https://www.bok.or.kr/fileSrc/portal/c404cd715af5436baeac882c67ec4976/2/c86f9c7c04854b149fa4ce4d77743da3.pdf), `Hancom PDF 1.3.0.550`, 5쪽, SHA-256 `5eb47a7b172b6a19fba5a9a9d44c6c40e68ebff51d97fc279718725892915225`
- 한국은행의 저작권 방침에 따라 원본과 화면은 저장소에 두지 않는다.
- 저장 상태: FileHeader 속성 `0x1`(bit 14 꺼짐), `TRACK_CHANGE` 0개. ViewText의 변경 추적 범위는 872개(삽입 421, 삭제 169, 글자 모양 183, 문단 모양 99), BodyText에는 없다.

| 쪽 | 수정 전 Native | 수정 후 Native | 수정 전 WASM | 수정 후 WASM |
| --- | --- | --- | --- | --- |
| 1 | 39.17 | 99.62 | 38.56 | 96.94 |
| 2 | 47.06 | 99.39 | 46.56 | 97.94 |
| 3 | 16.15 | 92.28 | 14.65 | 91.90 |
| 4 | 37.84 | 99.17 | 38.03 | 99.21 |
| 5 | 39.46 | 98.64 | 40.37 | 98.11 |

수정 전에는 9쪽이어서 앞 5쪽만 쟀다. 수정 후는 기준과 같은 5쪽이다. 3쪽은 각주 영역의 위치가 기준과 다르며, 스트림 선택과는 별개의 차이다.

원본 TSV: `{base,head}/{native,wasm}/bok-cpmi-fn_silhouette.tsv`

## 회귀 시험의 입력

`tests/cases/untracked_viewtext_history.rs`가 `samples/docs1270/17560425.hwp`로 만드는 합성 문서다. ViewText의 개정일을 `2022. 11. 25.`로 바꾸고 삽입 범위 하나를 더했다. 기준은 `pdf/docs1270/17560425-hwp-2024.pdf`이고 두 쪽수는 모두 4쪽이다.

| 쪽 | 수정 후 Native | 수정 후 WASM |
| --- | --- | --- |
| 1 | 99.41 | 99.11 |
| 2 | 99.37 | 99.23 |
| 3 | 99.45 | 99.24 |
| 4 | 99.40 | 99.10 |

합성 이력은 날짜의 숫자 세 개만 다르므로 일치율로는 수정 전후가 거의 구별되지 않는다. 개정일은 `form-p001-date-pdf-native-wasm.png`에서 확인한다. 위부터 기준 PDF, 수정 전 Native, 수정 후 Native, 수정 전 WASM, 수정 후 WASM이다.

원본 TSV: `{base,head}/{native,wasm}/untracked-viewtext-form_silhouette.tsv`
