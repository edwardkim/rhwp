import 'dart:typed_data';
import 'dart:ui' as ui;

import 'package:rhwp_native_reference/rhwp_native_flutter.dart';

Future<ui.Image?> renderMobileEquationPreview(
  Future<NativeWorkerTransport> Function() connect,
  Map<String, Object?> equation,
) async {
  final scratch = await NativeDocument.connect(await connect());
  try {
    await scratch.newDocument();
    const caret = {
      'section': 0,
      'paragraph': 0,
      'scalarOffset': 0,
      'cellPath': <Object?>[],
    };
    await scratch.request('beginEdit', {
      'selection': {'anchor': caret, 'focus': caret},
    });
    await scratch.request('executeCommand', {
      'command': {'command': 'insertEquation', ...equation},
    });
    final page = await scratch.pageSize(0);
    final frame = await scratch.renderRegion(
      page: 0,
      x: 0,
      y: 0,
      width: page.width,
      height: page.height,
      scale: 1,
    );
    if (frame == null) return null;
    final cropped = _cropEquation(frame);
    return cropped == null ? null : await decodeNativeRasterFrame(cropped);
  } finally {
    await scratch.dispose();
  }
}

NativeRasterFrame? _cropEquation(NativeRasterFrame frame) {
  final pixels = frame.pixels;
  var left = frame.width;
  var right = -1;
  var top = frame.height;
  var bottom = -1;
  for (var y = 0; y < frame.height; y++) {
    for (var x = 0; x < frame.width; x++) {
      final color = y * frame.stride + x * 4;
      if (pixels[color + 3] == 0 ||
          pixels[color] == 255 &&
              pixels[color + 1] == 255 &&
              pixels[color + 2] == 255) {
        continue;
      }
      if (x < left) left = x;
      if (x > right) right = x;
      if (y < top) top = y;
      bottom = y;
    }
  }
  if (right < left) return null;
  final width = right - left + 1;
  final height = bottom - top + 1;
  final stride = width * 4;
  final crop = Uint8List(stride * height);
  for (var row = 0; row < height; row++) {
    crop.setRange(
      row * stride,
      (row + 1) * stride,
      pixels,
      (top + row) * frame.stride + left * 4,
    );
  }
  return NativeRasterFrame(
    pixels: crop,
    width: width,
    height: height,
    stride: stride,
    originX: 0,
    originY: 0,
    scale: frame.scale,
    stamp: frame.stamp,
  );
}
