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
// The frame presets (ADR-0107, #454) ride the same path: the labelled
// group of three buttons beside the legend moves the checkboxes through
// the legend's own handler, so the refit, the zoom reset and the
// re-span (of the knob and of a running play) happen once, where a
// manual toggle makes them happen; and the solar pane carries its own
// hint while the other 3D panes keep the generic one.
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
    return {
      row: !!row,
      name: row?.querySelector('.slider-name')?.textContent ?? null,
      value: row?.querySelector('.slider-value')?.textContent ?? null,
      pressed: row?.querySelector('button.play-btn')?.getAttribute('aria-pressed') ?? null,
      label: row?.querySelector('button.play-btn')?.getAttribute('aria-label') ?? null,
      range: row?.querySelector('input[type=range]') ?? null,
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

const p0 = await pane();
check('the solar pane and its knob render', !!p0?.row, `knob ${p0?.name}, value ${p0?.value}`);
if (!p0?.row) {
  await page.screenshot({ path: '/tmp/solar-animate-fail.png' });
  await browser.close();
  server.close();
  console.error('solar-animate: the knob never rendered');
  process.exit(1);
}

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

await browser.close();
server.close();

if (failures.length > 0) {
  console.error(`solar-animate: ${failures.length} failure(s)`);
  process.exit(1);
}
console.log('solar-animate: all cases pass');
