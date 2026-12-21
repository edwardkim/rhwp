# #10498 쪽 경계로 나뉜 문단의 인라인 수식 소유 쪽

제보자의 재현 스크립트를 기준 CLI와 저장소 `samples/text-align-2.hwp`에 실행했다. 결과는 3쪽이다. 기준판의 장문은 문단 번호 41로 만들어졌고, 2쪽의 `PartialParagraph`는 줄 0..11, 3쪽의 `PartialParagraph`는 줄 11..12이다. 9개 수식 `Shape`가 모두 3쪽에 등록돼 제보와 같은 소유 쪽 오류를 재현했다.

`pagination.rs`의 인라인 개체 쪽 라우팅과 `typeset/section/controls.rs`의 조판 단계가 수식을 같은 인라인 소유 계약으로 처리하는지 확인한다. 일반 문단·그림·도형, 저장 줄 및 합성 줄의 기존 동작을 보존하면서 실제 앵커 줄 소유 쪽을 공통으로 사용해야 한다. 재현 입력은 한컴 2020 및 2024에서 독립 인쇄했다.

기준: `upstream/devel` `2edbfad2c835dbf6c030ebbe1e11f17b02ae1e60`. 현재 검증 브랜치 `review/integration-20261222-batch15`의 원 PR 적용 head는 `ab98d865872e2602cbb58fa0212fe36231a43fbb`이다.

추가 보정: 동일 원문을 한컴 2024에서 HWPX로 재저장하고 수식 9개의 프레임 크기·기준선과 원 출력의 값을 대조했다. 복합 수식 일부는 편집기의 미측정 추정 프레임(85% 기준선)을 그대로 저장한 상태였다. 한컴 Print는 그 호스트 예약과 수식 내부 표시 원점을 독립적으로 소비한다. 기존 실제 수식 배치에서는 내부 원점에도 호스트 기준선을 다시 적용해 첫 분수와 제곱근 등의 잉크가 아래로 밀렸다. 해당 추정 생산 프레임과 예약 크기 일치, 기준선 정수 반올림 최대 1 HU, 복합 구조라는 근거가 모두 있을 때 내부 자연 원점을 사용한다. 기존 확인된 구조 프레임은 유지한다. 독립 한컴 2024 PDF 기준 Native 전 3쪽 100.00%·98.23%·100.00%다.

한컴 2020 11.0.0.9172와 2024 13.0.0.4225의 재출력 전 3쪽 PDF 래스터는 동일하다. 2022 호환 모드의 2쪽은 97.89%/97.87%(Native/WASM)였다. 수식 8의 적분은 실제 PDF에서 HYhwpEQ U+E05B의 원점 y=865.61px, 본체 e의 원점 y=862.58px, 상한 y=848.83px, 하한 y=874.08px이다. 저장 상자 원점 y=842.04px, 추정 생산 프레임의 큰 연산자 기준선 23.333px와 달리 실제 face 조판의 본체가 y=871.40px로 내려간다. 추정 프레임의 첫 구조가 상·하한을 모두 가진 적분인 경우에 한해 생산 기준선에서 수학 축을 뺀 본체 원점을 사용한다. 기존 저장 프레임의 크기·쪽 소유는 그대로 유지한다. 보정 후 두 호환 모드를 다시 대조한다.

실제 `build_page_render_tree`의 적분 루트는 `Row` 첫 항목의 `SubSup { base: MathSymbol("∫"), ... }`이다. 본체 자연 기준선은 23.333px이고 저장 85% 기준선을 다시 투영한 `layout_box.y`가 +6.027px였음이 확인됐다. 앞선 `BigOp` 판정은 적용되지 않았기 때문에 원점이 그대로였다. 실제 `SubSup` 구조를 식별해 일반 단일식 판정에서도 이 특수 호스트 기준선을 분리한다. 목표 내부 원점은 추정 생산 기준선 - 수학 축 - 본체 기준선인 -3.333px이다.

최종 Native 실제 출력에서 한컴 2020 Print(2022 호환) 전쪽 최저 99.57%, 한컴 2024 Print(2024 호환) 전쪽 최저 99.64%로 개선됐다. 양쪽 모두 3쪽이며 98% 미만은 없다. [한컴 2020 대조 PDF](../../../../../pdf/issue10498/repro_split_eq-2020.pdf) · [한컴 2024 대조 PDF](../../../../../pdf/issue10498/repro_split_eq-2024.pdf). fresh WASM의 동일 입력 전 3쪽 최저는 각각 99.58%, 99.65%이다. 4개 출력 조건 모두 쪽수는 3쪽이고, 98% 미만은 0쪽이다. 2쪽 확대 비교에서 적분 표시 원점과 호스트 줄 소유가 개선됐음을 확인했다.

| 한컴 인쇄 기준 | Native 전쪽 TSV | WASM 전쪽 TSV | 2쪽 확대 비교 |
|---|---|---|---|
| 2020 | [99.57%](split-equation-2020/native/silhouette.tsv) | [99.58%](split-equation-2020/wasm/silhouette.tsv) | [Native](split-equation-2020/native/review/review_002.png) · [WASM](split-equation-2020/wasm/review/review_002.png) |
| 2024 | [99.64%](split-equation-2024/native/silhouette.tsv) | [99.65%](split-equation-2024/wasm/silhouette.tsv) | [Native](split-equation-2024/native/review/review_002.png) · [WASM](split-equation-2024/wasm/review/review_002.png) |

렌더링 소스 `8e4d207f11105b2c8e70abfa6b26bdbe487dd6ae`의 [래스터 해시 기록](review-raster-identity.json)으로 전쪽 수치와 비교 이미지를 연결했다.

전체 회귀에서 기존 시험지 `3-11월_실전_통합_2022.hwp`의 8쪽 왼쪽 단과 오른쪽 단 사이에 분할된 문단 393의 수식 15개가 모두 왼쪽 단 Shape 항목으로 잘못 이동했고, 원본 1723개 대비 실제 출력 1735개가 됐다. `try_identify_inline_controls`의 `line_index`는 각 컨트롤의 실제 위치가 아닌 공통 초기값 0으로 생성하는 값이다. 이를 수식의 원시 제어 슬롯을 저장/재조판 줄 경계에 투영하는 기존 공통 함수로 교체한다. 원본 시험지의 전쪽 수식 집합과 #10498의 9개 수식 소유 쪽을 동시에 검사한다.

보정 소스 `8397026e2cd8947b60c21fa40da54c5d38563b2d`의 focused 회귀 60건 모두 통과했다. 기존 시험지의 21쪽 전체 render tree JSON은 수정 전 최신 devel의 21개 JSON과 바이트 단위로 일치한다. 문제 재현의 2020·2024 Native/fresh WASM 12개 PNG와 4개 TSV도 이전 보정 결과와 바이트 단위로 일치했다. [최종 소유 줄·래스터 확인](../final-routing-identity.json). 따라서 사용자 증적의 최종 점수는 유지된다.
