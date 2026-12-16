import {mkdir, readFile, writeFile, cp, rm} from 'node:fs/promises';
import path from 'node:path';
import {fileURLToPath} from 'node:url';
const root = path.dirname(fileURLToPath(import.meta.url));
const output = path.join(root, 'dist');
const item = JSON.parse(await readFile(path.join(root, 'product.json'), 'utf8'));
const template = await readFile(path.join(root, 'template.html'), 'utf8');
const translations = JSON.parse(await readFile(path.join(root, 'translations.json'), 'utf8'))[item.repo];
if (!translations) throw new Error(`No bilingual product content for ${item.repo}`);
item.locales = {zh: translations.zh, en: translations.en};
item.docs = translations.docs;
item.release = translations.release;
item.tag = translations.tag;
item.clientCommand = translations.clientCommand;
item.defaultLanguage = 'en';
const escape = text => String(text ?? '').replace(/[&<>"']/g, c => ({'&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;'}[c]));
const json = value => JSON.stringify(value).replace(/</g, '\\u003c');
const mark = `<svg viewBox="0 0 32 32" width="22" height="22" aria-hidden="true"><path fill="currentColor" fill-rule="evenodd" d="M3 2 12 8H20L29 2 28 18 23 24 16 30 9 24 4 18Z M8 14H12V16L11 17H9L8 16Z M20 14H24V16L23 17H21L20 16Z M14 22H18L16 24Z"/></svg>`;
const owner = 'https://github.com/fzf54122';
const source = `${owner}/${item.repo}`;
const docs = item.docs || source;
const canonical = `https://fzf54122.github.io/${item.repo}/`;
const locale = item.locales[item.defaultLanguage];
item.command = translations.command;
const block = (html, marker, replacement) => {
  const start = html.indexOf(marker);
  if(start < 0) throw new Error('Captured block missing: '+marker);
  let depth = 0;
  for(const tag of html.slice(start).matchAll(/<div\b[^>]*>|<\/div>/g)) {
    depth += tag[0].startsWith('</') ? -1 : 1;
    if(depth === 0) return html.slice(0,start)+replacement+html.slice(start+tag.index+tag[0].length);
  }
  throw new Error('Unclosed captured block: '+marker);
};
let html = template;
html = html.replace(/<script\b[^>]*>[\s\S]*?<\/script>/g, '')
 .replace(/<link\b[^>]*rel="(?:modulepreload|icon|shortcut icon|apple-touch-icon|manifest)"[^>]*>/g, '')
 .replace(/<meta\b[^>]*(?:name|property)="(?:og:image[^" ]*|twitter:image[^" ]*|keywords|twitter:site)"[^>]*>/g, '')
 .replace(/<link rel="preload" as="image"[^>]*>/g,'')
 .replace(/<title>[\s\S]*?<\/title>/, `<title>${escape(item.name+' — '+locale.summary+' | fzf')}</title>`)
 .replace(/<meta\b[^>]*(?:name|property)="(?:description|og:description|twitter:description)"[^>]*>/g, tag=>tag.replace(/content="[^"]*"/,`content="${escape(locale.description)}"`))
 .replace(/<meta\b[^>]*(?:name|property)="(?:og:title|twitter:title)"[^>]*>/g,tag=>tag.replace(/content="[^"]*"/,`content="${escape(item.name+' — '+locale.summary+' | fzf')}"`))
 .replace(/<meta property="og:site_name"[^>]*>/g,`<meta property="og:site_name" content="${escape(item.name)}">`)
 .replace(/<meta name="author"[^>]*>/g,'<meta name="author" content="fzf">')
 .replace(/<link rel="canonical"[^>]*>/,`<link rel="canonical" href="${canonical}">`)
 .replace(/<meta property="og:url"[^>]*>/,`<meta property="og:url" content="${canonical}">`)
 .replace(/href="\/omp\/assets\//g,'href="./assets/').replace(/src="\/omp\/assets\//g,'src="./assets/')
 .replace(/href="\/omp\/"/g,'href="./"')
 .replace('aria-label="omp home"',`aria-label="${escape(item.name)} home"`)
 .replace(/<svg viewBox="0 0 64 64" width="22" height="22"[\s\S]*?<\/svg>/,mark)
 .replace('>omp</span>',`>${escape(item.name)}</span>`)
 .replace('href="https://omp.sh/docs"',`href="${escape(docs)}" data-label="docs"`)
 
 .replace(/<a\b[^>]*href="https:\/\/discord\.gg\/4NMW9cdXZa"[^>]*>[\s\S]*?<\/a>/,`<button id="language-toggle" type="button" class="link transition text-[12px] uppercase tracking-[0.18em] text-[var(--fg-dim)] hover:text-[var(--fg)]" aria-label="Switch to Chinese">中文</button>`)
 .replace('href="https://github.com/can1357/oh-my-pi"',`href="${source}" aria-label="Source" data-label="sourceAria"`)
 .replace(/<a\b([^>]*)>Skip to content<\/a>/, '<a$1 data-label="skip">Skip to content</a>')
 .replace('omp², soon!',escape(locale.kind))
 .replace(/<h1\b([^>]*)>[\s\S]*?<\/h1>/,`<h1$1>${escape(item.name)}<br/><span class="text-[var(--fg-dim)]" data-field="summary">${escape(locale.summary)}</span></h1>`)
 .replace('An agentic harness with all you need built in, powered by a native Rust core, with every tool tuned against real sessions.',escape(locale.description));
html = html.replace('>'+escape(locale.kind)+'</p>',` data-field="kind">${escape(locale.kind)}</p>`)
 .replace('>'+escape(locale.description)+'</p>',` data-field="description">${escape(locale.description)}</p>`);
html = block(html, '<div role="tablist"', `<div role="tablist" aria-label="Setup method" class="flex flex-wrap items-center gap-1 mb-2.5"><button role="tab" aria-selected="true" data-label="setup" class="px-2.5 py-1 text-[11px] uppercase tracking-[0.22em] mono-fig transition text-[var(--fg)] border-b border-[var(--accent)]">${item.command?'Setup':'Instructions'}</button><span data-field="commandLabel" class="ml-auto text-[10px] uppercase tracking-[0.22em] text-[var(--fg-faint)]">${escape(locale.commandLabel)}</span></div>`);
html = html.replace(/<code\b([^>]*)>[\s\S]*?<\/code>/,`<code$1 style="white-space:pre">${escape(item.command || docs)}</code>`)
 .replace('aria-label="Copy install command for curl"','aria-label="Copy setup command" data-copy')
 .replace('<span class="opacity-100 transition">copy</span>','<span class="opacity-100 transition" data-label="copy">Copy</span>')
 .replace('✓ copied','<span data-label="copied">✓ Copied</span>')
 .replace('>compatible</p>',` data-field="kind">${escape(locale.kind)}</p>`);
html = block(html, '<div class="marquee relative overflow-hidden">',`<div class="marquee relative overflow-hidden"><div class="marquee-track flex w-max items-center">${locale.features.map((f,i)=>`<span data-feature="${i}" class="mr-10 shrink-0 text-[11px] text-[var(--fg-dim)]">${escape(f)}</span>`).join('')}</div></div>`);
const operationIcons = [
 '<path d="m4 6 6 6-6 6m9 0h7"/>',
 '<path d="M4 5h16M4 12h16M4 19h16"/><circle cx="8" cy="5" r="2"/><circle cx="16" cy="12" r="2"/><circle cx="10" cy="19" r="2"/>',
 '<path d="m12 3 8 4v5c0 5-8 9-8 9s-8-4-8-9V7l8-4Z"/><path d="m8 12 3 3 5-6"/>'
];
const operationRail = className => `<nav class="operation-rail ${className}" aria-label="Product examples"><div class="product-operation-buttons">${locale.operations.map((op,i)=>`<button type="button" aria-label="${escape(op.title)}" aria-controls="operation-preview" aria-expanded="false" aria-pressed="false" data-operation="${i}"><svg aria-hidden="true" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.5">${operationIcons[i]}</svg><span>${String(i+1).padStart(2,'0')}</span></button>`).join('')}</div></nav>`;
html=block(html,'<div class="mt-6">',`<div class="mt-6">${operationRail('mobile-rail')}${operationRail('desktop-rail')}</div>`);
// The captured template has an additional desktop grid outside the mobile wrapper.
html=html.replace(/<div class="grid w-fit grid-cols-4[^"]*">[\s\S]*?<\/div>/g,'');
const previewMarker = '<div aria-hidden="true" class="absolute inset-0 bg-[#050507]/95';
html = block(html, previewMarker,  `<div id="operation-preview" hidden class="fixed inset-0 z-40 bg-[#050507]/95 transition-opacity duration-300" aria-labelledby="operation-title">
 <div class="absolute inset-0 p-[4vmin] pt-20 pb-16 lg:pl-40" style="display:flex;align-items:center">
 <article class="relative z-20 border hairline bg-[#050507]/90 pointer-events-auto" style="width:min(100%,52rem);max-height:calc(100svh - 10rem);overflow:auto;padding:clamp(16px,3vw,32px)">
 <p data-operation-label="example" class="mono-fig text-[10px] uppercase tracking-[0.22em] text-[var(--accent-2)]">Usage example · not live output</p>
 <h2 id="operation-title" tabindex="-1" data-operation-field="title" style="font-size:clamp(22px,3vw,36px);line-height:1.15;margin:16px 0">${escape(locale.operations[0].title)}</h2>
 <p data-operation-field="body" class="text-[var(--fg-dim)]" style="line-height:1.6">${escape(locale.operations[0].body)}</p>
 <pre class="mono-fig border hairline" style="margin:20px 0;padding:16px;overflow:auto;line-height:1.6;font-size:13px;white-space:pre-wrap;overflow-wrap:anywhere"><code data-operation-field="code">${escape(locale.operations[0].code)}</code></pre>
 <p data-operation-field="note" class="text-[var(--fg-dim)]" style="font-size:13px;line-height:1.6">${escape(locale.operations[0].note)}</p>
 <a href="${escape(docs)}" target="_blank" rel="noopener noreferrer" data-operation-label="documentation" class="link" style="display:inline-block;margin-top:20px">Read documentation ↗</a>
 </article></div>
 <button type="button" data-close-preview data-operation-label="close" class="preview-close mono-fig absolute right-5 top-20 z-40 border hairline bg-[#050507]/90 px-2.5 py-1.5 text-[10px] uppercase tracking-[0.22em] text-[var(--fg-dim)]" style="pointer-events:auto">Close ×</button>
 </div>`);
html = html.replace(/<footer\b[\s\S]*?<\/footer>/, f=>f.replace(/<svg\b[\s\S]*?<\/svg>/,mark)
 .replace('href="https://stencil.so"','href="https://fzf54122.github.io/"')
 .replace(/aria-label="Stencil Labs"|title="Stencil Labs"/g,'aria-label="fzf"')
 .replace(/>Stencil</g,'>fzf<').replace('Stencil Labs, Inc. © 2026',`${escape(item.name)} · fzf`)
 .replace('href="https://stencil.so/legal/terms"',`href="${source}#license" data-label="license"`)
 .replace('href="https://stencil.so/legal/privacy"',`href="${owner}" data-label="profile"`)
 .replace('>Terms</a>','>License</a>').replace('>Privacy</a>','>Profile</a>'));
html = html.replace(/<body([^>]*)>/,`<body$1 style="--accent:${escape(item.color)};--accent-2:${escape(item.color)}">`)
 .replace('</head>','<link rel="icon" href="./owner.svg" type="image/svg+xml"><style>.product-operation-buttons{display:flex;width:fit-content;border:1px solid var(--rule)}.product-operation-buttons button{position:relative;display:grid;place-items:center;width:56px;height:56px;border-right:1px solid var(--rule);color:var(--fg-dim);background:rgba(9,9,11,.4);transition:color .15s,background .15s}.product-operation-buttons button svg{width:20px;height:20px}.product-operation-buttons button span{position:absolute;right:4px;bottom:2px;font-size:9px}.desktop-rail{position:absolute;left:20px;top:50%;transform:translateY(-50%);display:none}.mobile-rail{position:relative;z-index:10}@media(min-width:1024px){.desktop-rail{display:block}.desktop-rail .product-operation-buttons{flex-direction:column}.mobile-rail{display:none}}html,body{overflow-x:clip}.operation-workspace{position:absolute;inset:64px 0 0 96px;display:flex;align-items:stretch;justify-content:flex-start;overflow:auto;padding:clamp(24px,5vw,72px);pointer-events:none}.operation-workspace-content{position:relative;display:flex;flex-direction:column;justify-content:center;width:100%;height:100%;min-height:100%;padding:clamp(24px,5vw,72px);background:transparent;pointer-events:auto}.operation-workspace-content pre{width:100%;height:clamp(24rem,56vh,48rem);max-height:calc(100svh - 15rem);min-height:16rem;max-width:100%;white-space:pre-wrap;overflow:auto;overflow-wrap:anywhere}.operation-workspace-content h2{max-width:22ch}#operation-preview{position:fixed;inset:64px 0 0 96px;pointer-events:none;background:#050507}#operation-preview[hidden]{display:none}.desktop-rail{z-index:50!important}.operation-rail button{min-width:44px;min-height:44px}.operation-rail button:focus-visible,.preview-close:focus-visible{outline:2px solid var(--accent);outline-offset:4px}.operation-rail button[aria-pressed=true]{color:var(--accent);background:color-mix(in srgb,var(--accent) 12%,transparent)}#operation-preview article{animation:preview-enter .18s ease-out;width:100%!important;max-width:none!important;max-height:none!important;overflow:visible!important;padding:0!important;background:transparent!important;border:0!important;box-shadow:none!important}@keyframes preview-enter{from{opacity:0;transform:translateX(-6px)}to{opacity:1;transform:none}}@media(prefers-reduced-motion:reduce){#operation-preview article{animation:none}}@media(max-width:1023px){#operation-preview{inset:64px 0 0;pointer-events:auto}.operation-workspace{inset:0;padding:16px}.operation-workspace-content{height:100%;padding:20px 16px}.mobile-rail{overflow-x:auto;max-width:100%}} </style></head>')
 .replace('</body>',`<script type="application/json" id="product-data">${json({...item,source})}</script><script type="module" src="./runtime.js"></script></body>`);
await rm(output,{recursive:true,force:true});await mkdir(output,{recursive:true});
await cp(path.join(root,'assets'),path.join(output,'assets'),{recursive:true});
await cp(path.join(root,'runtime.js'),path.join(output,'runtime.js'));
await cp(path.join(root,'owner.svg'),path.join(output,'owner.svg'));
await writeFile(path.join(output,'index.html'),html);await writeFile(path.join(output,'.nojekyll'),'');
console.log(`Built ${item.name}: ${output}`);
