// Diagnostic for a reviewer-selected glyph on one representative Print page.
// Preserve the draw call. Resolve its observed CSS shorthand for that glyph in
// a separate HTML span after capture, so the probe cannot change the page PNG.
export async function startFontProbe(page, glyph) {
  if (Array.from(glyph).length !== 1) throw Error('The font probe expects one Unicode character');
  await page.evaluate(character => {
    const requests = new Set();
    globalThis.reviewGlyphRequests = requests;
    for (const method of ['fillText', 'strokeText']) {
      const original = CanvasRenderingContext2D.prototype[method];
      CanvasRenderingContext2D.prototype[method] = function (...args) {
        if (this.canvas.id === 'page' && String(args[0]).includes(character)) requests.add(this.font);
        return original.apply(this, args);
      };
    }
  }, glyph);
}

export async function readFontProbe(page, glyph, requestedFonts) {
  const requests = requestedFonts
    ? [...new Set(requestedFonts)].sort()
    : await page.evaluate(() => [...globalThis.reviewGlyphRequests].sort());
  const session = await page.createCDPSession();
  const result = [];
  try {
    await session.send('DOM.enable');
    await session.send('CSS.enable');
    const {root} = await session.send('DOM.getDocument');
    for (const cssFont of requests) {
      await page.evaluate(({glyph, cssFont}) => {
        const span = document.createElement('span');
        span.id = 'review-font-probe';
        span.style.font = cssFont;
        span.textContent = glyph;
        document.body.append(span);
        span.getBoundingClientRect();
      }, {glyph, cssFont});
      try {
        const {nodeId} = await session.send('DOM.querySelector', {nodeId: root.nodeId, selector: '#review-font-probe'});
        const {fonts} = await session.send('CSS.getPlatformFontsForNode', {nodeId});
        result.push({cssFont, faces: fonts.filter(font => font.glyphCount > 0)
          .map(({familyName, postScriptName, isCustomFont}) => ({familyName, postScriptName, isCustomFont}))});
      } finally {
        await page.evaluate(() => document.getElementById('review-font-probe').remove());
      }
    }
  } finally {
    await session.detach();
  }
  return {glyph, requests: result};
}
