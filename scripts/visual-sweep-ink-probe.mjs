// Re-render a saved print frame with one text call omitted at a time.
// No byte from these rerenders enters the measured PNG or the print tree.
import {readFontProbe} from './visual-sweep-font-probe.mjs';

export function inkProbeSettings(env) {
  if (!env.RHWP_REVIEW_INK_PIXELS && !env.RHWP_REVIEW_INK_PROGRAMS) return null;
  if (env.RHWP_REVIEW_FONT_GLYPH) throw Error('Run the CSS and ink probes separately');
  const pages = JSON.parse(env.RHWP_REVIEW_INK_PIXELS || 'null');
  if (!pages || typeof pages !== 'object' || Array.isArray(pages) || !Object.keys(pages).length ||
      Object.entries(pages).some(([page, targets]) => !/^[1-9]\d*$/.test(page) ||
        !Number.isSafeInteger(Number(page)) || !Array.isArray(targets) || !targets.length || targets.length > 128)) {
    throw Error('Set RHWP_REVIEW_INK_PIXELS to a map of 1-based pages to 1–128 samples each');
  }
  return {pages, programs: JSON.parse(env.RHWP_REVIEW_INK_PROGRAMS || '[]')};
}

// Only the function below runs inside Chromium. Keep all its dependencies local.
async function inspectInk({number, scale, targets, alternatives}) {
  const source = document.getElementById('page');
  const {width, height} = source;
  const documentCore = globalThis.sweepDocument;
  for (const target of targets) {
    const {x, y, glyph} = target ?? {};
    if (![x, y].every(Number.isInteger) || x < 0 || x >= width || y < 0 || y >= height ||
        typeof glyph !== 'string' || Array.from(glyph).length !== 1) throw Error('Invalid ink sample');
  }
  const rgba = canvas => {
    const context = canvas.getContext('2d');
    if (context.isContextLost?.()) throw Error('Lost canvas while inspecting ink');
    return context.getImageData(0, 0, width, height).data;
  };
  const before = rgba(source);
  const level = (buffer, idx) => {
    const alpha = buffer[idx + 3];
    const value = Math.min(buffer[idx], buffer[idx + 1], buffer[idx + 2]);
    return Math.round((value * alpha + 255 * (255 - alpha)) / 255);
  };
  const originalLevels = targets.map(({x, y}) => level(before, (width * y + x) * 4));
  const indexed = targets.map(({x, y, glyph}, i) => ({x, y, glyph, i}));
  const calls = [];
  const seenGlyphs = new Set();
  const jobs = [];
  const programs = [];
  function replay(skip, first, forced) {
    const canvas = document.createElement('canvas');
    const context = canvas.getContext('2d', {willReadFrequently: true});
    if (!context.getContextAttributes().willReadFrequently) throw Error('Missing repeated readback');
    let count = 0;
    // Intercept only this replay. The captured Canvas and other contexts keep their own methods.
    for (const method of ['fillText', 'strokeText']) {
      const draw = context[method];
      context[method] = function (...args) {
        const id = count++;
        const [text, x, y] = args;
        const transform = this.getTransform();
        const signature = JSON.stringify([method, args, this.font, ...transform.toFloat64Array()]);
        if (!first && calls[id] !== signature) throw Error('Text calls changed during ink inspection');
        if (first) {
          calls.push(signature);
          const interested = indexed.filter(t => String(text).includes(t.glyph));
          if (interested.length) {
            for (const {glyph} of interested) seenGlyphs.add(glyph);
            const measure = this.measureText(String(text));
            const xs = [x - measure.actualBoundingBoxLeft, x + measure.actualBoundingBoxRight];
            const ys = [y - measure.actualBoundingBoxAscent, y + measure.actualBoundingBoxDescent];
            const corners = xs.flatMap(x => ys.map(y => transform.transformPoint({x, y})));
            const limits = [Math.min(...corners.map(p => p.x)), Math.min(...corners.map(p => p.y)),
              Math.max(...corners.map(p => p.x)), Math.max(...corners.map(p => p.y))];
            const origin = transform.transformPoint({x, y});
            // Loose neighborhood only. An omitted-call difference is the evidence.
            const near = interested.filter(t => t.x >= limits[0] - 10 && t.x <= limits[2] + 10 &&
              t.y >= limits[1] - 10 && t.y <= limits[3] + 10);
            if (near.length) {
              jobs.push({id, method, length: Array.from(String(text)).length, font: this.font,
                glyphs: [...new Set(near.map(t => t.glyph))], targetIndices: near.map(t => t.i),
                origin: [origin.x, origin.y], limits});
            }
          }
        }
        if (id !== skip) return draw.apply(this, args);
        if (forced) {
          this.save();
          try {
            this.font = forced;
            if (!this.font.includes('InkReview_')) throw Error('The selected face was not applied');
            return draw.apply(this, args);
          } finally {
            this.restore();
          }
        }
      };
    }
    documentCore.renderPageToCanvasFilteredWithProfile(number - 1, canvas, scale, 'all', 'print');
    if (canvas.width !== width || canvas.height !== height || count !== calls.length) {
      throw Error('Print replay changed dimensions or draw order');
    }
    const after = rgba(canvas);
    if (skip === -1 && !after.every((v, i) => before[i] === v)) throw Error('Control replay did not match the original frame');
    return after;
  }
  // The exporter observes Canvas font assignments while preparing the print page.
  // A temporary font alias must never enter the worker's observed supply.
  const requested = globalThis.sweepRequestedFonts;
  if (requested) globalThis.sweepRequestedFonts = new Set();
  try {
    replay(-1, true);
    if (jobs.length > 96) throw Error('Select a smaller ink neighborhood');
    if (jobs.length * alternatives.length > 128) throw Error('Too many single-call font controls');
    // A page painted entirely with paths still needs both unmodified replay checks.
    const controls = jobs.length ? alternatives : [];
    for (const {sha256, url, weight, style} of controls) {
      const response = await fetch(url);
      if (!response.ok) throw Error('Missing font program for ink inspection');
      const data = await response.arrayBuffer();
      const digest = await crypto.subtle.digest('SHA-256', data);
      const hex = Array.from(new Uint8Array(digest), byte => byte.toString(16).padStart(2, '0')).join('');
      if (hex !== sha256) throw Error('Ink inspection received a different font program');
      const face = new FontFace('InkReview_' + sha256, data, {weight: String(weight), style});
      await face.load();
      document.fonts.add(face);
      programs.push({sha256, face});
    }
    for (const job of jobs) {
      const after = replay(job.id, false);
      let changed = 0;
      const removed = [];
      for (let idx = 0; idx < before.length; idx += 4) {
        if (before[idx] === after[idx] && before[idx + 1] === after[idx + 1] &&
            before[idx + 2] === after[idx + 2] && before[idx + 3] === after[idx + 3]) continue;
        const from = level(before, idx), to = level(after, idx);
        if (from !== to) changed++;
        if (from < 232 && to >= 232) removed.push([(idx / 4) % width, Math.floor(idx / (4 * width))]);
      }
      job.changed = changed;
      job.removed = removed.length;
      job.samples = [];
      // Multiple occurrences of the same glyph can be far apart on a page.
      for (const i of removed.length ? job.targetIndices : []) {
        const {x, y} = targets[i];
        let d2 = Infinity;
        const nearest = [];
        for (const [rx, ry] of removed) {
          const delta = (rx - x) ** 2 + (ry - y) ** 2;
          if (delta < d2) {
            d2 = delta;
            nearest.length = 0;
          }
          if (delta === d2) nearest.push([rx, ry]);
        }
        const to = level(after, (width * y + x) * 4);
        job.samples.push({i, after: to, d2, nearest: nearest[0], tied: nearest.slice(1)});
      }
      job.controls = [];
      if (job.length === 1 && changed) {
        const prefix = job.font.match(/^.*?\dpx\s+/)?.[0];
        if (prefix) for (const {sha256, face} of programs) {
          const css = prefix + face.family;
          const controlled = replay(job.id, false, css);
          let differences = 0;
          for (let idx = 0; idx < before.length; idx += 4) {
            if (before[idx] !== controlled[idx] || before[idx + 1] !== controlled[idx + 1] ||
                before[idx + 2] !== controlled[idx + 2] || before[idx + 3] !== controlled[idx + 3]) differences++;
          }
          job.controls.push({sha256, css, differences});
        }
      }
    }
    replay(-1, false);
    const sampleStatus = indexed.map(({glyph, i}) => {
      if (!calls.length) return 'noTextCalls';
      if (!seenGlyphs.has(glyph)) return 'glyphNotFound';
      return jobs.some(job => job.targetIndices.includes(i)) ? 'candidate' : 'outsideNeighborhood';
    });
    const trace = {number, width, height, calls: calls.length, targets, originalLevels, sampleStatus, jobs};
    return {trace, faces: programs.map(p => p.face)};
  } catch (error) {
    for (const {face} of programs) document.fonts.delete(face);
    throw error;
  } finally {
    if (requested) globalThis.sweepRequestedFonts = requested;
  }
}

export async function readInkProbe(page, input, ids, supplied, loaded) {
  if (!Array.isArray(ids) || ids.length > 8 || ids.some(id => typeof id !== 'string' || !/^[0-9a-f]{64}$/.test(id))) {
    throw Error('Choose up to eight SHA-256 values for font controls');
  }
  const alternatives = Array.from(new Set(ids), sha256 => {
    const record = supplied.find(face => face.sha256 === sha256);
    if (!record || !loaded.some(face => face.sha256 === sha256)) {
      throw Error('Only loaded font programs can be used as controls');
    }
    const {url, weight, style} = record;
    return {sha256, url, weight, style};
  });
  // Keep the temporary faces alive only while CDP resolves the CSS requests.
  const result = await page.evaluateHandle(inspectInk, {...input, alternatives});
  try {
    const trace = await result.evaluate(value => value.trace);
    trace.resolved = [];
    // CSS on a span is supporting evidence. Compare RGBA from each actual Canvas call too.
    for (const symbol of new Set(input.targets.map(t => t.glyph))) {
      const requested = trace.jobs.filter(job => job.glyphs.includes(symbol))
        .flatMap(job => [job.font, ...job.controls.map(c => c.css)]);
      if (requested.length) trace.resolved.push(await readFontProbe(page, symbol, requested));
    }
    return trace;
  } finally {
    try {
      await result.evaluate(({faces}) => {
        for (const face of faces) document.fonts.delete(face);
      });
    } finally {
      await result.dispose();
    }
  }
}
