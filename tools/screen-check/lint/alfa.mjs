// Runs the ACT rules of Siteimprove Alfa (https://github.com/Siteimprove/alfa)
// on the views of one page. Prints what fails as one JSON array of [size, view,
// rule, element, message]. The script screencheck/alfa.py runs this file.
//
// Alfa reads a page through Playwright (https://playwright.dev/) for Node
// (https://nodejs.org/). Alfa cannot use the browser that the Python
// (https://www.python.org/) scripts opened. This file starts another copy of
// the same Chromium (https://www.chromium.org/) build.
//
// Standard input is JSON: {url, views, sizes: [[label, width, height, phone]], storage, rules, askedMeansFail,
// chromeExempt: {rule: size}, call}: `call` is the screen check's page-side code (session.CALL), used to tell a
// target big enough on its own that is only partly under pinned chrome (the same exemption axe's target-size gets).
import { Audit } from '@siteimprove/alfa-act';
import { Playwright } from '@siteimprove/alfa-playwright';
import { Rules } from '@siteimprove/alfa-rules';
import { chromium } from 'playwright';

const SETTLE_MS = 150;
const LOADING_TIMEOUT_MS = 30_000;
const LOADING_POLL_MS = 50;

async function readInput() {
  let text = '';
  for await (const chunk of process.stdin) text += chunk;
  return JSON.parse(text);
}

// "button[data-control=save]", or the tag with its id or first class: enough to find the element.
function label(target) {
  const attrs = Object.fromEntries((target.attributes || []).map((a) => [a.name, a.value]));
  if (attrs['data-control']) return `${target.name}[data-control=${attrs['data-control']}]`;
  if (attrs.id) return `${target.name}#${attrs.id}`;
  if (attrs.class) return `${target.name}.${attrs.class.split(/\s+/)[0]}`;
  return target.name || target.type;
}

function message(outcome) {
  const failed = Object.values(Object.fromEntries(outcome.expectations || [])).find((e) => e.type === 'err');
  return failed ? failed.error.message : 'no visible focus indicator';
}

function alfaId(target) {
  const id = (target.attributes || []).find((a) => a.name === 'data-alfa-id');
  return id ? id.value : null;
}

// If a pinned bar covers part of a control, Alfa can report the control as too
// small. If the whole control is large enough and nothing except pinned bars
// covers it, this function returns true. In that case, Alfa's report does not
// count as a failure.
async function underChromeOnly(page, input, rule, target) {
  const id = alfaId(target);
  const size = input.chromeExempt[rule];
  if (!size || !id) return false;
  const selector = JSON.stringify(`[data-alfa-id="${id}"]`);
  return page.evaluate(`${input.call}.coveredOnlyByChrome(${selector}, ${size})`);
}

// Returns the failures that Alfa found. The rules in input.askedMeansFail never
// report a failure. If such a rule does not find what it looks for, the rule
// asks a person a question. This function counts that question as a failure.
async function findings(page, outcomes, input) {
  const out = [];
  for (const outcome of outcomes) {
    const json = outcome.toJSON();
    const rule = json.rule.uri.split('/').pop();
    const asked = json.outcome === 'cantTell' && input.askedMeansFail.includes(rule);
    if (json.outcome !== 'failed' && !asked) continue;
    if (await underChromeOnly(page, input, rule, json.target)) continue;
    out.push([rule, label(json.target), message(json)]);
  }
  return out;
}

// Some pages are blank or show a loading screen until a script fills them in. `waitForFunction` cannot run the screen
// check's code on a page that forbids `eval`, so this function asks the page again and again.
async function waitUntilLoaded(page, input) {
  const waiting = `!document.body.innerText.trim() || ${input.call}.loading()`;
  const end = Date.now() + LOADING_TIMEOUT_MS;
  while (await page.evaluate(waiting)) {
    if (Date.now() > end) throw new Error('the page kept showing its loading screen');
    await page.waitForTimeout(LOADING_POLL_MS);
  }
}

async function auditView(context, url, rules, input) {
  const page = await context.newPage();
  try {
    await page.goto(url);
    await waitUntilLoaded(page, input);
    await page.waitForTimeout(SETTLE_MS);
    const document = await page.evaluateHandle(() => window.document);
    // Alfa makes its element IDs with crypto.randomUUID, which a browser offers
    // only on a secure page (https or localhost). On any other page, the
    // elements get no IDs. The script finds a control by its ID to see whether
    // a pinned bar covers part of the control. If a control has no ID, every
    // size failure counts.
    const secure = await page.evaluate(() => window.isSecureContext);
    const alfaPage = await Playwright.toPage(document, { injectDataAlfaId: secure });
    return await findings(page, await Audit.of(alfaPage, rules).evaluate(), input);
  } finally {
    await page.close();
  }
}

// One view's findings as [size, view, rule, element, message]. If Alfa fails on the view, that is one
// finding with the rule "error", so the other views are still checked and the failure is named.
async function viewFindings(context, size, view, rules, input) {
  try {
    return (await auditView(context, input.url + view, rules, input)).map((found) => [size, view, ...found]);
  } catch (error) {
    return [[size, view, 'error', '', String(error.message || error).split('\n')[0]]];
  }
}

async function main() {
  const input = await readInput();
  const rules = input.rules.map((id) => Rules.get(id).getUnsafe());
  const browser = await chromium.launch({ executablePath: input.chromium });
  const out = [];
  try {
    for (const [size, width, height, phone] of input.sizes) {
      const context = await browser.newContext({
        viewport: { width, height },
        hasTouch: phone,
        colorScheme: 'light',
        reducedMotion: 'reduce',
      });
      await context.addInitScript((storage) => {
        for (const [key, value] of Object.entries(storage)) localStorage.setItem(key, value);
      }, input.storage);
      for (const view of input.views) out.push(...(await viewFindings(context, size, view, rules, input)));
      await context.close();
    }
  } finally {
    await browser.close();
  }
  process.stdout.write(JSON.stringify(out));
}

await main();
