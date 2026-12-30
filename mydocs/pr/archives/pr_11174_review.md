# PR #11174 검토 — 수정: 중첩 표와 글상자 배치, 연결 개체 이동 취소 등 장기 이슈 10건 개선

## 최종 판정

**수용 가능**. jangster77의 [장기 이슈 3차 개선](https://github.com/edwardkim/rhwp/pull/11174)입니다. 10건 중 7건은 이슈 종료 대상입니다. #5890, #8992, #10859는 확인한 범위만 반영하고 계속 추적합니다. 문서 커밋의 CI와 최신 devel에서 병합 가능 여부를 다시 확인합니다.

## 이슈별 근거

기준판 `8929f26835`와 [검증한 커밋](https://github.com/edwardkim/rhwp/commit/aa8d91d79d814f2adb08aa7d23131f78f2bde954)을 비교했습니다. 비교값은 같은 한컴 인쇄본에 대한 [전쪽 최저 일치율(%)](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/pr/assets/oldest3_20261230/pages.tsv)입니다. #5890은 이동 취소 후 저장한 문서, #10859는 독립 재현본 두 건을 사용했습니다.

| 분석 | 원인과 변경 | Native | fresh WASM | 판정 |
| --- | --- | ---: | ---: | --- |
| [#5890](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/tech/investigations/oldest3_20261230/5890.md) | 한쪽 개체를 옮겼다가 취소하면 연결선이 원래 위치에서 11.3px 떨어졌습니다. 꺾임과 끝점, 변환을 이동 이력에 함께 보관합니다. | [99.50 → 100.00](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/pr/assets/oldest3_20261230/5890/pages.tsv) | [99.50 → 100.00](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/pr/assets/oldest3_20261230/5890/pages.tsv) | 부분 반영 |
| [#7666](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/tech/investigations/oldest3_20261230/7666.md) | 저장 줄이 없는 HWPX에서 왼쪽과 오른쪽 그림 여섯 개를 피하도록 줄 폭을 계산합니다. 폭이 서로 다른 단은 제외했습니다. | 70.77 → 100.00 | 70.78 → 100.00 | 해결 |
| [#8992](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/tech/investigations/oldest3_20261230/8992.md) | 선택한 칸 블록이 없으면 크기 변경 12종을 거절합니다. 누름틀에서는 마지막 글자 다음에 한 번 멈춥니다. | 해당 없음 | [명령 대조](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/pr/assets/oldest3_20261230/8992/commands.tsv) | 부분 반영 |
| [#10858](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/tech/investigations/oldest3_20261230/10858.md) | 가로로 늘어난 묶음의 글상자는 현재 문단 폭으로 다시 나눕니다. 세로 배율만 바뀐 대조군은 유효한 줄을 유지합니다. | 74.72 → 98.25 | 74.28 → 98.27 | 해결 |
| [#10859](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/tech/investigations/oldest3_20261230/10859.md) | 비가시 제어 뒤 제목 띠에 앞 그림의 높이가 더해져 본문이 217px 밀렸습니다. 실제 저장 위치로 띠가 놓인 줄을 찾습니다. | 94.59 → 98.13 | 94.58 → 98.12 | 부분 반영 |
| [#11067](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/tech/investigations/oldest3_20261230/11067.md) | 저장 줄이 없는 문단에서 본문보다 넓은 표 앞의 제어 줄을 높이와 배치에 같이 반영합니다. | 31.85 → 99.44 | 31.89 → 99.44 | 해결 |
| [#11068](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/tech/investigations/oldest3_20261230/11068.md) | 한 단 안의 저장 줄이 연속되는지 확인해 표가 앞 제목을 덮지 않게 했습니다. | 33.04 → 99.58 | 32.12 → 99.86 | 해결 |
| [#11069](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/tech/investigations/oldest3_20261230/11069.md) | 세로로 떨어져 있는 안쪽 표를 바깥 칸 높이에 반영해 마지막 행의 연락처가 잘리지 않게 했습니다. | 53.47 → 100.00 | 53.29 → 100.00 | 해결 |
| [#11077](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/tech/investigations/oldest3_20261230/11077.md) | 다음 표가 새 쪽의 처음에서 시작하면 두 표 사이의 줄 간격을 앞쪽에 남기지 않습니다. 29번째 행은 5쪽에 남습니다. | 43.25 → 99.96 | 42.74 → 99.96 | 해결 |
| [#11078](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/tech/investigations/oldest3_20261230/11078.md) | 첫 조각에 쓴 세로 오프셋을 4·5쪽에 다시 더하지 않습니다. 반복 머리행 아래에서 양쪽 표를 이어 그립니다. | 52.95 → 98.56 | 52.81 → 98.54 | 해결 |

## 수정 범위와 남은 조건

- #5890은 본문에서 한 개체를 방향키로 움직였을 때의 연결선과 [저장·재열기](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/pr/assets/oldest3_20261230/5890/README.md)를 대조했습니다. 5,000회 이동 때 보관한 이력 ID는 최대 4,001개였습니다. 마지막 4,000회 이동을 취소하고 다시 적용했습니다. 모든 편집의 원본 보관 비용을 해결한 것은 아닙니다.
- #8992는 [표 크기 명령과 누름틀 이동](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/pr/assets/oldest3_20261230/8992/commands.tsv)을 보정했습니다. 자동 번호, 캡션, 필드 끝 삽입 등 다른 명령의 확인이 남았습니다.
- #10858·#10859는 planet6897님의 제안 커밋을 적용하고 문단 폭과 저장 위치의 조건을 좁혔습니다. #10859의 217px 밀림은 두 재현본에서 사라졌습니다. 원문의 7쪽과 재저장 전후 줄 간격 차이는 별도 과제입니다.
- #11067은 기호 다음 글자의 가로 위치 차이가 약 7.3px 남습니다. #11068은 Studio에서 두 빌드 모두 세 쪽의 글꼴을 확보하지 못해 Canvas2D로 전환됐습니다.
- 첫 회귀 검사에서 발견한 목록 들여쓰기, 일정표의 앞 간격, 반복 제목행의 높이와 연결선의 원본 스트림 복원을 다시 확인했습니다. [기존 3종 대조](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/pr/assets/oldest3_20261230/controls/README.md) 252건 중 250건의 PNG가 같고, 중첩 표 39쪽은 두 경로 모두 98.25%에서 100.00%로 올랐습니다.

## 회귀와 환경

- 공개 회귀 문서 교체 뒤 집중 회귀 71건과 전체 회귀 16,622건이 통과했습니다. 전체 검사에서 43건은 제외됐습니다. 개인 글꼴을 격리한 회귀 검사와 실제 글꼴을 공급한 시각 검증은 별도로 진행했습니다.
- Native Skia 라이브러리 및 CI 지정 21개 검사, 포맷, Clippy 3종, 워크스페이스 빌드와 문서 테스트를 통과했습니다.
- [보호문서 24종](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/pr/assets/oldest3_20261230/protected.tsv) 2,632쪽의 두 경로 5,264건이 공식값과 같고 기준판과 수정판의 PNG 해시도 일치했습니다. 최저 Native 98.81%, WASM 98.82%입니다.
- [#11168](https://github.com/edwardkim/rhwp/pull/11168)이 반영된 `d78be20395`와 충돌 없이 병합되는지 확인했습니다. 후보와 실제 병합 트리에서 각각 31건 통과, 19종 175쪽의 화면·인쇄 SVG 350쌍이 일치했습니다.
- [실행 파일](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/pr/assets/oldest3_20261230/builds.tsv)과 [공개 이력의 제품 소스](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/pr/assets/oldest3_20261230/source-map.tsv)를 대조했습니다. macOS에서 새 WASM을 `--no-opt`로 빌드했습니다. Studio 테스트 3,126건을 통과했고 제외된 2건이 속한 두 모듈은 별도로 7건 모두 통과했습니다. OCX는 41건을 통과했습니다.
- 원문 13종 42쪽의 Native·WASM 84건 중 36건이 개선되고 나머지는 유지됐습니다. 원문 4종은 공개 범위를 고려해 [출처와 해시](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/pr/assets/oldest3_20261230/README.md)를 남기고 로컬에만 보관했습니다. [별도 독립 재현본](https://github.com/edwardkim/rhwp/blob/aa8d91d79d814f2adb08aa7d23131f78f2bde954/mydocs/pr/assets/oldest3_20261230/reproductions/README.md) 세 건 7쪽도 두 경로에서 최저 99.01%였습니다.

## #11168 병합 이후 확인

최신 `devel`의 `d78be20395`와 코드 커밋을 `git merge-tree --write-tree`로 병합한 결과는 `5f9469949df3713b9cae6d7b37b5bd95b16e0327`입니다. 표 분할 관련 두 파일이 겹쳤지만 양쪽 소스 변경은 각각 병합 전과 같은 패치로 남았습니다. 본인 계정의 기존 열린 PR은 0건이었습니다. 19종 175쪽을 화면과 인쇄 모드로 그려 실제 병합 트리와 코드 커밋의 SVG 해시 350쌍을 대조했습니다.

## GitHub CI와 병합 후 조치

[코드 CI](https://github.com/edwardkim/rhwp/actions/runs/52656330774)를 포함한 검사 결과는 성공 34건, 건너뜀 7건입니다. [CI Impact Policy Controller의 초기 실행](https://github.com/edwardkim/rhwp/actions/runs/52656329702)은 작업이 시작되기 전에 실패했습니다. 같은 커밋의 [최종 정책 판정](https://github.com/edwardkim/rhwp/actions/runs/52660214901)은 성공했습니다. 병합 뒤 각 이슈에 병합 커밋과 CI, 개별 분석과 해당하는 전후 그림을 게시하고 종료 여부를 재확인합니다.
