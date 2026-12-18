# PR #10491 검토 — 장기 미해결 이슈 4건 현재 해결 확인

**승인**

최신 devel `d425b567b0326003fe6d78a168202b15476b395a`에 대한 기재 범위의 현행 제품 재검증이다. 검증 결과만 보존한다.

- [#7090](https://github.com/edwardkim/rhwp/issues/7090) — 동일 두 원본 4쪽의 표 사이 간격 7.5px 두 곳. 기존 한컴 2020 Print HWPX Native/fresh WASM 100.00%. HWP 신규 인쇄는 전처리 표식으로 정본 등록에서 제외했고, HWP 진단과 HWPX 정본 4쪽 raster 동일 및 Native raw 완전 일치로 교차형식 경계를 확인했다. [증적](../assets/issue7090-20261218-recheck/README.md).
- [#7147](https://github.com/edwardkim/rhwp/issues/7147) — 315쪽 원본의 주장 94·95쪽 Native/fresh WASM 100.00%, 기존 원본 행 높이와 본문행 소속 회귀 통과. [증적](../assets/issue7147-20261218-recheck/README.md).
- [#7176](https://github.com/edwardkim/rhwp/issues/7176) — 같은 302쪽 원본의 42·43·89·90쪽 Native/fresh WASM 100.00%. [증적](../assets/issue7176-20261218-recheck/README.md).
- [#7202](https://github.com/edwardkim/rhwp/issues/7202) — 81쪽 Native 98.94%, fresh WASM 98.95%. 실제 중첩 셀 13→14pt 수정 전후 끝의 의견과 원래 텍스트 보존 및 82쪽 유지. [증적](../assets/issue7202-20261218-recheck/README.md).

기존 원본 및 독립 데스크톱 한컴 Print에 대한 주장 쪽 단위의 재확인이다. 제품 및 테스트 코드가 변경되지 않았다. 이전 전체 회귀와 보호문서는 #10487 코드 head의 검사이며 이 PR의 새 실행 결과로 표기하지 않는다. 새 인쇄의 정본 조건이 충족되지 않은 다른 세 이슈는 현재 검토 범위에서 별도 유지 중이다.

## GitHub CI

기록 head `5ccd7d96a6a6acdee2993ac79298bc9ab310d35a`의 [CI](https://github.com/edwardkim/rhwp/actions/runs/50191844268), [CodeQL](https://github.com/edwardkim/rhwp/actions/runs/50191844527), [Adapter](https://github.com/edwardkim/rhwp/actions/runs/50191844400), [Proptest](https://github.com/edwardkim/rhwp/actions/runs/50191844385), [Print receipt index](https://github.com/edwardkim/rhwp/actions/runs/50191843991), [CI Impact Policy](https://github.com/edwardkim/rhwp/actions/runs/50191976760) 성공. 최종 기록 head 검사 후 병합한다.
