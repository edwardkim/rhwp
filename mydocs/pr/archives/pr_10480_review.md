# PR #10480 검토 — 쪽 영역 제한 그림의 저장 띠 원점

## 최종 판정

**승인**

- [#6805](https://github.com/edwardkim/rhwp/issues/6805)의 음수 세로 오프셋 자리차지 그림이 본문을 가리고 실제 다음 쪽을 비워 버리는 문제를 재현했다. 실제 paint가 사용하는 유효 오프셋을 저장 띠 원점에도 적용해 문단과 그림의 쪽 소속을 복원했다.
- 기준 `d8c0d4b56acca2ca310b363d75f668a700c60f41`, 검증 code head `c2ca928ceac96e69b2be276a08c3042f7f4f47e5`. #10474 리베이스 이후 Rust 렌더러 입력 동일성을 확인했다.
- 공개 HWPX와 독립 한컴 2020 `Hancom PDF` Print 6쪽을 대조했다. Native 1·2쪽 28.73%·19.59% → 100.00%·100.00%, fresh WASM 28.85%·19.95% → 100.00%·100.00%. 전쪽 최저 99.96%로 양측 모두 6쪽이다. 완료 쪽의 독립 PDF 좌표 ±1px 회귀를 추가했다.
- 새 입력의 기존 비가시 줄 상자 진단 두 건은 기준판과 후보의 페이지·노드·좌표가 동일하다. 실제 Print 글자가 용지 안에 존재하는 것과 4쪽 99.96%를 확인하고 신규 fixture 원장에 등록했다. 기존 원장 수치는 유지했다.
- 최소 글꼴 환경 전체 nextest 15,445 PASS, 0 FAIL, 46 skip. 새 입력 보안 검사 통과. Native Skia 라이브러리 및 CI 통합 모듈 21개 4,257 PASS, 0 FAIL, 12 ignored. Native/WASM Clippy, fmt, workspace build/Clippy, suite manifest와 문서 링크 검사 통과.
- 보호문서 Native 및 fresh WASM 24종씩 총 5,264쪽의 공식 표시값 전부 동일. 기여자 공통 보호 8/8 통과. 편람 HWPX 383쪽 Native 검증 포함.
- [전쪽 TSV 및 대표 증적](../assets/issue6805/README.md) · [최종 로컬 검증](../assets/issue6805/validation.json) · [보호 비교](../assets/issue6805/protected/comparison.json) · [결과 보고](../../report/task_m100_6805_report.md).

## Code head CI

[CI](https://github.com/edwardkim/rhwp/actions/runs/50109759140) · [Canvas visual diff](https://github.com/edwardkim/rhwp/actions/runs/50109758863) · [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50109758949) · [Adapter inter-diff](https://github.com/edwardkim/rhwp/actions/runs/50109758911) · [Proptest roundtrip](https://github.com/edwardkim/rhwp/actions/runs/50109758923) · [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50109759036) · [최종 CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50115621505) 성공. 초기 Controller의 startup_failure 이후 최종 필수 aggregate는 SUCCESS이며 동일 code head가 MERGEABLE / CLEAN으로 확인됐다.

CI 실행 정의 변경이 없어 검토 문서와 오늘할일을 같은 PR의 trailing commit에 반영한다. 최종 head 검사와 병합을 확인한 뒤 #6805를 종료한다.
