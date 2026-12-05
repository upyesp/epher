// Browser regression for the destructive guard (ADR-0094 amendment,
// issue #316): the trash beside the history list, the typed
// `clear history`, and the typed `reset` arm on the first activation
// ("the same action again performs, any other interaction cancels"),
// and a confirmed clear keeps its one-slot restore.
//
// Shipping regression: the armed slot was a render-local Cell, so it
// was re-created (None) on every render - the arm never survived to
// the confirming activation, the guard line never showed, and the
// history could not be deleted at all on the PWA or the desktop shell
// (the TUI, with its own guard, kept working, which read as an
// unexplained inconsistency).
//
//   node scripts/browser/web-guard.mjs
//   A11Y_DIST=_site/pwa node scripts/browser/web-guard.mjs
//
// Drives the real PWA in headless Chrome against the trunk build (the
// default A11Y_DIST is crates/web/dist) with real clicks and keys.
// Exits nonzero on any failure.
import puppeteer from 'puppeteer';
import { startPwaServer } from '../a11y/serve.mjs';
import { findChrome } from '../a11y/chrome.mjs';

const PORT = Number(process.env.A11Y_PORT ?? 8746);

const failures = [];
const check = (name, ok, detail = '') => {
  console.log(`${ok ? 'PASS' : 'FAIL'}  ${name}${detail ? `; ${detail}` : ''}`);
  if (!ok) failures.push({ name, detail });
};

const browser = await puppeteer.launch({
  headless: 'new',
  executablePath: findChrome(),
  args: ['--no-sandbox', '--force-prefers-reduced-motion'],
});
const { server, base: BASE } = await startPwaServer({ port: PORT });
const page = await browser.newPage();
await page.setViewport({ width: 1280, height: 900 });
const consoleErrors = [];
page.on('console', (m) => { if (m.type() === 'error') consoleErrors.push(m.text()); });
page.on('pageerror', (e) => consoleErrors.push(e.message));
await page.goto(BASE, { waitUntil: 'networkidle0' });
await new Promise((r) => setTimeout(r, 600));

const pause = (ms) => new Promise((r) => setTimeout(r, ms));
const rows = () => page.$$('.history-row');
const guardLine = () =>
  page.evaluate(() => document.querySelector('.guard-line')?.textContent ?? null);
// Status text across both live regions: short lines land on the
// answer line (#epher-result), lines over the one-line cap land in
// the transcript pane (.pane-result) - ADR-0056's routing.
const statusText = () =>
  page.evaluate(() =>
    [
      document.querySelector('#epher-result')?.textContent.trim() ?? '',
      document.querySelector('.pane-result')?.textContent.trim() ?? '',
    ].join(' '),
  );
const storedHistory = () =>
  page.evaluate(() => window.localStorage.getItem('epher-history'));
const clickTrash = async (edge = false) => {
  const btn = await page.$('button.clear-history');
  if (edge) {
    // The button's own padding, left of the icon, vertically centered:
    // inside the box and clear of the rounded corners.
    const b = await btn.boundingBox();
    await page.mouse.click(b.x + 6, b.y + b.height / 2);
  } else {
    await btn.click();
  }
  await pause(300);
};
const submit = async (text) => {
  await (await page.$('textarea')).focus();
  await page.keyboard.type(text);
  await page.keyboard.press('Enter');
  await pause(350);
};
const clickAway = async () => {
  await page.mouse.click(40, 500);
  await pause(200);
};

// ===== the trash: arm, cancel, arm, perform, restore =====
await submit('1 + 1');
await submit('2 + 2');
check('two lines in the history', (await rows()).length === 2, `got ${(await rows()).length}`);

await clickTrash();
check('the first trash click arms', (await guardLine()) !== null, JSON.stringify(await guardLine()));
check('the armed clear keeps the history', (await rows()).length === 2);
check('no store clear while armed', (await storedHistory()) !== '[]');

// Any other interaction cancels: a click outside the trash.
await clickAway();
check('another click cancels the arm', (await guardLine()) === null);
check('the cancelled clear keeps the history', (await rows()).length === 2);

// Typing in the entry is composing the next command, not a
// cancelling interaction (the keydown rule): the arm survives, and
// the submit of an unrelated command is what cancels.
await clickTrash();
await (await page.$('textarea')).focus();
await page.keyboard.type('3');
check('typing keeps the arm', (await guardLine()) !== null);
await page.keyboard.type(' + 3');
await page.keyboard.press('Enter');
await new Promise((r) => setTimeout(r, 350));
check('the unrelated submit cancels the arm', (await guardLine()) === null);
check('three lines in the history', (await rows()).length === 3, `got ${(await rows()).length}`);

// The confirmation: the same icon a second time performs.
await clickTrash();
check('the second arm', (await guardLine()) !== null);
await clickTrash();
check('the confirmed trash click clears the history', (await rows()).length === 0, `rows=${(await rows()).length}`);
check('the guard line is gone after the perform', (await guardLine()) === null);
check('the clear reaches the browser store', (await storedHistory()) === '[]', JSON.stringify(await storedHistory()));
check('the cleared line is announced', /cleared/i.test(await statusText()), JSON.stringify(await statusText()));

// The activation right after a confirmed clear restores (ADR-0094's
// one-slot restore outranks the guard).
await clickTrash();
check('the restore activation brings the entries back', (await rows()).length === 3, `rows=${(await rows()).length}`);
check('the restored line is announced', /restored/i.test(await statusText()), JSON.stringify(await statusText()));
check('the restore reaches the browser store', JSON.parse(await storedHistory()).length === 3, JSON.stringify(await storedHistory()));

// A click on the button's own padding (target = the button, not the
// svg) is the same gesture.
await clickTrash(true);
check('a padding click arms', (await guardLine()) !== null);
await clickTrash(true);
check('a padding click confirms the clear', (await rows()).length === 0, `rows=${(await rows()).length}`);
await clickTrash(); // restore slot holds again
check('the entries are back for the typed tests', (await rows()).length === 3, `rows=${(await rows()).length}`);

// ===== the typed `clear history`: the same two-step shape =====
await submit('clear history');
check('the typed clear arms', (await guardLine()) !== null);
check('the armed typed clear keeps the history', (await rows()).length === 3);
await submit('clear history');
check('the typed clear performs', (await rows()).length === 0, `rows=${(await rows()).length}`);
await submit('clear history');
check('the typed restore brings the entries back', (await rows()).length === 3, `rows=${(await rows()).length}`);

// ===== the typed `reset`: the same guard, a different mutation =====
await submit('x = 5');
await submit('x');
check('x evaluates before the reset', /5/.test(await statusText()), JSON.stringify(await statusText()));
await submit('reset');
check('the typed reset arms', (await guardLine()) !== null);
await submit('2 + 2'); // an unrelated submit is the interaction that cancels
check('an unrelated submit cancels the reset', (await guardLine()) === null);
await submit('x');
check('definitions survive the cancelled reset', /5/.test(await statusText()), JSON.stringify(await statusText()));
await submit('reset');
check('the second typed reset arms', (await guardLine()) !== null);
await submit('reset');
await submit('x');
check('the confirmed reset forgets the definitions', /error/i.test(await statusText()), JSON.stringify(await statusText()));
check('the reset keeps the history', (await rows()).length > 0, `rows=${(await rows()).length}`);

// ===== the shell stays quiet =====
check('no console errors through the whole run', consoleErrors.length === 0, JSON.stringify(consoleErrors.slice(0, 3)));

await browser.close();
await server.close();
if (failures.length) {
  console.log(`\n${failures.length} failure(s)`);
  process.exit(1);
}
console.log('\nall checks passed');
