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
// The frame presets (ADR-0107, #454) ride the same path: the labelled
// group of three buttons beside the legend moves the checkboxes through
// the legend's own handler, so the refit, the zoom reset and the
// re-span (of the knob and of a running play) happen once, where a
// manual toggle makes them happen; and the solar pane carries its own
// hint while the other 3D panes keep the generic one.
// The graph gestures are non-passive (#455): a two-notch wheel over the
// solar pane (and a two-finger pinch, and the arrow keys that rotate the
// scene) really stop the page's default action, so the page never scrolls
// (the document is unlocked first — the app is pinned to the viewport,
// ADR-0016) and the console logs no passive-listener message.
// The sweep selector (#459, ADR-0107) beside the knob picks what one
// knob window / play cycle covers (Inner = Mars's orbit, Giants =
// Jupiter's, read from the full scene whatever the legend hides; All =
// the outermost shown orbit; default All; resets on a fresh solar
// submission or clear), and the solar knob's track is anchored (#459,
// ADR-0109): min/max stay put while dragged so a real 50%→80% pointer
// drag lands at 80% of the same window, two drags compound linearly,
// and a legend toggle re-centres on the drawn instant. Changing the
// sweep mid-play re-spans the running play without stopping it, still
// at ~24 s per cycle.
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

// The passive-listener intervention message Chrome logs when a passive
// listener calls preventDefault (#455).
const PASSIVE_LISTENER = /preventDefault inside passive event listener/i;

// The app pins itself to the viewport (ADR-0016: `body { overflow:
// hidden; height: 100dvh }`), so a wheel over the pane has nothing to
// scroll even through a passive listener. Unlock the document and add a
// page's worth of space below the app, then scroll down a little: a
// scroll that slipped past the pane's wheel listener shows as a changed
// `window.scrollY` in either direction (the same probe as graph-zoom.mjs).
const SCROLL_TO = 200;
const unlockPage = async (page) => {
  await page.evaluate((top) => {
    const style = document.createElement('style');
    style.textContent =
      'html, body { height: auto !important; min-height: 0 !important; overflow: visible !important; display: block !important; }';
    document.head.appendChild(style);
    const spacer = document.createElement('div');
    spacer.style.height = '1600px';
    document.body.appendChild(spacer);
    window.scrollTo(0, top);
  }, SCROLL_TO);
  await new Promise((r) => setTimeout(r, 200));
  return page.evaluate(() => ({
    scrollable: document.scrollingElement.scrollHeight > window.innerHeight,
    scrollY: window.scrollY,
  }));
};

const browser = await puppeteer.launch({
  headless: 'new',
  executablePath: findChrome(),
  args: ['--no-sandbox'],
});
const { server, base: BASE } = await startPwaServer({ port: PORT });

const page = await browser.newPage();
const consoleMessages = [];
page.on('console', (m) => consoleMessages.push(m.text()));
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
      rows: pane.querySelectorAll('.sliders .slider').length,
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
      // The frame presets (ADR-0107): the labelled group beside the
      // legend and its buttons by name. "Beside" is geometry: to the
      // legend's right, alongside its rows.
      presets: (() => {
        const group = pane.querySelector('.solar-presets');
        if (!group) return null;
        const by = group.getAttribute('aria-labelledby');
        const label = by
          ? document.getElementById(by)?.textContent.trim()
          : group.getAttribute('aria-label');
        const gb = group.getBoundingClientRect();
        const lb = pane.querySelector('.legend-solar')?.getBoundingClientRect();
        return {
          role: group.getAttribute('role'),
          label: label ?? null,
          buttons: [...group.querySelectorAll('button')].map((b) => b.textContent.trim()),
          right: !!lb && gb.left >= lb.right - 1,
          alongside: !!lb && gb.top >= lb.top - 1 && gb.top <= lb.bottom,
        };
      })(),
      hint: pane.querySelector('.graph3d-hint')?.textContent ?? null,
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

// Where a gesture lands: the centre of the solar pane's plot.
const plotCentre = () =>
  page.evaluate(() => {
    const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
      /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    );
    const r = pane.querySelector('.plot-box svg').getBoundingClientRect();
    return { x: r.x + r.width / 2, y: r.y + r.height / 2 };
  });

const scrollYNow = () => page.evaluate(() => window.scrollY);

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

// ---- the frame presets (ADR-0107) ---------------------------------------
// Inner checks Mercury to Mars, Giants Jupiter to Neptune, All every
// planet including Pluto: the legend's checkboxes move (they stay the
// single source of truth) and the pane answers exactly as it does to a
// manual toggle. The expected frames come from the same oracle the
// manual toggles give, not from a recomputation: a preset must land on
// the frame the hand-ticked legend lands on.
const INNER = ['Mercury', 'Venus', 'Earth', 'Mars'];
const GIANTS = ['Jupiter', 'Saturn', 'Uranus', 'Neptune'];
const EVERYONE = [...INNER, ...GIANTS, 'Pluto'];
const checkedNames = (p) => p.checks.filter((c) => c.checked).map((c) => c.name);
const near = (a, b, tol = 0.01) => Math.abs(a - b) <= b * tol;

const clickPreset = async (name) => {
  await page.evaluate((want) => {
    const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
      /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    );
    [...pane.querySelectorAll('.solar-presets button')].find(
      (b) => b.textContent.trim() === want,
    )?.click();
  }, name);
  await new Promise((r) => setTimeout(r, 600));
};

// One wheel notch up over the plot: the camera moves half as far back.
const zoomIn = async () => {
  const spot = await page.evaluate(() => {
    const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
      /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    );
    const r = pane.querySelector('.plot-box svg').getBoundingClientRect();
    return { x: r.left + r.width / 2, y: r.top + r.height / 2 };
  });
  await page.mouse.move(spot.x, spot.y);
  await page.mouse.wheel({ deltaY: -300 });
  await new Promise((r) => setTimeout(r, 600));
};

const setPlay = async () => {
  await page.evaluate(() => {
    const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
      /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    );
    pane?.querySelector('.sliders .slider button.play-btn')?.click();
  });
  await new Promise((r) => setTimeout(r, 600));
};

const q0 = await pane();
check(
  'a labelled group of three preset buttons sits beside the legend',
  q0.presets?.role === 'group' &&
    q0.presets?.label === 'Show' &&
    JSON.stringify(q0.presets?.buttons) === '["Inner","Giants","All"]' &&
    q0.presets?.right &&
    q0.presets?.alongside,
  `role ${q0.presets?.role}, label ${q0.presets?.label}, buttons ${JSON.stringify(q0.presets?.buttons)}`,
);

await clickPreset('Inner');
const q1 = await pane();
check(
  'Inner leaves exactly Mercury to Mars checked and fits the frame to Mars',
  JSON.stringify(checkedNames(q1)) === JSON.stringify(INNER) && q1.viewW < q0.viewW * 0.06,
  `checked ${JSON.stringify(checkedNames(q1))}, viewBox width ${q0.viewW} -> ${q1.viewW}`,
);
check(
  'Inner re-spans the knob to Mars\'s orbit',
  q1.span > 680 && q1.span < 695,
  `span ${q1.span} days (Mars ~687)`,
);
check(
  'a preset keeps the pinned Sun drawn without a checkbox',
  q1.pinnedSun && q1.dotNames.includes('Sun') && q1.checks.length === 9,
  `dots ${JSON.stringify(q1.dotNames)}, ${q1.checks.length} planet checkboxes`,
);

await clickPreset('Giants');
const q2 = await pane();
check(
  'Giants leaves Jupiter to Neptune checked and fits the frame to Neptune',
  JSON.stringify(checkedNames(q2)) === JSON.stringify(GIANTS) &&
    q2.viewW > q0.viewW * 0.5 &&
    q2.viewW < q0.viewW * 0.75,
  `checked ${JSON.stringify(checkedNames(q2))}, viewBox width ${q0.viewW} -> ${q2.viewW}`,
);
check(
  'Giants re-spans the knob to its outermost shown orbit (Neptune)',
  q2.span > 58_000 && q2.span < 62_000,
  `span ${q2.span} days (Neptune ~60.2k)`,
);

await clickPreset('All');
const q3 = await pane();
check(
  'All checks all nine planets and restores the full frame and sweep',
  JSON.stringify(checkedNames(q3)) === JSON.stringify(EVERYONE) &&
    near(q3.viewW, q0.viewW) &&
    q3.span > 88_000 &&
    q3.span < 94_000,
  `checked ${JSON.stringify(checkedNames(q3))}, viewBox width ${q0.viewW} -> ${q3.viewW}, span ${q3.span} days`,
);

// The same frames the hand-ticked legend lands on: the preset is the
// manual path, not a second rule.
for (const body of ['Jupiter', 'Saturn', 'Uranus', 'Neptune', 'Pluto']) await toggleBody(body);
const manualInner = await pane();
for (const body of ['Jupiter', 'Saturn', 'Uranus', 'Neptune', 'Pluto']) await toggleBody(body);
for (const body of [...INNER, 'Pluto']) await toggleBody(body);
const manualGiants = await pane();
for (const body of [...INNER, 'Pluto']) await toggleBody(body);
check(
  'a preset lands on the frame the manual toggles land on',
  near(q1.viewW, manualInner.viewW) && near(q2.viewW, manualGiants.viewW),
  `Inner ${q1.viewW} vs ${manualInner.viewW}, Giants ${q2.viewW} vs ${manualGiants.viewW}`,
);

// A zoomed-in pane: the preset resets the zoom with the fit, like a
// manual toggle does.
await zoomIn();
const z1 = await pane();
await clickPreset('Giants');
const z2 = await pane();
check(
  'a preset resets the zoom to the fit',
  z1.viewW < q3.viewW * 0.8 && near(z2.viewW, manualGiants.viewW),
  `viewBox width ${q3.viewW} -> ${z1.viewW} (wheel) -> ${z2.viewW} (Giants)`,
);

// A preset mid-play re-spans the running animation without stopping it.
await clickPreset('All');
await setPlay();
const r1 = await pane();
await clickPreset('Giants');
const r2 = await pane();
check(
  'a mid-play preset keeps playback running',
  r1.pressed === 'true' && r2.pressed === 'true' && /stop/i.test(r2.label ?? ''),
  `aria-pressed ${r2.pressed}, label ${r2.label}`,
);
check(
  'a mid-play preset re-spans the sweep',
  r1.span > 88_000 && r2.span > 58_000 && r2.span < 62_000,
  `span ${r1.span} -> ${r2.span} days (Neptune ~60.2k)`,
);
await new Promise((r) => setTimeout(r, 1200));
const r3 = await pane();
check('the re-spanned animation still moves', JSON.stringify(r2.dots) !== JSON.stringify(r3.dots));
await setPlay();
const r4 = await pane();
check('stop after a preset keeps the pane', !!r4?.row && r4.pressed === 'false', `aria-pressed ${r4.pressed}`);

// ---- the solar-specific hint (#454) --------------------------------------
// The solar pane says what its own controls do (orbit, zoom, unchecking a
// planet, the sweep, the play button); the other 3D panes keep the generic
// rotation-sliders hint.
const hint = q0.hint ?? '';
check(
  'the solar pane shows its own hint, not the rotation-sliders one',
  /uncheck/i.test(hint) && /sweep/i.test(hint) && /play/i.test(hint) && !/rotation sliders/i.test(hint),
  `hint ${JSON.stringify(hint)}`,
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

// A wheel over the solar pane (ADR-0038 zoom, #455): two trusted notches
// (deltaY < 0 = zoom in) on the unlocked page. Trusted events, not
// dispatchEvent: a synthetic wheel never runs the default action, so it
// could not show the page scrolling. The zoom shows as the frame: the
// plot's viewBox narrows while the fixed-px markers keep their size.
const unlocked = await unlockPage(page);
check(
  'the page is taller than the viewport (a scroll would show)',
  unlocked.scrollable && unlocked.scrollY === SCROLL_TO,
  `scrollY ${unlocked.scrollY}`,
);
const centre = await plotCentre();
await page.mouse.move(centre.x, centre.y);
const beforeWheel = await pane();
for (let i = 0; i < 2; i++) {
  await page.mouse.wheel({ deltaY: -120 });
  await new Promise((r) => setTimeout(r, 300));
}
const afterWheel = await pane();
check(
  'wheel over the solar pane zooms the system in',
  beforeWheel.viewW > 0 && afterWheel.viewW < beforeWheel.viewW * 0.8,
  `frame width ${beforeWheel.viewW} -> ${afterWheel.viewW}`,
);
const scrollYAfterWheel = await scrollYNow();
check(
  'zooming does not scroll the page',
  scrollYAfterWheel === SCROLL_TO,
  `scrollY ${SCROLL_TO} -> ${scrollYAfterWheel}`,
);
const passive = consoleMessages.filter((m) => PASSIVE_LISTENER.test(m));
check(
  'the console carries no passive-listener message',
  passive.length === 0,
  passive.join(' | '),
);

// A two-finger pinch over the solar pane (ADR-0035 amendment, #455): the
// touch fallback's touchstart and touchmove listeners are registered
// non-passively too, so their preventDefault() really cancels the gesture
// (the event's defaultPrevented flag) while the distance ratio still
// zooms the scene.
const pinchCentre = await plotCentre();
const pinch = await page.evaluate(({ x, y }) => {
  const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
    /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
  );
  const svg = pane.querySelector('.plot-box svg');
  const touch = (id, dx) => new Touch({ identifier: id, target: svg, clientX: x + dx, clientY: y });
  const fire = (type, touches) => {
    const ev = new TouchEvent(type, {
      bubbles: true,
      cancelable: true,
      touches,
      targetTouches: touches,
      changedTouches: touches,
    });
    svg.dispatchEvent(ev);
    return ev.defaultPrevented;
  };
  const startPrevented = fire('touchstart', [touch(1, -40), touch(2, 40)]);
  const movePrevented = fire('touchmove', [touch(1, -80), touch(2, 80)]);
  return { startPrevented, movePrevented };
}, pinchCentre);
await new Promise((r) => setTimeout(r, 300));
const afterPinch = await pane();
check(
  'a pinch prevents the default touch actions',
  pinch.startPrevented && pinch.movePrevented,
  `prevented touchstart=${pinch.startPrevented} touchmove=${pinch.movePrevented}`,
);
check(
  'a pinch zooms the system',
  afterWheel.viewW > 0 && afterPinch.viewW < afterWheel.viewW * 0.8,
  `frame width ${afterWheel.viewW} -> ${afterPinch.viewW}`,
);
const pinchPassive = consoleMessages.filter((m) => PASSIVE_LISTENER.test(m));
check(
  'the console carries no passive-listener message after a pinch',
  pinchPassive.length === 0,
  pinchPassive.join(' | '),
);

// Arrow keys on the focused plot (#455): the keydown listener that rotates
// the scene is registered non-passively too, so the arrow that rotates no
// longer scrolls the page (the default action of an arrow key on a focused
// element) and logs no passive-listener message.
const focused = await page.evaluate(() => {
  const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
    /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
  );
  const svg = pane.querySelector('.plot-box svg');
  svg.focus();
  return document.activeElement === svg;
});
check('the plot takes focus for the arrow keys', focused);
const beforeArrow = await pane();
const scrollBeforeArrow = await scrollYNow();
await page.keyboard.press('ArrowDown');
await new Promise((r) => setTimeout(r, 400));
const afterArrow = await pane();
const scrollAfterArrow = await scrollYNow();
check(
  'arrow keys rotate the scene',
  JSON.stringify(afterArrow.dots) !== JSON.stringify(beforeArrow.dots),
  `${beforeArrow.dots.length} dots`,
);
check(
  'arrow keys do not scroll the page',
  scrollAfterArrow === scrollBeforeArrow,
  `scrollY ${scrollBeforeArrow} -> ${scrollAfterArrow}`,
);
const arrowPassive = consoleMessages.filter((m) => PASSIVE_LISTENER.test(m));
check(
  'the console carries no passive-listener message after an arrow key',
  arrowPassive.length === 0,
  arrowPassive.join(' | '),
);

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

await page.evaluate(() => {
  const ta = document.querySelector('textarea');
  ta.focus();
  ta.value = 'graph3d sin(x) * cos(y)';
  ta.dispatchEvent(new Event('input', { bubbles: true }));
});
await page.keyboard.press('Enter');
await new Promise((r) => setTimeout(r, 900));
const allHints = await page.evaluate(() =>
  [...document.querySelectorAll('section.graph3d')].map((s) => ({
    solar: /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    hint: s.querySelector('.graph3d-hint')?.textContent ?? null,
  })),
);
const others = allHints.filter((p) => !p.solar);
check(
  'another 3D pane keeps the generic hint',
  others.length > 0 && others.every((p) => /rotation sliders/i.test(p.hint ?? '') && p.hint !== hint),
  `panes ${JSON.stringify(allHints)}`,
);


// ---- the time knob on every solar pane (#458, ADR-0109) ------------------
// A solar pane whose time expression references no tunable constant — a
// literal `solar3d jd(2020, 7, 1)` or `solar3d now()` — shows one
// anonymous time knob named `t`, bound to the scene's own instant. It
// carries the date value and the accessible name, dragging it rebuilds
// the scene (the epoch line and the planet dots follow), play animates
// from there and wraps at the end of the sweep, and the knob is
// anonymous: it defines no session constant and adds nothing to history,
// so the submitted expression stays as typed. A pane whose time
// expression does use a tunable constant keeps exactly its constant
// knob — never a second synthetic one.
const wait = (ms) => new Promise((r) => setTimeout(r, ms));
const submit = async (text) => {
  await page.evaluate((value) => {
    const ta = document.querySelector('textarea');
    ta.focus();
    ta.value = value;
    ta.dispatchEvent(new Event('input', { bubbles: true }));
  }, text);
  await page.keyboard.press('Enter');
  await wait(900);
};
const historyState = () =>
  page.evaluate(() => {
    const rows = [...document.querySelectorAll('.history-row .history-item')];
    // The list renders newest first.
    return { count: rows.length, newest: rows[0]?.textContent ?? '' };
  });
const resultText = () =>
  page.evaluate(() => document.querySelector('#epher-result')?.textContent.trim() ?? '');
const dragKnob = async (fraction) => {
  await page.evaluate((f) => {
    const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
      /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    );
    const range = pane?.querySelector('.sliders .slider input[type=range]');
    if (!range) return;
    range.focus();
    range.value = String(Number(range.min) + (Number(range.max) - Number(range.min)) * f);
    range.dispatchEvent(new Event('input', { bubbles: true }));
    range.dispatchEvent(new Event('change', { bubbles: true }));
  }, fraction);
  await wait(700);
};
const clickSolarPlay = async () => {
  await page.evaluate(() => {
    const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
      /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    );
    pane?.querySelector('.sliders .slider button.play-btn')?.click();
  });
};

const dotsChanged = (a, b) => JSON.stringify(a.dots) !== JSON.stringify(b.dots);

// A fresh page: the earlier sections defined `const t = now()` and
// played with it, and the acceptance that the anonymous knob defines no
// constant asks what `t` resolves to in a session that never did.
await page.goto(BASE, { waitUntil: 'networkidle0' });
await wait(600);

// The literal instant: `solar3d jd(2020, 7, 1)`.
await submit('solar3d jd(2020, 7, 1)');
const j0 = await pane();
check(
  'a literal solar3d jd(2020, 7, 1) pane shows one anonymous time knob named t',
  j0?.rows === 1 &&
    j0.name === 't' &&
    j0.rangeName === 'Time (Julian Date) t' &&
    /^animate t$/i.test(j0.label ?? ''),
  `rows ${j0?.rows}, name ${j0?.name}, aria ${j0?.rangeName}, play "${j0?.label}"`,
);
check(
  'the literal pane\'s knob shows the chosen date and its epoch line',
  j0?.epoch === '2020-07-01 00:00 UTC · JD 2459031.5' &&
    j0.value === '2020-07-01 00:00' &&
    j0.jd === 'JD 2459031.5' &&
    j0.valueTitle === j0.epoch,
  `epoch "${j0?.epoch}", value "${j0?.value}", jd "${j0?.jd}", title "${j0?.valueTitle}"`,
);
const jx = await sliderNames();
check(
  'the literal pane\'s time knob has an accessible name in the accessibility tree',
  jx.includes('Time (Julian Date) t'),
  `sliders ${JSON.stringify(jx)}`,
);
const jh0 = await historyState();
check(
  'the literal pane keeps its expression as typed in history',
  jh0.count > 0 && jh0.newest.includes('solar3d jd(2020, 7, 1)'),
  `history ${jh0.count}, newest "${jh0.newest}"`,
);

await dragKnob(0.75);
const j1 = await pane();
check(
  'dragging the literal pane\'s t knob moves the epoch line and the planets',
  EPOCH.test(j1?.epoch ?? '') &&
    j1.epoch !== j0.epoch &&
    DATE_TIME.test(j1.value ?? '') &&
    j1.value !== j0.value &&
    j1.valueTitle === j1.epoch &&
    dotsChanged(j0, j1),
  `epoch "${j0.epoch}" -> "${j1?.epoch}", value "${j0.value}" -> "${j1?.value}", dots moved ${dotsChanged(j0, j1)}`,
);
const jh1 = await historyState();
check(
  'scrubbing the literal pane\'s anonymous knob adds no history entry',
  jh1.count === jh0.count && jh1.newest === jh0.newest,
  `history ${jh0.count} -> ${jh1.count}`,
);

// Play from the literal instant: animates, wraps at the end of the sweep
// (it starts mid-track, so the wrap lands at the low end of the window),
// and stops on the second press.
const jStartJd = jdOf(j1.epoch);
const jSpan = j1.span;
await clickSolarPlay();
await wait(1200);
const j2 = await pane();
await wait(1200);
const j3 = await pane();
check(
  'play animates the literal pane and is announced',
  j2?.pressed === 'true' &&
    /stop/i.test(j2?.label ?? '') &&
    j2.value !== j3?.value &&
    j2.epoch !== j3?.epoch &&
    dotsChanged(j2, j3),
  `aria-pressed ${j2?.pressed}, label "${j2?.label}", value "${j2?.value}" -> "${j3?.value}", dots moved ${dotsChanged(j2, j3)}`,
);
let jWrapped = false;
let jWrapDetail = '';
for (let i = 0; i < 55 && !jWrapped; i++) {
  await wait(300);
  const s = await pane();
  const jd = jdOf(s?.epoch ?? '');
  jWrapDetail = `start JD ${jStartJd}, now JD ${jd}, span ${jSpan}`;
  if (Number.isFinite(jd) && jd < jStartJd - jSpan / 4) jWrapped = true;
}
check('the literal pane\'s play wraps at the end of the sweep', jWrapped, jWrapDetail);
await clickSolarPlay();
await wait(400);
const j4 = await pane();
const jh2 = await historyState();
check(
  'stopping the literal pane\'s play keeps the anonymous knob and adds no history entry',
  j4?.rows === 1 && j4.name === 't' && j4.pressed === 'false' && jh2.count === jh0.count && jh2.newest === jh0.newest,
  `rows ${j4?.rows}, pressed ${j4?.pressed}, history ${jh2.count}`,
);
await submit('t');
const jt = await resultText();
check(
  'after scrubbing the literal pane, asking for t is still undefined',
  /unknown name:\s*t/i.test(jt),
  `result "${jt}"`,
);

// `solar3d now()` behaves the same.
await submit('solar3d now()');
const n0 = await pane();
check(
  'a literal solar3d now() pane shows one anonymous time knob named t with a date value',
  n0?.rows === 1 &&
    n0.name === 't' &&
    DATE_TIME.test(n0.value ?? '') &&
    EPOCH.test(n0.epoch ?? '') &&
    n0.rangeName === 'Time (Julian Date) t' &&
    /^animate t$/i.test(n0.label ?? ''),
  `rows ${n0?.rows}, name ${n0?.name}, value "${n0?.value}", epoch "${n0?.epoch}"`,
);
const nh0 = await historyState();
await dragKnob(0.3);
const n1 = await pane();
check(
  'dragging the now() pane\'s t knob moves the epoch line and the planets',
  EPOCH.test(n1?.epoch ?? '') &&
    n1.epoch !== n0.epoch &&
    n1.value !== n0.value &&
    dotsChanged(n0, n1),
  `epoch "${n0.epoch}" -> "${n1?.epoch}", dots moved ${dotsChanged(n0, n1)}`,
);
const nStartJd = jdOf(n1.epoch);
const nSpan = n1.span;
await clickSolarPlay();
await wait(1200);
const n2 = await pane();
await wait(1200);
const n3 = await pane();
check(
  'play animates the now() pane',
  n2?.pressed === 'true' &&
    n2.value !== n3?.value &&
    n2.epoch !== n3?.epoch &&
    dotsChanged(n2, n3),
  `value "${n2?.value}" -> "${n3?.value}", dots moved ${dotsChanged(n2, n3)}`,
);
let nWrapped = false;
let nWrapDetail = '';
for (let i = 0; i < 55 && !nWrapped; i++) {
  await wait(300);
  const s = await pane();
  const jd = jdOf(s?.epoch ?? '');
  nWrapDetail = `start JD ${nStartJd}, now JD ${jd}, span ${nSpan}`;
  if (Number.isFinite(jd) && jd < nStartJd - nSpan / 4) nWrapped = true;
}
check('the now() pane\'s play wraps at the end of the sweep', nWrapped, nWrapDetail);
await clickSolarPlay();
await wait(400);
const n4 = await pane();
const nh1 = await historyState();
check(
  'the now() pane\'s knob adds no history entry and keeps its expression as typed',
  n4?.rows === 1 &&
    n4.pressed === 'false' &&
    nh1.count === nh0.count &&
    nh1.newest === nh0.newest &&
    nh1.newest.includes('solar3d now()'),
  `history ${nh0.count} -> ${nh1.count}, newest "${nh1.newest}"`,
);
await submit('t');
const nt = await resultText();
check(
  'after scrubbing the now() pane, asking for t is still undefined',
  /unknown name:\s*t/i.test(nt),
  `result "${nt}"`,
);

// A constant-knob solar pane still shows exactly one knob — the constant
// itself, never a second synthetic `t`. The constant is defined
// interactively so it really is a session constant, not a script-scoped
// one that evaporates.
await submit('const t = now()');
await submit('solar3d t');
const c0 = await pane();
check(
  'a constant-knob solar pane still shows exactly one knob, not a second synthetic one',
  c0?.rows === 1 &&
    c0.name === 't' &&
    DATE_TIME.test(c0.value ?? '') &&
    EPOCH.test(c0.epoch ?? '') &&
    c0.rangeName === 'Time (Julian Date) t',
  `rows ${c0?.rows}, name ${c0?.name}, value "${c0?.value}", epoch "${c0?.epoch}"`,
);
await submit('t');
const ct = await resultText();
check(
  'the constant pane\'s knob is the session constant t',
  !/unknown name/i.test(ct) && /\d/.test(ct),
  `result "${ct}"`,
);

// ---- anchored knob and sweep selector (#459, ADR-0107 / ADR-0109) --------
// The sweep selector beside the knob picks what one knob window / play
// cycle covers (Inner = Mars's orbit, Giants = Jupiter's, All = the
// outermost shown orbit, default All), reading a fixed band's reference
// orbit from the full scene whatever the legend shows. A fresh solar
// submission (and clear) reset it to All. The knob's track is anchored:
// while dragged its min and max do not follow the value, so a real
// pointer drag from 50% to 80% of the track lands at 80% of the window
// it started in, two drags compound linearly, and only a structural
// change (here a legend toggle) re-centres the track on the drawn
// instant. Changing the sweep mid-play re-spans the running play without
// stopping it, still at ~24 s per cycle.
await page.goto(BASE, { waitUntil: 'networkidle0' });
await wait(600);

const sweepInfo = () =>
  page.evaluate(() => {
    const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
      /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    );
    if (!pane) return null;
    const group = pane.querySelector('.solar-sweep');
    const range = pane.querySelector('.sliders .slider input[type=range]');
    const by = group?.getAttribute('aria-labelledby');
    const rect = (() => {
      if (!range) return null;
      const r = range.getBoundingClientRect();
      return { left: r.left, top: r.top, width: r.width, height: r.height };
    })();
    return {
      hasSweep: !!group,
      withKnob: !!group && group.closest('.sliders') === pane.querySelector('.sliders'),
      role: group?.getAttribute('role') ?? null,
      label: group
        ? by
          ? document.getElementById(by)?.textContent.trim() ?? null
          : group.getAttribute('aria-label')
        : null,
      buttons: [...(group?.querySelectorAll('button') ?? [])].map((b) => ({
        name: b.textContent.trim(),
        pressed: b.getAttribute('aria-pressed'),
      })),
      min: range ? Number(range.min) : null,
      max: range ? Number(range.max) : null,
      value: range ? Number(range.value) : null,
      span: range ? Number(range.max) - Number(range.min) : null,
      rect,
      legend: [...pane.querySelectorAll('.legend-solar input[type=checkbox]')].map((c) => ({
        name: c.getAttribute('aria-label'),
        checked: c.checked,
      })),
      viewW: (() => {
        const vb = pane.querySelector('.plot-box svg')?.getAttribute('viewBox');
        return vb ? Number(vb.split(/\s+/)[2]) : null;
      })(),
      epoch: pane.querySelector('.graph3d-title + .solar-epoch')?.textContent ?? null,
      dots: [...pane.querySelectorAll('.plot-box circle')].map((c) => [
        c.getAttribute('cx'),
        c.getAttribute('cy'),
      ]),
      playPressed:
        pane.querySelector('.sliders .slider button.play-btn')?.getAttribute('aria-pressed') ??
        null,
      playLabel:
        pane.querySelector('.sliders .slider button.play-btn')?.getAttribute('aria-label') ?? null,
    };
  });

const pressedSweep = (s) => s?.buttons.find((b) => b.pressed === 'true')?.name ?? null;

const clickSweep = async (name) => {
  await page.evaluate((want) => {
    const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
      /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    );
    [...(pane?.querySelectorAll('.solar-sweep button') ?? [])].find(
      (b) => b.textContent.trim() === want,
    )?.click();
  }, name);
  await wait(500);
};

await submit('solar3d jd(2020, 7, 1)');
const w0 = await sweepInfo();
check(
  'the sweep selector is a labelled group beside the knob, defaulting to All',
  w0?.hasSweep &&
    w0.withKnob &&
    w0.role === 'group' &&
    w0.label === 'Sweep' &&
    JSON.stringify(w0.buttons.map((b) => b.name)) === '["Inner","Giants","All"]' &&
    pressedSweep(w0) === 'All' &&
    w0.span > 88_000 &&
    w0.span < 94_000,
  `role ${w0?.role}, label ${w0?.label}, withKnob ${w0?.withKnob}, buttons ${JSON.stringify(w0?.buttons)}, span ${w0?.span}`,
);

// A sweep change only re-spans the knob: the legend and frame stay put.
await clickSweep('Inner');
const w1 = await sweepInfo();
check(
  "the Inner sweep pins the knob span to Mars's orbit (~687 days)",
  pressedSweep(w1) === 'Inner' && w1.span > 680 && w1.span < 695,
  `pressed ${pressedSweep(w1)}, span ${w1.span} days`,
);
check(
  'changing the sweep leaves the legend and the frame alone',
  JSON.stringify(w1.legend) === JSON.stringify(w0.legend) && near(w1.viewW, w0.viewW),
  `view ${w0.viewW} -> ${w1.viewW}, checked ${w1.legend.filter((c) => c.checked).length}`,
);
// Even with Mars unchecked the Inner sweep stays on Mars's orbit.
await toggleBody('Mars');
const w2 = await sweepInfo();
check(
  "the Inner sweep reads Mars's orbit from the full scene even when Mars is unchecked",
  !w2.legend.find((c) => c.name === 'Mars')?.checked && w2.span > 680 && w2.span < 695,
  `span ${w2.span} days, Mars checked ${w2.legend.find((c) => c.name === 'Mars')?.checked}`,
);
await toggleBody('Mars');

await clickSweep('Giants');
const w3 = await sweepInfo();
check(
  "the Giants sweep pins the knob span to Jupiter's orbit (~4333 days)",
  pressedSweep(w3) === 'Giants' && w3.span > 4300 && w3.span < 4370,
  `pressed ${pressedSweep(w3)}, span ${w3.span} days`,
);
await toggleBody('Jupiter');
const w4 = await sweepInfo();
check(
  "the Giants sweep reads Jupiter's orbit from the full scene even when Jupiter is unchecked",
  !w4.legend.find((c) => c.name === 'Jupiter')?.checked && w4.span > 4300 && w4.span < 4370,
  `span ${w4.span} days, Jupiter checked ${w4.legend.find((c) => c.name === 'Jupiter')?.checked}`,
);
await toggleBody('Jupiter');

// A fixed sweep ignores a preset's hidden set too: with the giants shown
// the Inner sweep still spans Mars's orbit.
await clickSweep('Inner');
await clickPreset('Giants');
const w5 = await sweepInfo();
check(
  'a fixed sweep ignores the preset hidden set (Inner stays Mars with the giants shown)',
  pressedSweep(w5) === 'Inner' &&
    w5.span > 680 &&
    w5.span < 695 &&
    JSON.stringify(w5.legend.filter((c) => c.checked).map((c) => c.name)) ===
      '["Jupiter","Saturn","Uranus","Neptune"]',
  `pressed ${pressedSweep(w5)}, span ${w5.span} days`,
);
await clickPreset('All');

// All follows the outermost shown orbit.
await clickSweep('All');
await toggleBody('Pluto');
const w6 = await sweepInfo();
check(
  'the All sweep follows the outermost shown orbit (Neptune with Pluto hidden)',
  pressedSweep(w6) === 'All' && w6.span > 58_000 && w6.span < 62_000,
  `span ${w6.span} days`,
);
await toggleBody('Pluto');
const w7 = await sweepInfo();
check(
  'restoring Pluto restores the outermost sweep',
  pressedSweep(w7) === 'All' && w7.span > 88_000 && w7.span < 94_000,
  `span ${w7.span} days`,
);

// ---- the anchored knob window (#459) ----
// A fresh pane anchors the track on the drawn instant: the thumb sits in
// the middle of the window.
await submit('solar3d jd(2020, 7, 1)');
const a0 = await sweepInfo();
const fracOf = (s, v = s.value) => (v - s.min) / (s.max - s.min);
check(
  'a fresh solar pane anchors the knob on the drawn instant (thumb centred)',
  Math.abs(fracOf(a0) - 0.5) < 0.005,
  `value fraction ${fracOf(a0).toFixed(4)}, span ${a0.span.toFixed(0)} days`,
);

const ensureKnobVisible = async () => {
  await page.evaluate(() => {
    const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
      /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    );
    pane
      ?.querySelector('.sliders .slider input[type=range]')
      ?.scrollIntoView({ block: 'center', inline: 'nearest' });
  });
  await wait(200);
  return page.evaluate(() => {
    const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
      /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
    );
    const r = pane.querySelector('.sliders .slider input[type=range]').getBoundingClientRect();
    return { left: r.left, top: r.top, width: r.width, height: r.height };
  });
};
const dragTrack = async (fromFrac, toFrac) => {
  const r = await ensureKnobVisible();
  const y = r.top + r.height / 2;
  await page.mouse.move(r.left + r.width * fromFrac, y);
  await page.mouse.down();
  await page.mouse.move(r.left + r.width * toFrac, y, { steps: 10 });
  await page.mouse.up();
  await wait(700);
};

// A REAL pointer drag (trusted mouse events through the range thumb):
// 50% -> 80% of the track. The track's min/max stay the ones the fresh
// pane drew and the value lands at 80% of that same window (the small
// difference from 0.80 is the browser thumb inset at the track's ends).
await dragTrack(0.5, 0.8);
const a1 = await sweepInfo();
const f1 = fracOf(a1);
const drag1 = a1.value - a0.value;
check(
  'a real pointer drag 50%→80% keeps the anchored track (min and max unchanged)',
  Math.abs(a1.min - a0.min) < 1e-6 && Math.abs(a1.max - a0.max) < 1e-6,
  `min ${a0.min} -> ${a1.min}, max ${a0.max} -> ${a1.max}`,
);
check(
  'the drag lands at 80% of the window that existed when the drag began (thumb under the pointer)',
  Math.abs(f1 - 0.8) < 0.035 && Math.abs(drag1 - 0.3 * a0.span) < 0.04 * a0.span,
  `value fraction ${f1.toFixed(4)} (want ~0.80), moved ${drag1.toFixed(1)} days of ${a0.span.toFixed(0)} (want ~${(0.3 * a0.span).toFixed(0)})`,
);
check(
  'the drag moves the epoch line and the planets and the epoch names the knob instant',
  EPOCH.test(a1.epoch ?? '') &&
    a1.epoch !== a0.epoch &&
    dotsChanged(a0, a1) &&
    Math.abs(jdOf(a1.epoch) - a1.value) <= 0.1,
  `epoch "${a0.epoch}" -> "${a1.epoch}", JD knob ${a1.value}`,
);

// A keyboard step keeps the anchored track too.
await page.evaluate(() => {
  const pane = [...document.querySelectorAll('section.graph3d')].find((s) =>
    /solar/i.test(s.querySelector('.graph3d-title')?.textContent ?? ''),
  );
  pane?.querySelector('.sliders .slider input[type=range]')?.focus();
});
await page.keyboard.press('ArrowRight');
await wait(500);
const a1k = await sweepInfo();
check(
  'a keyboard step moves the value without moving the anchored min and max',
  Math.abs(a1k.min - a0.min) < 1e-6 &&
    Math.abs(a1k.max - a0.max) < 1e-6 &&
    a1k.value > a1.value &&
    a1k.value - a1.value <= 0.11,
  `value ${a1.value} -> ${a1k.value}, min ${a1k.min} == ${a0.min}`,
);

// A second real drag from the thumb's current place (80% -> 95%) adds a
// proportionally smaller, LINEAR step of the same anchored window: half
// the pointer distance, half the days - not exponential compounding.
const a1v = a1k.value;
await dragTrack(0.8, 0.95);
const a2 = await sweepInfo();
const drag2 = a2.value - a1v;
check(
  'two anchored drags compound linearly (half the pointer travel, half the days)',
  Math.abs(a2.min - a0.min) < 1e-6 &&
    Math.abs(a2.max - a0.max) < 1e-6 &&
    drag2 > 0 &&
    Math.abs(drag2 / drag1 - 0.5) < 0.1,
  `first ${drag1.toFixed(1)} days over 30% of the track, second ${drag2.toFixed(1)} days over 15% (ratio ${(drag2 / drag1).toFixed(3)}, want ~0.5)`,
);

// A legend toggle is a structural change: the track re-centres on the
// current value (thumb back in the middle) and re-spans for the shown
// bodies.
const beforeToggle = a2.value;
await toggleBody('Pluto');
const a3 = await sweepInfo();
check(
  'a legend toggle re-centres the anchored track on the current value',
  Math.abs(a3.min + a3.max - 2 * a3.value) <= 1.0 &&
    Math.abs(fracOf(a3) - 0.5) < 0.01 &&
    a3.span > 58_000 &&
    a3.span < 62_000,
  `centre ${((a3.min + a3.max) / 2).toFixed(2)} vs value ${a3.value.toFixed(2)} (was ${beforeToggle.toFixed(2)}), fraction ${fracOf(a3).toFixed(4)}, span ${a3.span.toFixed(0)}`,
);
// Restoring Pluto re-centres again on the kept value.
await toggleBody('Pluto');
const a4 = await sweepInfo();
check(
  'restoring the body re-centres the full sweep on the same value',
  Math.abs(fracOf(a4) - 0.5) < 0.01 && a4.span > 88_000 && a4.span < 94_000,
  `fraction ${fracOf(a4).toFixed(4)}, span ${a4.span.toFixed(0)}`,
);

// ---- a running play picks up a sweep change without stopping (#459) ----
await submit('solar3d jd(2020, 7, 1)');
await clickSolarPlay();
await wait(700);
const u0 = await sweepInfo();
const frameBeforeSweep = u0.viewW;
check(
  'a fresh solar play runs on the All sweep (~24 s per cycle)',
  u0.playPressed === 'true' && u0.span > 88_000 && u0.span < 94_000,
  `aria-pressed ${u0.playPressed}, span ${u0.span.toFixed(0)} days`,
);
await clickSweep('Giants');
const u1 = await sweepInfo();
check(
  'changing the sweep mid-play keeps playback running and re-spans its frozen window',
  u1.playPressed === 'true' &&
    /stop/i.test(u1.playLabel ?? '') &&
    u1.span > 4300 &&
    u1.span < 4370 &&
    near(u1.viewW, frameBeforeSweep),
  `aria-pressed ${u1.playPressed}, span ${u0.span.toFixed(0)} -> ${u1.span.toFixed(0)}, frame ${frameBeforeSweep} -> ${u1.viewW}`,
);
const uT0 = jdOf(u1.epoch);
await wait(1500);
const u2 = await sweepInfo();
const uDt = jdOf(u2.epoch) - uT0;
check(
  'the re-spanned play still lasts ~24 s per cycle',
  u2.playPressed === 'true' && uDt > u1.span * 0.02 && uDt < u1.span * 0.12,
  `JD advanced ${uDt.toFixed(1)} days in 1.5 s of a ${u1.span.toFixed(0)}-day cycle (want ~${((u1.span * 1.5) / 24).toFixed(0)})`,
);
check('the re-spanned play keeps animating the planets', dotsChanged(u1, u2));
await clickSolarPlay();
await wait(500);

// ---- fresh submission and clear reset the sweep to All (#459) ----
await clickSweep('Giants');
const rs0 = await sweepInfo();
await submit('solar3d jd(2020, 7, 1)');
const rs1 = await sweepInfo();
check(
  'a fresh solar3d submission resets the sweep to All',
  pressedSweep(rs0) === 'Giants' &&
    pressedSweep(rs1) === 'All' &&
    rs1.span > 88_000 &&
    rs1.span < 94_000,
  `before ${pressedSweep(rs0)} (${rs0.span.toFixed(0)} days), after ${pressedSweep(rs1)} (${rs1.span.toFixed(0)} days)`,
);
await clickSweep('Inner');
await submit('clear');
await submit('solar3d jd(2020, 7, 1)');
const rs2 = await sweepInfo();
check(
  'after clear a fresh solar pane starts with the All sweep',
  pressedSweep(rs2) === 'All' && rs2.span > 88_000 && rs2.span < 94_000,
  `pressed ${pressedSweep(rs2)}, span ${rs2.span.toFixed(0)} days`,
);

await browser.close();
server.close();

if (failures.length > 0) {
  console.error(`solar-animate: ${failures.length} failure(s)`);
  process.exit(1);
}
console.log('solar-animate: all cases pass');
