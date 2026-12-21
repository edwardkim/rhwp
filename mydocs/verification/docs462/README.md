# 세종특별자치시 선정대리인 위촉 동의서의 기본사항 표

[문서 이슈 #462](https://github.com/planet6897/rhwp-issue-docs/issues/462) · [HWP와 한컴 인쇄본 출처](https://github.com/planet6897/rhwp-issue-docs/tree/8a34240da9505ac7dd6c261d390ef9f707ac6cd2/oracle10k/05215_19792775)

## 표가 올라간 원인

한컴오피스 2018에서 저장한 HWP5 문서다. 본문 셀의 세 번째 문단은 앞 공백 세 글자와 표를 서로 다른 줄로 저장했다. 공백 줄의 높이 1400 HU와 간격 −1400 HU가 상쇄돼 두 줄의 세로 위치가 8604 HU로 같다. 표가 속한 둘째 줄은 표 높이 11655 HU와 위아래 바깥 여백 각 283 HU를 합친 12221 HU다.

문단 배치는 저장 원점에서 위 간격 852 HU를 빼고 줄을 배치할 때 다시 더한다. 셀의 인라인 표 배치는 첫 줄과 재조판 문단에서 배치된 줄을 참고하지만, 공백 뒤 둘째 줄에서는 간격을 빼 둔 커서를 사용했다. 기준 렌더 트리에서 줄은 270.1px, 표는 262.6px에서 시작했다. 인쇄본에서 표 위끝은 약 274px다.

`control_line_indices`로 구한 줄 소속과 `stored_owned_tac_line`의 저장 줄이 일치하고 `owned_tac_prefix_rows`가 같은 조각의 선행 글줄을 확인하면 해당 줄의 배치 결과를 사용한다. 측정에 쓰인 줄 상자와 문단 간격을 `layout_composed_paragraph_in_frame`이 반영하면 `table_layout`이 그 줄 위끝에 표의 바깥 여백을 한 번만 더한다. 표는 273.92px에서 시작하며 다음 동의 내용과 개인정보 표, 서명란의 위치는 유지된다. 기존 [#9004](../../pr/archives/pr_9004_review.md)의 저장 줄 없는 문단, 같은 줄을 다른 개체와 공유하는 경우, 저장 위치가 되감긴 줄의 처리와 분할 규칙은 바꾸지 않았다.

## 시각 검증

2026-12-21 기준 `f6b98eddf30265ef308cd05471065ca655442e9b`와 수정 코드 `ebd738dfd678e2aedbe40e794a2d3c35dd81c8c8`에서 같은 [공급 글꼴](fonts.sha256)로 `visual_sweep.py --silhouette-only --compat 2022 --dpi 96`을 실행했다. 원본 파일과 PDF의 Git blob을 출처와 대조했다. 출처의 PDF 파일명은 `hancom_print_2020.pdf`이며 문서 속성은 Hwp 2022 12.0.0.4547, Hancom PDF 1.3.0.547이다. 두 경로 모두 인쇄본과 같은 1쪽이다. 아래 값은 색상 경계 보정 전 2px 내용 실루엣 일치율의 전쪽 최저다.

| 경로 | 기준 TSV | 수정 TSV | 비교 자료 |
| --- | ---: | ---: | --- |
| Native Skia | [81.25%](base-native.tsv) | [99.94%](native.tsv) | [비교](native-review-001.png) · [겹쳐 보기](native-overlay-001.png) |
| fresh WASM Canvas | [81.29%](base-wasm.tsv) | [99.96%](wasm.tsv) | [비교](wasm-review-001.png) · [겹쳐 보기](wasm-overlay-001.png) |

[제목](header.png) · [기본사항 표](owner.png) · [개인정보 표와 서명란](footer.png)은 위에서부터 기준 Native, 인쇄본, 수정 Native, 수정 WASM 순이다. 남은 차이는 한양신명조가 지정된 원형 글머리표의 외곽이다. 인쇄본보다 원이 크며 Native 31픽셀, WASM 23픽셀이다. 표의 다섯 행과 연락처, 동의 내용, 서명란 순서와 간격을 확대 대조했다. 외곽 표의 아래쪽이 본문 영역을 8.2px 넘는 기존 진단은 양쪽에서 동일하며 마지막 수신인까지 1쪽에 표시된다.

## 회귀 확인

[회귀 검사](../../../tests/cases/docs_462_consent.rs)는 최소 글꼴 환경에서 두 표가 해당 줄 안에 있고 동의 내용과 서명이 올바른 순서로 한 번씩 나오는지 확인한다. 기준과 `src/`가 동일한 `19bfdc969d` 라이브러리로 실행했을 때 첫 표가 줄을 벗어나 실패했고 수정 후 통과했다. 기준 `f6b98eddf3`의 Native 렌더 트리에서도 같은 이탈을 직접 확인했다. #8995의 재조판 원본 두 건과 #7344의 저장 줄 없는 첫 문단, #6565의 같은 줄 표, #5712의 중첩 표, #5601의 저장 원점 문서 총 6건에서 Native 렌더 트리와 PNG가 각각 기준과 동일했다.

[행정업무운영 편람 383쪽](handbook.tsv)에서 정본 대비 하락이 없고 TSV 소수 둘째 자리 기준 382쪽이 100.00%, 최저 99.97%였다. [공통 문서 4건](common/)은 두 경로 모두 100.00%였다.

## SHA-256

- `samples/docs462/consent.hwp` — `8fc70594879c49425b6a73d0531bee8aa201752bea0cbfdf133d7f3ef0263007`
- `pdf/docs462/consent-2022.pdf` — `044acc41b2d0a65d8e640af66de294bea1d5b98332bb8bf8fc6115750a3b9393`
