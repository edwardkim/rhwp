# #8114 공개 모델과 HWP5 직렬화

제보 원문의 Rust 모델 생성 코드를 최신 devel에서 재실행했다. 원본 `BinData { data_type: Embedding, storage_id: 1, extension: Some("png"), ..Default::default() }`은 `attr`이 0이어서 저장된 BIN_DATA를 HWP5 파서가 Link로 읽고 실제 내장 이미지 로딩에 실패한다. 같은 코드의 `row_sizes`에는 행별 셀 개수 대신 셀 높이(8503)가 들어 있고, 그림 `ShapeComponentAttr`·crop과 표 공통 프레임도 0이다. 이 세 가지를 각각 통제하여 한컴 2024로 직접 열고 인쇄했다. 원본 및 행 개수만 보완한 입력은 열기 단계에서 시간 초과, 그림·표 프레임과 행 개수 보완본은 2쪽이 모두 빈 PDF, BinData 종류 비트까지 일치시킨 입력은 그림이 실제 나타나는 2쪽 PDF였다. 원본 그림의 크기가 본문보다 큰 상태에서의 배치는 이 직렬화 결함과 별도다.

직렬화가 `data_type`·`compression`·`status`의 모델 값과 BIN_DATA 속성 비트의 조용한 불일치를 만들지 않도록 정규화한다. 원본 레코드가 없는 신규 표는 실제 셀의 시작 행에 따라 행별 셀 개수를 계산한다. `Picture::from_embedded_image` 생성기를 공개하여 원래 삽입 경로와 동일한 그림 프레임과 crop을 저수준 API 사용자도 만들 수 있게 한다. 검증에서는 오류의 정확한 원시 레코드, 실제 그림 데이터 왕복, 정상 프레임 문서의 독립 한컴 인쇄를 함께 확인한다.

공통 속성에 유효한 본문 크기의 TAC 그림과 표를 지정한 정상 입력은 독립 한컴 2024 PDF에서 실제 그림을 인쇄했고, Native 전 1쪽 100.00%로 일치했다. `samples/issue8114/serializer-visible-source.hwp`와 `pdf/issue8114/serializer-visible-source-2024.pdf`로 남긴다. 이 입력은 수정 전 코드에서도 필요한 비트와 행별 셀 수를 수동으로 제공하면 동일하게 인쇄된다. 회귀는 수동 비트·행 캐시를 생략하거나 틀려도 같은 모델의 직렬화가 유효한 내장 이미지와 표 행 정보를 생산하는지 확인한다.
