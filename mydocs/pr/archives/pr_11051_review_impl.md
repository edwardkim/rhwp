# PR #11051 구현 검토

[통합 검토](pr_11051_review.md) · [변경 파일](https://github.com/edwardkim/rhwp/pull/11051/files) · [경로별 검증](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/README.md)

## 편집과 조판 원칙 준수 검토

| 경계 | 구현과 확인 |
|---|---|
| 수식·표 | 개체 높이와 기준선 위 길이를 구분했다. 분수와 표의 높이 관계를 달리해 글줄과 표의 상대 위치를 확인했다. |
| 표 속성 | 글자처럼 취급하는 표의 배치·여백이 바뀌면 실제 줄을 다시 나눈다. 기존판에서 잘못된 줄로 남던 네 경우가 해소됐다. [HWP와 HWPX 재저장 검사](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/edit.json) |
| 칸의 첫 문단 | 배치된 자기 줄의 위끝을 기준으로 표를 놓아 앞 간격을 반영한다. 자기 줄을 찾을 수 없는 조각은 기존 계산을 유지한다. |
| 그림과 순서도 | WMF 저장 상태 복원과 제외 클립, 무늬 브러시를 구분했다. 안전진단 42~44쪽에서 상자와 연결선을 확인했다. |
| 쪽 나눔 | 쪽 중간의 저장 줄 되감기와 실제 쪽 경계를 구분했다. 첫 조각의 저장 높이만으로 전체 표의 배치를 승인하지 않는다. 그림이 차지하는 줄과 다음 쪽 첫 줄을 나눠 배치한다. |
| 넘침 기준 | 로고 글상자는 한컴 인쇄본도 본문 경계 아래에 놓인다. 주거 보고서 15·89·92쪽의 기존 넘침을 포함한 새 견본의 기록과 [전후 진단](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/anomalies.tsv)을 확인했다. 보호 문서 하한은 유지했다. |
| 남은 차이 | 차례의 끝 번호와 수식 끝 공백 위치에는 잔차가 있다. [픽셀 차이](https://github.com/edwardkim/rhwp/blob/8cf0aea6dc965f1263249a4dbb7adf6033e1657d/mydocs/pr/assets/integration_11005_11034_20261228/rgb.tsv)에서 원 PR과 판정값이 같은 경우도 픽셀 동일 여부를 별도로 확인했다. |

## 의존성과 워크플로

Studio와 확장은 Vite 8.4.6으로 빌드했다. Studio에서 SDK 1.25.0과 hashes 2.5.1의 잠금 정보가 함께 설치된다. 14개 워크플로에서 액션 40곳의 고정 버전만 달라졌다. 트리거와 권한은 유지됐다. 워크플로 관련 Python 382건과 Node 233건이 통과했다.
