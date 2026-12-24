import test from 'node:test';
import assert from 'node:assert/strict';
import { verifyLawSession } from '../src/law-session.ts';

const settings = {
  origin: 'https://law.example',
  studioOrigin: 'http://localhost:7700',
  loginPath: '/login',
};
const current = 'http://localhost:7700/editor/?lang=en#page=2';

test('세션 확인은 쿠키만 보내고 서버가 확인한 사용자 응답을 요구한다', async () => {
  const result = await verifyLawSession(settings, current, false, async (url, init) => {
    assert.equal(String(url), 'https://law.example/v1/me');
    assert.equal(init?.credentials, 'include');
    assert.equal(init?.cache, 'no-store');
    assert.equal(init?.redirect, 'error');
    return Response.json({ user: { id: 'account-1' } });
  });
  assert.equal(result, 'ready');
});

test('401에서만 정해진 로그인 화면으로 한 번 이동한다', async () => {
  const request = async () => new Response(null, { status: 401 });
  const first = await verifyLawSession(settings, current, false, request);
  assert.ok(first instanceof URL);
  assert.equal(first.origin, settings.origin);
  assert.equal(first.pathname, '/login');
  assert.equal(first.searchParams.get('returnTo'), current);
  assert.equal(await verifyLawSession(settings, current, true, request), 'retry');
});

test('다른 포트, 유사 도메인, 외부 로그인 주소는 요청하기 전에 거부한다', async () => {
  let calls = 0;
  const request = async () => { calls++; return Response.json({ id: 1 }); };
  for (const url of ['http://localhost:7701', 'https://localhost.example', '//example.com']) {
    assert.equal(await verifyLawSession(settings, url, false, request), 'retry');
  }
  for (const loginPath of ['//example.com', 'https://example.com/login', '/a/../login']) {
    assert.equal(await verifyLawSession({ ...settings, loginPath }, current, false, request), 'retry');
  }
  assert.equal(calls, 0);
});

test('서비스 오류, 네트워크 오류, 잘못된 응답은 재시도 상태에 머문다', async () => {
  for (const response of [
    new Response(null, { status: 503 }), new Response(null, { status: 403 }),
    Response.json({}), Response.json({ user: null }), Response.json({ id: '' }),
    new Response('invalid', { headers: { 'content-type': 'application/json' } }),
  ]) {
    assert.equal(await verifyLawSession(settings, current, false, async () => response), 'retry');
  }
  assert.equal(await verifyLawSession(settings, current, false, async () => {
    throw new TypeError('network');
  }), 'retry');
});
