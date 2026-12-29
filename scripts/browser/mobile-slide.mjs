// Browser regression for the automatic pane slide (ADR-0035 amendment,
// 2026-12-29): when the app itself moves the mobile view, to a plot it
// just drew, to a long answer, or back to the calculator after a clear,
// the strip slides for a quarter of a second instead of jumping, so the
// calculator and the result pane read as neighbours on one surface.
// The pane-switch buttons stay instant (the user asked for that pane by
// name), a touch during the slide settles the strip on the pane under
// the finger, the snap points come back once the slide is over, and
// under prefers-reduced-motion the slide is the instant jump it always
// was (WCAG 2.3.3).
//
//   node scripts/browser/mobile-slide.mjs
//   A11Y_DIST=_site/pwa node scripts/browser/mobile-slide.mjs
//
// Drives the real PWA in headless Chrome against the trunk build (the
// default A11Y_DIST is crates/web/dist) with a per-frame sampler on the
// strip. Exits nonzero on any failure.
import puppeteer from 'puppeteer';
import { startPwaServer } from '../a11y/serve.mjs';
import { findChrome } from '../a11y/chrome.mjs';

const PORT = Number(process.env.A11Y_PORT ?? 8745);

const failures = [];
const check = (name, ok, detail = '') => {
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? `; ${detail}` : ''}`);
  if (!ok) failures.push({ name, detail });
};

// This suite is about motion: no --force-prefers-reduced-motion here.
// The reduced-motion case is emulated explicitly below.
const browser = await puppeteer.launch({
  headless: 'new',
  executablePath: findChrome(),
  args: ['--no-sandbox'],
});
const { server, base: BASE } = await startPwaServer({ port: PORT });
const page = await browser.newPage();
const pageErrors = [];
page.on('pageerror', (e) => pageErrors.push(String(e)));
await page.setViewport({ width: 390, height: 844, isMobile: true, hasTouch: true });
// Deterministic boot: no service worker, English, no stored state.
await page.evaluateOnNewDocument(() => {
  navigator.serviceWorker.register = () => Promise.reject(new Error('slide: sw disabled'));
  localStorage.clear();
});
await page.goto(BASE, { waitUntil: 'networkidle0' });
await page.waitForSelector('.epher textarea[aria-label="expression"]', { timeout: 30000 });
await new Promise((r) => setTimeout(r, 600));

const pause = (ms) => new Promise((r) => setTimeout(r, ms));
const paneState = () =>
  page.evaluate(() => {
    const panes = document.getElementById('panes');
    const graph = document.getElementById('graph-pane');
    return {
      scrollLeft: Math.round(panes.scrollLeft),
      target: graph.offsetLeft - panes.clientLeft,
      width: panes.clientWidth,
      left: panes.getBoundingClientRect().left,
      sliding: panes.classList.contains('sliding'),
      snap: getComputedStyle(panes).scrollSnapType,
      calcPressed: document.querySelector('.pane-switch button[aria-label="Calculator"]')
        ?.getAttribute('aria-pressed'),
      resultPressed: document.querySelector('.pane-switch button[aria-label="Result"]')
        ?.getAttribute('aria-pressed'),
    };
  });

// The sampler records the strip's position once per display frame, so a
// slide shows up as a run of positions strictly between the two panes.
const armSampler = () =>
  page.evaluate(() => {
    const panes = document.getElementById('panes');
    window.__slide = { samples: [], on: true };
    const tick = () => {
      if (!window.__slide.on) return;
      window.__slide.samples.push([
        performance.now(),
        Math.round(panes.scrollLeft),
        panes.classList.contains('sliding'),
      ]);
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });
const readSampler = () =>
  page.evaluate(() => {
    window.__slide.on = false;
    return window.__slide.samples;
  });
// How a run of samples moved from `from` to `to`: the number of
// intermediate positions, whether the strip was ever seen sliding, and
// the slide's wall-clock length, read off the sliding class (on when the
// slide starts, off when it ends). The class is set in the same tick as
// the slide's start and end, so the reading does not depend on the
// frame rate or on the sub-pixel ease-in start.
const run = (samples, from, to) => {
  const first = samples.findIndex(([, v]) => v !== from);
  const last = samples.findIndex(([, v]) => v === to);
  const between = samples.filter(([, v]) => v !== from && v !== to).length;
  const slid = samples.some(([, , s]) => s);
  const began = samples.findIndex(([, , s]) => s);
  const ended = began < 0 ? -1 : samples.findIndex(([, , s], i) => i > began && !s);
  const duration =
    began >= 0 && ended > began ? samples[ended][0] - samples[began][0] : null;
  return { between, duration, slid, first, last, n: samples.length };
};
const waitFrames = (n) =>
  page.evaluate(
    (frames) =>
      new Promise((resolve) => {
        const step = (left) => (left <= 0 ? resolve() : requestAnimationFrame(() => step(left - 1)));
        requestAnimationFrame(() => step(frames));
      }),
    n,
  );

// focus({preventScroll}): the browser's own caret reveal would scroll
// the strip during the test (the ADR's suites type the same way).
const focusEntry = () =>
  page.evaluate(() => {
    const ta = document.querySelector('textarea[aria-label="expression"]');
    ta.focus({ preventScroll: true });
  });
const typeEntry = async (text) => {
  await focusEntry();
  await page.keyboard.press('Backspace');
  await page.keyboard.type(text);
};
const submit = async (text) => {
  await typeEntry(text);
  await page.keyboard.press('Enter');
};

// --- 1. a drawn plot slides the result pane into view -------------------
let state = await paneState();
const TARGET = state.target;
// The strip is as wide as the phone; each pane is one strip wide.
const STRIP = state.width;
check(
  'the strip starts on the calculator, two panes wide',
  state.scrollLeft === 0 && TARGET === STRIP && STRIP > 300,
  `scrollLeft=${state.scrollLeft} target=${TARGET} strip=${STRIP}`,
);
await armSampler();
await submit('graph x ^ 2');
await pause(900);
let samples = await readSampler();
let moved = run(samples, 0, TARGET);
check(
  'a drawn plot slides the result pane into view (not a jump)',
  moved.between >= 1 && moved.last > moved.first,
  `${moved.between} intermediate positions over ${moved.n} samples`,
);
check(
  'the slide takes about a quarter of a second',
  moved.duration !== null && moved.duration >= 200 && moved.duration <= 600,
  `${moved.duration?.toFixed(0)} ms from the slide's start to its end, ${moved.n} samples`,
);
check('the strip wore the sliding class while it moved', moved.slid);
state = await paneState();
check(
  'the slide rests exactly on the result pane with the snap points back',
  state.scrollLeft === TARGET && !state.sliding && state.snap === 'x mandatory',
  `scrollLeft=${state.scrollLeft} sliding=${state.sliding} scroll-snap-type=${state.snap}`,
);
check(
  'the pane-switch state follows the slide',
  state.resultPressed === 'true' && state.calcPressed === 'false',
  `result=${state.resultPressed} calculator=${state.calcPressed}`,
);

// --- 2. the pane-switch buttons stay instant ----------------------------
await armSampler();
await page.click('.pane-switch button[aria-label="Calculator"]');
await waitFrames(3);
await pause(150);
samples = await readSampler();
moved = run(samples, TARGET, 0);
state = await paneState();
check(
  'the Calculator button jumps straight back (the user named the pane)',
  moved.between === 0 && state.scrollLeft === 0 && !state.sliding,
  `${moved.between} intermediate positions; scrollLeft=${state.scrollLeft}`,
);
check('the calculator tab is pressed again', state.calcPressed === 'true');

// --- 3. a clear that empties the pane slides back -----------------------
// The command is typed while the calculator is in view (typing reveals
// the caret, which would scroll the strip on its own), then the view
// goes to the result pane by its button and the entry is submitted
// from there.
await submit('graph x ^ 2');
await pause(900);
await page.click('.pane-switch button[aria-label="Calculator"]');
await waitFrames(2);
await typeEntry('graph clear');
await page.click('.pane-switch button[aria-label="Result"]');
await waitFrames(2);
await focusEntry();
await armSampler();
await page.keyboard.press('Enter');
await pause(900);
samples = await readSampler();
moved = run(samples, TARGET, 0);
state = await paneState();
check(
  'a cleared pane slides back to the calculator',
  moved.between >= 1 && state.scrollLeft === 0 && state.calcPressed === 'true',
  `${moved.between} intermediate positions, ${moved.duration?.toFixed(0)} ms; scrollLeft=${state.scrollLeft}`,
);
check(
  'the slide back keeps the same pace',
  moved.duration !== null && moved.duration >= 200 && moved.duration <= 600,
  `${moved.duration?.toFixed(0)} ms from the slide's start to its end`,
);
check(
  'the snap points are back after the slide back',
  !state.sliding && state.snap === 'x mandatory',
);

// --- 4. a long answer slides too, a short one does not ------------------
await armSampler();
await submit('1 + 1');
await pause(500);
samples = await readSampler();
moved = run(samples, 0, TARGET);
check(
  'a short answer stays on the calculator',
  moved.first === -1,
  moved.first === -1 ? 'the strip never moved' : `moved to ${samples[moved.first][1]}`,
);
await armSampler();
await submit('2 ^ 100');
await pause(900);
samples = await readSampler();
moved = run(samples, 0, TARGET);
state = await paneState();
check(
  'a long number slides the result pane into view',
  moved.between >= 1 && state.scrollLeft === TARGET,
  `${moved.between} intermediate positions; scrollLeft=${state.scrollLeft}`,
);

// --- 5. a touch during the slide settles on the pane under the finger ---
// Scripted in the page so the touch lands on the first frame the strip
// has visibly moved: over the calculator's remaining width it settles
// back on the calculator; over the result pane's revealed width it
// completes at once. Either way the superseded slide never moves the
// strip again.
// `moveThreshold`: the strip position (px) at which the touch is
// dispatched, so the two cases touch at different moments of the slide;
// `x`: the touch point into the strip's viewport. The pane under that
// point follows the strip's position at touch time (the ADR's rule), and
// the caller expects that pane.
const touchDuringSlide = async (expression, moveThreshold, x) => {
  await typeEntry(expression);
  return page.evaluate(
    ([threshold, x]) =>
      new Promise((resolve) => {
        const panes = document.getElementById('panes');
        const ta = document.querySelector('textarea[aria-label="expression"]');
        ta.focus({ preventScroll: true });
        ta.dispatchEvent(
          new KeyboardEvent('keydown', { key: 'Enter', bubbles: true, cancelable: true }),
        );
        const trace = [];
        let touched = false;
        const step = () => {
          const v = Math.round(panes.scrollLeft);
          trace.push([performance.now(), v, panes.classList.contains('sliding')]);
          if (!touched && v >= threshold) {
            touched = true;
            const t = new Touch({ identifier: 1, target: panes, clientX: x, clientY: 400 });
            panes.dispatchEvent(
              new TouchEvent('touchstart', {
                bubbles: true,
                cancelable: true,
                touches: [t],
                targetTouches: [t],
                changedTouches: [t],
              }),
            );
          }
          // Long enough for the slide's whole 250 ms to have played out.
          if (trace[trace.length - 1][0] - trace[0][0] < 700) requestAnimationFrame(step);
          else resolve(trace);
        };
        requestAnimationFrame(step);
      }),
    [moveThreshold, x],
  );
};

// The settle rule: the pane the point `x` lies on, by the strip's
// position at touch time.
const settleOf = (trace, touchedAt, x) => (trace[touchedAt][1] + x >= STRIP ? TARGET : 0);
const stillAfter = (trace, touchedAt, settle) => {
  const after = trace.slice(touchedAt + 1);
  return after.length >= 3 && after.every(([, v]) => v === settle)
    ? `${after.length} frames at ${settle}px`
    : `${after.length} frames at ${[...new Set(after.map(([, v]) => v))].join('/')}px`;
};

await page.click('.pane-switch button[aria-label="Calculator"]');
await waitFrames(2);
// As soon as the strip has moved at all, a touch on the calculator's
// (still nearly whole) width.
let trace = await touchDuringSlide('graph sin(x)', 1, 5);
let touchedAt = trace.findIndex(([, v]) => v >= 1);
let after = stillAfter(trace, touchedAt, 0);
state = await paneState();
check(
  'a touch on the calculator during the slide settles back on the calculator',
  touchedAt >= 0 && trace[touchedAt][1] < TARGET && after.endsWith('at 0px') &&
    state.scrollLeft === 0 && !state.sliding && state.snap === 'x mandatory',
  `touched at ${trace[touchedAt]?.[1]}px, then ${after}`,
);

// A quarter of the way in, a touch on the result pane's revealed width.
trace = await touchDuringSlide('graph cos(x)', Math.round(STRIP * 0.25), STRIP - 12);
touchedAt = trace.findIndex(([, v]) => v >= STRIP * 0.25);
const settle = settleOf(trace, touchedAt, STRIP - 12);
after = stillAfter(trace, touchedAt, settle);
state = await paneState();
check(
  'a touch on the result pane during the slide settles on the result pane',
  touchedAt >= 0 && settle === TARGET && trace[touchedAt][1] < TARGET &&
    after.endsWith(`at ${TARGET}px`) &&
    state.scrollLeft === TARGET && !state.sliding && state.snap === 'x mandatory',
  `touched at ${trace[touchedAt]?.[1]}px, then ${after}`,
);

// --- 6. reduced motion keeps the instant jump (WCAG 2.3.3) ---------------
await page.emulateMediaFeatures([{ name: 'prefers-reduced-motion', value: 'reduce' }]);
await page.click('.pane-switch button[aria-label="Calculator"]');
await waitFrames(2);
const reduced = await page.evaluate(() => matchMedia('(prefers-reduced-motion: reduce)').matches);
check('reduced motion is emulated', reduced === true);
await armSampler();
await submit('graph x ^ 3');
await pause(900);
samples = await readSampler();
moved = run(samples, 0, TARGET);
state = await paneState();
check(
  'under reduced motion the automatic slide is the instant jump',
  moved.between === 0 && !moved.slid && state.scrollLeft === TARGET && !state.sliding,
  `${moved.between} intermediate positions; sliding=${moved.slid}; scrollLeft=${state.scrollLeft}`,
);
await page.emulateMediaFeatures([]);

check('no page errors', pageErrors.length === 0, pageErrors.join(' | '));

await browser.close();
server.close();

if (failures.length > 0) {
  console.error(`mobile-slide: ${failures.length} failure(s)`);
  process.exit(1);
}
console.log('mobile-slide: all cases pass');
