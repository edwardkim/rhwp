# 국민권익위원회 인사 자료의 병합 셀과 로고 정렬

> 통합 검토(2026-12-22): 한컴 2020 11.0.0.9172의 `Hancom PDF` Print [공식 대조본](../../../pdf/docs103/notice-2020.pdf)과 최신 후보 전쪽 결과는 [PR #10621 리뷰](../../pr/archives/pr_10621_review.md)에 있다. 아래의 2022 PDF와 비교 수치는 원 PR 제출 당시의 기록으로 보존한다.

[문서 #103](https://github.com/planet6897/rhwp-issue-docs/issues/103)의 [원본 자료](https://github.com/planet6897/rhwp-issue-docs/tree/859602b22ba403c362ade7d7a7f70a70d8d572d5/oracle10k/01239_156465340)는 한글 2010에서 저장한 HWP5다. [원본](../../../samples/docs103/notice.hwp)과 한컴 2022 12.0.0.4547의 [독립 Print PDF](../../../pdf/docs103/notice-2022.pdf)를 Git 객체 ID로 대조했다. 2026-12-21에 96 DPI, `--silhouette-only --compat 2022`로 양쪽 모두 1쪽 전체를 측정했다. 아래 수치는 색상 경계 보정 전 2px 실루엣 일치율이다.

| 경로 | 기준 | 수정 후 | 전쪽 대조 |
|---|---:|---:|---|
| Native Skia | [65.59%](base-native.tsv) | [99.85%](native.tsv) | [비교](native-review-001.png) · [겹쳐 보기](native-overlay-001.png) |
| fresh WASM Canvas | [65.25%](base-wasm.tsv) | [99.84%](wasm.tsv) | [비교](wasm-review-001.png) · [겹쳐 보기](wasm-overlay-001.png) |

[로고와 위쪽 두 행](header.png), [연락처](contact.png), [제목과 본문](title.png)은 위에서부터 기준 Native, 한컴, 수정 Native, 수정 WASM 순서다.

## 첫 줄과 그림의 원점

[HWP 5.0 표 62 및 70](../../tech/한글문서파일형식_5.0_revision1.3.md)은 글줄의 세로 위치와 개체의 위치 기준을 구분한다. 로고 셀의 첫 줄은 폭 0, 높이 2400 HU이고 세로 위치 284 HU는 문단 위 간격의 저장값 568을 환산한 값과 같다. 문단 기준으로 위에 놓인 그림은 세로 오프셋 0, 높이 4259 HU다. 원본에서 오른쪽 날짜와 배포 문구의 행 높이 합 2995 + 2725 HU는 왼쪽 병합 셀의 5720 HU와 같고, 여섯 행의 합 31602 HU는 표 전체 높이와 같다.

- #8427의 원 변경 `1de198c5dc`와 통합 #8622의 `d534dc86a0`은 그림의 문단 원점을 다룬다. #6761의 #7334와 후속 `c685efb11e`는 한 행에서 빈 앵커 줄의 중복을 막는다. #8191의 저장 그림 흐름은 첫 줄이 0에서 시작할 때만 성립했다.
- 기준의 병합 셀 측정은 그림에 빈 줄을 더해 부족분을 마지막 행에 배정했다. 이후 표 전체 높이를 맞추면서 날짜 행은 38.32px, 배포 문구 행은 53.35px가 됐다. `4a3ccb9b81`에서 두 행이 39.93px, 36.33px로 복원됐지만 온전한 셀이 첫 줄의 위치를 다시 사용해 로고가 y=179.2px에 남았다. 이 단계의 일치율은 Native 96.98%, WASM 96.91%다.
- [#10048 검토](../../pr/archives/pr_10048_review.md)의 HWPX 세로 정렬 규칙과 통합 #10082의 `2f85af7e18`을 대조했다. `float_placement::stored_picture_with_lead_height_hu`가 그림 하나만 있는 셀의 폭 없는 줄, 문단 앞 간격과 실제 그림 오프셋을 확인한다. `stored_picture_cell_flow`는 그림을 문단 원점에 놓고 줄 끝과 그림 끝 중 큰 값을 보존한다.
- `HeightMeasurer`의 단일 행과 병합 셀은 이 끝점과 안 여백을 사용한다. `resolve_row_heights`를 거친 셀 경계는 y=173.5..249.8px다. 온전한 셀의 `stored_picture_only_cell_alignment_offset`도 같은 판정을 사용해 로고를 중앙 y=183.3..240.1px에 놓는다. 한컴 인쇄본의 로고 위끝은 96 DPI에서 183px다. 두 경로 모두 로고 영역에 2px를 벗어난 차이가 없다. 제목 상자 위끝은 372.8px에서 360.7px로 복원됐으며 아래끝은 541.2px로 유지된다.
- 실제 조각은 `cell_units`의 줄·그림 소유를 유지하고 `stored_picture_cut_frame`에서 선택한 유닛의 범위와 이미 소비한 높이를 적용한다. 이 원본은 분할 없이 한 쪽에 들어간다. 유닛 높이 35.79px와 21.00px의 합은 그림 높이와 같다. 편집된 셀, 합성 줄, 실제 세로 오프셋이 있거나 글자가 있는 문단은 새 판정에서 제외된다.

## 재현과 대조 문서

[관계형 검사](../../../tests/cases/docs_103_notice.rs)는 기준에서 날짜 행과 배포 문구 행의 높이 관계가 뒤집혀 실패했다. 수정 후 두 행과 왼쪽 병합 셀의 시작·끝, 그림 위아래 간격, 그림 수와 제목·본문 순서를 확인했다. 두 버전 모두 `layout-anomaly`의 이상 신호와 HWP5 일반·재구축 저장의 필드 차이는 0건이다.

- #6110 1쪽, #8737 2쪽과 #8688 132쪽의 전체 Native 렌더 트리와 PNG는 기준과 바이트 단위로 같다. 그림 아래로 실제 줄이 밀리는 #8688은 [#9910](https://github.com/edwardkim/rhwp/pull/9910)에 통합된 `490617ac5e`의 별도 줄 점유를 유지한다.
- [30396 원본](../../../samples/issue8423/30396-childcare-leave-recommendation.hwp)과 [한컴 2022 PDF](../../../pdf/issue8423/30396-childcare-leave-recommendation-2022.pdf) 25쪽에서 8·11·14쪽의 그림 한 개씩만 이동했다. 전쪽 최저는 [기준 Native 98.67%](30396/base-native.tsv)에서 [99.58%](30396/native.tsv), [기준 WASM 98.65%](30396/base-wasm.tsv)에서 [99.59%](30396/wasm.tsv)로 바뀌었다. [글꼴 목록](30396/fonts.sha256)은 기준과 수정본에서 같다.

| 쪽 | 그림 위끝 px, 기준 → 수정 (한컴 정수 좌표) | Native | WASM | 확대 비교 |
|---|---|---|---|---|
| 8 | 441.9 → 439.5 (439) | 99.87 → 99.86 | 99.88 → 99.88 | [8쪽](30396/edges-008.png) |
| 11 | 765.5 → 764.8 (764) | 99.92 → 99.91 | 99.93 → 99.92 | [11쪽](30396/edges-011.png) |
| 14 | 819.6 → 822.1 (821) | 98.67 → 99.89 | 98.65 → 99.86 | [14쪽](30396/edges-014.png) |

확대 비교는 기준 Native·WASM, 한컴, 수정 Native·WASM 순서다. 8쪽의 그림 영역은 불일치가 양쪽 모두 0픽셀이고 Native 전쪽 불일치 수도 189픽셀로 같다. 실루엣 합집합 면적이 바뀌어 백분율이 달라졌다. 11쪽은 그림 영역에서 13픽셀이 18픽셀로 늘었지만 인쇄본의 위끝에 가까워졌고 눈금과 하단 경계가 보존됐다. 14쪽은 1196픽셀이 0픽셀로 줄었다. 세 쪽의 원본 비교와 겹쳐 보기를 [30396](30396/)에 두었다.

[공통 문서 4건](common/)은 두 경로에서 모두 100.00%였다. [행정업무운영 편람 HWPX Native 383쪽](handbook.tsv)은 최저 99.97%이며 정본 대비 하락이 없다.

## 검증 환경

기준 `2e6d839302f6eb1502a0c7c8dacbc25c6276256e`, 수정 코드 `f1febb3d4f364df4ae581f52153d1a4f2fcf74d0`. Native는 release-test 및 native-skia, WASM은 Docker에서 각각 새로 빌드하고 wasm-opt를 적용했다. [추가 공급 글꼴의 해시](fonts.sha256)와 각 출력의 원본 및 실행 파일 해시를 확인했다. 글꼴 파일은 포함하지 않았다.

| 파일 | SHA-256 |
|---|---|
| HWP | `c9d9f2e7f3c83ba3959a2f7eef92656f7e04889b1f26690c9d251d76515aa3ba` |
| PDF | `09c83b97326401034c6487f9c33726cd3b29df9167643d0a4ebd594f7d3d7c9e` |
| 기준 Native | `7c3d75e2f564daf9f5b7a615b01efa70f3bda3ae958661059f086618237d7e95` |
| 수정 Native | `b8a6ba6f83f6cb59b2ee4058dcf43593d90772a7a7134d534675bfedafbf8bfb` |
| 기준 WASM | `68fb0f064e308e87f9ff037af1f52a45940078d96af81d63b477f9dc4af68853` |
| 수정 WASM | `0964a95d996395466810f87e4227dbd4cddfe0321b220ad2c04edccf093cc268` |
