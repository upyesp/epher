// Browser regression for the guide's solar3d time animation (ADR-0090,
// the "the slider appears but play does not move the planets" report of
// 2026-11-22, and the ADR-0091 amendment): the guide hands out
// `const t = now()` + `solar3d t`, a multi-piece submit whose
// script-scoped constant evaporates from the session when its scope
// closes (ADR-0012 amendment). The knob resolves against the pane's
// draw-time environment, the solar time knob spans the OUTERMOST
// DISPLAYED orbit — one ~24 s play cycle completes exactly that orbit
// (ADR-0091) — and a legend toggle re-spans the knob and resets the
// zoom to fit what is still shown. Before, the knob's ±2-day window
// moved Earth ~2° across the whole track and a play tick stepped 2.4
// hours of orbital time: the graphic read as frozen (and under
// prefers-reduced-motion a press stepped once, invisibly).
//
// The pane also says when it is (ADR-0106): an epoch line under the
// "Solar system" title carries the core epoch label for the drawn
// Julian Date (`2020-07-01 00:00 UTC · JD 2459031.5`) and follows the
// knob and the play; the time knob's value names the calendar date and
// clock time (its title is the same epoch label, the Julian Date sits
// beside it) instead of a bare number; and the range input has an
// accessible name, "Time (Julian Date) <knob>", that resolves in the
// accessibility tree. A curve pane's slider rows keep their bare
// 3-decimal value and unnamed range.
//
//   A11Y_DIST=_site/pwa node scripts/browser/solar-animate.mjs
//
// Drives the real PWA in headless Chrome: submits the example exactly
// as printed (two lines, one Enter), then asserts the slider row and
// play button exist with the outermost-orbit sweep, a drag moves the
// planets, playback steps the value, animates the scene, is announced
// (aria-pressed, 'Stop animating' label), survives a mid-play legend
// toggle, and that toggling re-spans the knob and refits the frame.
// Exits nonzero on any failure.
import puppeteer from 'puppeteer';
import { startPwaServer } from '../a11y/serve.mjs';
import { findChrome } from '../a11y/chrome.mjs';

const PORT = Number(process.env.A11Y_PORT ?? 8745);

const failures = [];
const check = (name, ok, detail = '') => {
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? `; ${detail}` : ''}`);
  if (!ok) failures.push({ name, detail });
};

const browser = await puppeteer.launch({
  headless: 'new',
  executablePath: findChrome(),
  args: ['--no-sandbox'],
});
const { server, base: BASE } = await startPwaServer({ port: PORT });

const page = await browser.newPage();
await page.setViewport({ width: 1280, height: 900 });
await page.goto(BASE, { waitUntil: 'networkidle0' });
await new Promise((r) => setTimeout(r, 600));

// The guide's example, submitted exactly as printed: two lines, one
// Enter (the multiline script path).
await page.evaluate(() => {
  const ta = document.querySelector('textarea');
  ta.focus();
  ta.value = 'const t = now()\nsolar3d t';
  ta.dispatchEvent(new Event('input', { bubbles: true }));
});
await page.keyboard.press('Enter');
await new Promise((r) => setTimeout(r, 900));

const pane = () =>
  page.evaluate(() => {
    const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
      /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    );
    if (!pane) return null;
    const row = pane.querySelector('.sliders .slider');
    const range = row?.querySelector('input[type=range]') ?? null;
    return {
      row: !!row,
      name: row?.querySelector('.slider-name')?.textContent ?? null,
      value: row?.querySelector('.slider-value')?.textContent ?? null,
      // The value cell's title and the muted Julian Date beside it.
      valueTitle: row?.querySelector('.slider-value')?.getAttribute('title') ?? null,
      jd: row?.querySelector('.slider-jd')?.textContent ?? null,
      pressed: row?.querySelector('button.play-btn')?.getAttribute('aria-pressed') ?? null,
      label: row?.querySelector('button.play-btn')?.getAttribute('aria-label') ?? null,
      range,
      rangeName: range?.getAttribute('aria-label') ?? null,
      rangeValue: range ? Number(range.value) : null,
      // The epoch line: the element right under the pane's title.
      epoch: pane.querySelector('.graph3d-title + .solar-epoch')?.textContent ?? null,
      // The planets: every positioned dot circle in the plot.
      dots: [...pane.querySelectorAll('.plot-box circle')].map((c) => [
        c.getAttribute('cx'),
        c.getAttribute('cy'),
      ]),
      // The frame: the plot SVG's viewBox ("x y w h") — the zoom fit.
      viewW: (() => {
        const vb = pane.querySelector('.plot-box svg')?.getAttribute('viewBox');
        return vb ? Number(vb.split(/\s+/)[2]) : null;
      })(),
      // The legend: one checkbox per planet, aria-label = name; the
      // pinned Sun (ADR-0104) is a plain entry with no checkbox.
      checks: [...pane.querySelectorAll('.legend-solar input[type=checkbox]')].map((c) => ({
        name: c.getAttribute('aria-label'),
        checked: c.checked,
      })),
      pinnedSun: [...pane.querySelectorAll('.legend-solar .legend-item')].some(
        (li) => /^Sun$/.test(li.textContent.trim()) && !li.querySelector('input'),
      ),
      dotNames: [...pane.querySelectorAll('.plot-box circle title')].map((t) => t.textContent),
      span: (() => {
        const range = pane.querySelector('.sliders .slider input[type=range]');
        return range ? Number(range.max) - Number(range.min) : 0;
      })(),
    };
  });

const toggleBody = async (name) => {
  await page.evaluate((body) => {
    const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
      /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    );
    const box = [...pane.querySelectorAll('.legend-solar input[type=checkbox]')].find(
      (c) => c.getAttribute('aria-label') === body,
    );
    box.click();
  }, name);
  await new Promise((r) => setTimeout(r, 600));
};

// The names the accessibility tree gives every slider (the audit's
// screen-reader layer reads the same snapshot): an aria-label on the
// range input is what names it, the visible `.slider-name` is not linked.
const sliderNames = async () => {
  const ax = await page.accessibility.snapshot();
  const names = [];
  const walk = (n) => {
    if (n.role === 'slider') names.push(n.name ?? '');
    (n.children ?? []).forEach(walk);
  };
  (ax.children ?? []).forEach(walk);
  return names;
};

// The core epoch label's shape, `2020-07-01 00:00 UTC · JD 2459031.5`:
// minutes, UTC, and a Julian Date with three decimals at most and no
// trailing zeros.
const EPOCH = /^\d{4}-\d{2}-\d{2} \d{2}:\d{2} UTC · JD \d+(?:\.\d{1,3})?$/;
const DATE_TIME = /^\d{4}-\d{2}-\d{2} \d{2}:\d{2}$/;
const JULIAN_DATE = /^JD \d+(?:\.\d{1,3})?$/;
// The Julian Date an epoch label spells, as a number.
const jdOf = (label) => Number(label.slice(label.indexOf('JD ') + 3));

const p0 = await pane();
check('the solar pane and its knob render', !!p0?.row, `knob ${p0?.name}, value ${p0?.value}`);
if (!p0?.row) {
  await page.screenshot({ path: '/tmp/solar-animate-fail.png' });
  await browser.close();
  server.close();
  console.error('solar-animate: the knob never rendered');
  process.exit(1);
}

// The pane says when it is (ADR-0106): the epoch line under the title
// is the core label for the drawn Julian Date - the knob's value, which
// the scene was drawn at - with the Julian Date spelled to the minute.
check(
  'the pane shows its epoch line under the title',
  EPOCH.test(p0.epoch ?? ''),
  `epoch "${p0.epoch}"`,
);
// The track's own value is quantised to its 0.1-day step, so the line's
// Julian Date must sit within one step of the knob; the value cell's
// title (below) pins it to the very instant.
check(
  'the epoch line names the knob\'s instant',
  Math.abs(jdOf(p0.epoch ?? '') - p0.rangeValue) <= 0.1,
  `epoch JD ${jdOf(p0.epoch ?? '')} vs knob ${p0.rangeValue}`,
);
// The knob's value names the date and clock time (no bare number), its
// title is the epoch label, and the Julian Date sits beside it.
check(
  "the knob's value names the date and time, not a bare Julian Date",
  DATE_TIME.test(p0.value ?? ''),
  `value "${p0.value}"`,
);
check('the Julian Date sits beside the knob value', JULIAN_DATE.test(p0.jd ?? ''), `jd "${p0.jd}"`);
check(
  "the knob's title is the epoch label",
  EPOCH.test(p0.valueTitle ?? '') && p0.valueTitle === p0.epoch,
  `title "${p0.valueTitle}"`,
);
// The range input's accessible name resolves in the accessibility tree;
// the play button keeps its own label and state.
const ax0 = await sliderNames();
check(
  'the time knob has an accessible name in the accessibility tree',
  ax0.includes(`Time (Julian Date) ${p0.name}`),
  `sliders ${JSON.stringify(ax0)}`,
);
check(
  'the play button keeps its label and state',
  /^animate t$/i.test(p0.label ?? '') && p0.pressed === 'false',
  `label "${p0.label}", aria-pressed ${p0.pressed}`,
);

// The outermost displayed orbit governs the sweep: everything shown
// means Pluto's ~248-year orbit (the ±2-day generic span would be 4
// wide, the ADR-0090 month 60).
const p0span = p0.span;
check(
  'the knob spans the outermost displayed orbit',
  p0span > 88_000 && p0span < 94_000,
  `span ${p0span} days (Pluto ~90.6k)`,
);

// Drag commits per input event and must move the planets.
await page.evaluate(() => {
  const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
    /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
  );
  const range = pane?.querySelector('.sliders .slider input[type=range]');
  if (!range) return;
  range.focus();
  range.value = String(Number(range.min) + (Number(range.max) - Number(range.min)) * 0.75);
  range.dispatchEvent(new Event('input', { bubbles: true }));
  range.dispatchEvent(new Event('change', { bubbles: true }));
});
await new Promise((r) => setTimeout(r, 700));
const p1 = await pane();
const dragMoved = p1.dots.length === p0.dots.length
  && p0.dots.some((d, i) => d[0] !== p1.dots[i][0] || d[1] !== p1.dots[i][1]);
check('a drag moves the planets', dragMoved);
// The epoch line and the knob's value follow the drag, and still name
// the same instant: the line's Julian Date is the knob's new value.
check(
  'the epoch line follows the drag',
  EPOCH.test(p1.epoch ?? '') && p1.epoch !== p0.epoch,
  `"${p0.epoch}" -> "${p1.epoch}"`,
);
check(
  "the knob's value follows the drag with the epoch label as its title",
  DATE_TIME.test(p1.value ?? '') && p1.value !== p0.value && p1.valueTitle === p1.epoch,
  `value "${p1.value}", title "${p1.valueTitle}"`,
);
check(
  'the epoch line still names the knob\'s instant after the drag',
  Math.abs(jdOf(p1.epoch ?? '') - p1.rangeValue) <= 0.1,
  `epoch JD ${jdOf(p1.epoch ?? '')} vs knob ${p1.rangeValue}`,
);

// Play animates the scene and is announced.
await page.evaluate(() => {
  const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
    /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
  );
  pane?.querySelector('.sliders .slider button.play-btn')?.click();
});
await new Promise((r) => setTimeout(r, 1500));
const p2 = await pane();
await new Promise((r) => setTimeout(r, 1500));
const p3 = await pane();
check(
  'playback is announced',
  p2?.pressed === 'true' && /stop/i.test(p2?.label ?? ''),
  `aria-pressed ${p2?.pressed}, label ${p2?.label}`,
);
check('play steps the value', p2?.value !== p3?.value, `${p2?.value} -> ${p3?.value}`);
const playMoved = JSON.stringify(p2.dots) !== JSON.stringify(p3.dots);
check('play animates the planets', playMoved);
check(
  'the epoch line follows play',
  EPOCH.test(p2?.epoch ?? '') && EPOCH.test(p3?.epoch ?? '') && p2.epoch !== p3.epoch,
  `"${p2?.epoch}" -> "${p3?.epoch}"`,
);
check(
  "the knob's title follows play",
  EPOCH.test(p2?.valueTitle ?? '') && EPOCH.test(p3?.valueTitle ?? '') && p2.valueTitle === p2.epoch && p3.valueTitle === p3.epoch,
  `"${p2?.valueTitle}" -> "${p3?.valueTitle}"`,
);

// A legend toggle mid-play re-spans the animation without stopping it
// (ADR-0091): Pluto off hands the sweep to Neptune (~165 y) and the
// planets keep moving.
await toggleBody('Pluto');
const p5 = await pane();
check(
  'a mid-play toggle keeps playback running',
  p5?.pressed === 'true' && /stop/i.test(p5?.label ?? ''),
  `aria-pressed ${p5?.pressed}`,
);
check(
  'a mid-play toggle re-spans the sweep',
  p5.span > 58_000 && p5.span < 62_000,
  `span ${p5.span} days (Neptune ~60.2k)`,
);
await new Promise((r) => setTimeout(r, 1200));
const p6 = await pane();
check('the re-spanned animation still moves', JSON.stringify(p5.dots) !== JSON.stringify(p6.dots));

// Stop keeps the pane.
await page.evaluate(() => {
  const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
    /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
  );
  pane?.querySelector('.sliders .slider button.play-btn')?.click();
});
await new Promise((r) => setTimeout(r, 400));
const p7 = await pane();
check('stop keeps the pane', !!p7?.row);

// Toggling refits the frame: the viewBox narrows when the outermost
// orbit leaves and widens when it returns (the zoom resets to fit).
const beforeFit = p7.viewW;
await toggleBody('Neptune');
const p8 = await pane();
check(
  'hiding the outermost orbit narrows the frame',
  p8.viewW < beforeFit * 0.75,
  `viewBox width ${beforeFit} -> ${p8.viewW}`,
);
await toggleBody('Neptune');
const p9 = await pane();
check(
  'restoring the orbit restores the same fit',
  Math.abs(p9.viewW - beforeFit) < beforeFit * 0.05,
  `viewBox width ${beforeFit} -> ${p9.viewW}`,
);

// Every planet hidden: the month fallback keeps the knob and the pane
// alive (the ADR-0039 framed pane). Pluto is still hidden from the
// mid-play toggle, so the loop covers the other eight. The Sun is
// pinned (ADR-0104): no checkbox for it, and it still draws.
for (const body of ['Mercury', 'Venus', 'Earth', 'Mars', 'Jupiter', 'Saturn', 'Uranus', 'Neptune']) {
  await toggleBody(body);
}
const p10 = await pane();
check(
  'nothing displayed falls back to the month window',
  p10.span > 50 && p10.span < 70,
  `span ${p10.span} days`,
);
check(
  'the planets-hidden pane keeps its frame and legend with the pinned Sun drawn (ADR-0040, ADR-0104)',
  !!p10.row && !!p10.viewW && p10.checks.length === 9 && p10.pinnedSun && JSON.stringify(p10.dotNames) === '["Sun"]',
  `frame ${p10.viewW}, ${p10.checks.length} planet checkboxes, dots ${JSON.stringify(p10.dotNames)}`,
);
for (const body of ['Mercury', 'Venus', 'Earth', 'Mars', 'Jupiter', 'Saturn', 'Uranus', 'Neptune', 'Pluto']) {
  await toggleBody(body);
}
const p11 = await pane();
check(
  're-checking everything restores the outermost sweep',
  p11.span > 88_000 && p11.span < 94_000,
  `span ${p11.span} days`,
);

// A knob at 390 px stays legible: the epoch line and the date value fit
// the pane without pushing the track off it (the Julian Date beside the
// value yields - it stays in the value's title and the epoch line).
await page.setViewport({ width: 390, height: 800 });
await new Promise((r) => setTimeout(r, 500));
const narrow = await page.evaluate(() => {
  const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
    /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
  );
  if (!pane) return null;
  const row = pane.querySelector('.sliders .slider');
  const range = row.querySelector('input[type=range]');
  const jd = row.querySelector('.slider-jd');
  return {
    epoch: pane.querySelector('.graph3d-title + .solar-epoch')?.textContent ?? null,
    value: row.querySelector('.slider-value')?.textContent ?? null,
    title: row.querySelector('.slider-value')?.getAttribute('title') ?? null,
    rangeWidth: range.getBoundingClientRect().width,
    jdShown: !!jd && getComputedStyle(jd).display !== 'none',
    overflows: row.scrollWidth > row.clientWidth + 1,
  };
});
check(
  'the epoch line and the knob value stay legible at 390 px',
  !!narrow &&
    EPOCH.test(narrow.epoch) &&
    DATE_TIME.test(narrow.value) &&
    narrow.title === narrow.epoch &&
    narrow.rangeWidth >= 96 &&
    !narrow.overflows,
  narrow
    ? `epoch "${narrow.epoch}", value "${narrow.value}", track ${narrow.rangeWidth.toFixed(0)} px, jd shown ${narrow.jdShown}, overflows ${narrow.overflows}`
    : 'no solar pane',
);
await page.setViewport({ width: 1280, height: 900 });
await new Promise((r) => setTimeout(r, 300));

// Other panes' slider rows are unchanged: a curve knob keeps its bare
// 3-decimal value, no title, no Julian Date, and an unnamed range; no
// epoch line sits on a curve pane.
await page.evaluate(() => {
  const ta = document.querySelector('textarea');
  ta.focus();
  ta.value = 'const a = 1\ngraph sin(a * x)';
  ta.dispatchEvent(new Event('input', { bubbles: true }));
});
await page.keyboard.press('Enter');
await new Promise((r) => setTimeout(r, 900));
const curve = await page.evaluate(() => {
  const pane = [...document.querySelectorAll('section.graph')].find((s) => !s.classList.contains('graph3d'));
  const row = pane?.querySelector('.sliders .slider');
  return {
    row: !!row,
    name: row?.querySelector('.slider-name')?.textContent ?? null,
    value: row?.querySelector('.slider-value')?.textContent ?? null,
    valueTitle: row?.querySelector('.slider-value')?.getAttribute('title') ?? null,
    jd: !!row?.querySelector('.slider-jd'),
    rangeName: row?.querySelector('input[type=range]')?.getAttribute('aria-label') ?? null,
    epochLines: document.querySelectorAll('.solar-epoch').length,
    playLabel: row?.querySelector('button.play-btn')?.getAttribute('aria-label') ?? null,
  };
});
const axCurve = await sliderNames();
check(
  'a curve knob keeps its bare value, unnamed range and no epoch line',
  curve.row &&
    curve.name === 'a' &&
    curve.value === '1.000' &&
    curve.valueTitle === null &&
    !curve.jd &&
    curve.rangeName === null &&
    curve.epochLines === 0 &&
    /^animate a$/i.test(curve.playLabel ?? '') &&
    !axCurve.includes(`Time (Julian Date) a`),
  JSON.stringify(curve),
);

await browser.close();
server.close();

if (failures.length > 0) {
  console.error(`solar-animate: ${failures.length} failure(s)`);
  process.exit(1);
}
console.log('solar-animate: all cases pass');
