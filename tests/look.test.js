// The pages' look (factory/tasks/S263-2.md; spec TECHNICAL 1.3): `node --test tests/`.
const test = require('node:test');
const assert = require('node:assert');
const fs = require('node:fs');
const path = require('node:path');
const crypto = require('node:crypto');

const ui = path.join(__dirname, '..', 'ui');
const read = (name) => fs.readFileSync(path.join(ui, name), 'utf8');
const PAGES = ['index.html', 'planning.html', 'foreman.html'];

// The sums of TECHNICAL 1.3: watane dev/template/ui/ at cb28f19 (watane #322).
const SUMS = {
  'drift.css': '6b35e3a802453ed6d38fd7630850ad175a62d17b83fda98eb41f5fd22c0920bd',
  'fonts/Geist.woff2': '9b6f5ff45b278c744b5f379a2c4ecbaf858a842b8eaf82ac8d21b699ca16c608',
  'fonts/Geist-OFL.txt': '1781d2806a07d91c4edf4740b88449fab7d0eadad53f7c351b94cd4d4eb8c00f',
  'fonts/SpaceMono-Regular.woff2': 'e0c8e616bda27642f4c3cebaecff6525d901e73afc8a227cbbb0f2af4810f300',
  'fonts/SpaceMono-Bold.woff2': 'af7cf6d2b897ec453acdcdacde4e9bcc8410718af5914de865b453e09f10eebc',
  'fonts/SpaceMono-OFL.txt': '8e4ee42b2553e1e01504e61cb0d46d148cd8c9e5eacaa3622a7df2d4f2955b9f',
};

test('ac1 drift.css and the fonts are the copy of TECHNICAL 1.3', () => {
  for (const [name, sum] of Object.entries(SUMS)) {
    const got = crypto.createHash('sha256').update(fs.readFileSync(path.join(ui, name))).digest('hex');
    assert.strictEqual(got, sum, name);
  }
  assert.deepStrictEqual(fs.readdirSync(path.join(ui, 'fonts')).sort(),
    Object.keys(SUMS).filter((n) => n.startsWith('fonts/')).map((n) => n.slice(6)).sort());
});

test('ac2 each page links drift.css, then style.css, and no other site', () => {
  for (const page of PAGES) {
    const html = read(page);
    const sheets = [...html.matchAll(/<link\b[^>]*rel="stylesheet"[^>]*href="([^"]*)"/g)].map((m) => m[1]);
    assert.deepStrictEqual(sheets, ['drift.css', 'style.css'], page);
    for (const m of html.matchAll(/\b(?:src|href)="([^"]*)"/g)) {
      assert.ok(!/^(?:[a-z]+:)?\/\//i.test(m[1]), `${page}: ${m[1]}`);
    }
  }
});

test('ac2 drift.css loads only its own fonts', () => {
  const urls = [...read('drift.css').matchAll(/url\(\s*"?([^")]*)"?\s*\)/g)].map((m) => m[1]);
  assert.ok(urls.length > 0);
  for (const u of urls) assert.match(u, /^fonts\/[A-Za-z-]+\.woff2$/);
  assert.doesNotMatch(read('drift.css'), /@import/);
});

const NAMED = /(?<![-\w])(?:black|white|red|green|blue|gray|grey|orange|yellow|purple|pink|brown|silver|navy|maroon|olive|teal|aqua|fuchsia|lime)(?![-\w])/i;
const css = () => read('style.css').replace(/\/\*[\s\S]*?\*\//g, '');

test('ac3 style.css sets no colour, font or radius of its own', () => {
  const s = css();
  assert.doesNotMatch(s, /#[0-9a-f]{3,8}\b/i, 'hex colour');
  assert.doesNotMatch(s, /\b(?:rgba?|hsla?|hwb|lab|lch|oklab|oklch|color)\(/i, 'colour function');
  assert.doesNotMatch(s, NAMED, 'named colour');
  assert.doesNotMatch(s, /@font-face|@import|url\(/i);
  for (const m of s.matchAll(/font-family\s*:\s*([^;}]*)/gi)) {
    assert.match(m[1].trim(), /^var\(--f-(?:text|mono)\)$/, `font ${m[1]}`);
  }
  assert.doesNotMatch(s, /(?:^|[;{\s])font\s*:/i, 'font shorthand');
  for (const m of s.matchAll(/border-radius\s*:\s*([^;}]*)/gi)) {
    assert.match(m[1].trim(), /^var\(--r(?:-xs|-sm|-lg|-pill)?\)$/, `radius ${m[1]}`);
  }
});

test('ac4 one primary action per view, as markup', () => {
  const pri = (page) => [...read(page).matchAll(/<button\b[^>]*class="[^"]*\bpri\b[^"]*"[^>]*>([^<]*)</g)].map((m) => m[1]);
  assert.deepStrictEqual(pri('index.html'), []);
  assert.deepStrictEqual(pri('planning.html'), ['Dispatch']);
  assert.deepStrictEqual(pri('foreman.html'), ['Import as a new run']);
  for (const js of ['foreman.js', 'planning.js']) assert.doesNotMatch(read(js), /\bpri\b/, js);
  assert.match(read('foreman.js'), /button\('Abandon run', [\s\S]*?\}, 'danger'\)/);
  assert.match(read('foreman.js'), /el\('section', undefined, 'run card'\)/);
});

test('ac6 style.css moves nothing and is never translucent', () => {
  const s = css();
  assert.doesNotMatch(s, /animation|transition|@keyframes|transform/i);
  assert.doesNotMatch(s, /opacity|backdrop-filter|transparent/i);
});

test('ac7 style.css lowers no control below 32 px', () => {
  const s = css();
  assert.doesNotMatch(s, /(?:^|[;{\s])(?:height|max-height|min-height)\s*:\s*(?:[0-9]|[12][0-9]|3[01])px/i);
  assert.doesNotMatch(s, /outline\s*:\s*(?:none|0)/i);
});

// F1.1 (S263 review r1): Drift's input rule (0,3,1) outranks its own `.num` (0,1,0), so a `num`
// input rendered in Geist. The pages' `num` fields and the Foreman commit IDs are in Space Mono.
function specificity(selector) {
  let s = selector.trim(), n = [0, 0, 0];
  const add = (m) => { n = n.map((x, i) => x + m[i]); };
  s = s.replace(/:not\(([^()]*)\)/g, (_, inner) => { add(specificity(inner)); return ' '; });
  s = s.replace(/::[\w-]+/g, () => { n[2] += 1; return ' '; });
  s = s.replace(/#[\w-]+/g, () => { n[0] += 1; return ' '; });
  s = s.replace(/\.[\w-]+|\[[^\]]*\]|:[\w-]+/g, () => { n[1] += 1; return ' '; });
  for (const t of s.split(/[\s>+~]+/)) if (/^[a-z][\w-]*$/i.test(t)) n[2] += 1;
  return n;
}
const outranks = (a, b) => a[0] - b[0] || a[1] - b[1] || a[2] - b[2];
const rules = (sheet) => [...sheet.replace(/\/\*[\s\S]*?\*\//g, '').matchAll(/([^{}@]+)\{([^{}]*)\}/g)]
  .map((m) => ({ selectors: m[1].split(',').map((x) => x.trim()), body: m[2] }));

test('F1.1 a num input outranks Drift\'s input font, in Space Mono', () => {
  const drift = rules(read('drift.css')).find((r) => /(?:^|;)\s*font\s*:/.test(r.body) &&
    r.selectors.some((x) => x.startsWith('input:not(')));
  assert.ok(drift, 'Drift\'s input rule');
  const theirs = specificity(drift.selectors.find((x) => x.startsWith('input')));
  const ours = rules(read('style.css')).filter((r) => /font-family\s*:\s*var\(--f-mono\)/.test(r.body))
    .flatMap((r) => r.selectors).filter((x) => /^input\b/.test(x) && /\.num\b/.test(x));
  assert.ok(ours.some((x) => outranks(specificity(x), theirs) >= 0), `input.num against ${theirs}`);
});

test('F1.1 the Foreman commit ID inputs are num', () => {
  for (const key of ['excerptHead', 'approvedHead', 'mergeCommit', 'head']) {
    assert.match(read('foreman.js'), new RegExp(`input\\(draft, '${key}', \\{ num: true \\}\\)`), key);
  }
});

let playwright = null;
try { playwright = require('playwright'); } catch { /* no browser here: the static test above holds */ }

// F2.1: where Chromium cannot launch or a page cannot load (no browser binary, file:// blocked),
// the test skips with the reason; where it runs, a wrong font still fails.
test('F1.1 computed: the num fields render in Space Mono', { skip: !playwright && 'no playwright' }, async (t) => {
  let browser;
  try { browser = await playwright.chromium.launch(); } catch (e) {
    t.skip(`Chromium cannot launch: ${e.message.split('\n')[0]}`);
    return;
  }
  try {
    const page = await browser.newPage();
    const fields = { 'planning.html': ['#plan-revision', '#base'], 'foreman.html': ['#paste'] };
    for (const [file, ids] of Object.entries(fields)) {
      const url = 'file://' + path.join(ui, file);
      try { await page.goto(url); } catch (e) {
        t.skip(`${file} cannot load: ${e.message.split('\n')[0]}`);
        return;
      }
      if (page.url() !== url) { t.skip(`${file} cannot load: landed on ${page.url()}`); return; }
      const got = await page.evaluate((ids) => {
        for (const html of ['<input class="num">', '<textarea class="num"></textarea>']) {
          document.body.insertAdjacentHTML('beforeend', html.replace('class', 'data-probe class'));
        }
        const all = [...ids.map((id) => document.querySelector(id)), ...document.querySelectorAll('[data-probe]')];
        return all.map((e) => [e.id || e.tagName, getComputedStyle(e).fontFamily]);
      }, ids);
      for (const [name, family] of got) assert.match(family, /^"Space Mono"/, `${file} ${name}: ${family}`);
    }
  } finally {
    await browser.close();
  }
});
