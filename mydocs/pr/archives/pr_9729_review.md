# PR #9729 자체 검토 — 공통 보호 검사의 출력 경로

## 판정

코드 `1103ef39a2be13fbe50c00cb483d41c02780069f`의 수정을 승인한다. 코드 head에서 저장소의 전체 CI와 CI Impact Policy가 통과했다. [Build & Test 실행](https://github.com/edwardkim/rhwp/actions/runs/46688187141) · [#9727 재현 및 완료 기준](https://github.com/edwardkim/rhwp/issues/9727)

## 구현 검토

`scripts/visual_sweep_contributor.py`는 출력 위치의 실제 경로와 저장소 `output`의 실제 경로를 비교한다. 결과 보관용 볼륨으로 연결된 정상적인 `output` 아래의 상대 경로와 절대 경로를 수용한다. `output` 아래의 다른 링크가 허용 루트 밖을 가리키거나 절대 경로가 처음부터 밖에 있으면 기존 오류 코드 2로 종료한다. 비교 뒤 실행되는 측정 코드와 96 DPI 실루엣 판정은 기존 구현을 사용한다.

## 검증

- 수정 전 링크로 연결된 정상 루트를 지정한 회귀 검사에서 기대한 0 대신 2를 받았다. 수정 뒤 공통 검사 Python 테스트 10건이 통과했다. 일반 디렉터리, 연결된 루트의 상대·절대 경로, 내부 링크를 통한 이탈과 외부 절대 경로를 확인했다.
- macOS에서 실제 외장 볼륨으로 연결한 `output`을 통해 `scripts/visual_sweep.py --contributor-gate`를 실행했다. 정의된 4개 문서의 Native Skia·fresh WASM 8개 조합이 모두 정본 기준을 충족했다. 라틴 글꼴 대조에는 공식 SHA-256 `35f84328500fc2c3ee0b148aa75de0ed384bf9eee8dee9148c01b0a11a27fe05`을 확인한 `HBATANG.TTF`를 공급했다.
- 변경은 공통 검증 CLI의 경로 판정 한 곳과 기존 Python 회귀 파일에 한정된다.

최종 문서 head의 필수 검사와 병합 가능 상태를 병합 직전에 다시 확인한다.
