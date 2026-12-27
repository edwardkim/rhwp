// 2026-12-30T08:47:16+09:00 #5890 연결선 갱신을 위임하는 두 진입점. 관계형 검사로 실물 좌표는 별도 검증한다.
// 2026-12-29T02:51:54+09:00 PDF 글꼴 준비의 세션 상태 분류.
// 직전 변경 2026-12-28T01:49:15+09:00 (7261295721b8dbc4379fc921571a4b04ce48e672).
// 검사 유형: 관계형 소스 가드의 위임 분류. PDF 일치율·실물 px 기대값은 비해당이다.
// 주석 갱신: 2026-12-18 10:03 KST.
/// 무효화하지 않는 `pub fn (&mut self)` 전수 목록 — (파일, 함수, 분류, 근거).
///
/// 파일 경로는 [`SCAN_ROOT`] 기준 상대 경로다. 병합 `devel` 기준 46건(2026-08-30 동결).
const EXEMPT: &[(&str, &str, Exempt, &str)] = &[
    (
        "commands/style_ops.rs",
        "update_style_shapes_native",
        Exempt::DelegatesTo("apply_style_shapes"),
        "기준 스타일과 각 자식의 모양을 적용할 때 DocInfo와 해당 구역의 원본 스트림을 무효화한다.",
    ),
    (
        "commands/style_ops.rs",
        "delete_style_native",
        Exempt::DelegatesTo("remap_style_ids"),
        "스타일을 지우기 전 참조 번호를 옮기는 함수에서 각 구역과 DocInfo 원본 스트림을 무효화한다.",
    ),
    (
        "commands/foreign_paste.rs",
        "paste_foreign_document_native",
        Exempt::DelegatesTo("paste_foreign_document_impl"),
        "외부 문서 붙여넣기를 공통 함수에 위임한다. 공통 함수가 DocInfo 및 대상 구역 원본 스트림을 무효화한다.",
    ),
    (
        "commands/text_editing.rs",
        "delete_range_in_cell_by_path",
        Exempt::DelegatesTo("delete_cell_range_by_path"),
        "글자 축 셀 삭제 공통 함수가 개체 변경·구역 원본 스트림 무효화를 함께 수행한다.",
    ),
    (
        "commands/text_editing.rs",
        "delete_range_in_cell_by_path_logical_native",
        Exempt::DelegatesTo("delete_cell_range_by_path"),
        "논리 캐럿 축 셀 삭제 공통 함수가 개체 변경·구역 원본 스트림 무효화를 함께 수행한다.",
    ),
    (
        "commands/object_ops/equation.rs",
        "set_equation_properties_native",
        Exempt::DelegatesTo("edit_equation_properties"),
        "본문과 셀의 수식 속성을 바꾸는 공통 함수가 해당 구역의 원본 스트림을 비운다.",
    ),
    (
        "commands/object_ops/equation.rs",
        "set_cell_equation_properties_by_path_native",
        Exempt::DelegatesTo("edit_equation_properties"),
        "중첩 셀의 수식 경로를 공통 편집 함수에 넘긴다. 해당 함수가 구역 원본 스트림을 비운다.",
    ),
    (
        "commands/object_ops/shape.rs",
        "apply_shape_z_order_pairs_native",
        Exempt::DelegatesTo("write_shape_z_order_pairs"),
        "순위 대입을 위임한다. 대상 검증이 끝난 뒤 대입과 구역 raw_stream 무효화를 함께 수행한다.",
    ),
    (
        "commands/table_ops.rs",
        "evaluate_table_formula_by_path_native",
        Exempt::DelegatesTo("apply_cell_text_range"),
        "결과를 쓸 때만 문서가 바뀌고, 그 쓰기를 맡은 셀 글자 바꾸기가 구역 원본 스트림을 무효화한다.",
    ),
    (
        "commands/table_ops.rs",
        "set_cell_properties_native",
        Exempt::DelegatesTo("set_cell_properties_at_path_native"),
        "최상위 셀을 Native 경로 편집으로 전달한다. 위임 함수가 구역 원본 스트림을 무효화한다.",
    ),
    (
        "commands/table_ops.rs",
        "set_cell_zone_properties_native",
        Exempt::DelegatesTo("set_cell_zone_properties_at_path_native"),
        "최상위 표의 셀 영역 편집을 Native 경로 함수에 위임한다. 위임 함수가 구역 원본 스트림을 무효화한다.",
    ),
    (
        "queries/form_action.rs",
        "apply_form_action_updates_native",
        Exempt::DelegatesTo("finish_form_edits"),
        "양식 동작이 바꾼 주소를 모아 해당 구역의 원본 스트림을 비우고 바탕쪽 사본을 맞춘다.",
    ),
    (
        "queries/form_control.rs",
        "apply_form_control_values_native",
        Exempt::DelegatesTo("finish_form_edits"),
        "양식 값을 바꾼 뒤 변경된 주소를 공통 처리에 넘겨 해당 구역의 원본 스트림을 비운다.",
    ),
    (
        "queries/memo_query.rs",
        "remove_memo",
        Exempt::DelegatesTo("remove_memo_only"),
        "댓글 자손의 순환을 먼저 검사한 뒤 개별 삭제 helper에 위임한다. helper가 편집 구역의 raw_stream을 비운다.",
    ),
    (
        "commands/compose_controls.rs",
        "insert_ruby_at",
        Exempt::DelegatesTo("insert_compose_control"),
        "입력을 덧말로 만든 뒤 넣기 공통 함수에 위임한다. 공통 함수가 구역의 raw_stream을 비운다.",
    ),
    (
        "commands/compose_controls.rs",
        "insert_char_overlap_at",
        Exempt::DelegatesTo("insert_compose_control"),
        "입력을 글자 겹침으로 만든 뒤 넣기 공통 함수에 위임한다. 공통 함수가 구역의 raw_stream을 비운다.",
    ),
    (
        "commands/compose_controls.rs",
        "set_compose_control_at",
        Exempt::DelegatesTo("after_compose_edit"),
        "컨트롤을 바꾼 뒤 다시 짜기 공통 함수에 위임한다. 공통 함수가 구역의 raw_stream을 비운다.",
    ),
    (
        "commands/compose_controls.rs",
        "insert_ruby_native",
        Exempt::DelegatesTo("insert_ruby_at"),
        "본문 문단 주소로 영역 공통 함수에 위임한다.",
    ),
    (
        "commands/compose_controls.rs",
        "insert_char_overlap_native",
        Exempt::DelegatesTo("insert_char_overlap_at"),
        "본문 문단 주소로 영역 공통 함수에 위임한다.",
    ),
    (
        "commands/compose_controls.rs",
        "set_compose_control_native",
        Exempt::DelegatesTo("set_compose_control_at"),
        "본문 문단 주소로 영역 공통 함수에 위임한다.",
    ),
    (
        "commands/compose_controls.rs",
        "delete_compose_control_native",
        Exempt::DelegatesTo("delete_compose_control_at"),
        "본문 문단 주소로 영역 공통 함수에 위임한다.",
    ),
    (
        "host_font_environment.rs",
        "prepare_declared_font_fallbacks_with",
        Exempt::SessionState,
        "실제 글꼴 공급 관측과 파생 조판 캐시만 갱신한다. issue_8153_scoped_host_font_selection에서 관측 적용 전후 원본 저장 바이트를 대조한다.",
    ),
    (
        "host_font_environment.rs",
        "set_observed_font_fallbacks_native",
        Exempt::SessionState,
        "공급 관측을 검증한 뒤 같은 세션 환경 갱신 경로에 전달한다. issue_8153_scoped_host_font_selection에서 공개 API 적용 전후 원본 저장 바이트를 대조한다.",
    ),
    (
        "native_pua_fonts.rs",
        "prepare_pdf_custom_fonts",
        Exempt::SessionState,
        "원본 글꼴을 prepare_native_otf_fonts_with에 공급해 세션 조판만 갱신한다. pdf_custom_font_preparation_only_changes_session_metrics에서 전진 폭 변화와 문서 IR·HWP 바이트 보존을 검사한다.",
    ),
    (
        "native_pua_fonts.rs",
        "prepare_native_otf_fonts_with",
        Exempt::SessionState,
        "실제 OTF 프로그램과 파생 조판 캐시만 갱신한다. native_pua_host_font_protocol에서 공급·해제 전후 문서 IR과 HWP 저장 바이트 보존을 검사한다.",

    ),
    (
        "commands/object_ops/picture.rs",
        "insert_picture_native",
        Exempt::DelegatesTo("insert_picture_native_anchored"),
        "기존 그림 넣기 진입점은 구역 무효화를 수행하는 공통 구현에 위임한다(칸 문단 앵커 여부만 다르다, #8556).",
    ),
    (
        "commands/object_ops/picture.rs",
        "insert_picture_in_cell_native",
        Exempt::DelegatesTo("insert_picture_native_anchored"),
        "칸 경로를 검증한 뒤 같은 공통 구현에 칸 문단 앵커로 위임한다(#8556).",
    ),
    (
        "commands/object_ops/picture.rs",
        "insert_picture_overlay_native",
        Exempt::DelegatesTo("insert_picture_native_anchored"),
        "용지 기준 글 앞으로 그림을 넣는 진입점은 동일한 구역 무효화 및 이미지 자원 등록 공통 구현에 위임한다(#10120).",
    ),
    (
        "commands/object_ops/picture.rs",
        "relocate_floating_picture_native",
        Exempt::DelegatesTo("relocate_floating_control_native"),
        "그림인지 확인한 뒤 옮기기를 위임한다. 출발·도착 구역의 원본 스트림은 위임받은 함수가 무효화한다.",
    ),
    (
        "commands/clipboard.rs",
        "paste_internal_native",
        Exempt::DelegatesTo("paste_internal_at_caret_native"),
        "기존 붙이기 진입점은 구역 무효화를 수행하는 공통 구현에 위임한다.",
    ),
    (
        "commands/clipboard.rs",
        "paste_internal_text_logical_native",
        Exempt::DelegatesTo("paste_internal_at_caret_native"),
        "순수 조각과 논리 위치를 검증한 뒤 구역 무효화 공통 구현에 위임한다.",
    ),
    (
        "commands/clipboard.rs",
        "paste_internal_logical_native",
        Exempt::DelegatesTo("paste_internal_at_caret_native"),
        "논리 캐럿을 조각에 맞는 자리로 바꾼 뒤 캐럿 붙이기 공통 함수에 위임한다. 공통 함수가 raw_stream을 무효화한다.",
    ),
    (
        "commands/html_import.rs",
        "paste_html_native",
        Exempt::DelegatesTo("paste_html_at_caret_native"),
        "기존 HTML 붙이기는 구역 무효화 공통 구현에 위임한다.",
    ),
    (
        "commands/html_import.rs",
        "paste_html_text_logical_native",
        Exempt::DelegatesTo("paste_html_at_caret_native"),
        "순수 HTML을 검증한 뒤 구역 무효화 공통 구현에 위임한다.",
    ),
    (
        "commands/text_editing.rs",
        "delete_range_native",
        Exempt::DelegatesTo("delete_range_internal"),
        "기존 글자 축 삭제는 무효화와 삭제를 수행하는 공통 구현에 위임한다.",
    ),
    (
        "commands/text_editing.rs",
        "delete_range_logical_native",
        Exempt::DelegatesTo("delete_range_internal"),
        "논리 경계를 검증한 뒤 실제 삭제와 구역 무효화를 수행하는 공통 구현에 위임한다.",
    ),
    (
        "commands/formatting.rs",
        "reflow_body_paragraph_range_native",
        Exempt::DelegatesTo("refresh_section_native"),
        "범위 전체를 검증해 줄을 계산한 뒤 구역 패스스루·파생 상태를 갱신한다.",
    ),
    (
        "commands/border_paint_edit.rs",
        "discard_border_paint_undo_native",
        Exempt::SessionState,
        "#7998: history 소유 undo journal만 폐기하며 문서 IR·저장 raw stream을 변경하지 않는다. 복원 시 실제 편집은 별도 commit 경로에서 무효화한다.",
    ),
    (
        "native_pua_fonts.rs",
        "prepare_native_pua_fonts_with",
        Exempt::SessionState,
        "공급한 원 PUA 프로그램과 파생 측정·배치 캐시만 교체한다. 문서 IR을 편집하지 않으며 native_pua_host_font_protocol에서 세션 해제 전후 IR·저장 HWP 바이트 보존을 검사한다.",
    ),
    (
        "native_pua_fonts.rs",
        "register_native_pua_font",
        Exempt::SessionState,
        "family/style별 원 PUA 세션 프로그램과 파생 배치만 갱신한다. 저장 문서의 face·문자·raw를 바꾸지 않으며 공통 refresh_native_pua_font_layout 경로를 쓴다.",
    ),
    (
        "native_pua_fonts.rs",
        "register_native_pua_font_for_source",
        Exempt::SessionState,
        "원본 글꼴 유형별 PUA 세션 프로그램과 파생 배치만 갱신하며 문서 IR과 저장 raw는 변경하지 않는다.",
    ),
    (
        "native_pua_fonts.rs",
        "register_literal_figure_space_font",
        Exempt::SessionState,
        "리터럴 공백의 실제 공급 프로그램과 파생 조판 캐시만 갱신한다. native_pua_host_font_protocol에서 등록·해제 전후 명시 exact 소유권·문서 IR·저장 HWP 바이트 보존을 검사한다.",
    ),
    (
        "native_pua_fonts.rs",
        "register_literal_figure_space_font_for_source",
        Exempt::SessionState,
        "원본 글꼴 유형별 공백 세션 메트릭과 파생 배치만 갱신하며 문서 IR과 저장 raw는 변경하지 않는다.",
    ),
    (
        "native_pua_fonts.rs",
        "clear_native_pua_fonts",
        Exempt::SessionState,
        "원 PUA 공급과 파생 캐시만 해제한다. native_pua_host_font_protocol에서 명시 exact 소유권·원본 IR·실제 저장 HWP 바이트 보존을 검사한다.",
    ),
    (
        "commands/document/metafile_fonts.rs",
        "register_metafile_font_native",
        Exempt::SessionState,
        "메타파일 paint의 host font와 파생 cache만 바꾼다. metafile_font_session_contract가 등록·중복 등록·해제·재등록 전후 문서 IR·저장 bytes 보존을 검사한다.",
    ),
    (
        "commands/document/metafile_fonts.rs",
        "clear_metafile_fonts_native",
        Exempt::SessionState,
        "문서 IR을 바꾸지 않고 host font 세대와 paint cache만 해제한다. metafile_font_session_contract가 저장 bytes와 원본 IR 보존을 검사한다.",
    ),
    (
        "commands/document/legacy_font_outlines.rs",
        "clear_text_font_family_native",
        Exempt::SessionState,
        "선택한 family의 paint 전용 글꼴 공급과 coverage만 해제한다. legacy_font_outline_contract에서 해제 전후 원본 IR과 저장 HWP 바이트 보존을 검사한다.",
    ),
    (
        "commands/document/legacy_font_outlines.rs",
        "register_text_font_glyph_coverage_native",
        Exempt::SessionState,
        "원문 IR·raw stream 대신 paint용 pua_coverage 세션만 등록한다. text_font_coverage_registration의 registered_upright_face_resolves_quoted_css_and_keeps_document_source가 공개 등록 전후 HWP/HWPX 바이트 보존을 검사한다.",
    ),
    (
        "commands/document/legacy_font_outlines.rs",
        "register_hft_outline_font_native",
        Exempt::SessionState,
        "#7902: legacy_font_outlines의 paint 전용 프로그램만 등록·교체한다. 문서 IR과 저장 HWP 바이트 보존은 legacy_font_outline_contract의 public API 실행으로 검사한다.",
    ),
    (
        "commands/document/legacy_font_outlines.rs",
        "register_hft_outline_font_candidates_native",
        Exempt::SessionState,
        "실제 후보 순서의 paint 전용 CFF 세션만 원자적으로 등록·교체한다. legacy_font_outline_contract가 공개 단일·분할 API의 저장 IR·HWP 바이트 보존과 오류 시 기존 후보 보존을 검사한다. raw stream을 무효화할 문서 편집은 하지 않는다.",
    ),
    (
        "viewport_layout.rs",
        "set_viewport_editing_page",
        Exempt::SessionState,
        "편집 시 우선 계산할 쪽 수를 ViewportLayout.demand에 기록한다.",
    ),
    (
        "viewport_layout.rs",
        "advance_viewport_layout",
        Exempt::SessionState,
        "저장된 문단·필드를 읽어 조판 커서와 공개 쪽을 갱신한다. 번호 마커와 현재·전체 쪽 표시값은 조판 파생값이며 원본 필드·구역 스트림을 보존한다.",
    ),
    (
        "viewport_layout.rs",
        "finish_viewport_layout",
        Exempt::SessionState,
        "남은 조판을 advance_viewport_layout으로 완료한다. 저장할 문단·컨트롤과 DocInfo를 보존한다.",
    ),
    (
        "font_environment.rs",
        "set_font_environment",
        Exempt::SessionState,
        "#6389: 명시적 폰트 환경과 파생 조판·측정 캐시만 교체한다. issue_6389_environment_changes_measurement_and_paint_without_editing_document에서 적용·해제 전후 저장 bytes와 원본 face 보존을 검사한다.",
    ),
    // #7084 렌더 세션 API는 직렬화된 문서 상태를 변경하지 않는다.
    // issue_7084_canvas_metric_session은 원본 HWP/HWPX IR과 이동 가능한 SVG 보존을 검사한다.
    (
        "canvas_metric_requests.rs",
        "collect_canvas_metric_requests",
        Exempt::SessionState,
        "#7084: 원문에서 측정 요청을 읽고 세션의 pending ticket만 갱신한다. 원문 IR 보존은 collected_original_requests_register_and_preserve_ir_and_portable_svg에서 검사한다.",
    ),
    (
        "canvas_metric_requests.rs",
        "register_canvas_metric_replies",
        Exempt::SessionState,
        "#7084: 요청 세대·descriptor 검증 후 렌더 전용 측정 snapshot을 등록한다. 원문·원본 스트림은 변경하지 않으며 실패 원자성과 정상 IR 보존을 issue_7084_canvas_metric_session에서 검사한다.",
    ),
    (
        "canvas_metrics.rs",
        "begin_canvas_metric_session",
        Exempt::SessionState,
        "#7084: 문서/폰트/backend 세대의 측정 소유자와 파생 조판 상태만 교체한다. canvas_session_switch_rebuilds_positions_and_protects_portable_output에서 IR 무변경을 검사한다.",
    ),
    (
        "canvas_metrics.rs",
        "register_canvas_metrics",
        Exempt::SessionState,
        "#7084: 보충 진행폭 store와 파생 조판만 갱신한다. canvas_session_switch_rebuilds_positions_and_protects_portable_output에서 IR·portable 출력 보존을 검사한다.",
    ),
    (
        "canvas_metrics.rs",
        "select_canvas_metrics",
        Exempt::SessionState,
        "#7084: Canvas/portable 렌더 문맥만 전환하고 저장 원본은 보존한다. collected_original_requests_register_and_preserve_ir_and_portable_svg에서 전환 전후를 대조한다.",
    ),
    (
        "hyperlink.rs",
        "insert_hyperlink_native",
        Exempt::DelegatesTo("insert_hyperlink_command"),
        "웹 주소 Command를 공통 삽입 경로에 넘긴다. 그 경로가 commit helper로 구역 raw_stream과 페이지 캐시를 무효화한다 (#6963).",
    ),
    (
        "hyperlink.rs",
        "insert_bookmark_hyperlink_native",
        Exempt::DelegatesTo("insert_hyperlink_command"),
        "책갈피 Command를 공통 삽입 경로에 넘긴다. 그 경로가 commit helper로 구역 raw_stream과 페이지 캐시를 무효화한다 (#6963).",
    ),
    (
        "hyperlink.rs",
        "update_hyperlink_native",
        Exempt::DelegatesTo("update_hyperlink_command"),
        "주소가 바뀐 경우에만 공통 수정 경로가 commit helper로 적용한다. helper가 구역 raw_stream을 무효화하며 동일 주소는 무변경이다 (#6963).",
    ),
    (
        "hyperlink.rs",
        "update_bookmark_hyperlink_native",
        Exempt::DelegatesTo("update_hyperlink_command"),
        "대상 책갈피가 바뀐 경우에만 공통 수정 경로가 commit helper로 적용한다. 동일 대상은 무변경이다 (#6963).",
    ),
    (
        "hyperlink.rs",
        "replace_hyperlink_text_native",
        Exempt::DelegatesTo("commit_hyperlink_paragraph"),
        "표시 문자열 교체 후보의 raw_stream 및 페이지 무효화를 공통 commit helper에 위임한다 (#6963).",
    ),
    (
        "hyperlink.rs",
        "remove_hyperlink_native",
        Exempt::DelegatesTo("remove_hyperlink_with_format_native"),
        "서식 복원 없이 필드만 제거하는 호환 래퍼. 복원 옵션을 받는 제거 경로와 공통 commit helper를 거쳐 무효화한다 (#6963).",
    ),
    (
        "hyperlink.rs",
        "remove_hyperlink_with_format_native",
        Exempt::DelegatesTo("commit_hyperlink_paragraph"),
        "표시 글자를 보존한 제거 후보를 공통 commit helper로 적용한다. helper가 구역 raw_stream과 페이지 캐시를 무효화한다 (#6963).",
    ),
    (
        "commands/paragraph_block/import_json.rs",
        "import_paragraph_block_json_native",
        Exempt::DelegatesTo("import_paragraph_block_native"),
        "#3587: JSON 어댑터의 dry-run은 무변경, 실행은 native 가져오기의 DocInfo/구역 무효화 경로에 위임한다. issue_3587_template_operation과 실제 WASM import-wasm-contract에서 실패 무변경 및 저장 재열기를 검사한다.",
    ),
    (
        "commands/paragraph_block/import.rs",
        "import_paragraph_block_native",
        Exempt::DelegatesTo("commit_block_content"),
        "#3587: 자원 준비 후 Resources::commit은 DocInfo를 dirty로 표시하고, 공통 commit_block_content가 삽입한 구역 raw_stream을 무효화한다. 실패 무변경 및 HWP/HWPX 재열기는 issue_3587_block_import에서 검사한다.",
    ),
    (
        "commands/paragraph_block/repeat.rs",
        "repeat_paragraph_block_native",
        Exempt::DelegatesTo("repeat_paragraph_block_prepared"),
        "#3587: 준비 후 commit_paragraph_block이 삽입과 대상 구역 raw_stream 무효화를 함께 수행한다.",
    ),
    (
        "commands/paragraph_block/template.rs",
        "repeat_and_fill_paragraph_block_native",
        Exempt::DelegatesTo("commit_paragraph_block"),
        "#3587: detached 채우기 준비 후 공통 commit에서 삽입·구역 원본 스트림 무효화를 수행한다.",
    ),
    (
        "commands/paragraph_block/template_operation.rs",
        "apply_template_operation_json_native",
        Exempt::DelegatesTo("execute_template_operation_native"),
        "#3587: dry-run은 무변경 조회, 실제 실행은 typed 연산 디스패처로 위임한다.",
    ),
    (
        "commands/paragraph_block/template_operation.rs",
        "execute_template_operation_native",
        Exempt::DelegatesTo("repeat_and_fill_paragraph_block_native"),
        "#3587: 문단 복제는 공통 commit, 나머지 분기는 fill_template_native·repeat_and_fill_table_rows_native가 직접 구역 원본 스트림을 무효화한다. 세 경로의 저장·재열기는 issue_3587_template_plan 및 template_operation에서 검증한다.",
    ),
    (
        "commands/object_ops/table.rs",
        "delete_cell_picture_control_by_path_native",
        Exempt::DelegatesTo("delete_cell_control_by_path_native"),
        "그림 종류를 지정하는 래퍼. 공통 helper가 삭제와 구역 raw_stream 무효화를 수행한다.",
    ),
    (
        "commands/object_ops/table.rs",
        "delete_cell_shape_control_by_path_native",
        Exempt::DelegatesTo("delete_cell_control_by_path_native"),
        "#7375: 도형 종류를 검증하는 래퍼. 공통 helper가 해당 셀 컨트롤 삭제와 구역 raw_stream 무효화를 수행한다. issue_7375_cell_shape_move_transform에서 HWP/HWPX 저장·재열기 뒤 삭제가 유지되는지 검증한다.",
    ),
    (
        "commands/object_ops/table.rs",
        "delete_cell_table_control_by_path_native",
        Exempt::DelegatesTo("delete_cell_control_by_path_native"),
        "표 종류를 지정하는 래퍼. 공통 helper가 삭제와 구역 raw_stream 무효화를 수행한다.",
    ),
    (
        "commands/object_ops/table.rs",
        "set_cell_shape_properties_by_path_native",
        Exempt::DelegatesTo("finish_loaded_source_cache_after_object_edit"),
        "#7375: 공통 helper가 변경된 모델의 원본 캐시를 무효화하고, 모델·DocInfo·저장 프레임이 모두 원본과 같아졌을 때만 봉인한 캐시를 복원한다. issue_7375_cell_shape_move_transform에서 이동·곡률 저장과 다른 편집 보존, 원래 표시 경계의 복원을 검증한다.",
    ),
    // ── 세션/캐시 상태만 변경 (문서 IR 비변경) ──────────────────────────────
    (
        "mod.rs",
        "set_dpi",
        Exempt::SessionState,
        "렌더 DPI·해소 스타일·페이지네이션만 갱신. 문서 IR 무변경.",
    ),
    (
        "mod.rs",
        "set_hangul2024_compat",
        Exempt::SessionState,
        "[#5524] 세션 호환 모드 플래그·재페이지네이션만 갱신. 문서 IR 무변경.",
    ),
    (
        "mod.rs",
        "set_print_bmp_full_color",
        Exempt::SessionState,
        "Print의 BMP 색상 처리 옵션을 설정하고 출력 캐시를 비운다. 문서 IR과 원본 저장 스트림은 유지한다.",
    ),
    (
        "mod.rs",
        "set_print_jpeg_full_color",
        Exempt::SessionState,
        "Print의 JPEG 색상 처리 옵션을 설정하고 출력 캐시를 비운다. 문서 IR과 원본 저장 스트림은 유지한다.",
    ),
    (
        "mod.rs",
        "set_print_png_rgb555",
        Exempt::SessionState,
        "현재 세션의 Print 이미지 색상 옵션을 설정하고 출력 캐시만 비운다. 저장 문서의 IR과 원본 스트림은 유지한다.",
    ),
    (
        "mod.rs",
        "set_print_png_full_color",
        Exempt::SessionState,
        "인쇄용 PNG의 색상 정책과 출력 캐시만 갱신한다. 저장 문서의 IR과 원본 스트림은 유지한다.",
    ),
    (
        "mod.rs",
        "set_print_job_context",
        Exempt::SessionState,
        "인쇄 작업의 파일명·현지 시각과 출력 레이어 캐시만 갱신한다. 원본 DocInfo와 본문 스트림은 유지한다.",
    ),
    (
        "queries/rendering.rs",
        "begin_deferred_pagination",
        Exempt::SessionState,
        "편집이 만든 descriptor로 shadow pagination job과 측정 캐시만 준비. 문서 IR 무변경.",
    ),
    (
        "queries/rendering.rs",
        "step_deferred_pagination",
        Exempt::SessionState,
        "shadow 결과를 pagination·측정·dirty 캐시에 commit. `Table::dirty`는 직렬화 비대상 런타임 플래그.",
    ),
    (
        "queries/rendering.rs",
        "cancel_deferred_pagination",
        Exempt::SessionState,
        "pending shadow job만 폐기. 문서 IR과 패스스루 무변경.",
    ),
    (
        "queries/rendering.rs",
        "flush_deferred_pagination",
        Exempt::SessionState,
        "pending job을 drain하거나 기존 paginate로 fallback. 편집 IR은 선행 뮤테이터가 이미 무효화.",
    ),
    (
        "queries/rendering.rs",
        "repaginate_if_needed",
        Exempt::SessionState,
        "dirty 구역을 다시 쪽으로 나눌 뿐(pagination·측정 캐시). 문서 IR 무변경 — \
         선행 편집 뮤테이터가 이미 무효화했다.",
    ),
    (
        "queries/document_info.rs",
        "update_document_summary",
        Exempt::SurgicalRawEdit,
        "문서 요약은 구역·DocInfo 밖 저장 자리다. HWP 요약 스트림(extra_streams)과 HWPX content.hpf metadata 원문을 직접 고쳐 쓴다.",
    ),
    (
        "queries/document_info.rs",
        "set_document_summary_json",
        Exempt::SurgicalRawEdit,
        "JSON 을 풀어 update_document_summary 로 요약 원문만 고쳐 쓴다. 구역·DocInfo 패스스루와 무관하다.",
    ),
    (
        "queries/memo_query.rs",
        "insert_memo_at",
        Exempt::DelegatesTo("insert_memo_at_checked"),
        "겹치는 메모를 막는 insertMemo 경로로 insert_memo_at_checked에 넘긴다. 구역 raw_stream 무효화는 그 함수가 한다.",
    ),
    (
        "queries/memo_query.rs",
        "insert_memo_by_path",
        Exempt::DelegatesTo("insert_memo_by_path_checked"),
        "겹치는 메모를 막는 insertMemoByPath 경로로 insert_memo_by_path_checked에 넘긴다. 구역 raw_stream 무효화는 그 함수가 한다.",
    ),
    (
        "queries/memo_query.rs",
        "insert_memo_reply_json_native",
        Exempt::DelegatesTo("insert_memo_at_checked"),
        "댓글을 부모와 같은 자리에 insert_memo_at_checked(표 칸이면 insert_memo_by_path_checked)로 단다. 두 함수 모두 구역 raw_stream을 무효화한다.",
    ),
    (
        "queries/memo_query.rs",
        "insert_memo_json_native",
        Exempt::DelegatesTo("insert_memo_at"),
        "insertMemo의 {author,text} JSON을 읽은 뒤 insert_memo_at에 넘긴다. 구역 raw_stream 무효화는 insert_memo_at이 한다 (#8017).",
    ),
    (
        "queries/memo_query.rs",
        "insert_memo_by_path_json_native",
        Exempt::DelegatesTo("insert_memo_by_path"),
        "insertMemoByPath의 셀 경로와 JSON을 읽은 뒤 insert_memo_by_path에 넘긴다. 구역 raw_stream 무효화는 insert_memo_by_path가 한다 (#8017).",
    ),
    (
        "queries/changed_pages.rs",
        "pages_covering_paragraphs",
        Exempt::SessionState,
        "조판 커버리지를 읽어 페이지 번호만 돌려주는 조회. `&mut` 는 paginate_if_needed \
         한 줄 때문이며 문서 IR 무변경 — 편집 IR은 선행 뮤테이터가 이미 무효화.",
    ),
    (
        "commands/clipboard.rs",
        "clear_clipboard_native",
        Exempt::SessionState,
        "`self.clipboard = None` 뿐.",
    ),
    (
        "commands/clipboard.rs",
        "copy_selection_native",
        Exempt::SessionState,
        "복사 — 읽기 후 `self.clipboard` 에만 기록.",
    ),
    (
        "commands/clipboard.rs",
        "copy_selection_logical_native",
        Exempt::SessionState,
        "[#7444] 논리 오프셋 복사 — 읽기 후 `self.clipboard` 에만 기록.",
    ),
    (
        "commands/clipboard.rs",
        "copy_selection_in_cell_native",
        Exempt::SessionState,
        "복사 — 읽기 후 `self.clipboard` 에만 기록.",
    ),
    (
        "commands/clipboard.rs",
        "copy_selection_in_cell_by_path_native",
        Exempt::SessionState,
        "경로 기반 복사 — 읽기 후 `self.clipboard` 에만 기록.",
    ),
    (
        "commands/clipboard.rs",
        "copy_selection_in_cell_by_path_logical_native",
        Exempt::SessionState,
        "경로 기반 논리 범위 복사 — 읽기 후 `self.clipboard` 에만 기록.",
    ),
    (
        "commands/clipboard.rs",
        "paste_internal_in_cell_by_path_native",
        Exempt::DelegatesTo("paste_internal_in_cell_by_path_at"),
        "글자 캐럿으로 셀 붙이기 공통 함수에 위임한다. 공통 함수가 구역의 raw_stream을 비운다.",
    ),
    (
        "commands/clipboard.rs",
        "paste_internal_in_cell_by_path_logical_native",
        Exempt::DelegatesTo("paste_internal_in_cell_by_path_at"),
        "논리 캐럿으로 셀 붙이기 공통 함수에 위임한다. 공통 함수가 구역의 raw_stream을 비운다.",
    ),
    (
        "commands/html_import.rs",
        "paste_html_in_cell_by_path_native",
        Exempt::DelegatesTo("paste_html_in_cell_by_path_at"),
        "글자 캐럿으로 셀 HTML 붙이기 공통 함수에 위임한다. 공통 함수가 구역의 raw_stream을 비운다.",
    ),
    (
        "commands/html_import.rs",
        "paste_html_in_cell_by_path_logical_native",
        Exempt::DelegatesTo("paste_html_in_cell_by_path_at"),
        "논리 캐럿으로 셀 HTML 붙이기 공통 함수에 위임한다. 공통 함수가 구역의 raw_stream을 비운다.",
    ),
    (
        "commands/formatting_runs.rs",
        "get_char_shape_runs_in_cell_by_path_native",
        Exempt::SessionState,
        "[#6788] 구간 검증과 모양 목록 직렬화만 하는 순수 조회. `&mut` 는 가변 셀 접근자 재사용 때문이며 문서 IR 비변경.",
    ),
    (
        "commands/header_footer_ops.rs",
        "copy_selection_in_header_footer_native",
        Exempt::SessionState,
        "머리말/꼬리말 복사 — 읽기 후 `self.clipboard` 에만 기록. 문서 IR 비변경.",
    ),
    (
        "commands/clipboard.rs",
        "copy_control_native",
        Exempt::SessionState,
        "복사 — `self.clipboard` / `self.paste_cascade_count` 만 변경.",
    ),
    (
        "commands/clipboard.rs",
        "copy_table_cell_range_native",
        Exempt::SessionState,
        "셀 블록 복사 — 원본 표는 읽고 독립 표를 복제하여 클립보드와 cascade 상태만 변경.",
    ),
    (
        "commands/document.rs",
        "begin_batch_native",
        Exempt::SessionState,
        "`batch_mode` 플래그와 이벤트 로그만 조작.",
    ),
    (
        "commands/document.rs",
        "end_batch_native",
        Exempt::SessionState,
        "`batch_mode` 해제 + 재페이지네이션 + 이벤트 로그 직렬화.",
    ),
    (
        "commands/document.rs",
        "register_exact_font_source_native",
        Exempt::SessionState,
        "[#4968] exact font source registry·kerning measurement context·layout caches만 갱신. 문서 IR·직렬화 대상 무변경.",
    ),
    (
        "commands/document.rs",
        "set_exact_font_instance_native",
        Exempt::SessionState,
        "[#4969] exact slot의 variable-font instance request와 조판 caches만 갱신. 문서 IR·직렬화 대상 무변경.",
    ),
    (
        "commands/document.rs",
        "clear_exact_font_instance_native",
        Exempt::SessionState,
        "[#4969] exact slot의 instance request를 제거하고 조판 caches만 무효화. 문서 IR·직렬화 대상 무변경.",
    ),
    (
        "commands/document.rs",
        "save_snapshot_native",
        Exempt::SessionState,
        "문서를 clone 해 `snapshot_store` 에 적재. 원본 IR 무변경.",
    ),
    (
        "commands/document.rs",
        "discard_snapshot_native",
        Exempt::SessionState,
        "`snapshot_store` 에서 항목 제거.",
    ),
    (
        "commands/delete_fragment.rs",
        "capture_delete_range_native",
        Exempt::SessionState,
        "[#5769] 삭제 직전 문단 범위를 `fragment_store` 에 적재. 원본 IR 을 읽기만 하고 바꾸지 않는다.",
    ),
    (
        "commands/delete_fragment.rs",
        "discard_delete_fragment_native",
        Exempt::SessionState,
        "[#5769] `fragment_store` 에서 조각 제거. 문서 IR 비변경.",
    ),
    (
        "commands/section_raw_journal.rs",
        "capture_section_raw_native",
        Exempt::SessionState,
        "[#5769] 속성 변경 직전 구역 raw+봉인을 저널에 적재. IR 비변경(읽기 전용).",
    ),
    (
        "commands/section_raw_journal.rs",
        "discard_section_raw_native",
        Exempt::SessionState,
        "[#5769] 구역 raw 저널에서 항목 제거. 문서 IR 비변경.",
    ),
    (
        "commands/object_ops/connector.rs",
        "update_connectors_in_section",
        Exempt::DelegatesTo("update_connectors_for_move"),
        "[#5890] 실제로 연결선의 끝점이 바뀐 구역은 공통 갱신 함수가 무효화한다.",
    ),
    (
        "commands/picture_transform_journal.rs",
        "move_connected_object_native",
        Exempt::DelegatesTo("update_connectors_for_move"),
        "[#5890] 대상 이동은 도형·그림 속성 setter에, 끝점 변경과 구역 무효화는 공통 갱신 함수에 맡긴다.",
    ),
    (
        "commands/picture_transform_journal.rs",
        "capture_picture_transform_native",
        Exempt::SessionState,
        "[#6806] 그림 변환과 필요한 본문 줄 상태를 복제해 Undo 저널과 ID만 갱신. 원본 문서 IR·구역 raw는 읽기만 한다.",
    ),
    (
        "commands/picture_transform_journal.rs",
        "seal_picture_transform_native",
        Exempt::SessionState,
        "[#6806] 본문 줄을 변경하지 않고 그림 변환 저널의 저장 범위만 축소한다.",
    ),
    (
        "commands/picture_transform_journal.rs",
        "discard_picture_transform_native",
        Exempt::SessionState,
        "[#6806] 그림 변환 Undo 저널에서 handle만 제거. 문서 IR·구역 raw는 변경하지 않는다.",
    ),
    (
        "commands/formatting.rs",
        "get_cell_char_properties_at_by_path",
        Exempt::SessionState,
        "순수 조회. `&mut` 는 가변 접근자(`get_cell_paragraph_mut_by_path`) 재사용 때문.",
    ),
    (
        "commands/header_footer_ops.rs",
        "toggle_hide_header_footer_native",
        Exempt::SessionState,
        "세션 집합 `hidden_header_footer` + 렌더 트리 캐시만 변경. 직렬화 비대상.",
    ),
    (
        "commands/table_ops.rs",
        "copy_table_cells_transposed_native",
        Exempt::SessionState,
        "복사 — `table_transpose_clipboard` 에만 기록.",
    ),
    (
        "commands/table_ops.rs",
        "swap_table_transpose_clipboard_native",
        Exempt::SessionState,
        "행/열 바꿈 버퍼 두 자리를 맞바꿀 뿐 문서 IR·저장 raw stream을 바꾸지 않는다.",
    ),
    (
        "queries/field_query.rs",
        "set_active_field",
        Exempt::SessionState,
        "편집 세션의 활성 필드 포커스 + 렌더 캐시 무효화. 직렬화 비대상.",
    ),
    (
        "queries/field_query.rs",
        "set_active_field_in_cell",
        Exempt::SessionState,
        "편집 세션의 활성 필드 포커스. 직렬화 비대상.",
    ),
    (
        "queries/field_query.rs",
        "set_active_field_by_path",
        Exempt::SessionState,
        "편집 세션의 활성 필드 포커스. 직렬화 비대상.",
    ),
    (
        "queries/bookmark_query.rs",
        "set_active_field_at",
        Exempt::SessionState,
        "주소의 컨트롤 번호로 고른 활성 필드 포커스 + 렌더 캐시 무효화. 직렬화 비대상.",
    ),
    (
        "queries/field_query.rs",
        "clear_active_field",
        Exempt::SessionState,
        "활성 필드 해제 + 렌더 캐시 무효화. 직렬화 비대상.",
    ),
    // ── 문서 전체 교체·생성 ────────────────────────────────────────────────
    (
        "commands/document.rs",
        "load_bytes",
        Exempt::WholeDocument,
        "[#8745] 인증·파싱 성공 뒤 Core 전체를 교체한다. 새 문서의 raw_stream·raw_provenance도 \
         함께 설정하며 실패 시 기존 문서와 패스스루 상태를 유지한다.",
    ),
    (
        "commands/document.rs",
        "create_blank_document_native",
        Exempt::WholeDocument,
        "내장 템플릿을 파싱해 `self.document` 를 통째로 교체. 패스스루도 함께 새로 설정된다.",
    ),
    (
        "commands/document.rs",
        "set_document",
        Exempt::WholeDocument,
        "주입된 `Document` 로 통째 교체. 패스스루는 주입 측 IR 의 것을 그대로 따른다.",
    ),
    (
        "commands/document.rs",
        "restore_snapshot_native",
        Exempt::WholeDocument,
        "스냅샷 문서로 통째 복원. 스냅샷은 저장 시점의 패스스루 상태를 그대로 담고 있다.",
    ),
    (
        "commands/delete_fragment.rs",
        "restore_delete_fragment_native",
        Exempt::WholeDocument,
        "[#5769] 조각 복원 — 캡처 시점의 section raw_stream·raw_provenance·캐럿(DocProperties)을 \
         통째로 되돌린다. 스냅샷 복원과 같은 원리로, 복원 뒤 패스스루는 되돌려진 IR 과 다시 일치한다.",
    ),
    (
        "commands/section_raw_journal.rs",
        "restore_section_raw_native",
        Exempt::WholeDocument,
        "[#5769] 구역 raw 복원 — 캡처 시점의 raw_stream·봉인을 되돌려 passthrough 와 IR 을 \
         다시 일치시킨다. 문단 등 IR 은 건드리지 않는다(속성 복원은 setter 호출부 몫).",
    ),
    // ── 무효화 대신 원본 스트림 직접 수술 ──────────────────────────────────
    (
        "commands/document.rs",
        "convert_to_editable_native",
        Exempt::SurgicalRawEdit,
        "`Document::convert_to_editable` 이 `header.raw_data = None` + \
         `distribute_doc_data_removed` 를 세우고, 직렬화기가 원본 스트림에서 \
         DISTRIBUTE_DOC_DATA 만 surgical remove 한다(`serializer/doc_info.rs:27-30`).",
    ),
    (
        "commands/formatting.rs",
        "find_or_create_font_id_native",
        Exempt::SurgicalRawEdit,
        "DocInfo 를 dirty 로 만드는 대신 `surgical_insert_font_all_langs` 로 원본 \
         스트림에 FACE_NAME 을 직접 삽입한다(전체 재직렬화 회피 — FIX-4 계열 위험).",
    ),
    (
        "commands/formatting.rs",
        "find_or_create_font_id_for_lang",
        Exempt::SurgicalRawEdit,
        "위와 동일 — `surgical_insert_font_all_langs` 로 원본 스트림 직접 반영.",
    ),
    // ── 패스스루 부재 ──────────────────────────────────────────────────────
    (
        "commands/document.rs",
        "populate_external_images_from_dir",
        Exempt::NoPassthrough,
        "HWP3 외부 경로 그림 전용(비-wasm CLI 경로). HWP3 파서는 \
         `raw_stream: None`(`parser/hwp3/mod.rs:3241`)이라 무효화할 패스스루가 없고, \
         적재 대상 `bin_data_content` 는 DocInfo 레코드가 아니라 BinData 저장소다.",
    ),
    (
        "commands/object_ops/chart.rs",
        "set_chart_data_native",
        Exempt::NoPassthrough,
        "[#4100] 차트 값 편집. 바꾸는 것은 `bin_data_content` 슬롯 바이트뿐이고 그것은 \
         BodyText·DocInfo 스트림이 아니라 **BinData 저장소**라 패스스루 대상이 아니다 \
         (`serializer/cfb_writer.rs`가 IR 에서 매번 재방출, HWPX 는 \
         `serializer/hwpx/mod.rs`가 `Chart/chartN.xml` 로 무가공 방출). 문단·컨트롤·\
         DocInfo 레코드는 건드리지 않는다. 근거는 말이 아니라 판정으로 둔다 — \
         `tests/issue_4100_chart_data_edit.rs::the_edit_survives_hwp5_save_despite_stream_passthrough` \
         가 HWP5 저장→재파스에서 편집 생존을 확인한다.",
    ),
    (
        "commands/object_ops/chart.rs",
        "set_chart_data_by_index_native",
        Exempt::NoPassthrough,
        "[#4100] 위와 같다 — 문서 순번으로 지목하는 정본 주소 경로이고 기록 대상은 동일한 \
         `bin_data_content` 슬롯이다.",
    ),
    // ── 호출자 책임 ────────────────────────────────────────────────────────
    (
        "commands/document.rs",
        "document_mut",
        Exempt::CallerResponsibility,
        "`&mut Document` 를 그대로 넘기는 탈출구. 스스로는 아무것도 바꾸지 않으므로 \
         무효화 책임은 전적으로 호출자에게 있다.",
    ),
    // ── 위임 ───────────────────────────────────────────────────────────────
    (
        "commands/object_ops/table.rs",
        "create_table_native",
        Exempt::DelegatesTo("create_table_with_options_native"),
        "[#5819] 기본 옵션을 전달하는 래퍼. 공통 표 생성 함수가 구역 raw_stream을 무효화한다.",
    ),
    (
        "commands/object_ops/table.rs",
        "create_table_with_options_native",
        Exempt::DelegatesTo("create_block_table"),
        "행 높이 없이 부르는 래퍼. 행 높이까지 받는 공통 생성 함수가 구역 raw_stream을 무효화한다.",
    ),
    (
        "commands/table_ops.rs",
        "paste_table_cells_transposed_as_new_table_native",
        Exempt::DelegatesTo("create_table_native"),
        "표 생성 경로를 그대로 태운다.",
    ),
    (
        "commands/table_ops.rs",
        "fit_table_to_page_native",
        Exempt::DelegatesTo("set_table_column_widths_native"),
        "열 폭 계산만 하고 실제 반영은 열 폭 설정 뮤테이터가 한다.",
    ),
    (
        "commands/table_ops.rs",
        "evaluate_table_formula",
        Exempt::DelegatesTo("replace_text_in_cell_native_impl"),
        "[#4135] 계산만 할 때는 IR 비변경. 결과 기록은 일반 셀 텍스트 치환 경로에 위임하며 \
         그 경로가 section raw passthrough를 무효화한다.",
    ),
    (
        "commands/table_ops.rs",
        "remove_border_fill_tails_native",
        Exempt::CallerResponsibility,
        "[#5959] doc_info.border_fills 의 고아 꼬리 절단 + dirty 플래그 원복만 한다 — \
         섹션 본문 IR 무변경이며 passthrough 무효화·복원은 호출자(TS undo 의 \
         applyIds → restoreSectionRaw 3단)가 담당한다.",
    ),
    (
        "commands/text_editing.rs",
        "insert_text_native",
        Exempt::DelegatesTo("insert_text_at_caret_native"),
        "[#7444] 얇은 래퍼 — 개체 뒤 여부만 false 로 넘기고 삽입·무효화는 위임 대상이 한다.",
    ),
    (
        "commands/text_editing.rs",
        "replace_body_text_local_native",
        Exempt::DelegatesTo("replace_body_text_local"),
        "본문 치환과 구역 raw_stream 무효화는 replace_body_text_local이 수행하고, 이 함수는 편집 결과를 JSON으로 반환한다.",
    ),
    (
        "commands/text_editing.rs",
        "delete_text_native",
        Exempt::DelegatesTo("apply_body_text_edit"),
        "[#7866] 본문 글자 편집의 공통 꼬리(그림 밴드 분기·raw_stream 무효화·재조판·캐럿)를 \
         `apply_body_text_edit` 로 추출했다. 이 함수는 삭제 클로저와 이벤트만 더한다.",
    ),
    (
        "commands/text_editing.rs",
        "replace_text_inheriting_char_shapes_native",
        Exempt::DelegatesTo("apply_body_text_edit"),
        "[#7866] 지운 글자의 모양을 잇는 한 단계 바꾸기 — 무효화·재조판은 `delete_text_native` \
         와 같은 `apply_body_text_edit` 가 수행한다. issue_7866_replace_inherits_char_shapes 가 \
         저장·재열기 뒤 모양 보존을 검사한다.",
    ),
    (
        "commands/text_editing.rs",
        "insert_text_in_cell_by_path",
        Exempt::DelegatesTo("replace_text_in_cell_by_path"),
        "[#9398] 단일 칸은 insert_text_in_cell_native에 위임한다. 중첩 칸은 replace_text_in_cell_by_path가 변경한 구역의 raw_stream을 무효화한다.",
    ),
    (
        "commands/text_editing.rs",
        "delete_text_in_cell_by_path",
        Exempt::DelegatesTo("replace_text_in_cell_by_path"),
        "[#9398] 단일 칸은 delete_text_in_cell_native에 위임한다. 중첩 칸은 replace_text_in_cell_by_path가 변경한 구역의 raw_stream을 무효화한다.",
    ),
    (
        "commands/text_editing.rs",
        "insert_text_in_cell_native",
        Exempt::DelegatesTo("replace_text_in_cell_native_impl"),
        "얇은 래퍼 — 실제 삽입·무효화는 `_impl` 이 수행.",
    ),
    (
        "commands/page_extract.rs",
        "extract_page_range",
        Exempt::DelegatesTo("delete_paragraph_native"),
        "[#3565] 지우는 일은 전부 문단 삭제 뮤테이터에 위임하고, 그쪽이 손댄 구역의 \
         `raw_stream` 을 무효화한다. 한 문단도 지우지 않은 구역은 원본이 그대로 \
         유효하므로 통과를 남기는 것이 맞다.",
    ),
    (
        "commands/text_editing.rs",
        "insert_text_in_cell_native_deferred_pagination",
        Exempt::DelegatesTo("replace_text_in_cell_native_impl"),
        "페이지네이션 지연 플래그만 다른 래퍼 — 본체는 `_impl`.",
    ),
    (
        "commands/text_editing.rs",
        "replace_text_in_cell_native_deferred_pagination",
        Exempt::DelegatesTo("replace_text_in_cell_native_impl"),
        "원자 치환 래퍼 — 실제 치환·무효화는 `_impl` 이 수행.",
    ),
    (
        "commands/text_editing.rs",
        "delete_text_in_cell_native",
        Exempt::DelegatesTo("delete_text_in_cell_native_impl"),
        "얇은 래퍼 — 실제 삭제·무효화는 `_impl` 이 수행.",
    ),
    (
        "commands/text_editing.rs",
        "delete_text_in_cell_native_deferred_pagination",
        Exempt::DelegatesTo("delete_text_in_cell_native_impl"),
        "페이지네이션 지연 플래그만 다른 래퍼 — 본체는 `_impl`.",
    ),
    (
        "queries/field_query.rs",
        "set_field_value_by_name",
        Exempt::DelegatesTo("set_field_value_by_name_at"),
        "첫 occurrence를 선택하는 호환 래퍼. 실제 필드 치환·section raw_stream 무효화는 occurrence 경로가 수행.",
    ),
    (
        "queries/rendering.rs",
        "set_section_def_native",
        Exempt::DelegatesTo("apply_section_def_json"),
        "JSON 파싱·적용은 공통 헬퍼가 담당.",
    ),
    (
        "queries/rendering.rs",
        "set_section_def_all_native",
        Exempt::DelegatesTo("apply_section_def_json"),
        "전 구역 루프 — 구역별 적용·무효화는 공통 헬퍼가 담당.",
    ),
    (
        "queries/search_query.rs",
        "replace_text_native",
        Exempt::DelegatesTo("delete_text_native"),
        "삭제 + 삽입 조합. 두 뮤테이터가 각각 무효화한다.",
    ),
    (
        "queries/search_query.rs",
        "replace_one_native",
        Exempt::DelegatesTo("delete_text_native"),
        "검색 후 삭제 + 삽입 조합. 두 뮤테이터가 각각 무효화한다.",
    ),
    (
        "queries/search_query.rs",
        "replace_all_native",
        Exempt::DelegatesTo("replace_matches_native"),
        "[#3395] 전량 치환 몸통이 공통 헬퍼로 이관됨. 무효화(`raw_stream = None`)는 헬퍼가 수행.",
    ),
    (
        "queries/search_query.rs",
        "replace_nth_native",
        Exempt::DelegatesTo("replace_matches_native"),
        "[#3395] k번째 매치 치환 — replace_all_native 와 같은 공통 헬퍼에 위임. 무효화는 헬퍼가 수행.",
    ),
    (
        "queries/field_query.rs",
        "insert_click_here_field_at_cursor",
        Exempt::DelegatesTo("insert_click_here_field_at"),
        "웹한글컨트롤 커서 좌표(list/para/pos)를 구역·문단·글자 번호로 옮겨 넘길 뿐이다. \
         삽입과 무효화는 본문 경로(`insert_click_here_field_at`)와 셀 경로 \
         (`insert_click_here_field_at_by_path`)가 한다.",
    ),
    (
        "queries/hwpctrl_sets.rs",
        "apply_char_format_at_cursor",
        Exempt::DelegatesTo("apply_char_format_native"),
        "좌표만 옮긴다(코드 유닛 → 글자 번호). 서식 적용과 무효화는 본문 경로 \
         (`apply_char_format_native`)와 셀 경로(`apply_char_format_in_cell_by_path`)가 한다.",
    ),
    (
        "queries/hwpctrl_sets.rs",
        "split_para_at_cursor",
        Exempt::DelegatesTo("split_paragraph_native"),
        "좌표만 옮긴다(코드 유닛 → 글자 번호). 가르기와 무효화는 본문 경로 \
         (`split_paragraph_native`)와 셀 경로(`split_paragraph_in_cell_by_path`)가 한다.",
    ),
    (
        "commands/table_ops.rs",
        "delete_table_control_native",
        Exempt::DelegatesTo("delete_control_native_impl"),
        "표만 받는지 검사하고 넘긴다. 지우기와 무효화는 `delete_control_native_impl` 이 한다.",
    ),
    (
        "commands/table_ops.rs",
        "delete_control_native",
        Exempt::DelegatesTo("delete_control_native_impl"),
        "갈래 검사 없이 넘길 뿐이다. 지우기와 무효화는 `delete_control_native_impl` 이 한다.",
    ),
    (
        "queries/hwpctrl_sets.rs",
        "delete_control_at",
        Exempt::DelegatesTo("delete_control_native"),
        "본문 문단 번호를 구역·문단으로 풀어 넘길 뿐이다. 지우기와 무효화는 아래가 한다.",
    ),
    (
        "queries/hwpctrl_sets.rs",
        "insert_text_at_cursor",
        Exempt::DelegatesTo("insert_text_native"),
        "좌표만 옮긴다(코드 유닛 → 글자 번호). 끼우기와 무효화는 본문 경로 \
         (`insert_text_native`)와 셀 경로(`insert_text_in_cell_by_path`)가 한다.",
    ),
    (
        "queries/hwpctrl_sets.rs",
        "table_merge_at_cursor",
        Exempt::DelegatesTo("merge_table_cells_native"),
        "리스트 아이디를 구역·문단·컨트롤·행·열로 풀어 넘길 뿐이다. 합치는 것과 무효화는 \
         `merge_table_cells_native` 가 한다.",
    ),
    (
        "queries/hwpctrl_sets.rs",
        "table_edit_at_cursor",
        Exempt::DelegatesTo("insert_table_row_native"),
        "리스트 아이디를 구역·문단·컨트롤·행·열로 풀어 넘길 뿐이다. 표를 고치는 것과 무효화는 \
         `insert_table_row_native`·`delete_table_row_native` 같은 표 편집 API 가 한다.",
    ),
    (
        "queries/hwpctrl_sets.rs",
        "delete_at_cursor",
        Exempt::DelegatesTo("delete_text_native"),
        "좌표만 옮긴다(코드 유닛 → 글자 번호). 삭제와 무효화는 본문 경로 \
         (`delete_text_native`)와 셀 경로(`delete_range_in_cell_by_path`)가 한다.",
    ),
    (
        "queries/hwpctrl_sets.rs",
        "apply_para_format_at_cursor",
        Exempt::DelegatesTo("apply_para_format_native"),
        "리스트 아이디를 구역·문단으로 풀어 넘길 뿐이다. 서식 적용과 무효화는 본문 경로 \
         (`apply_para_format_native`)와 셀 경로(`apply_para_format_in_cell_native`)가 한다.",
    ),
    (
        "commands/paragraph_format_path.rs",
        "apply_para_format_in_cell_by_path",
        Exempt::DelegatesTo("set_cell_para_shape_id_by_path"),
        "#7637: 중첩 셀은 문단 모양 ID 적용 함수가 구역 raw_stream을 무효화한다. \
         깊이 1은 직접 무효화하는 apply_para_format_in_cell_native에 위임한다. \
         두 저장 경로는 nested-paragraph-format의 실제 WASM HWP/HWPX 왕복으로 검증한다.",
    ),
    // ── 판정 보류 ──────────────────────────────────────────────────────────
    (
        "commands/document.rs",
        "reflow_linesegs_on_demand",
        Exempt::Pending,
        "[#2724 3.4] wasm 공개 API `reflowLinesegs`. `para.line_segs` 를 재작성하지만 \
         `raw_stream` 을 비우지 않아 `raw_stream` 보유 문서에서는 보정이 저장되지 않는다. \
         다만 docstring 이 효과를 렌더 기준으로 서술하고, studio 는 #2527 이후 이 API 를 \
         호출하지 않아 관측된 유실이 없다. 구역 전체 재직렬화(FIX-4 계열) 위험이 있어 \
         추정으로 고치지 않고 지속성 계약 확정까지 보류한다.",
    ),
    (
        "queries/bookmark_query.rs",
        "add_bookmark_at_native",
        Exempt::DelegatesTo("bookmark_edited"),
        "보통 책갈피를 넣은 뒤 주소 공통 후처리에 맡긴다. 그 helper가 구역 raw_stream을 비우고 다시 조판한다(바탕쪽은 구역 정의도 옮긴다).",
    ),
    (
        "queries/bookmark_query.rs",
        "insert_index_mark_native",
        Exempt::DelegatesTo("insert_index_mark_by_path_native"),
        "본문 색인 삽입을 경로 공통 편집으로 위임한다.",
    ),
    (
        "queries/bookmark_query.rs",
        "insert_index_mark_by_path_native",
        Exempt::DelegatesTo("bookmark_edited"),
        "색인 삽입 뒤 공통 편집 후처리가 구역 raw_stream을 비우고 다시 조판한다.",
    ),
    (
        "queries/bookmark_query.rs",
        "remove_index_mark_native",
        Exempt::DelegatesTo("remove_index_mark_by_path_native"),
        "본문 색인 삭제를 경로 공통 편집으로 위임한다.",
    ),
    (
        "queries/bookmark_query.rs",
        "remove_index_mark_by_path_native",
        Exempt::DelegatesTo("bookmark_edited"),
        "색인 삭제 뒤 공통 편집 후처리가 구역 raw_stream을 비우고 다시 조판한다.",
    ),
    (
        "queries/bookmark_query.rs",
        "add_block_bookmark_native",
        Exempt::DelegatesTo("bookmark_edited"),
        "블록 책갈피를 넣은 뒤 주소 공통 후처리에 맡긴다. 그 helper가 구역 raw_stream을 비우고 다시 조판한다(바탕쪽은 구역 정의도 옮긴다).",
    ),
    (
        "queries/bookmark_query.rs",
        "rename_bookmark_at_native",
        Exempt::DelegatesTo("bookmark_edited"),
        "책갈피 이름을 바꾼 뒤 주소 공통 후처리에 맡긴다. 그 helper가 구역 raw_stream을 비우고 다시 조판한다(바탕쪽은 구역 정의도 옮긴다).",
    ),
    (
        "queries/bookmark_query.rs",
        "delete_bookmark_at_native",
        Exempt::DelegatesTo("bookmark_edited"),
        "책갈피를 지운 뒤 주소 공통 후처리에 맡긴다. 그 helper가 구역 raw_stream을 비우고 다시 조판한다(바탕쪽은 구역 정의도 옮긴다).",
    ),
];
