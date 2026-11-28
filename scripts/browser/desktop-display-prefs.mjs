// Browser regression for the desktop webview's display preferences
// (ADR-0010 amendment, 2026-11-28; the preferences are ADR-0043's):
// inside the desktop shell the webview takes the exact-fraction toggle,
// the notation, and the thousands separators from the InitState the
// shell hands it, so the startup state shapes the first result and a
// store-changed broadcast (another frontend's Settings menu) re-shapes
// the next one and the menu's own check marks, while an apply never sends
// a display save of its own.
//
// It also covers the PWA, where the same three preferences live in
// localStorage (ADR-0043) and a reload must restore all of them.
//
//   node scripts/browser/desktop-display-prefs.mjs
//   A11Y_DIST=_site/pwa node scripts/browser/desktop-display-prefs.mjs
//
// Drives the real webview in headless Chrome against the trunk build
// (the default A11Y_DIST is crates/web/dist) with the Tauri shell
// stubbed at the bridge seam (ADR-0010): `window.__TAURI__` answers
// `init` with a fixed state, records every command, and keeps the
// `store-changed` listeners so the test can broadcast a fresh state the
// way the shell's watcher thread does. Exits nonzero on any failure.
import puppeteer from 'puppeteer';
import { startPwaServer } from '../a11y/serve.mjs';
import { findChrome } from '../a11y/chrome.mjs';

const PORT = Number(process.env.A11Y_PORT ?? 8745);

const failures = [];
const check = (name, ok, detail = '') => {
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? `; ${detail}` : ''}`);
  if (!ok) failures.push({ name, detail });
};

// The shell, stubbed at the seam: the bridge reaches it through
// `window.__TAURI__.core.invoke` and `window.__TAURI__.event.listen`.
// Installed before any page script, so the webview detects Tauri.
const SHELL = `
  window.__shell = { calls: [], listeners: {}, state: null };
  window.__TAURI__ = {
    core: {
      invoke: async (cmd, args) => {
        window.__shell.calls.push([cmd, args]);
        if (cmd === 'init') return window.__shell.state;
        if (cmd === 'take_open_file') return null;
        if (cmd === 'cli_install_supported') return false;
        if (cmd === 'cli_command_installed') return true;
        return null;
      },
    },
    event: {
      listen: (name, handler) => {
        (window.__shell.listeners[name] ||= []).push(handler);
      },
    },
  };
`;

// An InitState as the shell's `init` and its `store-changed` broadcasts
// carry it (ADR-0010): the display preferences ride resolved (ADR-0043).
// `language` is English so the menu labels below are stable whatever the
// headless browser's locale is.
const initState = (display) => ({
  history: [],
  replay: [],
  language: 'en',
  theme: null,
  display,
  session: {},
});
// The notation travels under its setting's spelling (ADR-0043), the
// same on the wire as in `setting/format.json`.
const EXACT_OFF = { exact_fractions: false, notation: 'auto', separators: false };
const EXACT_ON = { exact_fractions: true, notation: 'auto', separators: false };
const ENGINEERING = { exact_fractions: false, notation: 'engineering', separators: false };
const GROUPED = { exact_fractions: false, notation: 'auto', separators: true };

const browser = await puppeteer.launch({
  headless: 'new',
  executablePath: findChrome(),
  args: ['--no-sandbox', '--force-prefers-reduced-motion'],
});
const { server, base: BASE } = await startPwaServer({ port: PORT });
const page = await browser.newPage();
await page.setViewport({ width: 1280, height: 900 });
await page.evaluateOnNewDocument(SHELL);
await page.evaluateOnNewDocument(`window.__shell.state = ${JSON.stringify(initState(EXACT_OFF))};`);
await page.goto(BASE, { waitUntil: 'networkidle0' });
const pause = (ms) => new Promise((r) => setTimeout(r, ms));
await pause(800);

// The Settings menu's button, by its accessible name.
const SETTINGS = 'button[aria-haspopup="menu"][aria-label="Settings"]';
// The commands that publish a display preference (ADR-0043).
const DISPLAY_SAVES = ['save_exact', 'save_format', 'save_separators'];

// The answer on screen, without its "= " voice.
const answerOn = (p) =>
  p.$eval('#epher-result', (el) => el.textContent.trim().replace(/^=\s*/, ''));
// Every command the webview sent: `[name, arguments]` pairs.
const sent = () => page.evaluate(() => window.__shell.calls);
const commands = async () => (await sent()).map(([cmd]) => cmd);
const submitOn = async (p, text) => {
  await (await p.$('textarea')).focus();
  await p.keyboard.type(text);
  await p.keyboard.press('Enter');
  await pause(350);
  return answerOn(p);
};
// The Settings menu's checked items (its "Results" group), by label.
const checkedItemsOn = async (p) => {
  await p.click(SETTINGS);
  await pause(200);
  const labels = await p.evaluate(() =>
    [...document.querySelectorAll('[role="menu"] [role="menuitemradio"]')]
      .filter((b) => b.getAttribute('aria-checked') === 'true')
      .map((b) => b.textContent.replace(/\u2713/, '').replace(/\s+/g, ' ').trim()),
  );
  await p.click(SETTINGS);
  await pause(150);
  return labels;
};
const submit = (text) => submitOn(page, text);
const answer = () => answerOn(page);
const checkedItems = () => checkedItemsOn(page);

// The shell's broadcast thread emitting `store-changed` with a fresh state.
const broadcast = async (display) => {
  await page.evaluate((state) => {
    for (const handler of window.__shell.listeners['store-changed'] || []) {
      handler({ payload: state });
    }
  }, initState(display));
  await pause(250);
};

check(
  'the webview booted through the shell seam',
  (await commands()).includes('init') &&
    (await page.evaluate(() => (window.__shell.listeners['store-changed'] || []).length)) === 1,
  JSON.stringify(await commands()),
);

// The startup state's preferences shape the first result. A repeating
// value is what the exact toggle shows (ADR-0051): 2 / 3.0 is a float.
let menu = await checkedItems();
check(
  'exact fractions off in the startup state: 2 / 3.0 reads 0.666666666667',
  (await submit('2 / 3.0')) === '0.666666666667',
  `got "${await answer()}"`,
);
check(
  'the Settings menu shows the startup state',
  menu.includes('Exact fractions: Off') && menu.includes('Auto') && menu.includes('Separators: Off'),
  JSON.stringify(menu),
);

// A store-changed state re-shapes the next result: what the TUI's (or
// this app's own previous run's) Settings menu saved.
// The defaults themselves, arriving from the store: the result and the
// menu must both move (a state handle captured at mount still holds the
// defaults, so a "set only when different" guard would skip the menu).
await broadcast(EXACT_ON);
menu = await checkedItems();
check(
  'a broadcast with exact fractions on makes 2 / 3.0 read 2/3',
  (await submit('2 / 3.0')) === '2/3',
  `got "${await answer()}"`,
);
check(
  'and the Settings menu shows exact fractions on',
  menu.includes('Exact fractions: On') && menu.includes('Auto'),
  JSON.stringify(menu),
);

await broadcast(ENGINEERING);
menu = await checkedItems();
check(
  'a broadcast with Engineering notation re-shapes the next result and the menu',
  (await submit('12345678.5')) === '12.3456785e6' && menu.includes('Engineering'),
  `got "${await answer()}"; menu ${JSON.stringify(menu)}`,
);

await broadcast(GROUPED);
menu = await checkedItems();
check(
  'a broadcast with Auto notation and separators on re-shapes it again',
  (await submit('12345678.5')) === '12\u2009345\u2009678.5' &&
    (await submit('2 / 3.0')) === '0.666666666667',
  `got "${await answer()}"`,
);
check(
  'and the Settings menu shows separators on',
  menu.includes('Separators: On') && menu.includes('Auto') && menu.includes('Exact fractions: Off'),
  JSON.stringify(menu),
);

// Reloads never write: each applied state re-arms the save gate
// (`confirm_init`) and never publishes the preferences it applied.
const calls = await commands();
check(
  'every applied state re-armed the save gate (startup and three broadcasts)',
  calls.filter((c) => c === 'confirm_init').length === 4,
  `${calls.filter((c) => c === 'confirm_init').length} confirm_init calls`,
);
check(
  'an apply never sends a display save',
  !calls.some((c) => DISPLAY_SAVES.includes(c)),
  JSON.stringify(calls.filter((c) => c.startsWith('save_'))),
);

// A Settings item clicked after a foreign write (the menu was open when
// the broadcast landed) keeps what the write changed, changes the one
// preference it names, and publishes all three as they now stand.
await broadcast(GROUPED);
await page.click(SETTINGS);
await pause(200);
await broadcast(ENGINEERING);
await page.evaluate(() => {
  [...document.querySelectorAll('[role="menu"] [role="menuitemradio"]')]
    .find((b) => b.textContent.includes('Exact fractions: On'))
    .click();
});
await pause(300);
check(
  'an item clicked after a foreign write keeps the write',
  (await submit('2 / 3.0')) === '666.6666666666666e-3' &&
    (await submit('12345678.5')) === '12.3456785e6',
  `got "${await answer()}"`,
);
const displaySaves = (await sent()).filter(([cmd]) => DISPLAY_SAVES.includes(cmd));
check(
  'and publishes all three as they now stand',
  JSON.stringify(displaySaves.map(([, args]) => args)) ===
    JSON.stringify([{ flag: true }, { code: 'engineering' }, { flag: false }]),
  JSON.stringify(displaySaves),
);

// The PWA, where there is no shell and the same three preferences live
// in the browser's localStorage (ADR-0043). A reload must restore every
// one of them into the menu and the live session; reading them into a
// state handle one at a time rebuilds each from the mount's defaults, so
// only the last survives and the session starts with the defaults.
const pwa = await browser.newPage();
await pwa.setViewport({ width: 1280, height: 900 });
await pwa.goto(BASE, { waitUntil: 'networkidle0' });
await pwa.evaluate(() => {
  localStorage.setItem('epher-exact', '0');
  localStorage.setItem('epher-format', 'auto');
  localStorage.setItem('epher-separators', '1');
});
await pwa.reload({ waitUntil: 'networkidle0' });
await pause(800);
check(
  'in the PWA a stored "exact fractions off" survives the reload',
  (await submitOn(pwa, '2 / 3.0')) === '0.666666666667',
  `got "${await answerOn(pwa)}"`,
);
check(
  'so does a stored "separators on", and it shapes the live session',
  (await submitOn(pwa, '12345678.5')) === '12\u2009345\u2009678.5',
  `got "${await answerOn(pwa)}"`,
);
const pwaMenu = await checkedItemsOn(pwa);
check(
  'and the PWA menu shows all three as stored',
  pwaMenu.includes('Exact fractions: Off') &&
    pwaMenu.includes('Auto') &&
    pwaMenu.includes('Separators: On'),
  JSON.stringify(pwaMenu),
);

await browser.close();
server.close();

if (failures.length > 0) {
  console.error(`desktop-display-prefs: ${failures.length} failure(s)`);
  process.exit(1);
}
console.log('desktop-display-prefs: all cases pass');
