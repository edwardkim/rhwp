import 'package:flutter/material.dart';

import 'mobile_character_slots.dart';
import 'mobile_markup.dart';

bool supportsMobileObjectProperties(Map<String, Object?> capabilities) =>
    capabilities['editableObjectAt'] == true ||
    capabilities['pictureObjectProperties'] == true ||
    capabilities['tableObjectProperties'] == true;

enum MobileToolbarAction {
  open('문서 열기', Icons.folder_open_outlined),
  save('저장', Icons.save_outlined),
  undo('실행 취소', Icons.undo),
  redo('다시 실행', Icons.redo),
  cut('잘라내기', Icons.content_cut),
  copy('복사', Icons.content_copy),
  paste('붙여넣기', Icons.content_paste),
  find('찾기 및 바꾸기', Icons.search, capability: 'workerTextSearch'),
  selectAll('모두 선택', Icons.select_all),
  newDocument('새 문서', Icons.note_add_outlined),
  saveAs('다른 이름으로 저장', Icons.save_as_outlined),
  pdf('PDF로 내보내기', Icons.picture_as_pdf_outlined, capability: 'livePdfExport'),
  print('인쇄', Icons.print_outlined, capability: 'livePdfExport'),
  markup('HTML·Word로 내보내기', Icons.file_download_outlined),
  fontName(
    '글꼴',
    Icons.font_download_outlined,
    capability: 'characterFontColorFormatting',
    formatOption: 'fontName',
  ),
  fontSize('글자 크기', Icons.format_size, formatOption: 'fontSize'),
  characterSlots('언어별 글자 모양', Icons.translate, formatOption: 'characterSlots'),
  bold('굵게', Icons.format_bold, formatOption: 'bold'),
  italic(
    '기울임',
    Icons.format_italic,
    capability: 'characterDecorationFormatting',
    formatOption: 'italic',
  ),
  underline(
    '밑줄',
    Icons.format_underline,
    capability: 'characterDecorationFormatting',
    formatOption: 'underline',
  ),
  strikethrough(
    '취소선',
    Icons.strikethrough_s,
    capability: 'characterDecorationFormatting',
    formatOption: 'strikethrough',
  ),
  textColor(
    '글자색',
    Icons.format_color_text,
    capability: 'characterFontColorFormatting',
    formatOption: 'textColor',
  ),
  highlight(
    '형광펜',
    Icons.border_color_outlined,
    capability: 'characterHighlightFormatting',
    formatOption: 'shadeColor',
  ),
  paragraphAlignment(
    '문단 정렬',
    Icons.format_align_left,
    formatOption: 'alignment',
  ),
  paragraphStyle(
    '문단 양식',
    Icons.format_list_bulleted,
    capability: 'paragraphStyles',
  ),
  objectProperties('개체 속성', Icons.tune),
  table('표 삽입', Icons.table_chart_outlined, capability: 'createTable'),
  symbol('문자표', Icons.emoji_symbols, capability: 'worker'),
  equation('수식 삽입', Icons.functions, capability: 'insertEquation'),
  shape('도형 삽입', Icons.category_outlined, capability: 'insertShape'),
  insertPicture('그림 삽입', Icons.image_outlined, capability: 'insertPicture'),
  resizeTable(
    '표 속성',
    Icons.table_rows_outlined,
    capability: 'tableObjectProperties',
  ),
  resizePicture(
    '그림 크기',
    Icons.aspect_ratio_outlined,
    capability: 'pictureObjectProperties',
  ),
  previousPage('이전 쪽', Icons.chevron_left),
  nextPage('다음 쪽', Icons.chevron_right),
  zoomOut('축소', Icons.zoom_out),
  zoomIn('확대', Icons.zoom_in),
  fitWidth('너비 맞춤', Icons.fit_screen_outlined),
  fitPage('쪽 맞춤', Icons.description_outlined),
  actualSize('실제 크기 (100%)', Icons.center_focus_strong_outlined),
  pageSetup('쪽 설정', Icons.settings_outlined, capability: 'pageSetup'),
  pageColumns(
    '다단 설정',
    Icons.view_column_outlined,
    capability: 'pageLayoutCommands',
  ),
  pageBreak(
    '쪽 나누기',
    Icons.insert_page_break_outlined,
    capability: 'pageLayoutCommands',
  ),
  columnBreak(
    '단 나누기',
    Icons.segment_outlined,
    capability: 'pageLayoutCommands',
  ),
  hyperlink('하이퍼링크', Icons.link, capability: 'insertDocumentReferences'),
  bookmark(
    '책갈피',
    Icons.bookmark_border,
    capability: 'insertDocumentReferences',
  ),
  footnote('각주', Icons.notes, capability: 'insertDocumentReferences'),
  header('머리말', Icons.vertical_align_top, capability: 'headerFooterEdit'),
  footer('꼬리말', Icons.vertical_align_bottom, capability: 'headerFooterEdit'),
  readPage(
    '현재 쪽 읽기',
    Icons.record_voice_over_outlined,
    capability: 'accessibilityPageSnapshots',
  );

  const MobileToolbarAction(
    this.label,
    this.icon, {
    this.capability,
    this.formatOption,
  });

  final String label;
  final IconData icon;
  final String? capability;
  final String? formatOption;
  ValueKey<String> get key => ValueKey('mobileTabletToolbar.$name');

  bool isSupported(Map<String, Object?> capabilities) {
    if (this == objectProperties) {
      return supportsMobileObjectProperties(capabilities);
    }
    if (this == characterSlots &&
        !mobileCharacterSlotsSupported(capabilities)) {
      return false;
    }
    if (this == markup) return supportsMobileMarkup(capabilities);
    final feature = capability;
    return (feature == null || capabilities[feature] == true) &&
        (formatOption == null ||
            capabilities['basicTextFormatting'] == true &&
                capabilities['selectionFormatting'] == true);
  }
}

enum _ToolbarGroup {
  edit('편집', [
    MobileToolbarAction.open,
    MobileToolbarAction.save,
    MobileToolbarAction.objectProperties,
    MobileToolbarAction.undo,
    MobileToolbarAction.redo,
    MobileToolbarAction.find,
    MobileToolbarAction.cut,
    MobileToolbarAction.copy,
    MobileToolbarAction.paste,
    MobileToolbarAction.selectAll,
    MobileToolbarAction.newDocument,
    MobileToolbarAction.saveAs,
    MobileToolbarAction.pdf,
    MobileToolbarAction.print,
    MobileToolbarAction.markup,
  ]),
  format('서식', [
    MobileToolbarAction.fontName,
    MobileToolbarAction.fontSize,
    MobileToolbarAction.characterSlots,
    MobileToolbarAction.bold,
    MobileToolbarAction.italic,
    MobileToolbarAction.underline,
    MobileToolbarAction.paragraphAlignment,
    MobileToolbarAction.paragraphStyle,
    MobileToolbarAction.textColor,
    MobileToolbarAction.highlight,
    MobileToolbarAction.strikethrough,
  ]),
  insert('삽입', [
    MobileToolbarAction.table,
    MobileToolbarAction.symbol,
    MobileToolbarAction.equation,
    MobileToolbarAction.shape,
    MobileToolbarAction.insertPicture,
    MobileToolbarAction.header,
    MobileToolbarAction.footer,
    MobileToolbarAction.resizeTable,
    MobileToolbarAction.resizePicture,
    MobileToolbarAction.pageBreak,
    MobileToolbarAction.columnBreak,
    MobileToolbarAction.hyperlink,
    MobileToolbarAction.bookmark,
    MobileToolbarAction.footnote,
  ]),
  view('보기', [
    MobileToolbarAction.previousPage,
    MobileToolbarAction.nextPage,
    MobileToolbarAction.zoomOut,
    MobileToolbarAction.zoomIn,
    MobileToolbarAction.fitWidth,
    MobileToolbarAction.fitPage,
    MobileToolbarAction.actualSize,
    MobileToolbarAction.pageSetup,
    MobileToolbarAction.pageColumns,
    MobileToolbarAction.readPage,
  ]);

  const _ToolbarGroup(this.label, this.actions);

  final String label;
  final List<MobileToolbarAction> actions;
}

class MobileTabletToolbar extends StatefulWidget {
  const MobileTabletToolbar({
    super.key,
    required this.onAction,
    required this.enabled,
    this.capabilities,
    this.disabledActions = const {},
    this.selectedActions = const {},
    this.pageIndicator,
  });

  final ValueChanged<MobileToolbarAction> onAction;
  final bool enabled;
  final Map<String, Object?>? capabilities;
  final Set<MobileToolbarAction> disabledActions;
  final Set<MobileToolbarAction> selectedActions;
  final Widget? pageIndicator;

  @override
  State<MobileTabletToolbar> createState() => _MobileTabletToolbarState();
}

class _MobileTabletToolbarState extends State<MobileTabletToolbar> {
  static const _targetSize = 44.0;
  _ToolbarGroup _group = _ToolbarGroup.edit;

  bool _isSupported(MobileToolbarAction action) =>
      widget.capabilities == null || action.isSupported(widget.capabilities!);

  bool _isEnabled(MobileToolbarAction action) =>
      widget.enabled && !widget.disabledActions.contains(action);

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final selectedGroup = _group.actions.any(_isSupported)
        ? _group
        : _ToolbarGroup.edit;
    final actions = selectedGroup.actions.where(_isSupported).toList();
    final actionStyle = IconButton.styleFrom(
      fixedSize: const Size.square(_targetSize),
      minimumSize: Size.zero,
      padding: EdgeInsets.zero,
      tapTargetSize: MaterialTapTargetSize.shrinkWrap,
    );

    Widget actionButton(MobileToolbarAction action) {
      final selected = widget.selectedActions.contains(action);
      return IconButton(
        key: action.key,
        tooltip: action.label,
        iconSize: 20,
        style: selected
            ? actionStyle.copyWith(
                backgroundColor: WidgetStateProperty.resolveWith(
                  (states) => states.contains(WidgetState.disabled)
                      ? null
                      : colors.secondaryContainer,
                ),
              )
            : actionStyle,
        isSelected: selected,
        icon: Icon(action.icon),
        onPressed: _isEnabled(action) ? () => widget.onAction(action) : null,
      );
    }

    Widget groupButton(_ToolbarGroup group) {
      final selected = group == selectedGroup;
      return Semantics(
        selected: selected,
        child: TextButton(
          onPressed: () => setState(() => _group = group),
          style: TextButton.styleFrom(
            minimumSize: const Size(_targetSize, _targetSize),
            padding: const EdgeInsets.symmetric(horizontal: 8),
            tapTargetSize: MaterialTapTargetSize.shrinkWrap,
            backgroundColor: selected ? colors.secondaryContainer : null,
            foregroundColor: selected
                ? colors.onSecondaryContainer
                : colors.onSurfaceVariant,
            shape: RoundedRectangleBorder(
              borderRadius: BorderRadius.circular(8),
            ),
          ),
          child: Text(group.label, maxLines: 1),
        ),
      );
    }

    Widget overflow(List<MobileToolbarAction> hidden) => PopupMenuButton(
      tooltip: '도구 더 보기',
      enabled: widget.enabled,
      requestFocus: false,
      padding: EdgeInsets.zero,
      icon: const Icon(Icons.more_horiz, size: 20),
      style: actionStyle,
      onSelected: widget.onAction,
      itemBuilder: (context) => [
        for (final action in hidden)
          PopupMenuItem(
            key: action.key,
            value: action,
            enabled: _isEnabled(action),
            child: Row(
              children: [
                Icon(action.icon, size: 20),
                const SizedBox(width: 12),
                Flexible(child: Text(action.label)),
              ],
            ),
          ),
      ],
    );

    return TextFieldTapRegion(
      child: Semantics(
        container: true,
        explicitChildNodes: true,
        label: '문서 도구 모음',
        child: Material(
          color: colors.surfaceContainer,
          child: DecoratedBox(
            decoration: BoxDecoration(
              border: Border(bottom: BorderSide(color: colors.outlineVariant)),
            ),
            child: SizedBox(
              height: 48,
              child: Padding(
                padding: const EdgeInsets.symmetric(horizontal: 8),
                child: FocusTraversalGroup(
                  child: LayoutBuilder(
                    builder: (context, constraints) => Row(
                      children: [
                        ConstrainedBox(
                          constraints: BoxConstraints(
                            maxWidth: constraints.maxWidth * .48,
                          ),
                          child: SingleChildScrollView(
                            scrollDirection: Axis.horizontal,
                            child: Row(
                              mainAxisSize: MainAxisSize.min,
                              children: [
                                for (final group in _ToolbarGroup.values)
                                  if (group.actions.any(_isSupported))
                                    groupButton(group),
                              ],
                            ),
                          ),
                        ),
                        VerticalDivider(
                          width: 12,
                          indent: 10,
                          endIndent: 10,
                          color: colors.outlineVariant,
                        ),
                        Expanded(
                          child: LayoutBuilder(
                            builder: (context, limits) {
                              final slots = (limits.maxWidth / _targetSize)
                                  .floor();
                              final hasOverflow = actions.length > slots;
                              final visible = (hasOverflow ? slots - 1 : slots)
                                  .clamp(0, actions.length);
                              return Row(
                                children: [
                                  ...actions.take(visible).map(actionButton),
                                  if (hasOverflow && slots > 0)
                                    overflow(actions.skip(visible).toList()),
                                ],
                              );
                            },
                          ),
                        ),
                        if (widget.pageIndicator case final indicator?)
                          ConstrainedBox(
                            constraints: BoxConstraints(
                              maxWidth: constraints.maxWidth * .19,
                            ),
                            child: indicator,
                          ),
                      ],
                    ),
                  ),
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
