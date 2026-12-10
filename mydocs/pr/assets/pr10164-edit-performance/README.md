# PR #10164 시각 검토 자료

기준은 `a1a37d0ad725e53f2ee7827011115d88de57b195`, 검증한 제품 후보는 `374b0e3d37ba89c1d6163bbdb1e07f4340806785`다. [수식 캐시 전쪽 TSV](../pr10143-equation-frame-cache/target-pages.tsv), [보호 전쪽 대조](protected-comparison.tsv), [대표 쪽 지표](representative-pages.tsv)를 보존했다. 독립 한컴 인쇄본을 96 dpi로 비교했다. 실루엣 raw, pixel match, visual accuracy proxy는 서로 다른 자동 보조값이다. 최종 판정에는 확대 판독과 기준·후보 PNG 대조도 사용했다.

| 원본 | 독립 Print | 대표 쪽 |
| --- | --- | --- |
| [11월 실전 2022 HWP](<../../../../samples/3-11월_실전_통합_2022.hwp>) | [한컴 2020](<../pr_7600_control_print_20261006/input-09-3-11월_실전_통합_2022-2020.pdf>) | [Native 2쪽](nov22-p002-review.png) · [overlay](nov22-p002-overlay.png) |
| [9월 교육 2024 HWP](<../../../../samples/3-09월_교육_통합_2024-미주사이20.hwp>) | [한컴 2024](<../pr_7600_control_print_20261006/input-07-3-09월_교육_통합_2024-미주사이20-2024.pdf>) | [7쪽](sep24-p007-review.png) · [21쪽](sep24-p021-review.png) · [22쪽](sep24-p022-review.png) |
| [10월 교육 2022 HWPX](<../../../../samples/3-10월_교육_통합_2022.hwpx>) | [한컴 2024](<../../../../pdf/issue7642-equation-print/equation-12-3-10월_교육_통합_2022-hwpx-print-2024.pdf>) | [WASM 11쪽](oct22-p011-review.png) · [overlay](oct22-p011-overlay.png) |
| [exam_kor HWP](../../../../samples/exam_kor.hwp) | [한컴 2020](../../../../pdf/issue7642-exam-print/exam-03-exam_kor-hwp-print-2020.pdf) | [Native 17쪽](exam-p017-review.png) · [overlay](exam-p017-overlay.png) |

9월 7·21·22쪽과 10월 11쪽, `exam_kor` 17쪽의 차이는 최신 `devel`과 후보에서 같았다. 9월 22쪽은 첫 풀이의 문자 `수선의 발을`이 Print에서 다음 줄 첫머리에 붙는다. rhwp는 저장 줄의 시작을 따라 그 줄을 `발을`부터 그린다. 21쪽에서는 오른쪽 단의 수식 뒤 본문 기준선 차이가 보인다. `exam_kor` 17쪽은 옛한글 본문이 겹친다. 같은 원본과 Print로 변경 전후를 대조하고, 글꼴 공급과 줄 나눔·수식 배치 차이의 원인을 확인한다.

농업직업교육 보고서는 메인테이너가 지정한 로컬 검증용 `MunhwaGothicStd-Regular.otf`(SHA-256 `2a21cc8f1ec413efbdc5dfbc792724d14bc9345b8ab3e6e39de903ff68de9c62`)로 Native와 fresh WASM 각각 609쪽을 다시 검증했다. 두 소스의 [1,218행 점수와 PNG, 배치 트리](agri-paired-pages.tsv)는 각각 같다. 정본 하한 미달은 양쪽 모두 Native 40행·WASM 9행이다. 메인테이너가 Windows의 `mg.ttf` 공급으로 다시 인쇄한 한컴 2020 PDF와 기존 Print의 문체부 돋움체 내장 subset SHA-256, 59개 사용 쪽과 해당 글리프 원점을 대조하여 일치를 확인했다. 보호 판정에는 기존 정본 PDF를 사용했다.

Native IME는 11월 실전 2022 HWP 2쪽의 구역 0·문단 119에서 세 번째 글자 뒤에 캐럿을 둔 상태로 `ㅎ → 하 → 한`을 조합하고 취소했다. [후보의 취소 전후 스크린과 overlay](ime-cancel-p002-review.png)에서 차이는 0픽셀이다. [직접 취소·빈 미리보기·원자 Continue 결과](ime-cancel-comparison.tsv)도 같다.
