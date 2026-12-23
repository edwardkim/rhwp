# 차트 종류 변환 제출 전 기준판과의 대조

Issue: #10687

2026-12-23 · [결과 보고](../report/task_m100_10687_report.md) · [이전 측정 조건](task_m100_10687_stage7.md) · [초기 한컴 대조](task_m100_10687_stage1.md)

## 검증한 소스

| 대상 | Git 커밋 | 확인 범위 |
| --- | --- | --- |
| 비교용 엔진 | `2a523a47a54ff102bc9f0ea3864b661ebbb66dc8` | 별도 깨끗한 작업 트리에서 `scripts/review_base_tools.py`로 Native Skia와 웹용 최적화 WASM 빌드 |
| Studio 기준 | `aea2a7b2d66c961f13a086f8d7eb37b398a0e440` | #10711의 변경은 Studio와 문서뿐이다. 위 기준판과 Rust 소스·빌드 입력·시각 검사 도구·정본·공급 매니페스트가 같다. |
| 후보 엔진 | `518532e2cafef58bf5a94076751f0705c9121f6c` | 이후 후보의 Rust 제품과 렌더링 입력에 변경이 없다. [저장·인쇄](task_m100_10687_stage5.md)와 [보호 검사](task_m100_10687_stage7.md)에 쓴 바이너리, 출력 PNG와 원본 TSV를 해시로 재확인했다. |
| Studio 후보 | `7b3888cbef7bf3535f95df1a611ccb262f273b7a` | #10690의 손상된 글꼴 처리, #10706의 Studio 편집 및 언어 전환, #10711의 대화상자 재생성 반영 후 재검증했다. |
| 제출 기준 | `0d63fd44d16d7977f59ab03b18a85774f50af4d9` | #10714는 CI의 빌드 재사용과 검증 정책을 변경했다. 위 Studio 기준과 제품·입력·인쇄본·Visual Sweep 경로가 같다. |
| 제출 전 병합 | `61afe4dcf266a0a9d81f06f147b0811a480994cd` | 기준판 변경을 병합하고 아래 검사를 다시 실행했다. |

| 빌드 | Native Skia SHA-256 | 브라우저 WASM SHA-256 |
| --- | --- | --- |
| 기준 | `9714db6a27a65880f207f2c46f44e2e91a03bbce96ce63891184a27093754a87` | `8df0034bcdd251f54092e5e385d9226691ea774bba5f8a6665109057ec230e08` |
| 후보 | `712dc96f60e30ec9ad8cd0b421927f7e89fe3736d81fd2e3676dca7b178a6099` | `3b69857b65c00133f6dd976492eda4a5f647d644ee4bd835e7095ddbe644fa0a` |

## 차트의 표시 판정

[직접 편집·저장한 12개 파일](assets/issue10687/submission/inputs/)은 [한컴 재인쇄 표](assets/issue10687/hancom-roundtrip.tsv)의 `candidate` 행과 같은 파일이다. [원본 10개](assets/issue10687/original-print.tsv)와 함께 기준과 후보 각각 `scripts/visual_sweep.py --silhouette-only --compat 2022 --dpi 96`으로 양쪽 엔진의 모든 쪽을 비교했다. 인쇄본은 Windows 한컴오피스 2020에서 만들었다.

[파일별 세 가지 비교](assets/issue10687/submission/chart-check.tsv)에서 `devel_same_file`은 변환을 마친 동일 파일을 기준판으로 연 결과이고, `devel_target`은 원래부터 목표 종류인 같은 형식의 표본을 기준판으로 연 결과다.

- 원본 10개와 두 막대 방향으로 변환한 8개는 두 빌드의 점수와 PNG가 같다.
- 꺾은선으로 변환한 4개에서는 기준판이 [계열별 표식 없음](task_m100_10687_stage3.md)을 무시해 그래프에 12개, 범례에 3개를 더 그린다. 이를 바로잡으면 동일 파일의 점수는 Native 97.90% → 97.85%, WASM 98.07% → 97.99%다. 유효한 표식의 존재 여부는 한컴 인쇄와 원본을 확대해 판정했다.
- [차이 픽셀 집계](assets/issue10687/submission/marker-delta.tsv)는 동일 파일의 SVG에서 해당 표식 15개의 경로를 빼고 태그 사이 공백을 정규화하면 후보와 같은지 확인한 결과다. 각 표식의 경로 좌표에 선과 가장자리의 1px를 더해 정수 외곽으로 넓힌 뒤 PNG의 RGB 차이를 집계했다. 각 변환본의 Native 508픽셀과 WASM 542픽셀이 15개 표식 영역 안에서만 달라졌다. 영역 밖의 차이는 0픽셀이다.
- 변환한 12개 모두 **목표 종류 원본과 점수·PNG가 같다.** 일반 꺾은선의 축 레이블과 그래프 폭, 표식이 있는 대조군의 점 크기에는 기존 차이가 있다. 표식이 있는 꺾은선의 최저는 Native 96.70%, WASM 96.89%다. 작업지시자는 이번 제출에 한해 같은 원본과 일치한 표시 차이를 수용했다.

[기준·후보와 한컴 인쇄의 나란히 보기 및 겹쳐 보기](assets/issue10687/submission/images/) · [확대 비교](assets/issue10687/bar-line.png) · [표식 유지 대조군](assets/issue10687/markers-original.png) · [SVG 40건](assets/issue10687/svg-control.tsv)

## 보호 문서 전쪽 대조

[입력·인쇄본과 공급 순서](../verification/protected-font-supply/manifest.json), [공급 파일 대조](assets/issue10687/supply-delta.tsv), [현재 정본](../pr/assets/visual-protected-baseline/final.tsv)을 확인했다. 농업직업교육 보고서의 52번째 `MG.TTF`는 두 빌드 모두 `MunhwaGothicStd-Regular.otf`로 대조했다. 정본이나 전역 글꼴 목록은 수정하지 않았다.

| 대상 | Native 기존 하한 미달 | WASM 기존 하한 미달 | 새 하락·누락 |
| --- | ---: | ---: | ---: |
| 지정·허용 글꼴 23종 | 216 / 2,023 | 19 / 2,023 | 0 |
| 대체 글꼴을 쓴 농업직업교육 보고서 | 215 / 609 | 191 / 609 | 0 |
| 합계 | 431 / 2,632 | 210 / 2,632 | 0 |

[빌드별 대조표](assets/issue10687/submission/page-check.tsv)에서 모든 쪽의 실루엣 원점수 표시값, 렌더링 PNG, 독립 PDF를 래스터화한 PNG의 SHA-256이 각각 같다. 각 목록 해시는 쪽 번호 오름차순으로 PNG의 SHA-256 원시 32바이트를 이어 붙여 다시 SHA-256을 계산했다. [쪽별 원점수·하한·해시](assets/issue10687/protected-pages.tsv)는 두 빌드에 공통이다. 미달 641행과 보고서의 대체 글꼴에 대한 수용 범위는 두 빌드 간 동일성이 확인된 이번 제출에 한정한다.

- 행정업무운영 편람 HWP와 HWPX는 각 383쪽 모두 하한 충족. 두 형식 모두 130쪽이 최저로 Native 99.97%, WASM 99.96%다.
- `scripts/visual_sweep_contributor.py`도 후보에 따로 실행했다. 라틴 본문·좁은 셀·그림 자르기·그룹 도형 네 문서에서 Native·WASM 8건 모두 `passed`이며 공식 표시값 100.00%다. 그림 자르기의 반올림 전 수치는 99.99756%다. [대표 비교 그림](assets/issue10687/submission/common/)과 정본 검사에 포함된 같은 입력의 TSV 8개를 대조했다.
- [원본 파일별 SHA-256과 크기](assets/issue10687/submission/resources.tsv)에서 TSV 경로는 [증적 폴더](assets/issue10687/) 기준이다. 기준과 후보 파일의 바이트가 동일하면 하나의 파일을 양쪽에 연결했다.

## Studio 통합 후 동작

타입 검사 두 가지, `npm test` 3,057건(실패·건너뜀 0), `npm run build`, E2E 파일 248개와 목록 대조를 통과했다. Chrome에서 아래 14개 시나리오를 실행했다. WASM 응답을 기록한 12건에서 모두 후보 해시가 일치했다. 나머지 두 건은 언어 설정 및 전체 UI의 표시 언어 검사다.

- [한국어](assets/issue10687/studio-merged-ko.png)와 [영어](assets/issue10687/submission/images/studio-10711-en.png)에서 차트 종류 선택, 값 동시 변경, 취소, 실행 취소·다시 실행, 외부 변경 감지와 미지원 상태를 확인했다. 각 언어의 [반복 저장 48건](assets/issue10687/wasm-roundtrip.tsv)도 같은 결과였다. 이전 영어 화면과 다른 영역은 상태 표시줄의 문서 이름이다.
- 같은 문서를 닫지 않고 메뉴에서 한국어 → 영어 → 한국어로 바꿨다. 매번 차트 창을 다시 열어 세 항목이 모두 번역됐는지 확인하고 꺾은선으로 변환했다. 실행 취소 후 종류·계열·범주·값이 복원됐다.
- 기존 차트 구조 편집, 언어 설정, 메뉴·패널 언어 전환, 손상된 글꼴이 있는 문서 열기, 셀 블록 단축키, 긴 선택 영역, 쪽 테두리와 배경, 일반 텍스트 붙여넣기 취소, 도구 모음 클립보드 동작을 확인했다.

## 2026-12-24 제출 직전 확인

[#10714](https://github.com/edwardkim/rhwp/pull/10714)에서 반영한 9개 파일은 CI 워크플로 2개, 문서 2개, CI·증적 스크립트와 검사 5개다. 이 작업에서 사용한 Rust 소스, Studio, 잠금 파일, 로컬 빌드와 전쪽 Visual Sweep 실행 경로, 측정 입력은 바뀌지 않았다. CI에서 캐시가 적중할지는 별도 실행에서 확인할 사항이다.

- Python의 CI 제품 캐시 10건, 배포 WASM 9건, Render Diff 20건, 영향 정책 16건 및 워크플로 87건 등 총 142건 통과.
- Node CI 영향과 Frontend 관련 검사 221건 통과. 첫 실행에서 `scripts/frontend-metrics`와 `rhwp-vscode`의 의존성이 없어 3건이 실행되지 못했다. 두 폴더에서 각각 `npm ci --ignore-scripts --no-audit --no-fund --prefer-offline`으로 잠금 파일을 적용한 뒤 같은 검사를 다시 실행해 실패·건너뜀 0건을 확인했다.
