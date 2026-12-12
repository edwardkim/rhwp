part of 'native_gpu_smoke_test.dart';

class _ScrollDocuments extends MobileDocuments {
  _ScrollDocuments(this.directory, this.file);

  final Directory directory;
  File? file;

  @override
  Future<Directory> dataDirectory() async => directory;

  @override
  Future<({String path, String name})?> takePending() async {
    final pending = file;
    file = null;
    return pending == null ? null : (path: pending.path, name: '스크롤 검증.hwpx');
  }
}

Future<File> _writeScrollFixture(Directory directory) async {
  final writer = await NativeDocument.connect(
    await NativeOwnerTransport.connectBundled(),
  );
  const start = {
    'section': 0,
    'paragraph': 0,
    'scalarOffset': 0,
    'cellPath': <Object>[],
  };
  try {
    await writer.newDocument();
    if (!writer.info!.editing) {
      await writer.request('beginEdit', {
        'selection': {'anchor': start, 'focus': start},
      });
    }
    await writer.request('pasteText', {
      'text': [
        'Scroll Marker ABCDEFG',
        '한글 문서 편집 검사',
        'Tap here to edit',
        ...List<String>.filled(146, ''),
        '마지막 쪽',
      ].join('\n'),
    });
    expect(writer.info!.pageCount, greaterThanOrEqualTo(3));
    final save = await writer.prepareSave('hwpx');
    try {
      return await File('${directory.path}/document.hwpx')
          .writeAsBytes(save.bytes);
    } finally {
      await writer.cancelSave(save);
    }
  } finally {
    await writer.dispose();
  }
}

Future<void> _checkDocumentScroll(
  WidgetTester tester,
  IntegrationTestWidgetsFlutterBinding binding,
) async {
  final root = await const MobileDocuments().dataDirectory();
  final directory = await root.createTemp('document-scroll-');
  final proof = <String, Object?>{};
  try {
    await SystemChannels.textInput.invokeMethod<void>('TextInput.hide');
    final fixture = await _writeScrollFixture(directory);
    await tester.pumpWidget(
      MobileApp(documents: _ScrollDocuments(directory, fixture)),
    );
    final viewport = find.byType(NativePagedDocumentView);
    final output = find.byType(NativeTextureView);
    final ready = find.byKey(const ValueKey('nativeViewportReady'));
    await waitFor(
      tester,
      () =>
          ready.evaluate().isNotEmpty &&
          output.evaluate().isNotEmpty &&
          tester.widget<NativeTextureView>(output).controller.canDisplay,
    );
    final view = tester.widget<NativePagedDocumentView>(viewport);
    final pages = view.controller!;
    final doc = view.document;
    final gpu = tester.widget<NativeTextureView>(output).controller;
    final id = gpu.textureId;
    final body = find.byType(NativeEditorView);
    final rect = tester.getRect(body);
    final dpr = tester.view.devicePixelRatio;
    final geometry = tester.widget<NativeEditorView>(body).pageViewports![0]!;
    Future<Rect> caretAt(int paragraph, int offset) async {
      final reply = await doc.request('caretRect', {
        'position': {
          'section': 0,
          'paragraph': paragraph,
          'scalarOffset': offset,
          'cellPath': <Object>[],
        },
      });
      return geometry.caret(reply['caret'] as Map).shift(rect.topLeft);
    }

    final first = await caretAt(0, 0), last = await caretAt(0, 20);
    final marker = first.expandToInclude(last).inflate(2);
    expect(rect.contains(marker.center), isTrue);
    proof['markerPhysicalBounds'] = [
      (marker.left * dpr).floor(),
      (marker.top * dpr).floor(),
      (marker.right * dpr).ceil(),
      (marker.bottom * dpr).ceil(),
    ];
    final point = (await caretAt(2, 4)).centerLeft;
    if (Platform.isAndroid) await binding.convertFlutterSurfaceToImage();
    await tester.pump();
    await binding.takeScreenshot('document-before-edit');
    final presentation = Platform.isIOS
        ? find.byType(UiKitView)
        : find.byType(Texture);
    final targetSize = tester.getSize(presentation.first);
    final memberIds = List<int>.of(gpu.tileTextureIds);
    if (Platform.isIOS) {
      final report = pages.rendererStatus!;
      final frame = report['lastGpuFrame'] as Map;
      expect(report['output'], 'metalView');
      expect(frame['backend'], 'metalGanesh');
      expect(frame['metalDevice'], isNotEmpty);
      expect(frame['simulator'], isA<bool>());
      expect(frame['wholeFrameReadbacks'], 0);
      expect(frame['revision'], doc.info!.revision);
      proof['metalBeforeEdit'] = frame;
    }
    await tester.tapAt(point);
    await waitFor(
      tester,
      () => (doc.info!.selection?['focus'] as Map?)?['paragraph'] == 2,
    );
    // Exercise the keyboard resize even on test devices with a hardware
    // keyboard. Leave a real software keyboard's reported inset in place.
    final systemInset = tester.view.viewInsets.bottom;
    final simulated = systemInset == 0;
    if (simulated) {
      tester.view.viewInsets = FakeViewPadding(
        bottom: (tester.view.physicalSize.height * .32).roundToDouble(),
      );
    }
    await tester.pump();
    await waitFor(tester, () => tester.getSize(body).height < rect.height);
    expect(gpu.textureId, id);
    expect(gpu.tileTextureIds, memberIds);
    if (Platform.isIOS) {
      expect(presentation, findsNWidgets(gpu.useTileGroups ? 2 : 1));
      final ids = gpu.useTileGroups ? memberIds : [id];
      expect(
        tester
            .widgetList<UiKitView>(presentation)
            .map((view) => (view.creationParams as Map)['handle']),
        ids,
      );
    } else {
      expect(tester.widget<Texture>(presentation).textureId, id);
    }
    expect(tester.getSize(presentation.first), targetSize);
    expect(
      find.byKey(const ValueKey('rhwp-native-texture-cover')),
      findsNothing,
    );
    await binding.takeScreenshot('document-edit-active');
    proof.addAll({
      'textureId': id,
      'keyboardInsetSource': simulated ? 'test' : 'platform',
      'bodyHeightBefore': rect.height,
      'bodyHeightEditing': tester.getSize(body).height,
      'textureHeight': targetSize.height,
    });
    if (simulated) tester.view.resetViewInsets();
    FocusManager.instance.primaryFocus?.unfocus();
    await SystemChannels.textInput.invokeMethod<void>('TextInput.hide');
    await waitFor(
      tester,
      () => tester.getSize(body).height >= rect.height - 1 && gpu.canDisplay,
    );

    final layout = tester.widget<NativeTextureView>(output).documentViewport!;
    pages.scrollTo(layout.pageTop(1) - 110);
    final fileMenu = find.byTooltip('파일').hitTestable();
    await waitFor(
      tester,
      () => gpu.canDisplay && fileMenu.evaluate().isNotEmpty,
    );
    final count = doc.info!.pageCount;
    // Text.semanticsLabel is also available when TalkBack isn't running.
    bool shows(int page) => find
        .byWidgetPredicate(
          (w) => w is Text && w.semanticsLabel == '현재 $page쪽, 전체 $count쪽',
        )
        .evaluate()
        .isNotEmpty;
    expect(shows(1), isTrue);
    final finger = await tester.startGesture(tester.getCenter(body));
    try {
      await finger.moveBy(const Offset(0, -40));
      await tester.pump();
      await finger.moveBy(const Offset(0, -130));
      await waitFor(
        tester,
        () =>
            shows(2) &&
            find.byTooltip('상단 도구 표시').hitTestable().evaluate().isNotEmpty,
      );
      expect(fileMenu, findsNothing);
      proof['pageWhileHeld'] = pages.currentPage + 1;
      if (Platform.isIOS) {
        // Cached tiles move immediately. Do not submit a new Metal snapshot
        // on every input frame and race the native keyboard/selection owner.
        expect(
          tester.widget<NativeTextureView>(output).documentViewport,
          isNull,
        );
      }
      await binding.takeScreenshot('document-scroll-held');
      await finger.moveBy(const Offset(0, 178));
      await waitFor(tester, () => shows(1) && fileMenu.evaluate().isNotEmpty);
      proof['reversePageWhileHeld'] = pages.currentPage + 1;
      proof['chromeRestoredBeforeLift'] = true;
    } finally {
      await finger.up();
    }
    if (Platform.isIOS) {
      final revision = doc.info!.revision;
      await doc.request('pasteText', {'text': 'Metal 편집'});
      await waitFor(
        tester,
        () =>
            gpu.canDisplay &&
            gpu.mobilePublishedFrame['revision'] == doc.info!.revision &&
            doc.info!.revision > revision,
      );
      proof['metalAfterEdit'] = gpu.mobilePublishedFrame;
    }
    proof['passed'] = true;
  } finally {
    tester.view.resetViewInsets();
    await tester.pumpWidget(const SizedBox.shrink());
    await tester.pump();
    binding.reportData = {...?binding.reportData, 'documentUi': proof};
    await directory.delete(recursive: true);
  }
}
