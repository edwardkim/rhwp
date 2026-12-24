# #8992 표 블록이 없거나 한 줄 전체를 선택한 경우

Issue: #8992

[원 이슈의 한글 2020 실측](https://github.com/edwardkim/rhwp/issues/8992)과 [통합 #10658의 잔여 항목](../pr/assets/issues-oldest-batch19-20261222/8992/analysis.md)을 확인했다. `f34b15c242`는 셀 줄 경계와 Studio 선택을 동기화했고 `11196821cf`는 대기 글자 모양 및 세로 이동을 보완했다. 기존 원장 `p3-action-table-tail`은 선택한 뒤 확장, `p3-action-table-cell`은 단일 칸에서 줄 삭제를 검증한다.

통합 후보 `64b8a95918`의 WASM과 `npm/hwpctrl-ocx`에서 `samples/paper-square-table-tac-host.hwpx`의 첫 칸을 선택하고 결과 콜백과 저장 바이트를 기록했다. 블록이 없을 때 `TableCellBlockExtend`가 true를 반환하며 캐럿을 8에서 0으로 바꿨다. `TableCellBlockRow` 뒤 `TableSubtractRow`도 true를 반환하며 실제 문서에서 줄을 삭제했다. `TableCellBlockExtendAbs`는 true, 블록 없는 `TableResizeCellRight`는 false로 원문과 일치했다. `MovePageBegin/End/Up/Down`은 여전히 false다.

## 검증 계획

일반 확장은 기존 칸 블록이 있을 때만 허용한다. 줄 블록을 명시적으로 선택한 뒤의 `TableSubtractRow`는 문서를 수정하지 않고 실패를 돌려준다. 한 칸 선택, 절대 확장, 반복 확장, 단일 칸에서의 삭제와 기존 세로 병합은 별도로 확인한다. 셀 이동과 자동 번호 등 남은 동작은 동일한 원본과 오라클이 확인되는 범위에서 검증한다.
