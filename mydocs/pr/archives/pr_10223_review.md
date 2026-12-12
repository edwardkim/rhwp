# PR #10223 리뷰 — 저장 줄과 그림의 소유 문단

## 최종 판정

**메인테이너 보정 후 수용 및 병합 완료 — #10217 해결 범위의 로컬 검증 완료.** 2026-12-13 KST. 표 셀의 글줄과 본문 글줄을 분리해 그림이 앞 표를 가리는 반례를 해결했다. 독립 인쇄와 비교한 원본 및 대조본 3건 13쪽의 최저값은 Native 98.59%, WASM 98.57%다. 원 기여의 2·4쪽 글꼴 예외는 사용하지 않았다.

[네 건을 함께 검증한 결과](../assets/planet6897-20261212/maintainer/final/README.md)에서 제품 소스 `05762c0e07`과 검사 커밋 `3d7eb2baa0`을 구분했다. [정본 대조](../assets/planet6897-20261212/maintainer/final/protected-review.md)에서 처음 요구한 농업직업교육 보고서 전쪽 일치는 충족하지 못했다. 2026-12-13에 작업지시자가 차이를 확인한 뒤 이번 통합본에 한해 기존 미달 684행과 보고서 272·541쪽의 두 출력 4행을 수용했다. 이후 메인테이너 보정본의 통합 PR 제출을 승인했다. [제출 파일과 검증 내역](../assets/planet6897-20261212/submit/README.md)에 원본과 파생 입력, 한컴 인쇄본, 양쪽 출력의 전쪽 TSV를 기록했다.

2026-12-13 KST에 원 커밋 [`13b0bb2ac0`](https://github.com/edwardkim/rhwp/commit/13b0bb2ac0b857f47534148ac9d9e9a2b4e0242c)을 보존한 [PR #10250](https://github.com/edwardkim/rhwp/pull/10250)이 [검토 및 셀프 리뷰](pr_10250_review.md)를 거쳐 [`1a62728a8d`](https://github.com/edwardkim/rhwp/commit/1a62728a8da0848612b1c38f796487bebea1524f)으로 병합됐다.

## 최초 검토 당시 판정

**머지 보류.** 그림을 놓을 때 표 셀의 같은 번호 줄을 본문으로 선택하는 새 문제가 있다.

## 접수 당시 정보

2026-12-12 · [planet6897의 #10223](https://github.com/edwardkim/rhwp/pull/10223) · [관련 이슈 #10217](https://github.com/edwardkim/rhwp/issues/10217) · 메인테이너 edwardkim 검토. 접수 시 원 PR은 Open 상태였으며 Draft가 아니다. 이슈는 열어 둔다.

- 원 브랜치 `task/10217-stored-gap-picture-flow`와 제출 커밋 `13b0bb2ac0b857f47534148ac9d9e9a2b4e0242c`
- 기준 `devel` `79a41d31a336e2778406da6705b73ba9027b641f`와 네 건의 병합 시뮬레이션 `c30c9b0cc6a47d340097ef3d43c8c0fbbd572b26`
- 원 커밋의 [CI](https://github.com/edwardkim/rhwp/actions/runs/48839973818) 및 정책 검사 성공. 접수 시 병합 가능 상태였고 개별·순차 병합 시뮬레이션 모두 충돌이 없었다.

## 변경과 검토 범위

5~7쪽에서 그림과 본문의 원래 배치를 개선했다. 표지가 달라 같은 환경에서 휴먼명조를 추가로 공급해 대조했다. 셀과 본문에 같은 번호의 문단이 있는 반례는 글꼴과 별개다.

공개 문서를 발췌하거나 서식을 변경한 대조본은 진단에만 사용했다. 원본과 파생본의 결과를 구분하며, 각 PR의 단독 빌드 결과로 해석하지 않는다.

## 검증 입력과 결과

기준과 후보의 Native Skia는 release-test, 브라우저는 새 release WASM이다. 96 DPI에서 색상 경계 보정 전 2px 내용 실루엣 일치율을 비교했다. [입력·인쇄본 해시](../assets/planet6897-20261212/sources.tsv)와 [쪽별 수치·PNG 해시](../assets/planet6897-20261212/page-values.tsv)에 실제 결과를 기록했다. 빈 기준값은 기준 쪽수가 달라 전쪽 수치를 대조할 수 없는 경우다.

| 문서 | 출력 | 기여자 제출 | 로컬 병합 후보 | 기준과 다른 PNG | 기준보다 하락 |
| --- | --- | --- | --- | --- | --- |
| moneylending_ad_guide_2007.hwp | native | 11쪽, 최저 96.02% | 11쪽, 최저 83.91% | 3쪽 | 0쪽 |
| moneylending_ad_guide_2007.hwp | wasm | 11쪽, 최저 96.12% | 11쪽, 최저 85.80% | 3쪽 | 0쪽 |

표지를 포함한 11쪽에서 휴먼명조 HMKMM.TTF(`d033df71fa41de48905407f7d39aca74ebd9ae87298c5420513acaa187fbefc6`)를 별도로 추가했다. 표지 Native는 기준과 후보 모두 83.91%에서 99.93%가 됐다. 글꼴을 바꿔도 앞 표의 줄과 본문 줄이 다른 소유자라는 점은 같다.

최초 후보에서 직접 빌드한 라이브러리로 최소 글꼴 5개 환경에서 실행한 집중 검사 26건은 모두 통과했다. Git 공백 검사와 Rust 서식·테스트 목록·단위 검사 정책 검사도 통과했다.
Cargo nextest 결과는 `Summary [  17.069s] 34 tests run: 34 passed, 7470 skipped`이다.

## 시각 증적과 남은 차이

공개 안내서의 제목, 표, 그림을 발췌했다. 표 셀 안에 본문 문단과 같은 번호의 줄이 있을 때와 없을 때를 구분한다. 두 문서에서 한컴은 그림을 표 아래에 그린다. 기준 빌드에서 두 입력의 그림 y는 모두 349.3px이다. 후보는 셀 안 문단 번호 2가 있을 때만 161.4px로 올라간다. 그림 아래끝 283.8px가 본문 줄 471.7px 대신 셀 내부 줄의 y와 같다. 트리 조회.

`layout/picture_footnote.rs`의 `emitted_text_line_top`과 이를 사용하는 `shape_item.inc.rs`에서 줄의 소유 본문과 셀·글상자 내부를 구별해야 한다. 검사도 같은 번호를 처음 찾는 방식에 의존하지 않고 표 아래쪽, 그림 경계, 뒤 본문 위치를 비교한다. 기존 글꼴 예외 JSON의 소스와 제출 커밋의 대응 근거도 보강한다.

![왼쪽 한컴 인쇄, 오른쪽 Native 후보](../assets/planet6897-20261212/10223-image.png)

![왼쪽 한컴 인쇄, 오른쪽 Native 후보](../assets/planet6897-20261212/money-007.png)

![10223-image-wasm 왼쪽 한컴, 오른쪽 브라우저 WASM](../assets/planet6897-20261212/10223-image-wasm.png)

[대조본과 한컴 2020 Print 확인 기록](../assets/planet6897-20261212/diagnostics.tsv) · 원 PR에는 이 검토에서 만든 파생본이 포함되지 않는다. 최종 수용 근거로 쓴 파생본과 인쇄 PDF는 통합 브랜치의 검증 자료에 포함했다.

이 단계의 판정은 보완 전 통합본을 대상으로 했다. 최종 보호 검증 결과는 위의 재검토에 기록했다.

## 기여자 후속 확인 요청

2026-12-13 01:07:05 KST에 [원 PR 댓글](https://github.com/edwardkim/rhwp/pull/10223#issuecomment-7655230795)을 게시했다. 2·4쪽의 글꼴 예외를 재현할 수 있도록 측정 소스와 제출 커밋의 관계, 휴먼명조를 포함한 글꼴 정보와 11쪽의 결과를 요청했다. 원 브랜치에 추가 커밋을 요청하지 않았다.

## Merge 후 contributor PR comment 계획

[원 기여](https://github.com/edwardkim/rhwp/pull/10223)에 대한 종료 리뷰에서 [이슈 #10217](https://github.com/edwardkim/rhwp/issues/10217)의 해결 범위와 메인테이너 보정 [`9db76c7cfe`](https://github.com/edwardkim/rhwp/commit/9db76c7cfe40729cffa3890dc93996203b268212)의 근거를 구분한다. [보완본 확대 비교](../assets/planet6897-20261212/maintainer/final/clips/normalized-natural-91-001.png) · [게시 그림과 해시](../assets/planet6897-20261212/closure/panels.tsv)

대부업 광고 안내서 5·6쪽에서 광고 그림의 세로 오프셋이 다음 문단에 다시 더해지던 현상이 사라졌습니다. 7쪽 그림도 앞 본문을 가리지 않습니다. 앞 표의 셀과 본문에 같은 번호의 글줄이 있으면 그림이 표를 덮었습니다. 현재 본문에 직접 배치된 글줄에서 기준점을 찾도록 보완했습니다. 원본과 대조본 3종 13쪽에서 최저 Native 98.59%, WASM 98.57%였습니다. 휴먼명조를 공급한 원본 2쪽은 두 경로 모두 100.00%였습니다.

[Visual Sweep 비교 절차](https://github.com/edwardkim/rhwp/blob/devel/mydocs/manual/verification/visual_sweep_guide.md#github-merge-comment)에 따른 비교다. 한컴 2020 인쇄본을 96 DPI에서 비교했습니다. 수치는 Native Skia / 새로 빌드한 브라우저 WASM 순서이며 단위는 %입니다. 실루엣은 2px 허용 반경을 적용한 값입니다. 전체 픽셀과 내용 픽셀의 자동 일치율은 보조값이며 실제 배치는 확대한 그림으로 판독했습니다. 첫 열의 각 입력에 대해 90% 미만과 누락은 두 경로 모두 0쪽이다.

| 입력과 쪽 | 90% 미만 / 전체 쪽 | 실루엣 | pixel match | visual_accuracy_proxy_percent |
|---|---:|---:|---:|---:|
| 대부업 광고 안내 2쪽 | 0 / 11 | 100.00 / 100.00 | 97.72 / 97.67 | 57.62 / 56.70 |
| 대부업 광고 안내 4쪽 | 0 / 11 | 99.76 / 99.72 | 97.40 / 97.41 | 54.90 / 55.14 |
| 대부업 광고 안내 5쪽 | 0 / 11 | 99.98 / 99.97 | 96.77 / 96.79 | 58.01 / 58.49 |
| 대부업 광고 안내 6쪽 | 0 / 11 | 98.78 / 98.78 | 97.16 / 97.16 | 66.60 / 66.60 |
| 대부업 광고 안내 7쪽 | 0 / 11 | 99.21 / 99.21 | 96.68 / 96.66 | 73.32 / 73.20 |
