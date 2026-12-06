# PR #9728 자체 리뷰 — 독립 한컴 Print 41건 통합

## 최종 판정

**승인.** 코드 head `ea33e0ddadb0e32c50f1ecbfe27f92b08aca3d7f`의 [Build & Test](https://github.com/edwardkim/rhwp/actions/runs/46687891272/job/142811689631)가 통과했다. 원본 바이트와 인쇄 결과의 관계를 자료별로 확인했다. 문서 전용 후속 head의 필수 검사와 병합 가능 상태는 병합 직전에 다시 확인한다.

## 원 PR과 검토 범위

| 이슈 | 원 PR 및 코드 검사 | 보존된 원본 커밋 | 문서 | PDF 쪽 |
| --- | --- | --- | ---: | ---: |
| #9711 | [#9713](https://github.com/edwardkim/rhwp/pull/9713) · [검사](https://github.com/edwardkim/rhwp/actions/runs/46675813306/job/142765970099) | `83e0246d988042ab96bf5d17657b4e9243013f37` | 5 | 33 |
| #9721 | [#9722](https://github.com/edwardkim/rhwp/pull/9722) · [검사](https://github.com/edwardkim/rhwp/actions/runs/46677328225/job/142771516038) | `2d160497fc6215f9dfee54de20d0300923b148d8` | 12 | 23 |
| #9724 | [#9725](https://github.com/edwardkim/rhwp/pull/9725) · [검사](https://github.com/edwardkim/rhwp/actions/runs/46682129397/job/142787520870) | `a044823571686d2787c373b0bab0abf19412dbcd` | 24 | 56 |

각 원본 head와 코드 검증 기준 `d967276026fa50b2a028ed9cd09baa626d72df61`이 통합 head의 조상이다. 새 인쇄 자료의 Git 변경은 기존 색인 1개, 영수증 3개 및 PDF 41개이다. 기존 원본을 그대로 사용한다.

## 인쇄 증거와 로컬 검증

- 입력과 PDF의 실제 바이트를 SHA-256으로 대조하고 PDFium으로 112쪽을 읽었다. 원본 경로와 서비스 작업 ID는 각각 41개가 고유하다. 발급·다운로드 기록의 작업 ID·제품 빌드·크기·쪽수·인쇄 방식이 일치했다. 세 원장의 모든 작업은 전처리 없음, 인쇄 방법 0 및 제품별 한컴 PDF 드라이버 1-up이었다. [5건 영수증](../assets/issue9711-print/receipts.json) · [12건 영수증](../assets/issue9721-print/receipts.json) · [24건 영수증](../assets/issue9724-print/receipts.json)
- 공식 색인 검증기가 기존 15개 원장·213행과 새 3개 원장·41행을 읽었다. 기존 항목의 경로·형식·해시는 그대로였다. `audit_print_pairs.audit`의 세 원장 판정은 각각 검증 5건·12건·24건이었다.
- `python3 -m unittest discover -s tools/oracle_public` 143건, `python3 tools/test_oracle_pdf_selection.py` 18건, `git diff --check`가 통과했다. 통합 코드 제출 전 당시 리뷰어 미지정 열린 PR과 개별 병합 트리를 생성했다. 이후 #9726을 반영한 `9bda84b8`에도 통합 코드가 깨끗하게 병합된다.
- 고정 인벤토리 `2f4f60fb`의 경로·원본 blob이 일치하는 추가 자료는 40건·111쪽이다. 대시보드 실제 수집기는 기존 453건에서 493건을 반환하고 같은 입력의 두 번째 실행에서 동일한 스냅샷을 반환했다. 이후 추가된 `tests/fixtures/shape_line_fill_alpha/old_rhwp_transparent_fill.hwpx`는 별도 인벤토리에 속한다.

## 조판 원칙 및 시각 검증 적용 범위

제품 코드, 글꼴 공급, 조판 및 렌더링 회귀 기준의 변경은 없다. 이 PR의 검증 범위는 기존 원본과 독립 인쇄 자료의 식별 및 무결성이다. 엔진별 충실도와 양쪽 전쪽 실측은 각 엔진의 공개 실행에서 집계한다.
