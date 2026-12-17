const mt=[56,189,248],ht=[192,132,252],ft=[70,15,85],Mt=[250,250,252],vt=[9,9,11],tt=Math.PI*2,pt=3e4;function xt(n){const e=n*Math.PI/180,o=Math.cos(e),i=Math.sin(e),s=[[.213+o*.787-i*.213,.715-o*.715-i*.715,.072-o*.072+i*.928],[.213-o*.213+i*.143,.715+o*.285+i*.14,.072-o*.072-i*.283],[.213-o*.213-i*.787,.715-o*.715+i*.715,.072+o*.928+i*.072]],t=(a,x)=>Math.min(255,Math.max(0,a[0]*x[0]+a[1]*x[1]+a[2]*x[2])),d=a=>[t(s[0],a),t(s[1],a),t(s[2],a)];return{sky:d(mt),violet:d(ht),plum:d(ft),silver:d(Mt),black:d(vt)}}function st(n){let e=n>>>0;return e=Math.imul(e^e>>>16,2146121005),e=Math.imul(e^e>>>15,2221713035),(e^e>>>16)>>>0}function S(n){return(st(n)>>>8)/16777216}function yt(n,e){const o=Math.min(2,Math.max(.5,Math.sqrt(n*e/2073600))),i=-724*o+(n-1920*o)*.4,s=2e3*o,t=2500*o,d=i+Math.sqrt(t*t-s*s),a=n-i,x=t>a?s-Math.sqrt(t*t-a*a):1/0,h=Math.min(d,n*.405),k=Math.min(x,e*.585),C=n-h,F=k,P=Math.hypot(C,F),g=P*.062,E=P*P/(8*g)+g*.5,r=(h+n)*.5-F/P*(E-g),$=k*.5+C/P*(E-g);let I=1/0,R=-1/0;for(let q=0;q<=32;q++){const f=q/32;for(const[T,b]of[[n*f,0],[n*f,e],[0,e*f],[n,e*f]]){const c=Math.atan2(b-$,T-r);c<I&&(I=c),c>R&&(R=c)}}return{scale:o,centerX:r,centerY:$,radius:E,thetaMin:I-.04,thetaMax:R+.04}}function wt(n,e,o,i=0){n.width=e,n.height=o;const s=xt(i),{scale:t,centerX:d,centerY:a,radius:x,thetaMin:h,thetaMax:k}=yt(e,o),C=tt*2.2/(k-h),F=500*t,P=Math.min(pt,Math.round(.1*.25*(k-h)*(x-F/2)*F*.25)),g=n.getContext("2d");if(!g)return;const E=g.createImageData(e,o),r=E.data,$=e/2,I=o/2,R=1600*t,q=(l,y)=>{const u=Math.hypot(l-$,y-I)/R,m=1-u*u*u;return m>.2?m:.2},f=Math.ceil(e/2),T=Math.ceil(o/2),b=new Float32Array(f*T*3),c=new Uint8Array(f*T),L=14*t,Y=120*t,z=600*t,D=10*t,V=30*t,at=5*t;for(let l=0;l<T;l++){const y=l*2,u=y-a;for(let m=0;m<f;m++){const M=m*2,v=M-d,p=Math.hypot(v,u)-x;if(p<0)continue;const U=q(M+1,y+1);let w=null,B=U;if(p<at)B*=1+.16*Math.sin(Math.atan2(u,v)*C),w=s.sky;else{const A=Math.exp(-p/L),H=Math.exp(-p/Y)*Math.min(1,p/D)*.85,W=Math.exp(-p/z)*Math.min(1,p/V)*.7,X=Math.min(1,A+H+W);if(X>.003){const O=S(l*f+m^539363090);O<A?(B*=1+.16*Math.sin(Math.atan2(u,v)*C),w=s.sky):O<A+H?w=s.violet:O<X&&(w=s.plum)}}if(w){const A=l*f+m;c[A]=1,b[A*3]=w[0]*B,b[A*3+1]=w[1]*B,b[A*3+2]=w[2]*B}}}let J=0,_=0;for(let l=0;l<o;l++){const y=(l>>1)*f;for(let u=0;u<e;u++,J++,_+=4){const m=(S(J^2654435769)-.5)*24,M=y+(u>>1);let v,p,U;if(c[M])v=b[M*3],p=b[M*3+1],U=b[M*3+2];else{const w=q(u+.5,l+.5);v=s.black[0]*w,p=s.black[1]*w,U=s.black[2]*w}r[_]=v+m,r[_+1]=p+m,r[_+2]=U+m,r[_+3]=255}}for(let l=0;l<P;l++){const y=st(l^2769414579),u=h+(k-h)*S(y),m=F*(1-Math.cbrt(S(y^1675113877))),M=Math.max(m,14*t),v=S(y^3266489909)*M,p=x-v,U=.004+S(y^668265263)*.011,w=S(y^374761393)*tt,B=-(.06*t)/U*(Math.cos(w)/Math.max(p,1)),A=u+B,H=d+p*Math.cos(A),W=a+p*Math.sin(A),X=Math.max(0,Math.min(v/3,(M-v)/(M*.25)));if(X<=0)continue;const O=q(H,W),Q=Math.ceil(H-1.5),Z=Math.ceil(W-1.5);for(let K=Z;K<Z+2;K++)if(!(K<0||K>=o))for(let N=Q;N<Q+2;N++){if(N<0||N>=e)continue;const j=(K*e+N)*4;r[j]+=(s.silver[0]*O-r[j])*X,r[j+1]+=(s.silver[1]*O-r[j+1])*X,r[j+2]+=(s.silver[2]*O-r[j+2])*X}}_=0;for(let l=0;l<o;l++){const y=(l&511)*512;for(let u=0;u<e;u++,_+=4){const m=S(y+(u&511)^3266489909);if(m<.045){const M=m<.023?0:255,v=10/255;r[_]+=(M-r[_])*v,r[_+1]+=(M-r[_+1])*v,r[_+2]+=(M-r[_+2])*v}}}g.putImageData(E,0,0)}
const canvases = [...document.querySelectorAll('canvas')];
const fallback = canvases[0];
if (fallback) {
  const parent = fallback.parentElement;
  const reducedMotion = matchMedia('(prefers-reduced-motion: reduce)');
  let renderer;
  let frame;
  let resizeFrame;
  let elapsed = 0;
  let started;
  const dimensions = () => {
    const rect = parent.getBoundingClientRect();
    const width = Math.max(320, rect.width);
    const height = Math.max(240, rect.height);
    const scale = Math.max(.55, Math.min(devicePixelRatio || 1, Math.sqrt(2200000 / (width * height))));
    return {width: Math.round(width * scale), height: Math.round(height * scale)};
  };
  const resize = () => {
    const {width, height} = dimensions();
    if (renderer) {
      renderer.resize(width, height);
      renderer.render(elapsed);
    } else {
      wt(fallback, width, height, 0);
    }
  };
  const animate = time => {
    elapsed = time - started;
    renderer.render(elapsed);
    frame = requestAnimationFrame(animate);
  };
  const updateMotion = () => {
    cancelAnimationFrame(frame);
    if (!renderer) return;
    if (document.hidden || reducedMotion.matches) renderer.render(elapsed);
    else { started = performance.now() - elapsed; frame = requestAnimationFrame(animate); }
  };
  resize();
  window.addEventListener('resize', () => {
    cancelAnimationFrame(resizeFrame);
    resizeFrame = requestAnimationFrame(resize);
  }, {passive: true});
  reducedMotion.addEventListener('change', updateMotion);
  document.addEventListener('visibilitychange', updateMotion);
  window.addEventListener('pagehide', () => {
    cancelAnimationFrame(frame);
    cancelAnimationFrame(resizeFrame);
    renderer?.free();
    renderer = undefined;
  }, {once: true});
  const initialize = async () => {
    if (!navigator.gpu || !canvases[1]) return;
    const adapter = await navigator.gpu.requestAdapter();
    if (!adapter) return;
    const module = await import('./assets/poster-DKlr3gMi.js');
    await module.default();
    renderer = await module.create_stencil(canvases[1], 0);
    resize();
    requestAnimationFrame(() => { fallback.style.visibility = 'hidden'; });
    updateMotion();
  };
  // The exact captured 2D painter remains visible when this browser has no WebGPU adapter.
  initialize().catch(() => {
    renderer?.free();
    renderer = undefined;
    fallback.style.visibility = '';
    resize();
  });
}


const item = JSON.parse(document.querySelector('#product-data').textContent);
const rgb = item.color.match(/[a-f\d]{2}/gi).map(value => parseInt(value, 16));
const high = Math.max(...rgb), delta = high - Math.min(...rgb);
const hue = high === rgb[0] ? (rgb[1] - rgb[2]) / delta : high === rgb[1] ? (rgb[2] - rgb[0]) / delta + 2 : (rgb[0] - rgb[1]) / delta + 4;
document.querySelector('.particle-backdrop').style.filter = 'hue-rotate(' + Math.round((delta ? hue * 60 : 0) - 275) + 'deg)';
const words = {
 en: {license:'License', projects:'Projects', docs:'Read the docs ↗', docsShort:'Docs', download:'Downloads ↗', source:'Source', profile:'Profile', allProjects:'← All projects', examples:'Explore workflows', example:'Workflow example', documentation:'Read documentation ↗', close:'Back to overview', previous:'Previous', next:'Next', copy:'Copy', copied:'✓ Copied', copyCommand:'Copy command', copyExample:'Copy example', selected:'Clipboard unavailable. Text selected — use your browser’s Copy command.', skip:'Skip to content', setup:'Get started', navigation:'Workflow navigation', primary:'Primary', links:'Project links'},
 zh: {license:'许可', projects:'全部作品', docs:'阅读文档 ↗', docsShort:'文档', download:'下载安装包 ↗', source:'源码', profile:'作者', allProjects:'← 全部作品', examples:'探索使用方式', example:'使用示例', documentation:'阅读完整文档 ↗', close:'返回概览', previous:'上一个', next:'下一个', copy:'复制', copied:'✓ 已复制', copyCommand:'复制命令', copyExample:'复制示例', selected:'无法写入剪贴板，已选中文本，请使用浏览器的复制功能。', skip:'跳转到正文', setup:'开始使用', navigation:'示例导航', primary:'主导航', links:'项目链接'}
};
const languageKey = 'product-language:' + item.repo;
let language = 'en';
try { if (localStorage.getItem(languageKey) === 'zh') language = 'zh'; } catch (error) {
 if (error.name !== 'SecurityError') throw error;
}
let setupIndex = 0;
let operationIndex = 0;
let pinned = false;
let restoreFocus = false;
let lastTrigger;
let closeTimer;
let copyTimer;
let copyVersion = 0;
let savedOverflow = '';
let savedScroll = 0;
const preview = document.querySelector('#operation-preview');
const hero = document.querySelector('[data-hero-content]');
const footer = document.querySelector('.product-footer');
const rail = document.querySelector('.operation-rail');
const operationButtons = [...rail.querySelectorAll('[data-operation]')];
const setupButtons = [...document.querySelectorAll('[data-setup]')];
const copyButtons = [...document.querySelectorAll('[data-copy]')];
const status = document.querySelector('[data-copy-status]');
const closeButton = document.querySelector('[data-close-preview]');

const resetCopy = () => {
 copyVersion++;
 clearTimeout(copyTimer);
 for (const button of copyButtons) button.querySelector('[data-copy-text]').textContent = words[language].copy;
 status.textContent = '';
};
const updateSetup = index => {
 setupIndex = index;
 const method = item.setupMethods[index];
 document.querySelector('#setup-code').textContent = method.code;
 document.querySelector('#setup-panel pre').scrollLeft = 0;
 document.querySelector('[data-setup-hint]').textContent = method.hint[language];
 for (const [i, button] of setupButtons.entries()) {
  button.textContent = item.setupMethods[i].label[language];
  button.setAttribute('aria-selected', String(i === index));
  button.tabIndex = i === index ? 0 : -1;
 }
 if (setupButtons.length) document.querySelector('#setup-panel').setAttribute('aria-labelledby', 'setup-' + method.id);
 else document.querySelector('.setup-label').textContent = method.label[language];
 resetCopy();
};
const updateOperation = index => {
 operationIndex = index;
 const operation = item.locales[language].operations[index];
 document.querySelector('.example-code pre').scrollLeft = 0;
 for (const field of document.querySelectorAll('[data-operation-field]')) field.textContent = operation[field.dataset.operationField];
 document.querySelector('.operation-counter').textContent = `${String(index + 1).padStart(2, '0')} / ${String(operationButtons.length).padStart(2, '0')}`;
 for (const [i, button] of operationButtons.entries()) {
  const title = item.locales[language].operations[i].title;
  button.setAttribute('aria-label', title);
  button.querySelector('[data-operation-name]').textContent = title;
  button.setAttribute('aria-expanded', String(!preview.hidden && i === index));
 }
 resetCopy();
};
const clearClose = () => clearTimeout(closeTimer);
const openPreview = (index, trigger, pin = false, focus = false) => {
 clearClose();
 if (preview.hidden) {
  savedOverflow = document.body.style.overflow;
  savedScroll = scrollY;
  document.body.style.overflow = 'hidden';
  document.body.dataset.previewOpen = '';
  hero.inert = true;
  footer.inert = true;
 }
 lastTrigger = trigger;
 pinned = pin || pinned;
 preview.hidden = false;
 updateOperation(index);
 preview.scrollTop = 0;
 if (focus) closeButton.focus({preventScroll: true});
};
const closePreview = (focus = false) => {
 clearClose();
 if (preview.hidden) return;
 preview.hidden = true;
 pinned = false;
 hero.inert = false;
 footer.inert = false;
 document.body.style.overflow = savedOverflow;
 delete document.body.dataset.previewOpen;
 updateOperation(operationIndex);
 window.scrollTo({top: savedScroll, behavior: 'instant'});
 if (focus && lastTrigger) {
  restoreFocus = true;
  lastTrigger.focus({preventScroll: true});
  restoreFocus = false;
 }
};
const scheduleClose = () => {
 clearClose();
 if (pinned) return;
 closeTimer = setTimeout(() => {
  if (!rail.matches(':hover') && !preview.matches(':hover') && !rail.contains(document.activeElement) && !preview.contains(document.activeElement)) closePreview();
 }, 180);
};
const setLanguage = value => {
 language = value;
 const locale = item.locales[value];
 const labels = words[value];
 document.documentElement.lang = value === 'zh' ? 'zh-CN' : 'en';
 document.title = item.name + ' — ' + locale.summary + ' | fzf';
 for (const field of document.querySelectorAll('[data-field]')) field.textContent = locale[field.dataset.field];
 for (const feature of document.querySelectorAll('[data-feature]')) feature.textContent = locale.features[Number(feature.dataset.feature)];
 for (const node of document.querySelectorAll('[data-label]')) node.textContent = labels[node.dataset.label];
 for (const node of document.querySelectorAll('[data-label-aria]')) node.setAttribute('aria-label', labels[node.dataset.labelAria]);
 for (const meta of document.querySelectorAll('meta[name=description], meta[property="og:description"], meta[name="twitter:description"]')) meta.content = locale.description;
 for (const meta of document.querySelectorAll('meta[property="og:title"], meta[name="twitter:title"]')) meta.content = document.title;
 document.querySelector('meta[property="og:locale"]').content = value === 'zh' ? 'zh_CN' : 'en_US';
 document.querySelector('.skip-link').textContent = labels.skip;
 document.querySelector('.product-brand').setAttribute('aria-label', item.name + (value === 'zh' ? ' 首页' : ' home'));
 document.querySelector('.product-header nav').setAttribute('aria-label', labels.primary);
 document.querySelector('.product-footer nav').setAttribute('aria-label', labels.links);
 document.querySelector('.product-setup').setAttribute('aria-label', labels.setup);
 document.querySelector('[role=tablist]')?.setAttribute('aria-label', labels.setup);
 document.querySelector('.operation-pagination').setAttribute('aria-label', labels.navigation);
 rail.setAttribute('aria-label', labels.examples);
 document.querySelector('#setup-panel pre').setAttribute('aria-label', labels.copyCommand);
 document.querySelector('.example-code pre').setAttribute('aria-label', labels.example);
 for (const button of copyButtons) button.setAttribute('aria-label', labels[button.dataset.copy === 'setup' ? 'copyCommand' : 'copyExample']);
 const toggle = document.querySelector('#language-toggle');
 toggle.lang = value === 'zh' ? 'en' : 'zh-CN';
 toggle.textContent = value === 'zh' ? 'EN' : '中文';
 toggle.setAttribute('aria-label', value === 'zh' ? 'Switch to English' : '切换到中文');
 try { localStorage.setItem(languageKey, value); } catch (error) {
  if (error.name !== 'SecurityError' && error.name !== 'QuotaExceededError') throw error;
 }
 updateSetup(setupIndex);
 updateOperation(operationIndex);
};

document.querySelector('#language-toggle').addEventListener('click', () => setLanguage(language === 'zh' ? 'en' : 'zh'));
for (const [index, button] of setupButtons.entries()) {
 button.addEventListener('click', () => updateSetup(index));
 button.addEventListener('keydown', event => {
  let next;
  if (event.key === 'ArrowRight') next = (index + 1) % setupButtons.length;
  else if (event.key === 'ArrowLeft') next = (index + setupButtons.length - 1) % setupButtons.length;
  else if (event.key === 'Home') next = 0;
  else if (event.key === 'End') next = setupButtons.length - 1;
  else return;
  event.preventDefault();
  updateSetup(next);
  setupButtons[next].focus();
 });
}
for (const button of copyButtons) button.addEventListener('click', async () => {
 resetCopy();
 const version = copyVersion;
 const code = document.querySelector(button.dataset.copy === 'setup' ? '#setup-code' : '#operation-code');
 const text = code.textContent;
 try {
  await navigator.clipboard.writeText(text);
  if (version !== copyVersion) return;
  button.querySelector('[data-copy-text]').textContent = words[language].copied;
  status.textContent = words[language].copied;
 } catch {
  if (version !== copyVersion) return;
  window.getSelection().selectAllChildren(code);
  status.textContent = words[language].selected;
 }
 copyTimer = setTimeout(resetCopy, 2400);
});
for (const [index, button] of operationButtons.entries()) {
 button.addEventListener('pointerenter', event => {
  if (event.pointerType === 'mouse' && matchMedia('(min-width:1024px)').matches) openPreview(index, button);
 });
 button.addEventListener('focus', () => { if (!restoreFocus && button.matches(':focus-visible')) openPreview(index, button); });
 button.addEventListener('click', event => openPreview(index, button, true, event.detail === 0));
 button.addEventListener('keydown', event => {
  let next;
  if (event.key === 'ArrowDown' || event.key === 'ArrowRight') next = (index + 1) % operationButtons.length;
  else if (event.key === 'ArrowUp' || event.key === 'ArrowLeft') next = (index + operationButtons.length - 1) % operationButtons.length;
  else if (event.key === 'Home') next = 0;
  else if (event.key === 'End') next = operationButtons.length - 1;
  else return;
  event.preventDefault();
  operationButtons[next].focus({preventScroll: true});
 });
}
rail.addEventListener('pointerleave', scheduleClose);
rail.addEventListener('pointerenter', clearClose);
preview.addEventListener('pointerleave', scheduleClose);
preview.addEventListener('pointerenter', clearClose);
document.addEventListener('focusout', event => {
 if (!rail.contains(event.relatedTarget) && !preview.contains(event.relatedTarget)) scheduleClose();
});
closeButton.addEventListener('click', () => closePreview(true));
document.addEventListener('keydown', event => {
 if (event.key === 'Escape' && !preview.hidden) { event.preventDefault(); closePreview(true); }
});
for (const button of document.querySelectorAll('[data-operation-step]')) button.addEventListener('click', () => {
 updateOperation((operationIndex + Number(button.dataset.operationStep) + operationButtons.length) % operationButtons.length);
 preview.scrollTop = 0;
});
let touchStart;
preview.addEventListener('touchstart', event => {
 if (event.target.closest('pre, button, a')) { touchStart = undefined; return; }
 const touch = event.changedTouches[0];
 touchStart = {x: touch.clientX, y: touch.clientY};
}, {passive: true});
preview.addEventListener('touchend', event => {
 if (!touchStart) return;
 const touch = event.changedTouches[0];
 const dx = touch.clientX - touchStart.x;
 const dy = touch.clientY - touchStart.y;
 if (Math.abs(dx) > 60 && Math.abs(dx) > Math.abs(dy) * 1.5) {
  updateOperation((operationIndex + (dx < 0 ? 1 : operationButtons.length - 1)) % operationButtons.length);
  preview.scrollTop = 0;
 }
 touchStart = undefined;
}, {passive: true});
setLanguage(language);
