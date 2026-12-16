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
const mark = `<svg viewBox="0 0 24 24" width="22" height="22" aria-hidden="true"><text x="12" y="18" text-anchor="middle" fill="currentColor" font-family="sans-serif" font-size="20">${escape(item.name[0])}</text></svg>`;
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
const demos = html.indexOf('<div class="mt-6">', html.indexOf('class="marquee relative overflow-hidden"'));
const demosEnd = demos < 0 ? -1 : html.indexOf('</section>',demos);
if (demos >= 0 && demosEnd >= 0) html = html.slice(0,demos)+html.slice(demosEnd);
html = html.replace(/<button\b[^>]*aria-pressed="[^"]*"[^>]*>[\s\S]*?<\/button>/g,'');
html = html.replace(/<div class="grid w-fit grid-cols-[^"]*"[^>]*>\s*<\/div>/g,'');
html = html.replace(/<footer\b[\s\S]*?<\/footer>/, f=>f.replace(/<svg\b[\s\S]*?<\/svg>/,mark)
 .replace('href="https://stencil.so"','href="https://fzf54122.github.io/"')
 .replace(/aria-label="Stencil Labs"|title="Stencil Labs"/g,'aria-label="fzf"')
 .replace(/>Stencil</g,'>fzf<').replace('Stencil Labs, Inc. © 2026',`${escape(item.name)} · fzf`)
 .replace('href="https://stencil.so/legal/terms"',`href="${source}#license" data-label="license"`)
 .replace('href="https://stencil.so/legal/privacy"',`href="${owner}" data-label="profile"`)
 .replace('>Terms</a>','>License</a>').replace('>Privacy</a>','>Profile</a>'));
html = html.replace(/<body([^>]*)>/,`<body$1 style="--accent:${escape(item.color)};--accent-2:${escape(item.color)}">`)
 .replace('</head>','<link rel="icon" href="./owner.svg" type="image/svg+xml"></head>')
 .replace('</body>',`<script type="application/json" id="product-data">${json({...item,source})}</script><script type="module" src="./runtime.js"></script></body>`);
await rm(output,{recursive:true,force:true});await mkdir(output,{recursive:true});
await cp(path.join(root,'assets'),path.join(output,'assets'),{recursive:true});
await cp(path.join(root,'runtime.js'),path.join(output,'runtime.js'));
await cp(path.join(root,'owner.svg'),path.join(output,'owner.svg'));
await writeFile(path.join(output,'index.html'),html);await writeFile(path.join(output,'.nojekyll'),'');
console.log(`Built ${item.name}: ${output}`);
