/**
 * [#10643] 양식 개체를 키보드만으로 조작하고, 그 상태가 브라우저 접근성 트리에 나오는지 검사한다.
 */
import { assert, clickEditArea, loadHwpFile, runTest, setTestCase } from './helpers.mjs';

const settle = (page, ms = 300) => page.evaluate(value => new Promise(resolve => setTimeout(resolve, value)), ms);
const press = async (page, key, modifier) => {
  if (modifier) await page.keyboard.down(modifier);
  await page.keyboard.press(key);
  if (modifier) await page.keyboard.up(modifier);
  await settle(page);
};

/** 포커스를 받은 요소. `state`는 문서에서 다시 읽은 값이다. */
const focused = page => page.evaluate(() => {
  const element = document.activeElement;
  const address = window.__inputHandler.forms.address;
  const control = address && [0, 1, 2].flatMap(at => window.__wasm.getPageFormControls(at))
    .find(item => JSON.stringify(item.address) === JSON.stringify(address));
  const box = element.getBoundingClientRect();
  return {
    role: element.getAttribute('role'), checked: element.getAttribute('aria-checked'),
    label: element.getAttribute('aria-label'), className: element.className, tag: element.tagName,
    outline: getComputedStyle(element).outlineStyle, width: box.width, address, state: control?.state ?? null,
    body: element === window.__inputHandler.textarea,
  };
});

const focusFirst = async (page, type) => page.evaluate(kind => {
  const entry = window.__wasm.getFormControls().find(item => item.type === kind && item.enabled);
  return entry ? window.__inputHandler.focusFormControl(entry) : null;
}, type);

runTest('양식 개체 키보드 조작 (#10643)', async ({ page }) => {
  setTestCase('본문에서 Shift+F11과 F11로 양식 개체에 들어가 조작한다');
  await loadHwpFile(page, 'form-01.hwp');
  await clickEditArea(page);
  await press(page, 'Home', 'Control');
  const types = await page.evaluate(() => window.__wasm.getFormControls().map(item => item.type));
  assert(new Set(types).size >= 4, `문서에 여러 양식 개체가 있다 (${types.join(',')})`);
  let at = null;
  for (let step = 0; step < 12 && !at?.address; step++) {
    await press(page, 'F11', 'Shift');
    at = await focused(page);
  }
  assert(at.address && at.width > 0, `Shift+F11이 양식 개체에 포커스를 준다 (${JSON.stringify(at)})`);
  await press(page, 'Escape');
  await press(page, 'End', 'Control');
  let back = null;
  for (let step = 0; step < 12 && !back?.address; step++) {
    await press(page, 'F11');
    back = await focused(page);
  }
  assert(back.address, 'F11이 이전 양식 개체에 포커스를 준다');
  assert(at.outline !== 'none' || at.tag === 'INPUT', '포커스가 보인다');

  setTestCase('Tab으로 모든 양식 개체를 문서 순서로 돈다');
  const seen = [];
  for (let step = 0; step < types.length; step++) {
    seen.push(JSON.stringify((await focused(page)).address));
    await press(page, 'Tab');
  }
  const stops = await page.evaluate(() => window.__wasm.getFormControls()
    .filter(item => item.enabled && item.tabStop).map(item => JSON.stringify(item.address)));
  assert(stops.every(key => seen.includes(key)), `모두 멈춘다 (${new Set(seen).size}/${stops.length})`);

  setTestCase('선택 상자·라디오·목록·입력 상자');
  await focusFirst(page, 'checkBox');
  const before = await focused(page);
  await press(page, 'Space');
  const toggled = await focused(page);
  assert(before.role === 'checkbox' && toggled.state.value !== before.state.value
    && toggled.checked === String(toggled.state.value === 1), `스페이스로 바꾼다 (${before.checked} → ${toggled.checked})`);
  await press(page, 'z', 'Control');
  const undone = await page.evaluate(address => [0, 1].flatMap(index => window.__wasm.getPageFormControls(index))
    .find(item => JSON.stringify(item.address) === JSON.stringify(address)).state.value, before.address);
  assert(undone === before.state.value && (await focused(page)).body, '실행 취소하면 되돌아가고 본문으로 온다');

  await focusFirst(page, 'radioButton');
  await press(page, 'Space');
  const radio = await focused(page);
  assert(radio.role === 'radio' && radio.checked === 'true' && radio.state.value === 1, '라디오 단추를 고른다');

  assert(await focusFirst(page, 'comboBox') !== null, '목록 상자가 있다');
  const combo = await focused(page);
  if (combo.state.items?.length > 1) {
    await press(page, 'ArrowDown');
    await press(page, 'End');
    await press(page, 'Enter');
    const chosen = await focused(page);
    assert(chosen.role === 'combobox' && chosen.state.text === combo.state.items.at(-1), `목록에서 고른다 (${chosen.state.text})`);
  } else {
    assert(combo.tag === 'INPUT', '항목이 없는 목록 상자는 직접 입력한다');
  }

  await focusFirst(page, 'edit');
  const edit = await focused(page);
  await page.keyboard.type('키보드 입력');
  await press(page, 'Enter');
  const typed = await page.evaluate(address => window.__wasm.getPageFormControls(0)
    .find(item => JSON.stringify(item.address) === JSON.stringify(address)).state.text, edit.address);
  assert(typed === '키보드 입력' && (await focused(page)).body, `입력 상자에 넣고 본문으로 온다 (${typed})`);

  setTestCase('접근성 트리의 역할과 조작');
  await settle(page, 600);
  const session = await page.createCDPSession();
  const { nodes } = await session.send('Accessibility.getFullAXTree');
  await session.detach();
  const roles = nodes.filter(node => !node.ignored).map(node => node.role?.value);
  for (const role of ['checkbox', 'radio', 'button']) assert(roles.includes(role), `트리에 ${role} 역할이 있다`);
  const clicked = await page.evaluate(() => {
    const box = document.querySelector('.page-text-layer [role="checkbox"]');
    const was = box.getAttribute('aria-checked');
    box.click();
    return was;
  });
  await settle(page, 700);
  const after = await page.evaluate(() => document.querySelector('.page-text-layer [role="checkbox"]').getAttribute('aria-checked'));
  assert(clicked !== after, `보조 기술의 누르기도 값을 바꾼다 (${clicked} → ${after})`);

  setTestCase('표 셀 안 양식 개체');
  await loadHwpFile(page, 'hwpx/form-002.hwpx');
  await focusFirst(page, 'checkBox');
  const cell = await focused(page);
  await press(page, 'Space');
  const changed = await focused(page);
  assert(cell.address.cellPath.length > 0 && changed.state.value !== cell.state.value, '셀 안 선택 상자를 바꾼다');

  setTestCase('한 표의 칸마다 놓인 양식을 Tab으로 빠짐없이 지난다');
  await loadHwpFile(page, 'hwpx/form-002.hwpx');
  await clickEditArea(page);
  const [visited, expected] = await page.evaluate(() => {
    const handler = window.__inputHandler;
    const all = window.__wasm.getFormControls().filter(item => item.enabled && item.tabStop);
    handler.focusFormControl(all[0]);
    const order = [JSON.stringify(handler.forms.address)];
    for (let step = 1; step < all.length; step++) {
      handler.moveToAdjacentFormField(1, handler.forms.address);
      order.push(JSON.stringify(handler.forms.address));
    }
    return [order, all.map(item => JSON.stringify(item.address))];
  });
  assert(expected.length > 100 && visited.join() === expected.join(),
    `문서 순서로 모두 멈춘다 (${new Set(visited).size}/${expected.length})`);
});
