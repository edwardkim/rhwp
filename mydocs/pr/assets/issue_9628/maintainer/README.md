# 장식 표와 회전 중첩 묶음의 독립 재현

새 HWPX 두 건은 빈 문서에서 작성했다. `tac-decorations.hwpx`는 하나의 저장 글줄에
2×2 인라인 표 두 개와 배경 장식 표 두 개를 놓는다. 후속 문단과 네 표의 줄·문단 소속을
확인한다. `nested-affine-group.hwpx`는 최상위 묶음의 안쪽에 회전 성분이 저장된 묶음을
놓고 사각형·타원을 배치한다. 형제 사각형과 자식 도형의 묶음 계층 및 최상위 상자 안의 위치를
확인한다.

기준은 두 HWPX를 한/글 2020 11.0.0.9172로 한 면씩 인쇄한 Hancom Print PDF다.
96 DPI, 경계 보정 전 2px `silhouette_raw_match_percent`를 각 문서 전 1쪽에서 비교했다.

| 독립 재현본 | 앞선 devel Native | 후보 Native | 앞선 devel fresh WASM | 후보 fresh WASM |
| --- | ---: | ---: | ---: | ---: |
| [장식 표와 두 인라인 표](tac-decorations/candidate-native/review_001.png) | 36.15% | 100.00% | 36.23% | 100.00% |
| [회전 성분이 있는 중첩 묶음](nested-affine-group/candidate-wasm/review_001.png) | 46.26% | 100.00% | 46.35% | 100.00% |

- [장식 표 원본](../../../../../samples/issue9628/tac-decorations.hwpx) · [한/글 Print](../../../../../pdf/issue9628/tac-decorations-2020.pdf) · [Native TSV](tac-decorations/candidate-native/silhouette.tsv) · [WASM TSV](tac-decorations/candidate-wasm/silhouette.tsv)
- [묶음 원본](../../../../../samples/issue9628/nested-affine-group.hwpx) · [한/글 Print](../../../../../pdf/issue9628/nested-affine-group-2020.pdf) · [Native TSV](nested-affine-group/candidate-native/silhouette.tsv) · [WASM TSV](nested-affine-group/candidate-wasm/silhouette.tsv)
