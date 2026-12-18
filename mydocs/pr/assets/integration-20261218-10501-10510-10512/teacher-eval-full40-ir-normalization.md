# 새 교원능력평가 40쪽 원본 IR 기준 등록

원본 SHA-256 `c88b64c4f8966c0aab4e6fa5993d1cc75e6edb418603dba60a5921a24ab85573`. 새로 추가된 문서에서 기존 IR 래칫이 HWP5 레코드 재생성(`hwp5rb`)의 5개 경로, 총 42건을 신규 발산으로 보고했다.

동일 원본을 기본 devel과 통합 후보의 실제 CLI에서 세 구역마다 문자를 삽입하고 삭제하여 재저장한 뒤 `ir-sweep`으로 대조했다. devel 기준 실행 파일은 `72546043517bcde8b80e1b3bbbd528a56bd8243a`, 현재 devel `0aff2078838df9bcac115b68f3d9997b5fe1884f`와 제품 소스 및 Cargo 입력이 같다. 두 실행의 필드별 건수와 값 예시 43개는 모두 일치했고, 실제 편집 때문에 생긴 줄 태그 1개를 제외한 42건이 전체 회귀의 레코드 재생성 경로와 일치한다.

| 경로 | 건수 | 원본 → 저장 | 기존 정규화 |
| --- | ---: | --- | --- |
| `img_dim[]` | 20 | 0 → 그림 crop 크기 | 그림의 원본 확장 데이터가 없으면 저장기에서 크기(두 축)를 공급 |
| `raw_picture_extra.len` | 10 | 0 → 18 | 그림 확장 속성의 기본 레이아웃 공급 |
| `controls[].section_def.raw_ctrl_extra.len` | 3 | 0 → 10 | 구역의 대표 언어 및 확장 기본 바이트 공급 |
| `drawing.text_box.raw_list_header_extra.len` | 6 | 0 → 13 | 글상자의 목록 헤더 기본 계약 공급 |
| `section_def.raw_ctrl_extra.len` | 3 | 0 → 10 | 같은 구역 속성의 상위 모델 표현 |

소스 `src/serializer/control.rs`의 기존 구역·그림·글상자 저장 경로는 이 빈 확장 영역에 한컴 호환 기본값을 공급한다. 측정은 필드 소실이 아닌 부재 정보의 기존 정규화를 보여준다. 이 입력에 한해 실측 5개 행만 추가하고 다른 회귀 기대값과 판정 함수를 유지한다. [필드별 값 및 양쪽 비교](teacher-eval-full40-ir-normalization.json).

신규 원본·정답지 중 한컴 Print 쪽수와 RHWP가 일치하는 5종을 쪽수 원장에 등록했다. HWP의 저장 인쇄 설정이 모아 찍기인데 Native·WASM 전쪽 98% 조건을 만족하지 않은 40쪽 원본과 목차 발췌는 현행 논리 쪽 등록 조건에 따라 제외한다. [PDF 메타데이터와 쪽수](new-sample-oracle-page-count.json).
