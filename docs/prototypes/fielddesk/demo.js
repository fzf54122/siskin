// @Time    : 2026/12/8 14:44
// @Author  : fzf
// @FileName: demo.js
// @Software: Siskin

'use strict';

const $ = selector => document.querySelector(selector);
const page = $('#page');
const jump = $('#jump');
const modal = $('#modal');
const nav = $('#nav');
const routes = [
  ['terminal', '终端', 'square-terminal'], ['perch', '栖木', 'paperclip'],
  ['agent', 'Agent', 'workflow'], ['changes', '变更', 'git-branch'],
  ['settings', '设置', 'settings-2'],
];
const sources = [['cwd', '工作目录'], ['command', '最近命令'], ['output', '终端输出'], ['selection', '终端选区']];
const files = [
  ['src/ui/workspace.rs', 'M', [['del', '-    .child(global_status_bar)'], ['add', '+    .child(workspace_footer)'], ['', ' }']]],
  ['docs/design/workspace.md', 'M', [['', ' # workspace'], ['del', '- 任务列表常驻'], ['add', '+ 终端默认占满画布']]],
  ['notes.md', '?', null],
];
const initialOutput = '$ cargo test --locked\n   Compiling siskin v0.2.0\n    Finished test profile\n\nrunning 12 tests\ntest workspace::restores_active_pane ... ok\ntest workspace::keeps_terminal_focus ... ok\n\ntest result: ok. 12 passed; 0 failed';
const escape = value => String(value).replace(/[&<>"']/g, char => ({
  '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;', "'": '&#39;',
})[char]);
const icon = name => `<img class="icon" src="icons/${name}.svg" alt="" width="17" height="17">`;
const tool = (action, glyph, title) => `<button class="tool" type="button" data-action="${action}" title="${title}" aria-label="${title}">${icon(glyph)}</button>`;
const button = (action, glyph, label, extra = '') => `<button type="button" class="btn ${extra}" data-action="${action}">${icon(glyph)}${label}</button>`;
const newPane = (id, output = '') => ({ id, output, input: '', last: output ? 'cargo test --locked' : '', scroll: 0, clips: new Map() });
let nextPane = 1;
let nextSession = 1;
let sessions = [{ id: 1, title: 'siskin', cwd: '/work/siskin', panes: [newPane(1, initialOutput)], focus: 1 }];
let activeSession = 1;
let current = '';
let search = null;
let searchIndex = 0;
let draft = '';
let attached = new Set();
let selectedFile = 0;
let gitState = 'modified';
let fontSize = 14;
let overlayFocus = null;
let modalAction = null;
let flash = '';
const session = () => sessions.find(item => item.id === activeSession);
const pane = () => session().panes.find(item => item.id === session().focus);
const keyFor = (item, kind) => `${item.id}:${kind}`;

function heading(number, title, right = '') {
  return `<div class="pagehead between"><div><p class="eyebrow">FIELDDESK / ${number}</p><h1>${title}</h1></div>${right}</div>`;
}

function renderTabs() {
  return `<div class="terminal-tabs"><div class="tabs" aria-label="终端会话">${sessions.map(item => `
    <div class="tab" ${item.id === activeSession ? 'data-active' : ''}>
      <button type="button" data-session="${item.id}" aria-pressed="${item.id === activeSession}">${icon('square-terminal')}${escape(item.title)}</button>
      <button type="button" class="close-tab" data-close="${item.id}" aria-label="关闭 ${escape(item.title)}" title="关闭 ${escape(item.title)}">${icon('x')}</button>
    </div>`).join('')}</div>${tool('new', 'plus', '新建会话')}</div>`;
}

function renderOutput(text) {
  return text.split('\n').map(line => {
    const style = line.startsWith('$ ') ? 'term-command' : /^test result: ok| \.\.\. ok$/.test(line) ? 'term-result' : '';
    const safe = escape(line);
    return style ? `<span class="${style}">${safe}</span>` : safe;
  }).join('\n');
}

function renderPane(item) {
  const active = item.id === session().focus;
  return `<section class="pane" data-pane="${item.id}" aria-label="分屏 ${item.id}">
    <div class="pane-head"><button type="button" data-pane-select="${item.id}" aria-pressed="${active}">${icon('square-terminal')} 分屏 ${String(item.id).padStart(2, '0')}</button><span>zsh · 示例</span></div>
    <div class="pane-scroll"><pre>${renderOutput(item.output)}</pre>
      <form class="prompt" data-id="${item.id}"><span aria-hidden="true">❯</span><input name="command" aria-label="分屏 ${item.id} 的终端输入" value="${escape(item.input)}" autocomplete="off" spellcheck="false"></form>
    </div>
  </section>`;
}

function renderSearch() {
  return `<div class="search-strip row">${icon('search')}<input id="terminal-query" aria-label="搜索当前分屏" placeholder="查找输出" value="${escape(search)}" autocomplete="off">
    <output id="match-count" aria-live="polite"></output>
    ${tool('search-prev', 'arrow-right', '上一个匹配 · Shift+Enter')}${tool('search-next', 'arrow-right', '下一个匹配 · Enter')}${tool('end-search', 'x', '关闭搜索')}</div>`;
}

function renderTerminal() {
  return `${renderTabs()}<div class="terminal-tools between">
    <div class="row terminal-cwd">${icon('folder')}<code>${escape(session().cwd)}</code></div>
    <div class="tools"><button class="btn capture-selection" type="button" data-action="capture-selection" hidden>${icon('paperclip')}收录选区</button>${tool('search', 'search', '搜索当前分屏 · Ctrl+Shift+F')}${tool('split', 'columns-2', '拆分当前会话')}${tool('open-perch', 'paperclip', '打开栖木 · Ctrl+Shift+A')}</div>
  </div>${search === null ? '' : renderSearch()}
  <div class="panes" style="--size:${fontSize}px">${session().panes.map(renderPane).join('')}</div>`;
}

function currentValue(kind) {
  if (kind === 'cwd') return session().cwd;
  if (kind === 'command') return pane().last;
  return pane().output;
}

function renderPerch() {
  const clips = pane().clips;
  return `${heading('02', '栖木', `<span class="meta">${escape(session().title)} / 分屏 ${pane().id}</span>`)}
    <div class="section list">${sources.filter(([kind]) => kind !== 'selection' || clips.has(kind)).map(([kind, label], index) => {
      const captured = clips.has(kind);
      const value = captured ? clips.get(kind) : currentValue(kind);
      return `<div class="capture-row"><span class="num">0${index + 1}</span><div><h3>${label}${captured ? ' <span class="badge">已收录</span>' : ''}</h3><pre>${escape(value || '暂无')}</pre></div>
        <button type="button" ${captured ? `data-remove="${kind}"` : `data-capture="${kind}"`} ${value ? '' : 'disabled'}>${captured ? '移除' : '收录'}</button></div>`;
    }).join('')}</div><div class="between section"><span class="meta">${clips.size} 项本地快照</span><div class="tools">
      <button type="button" data-action="copy" ${clips.size ? '' : 'disabled'}>复制快照</button>
      ${clips.size ? button('use-context', 'arrow-right', '加入 Agent 草稿', 'primary') : ''}</div></div>`;
}

function attachments() {
  return sessions.flatMap(item => item.panes.flatMap(part => sources.flatMap(([kind, name]) => {
    const text = part.clips.get(kind);
    return text === undefined ? [] : [{ key: keyFor(part, kind), name, text, scope: `${item.title} / 分屏 ${part.id}` }];
  })));
}

function renderAgent() {
  const available = attachments();
  return `${heading('03', 'Siskin Agent', '<span class="badge wait">运行时未接入</span>')}
    <div class="form"><div class="decision"><h3>本地草稿</h3><p>未连接模型，不会发送内容或执行命令。</p></div>
    <label class="field" for="draft">任务描述<textarea id="draft" rows="5" placeholder="描述要处理的任务…">${escape(draft)}</textarea></label>
    <div class="section"><h2>附带上下文</h2>${available.length ? `<div class="attachment-list">${available.map(item => `<label><input type="checkbox" data-attach="${item.key}" ${attached.has(item.key) ? 'checked' : ''}><span>${item.name}<small>${escape(item.scope)}</small></span></label>`).join('')}</div>` : '<p class="empty">尚无快照。<a href="#perch" class="link">打开栖木</a></p>'}</div>
    <div class="tools section">${button('review', 'arrow-right', '审阅草稿', 'primary')}</div></div>`;
}

function renderChanges() {
  const states = [['modified', '有变更'], ['clean', '工作树干净'], ['error', '读取失败'], ['outside', '非 Git 仓库']];
  const picker = `<label class="row meta" for="git-state">示例状态<select id="git-state">${states.map(([id, name]) => `<option value="${id}" ${gitState === id ? 'selected' : ''}>${name}</option>`).join('')}</select></label>`;
  const messages = { clean: '工作树干净，没有待审阅的文件。', error: '读取失败。可以切换示例状态重试。', outside: '当前目录不是 Git 仓库。' };
  if (gitState !== 'modified') return `${heading('04', '工作区变更', picker)}<p class="empty list">${messages[gitState]}</p>`;
  const [name, , diff] = files[selectedFile];
  return `${heading('04', '工作区变更', picker)}<div class="filegrid list"><div class="files" aria-label="示例文件">${files.map(([path, status], index) => `
    <button type="button" data-file="${index}" aria-pressed="${index === selectedFile}">${icon('file-code-2')}<code>${path}</code><span class="meta">${status}</span></button>`).join('')}</div>
    <div><p class="meta diff-path">${name}</p><pre class="diff">${diff ? diff.map(([style, line]) => `<span class="${style}">${escape(line)}</span>`).join('\n') : '未跟踪文件 · 无示例 diff'}</pre></div></div>`;
}

function renderSettings() {
  const dark = document.documentElement.dataset.theme === 'dark';
  return `${heading('05', '设置')}<div class="form list">
    <div class="pref between"><div><h3>界面外观</h3><span class="meta">仅此预览</span></div><div class="seg">
      <button type="button" data-theme-choice="light" aria-pressed="${!dark}">浅色</button><button type="button" data-theme-choice="dark" aria-pressed="${dark}">深色</button>
    </div></div>
    <div class="pref between"><h3>终端字号</h3><div class="row"><button type="button" data-font="-1" aria-label="减小字号" ${fontSize <= 11 ? 'disabled' : ''}>−</button><output class="meta">${fontSize} px</output><button type="button" data-font="1" aria-label="增大字号" ${fontSize >= 22 ? 'disabled' : ''}>+</button></div></div>
    <div class="pref between"><h3>Siskin Agent</h3><span class="badge wait">运行时未接入</span></div>
  </div>`;
}

const renderers = { terminal: renderTerminal, perch: renderPerch, agent: renderAgent, changes: renderChanges, settings: renderSettings };

function rememberScroll() {
  if (current !== 'terminal') return;
  for (const item of session().panes) {
    const scroll = $(`[data-pane="${item.id}"] .pane-scroll`);
    if (scroll) item.scroll = scroll.scrollTop;
  }
}

function renderScope() {
  const terminal = current === 'terminal';
  $('#terminal-scope').textContent = terminal ? `${session().title} / 分屏 ${pane().id}` : '';
  $('#scrollback-format').hidden = !terminal;
}

function render(selector) {
  page.dataset.page = current;
  renderScope();
  for (const link of nav.querySelectorAll('a')) {
    link.toggleAttribute('aria-current', link.hash === `#${current}`);
    if (link.hasAttribute('aria-current')) link.setAttribute('aria-current', 'page');
  }
  page.innerHTML = renderers[current]();
  if (current === 'terminal') {
    for (const item of session().panes) {
      $(`[data-pane="${item.id}"] .pane-scroll`).scrollTop = item.scroll;
    }
    updateSearch();
    focusTerminal(selector);
  } else {
    const focus = selector && $(selector);
    (focus || page).focus({ preventScroll: true });
  }
}

function go(route, push = true, sessionId = activeSession) {
  if (!Object.hasOwn(renderers, route)) route = 'terminal';
  rememberScroll();
  if (current !== route || activeSession !== sessionId) search = null;
  activeSession = sessionId;
  current = route;
  if (push && location.hash !== `#${route}`) history.pushState(null, '', `#${route}`);
  render();
}

function focusTerminal(selector) {
  const focus = $(selector || (search === null ? `[data-pane="${pane().id}"] input` : '#terminal-query'));
  focus?.focus({ preventScroll: true });
}

function updateSearch() {
  if (search === null) return;
  const active = pane();
  const parts = search ? active.output.split(search) : [active.output];
  const marked = parts.map(escape).join(`<mark>${escape(search)}</mark>`);
  for (const item of session().panes) {
    $(`[data-pane="${item.id}"] pre`).innerHTML = item === active && parts.length > 1
      ? marked : renderOutput(item.output);
  }
  searchIndex = 0;
  showSearchHit();
}

function showSearchHit(step = 0) {
  const scroller = $(`[data-pane="${pane().id}"] .pane-scroll`);
  const hits = scroller.querySelectorAll('mark');
  $('[data-action=search-prev]').disabled = hits.length < 2;
  $('[data-action=search-next]').disabled = hits.length < 2;
  if (!hits.length) {
    $('#match-count').value = search ? '0 处' : '—';
    return;
  }
  searchIndex = (searchIndex + hits.length + step) % hits.length;
  $('#match-count').value = `${searchIndex + 1} / ${hits.length}`;
  scroller.querySelector('mark[data-current]')?.removeAttribute('data-current');
  const hit = hits[searchIndex];
  hit.setAttribute('data-current', '');
  const box = scroller.getBoundingClientRect();
  const target = hit.getBoundingClientRect();
  if (target.top < box.top || target.bottom > box.bottom) {
    scroller.scrollTop += target.top - box.top - scroller.clientHeight / 3;
  }
}

function setSearch(value) {
  rememberScroll();
  search = value;
  render();
}

function activatePane(id) {
  if (id === pane().id) return focusTerminal();
  rememberScroll();
  session().focus = id;
  render();
}

function outputSelection() {
  const selection = window.getSelection();
  if (current !== 'terminal' || selection?.rangeCount !== 1 || selection.isCollapsed) return null;
  const range = selection.getRangeAt(0);
  const node = range.commonAncestorContainer;
  const element = node.nodeType === Node.ELEMENT_NODE ? node : node.parentElement;
  const output = element?.closest('.pane-scroll pre');
  if (!output || !page.contains(output)) return null;
  const part = session().panes.find(item => item.id === Number(output.closest('[data-pane]').dataset.pane));
  const text = range.toString();
  return part && text.trim() ? { part, text } : null;
}

function syncCaptureAction() {
  const control = $('[data-action=capture-selection]');
  if (control) control.hidden = !outputSelection();
}

function captureSelection() {
  const selected = outputSelection();
  if (!selected) return;
  if (selected.part.clips.has('selection')) {
    status('请先在栖木移除已有选区');
    return;
  }
  selected.part.clips.set('selection', selected.text);
  session().focus = selected.part.id;
  window.getSelection().removeAllRanges();
  go('perch');
  status('已收录选区');
}

function openOverlay(dialog) {
  overlayFocus = document.activeElement;
  dialog.showModal();
}

function reviewDraft() {
  modalAction = null;
  const chosen = attachments().filter(item => attached.has(item.key));
  $('#modal-title').textContent = '审阅发送范围';
  $('#modal-body').innerHTML = `<p class="meta">目标：Siskin Agent · 尚未接入</p><pre class="review-text">${escape(draft.trim() || '没有任务描述')}</pre>
    <h3>${chosen.length} 项上下文</h3>${chosen.map(item => `<details><summary>${item.name} · ${escape(item.scope)}</summary><pre>${escape(item.text)}</pre></details>`).join('')}`;
  $('#modal-actions').innerHTML = '<button value="cancel" autofocus>返回草稿</button><button type="button" data-action="send" disabled>发送不可用</button>';
  openOverlay(modal);
}

function confirmClose(id) {
  const target = sessions.find(item => item.id === id);
  $('#modal-title').textContent = `关闭会话 ${target.title}？`;
  $('#modal-body').textContent = `将丢弃此示例会话的 ${target.panes.length} 个分屏和本地快照。`;
  $('#modal-actions').innerHTML = '<button value="cancel" autofocus>取消</button><button value="confirm">关闭会话</button>';
  modal.returnValue = '';
  modalAction = () => {
    rememberScroll();
    for (const part of target.panes) for (const [kind] of sources) attached.delete(keyFor(part, kind));
    sessions = sessions.filter(item => item.id !== id);
    if (!sessions.length) makeSession(target.cwd);
    else if (activeSession === id) activeSession = sessions[0].id;
    search = null;
    render();
  };
  openOverlay(modal);
}

function makeSession(cwd = session().cwd) {
  const id = ++nextSession;
  const item = newPane(++nextPane);
  sessions = [...sessions, { id, title: `终端 ${id}`, cwd, panes: [item], focus: item.id }];
  activeSession = id;
  search = null;
}

function showJump() {
  $('#filter').value = '';
  filterJump();
  openOverlay(jump);
  $('#filter').focus();
}

function filterJump() {
  const query = $('#filter').value.trim().toLowerCase();
  const matches = text => text.toLowerCase().includes(query);
  const terminals = sessions.filter(item => matches(`${item.title} ${item.cwd}`)).map(item =>
    `<button type="button" class="pick" data-jump-session="${item.id}">${icon('square-terminal')}<span class="pick-copy">${escape(item.title)}<small>${escape(item.cwd)} · 分屏 ${item.focus}</small></span>${item.id === activeSession ? '<span class="badge">当前</span>' : ''}</button>`).join('');
  const pages = routes.filter(([id, label]) => matches(`${id} ${label}`)).map(([id, label, glyph]) =>
    `<button type="button" class="pick" data-route="${id}">${icon(glyph)}${label}</button>`).join('');
  $('#matches').innerHTML = [
    terminals && `<div class="pick-group"><h4>会话</h4>${terminals}</div>`,
    pages && `<div class="pick-group"><h4>页面</h4>${pages}</div>`,
  ].join('') || '<p class="empty" role="status">没有匹配项</p>';
}

function selectTerminal(id) {
  if (!sessions.some(item => item.id === id)) return;
  go('terminal', true, id);
}

function handleJumpKey(event) {
  if (event.isComposing) return;
  const choices = Array.from(jump.querySelectorAll('.pick'));
  if (event.key === 'Enter' && event.target.id === 'filter') {
    event.preventDefault();
    choices[0]?.click();
  } else if (event.key === 'ArrowDown' || event.key === 'ArrowUp') {
    if (event.target.id !== 'filter' && !event.target.matches('.pick')) return;
    event.preventDefault();
    const index = choices.indexOf(event.target);
    const next = event.key === 'ArrowDown' ? index + 1 : index < 0 ? choices.length - 1 : index - 1;
    (choices[next] || $('#filter')).focus();
  }
}

function status(text) {
  $('#status').textContent = text;
  clearTimeout(flash);
  flash = setTimeout(() => { $('#status').textContent = '本地演示'; }, 2500);
}

const actions = {
  new: () => { rememberScroll(); makeSession(); render(); },
  split: () => {
    if (session().panes.length >= 3) return status('最多演示三个分屏');
    rememberScroll();
    const item = newPane(++nextPane);
    session().panes = [...session().panes, item];
    session().focus = item.id;
    search = null;
    render();
  },
  search: () => setSearch(search ?? ''),
  'search-prev': () => showSearchHit(-1),
  'search-next': () => showSearchHit(1),
  'end-search': () => setSearch(null),
  'capture-selection': captureSelection,
  'open-perch': () => go('perch'),
  'use-context': () => {
    attached = new Set([...attached, ...Array.from(pane().clips.keys(), kind => keyFor(pane(), kind))]);
    go('agent');
    $('#draft').focus();
  },
  review: reviewDraft,
  copy: async () => {
    const clips = pane().clips;
    const text = sources.filter(([kind]) => clips.has(kind)).map(([kind, label]) => `${label}\n${clips.get(kind)}`).join('\n\n');
    try {
      await navigator.clipboard.writeText(text);
      status('已复制快照');
    } catch {
      status('无法访问剪贴板');
    }
  },
};

function handlePageClick(event) {
  const control = event.target.closest('button');
  if (!control || control.disabled) return;
  const { action, session: sessionId, paneSelect, close, capture, remove, file, themeChoice, font } = control.dataset;
  if (action) return actions[action]?.();
  if (paneSelect) return activatePane(Number(paneSelect));
  if (close) return confirmClose(Number(close));
  if (sessionId) return selectTerminal(Number(sessionId));
  if (capture || remove) {
    if (capture) pane().clips.set(capture, currentValue(capture));
    else {
      pane().clips.delete(remove);
      attached.delete(keyFor(pane(), remove));
    }
    render(capture ? `[data-remove="${capture}"]` : `[data-capture="${remove}"]`);
  } else if (file !== undefined) {
    selectedFile = Number(file);
    render(`[data-file="${file}"]`);
  } else if (themeChoice) {
    document.documentElement.dataset.theme = themeChoice;
    render(`[data-theme-choice="${themeChoice}"]`);
  } else if (font) {
    fontSize = Math.max(11, Math.min(22, fontSize + Number(font)));
    render(`[data-font="${font}"]:not(:disabled)`);
  }
}

function submitCommand(event) {
  event.preventDefault();
  const item = session().panes.find(part => part.id === Number(event.target.dataset.id));
  if (!item || !item.input.trim()) return;
  rememberScroll();
  const command = item.input.trim();
  const replies = { pwd: session().cwd, ls: 'Cargo.toml  README.md  docs/  src/', help: 'pwd  ls  help  clear' };
  item.output = command === 'clear' ? '' : `${item.output ? `${item.output}\n\n` : ''}$ ${command}\n${Object.hasOwn(replies, command) ? replies[command] : '此命令没有示例输出'}`.slice(-16000);
  item.last = command;
  item.input = '';
  item.scroll = Number.MAX_SAFE_INTEGER;
  session().focus = item.id;
  render();
}

nav.innerHTML = routes.map(([id, label, glyph]) => `<a href="#${id}" title="${label}" aria-label="${label}">${icon(glyph)}<span>${label}</span></a>`).join('');
document.addEventListener('click', event => {
  const link = event.target.closest('a[href^="#"]');
  if (link && !(event.ctrlKey || event.metaKey || event.shiftKey || event.altKey)) {
    event.preventDefault();
    go(link.hash.slice(1));
  }
});
page.addEventListener('click', handlePageClick);
document.addEventListener('selectionchange', syncCaptureAction);
page.addEventListener('mousedown', event => {
  if (event.target.closest('[data-action=capture-selection]') && outputSelection()) event.preventDefault();
});
page.addEventListener('keydown', event => {
  if (event.target.id === 'terminal-query' && event.key === 'Enter' && !event.isComposing) {
    event.preventDefault();
    showSearchHit(event.shiftKey ? -1 : 1);
  }
});
page.addEventListener('focusin', event => {
  if (!event.target.matches('.prompt input') || Number(event.target.form.dataset.id) === session().focus) return;
  session().focus = Number(event.target.form.dataset.id);
  for (const tab of page.querySelectorAll('[data-pane-select]')) tab.setAttribute('aria-pressed', String(Number(tab.dataset.paneSelect) === session().focus));
  renderScope();
  updateSearch();
});
page.addEventListener('input', event => {
  const element = event.target;
  if (element.matches('.prompt input')) {
    const item = session().panes.find(part => part.id === Number(element.form.dataset.id));
    if (item) item.input = element.value;
  } else if (element.id === 'terminal-query') {
    search = element.value;
    updateSearch();
  } else if (element.id === 'draft') draft = element.value;
  else if (element.id === 'git-state') {
    gitState = element.value;
    render('#git-state');
  } else if (element.dataset.attach) {
    if (element.checked) attached.add(element.dataset.attach);
    else attached.delete(element.dataset.attach);
  }
});
page.addEventListener('submit', submitCommand);
$('#launcher').addEventListener('click', showJump);
$('#filter').addEventListener('input', filterJump);
jump.addEventListener('keydown', handleJumpKey);
jump.addEventListener('click', event => {
  const target = event.target.closest('.pick');
  if (!target) return;
  overlayFocus = null;
  jump.close();
  if (target.dataset.jumpSession) selectTerminal(Number(target.dataset.jumpSession));
  else go(target.dataset.route);
});
jump.addEventListener('close', () => overlayFocus?.focus({ preventScroll: true }));
modal.addEventListener('close', () => {
  if (modal.returnValue === 'confirm' && modalAction) modalAction();
  else overlayFocus?.focus({ preventScroll: true });
  modalAction = null;
});
document.addEventListener('keydown', event => {
  if (jump.open || modal.open || event.isComposing) return;
  const key = event.key.toLowerCase();
  if (event.ctrlKey && !event.altKey && key === 'k') {
    event.preventDefault();
    showJump();
  } else if (event.ctrlKey && event.shiftKey && key === 'f' && current === 'terminal') {
    event.preventDefault();
    actions.search();
  } else if (event.ctrlKey && event.shiftKey && key === 'a') {
    event.preventDefault();
    go('perch');
  } else if (key === 'escape' && current === 'terminal' && search !== null) {
    event.preventDefault();
    setSearch(null);
  }
});
window.addEventListener('hashchange', () => go(location.hash.slice(1), false));
window.addEventListener('popstate', () => {
  if (location.hash.slice(1) !== current) go(location.hash.slice(1), false);
});
go(location.hash.slice(1), false);
