# 보호 기준 갱신 뒤 공통 검증 해시 동기화

PR #10464의 최초 head `baf226aef3e4873bce93ef4d33c8b828791217ed`에서 최종 정본 `final.tsv` 및 매니페스트의 SHA-256을 갱신한 뒤, [Lint 검사](https://github.com/edwardkim/rhwp/actions/runs/50013335377/job/154168519959)의 Visual Sweep Python 계약 288개 중 4개 실패와 13개 오류가 발생했다.

실제 TSV와 매니페스트의 SHA-256은 모두 `b3cfdc48ed85807be92a44301be516611c144e0dcfbcbbdb38a4a92e62de20b3`였다. `scripts/visual_sweep_handbook.py` 및 `scripts/data/contributor_visual_gate.json`에 동일하게 고정했던 이전 TSV 해시 `e9996c777f1d21726fa80a527968aa73d630ed4dcf877f034e9193463ec1d9e2`가 남아 있었다. 이 참조를 동기화했고 입력·기준 PDF·판정 로직·보호값은 동일하게 보존했다.

`python -m unittest discover -s scripts/tests -p 'test_visual_sweep*.py'`를 Mac venv에서 실행했다. 288개, 15.021초, 전체 `OK`. 시각 검증 거버넌스에도 이 참조 동기화와 제출 전 동일 검사를 추가했다. 이미 검증한 렌더러 코드와 fresh WASM/Native 출력은 이 수정의 영향을 받지 않으므로 기존 5,264행 증적을 적용한다.
