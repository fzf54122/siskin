import {mkdir, readFile, writeFile, cp, rm} from 'node:fs/promises';
import path from 'node:path';
import {fileURLToPath} from 'node:url';

const root = path.dirname(fileURLToPath(import.meta.url));
const output = path.join(root, 'dist');
const product = JSON.parse(await readFile(path.join(root, 'product.json'), 'utf8'));
const content = JSON.parse(await readFile(path.join(root, 'translations.json'), 'utf8'))[product.repo];
if (!content) throw new Error(`No bilingual product content for ${product.repo}`);
const {name, repo, color} = product;
const item = {name, repo, color, docs: content.docs, release: content.release, setupMethods: content.setupMethods, locales: {zh: content.zh, en: content.en}};
const template = await readFile(path.join(root, 'template.html'), 'utf8');
const escape = text => String(text ?? '').replace(/[&<>"']/g, c => ({'&':'&amp;', '<':'&lt;', '>':'&gt;', '"':'&quot;', "'":'&#39;'}[c]));
const json = value => JSON.stringify(value).replace(/</g, '\\u003c');
const owner = 'https://github.com/fzf54122';
item.source = `${owner}/${item.repo}`;
item.docs = item.docs || `${item.source}#readme`;
item.canonical = `https://fzf54122.github.io/${item.repo}/`;
if (!item.setupMethods?.length || item.setupMethods.some(method => !method.code || !method.hint.en || !method.hint.zh)) throw new Error('Missing setup instructions for ' + repo);
const locale = item.locales.en;
const setup = item.setupMethods[0];
const mark = '<svg viewBox="0 0 32 32" width="22" height="22" aria-hidden="true"><path fill="currentColor" fill-rule="evenodd" d="M3 2 12 8H20L29 2 28 18 23 24 16 30 9 24 4 18Z M8 14H12V16L11 17H9L8 16Z M20 14H24V16L23 17H21L20 16Z M14 22H18L16 24Z"/></svg>';
const icon = template.match(/<a href="https:\/\/github.com\/can1357\/oh-my-pi"[^>]*>(<svg[\s\S]*?<\/svg>)/)?.[1] || 'GitHub';
const icons = [
 '<path d="m4 6 6 6-6 6m9 0h7"/>',
 '<path d="M4 5h16M4 12h16M4 19h16"/><circle cx="8" cy="5" r="2"/><circle cx="16" cy="12" r="2"/><circle cx="10" cy="19" r="2"/>',
 '<path d="m12 3 8 4v5c0 5-8 9-8 9s-8-4-8-9V7l8-4Z"/><path d="m8 12 3 3 5-6"/>'
];
const rail = `<nav class="operation-rail" aria-label="Usage examples"><div class="operation-buttons">${locale.operations.map((op, index) => `<button type="button" data-operation="${index}" aria-label="${escape(op.title)}" aria-controls="operation-preview" aria-expanded="false"><svg viewBox="0 0 24 24" aria-hidden="true" fill="none" stroke="currentColor" stroke-width="1.5">${icons[index]}</svg><span>${String(index + 1).padStart(2, '0')}</span><span class="operation-tooltip" data-operation-name="${index}">${escape(op.title)}</span></button>`).join('')}</div><span class="rail-hint" data-label="examples">Explore workflows</span></nav>`;
const setupTabs = item.setupMethods.length > 1
 ? `<div role="tablist" aria-label="Get started">${item.setupMethods.map((method, index) => `<button type="button" role="tab" id="setup-${escape(method.id)}" aria-controls="setup-panel" aria-selected="${index === 0}" tabindex="${index === 0 ? 0 : -1}" data-setup="${index}">${escape(method.label.en)}</button>`).join('')}</div>`
 : `<p class="setup-label">${escape(setup.label.en)}</p>`;
const links = `<a class="product-link" href="${escape(item.docs)}" data-label="docs">Read the docs ↗</a>${item.release ? `<a class="product-link" href="${escape(item.release)}" data-label="download">Downloads ↗</a>` : ''}`;
const firstOperation = locale.operations[0];
const license = content.license ? `<a href="${escape(content.license)}" data-label="license">License</a>` : '';
const page = `<div class="product-stage">
 <div class="particle-backdrop" aria-hidden="true"><canvas></canvas><canvas></canvas></div>
 <section class="product-hero" id="top" aria-labelledby="product-headline">
  <div class="hero-content" data-hero-content>
   <p class="product-eyebrow"><span>${escape(item.name)}</span><span aria-hidden="true"> / </span><span data-field="kind">${escape(locale.kind)}</span></p>
   <h1 id="product-headline" class="display" data-field="summary">${escape(locale.summary)}</h1>
   <p class="product-description" data-field="description">${escape(locale.description)}</p>
   <section class="product-setup" aria-label="Get started">
    ${setupTabs}
    <div id="setup-panel" ${item.setupMethods.length > 1 ? `role="tabpanel" aria-labelledby="setup-${escape(setup.id)}"` : ''}>
     <div class="command-box"><span aria-hidden="true" class="command-prompt">$</span><pre tabindex="0" aria-label="Setup command"><code id="setup-code">${escape(setup.code)}</code></pre><button type="button" class="copy-button" data-copy="setup" aria-label="Copy command"><span data-copy-text>Copy</span></button></div>
     <p class="setup-hint" data-setup-hint>${escape(setup.hint.en)}</p>
    </div>
    <div class="product-links">${links}</div>
   </section>
   <ul class="product-features">${locale.features.map((feature, index) => `<li data-feature="${index}">${escape(feature)}</li>`).join('')}</ul>
  </div>
  ${rail}
 </section>
 <section id="operation-preview" hidden aria-labelledby="operation-title">
  <div class="operation-toolbar"><span class="example-label" data-label="example">Workflow example</span><button type="button" data-close-preview><span data-label="close">Back to overview</span><span aria-hidden="true"> ×</span></button></div>
  <div class="operation-content"><p class="operation-counter" aria-hidden="true">01 / ${locale.operations.length.toString().padStart(2, '0')}</p><h2 id="operation-title" aria-live="polite" data-operation-field="title">${escape(firstOperation.title)}</h2><p data-operation-field="body">${escape(firstOperation.body)}</p>
   <div class="example-code"><pre tabindex="0" aria-label="Workflow example"><code id="operation-code" data-operation-field="code">${escape(firstOperation.code)}</code></pre><button type="button" class="copy-button" data-copy="operation" aria-label="Copy example"><span data-copy-text>Copy</span></button></div>
   <p class="operation-note" data-operation-field="note">${escape(firstOperation.note)}</p><a class="product-link" href="${escape(item.docs)}" data-label="documentation">Read documentation ↗</a>
  </div>
  <nav class="operation-pagination" aria-label="Workflow navigation"><button type="button" data-operation-step="-1"><span aria-hidden="true">← </span><span data-label="previous">Previous</span></button><button type="button" data-operation-step="1"><span data-label="next">Next</span><span aria-hidden="true"> →</span></button></nav>
 </section>
 <footer class="product-footer"><a href="https://fzf54122.github.io/" class="studio-link" data-label="allProjects">← All projects</a><nav aria-label="Project links"><a href="${escape(item.source)}" data-label="source">Source</a>${license}<a href="${owner}" data-label="profile">Profile</a></nav><span>${escape(item.name)} · fzf</span></footer>
</div><p class="copy-status" role="status" aria-live="polite" data-copy-status></p>`;
const html = template.replace(/<script\b[^>]*>[\s\S]*?<\/script>/g, '')
 .replace(/<link\b[^>]*rel="(?:modulepreload|icon|shortcut icon|apple-touch-icon|manifest|preload)"[^>]*>/g, '')
 .replace(/<meta\b[^>]*(?:name|property)="(?:og:image[^" ]*|twitter:image[^" ]*|keywords|twitter:site)"[^>]*>/g, '')
 .replace(/<title>[\s\S]*?<\/title>/, `<title>${escape(item.name + ' — ' + locale.summary + ' | fzf')}</title>`)
 .replace(/<meta\b[^>]*(?:name|property)="(?:description|og:description|twitter:description)"[^>]*>/g, tag => tag.replace(/content="[^"]*"/, `content="${escape(locale.description)}"`))
 .replace(/<meta\b[^>]*(?:name|property)="(?:og:title|twitter:title)"[^>]*>/g, tag => tag.replace(/content="[^"]*"/, `content="${escape(item.name + ' — ' + locale.summary + ' | fzf')}"`))
 .replace(/<meta property="og:site_name"[^>]*>/, `<meta property="og:site_name" content="${escape(item.name)}">`)
 .replace(/<meta property="og:locale"[^>]*>/, '<meta property="og:locale" content="en_US">')
 .replace(/<meta name="twitter:card"[^>]*>/, '<meta name="twitter:card" content="summary">')
 .replace(/<meta name="author"[^>]*>/, '<meta name="author" content="fzf">')
 .replace(/<link rel="canonical"[^>]*>/, `<link rel="canonical" href="${item.canonical}">`)
 .replace(/<meta property="og:url"[^>]*>/, `<meta property="og:url" content="${item.canonical}">`)
 .replace(/href="\/omp\/assets\//g, 'href="./assets/')
 .replace(/<header\b[\s\S]*?<\/header>/, `<header class="product-header"><div><a href="./" aria-label="${escape(item.name)} home" class="product-brand">${mark}<span>${escape(item.name)}</span></a><nav aria-label="Primary"><a href="https://fzf54122.github.io/" data-label="projects">Projects</a><a href="${escape(item.docs)}" data-label="docsShort">Docs</a><button type="button" id="language-toggle" aria-label="切换到中文">中文</button><a href="${escape(item.source)}" aria-label="Source" data-label-aria="source">${icon}</a></nav></div></header>`)
 .replace(/<main id="main">[\s\S]*<\/main>/, () => `<main id="main">${page}</main>`)
 .replace(/<body([^>]*)>/, `<body$1 style="--accent:${escape(item.color)};--accent-2:${escape(item.color)}">`)
 .replace('</head>', '<link rel="icon" href="./owner.svg" type="image/svg+xml"><link rel="stylesheet" href="./assets/product.css"></head>')
 .replace('</body>', () => `<script type="application/json" id="product-data">${json(item)}</script><script type="module" src="./runtime.js"></script></body>`);
await rm(output, {recursive: true, force: true});
await mkdir(output, {recursive: true});
await cp(path.join(root, 'assets'), path.join(output, 'assets'), {recursive: true});
for (const file of ['runtime.js', 'owner.svg']) await cp(path.join(root, file), path.join(output, file));
await writeFile(path.join(output, 'index.html'), html);
await writeFile(path.join(output, '.nojekyll'), '');
console.log(`Built ${item.name}: ${output}`);
