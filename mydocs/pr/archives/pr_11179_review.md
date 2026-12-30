# PR #11179 검토 — 수정: 붙여넣기 서식·수식 앞 반복 입력·동명 글꼴과 여러 그림 크기 조절 개선 (장기 이슈 4차)

## 최종 판정

**수용 가능**. jangster77이 작성한 [PR #11179](https://github.com/edwardkim/rhwp/pull/11179)입니다. 기준 `c0fc8c6cfe`에서 10건을 조사해 제품 코드 5건과 검증 원장 1건을 개선했습니다.
#11141만 종료 대상으로 판단했습니다. 새 기여자 PR을 병합하는 작업은 없습니다.

## 이슈별 판정과 분석

| 근거 | 판정 | 내용 |
| --- | --- | --- |
| [#11141](../../tech/investigations/oldest4_20261230/11141.md) | 해결 | 재현 코드와 원인 분석을 보내 주셔서 감사합니다. 제안해 주신 대로 복사한 글자에 대응하지 않는 문단 끝의 서식 시작점만 건너뛰도록 수정했습니다. HWP·HWPX 두 원본 6문단에서 본문과 표 칸에 각각 219자의 서식 차이가 있었고, 새 WASM에서는 모두 0자입니다. 실제 마지막 글자의 서식과 보조 평면 문자, 저장·재열기 및 HTML 대조군도 확인했습니다. 이 제보의 재현 범위에서는 남은 차이를 찾지 못했습니다. |
| [#7944](../../tech/investigations/oldest4_20261230/7944.md) | 부분 개선 | HTML 표를 보호된 칸에 붙이지 못했을 때 새로 해석한 글꼴·글자 모양·테두리 배경이 문서에 남던 문제를 수정했습니다. 세 진입점에서 보호 칸과 잘못된 주소로 거절되는 경우, 정상적으로 표 일부를 덮어쓰는 경우를 확인했습니다. 한컴과 Excel의 모든 클립보드 형식까지 확인하지 않아 이슈는 열어 둡니다. |
| [#9663](../../tech/investigations/oldest4_20261230/9663.md) | 부분 개선 | 미주와 수식이 있는 9월 교육 자료에서 첫 수식 앞의 반복 입력을 개선했습니다. 한 줄 배치가 유지되는 둘째 입력의 중앙값은 HWP 308.005 → 0.158ms, HWPX 353.944 → 0.107ms였습니다. 병행 작업 중의 참고치로 첫 입력 시간은 오히려 늘었습니다. 두 원본 23쪽씩 Native와 WASM에서 기준판과 PNG가 같았습니다. 줄을 넘기거나 배치 조건이 달라지면 전체를 다시 조판합니다. 긴 문서의 다른 입력 경로는 남아 있습니다. |
| [#9732](../../tech/investigations/oldest4_20261230/9732.md) | 부분 개선 | postmelee님의 글꼴 선택 분석과 수정 제안을 참고했습니다. 먼저 공급된 경로에서 스타일을 정하고 해당 문자가 없으면 뒤 경로의 같은 스타일에서 찾습니다. 기존 시험 글꼴로 두 경로를 바꾼 결과 느낌표 27픽셀·한글 81픽셀 차이가 각각 0이 됐습니다. 시험지 4쪽도 순서를 바꿔 같은 결과를 얻었습니다. 현재 두 신명 디나루의 문자표가 같아 제보 당시 파일 조합의 글자별 출처까지 확인한 것은 아닙니다. 이슈는 열어 둡니다. |
| [#10851](../../tech/investigations/oldest4_20261230/10851.md) | 부분 개선 | #11130의 단일 그림 보정에 이어 여러 그림을 함께 조절해도 모서리에서 비율과 상대 위치를 유지하도록 수정했습니다. Chrome에서 미리보기와 확정, 맞은편 꼭짓점, 실행 취소·다시 실행, 저장과 재열기 등을 포함해 65건을 확인했습니다. 그림과 다른 개체의 혼합 선택은 기존처럼 두 축을 독립적으로 조절합니다. 회전 그림, 표 칸이나 머리말 안의 그림은 추가 확인이 필요합니다. |
| [#5585](../../tech/investigations/oldest4_20261230/5585.md) | 부분 개선 | 온새미로 1 본교재의 HWPX를 원본 해시로 대조했습니다. 쪽수 원장에 다른 문서의 47쪽이 연결돼 있어 한컴 2020에서 직접 인쇄한 46쪽으로 교정했습니다. 한컴으로 HWP 재저장 후 인쇄한 결과도 46쪽입니다. 전체 문서의 쪽 나눔 문제는 계속 추적합니다. |
| [#6662](../../tech/investigations/oldest4_20261230/6662.md) | 조사만 반영 | 미주사이20 HWP 24쪽의 그림 64개를 Native와 WASM 각각에서 인쇄본과 짝지었습니다. 가장 큰 위치 차이는 5쪽 네 번째 그림의 가로 0.86px였습니다. 이 문서에서 위치를 바꿀 근거가 없어 이번에는 좌표 대조 결과만 남깁니다. 전체 조사 대상에 대한 결론은 보류합니다. |
| [#10137](../../tech/investigations/oldest4_20261230/10137.md) | 조사만 반영 | LIPS 공고 30쪽을 두 한컴 인쇄본과 다시 대조했습니다. 같은 3쪽이 -2024.pdf에서는 Native·WASM 모두 99.87%였고 -hancom2024.pdf에서는 각각 97.01%와 97.00%였습니다. 저장 줄을 버리는 조건을 확정할 수 없어 이 건의 조판 변경은 포함하지 않았습니다. |
| [#10823](../../tech/investigations/oldest4_20261230/10823.md) | 조사만 반영 | planet6897님의 공동 앵커 처리 제안을 별도 후보로 확인했습니다. 공개 제안요청서에서 뒤 표 두 개가 복구되어 286쪽에서 인쇄본과 같은 290쪽이 됐습니다. 다만 Native에서 84쪽 81.42%, 90쪽 66.75% 등 35쪽이 여전히 98% 미만이었습니다. 이 수정은 통합에서 제외했고 이슈도 열어 두었습니다. |
| [#11138](../../tech/investigations/oldest4_20261230/11138.md) | 조사만 반영 | K2에서 마지막 빈 문단 때문에 선택지가 넘어간다는 제보를 확인했습니다. 공개된 다단 예제를 이용한 독립 문서 4종에서 빈 줄 개수와 다음 문단과 함께 설정을 달리했을 때 한컴 2020 인쇄본과 개발판의 쪽 배치가 모두 같았습니다. 제보 원본을 배포하거나 외부로 전송하지 않았습니다. 마지막 빈 문단을 일괄 무시하지 않고 나머지 증상도 계속 추적하도록 열어 둡니다. |

## 검증 결과

- chokr0078님의 #11141 제안과 postmelee님의 [#9732 수정안](https://github.com/postmelee/rhwp/commit/ea62f62ed7f0eec2ccb6a75e5b12f44fcd790eb4)을 참고했습니다. [원본 6문단 결과](https://github.com/edwardkim/rhwp/blob/58bf034e827d14f0530d67f0090d3d1b9e82951d/mydocs/pr/assets/oldest4_20261230/11141-copy.tsv)와 [분리된 문자 범위의 검증](https://github.com/edwardkim/rhwp/blob/58bf034e827d14f0530d67f0090d3d1b9e82951d/mydocs/pr/assets/oldest4_20261230/9732-coverage.tsv)을 확인했습니다.
- 기존 코드에서 보호 칸의 자원 변경, 끝 서식 덮어쓰기, 두 번째 글꼴 누락이 각각 실패했습니다. 수정 후 관련 18건, 수식 편집 5건, 집중 회귀 166건 및 전체 16,625건이 통과했습니다. 전체에서 43건은 제외됐습니다.
- Native Skia 라이브러리 3,856건 통과, 11건 제외입니다. CI 지정 21개 모듈, 포맷, Clippy 3종, 워크스페이스 빌드와 문서 검사 8건도 통과했습니다. 문서 검사 3건은 제외됐습니다.
- Studio 타입 검사와 단위 검사 3,127건이 통과했습니다. 제외된 2건은 Node용 WASM으로 두 모듈 총 7건을 실행해 확인했습니다. #2823의 코드 문자열 검사를 배율 계산 결과 비교로 보강했습니다.
- [빌드 기록](https://github.com/edwardkim/rhwp/blob/58bf034e827d14f0530d67f0090d3d1b9e82951d/mydocs/pr/assets/oldest4_20261230/builds.tsv)과 [Chrome 30쌍](https://github.com/edwardkim/rhwp/blob/58bf034e827d14f0530d67f0090d3d1b9e82951d/mydocs/pr/assets/oldest4_20261230/studio.tsv)을 대조했습니다. macOS에서 WASM을 로컬 `--no-opt`로 빌드했습니다.
- [수식 문서 전쪽](https://github.com/edwardkim/rhwp/blob/58bf034e827d14f0530d67f0090d3d1b9e82951d/mydocs/pr/assets/oldest4_20261230/9663-pages.tsv)과 [보호문서 24종 전쪽](https://github.com/edwardkim/rhwp/blob/58bf034e827d14f0530d67f0090d3d1b9e82951d/mydocs/pr/assets/oldest4_20261230/protected.tsv)을 대조했습니다. 수식 문서 전 92쪽 최저는 Native 98.18%, WASM 98.12%입니다. [HWP 7쪽 검토](https://github.com/edwardkim/rhwp/blob/58bf034e827d14f0530d67f0090d3d1b9e82951d/mydocs/pr/assets/oldest4_20261230/9663-education/wasm/review_007.png)와 [시험지 첫 쪽](https://github.com/edwardkim/rhwp/blob/58bf034e827d14f0530d67f0090d3d1b9e82951d/mydocs/pr/assets/oldest4_20261230/9732/en-hg/review_001.png)을 확인했습니다. 보호문서 5,264쪽 중 하락은 0쪽이고 최저는 98.81%입니다. Native [198쪽의 색상 차이](https://github.com/edwardkim/rhwp/blob/58bf034e827d14f0530d67f0090d3d1b9e82951d/mydocs/pr/assets/oldest4_20261230/protected-rgb.tsv)는 배치 트리와 공식 표시값에 영향을 주지 않았습니다.

## GitHub CI와 병합 후 조치

코드 [`58bf034e82`](https://github.com/edwardkim/rhwp/commit/58bf034e827d14f0530d67f0090d3d1b9e82951d)의 [CI](https://github.com/edwardkim/rhwp/actions/runs/52679298979) 결과는 성공 34건, 건너뜀 7건, 중립 0건입니다. [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/52684164737) 통과를 확인했습니다. 문서 커밋의 필수 검사와 병합 가능 여부를 재확인한 뒤 병합합니다. #11141에 종료 근거를 게시하고 나머지 9건에는 검증한 범위와 미해결 사항을 남깁니다.

## 병합 전 리뷰 반영

[seo-rii님의 제안](https://github.com/edwardkim/rhwp/pull/11179#issuecomment-8210600969)에 따라
[#11141 회귀](../../../tests/cases/insert_offset_past_end.rs)를 보강했습니다.
표 칸에서도 HWP와 HWPX로 각 두 번 저장하고 다시 열어 글과 서식을 검사합니다.
기본·Native Skia 빌드에서 각각 9건, 포맷과 워크스페이스 Clippy가 통과했습니다.
제품 코드는 같아 기존 화면 비교와 보호문서 검증을 재사용합니다. 최종 병합은 이 테스트 변경을 포함한 커밋의 CI로 판정합니다.
