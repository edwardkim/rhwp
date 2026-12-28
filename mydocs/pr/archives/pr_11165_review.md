# PR #11165 검토 — 수정: 표의 왕복 이동과 병합 칸 분할, HWP 재저장 등 장기 이슈 10건 개선

## 최종 판정

**수용 가능**. jangster77의 [이슈 개선 PR](https://github.com/edwardkim/rhwp/pull/11165)입니다. 문서 커밋의 CI와 최신 devel에 대한 병합 가능 여부를 재확인한 뒤 병합합니다. 10건 중 9건은 종료 대상입니다. #10889는 macOS 한컴 뷰어에서 원 제보의 증상이 사라졌는지 확인할 때까지 열어 둡니다.

## 이슈별 근거

기준판 `95ea033f49`과 [검증한 커밋](https://github.com/edwardkim/rhwp/commit/090a3dd72834346a424b24c22567fe3405b8cd13)의 [전쪽 최저 일치율(%)](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/pr/assets/oldest_20261230/pages.tsv)을 비교했습니다. #10904는 기준판에서 두 표본 모두 마지막 쪽이 빠져 최저값을 직접 비교할 수 없습니다.

| 이슈 | 근거 | 원인과 수정 범위 | Native Skia | fresh WASM Canvas2D | 후속 조치 |
| --- | --- | --- | ---: | ---: | --- |
| [#10426](https://github.com/edwardkim/rhwp/issues/10426) | [분석](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/tech/investigations/oldest_20261230/10426.md) | 글자처럼 취급한 표를 칸에 넣고 다시 꺼내면 수신 표의 저장 높이가 누적됐습니다. 기존 이동 명령에서 출발 표와 도착 표의 높이 차이를 구하고, 앞쪽에 개체가 삽입되어 번호가 바뀌는 경우도 반영했습니다. | 100.00 → 100.00 | 100.00 → 100.00 | 종료 대상 |
| [#10889](https://github.com/edwardkim/rhwp/issues/10889) | [분석](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/tech/investigations/oldest_20261230/10889.md) | 표지 제목 앞에 글자를 넣고 저장하면 숨은 설명의 16바이트 목록 머리가 8바이트로 줄었습니다. 목록 속성과 확장값을 보존하고 HWP 바깥 저장소의 디렉터리와 할당표 배치를 조정했습니다. 표지 음영이 글자보다 넓게 덮이는 문제도 보정했습니다. | 86.07 → 100.00 | 86.06 → 100.00 | 계속 확인 |
| [#10904](https://github.com/edwardkim/rhwp/issues/10904) | [분석](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/tech/investigations/oldest_20261230/10904.md) | 병합 칸이 다음 쪽으로 이어질 때 마지막 줄이 빠지던 문제를 고쳤습니다. 일반 칸이 끝난 뒤 병합 칸에 남은 글줄을 다음 쪽의 본문 높이에 맞춰 나눕니다. | 쪽수 불일치 → 100.00 | 쪽수 불일치 → 100.00 | 종료 대상 |
| [#11055](https://github.com/edwardkim/rhwp/issues/11055) | [분석](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/tech/investigations/oldest_20261230/11055.md) | 글상자에서 글줄을 아래로 민 그림 세 개가 함께 밀리고 작아지는 문제를 고쳤습니다. 문단 위쪽을 기준으로 그림을 배치하고 저장된 크기를 유지합니다. | 94.23 → 100.00 | 94.25 → 100.00 | 종료 대상 |
| [#11056](https://github.com/edwardkim/rhwp/issues/11056) | [분석](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/tech/investigations/oldest_20261230/11056.md) | WMF가 마지막 화소 번호를 창 끝으로 기록한 경우에도 단일 비트맵의 출력 크기를 유지했습니다. 노외주차장표지 아래로 늘어난 빈 공간이 사라졌습니다. | 57.43 → 98.03 | 57.83 → 98.79 | 종료 대상 |
| [#11057](https://github.com/edwardkim/rhwp/issues/11057) | [분석](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/tech/investigations/oldest_20261230/11057.md) | 저장한 줄 정보가 없는 칸에서 안쪽 표의 바깥 여백과 앞 글자 너비를 반영했습니다. 공백 수가 다른 두 줄과 직인 아래 행도 점검했습니다. | 44.17 → 99.98 | 44.17 → 99.98 | 종료 대상 |
| [#11058](https://github.com/edwardkim/rhwp/issues/11058) | [분석](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/tech/investigations/oldest_20261230/11058.md) | 함초롬바탕·돋움의 실제 기호 폭을 대조해 누락된 구간을 보완했습니다. 위촉장의 원 기호 뒤에서 불필요하게 줄이 바뀌지 않습니다. | 46.11 → 100.00 | 45.44 → 99.88 | 종료 대상 |
| [#11059](https://github.com/edwardkim/rhwp/issues/11059) | [분석](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/tech/investigations/oldest_20261230/11059.md) | 표를 고정한 글줄과 뒤 문단 사이에서 여백을 중복 계산하거나 누락하던 경로를 고쳤습니다. 자리차지·어울림·중첩 표 등 네 문서를 확인했습니다. | 77.84 → 100.00 | 77.85 → 100.00 | 종료 대상 |
| [#11065](https://github.com/edwardkim/rhwp/issues/11065) | [분석](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/tech/investigations/oldest_20261230/11065.md) | 구역 첫 문단에 쪽 번호 위치와 표가 함께 있을 때 첫 표 아래의 줄 위치를 유지했습니다. 두 번째 표와 다음 제목이 위로 올라가지 않습니다. | 42.50 → 100.00 | 42.78 → 100.00 | 종료 대상 |
| [#11066](https://github.com/edwardkim/rhwp/issues/11066) | [분석](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/tech/investigations/oldest_20261230/11066.md) | 칸의 같은 문단에 있는 두 글줄 사이에서 표 높이를 한 번만 반영했습니다. 2쪽의 개인정보 수집 항목에서 표가 앞 글을 가리지 않습니다. | 55.52 → 99.44 | 55.48 → 99.44 | 종료 대상 |

## 편집과 저장 검증

- #10426은 [실제 끌기 7건](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/pr/assets/oldest_20261230/10426/studio-drag.tsv)과 [꺼내기·재삽입 32건](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/pr/assets/oldest_20261230/10426/geometry.tsv)을 확인했습니다. 후자의 불일치가 20건에서 0건으로 줄었습니다. [줄 시작 위치 7건](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/pr/assets/oldest_20261230/10426/reinsert.tsv)도 유지됐습니다.
- #10889는 표지 편집과 재저장 시 숨은 설명의 목록 머리와 확장값을 보존합니다. 한컴 2020 인쇄에서도 정상이나 기존 파일도 같은 경로에서 인쇄됐으므로 뷰어 검증을 대체할 수 없습니다. 공개 Rust 구조체 `HiddenComment`에 `list_attr`, `list_header_extension`이 추가돼 모든 필드를 직접 초기화하는 외부 코드는 보완이 필요합니다. 기존 JSON 형태는 유지합니다.
- 첫 전체 검사에서 실패한 #6787의 음수 위치와 글상자 높이, #8153의 묵시적 기호 폭, #11057의 글줄 겹침 진단 등을 보정하고 다시 검사했습니다. #11057의 인쇄본에도 있는 본문 하단 경계 이탈 1건을 기록했고 직인을 실제로 이동한 대조 사례에서는 겹침을 검출했습니다.

## 회귀와 환경

집중 회귀 365건, 전체 회귀 16,601건 통과(43건 제외). Native Skia 라이브러리와 CI 지정 검사 21개를 실행해 총 4,260건이 통과했습니다. 워크스페이스 빌드, 기본·WASM·워크스페이스 Clippy, 문서 테스트, 테스트 자동 배정·등급 검사와 최소 글꼴 환경 검사도 통과했습니다.
테스트 서식을 정리한 후 배정이 달라진 테스트와 #11066의 실제 실행 여부도 확인했습니다. macOS의 WASM은 `--no-opt` 로컬 빌드입니다.

- [입력과 인쇄본](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/pr/assets/oldest_20261230/inputs.tsv) 21개 조합 35쪽을 두 경로에서 비교했습니다. 70건 중 63건이 100.00%이며 최저는 Native 98.03%, WASM 98.79%입니다. [재저장 대조](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/pr/assets/oldest_20261230/reopen.tsv) 32건은 모두 100.00%입니다.
- [보호문서](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/pr/assets/oldest_20261230/protected.tsv) 24종 2,632쪽의 두 경로 5,264건 모두 공식 보호값 및 같은 조건의 기준판 대비 하락이 없습니다. 보호값과 글꼴 설정을 유지했습니다.
- [Studio 실제 출력](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/pr/assets/oldest_20261230/studio.tsv)에서 #11056은 1 MiB를 넘는 SVG 때문에 두 빌드 모두 Canvas2D로 전환됐습니다. 이 문서의 CanvasKit 재생은 미검증입니다.
- [증거 목록](https://github.com/edwardkim/rhwp/blob/090a3dd72834346a424b24c22567fe3405b8cd13/mydocs/pr/assets/oldest_20261230/README.md)의 신규 인쇄본 24개는 모두 한컴 2020·2024 Hancom PDF이며 최대 346,595바이트입니다. 저장소 전체 PDF 검사에서 지적된 `pdf/issue8371/hwp3-sample10-2020.pdf`는 기준판과 같은 파일입니다. 대용량 PDF는 추가하지 않았습니다.

## GitHub CI와 병합 후 조치

코드 `090a3dd72834346a424b24c22567fe3405b8cd13`에서 [전체 CI](https://github.com/edwardkim/rhwp/actions/runs/52613412687)를 포함해 성공 33건, 건너뜀 7건입니다. [최초 정책 실행](https://github.com/edwardkim/rhwp/actions/runs/52613412245)은 작업이 시작되기 전에 실패했습니다. 같은 코드와 기준판에 대해 [후속 정책 검사](https://github.com/edwardkim/rhwp/actions/runs/52618588165)가 전체 검사 모드로 성공했고 병합 가능 상태를 확인했습니다.

병합 뒤 각 이슈에 병합 커밋과 CI, 해당 분석·화면 및 검증 범위를 남깁니다. 종료 대상 9건은 실제 상태를 재조회하고 #10889에는 남은 확인 조건을 기록합니다. 이미 해결을 확인하고 닫은 [#8315](https://github.com/edwardkim/rhwp/issues/8315#issuecomment-8194510461)와 [#10892](https://github.com/edwardkim/rhwp/issues/10892#issuecomment-8194187943)는 이 10건에서 제외했습니다.
