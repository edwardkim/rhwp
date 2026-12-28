# #10981 병합 후 #10987에서 겹치는 경로 검증

기준은 #10981을 포함한 devel `459b81bd16`이고 통합 코드는 `de57376f03`이다. 두 검사가 같은 위치에 추가된 E2E 목록에서 충돌이 발생해 단어 이동과 삭제 뒤 커서 검사 항목을 모두 남겼다.

## 인라인 개체 이동·삭제

#10935의 단어 이동 검사는 본문 첫 위치에서 Ctrl+→로 6에 도달하는지 검사한다. macOS에서 이 키는 줄 끝 8로 갔다. 같은 문서에서 Windows·Linux용 Ctrl과 macOS용 Option으로 각각 단어 경계 6에 도달했다. 이를 재현할 수 있도록 플랫폼을 명시하고 본문과 표 칸의 이동·삭제를 두 키 배치에서 검사한다. Mac의 표 칸에서는 Option+Delete가 행 삭제에 쓰여 단어 삭제는 Ctrl+Delete로 확인한다. 원래의 이동 위치 6, 8, 6, 0과 삭제 후 문자열 검사는 유지한다. 제품의 키 처리는 변경하지 않는다.

[Chrome 비교 결과](chrome-crosscheck.json)의 기본 키 실패 항목은 두 빌드에 기존 검사를 그대로 실행한 기록이다. 일반 키 배치를 명시하면 두 빌드에서 원 검사가 통과한다. 이어서 본문과 표 칸에 그림을 넣어 두 키 배치의 이동·삭제, 이모지 옆 단어 이동을 대조했다. 수정한 저장소 검사도 최종 후보에서 두 키 배치 모두 통과했다.

#10951과의 교차 검사는 본문·표 칸·중첩 칸을 대상으로 했다. 그림을 지웠을 때 기준판은 여섯 조합 모두 커서가 원래 자리에서 벗어났으나 통합본은 삭제 위치 2를 유지했다. 단어 이동과 실행 취소·다시 실행 뒤의 위치도 확인했다. 기존 개체 선택 실행 취소 검사 14개는 두 빌드에서 모두 통과했다. 두 빌드에서 각각 커서 경고 2개가 있었으며 이번 변경에서 새로 관찰된 경고는 없다.

Native에서는 #10907에 포함된 `issue_8701_native_inline_affinity` 세 검사가 모두 통과했다. 인접 개체 사이의 글자·선택 위치, 표만 또는 글과 함께 잘라낼 때의 유실 방지, 본문·중첩 칸의 입력과 한글 조합·삭제 경계를 확인했다. SVG 스냅샷 4건도 기존 기대값 그대로 통과했다.

## 찾아 바꾸기와 두 번의 저장

#10950의 그림 포함 본문·표 칸 예제 24곳과 필드·각주·수식 등 17곳을 한글 2022에서 편집한 기대 문서와 대조했다. 본문 단건·좌표 치환에서는 바꾸지 않은 표 칸을 입력 원본과 비교했다. ‘나나’를 ‘새글자’로 바꾼 직후, 저장해 다시 연 뒤, 한 번 더 저장해 다시 연 뒤에 텍스트와 개체 순서, 필드 끝, 글자별 굵기를 모두 검사했다.

기준판은 HWP와 HWPX에서 모두 바꾸기의 그림 예제 20문단 중 14개, 필드 등 17문단 중 11개가 기대값과 달랐다. 본문 단건·좌표 치환은 각각 7문단이 달랐다. 양쪽 모두 저장 시 내용 손실 보고가 없었으므로 별도로 실제 개체 위치를 검사했다. [8개 조합과 16회 저장 결과](replace-reopen.json)에서 통합본은 세 시점 모두 다른 문단이 0개였다. 표 칸에서 찾기 창으로 한 건씩 바꾸는 동작은 이 결과의 범위 밖이다.

## 조판과 화면

통합 후보의 원본 8종과 보조 3종은 #10981 반영 전후에 Native와 fresh WASM 각각 401쪽의 렌더링 PNG 해시가 모두 같았다. 로컬 글꼴을 허용한 Chrome의 [실제 렌더러 기록](studio/sessions.json)에서도 8종 중 6종은 CanvasKit, 2종은 그림을 누락하지 않도록 Canvas2D로 표시됐다. 후자의 그림 네 곳은 같은 배율의 Canvas2D 지정 화면과 PNG 해시가 같았다.

쪽 경계, 꼬리말 표, 부동 개체, 빈 문단에서 선행 병합의 효과가 보존됐는지 추가로 4종 49쪽을 검사했다. [입력·폰트·실행별 해시](overlap/checks.json)와 [경로별 98행](overlap/pages.tsv)을 대조해 기준판과 통합본의 모든 쪽 PNG가 같음을 확인했다. 인쇄본 대비 raw 실루엣의 최저값은 Native 98.92%, fresh WASM 98.55%였다.

- cover와 tac는 선행 검증의 글꼴 파일 일부가 이 환경과 달라 두 빌드에서 동일한 Mac 글꼴을 사용했다. 선행 환경의 모든 글꼴을 그대로 재현했다는 의미는 아니다.
- blank의 Native는 같은 글꼴 세트를 공급해도 신명조를 자동 선택하면 양쪽 모두 4·5쪽이 86.36%, 75.23%였다. PDF 본문의 실제 글꼴이 Haansoft Batang임을 확인하고 이 문서의 [검증용 글꼴 설정](overlap/blank-native.json)에 한컴바탕을 지정했다. 두 빌드 모두 9쪽 전부 100.00%였다. fresh WASM에서는 별도 선택 없이 9쪽 모두 100.00%였다. 제품의 기본 매핑과 보호 기준은 변경하지 않았다.

| 원 PR | 입력 | 경로 | 쪽 | #10981 반영 devel | 통합본 | 비교 화면 |
|---|---|---|---:|---:|---:|---|
| [#10905](../../archives/pr_10905_review.md) | cover | native | 3 | 98.92% | 98.92% | [대조](overlap/cover-native-3-review.png) · [겹침](overlap/cover-native-3-overlay.png) |
| [#10905](../../archives/pr_10905_review.md) | cover | native | 4 | 100.00% | 100.00% | [대조](overlap/cover-native-4-review.png) · [겹침](overlap/cover-native-4-overlay.png) |
| [#10905](../../archives/pr_10905_review.md) | cover | wasm | 1 | 98.55% | 98.55% | [대조](overlap/cover-wasm-1-review.png) · [겹침](overlap/cover-wasm-1-overlay.png) |
| [#10905](../../archives/pr_10905_review.md) | cover | wasm | 4 | 100.00% | 100.00% | [대조](overlap/cover-wasm-4-review.png) · [겹침](overlap/cover-wasm-4-overlay.png) |
| [#10937](../../archives/pr_10937_review.md) | tac | native | 1 | 99.98% | 99.98% | [대조](overlap/tac-native-1-review.png) · [겹침](overlap/tac-native-1-overlay.png) |
| [#10937](../../archives/pr_10937_review.md) | tac | native | 2 | 100.00% | 100.00% | [대조](overlap/tac-native-2-review.png) · [겹침](overlap/tac-native-2-overlay.png) |
| [#10937](../../archives/pr_10937_review.md) | tac | wasm | 2 | 99.36% | 99.36% | [대조](overlap/tac-wasm-2-review.png) · [겹침](overlap/tac-wasm-2-overlay.png) |
| [#10938](../../archives/pr_10938_review.md) | blank | native | 1 | 100.00% | 100.00% | [대조](overlap/blank-native-1-review.png) · [겹침](overlap/blank-native-1-overlay.png) |
| [#10938](../../archives/pr_10938_review.md) | blank | native | 4 | 100.00% | 100.00% | [대조](overlap/blank-native-4-review.png) · [겹침](overlap/blank-native-4-overlay.png) |
| [#10938](../../archives/pr_10938_review.md) | blank | native | 5 | 100.00% | 100.00% | [대조](overlap/blank-native-5-review.png) · [겹침](overlap/blank-native-5-overlay.png) |
| [#10938](../../archives/pr_10938_review.md) | blank | native | 9 | 100.00% | 100.00% | [대조](overlap/blank-native-9-review.png) · [겹침](overlap/blank-native-9-overlay.png) |
| [#10938](../../archives/pr_10938_review.md) | blank | wasm | 1 | 100.00% | 100.00% | [대조](overlap/blank-wasm-1-review.png) · [겹침](overlap/blank-wasm-1-overlay.png) |
| [#10938](../../archives/pr_10938_review.md) | blank | wasm | 4 | 100.00% | 100.00% | [대조](overlap/blank-wasm-4-review.png) · [겹침](overlap/blank-wasm-4-overlay.png) |
| [#10938](../../archives/pr_10938_review.md) | blank | wasm | 5 | 100.00% | 100.00% | [대조](overlap/blank-wasm-5-review.png) · [겹침](overlap/blank-wasm-5-overlay.png) |
| [#10938](../../archives/pr_10938_review.md) | blank | wasm | 9 | 100.00% | 100.00% | [대조](overlap/blank-wasm-9-review.png) · [겹침](overlap/blank-wasm-9-overlay.png) |
| [#10906](../../archives/pr_10906_review.md) | float | native | 3 | 99.29% | 99.29% | [대조](overlap/float-native-3-review.png) · [겹침](overlap/float-native-3-overlay.png) |
| [#10906](../../archives/pr_10906_review.md) | float | native | 26 | 100.00% | 100.00% | [대조](overlap/float-native-26-review.png) · [겹침](overlap/float-native-26-overlay.png) |
| [#10906](../../archives/pr_10906_review.md) | float | wasm | 3 | 99.28% | 99.28% | [대조](overlap/float-wasm-3-review.png) · [겹침](overlap/float-wasm-3-overlay.png) |
| [#10906](../../archives/pr_10906_review.md) | float | wasm | 26 | 99.98% | 99.98% | [대조](overlap/float-wasm-26-review.png) · [겹침](overlap/float-wasm-26-overlay.png) |
