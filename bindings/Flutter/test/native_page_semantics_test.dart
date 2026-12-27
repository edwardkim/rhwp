// 합성 계약: 보이는 쪽의 글이 읽기 전용·편집 뷰의 Semantics에 노출되는지 검사한다.
// 실제 문서의 조판 좌표나 TalkBack·VoiceOver 발화를 측정하지 않는다.
import 'dart:typed_data';

import 'package:flutter/material.dart';
import 'package:flutter/rendering.dart';
import 'package:flutter_test/flutter_test.dart';
import 'package:rhwp_native_reference/rhwp_native_flutter.dart';
import 'package:rhwp_native_reference/src/native_page_semantics.dart';

import 'native_document_view_test.dart' show pumpUntil;
import 'native_multipage_view_test.dart' show PagedTransport, advance;

class PageTextTransport extends PagedTransport {
  bool supported = true;

  /// Paragraphs of each page; one page per entry.
  List<List<String>> body = [
    ['휴가 신청서', '생년월일', '생년월일'],
    ['둘째 쪽 😀 본문'],
    ['셋째 쪽'],
  ];
  int batch = 100;

  /// Regions of the first page and per-paragraph metadata.
  List<Map<String, Object?>>? semantics;
  Map<int, Map<String, Object?>> structure = {};
  final reads = <Map>[];

  @override
  Map<String, Object?> get capabilities => {
    ...super.capabilities,
    if (supported) 'accessibilityPageTextRanges': true,
    if (semantics != null) 'accessibilitySemantics': true,
    'formControls': true,
  };

  @override
  Future<Map<String, Object?>> hostRequest(
    Map<String, Object?> request, {
    Uint8List? data,
  }) async {
    final command = request['command'] as Map?;
    final options = command?['request'] as Map?;
    if (command?['op'] != 'accessibility' || options?['page'] == null) {
      return super.hostRequest(request, data: data);
    }
    reads.add(options!);
    final page = options['page']! as int, start = options['nodeOffset']! as int;
    final id = ++serial;
    final all = body[page], end = (start + batch).clamp(0, all.length);
    completions.add({
      'ok': true,
      'requestId': id,
      'kind': 'accessibility',
      'snapshot': {
        'revision': revision,
        'fontGeneration': fontGeneration,
        'page': page,
        'nodes': [
          for (var i = start; i < end; i++)
            {
              'text': all[i],
              'start': {
                'section': 0,
                'paragraph': i,
                'scalarOffset': 0,
                'cellPath': <Object?>[],
              },
              if (page == 0) ...?structure[i],
              'textComplete': true,
              'pageBounds': [
                {
                  'page': page,
                  'x': 20.0,
                  'y': 30.0 * i,
                  'width': 100.0,
                  'height': 12.0,
                },
              ],
              if (all[i] == '생년월일')
                'cellLayout': {
                  'row': i,
                  'column': 0,
                  'rowCount': 3,
                  'columnCount': 4,
                },
            },
        ],
        if (page == 0 && start == 0 && options['includeSemantics'] == true)
          'regions': semantics,
        'limitations': [if (end < all.length) 'nodeLimit'],
        if (end < all.length) 'nextNodeOffset': end,
      },
    });
    return {'ok': true, 'requestId': id};
  }
}

List<SemanticsNode> nodes(WidgetTester tester) {
  final result = <SemanticsNode>[];
  void visit(SemanticsNode node) {
    result.add(node);
    for (final child in node.debugListChildrenInOrder(
      DebugSemanticsDumpOrder.traversalOrder,
    )) {
      visit(child);
    }
  }

  visit(
    tester.binding.renderViews.first.owner!.semanticsOwner!.rootSemanticsNode!,
  );
  return result;
}

List<String> labels(WidgetTester tester) => [
  for (final node in nodes(tester))
    if (node.label.isNotEmpty) node.label,
];

void main() {
  Future<(PageTextTransport, NativeDocument, NativePagedViewportController)>
  show(
    WidgetTester tester, {
    bool editable = false,
    void Function(PageTextTransport)? configure,
  }) async {
    final transport = PageTextTransport();
    configure?.call(transport);
    final document = await NativeDocument.connect(transport);
    final opened = document.newDocument();
    await pumpUntil(tester, () => document.info != null);
    await opened;
    final controller = NativePagedViewportController();
    await tester.pumpWidget(
      MaterialApp(
        home: Center(
          child: SizedBox(
            width: 300,
            height: 200,
            child: NativePagedDocumentView(
              document: document,
              controller: controller,
              editable: editable,
            ),
          ),
        ),
      ),
    );
    addTearDown(() async {
      controller.dispose();
    });
    await advance(tester);
    return (transport, document, controller);
  }

  Future<void> close(WidgetTester tester, NativeDocument document) async {
    await tester.pumpWidget(const SizedBox());
    await advance(tester, 20);
    await document.dispose();
  }

  testWidgets('a read-only view exposes the visible paragraphs and cells', (
    tester,
  ) async {
    final (transport, document, _) = await show(tester);
    final all = labels(tester);
    expect(all.where((l) => l.contains('생년월일') || l == '휴가 신청서'), [
      '휴가 신청서',
      '생년월일',
      '생년월일',
    ]);
    expect(all, contains('3쪽 중 1쪽'));
    final cells = nodes(tester).where((n) => n.label == '생년월일').toList();
    expect(cells.map((n) => n.hint), ['표 2행 1열', '표 3행 1열']);
    expect(cells.first.rect.size, const Size(100, 12));
    // A read-only paragraph offers no edit action.
    expect(
      cells.first.getSemanticsData().hasAction(SemanticsAction.tap),
      isFalse,
    );
    expect(transport.reads.map((r) => r['page']).toSet(), {0});
    await close(tester, document);
  });

  testWidgets('the text layer leaves touches to the editor below it', (
    tester,
  ) async {
    final (_, document, _) = await show(tester, editable: true);
    final layer = find.byType(NativePageSemantics);
    final hits = tester.hitTestOnBinding(tester.getCenter(layer));
    final painted = tester.renderObject(
      find.descendant(of: layer, matching: find.byType(CustomPaint)),
    );
    expect(hits.path.map((entry) => entry.target), isNot(contains(painted)));
    await close(tester, document);
  });

  testWidgets('scrolling exposes the next page and drops the previous one', (
    tester,
  ) async {
    final (transport, document, controller) = await show(tester);
    controller.jumpToPage(1);
    await advance(tester);
    expect(labels(tester), contains('둘째 쪽 😀 본문'));
    expect(transport.reads.any((r) => r['page'] == 1), isTrue);
    controller.jumpToPage(2);
    await advance(tester);
    expect(labels(tester), contains('셋째 쪽'));
    expect(labels(tester), isNot(contains('휴가 신청서')));
    await close(tester, document);
  });

  testWidgets('a scroll action moves a read-only document forward and back', (
    tester,
  ) async {
    final (_, document, controller) = await show(tester);
    final owner = tester.binding.renderViews.first.owner!.semanticsOwner!;
    int body() =>
        nodes(tester).firstWhere((n) => n.label.startsWith('문서 본문')).id;
    owner.performAction(body(), SemanticsAction.scrollUp);
    await advance(tester);
    expect(controller.scrollOffset, closeTo(160, .1));
    owner.performAction(body(), SemanticsAction.scrollDown);
    await advance(tester);
    expect(controller.scrollOffset, 0);
    await close(tester, document);
  });

  testWidgets('a page beyond one batch is read to its end exactly once', (
    tester,
  ) async {
    final (transport, document, _) = await show(
      tester,
      configure: (t) => t
        ..batch = 2
        ..body = [
          ['가', '나', '다', '라', '마'],
          [''],
          [''],
        ],
    );
    expect(labels(tester).where((l) => l.length == 1).toList(), [
      '가',
      '나',
      '다',
      '라',
      '마',
    ]);
    expect(
      transport.reads.where((r) => r['page'] == 0).map((r) => r['nodeOffset']),
      [0, 2, 4],
    );
    expect(labels(tester).where((l) => l.contains('읽어 드리지 못하는')), isEmpty);
    await close(tester, document);
  });

  testWidgets('an unsupported host keeps its previous requests', (
    tester,
  ) async {
    final (transport, document, _) = await show(
      tester,
      configure: (t) => t.supported = false,
    );
    expect(transport.reads, isEmpty);
    expect(find.byType(NativePagedDocumentView), findsOneWidget);
    await close(tester, document);
  });

  testWidgets('form controls expose their state and accepted changes', (
    tester,
  ) async {
    final handle = tester.ensureSemantics();
    final changes = <(Map, Map)>[];
    final transport = PageTextTransport();
    var at = 0;
    Map<String, Object?> form(String label, Map<String, Object?> state) => {
      'kind': 'form',
      'key': 'object:$label',
      'nodeIndex': 0,
      'label': label,
      'items': <Object?>[],
      'pageBounds': [
        {'x': 20.0, 'y': 12.0 * at, 'width': 50.0, 'height': 10.0},
      ],
      'anchor': {
        'position': {
          'section': 0,
          'paragraph': 0,
          'scalarOffset': 0,
          'cellPath': <Object?>[],
        },
        'control': at++,
        'inline': true,
      },
      'form': {
        'enabled': true,
        'readOnly': false,
        'password': false,
        'multiLine': false,
        ...state,
      },
    };
    transport.semantics = [
      form('동의', {'type': 'checkBox', 'value': 1}),
      form('남', {'type': 'radioButton', 'value': 0}),
      form('지역', {
        'type': 'comboBox',
        'text': '나',
        'items': ['가', '나'],
      }),
      form('이름', {'type': 'edit', 'text': '홍'}),
      form('잠김', {'type': 'checkBox', 'value': 0, 'enabled': false}),
    ];
    final document = await NativeDocument.connect(transport);
    final opened = document.newDocument();
    await pumpUntil(tester, () => document.info != null);
    await opened;
    await tester.pumpWidget(
      MaterialApp(
        home: NativePageSemantics(
          document: document,
          pages: {
            0: NativePageViewport.fit(
              const NativePageSize(300, 200),
              const Size(300, 200),
            ),
          },
          pageCount: 1,
          onForm: (anchor, change) => changes.add((anchor, change)),
        ),
      ),
    );
    await advance(tester);
    SemanticsNode node(String label) =>
        nodes(tester).firstWhere((node) => node.label == label);
    expect(
      node('동의').getSemanticsData(),
      isSemantics(
        hasCheckedState: true,
        isChecked: true,
        hasEnabledState: true,
        isEnabled: true,
        hasTapAction: true,
      ),
    );
    expect(
      node('남').getSemanticsData(),
      isSemantics(hasCheckedState: true, isInMutuallyExclusiveGroup: true),
    );
    expect(
      node('이름').getSemanticsData(),
      isSemantics(isTextField: true, value: '홍'),
    );
    final locked = node('잠김').getSemanticsData();
    expect(locked.hasAction(SemanticsAction.tap), isFalse);
    final owner = tester.binding.renderViews.first.owner!.semanticsOwner!;
    owner.performAction(node('동의').id, SemanticsAction.tap);
    owner.performAction(node('남').id, SemanticsAction.tap);
    owner.performAction(node('지역').id, SemanticsAction.decrease);
    expect(
      node('지역').getSemanticsData().hasAction(SemanticsAction.increase),
      isFalse,
    );
    owner.performAction(node('이름').id, SemanticsAction.setText, '길동');
    expect(
      [for (final (anchor, change) in changes) '${anchor['control']} $change'],
      ['0 {value: 0}', '1 {value: 1}', '2 {text: 가}', '3 {text: 길동}'],
    );
    handle.dispose();
    await close(tester, document);
  });

  testWidgets('regions are read in order and inline objects inside the line', (
    tester,
  ) async {
    final handle = tester.ensureSemantics();
    Map<String, Object?> region(
      String kind,
      int nodeIndex, {
      String? label,
      List<String> items = const [],
      (int, int)? inline,
    }) {
      final bounds = [
        {'x': 20.0, 'y': 5.0, 'width': 50.0, 'height': 10.0},
      ];
      return {
        'kind': kind,
        'key': '$kind:$nodeIndex',
        'nodeIndex': nodeIndex,
        'label': ?label,
        'pageBounds': bounds,
        'items': [
          for (final text in items)
            {'kind': 'paragraph', 'text': text, 'pageBounds': bounds},
        ],
        if (inline != null)
          'anchor': {
            'position': {
              'section': 0,
              'paragraph': inline.$1,
              'scalarOffset': inline.$2,
              'cellPath': <Object?>[],
            },
            'control': 0,
            'inline': true,
          },
      };
    }

    final (transport, _, _) = await show(
      tester,
      configure: (transport) => transport
        ..body = [
          ['제목', '가😀나다'],
        ]
        ..structure = {
          0: {'headingLevel': 1, 'marker': '1.'},
        }
        ..semantics = [
          region('header', 0, items: ['머리글']),
          region('picture', 1, label: '월별 매출'),
          region('equation', 2, label: 'x over y', inline: (1, 2)),
          region('noteReference', 2, label: '1)', inline: (1, 4)),
          region('footer', 2, items: ['- 1 -']),
        ],
    );
    expect(transport.reads.first['includeSemantics'], isTrue);
    final read = labels(tester);
    final start = read.indexOf('머리글');
    expect(read.sublist(start, start + 5), [
      '머리글',
      '1. 제목',
      '월별 매출',
      '가😀 x over y 나다1)',
      '- 1 -',
    ]);
    final all = nodes(tester);
    expect(
      all.firstWhere((node) => node.label == '월별 매출').getSemanticsData(),
      isSemantics(isImage: true, hint: '그림'),
    );
    expect(
      all.firstWhere((node) => node.label == '1. 제목').getSemanticsData(),
      isSemantics(isHeader: true),
    );
    handle.dispose();
  });
}
