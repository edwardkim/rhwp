/**
 * [#10643] VS Code 읽기 전용 뷰어의 본문이 브라우저 접근성 트리에 도달하는지 검사한다.
 *
 * `rhwp-vscode`를 먼저 `npm run compile`로 빌드한다. 빌드한 확장이 만드는 HTML·CSP·번들을 그대로
 * 쓰고 `vscode` API만 대신한다. VS Code 프로세스와 화면 읽기 프로그램의 발화는 검사하지 않는다.
 */
import { createReadStream, existsSync, readFileSync } from 'node:fs';
import { createServer } from 'node:http';
import Module, { createRequire } from 'node:module';
import path from 'node:path';
import { fileURLToPath } from 'node:url';
import { assert, closeBrowser, createPage, launchBrowser } from './helpers.mjs';

const root = path.resolve(path.dirname(fileURLToPath(import.meta.url)), '../..');
const extension = path.join(root, 'rhwp-vscode');
const FORM = path.join(root, 'samples/issue5599_oracle/3191107_leave_request_form.hwpx');
const LONG = path.join(root, 'samples/nested_tac_table_wrap.hwp');
const TYPES = { '.js': 'text/javascript', '.wasm': 'application/wasm', '.woff2': 'font/woff2' };
const compact = value => value.replace(/\s/g, '');

/** 확장이 웹뷰에 넣는 HTML. */
async function viewerHtml(origin) {
  let provider;
  const uri = value => ({ path: value, fsPath: value, toString: () => value });
  const vscode = {
    Uri: { joinPath: (base, ...parts) => uri(path.posix.join(base.path, ...parts)), file: uri },
    window: {
      createOutputChannel: () => ({ appendLine() {}, dispose() {} }),
      registerCustomEditorProvider: (_type, value) => { provider = value; return { dispose() {} }; },
    },
    commands: { registerCommand: () => ({ dispose() {} }) },
    workspace: { fs: {} },
  };
  const load = Module._load;
  Module._load = function (request, ...rest) {
    return request === 'vscode' ? vscode : load.call(this, request, ...rest);
  };
  try {
    const entry = path.join(extension, 'dist/extension.js');
    createRequire(import.meta.url)(entry).activate({ subscriptions: [], extensionUri: uri('/') });
  } finally {
    Module._load = load;
  }
  const webview = {
    cspSource: origin,
    options: {},
    html: '',
    asWebviewUri: value => `${origin}${value.path}`,
    onDidReceiveMessage: () => ({ dispose() {} }),
    postMessage() {},
  };
  await provider.resolveCustomEditor({ uri: uri('/document.hwpx') }, {
    webview, onDidDispose() {}, onDidChangeViewState() {}, active: true,
  }, {});
  return webview.html;
}

const settle = (page, ms = 900) => page.evaluate(value => new Promise(done => setTimeout(done, value)), ms);

async function open(page, file) {
  const bytes = readFileSync(file).toString('base64');
  await page.evaluate((data, fileName) => {
    const fileData = Uint8Array.from(atob(data), value => value.charCodeAt(0));
    window.postMessage({ type: 'load', fileName, fileData }, '*');
  }, bytes, path.basename(file));
  await page.waitForFunction(() => document.querySelector('.page-text p'), { timeout: 30000 });
  await settle(page);
}

async function accessible(page) {
  const session = await page.createCDPSession();
  const { nodes } = await session.send('Accessibility.getFullAXTree');
  await session.detach();
  const parents = new Map();
  for (const node of nodes) for (const child of node.childIds ?? []) parents.set(child, node);
  return nodes.filter(node => !node.ignored).map(node => {
    const path = [];
    for (let at = parents.get(node.nodeId); at; at = parents.get(at.nodeId)) if (!at.ignored) path.push(at.role?.value);
    return { role: node.role?.value, name: node.name?.value ?? '', path };
  });
}

if (!existsSync(path.join(extension, 'dist/webview/viewer.js'))) {
  throw new Error('rhwp-vscode에서 npm run compile을 먼저 실행하세요.');
}
let html = '';
const server = createServer((request, response) => {
  const name = decodeURIComponent(new URL(request.url, 'http://localhost').pathname);
  if (name === '/') {
    response.setHeader('content-type', 'text/html; charset=utf-8');
    response.end(html);
    return;
  }
  const file = path.join(extension, name);
  if (!file.startsWith(path.join(extension, 'dist') + path.sep) || !existsSync(file)) {
    response.statusCode = 404;
    response.end();
    return;
  }
  response.setHeader('content-type', TYPES[path.extname(file)] ?? 'application/octet-stream');
  createReadStream(file).pipe(response);
});
await new Promise(done => server.listen(0, '127.0.0.1', done));
const origin = `http://127.0.0.1:${server.address().port}`;
const browser = await launchBrowser();
try {
  html = await viewerHtml(origin);
  const page = await createPage(browser);
  const violations = [];
  page.on('console', message => { if (/Content Security Policy/.test(message.text())) violations.push(message.text()); });
  await page.evaluateOnNewDocument(() => {
    let ready;
    window.__ready = new Promise(done => { ready = done; });
    window.acquireVsCodeApi = () => ({
      postMessage: message => { if (message.type === 'ready') ready(); },
      getState: () => undefined,
      setState() {},
    });
  });
  await page.goto(origin);
  await page.evaluate(() => window.__ready);

  await open(page, FORM);
  let nodes = await accessible(page);
  assert(nodes.some(node => node.role === 'region' && node.name === '문서 내용'), '문서 영역에 이름이 있다');
  assert(nodes.some(node => node.role === 'StaticText' && node.name.includes('제9호')), '신청서 제목이 접근성 트리에 있다');
  const births = nodes.filter(node => node.role === 'StaticText' && compact(node.name) === '생년월일');
  assert(births.length === 2 && births.every(node => node.path.includes('row')
    && node.path.filter(role => role === 'table').length >= 2), `중첩 표의 '생년월일'이 둘이다 (${births.length})`);

  await open(page, LONG);
  const read = () => page.evaluate(() => [...document.querySelectorAll('.page-text')].map(item => ({
    page: Number(item.dataset.pageText), label: item.getAttribute('aria-label'), text: item.textContent,
  })));
  let shown = await read();
  assert(!shown.some(item => item.text.includes('제9호')), '문서를 바꾸면 이전 글이 남지 않는다');
  assert(shown[0].page === 0 && shown[0].label === '6쪽 중 1쪽', `첫 쪽 이름 (${shown[0].label})`);
  await page.evaluate(() => {
    const element = document.querySelector('[data-page-text="0"] p');
    window.__kept = element;
    window.__keptWidth = element.getBoundingClientRect().width;
  });
  await page.click('#stb-zoom-in');
  await settle(page);
  const zoomed = await page.evaluate(() => {
    const text = document.querySelector('[data-page-text="0"]').getBoundingClientRect();
    const canvas = document.querySelector('#scroll-content canvas').getBoundingClientRect();
    return {
      kept: document.querySelector('[data-page-text="0"] p') === window.__kept,
      wider: window.__kept.getBoundingClientRect().width > window.__keptWidth,
      offset: Math.max(Math.abs(text.left - canvas.left), Math.abs(text.top - canvas.top)),
    };
  });
  assert(zoomed.kept && zoomed.wider, '확대해도 읽던 요소가 남고 크기만 바뀐다');
  assert(zoomed.offset < 2, `글 층이 캔버스와 같은 자리에 있다 (${zoomed.offset.toFixed(2)}px)`);

  await page.evaluate(() => {
    const container = document.querySelector('#scroll-container');
    container.scrollTop = container.scrollHeight;
  });
  await settle(page);
  shown = await read();
  assert(shown.at(-1).page === 5 && !shown.some(item => item.page === 0), '끝으로 가면 마지막 쪽을 읽고 먼 쪽은 내린다');
  assert(shown.every((item, at) => at === 0 || shown[at - 1].page < item.page), '쪽은 읽기 순서로 놓인다');

  await page.evaluate(() => { document.activeElement?.blur(); window.dispatchEvent(new Event('focus')); });
  assert(await page.evaluate(() => document.activeElement?.id) === 'scroll-container', '탭으로 돌아오면 본문에 초점이 간다');
  await page.evaluate(() => document.dispatchEvent(new Event('visibilitychange')));
  await settle(page, 300);
  assert((await read()).at(-1).page === 5, '다시 표시한 뒤에도 같은 쪽을 읽는다');
  assert(violations.filter(text => /style/i.test(text)).length === 0, `스타일이 CSP에 막히지 않는다 (${violations[0] ?? ''})`);
} catch (error) {
  console.error(error);
  process.exitCode = 1;
} finally {
  await closeBrowser(browser);
  server.close();
  server.closeAllConnections();
}
