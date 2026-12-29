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
//   A11Y_DIST=_site/pwa node scripts/browser/solar-animate.mjs
//
// Drives the real PWA in headless Chrome: submits the example exactly
// as printed (two lines, one Enter), then asserts the slider row and
// play button exist with the outermost-orbit sweep, a drag moves the
// planets, playback steps the value, animates the scene, is announced
// (aria-pressed, 'Stop animating' label), survives a mid-play legend
// toggle, and that toggling re-spans the knob and refits the frame.
// Then a wheel over the solar pane (#455): the 3D wheel listener is
// registered non-passively, so the wheel zooms the system, the page does
// not scroll (the document is unlocked first — the app is pinned to the
// viewport, ADR-0016) and the console logs no passive-listener message.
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

await browser.close();
server.close();

if (failures.length > 0) {
  console.error(`solar-animate: ${failures.length} failure(s)`);
  process.exit(1);
}
console.log('solar-animate: all cases pass');
