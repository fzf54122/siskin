// @Time    : 2026/12/8 14:44
// @Author  : fzf
// @FileName: check.mjs
// @Software: Siskin

import assert from 'node:assert/strict';
import { spawn } from 'node:child_process';
import { once } from 'node:events';
import { mkdir, writeFile } from 'node:fs/promises';
import { join } from 'node:path';

const browser = spawn(process.env.CHROME || 'google-chrome', [
  '--headless', '--no-first-run', '--disable-background-networking', '--remote-debugging-pipe',
], { stdio: ['ignore', 'ignore', 'ignore', 'pipe', 'pipe'] });
const pending = new Map();
let seq = 0;
let buffer = '';
browser.stdio[4].setEncoding('utf8').on('data', chunk => {
  buffer += chunk;
  const messages = buffer.split('\0');
  buffer = messages.pop();
  for (const message of messages) {
    const { id, result, error } = JSON.parse(message);
    pending.get(id)?.(error ? Promise.reject(new Error(error.message)) : result);
    pending.delete(id);
  }
});

function call(method, params = {}, sessionId) {
  const id = ++seq;
  return new Promise(resolve => {
    pending.set(id, resolve);
    browser.stdio[3].write(`${JSON.stringify({ id, method, params, sessionId })}\0`);
  });
}

async function check(screens) {
  const { targetId } = await call('Target.createTarget', { url: 'about:blank' });
  const { sessionId } = await call('Target.attachToTarget', { targetId, flatten: true });
  const page = (method, params) => call(method, params, sessionId);
  const evaluate = async expression => {
    const reply = await page('Runtime.evaluate', { expression, returnByValue: true, awaitPromise: true });
    assert.ok(!reply.exceptionDetails, reply.exceptionDetails?.exception?.description);
    return reply.result.value;
  };
  const expect = async expression => assert.equal(await evaluate(expression), true, expression);
  const click = id => evaluate(`document.querySelector(${JSON.stringify(id)}).click()`);
  const set = (id, value) => evaluate(`(() => {
    const el = document.querySelector(${JSON.stringify(id)});
    el.value = ${JSON.stringify(value)};
    el.dispatchEvent(new Event('input', { bubbles: true }));
  })()`);
  const size = (width, height) => page('Emulation.setDeviceMetricsOverride', {
    width, height, deviceScaleFactor: 1, mobile: false,
  });
  const shot = async name => {
    if (!screens) return;
    await page('Runtime.evaluate', { expression: 'document.fonts.ready', awaitPromise: true });
    const { data } = await page('Page.captureScreenshot', { format: 'png' });
    await writeFile(join(screens, `${name}.png`), Buffer.from(data, 'base64'), { flag: 'wx' });
  };
  await size(1360, 820);
  await page('Page.navigate', { url: new URL('./index.html', import.meta.url).href });
  await page('Runtime.evaluate', {
    expression: `new Promise(resolve => {
      if (document.readyState === 'complete') resolve();
      else window.addEventListener('load', resolve, { once: true });
    })`, awaitPromise: true,
  });
  await expect(`document.activeElement.matches('.prompt input')`);
  await shot('terminal');
  await set('.prompt input', 'pwd');
  await evaluate(`document.querySelector('.prompt').requestSubmit()`);
  await expect(`document.querySelector('.pane pre').textContent.includes('/work/siskin')`);
  await set('.prompt input', '未提交');
  await click('[data-action=split]');
  await expect(`document.querySelectorAll('.pane').length === 2`);
  await click('[data-pane-select="1"]');
  await expect(`document.activeElement.value === '未提交'`);
  await click('[data-action=search]');
  await set('#terminal-query', 'pwd');
  await expect(`document.querySelector('mark')?.textContent === 'pwd'`);
  await evaluate(`document.body.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))`);
  await expect(`document.activeElement.value === '未提交'`);
  await click('a[href="#perch"]');
  await click('[data-capture=output]');
  await expect(`document.querySelector('[data-remove=output]') !== null`);
  await shot('perch');
  await click('a[href="#terminal"]');
  await set('.prompt input', 'ls');
  await evaluate(`document.activeElement.form.requestSubmit()`);
  await expect(`document.querySelector('.pane pre').textContent.includes('Cargo.toml')`);
  await set('.prompt input', '未提交');
  await click('a[href="#perch"]');
  await expect(`!document.querySelector('[data-remove=output]').closest('.capture-row').textContent.includes('Cargo.toml')`);
  await click('[data-action=use-context]');
  await set('#draft', '解释示例输出');
  await click('[data-action=review]');
  await expect(`document.querySelector('#modal').textContent.includes('解释示例输出') && document.querySelector('[data-action=send]').disabled`);
  await shot('agent-review');
  await evaluate(`document.querySelector('#modal').close()`);
  await click('a[href="#changes"]');
  await click('[data-file="1"]');
  await expect(`document.querySelector('.diff').textContent.includes('workspace')`);
  await shot('changes');
  await set('#git-state', 'error');
  await expect(`document.querySelector('#page').textContent.includes('读取失败')`);
  await click('a[href="#settings"]');
  await click('[data-theme-choice=dark]');
  await expect(`document.documentElement.dataset.theme === 'dark'`);
  await shot('settings-dark');
  await click('a[href="#terminal"]');
  await expect(`document.activeElement.value === '未提交'`);
  await shot('terminal-dark');
  await size(960, 640);
  await expect(`document.documentElement.scrollWidth === document.documentElement.clientWidth`);
  await shot('terminal-narrow');
  await size(375, 740);
  await expect(`document.documentElement.scrollWidth === document.documentElement.clientWidth`);
  await shot('terminal-375');
  await click('[data-action=new]');
  await expect(`document.querySelectorAll('[data-session]').length === 2 && document.querySelectorAll('.pane').length === 1`);
  await expect(`document.querySelector('.terminal-cwd').textContent.includes('/work/siskin')`);
  for (const [decision, count] of [['cancel', 2], ['confirm', 1]]) {
    await click('[data-close="2"]');
    await evaluate(`new Promise(resolve => {
      document.querySelector('#modal').addEventListener('close', resolve, { once: true });
      document.querySelector('#modal [value=${decision}]').click();
    })`);
    await expect(`document.querySelectorAll('[data-session]').length === ${count}`);
  }
  await expect(`document.activeElement.value === '未提交'`);
  await set('.prompt input', '<b>测试</b>');
  await evaluate(`document.activeElement.form.requestSubmit()`);
  await expect(`document.querySelector('.pane pre').textContent.includes('<b>测试</b>') && !document.querySelector('.pane pre b')`);
  await click('[data-action=search]');
  await set('#terminal-query', 'pwd');
  await evaluate(`document.querySelector('[data-pane="2"] input').focus()`);
  await expect(`!document.querySelector('mark') && document.querySelector('#match-count').value === '0 处'`);
  await evaluate(`document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'k', ctrlKey: true, bubbles: true }))`);
  await expect(`document.querySelector('#jump').open && document.activeElement.id === 'filter'`);
  await set('#filter', '变更');
  await evaluate(`document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', isComposing: true, bubbles: true }))`);
  await expect(`document.querySelector('#jump').open && document.activeElement.id === 'filter'`);
  await evaluate(`document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))`);
  await expect(`!document.querySelector('#jump').open && document.querySelector('#page').dataset.page === 'changes'`);
  for (const [value, text] of [['clean', '工作树干净'], ['outside', '不是 Git 仓库']]) {
    await set('#git-state', value);
    await expect(`document.querySelector('#page .empty').textContent.includes(${JSON.stringify(text)})`);
  }
  await set('#git-state', 'modified');
  await click('[data-file="2"]');
  await expect(`document.querySelector('.diff').textContent.includes('未跟踪文件')`);
  await size(1360, 820);
  await click('a[href="#terminal"]');
  await click('[data-pane-select="1"]');
  await click('[data-action=search]');
  await set('#terminal-query', 'workspace::');
  await expect(`document.querySelector('mark[data-current]').nextSibling.textContent.startsWith('restores_active_pane') && document.querySelector('#match-count').value === '1 / 2'`);
  await click('[data-action=search-prev]');
  await expect(`document.querySelector('mark[data-current]').nextSibling.textContent.startsWith('keeps_terminal_focus') && document.querySelector('#match-count').value === '2 / 2'`);
  await evaluate(`document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', bubbles: true }))`);
  await expect(`document.querySelector('#match-count').value === '1 / 2'`);
  await shot('search');
  await click('[data-action=end-search]');
  await click('[data-pane-select="2"]');
  await evaluate(`(() => {
    const range = document.createRange();
    range.setStart(document.querySelector('[data-pane="1"] pre'), 0);
    range.setEnd(document.querySelector('[data-pane="2"] pre'), 0);
    getSelection().removeAllRanges();
    getSelection().addRange(range);
    document.dispatchEvent(new Event('selectionchange'));
  })()`);
  await expect(`document.querySelector('[data-action=capture-selection]').hidden`);
  await evaluate(`(() => {
    const range = document.createRange();
    range.selectNodeContents(document.querySelector('[data-pane="1"] .term-command'));
    getSelection().removeAllRanges();
    getSelection().addRange(range);
    document.dispatchEvent(new Event('selectionchange'));
  })()`);
  await expect(`!document.querySelector('[data-action=capture-selection]').hidden`);
  await click('[data-action=capture-selection]');
  await expect(`document.querySelector('[data-remove=selection]').closest('.capture-row').querySelector('pre').textContent === '$ cargo test --locked'`);
  await expect(`document.querySelector('.pagehead').textContent.includes('分屏 1')`);
  await shot('perch-selection');
  await click('a[href="#terminal"]');
  await set('.prompt input', '保留在项目终端');
  await click('[data-action=new]');
  await set('.prompt input', '另一会话');
  await click('#launcher');
  await set('#filter', 'siskin');
  await expect(`document.querySelectorAll('#matches [data-jump-session]').length === 2`);
  await shot('session-picker');
  await evaluate(`document.activeElement.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowDown', bubbles: true }))`);
  await expect(`document.activeElement.dataset.jumpSession === '1'`);
  await click('#matches [data-jump-session="1"]');
  await expect(`document.activeElement.value === '保留在项目终端' && document.querySelectorAll('.pane').length === 2`);
  for (const width of [320, 768, 1024, 1440]) {
    await size(width, 760);
    for (const route of ['terminal', 'perch', 'agent', 'changes', 'settings']) {
      await click(`a[href="#${route}"]`);
      await expect(`document.documentElement.scrollWidth === document.documentElement.clientWidth`);
      await expect(`document.querySelector('.workspace').scrollWidth === document.querySelector('.workspace').clientWidth`);
    }
  }
}

const timeout = setTimeout(() => browser.kill(), 15000);
try {
  const screens = process.argv[2];
  if (screens) await mkdir(screens, { recursive: true });
  await Promise.race([check(screens), once(browser, 'exit').then(([code]) => {
    throw new Error(`浏览器提前退出：${code}`);
  })]);
  process.stdout.write('Fielddesk：交互与窄屏断言全部通过\n');
} finally {
  clearTimeout(timeout);
  browser.kill();
}
