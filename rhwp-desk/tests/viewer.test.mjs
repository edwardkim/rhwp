import assert from "node:assert/strict";
import { test } from "node:test";

const requests = [];
globalThis.window = { __TAURI__: { core: {
  invoke(command, { file, page }) {
    assert.equal(command, "render_page");
    return new Promise((resolve, reject) => requests.push({ file, page, resolve, reject }));
  },
} } };
const { Viewer } = await import("../ui/js/viewer.js");

function setup() {
  const elements = new Map();
  const get = id => {
    if (!elements.has(id)) elements.set(id, {
      style: {}, addEventListener() {}, querySelector() { return null; },
      replaceChildren() { this.innerHTML = ""; },
    });
    return elements.get(id);
  };
  globalThis.document = { getElementById: get };
  globalThis.ResizeObserver = class { observe() {} };
  requests.length = 0;
  const errors = [];
  return { viewer: new Viewer({ getEngine: () => "rhwp", onError: e => errors.push(e) }), get, errors };
}

test("문서를 다시 열면 캐시에서 해당 문서의 쪽수도 복원한다", async () => {
  const { viewer, get } = setup();
  const a = viewer.open("A.hwpx");
  requests[0].resolve({ svg: "A1", pageCount: 10 });
  await a;
  const b = viewer.open("B.hwpx");
  requests[1].resolve({ svg: "B1", pageCount: 2 });
  await b;
  await viewer.open("A.hwpx");
  assert.equal(requests.length, 2);
  assert.equal(Number(get("pg-total").textContent), 10);
  const jump = viewer.go(8);
  assert.equal(requests[2].page, 8);
  requests[2].resolve({ svg: "A8", pageCount: 10 });
  await jump;
  assert.equal(get("svg-host").innerHTML, "A8");
});

test("늦게 도착한 문서와 페이지 응답은 현재 화면과 오류 상태를 보존한다", async () => {
  const { viewer, get, errors } = setup();
  const a = viewer.open("A.hwpx");
  const b = viewer.open("B.hwpx");
  const page = viewer.go(2);
  requests[2].resolve({ svg: "B2", pageCount: 3 });
  await page;
  requests[0].resolve({ svg: "A1", pageCount: 10 });
  requests[1].reject(new Error("old request"));
  await Promise.all([a, b]);
  assert.equal(get("viewer-title").textContent, "B.hwpx");
  assert.equal(get("svg-host").innerHTML, "B2");
  assert.equal(Number(get("pg-total").textContent), 3);
  assert.deepEqual(errors, []);
});
