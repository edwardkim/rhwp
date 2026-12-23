/**
 * [#10643] 강제 색상에서 본문·선택 영역·커서·포커스가 바탕과 구분되는지 화면의 픽셀로 검사한다.
 *
 * 브라우저의 에뮬레이션이며 실제 Windows 대비 테마에서 확인한 것은 아니다.
 */
import { assert, clickEditArea, createNewDocument, loadHwpFile, runTest, screenshot, setTestCase } from './helpers.mjs';

const settle = (page, ms = 500) => page.evaluate(value => new Promise(resolve => setTimeout(resolve, value)), ms);

/**
 * 화면의 한 영역을 찍어 가장 밝은 픽셀과 가장 어두운 픽셀의 휘도, 밝은 픽셀의 비율을 준다.
 *
 * 영역만 찍으면 브라우저가 강제 색상을 풀므로 화면 전체를 찍어 자른다.
 */
async function pixels(page, clip) {
  const data = await page.screenshot({ encoding: 'base64' });
  const forced = await page.evaluate(() => matchMedia('(forced-colors: active)').matches
    && ['rgb(0, 0, 0)', 'rgb(255, 255, 255)'].includes(getComputedStyle(document.body).backgroundColor));
  if (!forced) throw new Error('강제 색상이 풀렸다');
  return page.evaluate(async (source, area) => {
    const image = new Image();
    image.src = `data:image/png;base64,${source}`;
    await image.decode();
    const canvas = document.createElement('canvas');
    [canvas.width, canvas.height] = [Math.round(area.width), Math.round(area.height)];
    const context = canvas.getContext('2d');
    context.drawImage(image, -Math.round(area.x), -Math.round(area.y));
    const { data: bytes } = context.getImageData(0, 0, canvas.width, canvas.height);
    const channel = value => (value /= 255) <= 0.04045 ? value / 12.92 : ((value + 0.055) / 1.055) ** 2.4;
    let dark = 1, light = 0, bright = 0;
    for (let at = 0; at < bytes.length; at += 4) {
      const luminance = 0.2126 * channel(bytes[at]) + 0.7152 * channel(bytes[at + 1]) + 0.0722 * channel(bytes[at + 2]);
      dark = Math.min(dark, luminance);
      light = Math.max(light, luminance);
      if (luminance > 0.5) bright++;
    }
    return { contrast: (light + 0.05) / (dark + 0.05), bright: bright / (bytes.length / 4) };
  }, data, clip);
}

const box = (page, selector, grow = 0) => page.evaluate((query, by) => {
  const rect = document.querySelector(query).getBoundingClientRect();
  return { x: rect.x - by, y: rect.y - by, width: rect.width + by * 2, height: rect.height + by * 2 };
}, selector, grow);

async function check(page, scheme) {
  setTestCase(`강제 색상 (${scheme})`);
  const session = await page.createCDPSession();
  await session.send('Emulation.setEmulatedMedia', {
    features: [{ name: 'forced-colors', value: 'active' }, { name: 'prefers-color-scheme', value: scheme }],
  });
  await createNewDocument(page);
  await clickEditArea(page);
  await page.keyboard.type('high contrast text');
  await settle(page);

  await page.evaluate(() => { document.querySelector('.caret').style.opacity = '1'; });
  const caret = await box(page, '.caret', 4);
  let shown = await pixels(page, caret);
  for (let retry = 0; retry < 8 && shown.contrast < 7; retry++) {
    await settle(page, 130);
    shown = await pixels(page, caret);
  }
  assert(shown.contrast >= 7, `커서 대비 ${shown.contrast.toFixed(1)}`);

  await page.keyboard.down('Shift');
  await page.keyboard.press('Home');
  await page.keyboard.up('Shift');
  await settle(page);
  const selected = await pixels(page, await box(page, '.selection-highlight'));
  assert(selected.contrast >= 7 && selected.bright < 0.5,
    `선택한 글이 뒤집혀 보인다 (대비 ${selected.contrast.toFixed(1)}, 밝은 픽셀 ${(selected.bright * 100).toFixed(0)}%)`);
  await screenshot(page, `high-contrast-${scheme}`);

  await page.keyboard.press('ArrowRight');
  const button = await page.evaluate(() => {
    const target = document.querySelector('#style-bar button:not([disabled])');
    target.focus({ focusVisible: true });
    const style = getComputedStyle(target);
    return { style: style.outlineStyle, width: parseFloat(style.outlineWidth) };
  });
  assert(button.style === 'solid' && button.width >= 2, `단추의 포커스 테두리 (${JSON.stringify(button)})`);
  const ui = await pixels(page, await box(page, '#menu-bar'));
  assert(ui.contrast >= 7, `메뉴 글자 대비 ${ui.contrast.toFixed(1)}`);

  for (const selector of ['#btn-align-left .sb-align', '#btn-align-justify .sb-align', '#btn-strike', '.stb-zoom-range-wrap',
    '#icon-toolbar .tb-btn']) {
    const icon = await pixels(page, await box(page, selector));
    assert(icon.contrast >= 4.5, `${selector} 대비 ${icon.contrast.toFixed(1)}`);
  }

  await loadHwpFile(page, 'form-01.hwp');
  await page.evaluate(() => {
    const entry = window.__wasm.getFormControls().find(item => item.type === 'checkBox');
    window.__inputHandler.focusFormControl(entry.address, entry.charOffset);
  });
  await settle(page);
  const ring = await pixels(page, await box(page, '.form-control-focus', 5));
  assert(ring.contrast >= 7, `양식 개체 포커스 대비 ${ring.contrast.toFixed(1)}`);
  await screenshot(page, `high-contrast-form-${scheme}`);
  await session.detach();
}

runTest('강제 색상의 본문·선택·커서·포커스 (#10643)', async ({ page }) => {
  await check(page, 'dark');
  await check(page, 'light');
});
