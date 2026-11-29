import 'package:flutter/material.dart';

enum MobileToolbarAction {
  open('문서 열기', Icons.folder_open_outlined),
  save('저장', Icons.save_outlined),
  undo('실행 취소', Icons.undo),
  redo('다시 실행', Icons.redo),
  cut('잘라내기', Icons.content_cut),
  copy('복사', Icons.content_copy),
  paste('붙여넣기', Icons.content_paste),
  find('찾기 및 바꾸기', Icons.search),
  bold('굵게', Icons.format_bold),
  italic('기울임', Icons.format_italic),
  underline('밑줄', Icons.format_underline),
  fontSize('글자 크기', Icons.format_size),
  paragraphAlignment('문단 정렬', Icons.format_align_left),
  zoomOut('축소', Icons.zoom_out),
  zoomIn('확대', Icons.zoom_in),
  fitWidth('너비 맞춤', Icons.fit_screen_outlined),
  fitPage('쪽 맞춤', Icons.description_outlined),
  actualSize('실제 크기 (100%)', Icons.center_focus_strong_outlined);

  const MobileToolbarAction(this.label, this.icon);

  final String label;
  final IconData icon;
  ValueKey<String> get key => ValueKey('mobileTabletToolbar.$name');
}

class MobileTabletToolbar extends StatelessWidget {
  const MobileTabletToolbar({
    super.key,
    required this.onAction,
    required this.enabled,
    this.disabledActions = const {},
    this.selectedActions = const {},
    this.zoomPercent,
  });

  final ValueChanged<MobileToolbarAction> onAction;
  final bool enabled;
  final Set<MobileToolbarAction> disabledActions;
  final Set<MobileToolbarAction> selectedActions;
  final int? zoomPercent;

  static const _file = [MobileToolbarAction.open, MobileToolbarAction.save];
  static const _history = [MobileToolbarAction.undo, MobileToolbarAction.redo];
  static const _clipboard = [
    MobileToolbarAction.cut,
    MobileToolbarAction.copy,
    MobileToolbarAction.paste,
  ];
  static const _format = [
    MobileToolbarAction.bold,
    MobileToolbarAction.italic,
    MobileToolbarAction.underline,
    MobileToolbarAction.fontSize,
    MobileToolbarAction.paragraphAlignment,
  ];
  static const _fit = [
    MobileToolbarAction.fitWidth,
    MobileToolbarAction.fitPage,
    MobileToolbarAction.actualSize,
  ];

  @override
  Widget build(BuildContext context) {
    final theme = Theme.of(context);
    final colors = theme.colorScheme;
    final buttonStyle = IconButton.styleFrom(
      fixedSize: const Size.square(44),
      minimumSize: Size.zero,
      padding: EdgeInsets.zero,
      tapTargetSize: MaterialTapTargetSize.shrinkWrap,
      shape: RoundedRectangleBorder(borderRadius: BorderRadius.circular(8)),
    );

    Widget button(MobileToolbarAction action) {
      final selected = selectedActions.contains(action);
      return IconButton(
        key: action.key,
        tooltip: action.label,
        iconSize: 20,
        style: selected
            ? buttonStyle.copyWith(
                backgroundColor: WidgetStateProperty.resolveWith(
                  (states) => states.contains(WidgetState.disabled)
                      ? null
                      : colors.secondaryContainer,
                ),
              )
            : buttonStyle,
        isSelected: selected,
        icon: Icon(action.icon),
        onPressed: enabled && !disabledActions.contains(action)
            ? () => onAction(action)
            : null,
      );
    }

    Widget divider() => SizedBox(
      width: 12,
      height: 28,
      child: VerticalDivider(width: 12, color: colors.outlineVariant),
    );

    Widget panel(List<List<Widget>> groups) => Row(
      mainAxisSize: MainAxisSize.min,
      children: [
        for (final (index, group) in groups.indexed) ...[
          if (index != 0) divider(),
          ...group,
        ],
      ],
    );

    final percent = zoomPercent;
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
            child: Padding(
              padding: const EdgeInsets.symmetric(horizontal: 8, vertical: 4),
              child: FocusTraversalGroup(
                child: Wrap(
                  spacing: 12,
                  runSpacing: 2,
                  children: [
                    panel([
                      _file.map(button).toList(),
                      _history.map(button).toList(),
                      _clipboard.map(button).toList(),
                      [button(MobileToolbarAction.find)],
                    ]),
                    panel([
                      _format.map(button).toList(),
                      [
                        button(MobileToolbarAction.zoomOut),
                        if (percent != null)
                          SizedBox(
                            width: 46,
                            child: Text(
                              '$percent%',
                              textAlign: TextAlign.center,
                              maxLines: 1,
                              overflow: TextOverflow.fade,
                              softWrap: false,
                              style: theme.textTheme.labelMedium,
                            ),
                          ),
                        button(MobileToolbarAction.zoomIn),
                      ],
                      _fit.map(button).toList(),
                    ]),
                  ],
                ),
              ),
            ),
          ),
        ),
      ),
    );
  }
}
