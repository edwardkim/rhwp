import 'dart:io';

import 'package:flutter/foundation.dart';
import 'package:flutter/material.dart';
import 'package:rhwp_native_reference/rhwp_native.dart';

import 'mobile_cell_formatting.dart';
import 'mobile_documents.dart';
import 'mobile_equation_dialog.dart';
import 'mobile_object_inspector.dart';
import 'mobile_object_layout.dart';
import 'mobile_shape_appearance.dart';

class MobilePicturePoint {
  const MobilePicturePoint(this.page, this.x, this.y);

  final int page;
  final double x;
  final double y;
}

Future<void> insertMobilePicture(
  BuildContext context,
  NativeDocument document,
  MobileDocuments documents,
) async {
  final checkpoint = await document.refreshInfo();
  final selection = checkpoint.selection;
  final focus = selection?['focus'];
  if (focus is! Map ||
      focus['cellPath'] is List && (focus['cellPath'] as List).isNotEmpty) {
    throw const FormatException('본문에 커서를 놓은 뒤 그림을 넣어 주세요.');
  }
  final limit = document.transport.capabilities['maxPictureBytes'];
  if (limit is! int || limit <= 0) {
    throw const FormatException('그림 넣기를 사용할 수 없습니다.');
  }
  if (!context.mounted) return;
  final picked = await documents.pickImage();
  if (picked == null) return;
  final file = File(picked.path);
  try {
    if (!context.mounted) return;
    final length = await file.length();
    if (length < 1 || length > limit) {
      throw const FormatException('그림 파일은 비어 있지 않은 16 MiB 이하여야 합니다.');
    }
    final bytes = await file.readAsBytes();
    if (bytes.length != length) {
      throw const FormatException('읽는 중 그림 파일 크기가 바뀌었습니다.');
    }
    await document.insertPicture(bytes, checkpoint);
  } finally {
    try {
      await file.delete();
    } on FileSystemException {
      // The temporary file can also be removed by the operating system.
    }
  }
}

Future<void> editMobileTable(
  BuildContext context,
  NativeDocument document, {
  required int page,
  MobileObjectInspectorController? inspector,
}) async {
  final checkpoint = await document.refreshInfo();
  final focus = checkpoint.selection?['focus'];
  if (!_topLevelCell(focus)) {
    throw const FormatException('속성을 볼 표의 셀에 커서를 놓아 주세요.');
  }
  if (!context.mounted) return;
  await _tableAtPosition(
    context,
    document,
    checkpoint,
    page,
    focus as Map,
    inspector: inspector,
  );
}

bool _topLevelCell(Object? position) =>
    position is Map &&
    position['cellPath'] is List &&
    (position['cellPath'] as List).length == 1;

Future<bool> _tableAtPosition(
  BuildContext context,
  NativeDocument document,
  NativeDocumentInfo checkpoint,
  int page,
  Map position, {
  MobilePicturePoint? point,
  MobileObjectInspectorController? inspector,
}) async {
  final reply = await document.request('tableObject', {
    'page': page,
    'position': position,
  }, checkpoint);
  _expectObject(reply, 'tableObject', checkpoint, page);
  final table = reply['table'];
  if (table is! Map ||
      table['properties'] is! Map ||
      table['address'] is! Map) {
    throw const FormatException('표 속성을 읽을 수 없습니다.');
  }
  // A text hit can snap to the nearest cell even outside the table.
  if (point != null) {
    final bounds = table['bounds'];
    if (bounds is! Map ||
        !Rect.fromLTWH(
          (bounds['x'] as num).toDouble(),
          (bounds['y'] as num).toDouble(),
          (bounds['width'] as num).toDouble(),
          (bounds['height'] as num).toDouble(),
        ).contains(Offset(point.x, point.y))) {
      return false;
    }
  }
  if (!context.mounted) return false;
  final properties = Map<String, Object?>.from(table['properties'] as Map);
  final edit = await _tableProperties(
    context,
    properties,
    inspector: inspector,
    dimensions: '${table['rowCount']}행 × ${table['columnCount']}열',
    onCells: document.supportsCellRangeFormatting
        ? () => editMobileCellBlock(
            context,
            document,
            checkpoint,
            page,
            Map<String, Object?>.from(position),
          )
        : null,
    onGrid: document.supportsTableGridEditing && table['editable'] == true
        ? () => editMobileTableGrid(
            context,
            document,
            checkpoint,
            page,
            Map<String, Object?>.from(position),
          )
        : null,
    editable: table['editable'] == true,
    canResize: table['canResize'] == true,
    canDelete:
        document.transport.capabilities['deleteTableAndPictureObjects'] ==
            true &&
        table['canDelete'] == true,
  );
  if (edit == null || !context.mounted) return true;
  // Size and property edits require a caret in the target table. Deletion
  // takes its own position and records the live selection for undo.
  final deleting = edit.command == 'deleteTableObject';
  if (!checkpoint.editing || !deleting) {
    await document.request(checkpoint.editing ? 'setSelection' : 'beginEdit', {
      'selection': {'anchor': position, 'focus': position},
    }, checkpoint);
  }
  await document.request('executeCommand', {
    'command': {
      'command': edit.command,
      if (deleting) 'position': position else 'table': table['address'],
      ...edit.fields,
    },
  }, checkpoint);
  return true;
}

Future<void> editMobileTableSelection(
  BuildContext context,
  NativeDocument document,
  NativeDocumentInfo checkpoint,
  int page,
  Map<String, Object?> position, {
  MobileObjectInspectorController? inspector,
}) async {
  if (_topLevelCell(position)) {
    await _tableAtPosition(
      context,
      document,
      checkpoint,
      page,
      position,
      inspector: inspector,
    );
  }
}

Future<bool> editMobileObjectAt(
  BuildContext context,
  NativeDocument document,
  MobilePicturePoint point, {
  required NativeDocumentInfo checkpoint,
  MobileDocuments documents = const MobileDocuments(),
  MobileObjectInspectorController? inspector,
  Future<void> Function()? onEditText,
}) async {
  final capabilities = document.transport.capabilities;
  final drawn = await _drawingAt(
    document,
    checkpoint,
    point,
    allowLegacyDrawing: true,
  );
  if (drawn != null) {
    final object = drawn['object'];
    if (!context.mounted) return false;
    if (object != null) {
      if (object is! Map ||
          object['address'] is! Map ||
          object['properties'] is! Map) {
        throw const FormatException('개체 속성을 읽을 수 없습니다.');
      }
      await _editDrawingObject(
        context,
        document,
        checkpoint,
        object,
        onEditText,
        inspector: inspector,
      );
      return true;
    }
  }
  if (capabilities['pictureObjectProperties'] == true) {
    final picture = await _pictureAt(document, checkpoint, point, drawn);
    if (!context.mounted) return false;
    if (picture != null) {
      await _pictureProperties(
        context,
        document,
        documents,
        checkpoint,
        picture,
        inspector: inspector,
      );
      return true;
    }
  }
  if (capabilities['tableObjectProperties'] != true) return false;
  final Map<String, Object?> reply;
  try {
    reply = await document.request('hitTest', {
      'page': point.page,
      'x': point.x,
      'y': point.y,
    }, checkpoint);
  } on NativeCallException catch (error) {
    if (error.code == 'unsupported') return false;
    rethrow;
  }
  final hit = reply['hit'];
  final position = hit is Map ? hit['position'] : null;
  if (!context.mounted || !_topLevelCell(position)) return false;
  return _tableAtPosition(
    context,
    document,
    checkpoint,
    point.page,
    position as Map,
    point: point,
    inspector: inspector,
  );
}

Future<void> editMobilePicture(
  BuildContext context,
  NativeDocument document,
  MobilePicturePoint point, {
  MobileDocuments documents = const MobileDocuments(),
  MobileObjectInspectorController? inspector,
}) async {
  final checkpoint = await document.refreshInfo();
  final drawn = await _drawingAt(document, checkpoint, point);
  final picture = await _pictureAt(document, checkpoint, point, drawn);
  if (picture == null) throw const FormatException('속성을 볼 그림을 눌러 주세요.');
  if (!context.mounted) return;
  await _pictureProperties(
    context,
    document,
    documents,
    checkpoint,
    picture,
    inspector: inspector,
  );
}

Future<Map<String, Object?>?> _drawingAt(
  NativeDocument document,
  NativeDocumentInfo checkpoint,
  MobilePicturePoint point, {
  bool allowLegacyDrawing = false,
}) async {
  final caps = document.transport.capabilities;
  final location = {'page': point.page, 'x': point.x, 'y': point.y};
  if (caps['editableObjectAt'] == true) {
    final reply = await document.request(
      'editableObjectAt',
      location,
      checkpoint,
    );
    _expectObject(reply, 'editableObject', checkpoint, point.page);
    return reply;
  }
  if (!allowLegacyDrawing) return null;
  final includeShapes =
      caps['drawingObjectSelection'] == true &&
      caps['shapeObjectProperties'] == true;
  final includeEquations = caps['equationObjectProperties'] == true;
  if (!includeShapes && !includeEquations) return null;
  final hit = await document.request('pictureObjectAt', {
    ...location,
    if (includeShapes) 'includeShapes': true,
    if (includeEquations) 'includeEquations': true,
  }, checkpoint);
  _expectObject(hit, 'pictureObject', checkpoint, point.page);
  final equation = hit['equation'];
  if (includeEquations && equation != null) {
    if (equation is! Map ||
        equation['address'] is! Map ||
        equation['properties'] is! Map) {
      throw const FormatException('수식 속성을 읽을 수 없습니다.');
    }
    return {
      'object': {...equation, 'kind': 'equation'},
    };
  }
  final drawing = hit['shape'];
  if (drawing == null) return {'picture': hit['picture']};
  if (drawing is! Map || drawing['address'] is! Map) {
    throw const FormatException('도형 위치를 읽을 수 없습니다.');
  }
  final details = await document.request('shapeObject', {
    'address': drawing['address'],
  }, checkpoint);
  _expectTarget(details, 'shapeObject', checkpoint);
  final shape = details['shape'];
  if (shape is! Map ||
      shape['address'] is! Map ||
      shape['properties'] is! Map) {
    throw const FormatException('도형 속성을 읽을 수 없습니다.');
  }
  return {
    'object': {
      ...shape,
      'kind': 'shape',
      'properties': {
        ...shape['properties'] as Map,
        'shapeType': drawing['shapeType'],
      },
    },
  };
}

Future<Map?> _pictureAt(
  NativeDocument document,
  NativeDocumentInfo checkpoint,
  MobilePicturePoint point,
  Map<String, Object?>? drawn,
) async {
  final Object? picture;
  if (drawn?.containsKey('picture') == true) {
    picture = drawn!['picture'];
  } else {
    final address = drawn?['pictureAddress'];
    if (drawn != null && address == null) return null;
    final reply = await document.request(
      drawn == null ? 'pictureObjectAt' : 'pictureObject',
      {
        'page': point.page,
        if (drawn == null) ...{
          'x': point.x,
          'y': point.y,
        } else
          'address': address,
      },
      checkpoint,
    );
    _expectObject(reply, 'pictureObject', checkpoint, point.page);
    picture = reply['picture'];
  }
  if (picture == null) return null;
  if (picture is! Map ||
      picture['properties'] is! Map ||
      picture['address'] is! Map) {
    throw const FormatException('그림 속성을 읽을 수 없습니다.');
  }
  return picture;
}

enum _PictureAction { export, delete, layout, transform }

Future<void> _pictureProperties(
  BuildContext context,
  NativeDocument document,
  MobileDocuments documents,
  NativeDocumentInfo checkpoint,
  Map picture, {
  MobileObjectInspectorController? inspector,
}) async {
  final properties = picture['properties'] as Map;
  final originalWidth = _value(properties, 'originalWidth');
  final originalHeight = _value(properties, 'originalHeight');
  final width = _value(properties, 'width');
  final height = _value(properties, 'height');
  final caps = document.transport.capabilities;
  final maxDimension = caps['maxPictureObjectSize'];
  final address = Map<String, Object?>.from(picture['address'] as Map);
  final canResize =
      maxDimension is int && maxDimension > 0 && picture['canResize'] == true;
  final canDelete =
      caps['deleteTableAndPictureObjects'] == true &&
      picture['canDelete'] == true;
  final layout = properties['placement'];
  final caption = properties['caption'];
  final canUpdateLayout =
      caps['picturePlacement'] == true &&
      properties['locked'] != true &&
      (layout is Map || (caption is Map && caption['text'] is String));
  final transform = _readPictureTransform(properties);
  final canUpdateTransform = properties['locked'] == false && transform != null;
  // A picture's flags describe the object. A viewer also needs a supported
  // text position in its section before it can start an edit.
  final start =
      !checkpoint.editing &&
          (canResize || canDelete || canUpdateLayout || canUpdateTransform)
      ? await _viewerEditStart(document, checkpoint, address)
      : null;
  final canEdit = checkpoint.editing || start != null;
  _PictureAction? action;
  if (!context.mounted) return;
  final size = await _objectSize(
    context,
    inspector: inspector,
    title: '그림 속성',
    detail: [
      '원본 ${_mm(originalWidth)} × ${_mm(originalHeight)} mm',
      if (properties['treatAsChar'] is bool)
        properties['treatAsChar'] == true ? '글자처럼 취급' : '떠 있는 그림',
      if (properties['sizeProtect'] == true) '크기 보호',
      if (properties['locked'] == true) '개체 잠금',
    ].join('\n'),
    originalSize: (width: originalWidth, height: originalHeight),
    width: width,
    height: height,
    maximum: maxDimension is int ? maxDimension : 0,
    editable: canEdit && canResize,
    allowAspectLock: width > 0 && height > 0,
    extraControls: (close) => [
      if (canEdit && canUpdateLayout)
        TextButton(
          onPressed: () {
            action = _PictureAction.layout;
            close();
          },
          child: const Text('배치와 캡션'),
        ),
      if (canEdit && canUpdateTransform)
        TextButton(
          onPressed: () {
            action = _PictureAction.transform;
            close();
          },
          child: const Text('회전·반전·자르기'),
        ),
      if (caps['exportPictureOriginal'] == true)
        TextButton.icon(
          icon: const Icon(Icons.save_alt),
          label: const Text('원본 그림 내보내기'),
          onPressed: () {
            action = _PictureAction.export;
            close();
          },
        ),
      if (canEdit && canDelete)
        TextButton.icon(
          icon: const Icon(Icons.delete_outline),
          label: const Text('그림 삭제'),
          onPressed: () {
            action = _PictureAction.delete;
            close();
          },
        ),
    ],
  );
  if (!context.mounted || inspector?.isValid == false) return;
  if (action == _PictureAction.export) {
    inspector?.end();
    final original = await document.exportPictureOriginal(address, checkpoint);
    if (!context.mounted) return;
    final number = (address['control'] as int) + 1;
    final name = '그림 $number.${original.extension}';
    await documents.exportBytes(original.bytes, name, original.extension);
    return;
  }
  if (action == _PictureAction.layout || action == _PictureAction.transform) {
    final Map<String, Object?>? change;
    if (action == _PictureAction.layout) {
      change = await editMobileObjectLayout(
        context,
        inspector: inspector,
        title: '그림 배치와 캡션',
        placement: layout is Map ? Map<String, Object?>.from(layout) : null,
        caption: caption is Map && caption['text'] is String
            ? caption['text'] as String
            : null,
        offsetLimit: maxDimension is int && maxDimension > 0
            ? maxDimension
            : 200000,
      );
    } else if (transform != null) {
      final updated = await _editPictureTransform(
        context,
        transform,
        inspector: inspector,
        canRotate: picture['canResize'] == true,
      );
      change = updated == null ? null : {'transform': updated};
    } else {
      return;
    }
    if (change == null || !context.mounted) return;
    await _beginObjectEdit(document, checkpoint, address, viewerStart: start);
    await document.request('executeCommand', {
      'command': {
        'command': 'updatePictureObject',
        'picture': address,
        ...change,
      },
    }, checkpoint);
    return;
  }
  if (size == null && action != _PictureAction.delete) return;
  await _beginObjectEdit(document, checkpoint, address, viewerStart: start);
  await document.request('executeCommand', {
    'command': {
      'command': action == _PictureAction.delete
          ? 'deletePictureObject'
          : 'resizePictureObject',
      'picture': address,
      ...?size,
    },
  }, checkpoint);
}

const _pictureCropLabels = {
  'cropLeft': '왼쪽 자르기',
  'cropTop': '위쪽 자르기',
  'cropRight': '오른쪽 자르기',
  'cropBottom': '아래쪽 자르기',
};

typedef _PictureTransform = ({
  Map<String, Object?> values,
  int width,
  int height,
});

_PictureTransform? _readPictureTransform(Map properties) {
  final values = properties['transform'];
  final width = properties['cropExtentWidth'];
  final height = properties['cropExtentHeight'];
  if (values is! Map ||
      width is! int ||
      width < 0 ||
      height is! int ||
      height < 0 ||
      values['rotationAngle'] is! int ||
      values['horzFlip'] is! bool ||
      values['vertFlip'] is! bool ||
      _pictureCropLabels.keys.any((key) => values[key] is! int)) {
    return null;
  }
  return (
    values: {
      'rotationAngle': values['rotationAngle'],
      'horzFlip': values['horzFlip'],
      'vertFlip': values['vertFlip'],
      for (final key in _pictureCropLabels.keys) key: values[key],
    },
    width: width,
    height: height,
  );
}

Future<Map<String, Object?>?> _editPictureTransform(
  BuildContext context,
  _PictureTransform picture, {
  required bool canRotate,
  MobileObjectInspectorController? inspector,
}) {
  final form = GlobalKey<FormState>();
  final values = picture.values;
  final draft = Map<String, Object?>.of(values);
  final rotation = values['rotationAngle'] as int;
  final canCrop = picture.width > 0 && picture.height > 0;
  String? cropError;
  return presentMobileObjectForm<Map<String, Object?>>(
    context,
    inspector: inspector,
    builder: (context, close, side) => StatefulBuilder(
      builder: (context, setDialogState) {
        TextFormField crop(String key, String label) {
          final horizontal = key == 'cropLeft' || key == 'cropRight';
          final original = values[key] as int;
          final maximum = (horizontal ? picture.width : picture.height) - 1;
          int? units(String? text) => _units(text, original, 0, maximum);
          return TextFormField(
            initialValue: _mm(original),
            readOnly: !canCrop,
            keyboardType: const TextInputType.numberWithOptions(decimal: true),
            decoration: InputDecoration(labelText: '$label (mm)'),
            validator: (text) =>
                units(text) == null ? '0 이상 ${_mm(maximum)} 이하로 입력하세요.' : null,
            onSaved: canCrop ? (text) => draft[key] = units(text)! : null,
          );
        }

        return MobileObjectForm(
          side: side,
          title: const Text('그림 회전·반전·자르기'),
          dialogScrollsTitle: true,
          onClose: close,
          content: Form(
            key: form,
            child: Column(
              mainAxisSize: MainAxisSize.min,
              children: [
                TextFormField(
                  initialValue: '$rotation',
                  readOnly: !canRotate,
                  keyboardType: const TextInputType.numberWithOptions(
                    signed: true,
                  ),
                  decoration: const InputDecoration(labelText: '회전 각도 (°)'),
                  validator: (text) {
                    final angle = int.tryParse(text?.trim() ?? '');
                    return angle == rotation ||
                            angle != null && angle >= -360 && angle <= 360
                        ? null
                        : '-360 이상 360 이하의 정수를 입력하세요.';
                  },
                  onSaved: (text) =>
                      draft['rotationAngle'] = int.parse(text!.trim()),
                ),
                for (final (key, label) in [
                  ('horzFlip', '좌우 반전'),
                  ('vertFlip', '상하 반전'),
                ])
                  SwitchListTile(
                    contentPadding: EdgeInsets.zero,
                    title: Text(label),
                    value: draft[key] as bool,
                    onChanged: (value) =>
                        setDialogState(() => draft[key] = value),
                  ),
                for (final entry in _pictureCropLabels.entries)
                  crop(entry.key, entry.value),
                if (cropError != null)
                  Semantics(liveRegion: true, child: Text(cropError!)),
              ],
            ),
          ),
          actions: [
            TextButton(onPressed: close, child: const Text('취소')),
            FilledButton(
              onPressed: () {
                if (!form.currentState!.validate()) return;
                form.currentState!.save();
                final cropChanged = _pictureCropLabels.keys.any(
                  (key) => values[key] != draft[key],
                );
                if (cropChanged &&
                    ((draft['cropLeft'] as int) + (draft['cropRight'] as int) >=
                            picture.width ||
                        (draft['cropTop'] as int) +
                                (draft['cropBottom'] as int) >=
                            picture.height)) {
                  setDialogState(() => cropError = '자른 뒤에도 그림이 남도록 값을 줄여 주세요.');
                  return;
                }
                close(mapEquals(draft, values) ? null : draft);
              },
              child: const Text('적용'),
            ),
          ],
        );
      },
    ),
  );
}

Future<Map?> _viewerEditStart(
  NativeDocument document,
  NativeDocumentInfo checkpoint,
  Map address,
) async {
  final setup = await document.request('pageSetup', {
    'section': address['section'],
  }, checkpoint);
  final pageSetup = setup['pageSetup'];
  final start = pageSetup is Map ? pageSetup['startPosition'] : null;
  return start is Map ? start : null;
}

Future<void> _beginObjectEdit(
  NativeDocument document,
  NativeDocumentInfo checkpoint,
  Map address, {
  Map? viewerStart,
}) async {
  if (!checkpoint.editing) {
    final start =
        viewerStart ?? await _viewerEditStart(document, checkpoint, address);
    if (start == null) {
      throw const FormatException('개체를 편집할 본문 위치를 찾을 수 없습니다.');
    }
    await document.request('beginEdit', {
      'selection': {'anchor': start, 'focus': start},
    }, checkpoint);
  }
}

Future<void> _editDrawingObject(
  BuildContext context,
  NativeDocument document,
  NativeDocumentInfo checkpoint,
  Map object,
  Future<void> Function()? onEditText, {
  MobileObjectInspectorController? inspector,
}) async {
  final kind = object['kind'];
  final props = object['properties'] as Map;
  final editable = object['editable'] == true;
  final caps = document.transport.capabilities;
  final Map<String, Object?>? changes;
  final String command;
  if (kind == 'equation' && props['script'] == null && !editable) {
    await showDialog<void>(
      context: context,
      builder: (context) => AlertDialog(
        title: const Text('수식 속성'),
        content: Text(
          '스크립트가 편집 길이 제한을 초과합니다.\n글자 크기: ${_value(props, 'fontSize') / 100} pt',
        ),
        actions: [
          TextButton(
            onPressed: () => Navigator.pop(context),
            child: const Text('닫기'),
          ),
        ],
      ),
    );
    return;
  }
  if (kind == 'equation' && props['script'] is String) {
    final original = (
      script: props['script'] as String,
      fontSize: _value(props, 'fontSize'),
      color: null,
    );
    final result = await requestMobileEquation(
      context,
      caps,
      initial: original,
      readOnly: !editable,
    );
    if (result == null || result == original) return;
    command = 'updateEquationObject';
    changes = {
      if (result.script != original.script) 'script': result.script,
      if (result.fontSize != original.fontSize) 'fontSize': result.fontSize,
    };
  } else if (kind == 'shape') {
    command = 'updateShapeObject';
    final label = switch (props['shapeType']) {
      'rectangle' => '사각형',
      'ellipse' => '타원',
      'line' => '선',
      _ => '도형',
    };
    final width = _value(props, 'width'), height = _value(props, 'height');
    var editAppearance = false;
    var editText = false;
    var editPlacement = false;
    final placement = editable && caps['shapeObjectProperties'] == true
        ? readMobileObjectPlacement(props)
        : null;
    final canEditText =
        editable &&
        caps['shapeTextEditing'] == true &&
        object['canEditText'] == true;
    final size = await _objectSize(
      context,
      inspector: inspector,
      title: '도형 속성',
      detail: editable ? label : '$label · 읽기 전용',
      width: width,
      height: height,
      minimum: caps['minShapeSize'] as int? ?? 1,
      maximum: caps['maxShapeSize'] as int? ?? 0,
      editable: editable && props['sizeProtect'] != true,
      allowAspectLock: width > 0 && height > 0,
      extraControls: (close) => [
        if (editable && mobileShapeAppearanceAvailable(props))
          TextButton(
            onPressed: () {
              editAppearance = true;
              close();
            },
            child: const Text('선과 채우기'),
          ),
        if (placement != null)
          TextButton(
            onPressed: () {
              editPlacement = true;
              close();
            },
            child: const Text('도형 배치'),
          ),
        if (canEditText)
          TextButton(
            onPressed: () {
              editText = true;
              close();
            },
            child: const Text('글상자 편집'),
          ),
      ],
    );
    if (!context.mounted || inspector?.isValid == false) return;
    if (editText) {
      inspector?.end();
      final address = object['address'] as Map;
      await _beginObjectEdit(document, checkpoint, address);
      await document.request('executeCommand', {
        'command': {'command': 'editShapeText', 'shape': address},
      }, checkpoint);
      if (context.mounted) await onEditText?.call();
      return;
    }
    if (editPlacement) {
      final next = await editMobileObjectLayout(
        context,
        inspector: inspector,
        title: '도형 배치',
        placement: placement,
        offsetLimit: 200000,
        preserveImportedOffsets: true,
      );
      changes = (next?['placement'] as Map?)?.cast<String, Object?>();
    } else {
      changes = editAppearance
          ? await editMobileShapeAppearance(
              context,
              props,
              inspector: inspector,
              allowFillRemoval: caps['shapeFillRemoval'] == true,
              allowAdvancedFill: caps['shapeObjectProperties'] == true,
              allowGradientCreation: caps['shapeGradientFillCreation'] == true,
            )
          : size;
    }
  } else {
    throw const FormatException('지원되는 도형이나 수식을 선택해 주세요.');
  }
  if (changes == null || changes.isEmpty || !context.mounted) return;
  await _beginObjectEdit(document, checkpoint, object['address'] as Map);
  await document.request('executeCommand', {
    'command': {
      'command': command,
      kind as String: object['address'],
      'properties': changes,
    },
  }, checkpoint);
}

void _expectObject(
  Map<String, Object?> reply,
  String kind,
  NativeDocumentInfo checkpoint,
  int page,
) {
  _expectTarget(reply, kind, checkpoint);
  if (reply['fontGeneration'] != checkpoint.fontGeneration ||
      reply['page'] != page) {
    throw const FormatException('속성 조회 중 문서가 바뀌었습니다.');
  }
}

void _expectTarget(
  Map<String, Object?> reply,
  String kind,
  NativeDocumentInfo checkpoint,
) {
  final target = reply['target'];
  if (reply['kind'] != kind ||
      target is! Map ||
      target['documentId'] != checkpoint.documentId ||
      target['revision'] != checkpoint.revision) {
    throw const FormatException('속성 조회 중 문서가 바뀌었습니다.');
  }
}

const _maximumTableDimension = 0x7fffffff;
const _maximumTableMargin = 0x7fff;
const _millimetersPerUnit = 25.4 / 7200;
String _mm(int value) => (value * _millimetersPerUnit).toStringAsFixed(2);

int _value(Map properties, String key) {
  final value = properties[key];
  if (value is! int) throw const FormatException('개체 치수를 읽을 수 없습니다.');
  return value;
}

int? _units(String? text, int initial, int minimum, int maximum) {
  final input = text?.trim();
  if (input == _mm(initial)) return initial;
  final value = double.tryParse(input ?? '');
  if (value == null ||
      !value.isFinite ||
      value < 0 ||
      value > maximum * _millimetersPerUnit + 0.005) {
    return null;
  }
  final units = (value / _millimetersPerUnit).round();
  return units >= minimum && units <= maximum ? units : null;
}

typedef _TableEdit = ({String command, Map<String, Object?> fields});

enum _TableAction { properties, cells, grid, resize, delete }

Future<_TableEdit?> _tableProperties(
  BuildContext context,
  Map<String, Object?> current, {
  MobileObjectInspectorController? inspector,
  required String dimensions,
  required Future<void> Function()? onCells,
  required Future<void> Function()? onGrid,
  required bool editable,
  required bool canResize,
  required bool canDelete,
}) async {
  final width = _value(current, 'tableWidth');
  final height = _value(current, 'tableHeight');
  final choice = await presentMobileObjectForm<_TableAction>(
    context,
    inspector: inspector,
    builder: (context, close, side) {
      const title = Text('표 속성');
      final options = [
        Padding(
          padding: const EdgeInsets.symmetric(horizontal: 24),
          child: Text('$dimensions · ${_mm(width)} × ${_mm(height)} mm'),
        ),
        SimpleDialogOption(
          onPressed: () => close(_TableAction.properties),
          child: const Text('셀 간격, 여백 및 쪽 나눔'),
        ),
        if (onCells != null)
          SimpleDialogOption(
            onPressed: () => close(_TableAction.cells),
            child: const Text('셀 테두리와 배경'),
          ),
        if (onGrid != null)
          SimpleDialogOption(
            onPressed: () => close(_TableAction.grid),
            child: const Text('표 구조 편집'),
          ),
        if (canResize)
          SimpleDialogOption(
            onPressed: () => close(_TableAction.resize),
            child: const Text('표 크기 조절'),
          ),
        if (canDelete)
          SimpleDialogOption(
            onPressed: () => close(_TableAction.delete),
            child: const Text('표 삭제'),
          ),
      ];
      if (!side) return SimpleDialog(title: title, children: options);
      return MobileObjectForm(
        side: side,
        title: title,
        onClose: close,
        content: Column(
          crossAxisAlignment: CrossAxisAlignment.stretch,
          children: options,
        ),
      );
    },
  );
  if (choice == null || !context.mounted) return null;
  if (choice == _TableAction.cells) {
    inspector?.end();
    await onCells!();
    return null;
  }
  if (choice == _TableAction.grid) {
    inspector?.end();
    await onGrid!();
    return null;
  }
  if (choice == _TableAction.delete) {
    return (command: 'deleteTableObject', fields: <String, Object?>{});
  }
  if (choice == _TableAction.resize) {
    final size = await _objectSize(
      context,
      inspector: inspector,
      title: '표 크기 조절',
      detail: dimensions,
      width: width,
      height: height,
      maximum: _maximumTableDimension,
      editable: true,
    );
    return size == null ? null : (command: 'resizeTableObject', fields: size);
  }

  const fields = {
    'cellSpacing': '셀 간격',
    'paddingLeft': '셀 왼쪽 여백',
    'paddingRight': '셀 오른쪽 여백',
    'paddingTop': '셀 위쪽 여백',
    'paddingBottom': '셀 아래쪽 여백',
    'outerLeft': '표 바깥 왼쪽 여백',
    'outerRight': '표 바깥 오른쪽 여백',
    'outerTop': '표 바깥 위쪽 여백',
    'outerBottom': '표 바깥 아래쪽 여백',
  };
  final form = GlobalKey<FormState>();
  final margins = {for (final key in fields.keys) key: _value(current, key)};
  final changes = <String, Object?>{};
  final originalPageBreak = _value(current, 'pageBreak');
  var pageBreak = originalPageBreak;
  var repeatHeader = current['repeatHeader'] == true;
  const splits = ['나누지 않음', '셀 단위로 나눔', '글줄 단위로 나눔'];
  final result = await presentMobileObjectForm<Map<String, Object?>>(
    context,
    inspector: inspector,
    builder: (context, close, side) => StatefulBuilder(
      builder: (context, setDialogState) => MobileObjectForm(
        side: side,
        title: const Text('셀 간격, 여백 및 쪽 나눔'),
        onClose: close,
        content: Form(
          key: form,
          child: Column(
            mainAxisSize: MainAxisSize.min,
            children: [
              DropdownButtonFormField<int>(
                initialValue: pageBreak >= 0 && pageBreak < splits.length
                    ? pageBreak
                    : null,
                decoration: const InputDecoration(labelText: '쪽 경계에서'),
                items: [
                  for (final (index, label) in splits.indexed)
                    DropdownMenuItem(value: index, child: Text(label)),
                ],
                onChanged: !editable
                    ? null
                    : (value) {
                        if (value != null) {
                          setDialogState(() => pageBreak = value);
                        }
                      },
              ),
              SwitchListTile(
                contentPadding: EdgeInsets.zero,
                title: const Text('제목 줄 반복'),
                value: repeatHeader,
                onChanged: !editable
                    ? null
                    : (value) => setDialogState(() => repeatHeader = value),
              ),
              for (final entry in fields.entries)
                TextFormField(
                  initialValue: _mm(margins[entry.key]!),
                  readOnly: !editable,
                  keyboardType: const TextInputType.numberWithOptions(
                    decimal: true,
                  ),
                  decoration: InputDecoration(labelText: '${entry.value} (mm)'),
                  validator: (text) =>
                      _units(
                            text,
                            margins[entry.key]!,
                            0,
                            _maximumTableMargin,
                          ) ==
                          null
                      ? '0 이상 ${_mm(_maximumTableMargin)} 이하로 입력하세요.'
                      : null,
                  onSaved: (text) {
                    final original = margins[entry.key]!;
                    final units = _units(
                      text,
                      original,
                      0,
                      _maximumTableMargin,
                    )!;
                    if (units != original) changes[entry.key] = units;
                  },
                ),
            ],
          ),
        ),
        actions: [
          TextButton(onPressed: close, child: Text(editable ? '취소' : '닫기')),
          if (editable)
            FilledButton(
              onPressed: () {
                if (!form.currentState!.validate()) return;
                form.currentState!.save();
                if (pageBreak != originalPageBreak) {
                  changes['pageBreak'] = pageBreak;
                }
                if (repeatHeader != current['repeatHeader']) {
                  changes['repeatHeader'] = repeatHeader;
                }
                close(changes);
              },
              child: const Text('적용'),
            ),
        ],
      ),
    ),
  );
  if (result == null || result.isEmpty) return null;
  return (command: 'setTableObjectProperties', fields: {'properties': result});
}

Future<Map<String, Object?>?> _objectSize(
  BuildContext context, {
  MobileObjectInspectorController? inspector,
  required String title,
  required String detail,
  required int width,
  required int height,
  required int maximum,
  int minimum = 1,
  required bool editable,
  bool allowAspectLock = false,
  List<Widget> Function(MobileObjectFormClose<Map<String, Object?>>)?
  extraControls,
  ({int width, int height})? originalSize,
}) async {
  final widthField = TextEditingController(text: _mm(width));
  final heightField = TextEditingController(text: _mm(height));
  final form = GlobalKey<FormState>();
  var keepAspect = allowAspectLock;
  int? exactWidth = width, exactHeight = height;
  var ratioWidth = width, ratioHeight = height;
  final canRestore =
      editable &&
      originalSize != null &&
      originalSize.width > 0 &&
      originalSize.width <= maximum &&
      originalSize.height > 0 &&
      originalSize.height <= maximum;
  try {
    return await presentMobileObjectForm<Map<String, Object?>>(
      context,
      inspector: inspector,
      builder: (context, close, side) => StatefulBuilder(
        builder: (context, setDialogState) {
          TextFormField dimension({
            required String label,
            required TextEditingController input,
            required TextEditingController paired,
            required int original,
            required bool horizontal,
          }) => TextFormField(
            controller: input,
            readOnly: !editable,
            keyboardType: const TextInputType.numberWithOptions(decimal: true),
            decoration: InputDecoration(labelText: '$label (mm)'),
            validator: (text) {
              final units =
                  (horizontal ? exactWidth : exactHeight) ??
                  _units(text, original, minimum, maximum);
              // A horizontal or vertical imported line can retain a zero axis.
              return units == original ||
                      units != null && units >= minimum && units <= maximum
                  ? null
                  : '${_mm(minimum)} 이상 ${_mm(maximum)} 이하로 입력하세요.';
            },
            onChanged: (text) {
              if (horizontal) {
                exactWidth = null;
              } else {
                exactHeight = null;
              }
              if (!keepAspect) return;
              final changed = _units(text, original, minimum, maximum);
              if (changed != null) {
                final pairedValue = horizontal
                    ? (changed * ratioHeight / ratioWidth).round()
                    : (changed * ratioWidth / ratioHeight).round();
                if (horizontal) {
                  exactHeight = pairedValue;
                } else {
                  exactWidth = pairedValue;
                }
                paired.text = _mm(pairedValue);
              }
            },
          );
          return MobileObjectForm(
            side: side,
            title: Text(title),
            onClose: close,
            content: Form(
              key: form,
              child: Column(
                mainAxisSize: MainAxisSize.min,
                crossAxisAlignment: CrossAxisAlignment.start,
                children: [
                  Text(detail),
                  dimension(
                    label: '너비',
                    input: widthField,
                    paired: heightField,
                    original: width,
                    horizontal: true,
                  ),
                  dimension(
                    label: '높이',
                    input: heightField,
                    paired: widthField,
                    original: height,
                    horizontal: false,
                  ),
                  if (canRestore)
                    TextButton(
                      onPressed: () {
                        ratioWidth = originalSize.width;
                        ratioHeight = originalSize.height;
                        exactWidth = ratioWidth;
                        exactHeight = ratioHeight;
                        widthField.text = _mm(ratioWidth);
                        heightField.text = _mm(ratioHeight);
                      },
                      child: const Text('원본 크기로'),
                    ),
                  if (allowAspectLock && editable)
                    CheckboxListTile(
                      contentPadding: EdgeInsets.zero,
                      title: const Text('가로세로 비율 유지'),
                      value: keepAspect,
                      onChanged: (value) =>
                          setDialogState(() => keepAspect = value == true),
                    ),
                  ...?extraControls?.call(close),
                ],
              ),
            ),
            actions: [
              TextButton(onPressed: close, child: Text(editable ? '취소' : '닫기')),
              if (editable)
                FilledButton(
                  onPressed: () {
                    if (!form.currentState!.validate()) return;
                    final newWidth =
                        exactWidth ??
                        _units(widthField.text, width, minimum, maximum)!;
                    final newHeight =
                        exactHeight ??
                        _units(heightField.text, height, minimum, maximum)!;
                    close(
                      newWidth == width && newHeight == height
                          ? null
                          : {
                              if (newWidth != width) 'width': newWidth,
                              if (newHeight != height) 'height': newHeight,
                            },
                    );
                  },
                  child: const Text('적용'),
                ),
            ],
          );
        },
      ),
    );
  } finally {
    widthField.dispose();
    heightField.dispose();
  }
}
