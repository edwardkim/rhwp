# #7195 기존 ignored 5건 추적

2026-12-18 KST, 배치 2 고정 최신 devel 4929585ada 및 동일 정적 조판 코드의 후보 조사.

| 원 계약 | 최신 조사 | 처리 범위 |
| --- | --- | --- |
| #552 p2 지문 박스 상단 간격 | 2020 Hancom PDF `exam-01-21_언어_기출_편집가능본-hwp-print-2020.pdf`에서 글자 bbox 아래 168.887985pt, 박스 top 175.362976pt → 8.63332px. 실제 Native/WASM 모두 y233.7−209.8−14.7=9.2px. 원래 `>=6px`도 충족. p2 전체 Native 99.90%, 단일 프로그램 명시 WASM99.80%. | 기존 시험지가 제외된 f9a8acd05f0 기록 확인. 독립 Print 수치로 별도 cases 검사 복귀 가능. |
| Task77 홍보 문서 이미지 셀 | 현재 ignored 직접 실행 1 PASS. 원본 `samples/20250130-hongbo.hwp` 표 pi29 행 0..2 및2..4, 양쪽 컷 비어 있음, 이미지 bin 6/1 소유도 기존 assertion 통과. | 샘플 없을 때 return 제거 필요. 새 Print 영수증 확인 후 회귀 복귀. |
| #2279 r27 | 731de9e1b4b에서 구 root 제거, 현재 `tests/cases/issue_2279_layout_oracles.rs`의 원본별 HWP/HWPX Print 관계형·고정형 상시 검사가 이관됨. 현 독립 Print에는 해당 콘텐츠 27쪽이 포함된다. 원본별 전쪽 및 페이지 기준은 `mydocs/pr/assets/issues7754_7765/source32/README.md`. | 기존 조판 회귀 재등록 불필요. 현 테스트 실제 PASS 확인. |
| #2308 p82 '를 예방함으로써' | ignored 강제 실행 FAIL. 2024 독립 PDF 81쪽은 사고로 끝나고 82쪽에 '를 예방함으로써 산업재해 감소'가 실제 인쇄됨. | 실제 규칙 차이 잔존, 저장 줄/진행폭 조사 필요. |
| #3798 말미 40px | ignored 강제 실행 FAIL. `pdf/issue3798/page_end_trailing_spill-hwpx-2020.pdf` 실제 Hancom PDF 2020 1쪽에 앞채움28과 경계문단이 함께 있고 2쪽은 다음쪽본문01부터 시작. Native/fresh WASM 각2쪽 100.00%. | 기존 2쪽 강제 이동 핀의 기대가 독립 Print와 반대. 글자 노출과 데이터 보존 기준으로 바로잡아 상시 검사 복귀 가능. |

#552 WASM 최초 설치 글꼴 다중 중복으로 64MiB family 공급 상한에 걸렸다. 제품 상한을 바꾸지 않고 실제 원본 요청별 한 프로그램 공급 목록 `552-qualified-fonts.json`으로 다시 출력했다. 같은 PDF 대비 점수 및 박스 수치가 확인됐다. 이 목록은 현재 일반 검토에만 사용하며 공식 보호 manifest에는 추가하지 않는다.

## 실제 홍보 문서 재인쇄

기존 파일명 `-2020.pdf` 및 `-2022.pdf`의 실제 Creator가 2022여서 한컴 2024로 새 진단 인쇄를 요청했다. 2024 `13.0.0.4225`, Hancom PDF 1.3.0.550, 4쪽, one_up Print, `input_preprocess=scripts_disabled`를 확인했다. 공식 기준 PDF 등록에는 해당하지 않으므로 원래 PDF를 교체하지 않았다. 새 진단 기준 Native와 fresh WASM 모두 물리 3쪽 100.00%, 4쪽 99.99%, 전쪽 최저99.99%. 기존 ignored Task77의 2개 완전 행 조각과 그림 bin 6/1 소유 관계 그대로를 `tests/cases`로 옮긴다. 기존 기대값을 바꾸지 않는다. [Native TSV](hongbo/native/silhouette.tsv) · [WASM TSV](hongbo/wasm/silhouette.tsv).

시험지 #552 물리 2쪽의 독립 Print 간격 8.63332px 대비 실제 Native/WASM 모두 9.2px를 확인해 고정형 ±1px로 검사한다. [Native TSV](exam/native/silhouette.tsv) · [WASM TSV](exam/wasm/silhouette.tsv). #3798은 독립 한컴2020 Print가 말미 간격 때문에 실제 내용이 다음 쪽으로 이동한다는 기존 가설을 반증한다. 글자 쪽 소유·중복 방지 계약으로 정정한다. [Native TSV](trailing-spill/native/silhouette.tsv) · [WASM TSV](trailing-spill/wasm/silhouette.tsv).

#2308 실제 p81/82의 글줄 경계 차이는 여전히 존재한다. 해당 실패를 무조건 해제하거나 다른 테스트의 기준값을 바꾸지 않는다. #7195의 기존 메인테이너 결정에 따라 추가 조판 구현 범위와 기존 제외 계약의 복귀를 분리한다.
