# 이슈 #8153: 평행 도형 그림자의 공통 배치와 paint 보정

- 작업 브랜치: `task/8153-handbook-raw100`
- 선행 코드: `220c70a677781902282d5b5b36f259a5987d3b70`
- 원본: 기존 편람 HWP/HWPX와 각 383쪽의 독립 한컴 2024 Print PDF를 유지한다.
- 완료 목표: #8153의 전쪽 Native/fresh WASM raw 100%·정확한 미대응 0과 중요 경계 회귀를
  그대로 유지한다. 이 단계는 205쪽 그림자 결함의 보정이며 전체 목표 완료가 아니다.

## 선행 근거와 원인

공식 OWPML 모델의 `SHADOWTYPE`은 평행 네 방향을 `PARELLEL_LEFTTOP`부터
`PARELLEL_RIGHTBOTTOM`으로 구분한다. signed offset은 별도 필드다.
[고정한 공식 enum 정의](https://github.com/hancom-io/hwpx-owpml-model/blob/1453388472c703a4b299a0834f425cdac16644b9/OWPML/Class/enumdef.h#L374)와
[공식 도형 그림자 속성](https://github.com/hancom-io/hwpx-owpml-model/blob/1453388472c703a4b299a0834f425cdac16644b9/OWPML/Class/Para/ShadowType.h)을 대조했다.
현대 그림 효과와 글자 그림자는 이 타입과 구분한다.

현재 HWPX parser는 공식 평행 이름을 누락하며 serializer도 다른 이름을 기록한다.
Canvas는 preset을 무시한 raw offset과 임의 blur를 적용하고 Native는 도형 그림자를 생략한다.
parser만 수정하면 잘못된 Canvas 출력을 HWPX에도 추가하므로 공통 paint를 함께 보정한다.

기존 매핑은 `a2c3f81236b7a1c1fefa3c9dcb57fe617be6fc37`에서 추적했다. commit의 Task 번호를
GitHub 이슈 번호로 간주하지 않는다. 해당 매핑과 같은 원본에서 재현되는 결함을 각각 확인했다.

원본 205쪽의 13개 도형은 양쪽 PDF에 같은 오른쪽 아래 그림자가 있다. 별도 진단 입력의
15조건 및 네 방향·signed offset의 방향 반전·절반 크기·내부 글자를 포함한 30조건을 실제
한컴 2024 PrintMethod 0으로 출력했다. 기존 383쪽 PDF를 새 진단 PDF로 교체하지 않았다.
30조건 PDF SHA-256은 `44b8e5e76e26b8cef269e5c92c0b963658f0da5285290662751a598237e22961`이다.
수정 전 Native의 진단 raw는 15조건 89.26777%, 30조건 80.55896%다.
진단 입력은 아직 정식 회귀 fixture가 아니며 양쪽 시각 선행 조건 후 등록 여부를 판단한다.

## 공통 소비 경로

1. HWP/HWPX의 도형 타입·signed offset을 model에서 보존한다. HWPX 이름 매핑은 하나를 공유한다.
2. 독립 개체의 외곽 원점에서 본체 원점을 계산한 뒤 도형과 내부 텍스트의 실제 배치가 함께 소비한다.
   묶음 자식은 renderingInfo가 이미 정한 원점이므로 독립 개체의 원점 정규화를 중복 적용하지 않는다.
3. LayerBuilder가 평행 그림자를 일반 도형 실루엣과 이동 레이어로 내리고 본체의 legacy shadow를
   제거한다. 내부 텍스트·이미지를 그림자 자식으로 복제하지 않는다.
4. Native·Canvas·SVG/PDF의 공통 레이어 재생과 visual bounds가 같은 이동 행렬을 소비한다.
   backend마다 preset 계산이나 blur를 따로 추가하지 않는다.
5. 기울임·원근·확대/축소 계열은 평행 이동으로 대체하지 않는다. 원본 타입의 왕복 보존과 해당
   계열의 실제 재생 지원을 구분한다.

## 검증 계획과 남은 조건

- 수정 전/후 진단 PNG·TSV·문단/텍스트 소속과 동일 PDF의 실제 drawing 경계를 비교한다.
- 양쪽 원본 205쪽의 Native/fresh WASM을 독립 PDF와 직접 대조한다.
- 독립 개체의 네 방향·offset 방향 반전·크기와 그룹 원점의 적용/비적용을 각각 확인한다.
- 같은 문서를 사용하는 기존 검사와 실제 소속·내용 순서 검사를 확인한다. 정식 회귀는 해당 범위의
  Native/fresh WASM 90% 이상과 직접 판독 후 추가하며 완료 페이지의 ±2px 조건도 준수한다.
- 273쪽의 기존 이미지 회귀, 단일 선폭으로 근사한 그림 테두리와 전쪽 raw 100% 미완료는 별개로 남는다.
- 이 문서는 구현 후보의 계획이며, 아래 검증 결과 없이 통과·제출 가능으로 판정하지 않는다.

## 공통 그림자 후보의 Native 검증 결과

코드 `3a014ec710`은 고정 `target/pr-review`, jobs 8로 Native 빌드를 6분 52초,
exit 0으로 마쳤다. 두 원본의 핵심 52쪽과 정상 대조군의 controller도 exit 0이다.

| 범위 | 이전 `220c70a677` | 현재 Native | 정확한 미대응 |
| --- | ---: | ---: | ---: |
| 원본 HWPX 205쪽 | 98.27451% | 99.85153% | 2,818 → 243 |
| 원본 HWP 205쪽 | 98.26925% | 99.84605% | 2,827 → 252 |
| 독립 15조건 | 89.26777% | 100% | 현재 0 |
| 그룹 15조건 | 89.77118% | 100% | 현재 0 |
| 네 방향·작은 글상자 포함 30조건 | 80.55896% | 97.47822% | 현재 3,948 |

52쪽의 source·실제 PNG·PDF raster 해시를 검증했다. 205쪽을 제외한 50쪽은 이전 PNG와
해시가 같아 이미 감사한 정확한 마스크 결과를 재사용했다. 바뀐 두 쪽은 새 마스크를 계산했다.
semantic compact tree와 관측 글꼴 정보는 두 원본 모두 같다. 신규 0.1%p 이상 하락은 없다.
2022/2024 호환 정상 대조군 각 12쪽도 직전 후보와 RGB가 동일하다. 이 대조군의 기존 2020
PDF를 2024 충실도의 증거로 바꾸어 보고하지 않는다. 글꼴 관측 sidecar가 없는 대조군에는
새 관측 기록이 있다고 간주하지 않았다.

원본 205쪽과 세 진단 review PNG를 직접 열었다. 30조건의 미대응은 y=821..841에만 남으며,
작은 글상자 5건의 기존 높이 차이다. 원본을 절반 높이로 만든 진단 입력은 두 저장 글줄과
여백을 유지하고 있어 Print는 본체를 늘린다. Native는 수정 전/후 모두 같은 선언 높이를
사용한다. 이 차이를 없앤 것으로 보고하거나 해당 진단을 완료 fixture로 등록하지 않는다.
원래 입력·PDF·실패 증거는 그대로 보존했다.

205쪽의 남은 243/252픽셀은 연결선 화살촉 주변에 모인다. 독립 Print보다 큰 화살촉이
보이므로 99%대라는 이유로 완료 판정하지 않는다. 같은 코드의 최적화 fresh WASM 빌드와
핵심 52쪽·진단 3쪽은 이후 exit 0으로 완료했다. 독립 15조건·그룹 15조건은 fresh WASM에서
raw 100%이며, 30조건은 97.48586%로 기존 작은 글상자 높이 차이가 남는다.
최종 전쪽 검증·정식 회귀·PR은 미완료다.

## 후속 보정: 연결선이 원본 화살촉 크기를 보존

205쪽의 `connectLine` 16개는 `tailSz="SMALL_SMALL"`이며 parser는 코드 0으로 보존한다.
`drawing_to_line_style`도 원본 크기 비트를 읽지만, 제어점이 있는 Path와 없는 Line을 만드는
두 분기가 다시 크기 4로 덮어썼다. 이 덮어쓰기는 shallow 경계에서 이미 존재하므로 최초
도입 PR이라고 추정하지 않는다.

공통 형상의 원 해결은 이슈 #7688 → 통합 PR #7697의 `21ed64071f` 및 후속 `496e5a0755`다.
[5단계 독립 Print 검증](../../working/archives/task_m100_7688_stage5.md)의 크기 0..8·최소 단위와
공통 `arrow.rs`는 유지한다. 변경은 `원본 headSz/tailSz → drawing_to_line_style → 연결 방향
helper → Line/Path → 공통 arrow path`에서 잘못된 크기 덮어쓰기를 제거하는 것이다.
방향 helper를 두 분기가 함께 소비하고, 문서 ID나 새 픽셀 상수를 추가하지 않는다.

원본 205쪽의 수정 전 PNG와 243/252개 미대응, 독립 Print의 작은 화살촉을 보존했다.
그림자 코드의 fresh WASM 검증이 끝난 뒤 같은 검증 worktree를 후속 코드로 전환했다.
기존 #7688 검사와 연결선 반례의 정식 회귀 검증은 아직 남아 있다.
제출·완료 판정은 후속 코드의 실제 재검증 결과로 한다.

### 연결선 보정의 Native/fresh WASM 결과

코드 `c6fbb92d3b71d5aaac55807ce5758e6926ddc29a`를 고정했다. Native 빌드는 6분 2초,
최적화 fresh WASM 빌드는 약 25분 54초에 각각 exit 0으로 끝났다. 공용 `target/pr-review`,
jobs 8을 사용했고 WASM codegen units는 16이다. 각 backend에서 두 원본의 핵심 26쪽씩을
실제 실행했다. 두 문서 모두 전체 조판 쪽수는 383쪽이며, 아래 점수는 205쪽의 개별 결과다.

| 형식·backend | 그림자 보정 후 raw | 연결선 보정 후 raw | 정확한 미대응 픽셀 |
| --- | ---: | ---: | ---: |
| HWPX Native | 99.85153% | 99.95093% | 243 → 80 |
| HWP Native | 99.84605% | 99.94542% | 252 → 89 |
| HWPX fresh WASM | 99.84745% | 99.94610% | 250 → 88 |
| HWP fresh WASM | 99.84200% | 99.94060% | 259 → 97 |

각 backend의 나머지 50쪽은 직전 코드와 PNG 해시가 같다. Native/fresh WASM 각각의
이전 출력·현재 출력·독립 PDF raster 해시를 감사했으며, 이번 보정으로 하락한 쪽은 없다.
Native 2022/2024 호환 대조군 24쪽도 직전 출력과 RGB가 같다. Native와 WASM 사이에
원래 존재하는 점수 차이를 이번 코드 변경의 하락으로 분류하지 않는다.

현재 Native의 미대응 표시 PNG와 fresh WASM의 205쪽 review를 직접 열어 작은 화살촉을
확인했다. 남은 N/Y 표기 주변의 미대응과 본문 그림 차이까지 해결한 상태는 아니다.
검증 자료는 ignored `output/pr-review/issue8153-handbook-raw100-20261022/`의
`connector-source-size-c6fbb92d3b/{focused-vs-previous-exact,wasm-focused-vs-previous-exact,controls-vs-previous}.json`에 있다.
52쪽의 통과를 최종 전 1,532개 결과의 raw 100%나 페이지별 ±2px 회귀 구축으로 대신하지 않는다.
