# PR #10158 재검토

- [원 PR #10158](https://github.com/edwardkim/rhwp/pull/10158), 연결 이슈 [#9747](https://github.com/edwardkim/rhwp/issues/9747). 기존 리뷰어는 `edwardkim`이다.
- 이전 제출 커밋 `6df79cb521`에서는 수식 직후에 새 번호가 글자 뒤에 들어갔고 셀 끝의 유효한 캐럿을 거부했다. [보완 요청](https://github.com/edwardkim/rhwp/pull/10158#issuecomment-7582083284)에 대해 기여자가 [재현과 결과](https://github.com/edwardkim/rhwp/pull/10158#issuecomment-7607656342)를 남겼다.
- 새 제출 커밋은 `3c586b2252c4a45e2d7d8f61357035b38118bba9`이다. [Full CI](https://github.com/edwardkim/rhwp/actions/runs/48697980720)와 CodeQL, Canvas visual diff, Adapter, Proptest가 성공했다. `devel` `407c10cf24e1c5c27d73860335f50e43fb9307c3`에 원 커밋을 병합하는 시뮬레이션이 통과했다.

## 보완 확인

`insert_new_number_by_path_native`가 수식을 한 칸으로 세는 캐럿 위치를 텍스트 삽입 위치와 컨트롤 순서로 변환한다. 같은 텍스트 위치에 붙은 인라인 개체가 있으면 논리 캐럿의 바로 다음 개체를 확인한다. 단 나누기는 기존 셀 문단 분할 경로를 사용한 뒤 분할된 뒤쪽 문단에 단 나누기 속성을 기록한다.

공용 로컬 검증 트리 `d1f78198273b29c3d86083965a222e1a51dbcf97`의 Native 집중 회귀 9건과 Studio 명령·대화상자 경로 검사 3건이 통과했다. Rust 실행은 저장소의 공개 글꼴 5개만 노출했다. 전체 회귀와 Native Skia 전체 묶음은 두 원 커밋의 Full CI와 최신 `devel` 병합 상태를 확인하고 원격 결과를 사용했다.

| 첫 셀 입력 | 캐럿 | HWP·HWPX 두 번째 저장본의 순서 |
| --- | ---: | --- |
| `수식 → n11` | 0 | 새 번호 5 → 수식 → n11 |
| `수식 → n11` | 1 | 수식 → 새 번호 5 → n11 |
| `수식 → n11` | 4 | 수식 → n11 → 새 번호 5 |
| `n11` | 1 | n → 새 번호 5 → 11 |
| `n11`에서 단 나누기 | 1 | 첫 셀 문단은 n, 다음 셀 문단은 11 |

집중 검사에서 이 경계의 본문·다른 셀 보존과 중첩 표를 확인했다. 표의 결과는 기여자가 넣은 한컴 2022 저장본 및 재현 입력과 대조했다. 편집에 쓰는 API 두 개의 변경이며 기존 문서를 읽거나 그리는 코드 경로에는 변경이 없다.

## 기준 인쇄

일반 표의 두 한컴 2022 저장본을 한컴 2020 `11.0.0.9172`로 인쇄했다. `pdf_print_method=0` 및 `pdf_output_mode=hancom2020_pdf_driver_one_up`을 확인했다. Native에서 실제 편집하고 두 번 저장한 HWPX를 96dpi 인쇄 프로필로 출력한 결과, 단 나누기와 새 번호 표본은 각각 1쪽이며 양쪽 raw 실루엣 일치율은 100.00%였다.

## 최신 devel 검증

`postmelee`가 #10194를 병합했고, #10184·#10193도 들어왔다. 최신 `devel` `af9bb75266a29ad1ff25df6cedf2931533035d56`에 #10158만 합친 검증 커밋은 `18bd13d173af16c28e41bf1dff0ba726ca16e788`, 트리는 `685436340086bde4404d2a3fee851ff425376fc9`다.

최신 트리에서 표 셀 새 번호·단 나누기 9건, 배경 그림 10건, 미주·수식 캐시 2건, 인쇄 조형 5건을 통과했다. 새 번호와 단 나누기 HWPX를 각각 두 번 저장하고 같은 한컴 2020 PDF와 재비교했다. Native는 둘 다 전 1쪽 100.00%다.

최신 트리의 최적화 WASM(`bd6bc241452663d987d54311d3d4e19251527076604146c08ef4a0065f28393a`)에서 브라우저 편집 9개를 실행하고 각 결과를 HWP·HWPX로 두 번 저장해 재열었다. 일반 표, 중첩 표, 수식 앞·뒤와 문단 끝의 컨트롤 순서를 확인했다. 새로 병합된 #10194의 배경 PNG를 넣은 셀에서 새 번호를 삽입한 뒤 두 저장 형식의 배경 이미지 바이트가 원본과 일치했다. 두 일반 표 편집본의 브라우저 Print 비교는 각 1쪽 100.00%다. 행정업무운영 편람 HWPX의 Native 보호 검사는 383쪽을 통과했으며 최저 99.97%다.

실제 Studio에서 파일 선택 경로로 재현본을 열고 새 번호는 `쪽 → 새 번호로 시작`, 중첩 셀 단 나누기는 `Ctrl+Shift+Enter`로 실행했다. 새 번호 HWPX는 `수식 → 새 번호 5 → n11`, 단 나누기 HWPX는 첫 문단의 수식과 두 번째 문단의 `columnBreak="1"` 및 `n11`을 보존했다. 단 나누기 뒤 캐럿은 중첩 셀의 두 번째 문단 처음으로 갔다. Chrome이 초기화에서 받은 WASM의 SHA-256을 빌드 파일과 대조했다.

수식 앞 논리 위치 0은 API로 넘겨 저장 순서를 확인했다. 마우스 좌표 격자 대조에서는 수식 왼쪽에서 검토 전 로컬 WASM과 초기 후보 WASM이 모두 위치 1을 반환했다. 이 관측은 원 PR이 추가한 새 번호 명령을 호출하기 전에 얻었다. 일반 Studio에서 수식 오른쪽을 클릭하고 Home으로 위치 0으로 이동한 뒤 같은 메뉴를 실행하니 새 번호가 수식 앞에 저장됐다.

## 판정

승인 가능. 원 제출 커밋의 필수 CI와 최신 devel 병합 시뮬레이션이 통과했고 기여자가 대응한 수식 뒤 편집이 Studio와 양쪽 저장 형식에서 확인됐다. 작업지시자 승인 뒤 원 커밋과 최신 devel을 재확인하고 승인 리뷰와 일반 병합을 완료했다.


## 병합과 증적

2026-12-11 KST에 [승인 리뷰](https://github.com/edwardkim/rhwp/pull/10158#pullrequestreview-6297372011)를 게시하고 [병합 커밋](https://github.com/edwardkim/rhwp/commit/b1a0459026f1e5e386f1948e5b97a41c05dec2e4)을 확인했다. 병합 트리는 위 최종 검증 트리와 같으며 [#9747](https://github.com/edwardkim/rhwp/issues/9747)은 완료로 종료됐다.

- [쪽별 측정](../assets/pr10158/print-metrics.tsv)
- 새 번호의 [한컴 2020 Print](../assets/pr10158/new-number-2020.pdf), [Native 비교](../assets/pr10158/new-number-native.png), [WASM 비교](../assets/pr10158/new-number-wasm.png)
- 단 나누기의 [한컴 2020 Print](../assets/pr10158/column-break-2020.pdf), [Native 비교](../assets/pr10158/column-break-native.png), [WASM 비교](../assets/pr10158/column-break-wasm.png)
