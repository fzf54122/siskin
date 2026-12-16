const item = JSON.parse(document.querySelector('#product-data').textContent);
const rgb = item.color.match(/[a-f\d]{2}/gi).map(value=>parseInt(value,16)/255);
const high=Math.max(...rgb),low=Math.min(...rgb),delta=high-low;
const hue=delta===0?0:((high===rgb[0]?(rgb[1]-rgb[2])/delta:high===rgb[1]?(rgb[2]-rgb[0])/delta+2:(rgb[0]-rgb[1])/delta+4)*60+360)%360;
// Preserve the captured geometry, animation, white sparks and noise; tint only its chromatic palette.
const particleFilter = 'hue-rotate('+Math.round(hue-275)+'deg)';
const mt=[56,189,248],ht=[192,132,252],ft=[70,15,85],Mt=[250,250,252],vt=[9,9,11],tt=Math.PI*2,pt=3e4;function xt(n){const e=n*Math.PI/180,o=Math.cos(e),i=Math.sin(e),s=[[.213+o*.787-i*.213,.715-o*.715-i*.715,.072-o*.072+i*.928],[.213-o*.213+i*.143,.715+o*.285+i*.14,.072-o*.072-i*.283],[.213-o*.213-i*.787,.715-o*.715+i*.715,.072+o*.928+i*.072]],t=(a,x)=>Math.min(255,Math.max(0,a[0]*x[0]+a[1]*x[1]+a[2]*x[2])),d=a=>[t(s[0],a),t(s[1],a),t(s[2],a)];return{sky:d(mt),violet:d(ht),plum:d(ft),silver:d(Mt),black:d(vt)}}function st(n){let e=n>>>0;return e=Math.imul(e^e>>>16,2146121005),e=Math.imul(e^e>>>15,2221713035),(e^e>>>16)>>>0}function S(n){return(st(n)>>>8)/16777216}function yt(n,e){const o=Math.min(2,Math.max(.5,Math.sqrt(n*e/2073600))),i=-724*o+(n-1920*o)*.4,s=2e3*o,t=2500*o,d=i+Math.sqrt(t*t-s*s),a=n-i,x=t>a?s-Math.sqrt(t*t-a*a):1/0,h=Math.min(d,n*.405),k=Math.min(x,e*.585),C=n-h,F=k,P=Math.hypot(C,F),g=P*.062,E=P*P/(8*g)+g*.5,r=(h+n)*.5-F/P*(E-g),$=k*.5+C/P*(E-g);let I=1/0,R=-1/0;for(let q=0;q<=32;q++){const f=q/32;for(const[T,b]of[[n*f,0],[n*f,e],[0,e*f],[n,e*f]]){const c=Math.atan2(b-$,T-r);c<I&&(I=c),c>R&&(R=c)}}return{scale:o,centerX:r,centerY:$,radius:E,thetaMin:I-.04,thetaMax:R+.04}}function wt(n,e,o,i=0){n.width=e,n.height=o;const s=xt(i),{scale:t,centerX:d,centerY:a,radius:x,thetaMin:h,thetaMax:k}=yt(e,o),C=tt*2.2/(k-h),F=500*t,P=Math.min(pt,Math.round(.1*.25*(k-h)*(x-F/2)*F*.25)),g=n.getContext("2d");if(!g)return;const E=g.createImageData(e,o),r=E.data,$=e/2,I=o/2,R=1600*t,q=(l,y)=>{const u=Math.hypot(l-$,y-I)/R,m=1-u*u*u;return m>.2?m:.2},f=Math.ceil(e/2),T=Math.ceil(o/2),b=new Float32Array(f*T*3),c=new Uint8Array(f*T),L=14*t,Y=120*t,z=600*t,D=10*t,V=30*t,at=5*t;for(let l=0;l<T;l++){const y=l*2,u=y-a;for(let m=0;m<f;m++){const M=m*2,v=M-d,p=Math.hypot(v,u)-x;if(p<0)continue;const U=q(M+1,y+1);let w=null,B=U;if(p<at)B*=1+.16*Math.sin(Math.atan2(u,v)*C),w=s.sky;else{const A=Math.exp(-p/L),H=Math.exp(-p/Y)*Math.min(1,p/D)*.85,W=Math.exp(-p/z)*Math.min(1,p/V)*.7,X=Math.min(1,A+H+W);if(X>.003){const O=S(l*f+m^539363090);O<A?(B*=1+.16*Math.sin(Math.atan2(u,v)*C),w=s.sky):O<A+H?w=s.violet:O<X&&(w=s.plum)}}if(w){const A=l*f+m;c[A]=1,b[A*3]=w[0]*B,b[A*3+1]=w[1]*B,b[A*3+2]=w[2]*B}}}let J=0,_=0;for(let l=0;l<o;l++){const y=(l>>1)*f;for(let u=0;u<e;u++,J++,_+=4){const m=(S(J^2654435769)-.5)*24,M=y+(u>>1);let v,p,U;if(c[M])v=b[M*3],p=b[M*3+1],U=b[M*3+2];else{const w=q(u+.5,l+.5);v=s.black[0]*w,p=s.black[1]*w,U=s.black[2]*w}r[_]=v+m,r[_+1]=p+m,r[_+2]=U+m,r[_+3]=255}}for(let l=0;l<P;l++){const y=st(l^2769414579),u=h+(k-h)*S(y),m=F*(1-Math.cbrt(S(y^1675113877))),M=Math.max(m,14*t),v=S(y^3266489909)*M,p=x-v,U=.004+S(y^668265263)*.011,w=S(y^374761393)*tt,B=-(.06*t)/U*(Math.cos(w)/Math.max(p,1)),A=u+B,H=d+p*Math.cos(A),W=a+p*Math.sin(A),X=Math.max(0,Math.min(v/3,(M-v)/(M*.25)));if(X<=0)continue;const O=q(H,W),Q=Math.ceil(H-1.5),Z=Math.ceil(W-1.5);for(let K=Z;K<Z+2;K++)if(!(K<0||K>=o))for(let N=Q;N<Q+2;N++){if(N<0||N>=e)continue;const j=(K*e+N)*4;r[j]+=(s.silver[0]*O-r[j])*X,r[j+1]+=(s.silver[1]*O-r[j+1])*X,r[j+2]+=(s.silver[2]*O-r[j+2])*X}}_=0;for(let l=0;l<o;l++){const y=(l&511)*512;for(let u=0;u<e;u++,_+=4){const m=S(y+(u&511)^3266489909);if(m<.045){const M=m<.023?0:255,v=10/255;r[_]+=(M-r[_])*v,r[_+1]+=(M-r[_+1])*v,r[_+2]+=(M-r[_+2])*v}}}g.putImageData(E,0,0)}
const canvases = [...document.querySelectorAll('canvas')];
const fallback = canvases[0];
if (fallback) {
  fallback.parentElement.style.filter=particleFilter;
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
const words = {
 zh:{docs:'文档',skip:'跳转到正文',setup:'安装',instructions:'使用说明',copy:'复制',copied:'✓ 已复制',license:'许可',profile:'作者',sourceAria:'源码'},
en:{docs:'Docs',skip:'Skip to content',setup:'Setup',instructions:'Instructions',copy:'Copy',copied:'✓ Copied',license:'License',profile:'Profile',sourceAria:'Source',example:'Usage example · not live output',documentation:'Read documentation ↗',close:'Close ×'}
};
let previewWasOpen=false,previewPinned=false,suppressFocus=false,activeOperation=0,lastTrigger=null,touchStartX=0,previewCloseTimer;
let language = localStorage.getItem('product-language:'+item.repo) === 'zh' ? 'zh' : 'en';
const setLanguage = value => {
 language=value;const locale=item.locales[value],labels=words[value];
 document.documentElement.lang=value==='zh'?'zh-CN':'en';
 document.title=item.name+' — '+locale.summary+' | fzf';
 for(const field of document.querySelectorAll('[data-field]'))field.textContent=locale[field.dataset.field];
 for(const fact of document.querySelectorAll('[data-feature]'))fact.textContent=locale.features[Number(fact.dataset.feature)];
 for(const node of document.querySelectorAll('[data-label]')){
  const key=node.dataset.label;
  if(key==='sourceAria')node.setAttribute('aria-label',labels[key]);
  else node.textContent=labels[key==='setup'&&!item.command?'instructions':key];
 }
 for(const meta of document.querySelectorAll('meta[name=description],meta[property="og:description"],meta[name="twitter:description"]'))meta.content=locale.description;
 for(const meta of document.querySelectorAll('meta[property="og:title"],meta[name="twitter:title"]'))meta.content=document.title;
 document.querySelector('[aria-label="Install method"]')?.setAttribute('aria-label',value==='zh'?'安装方式':'Setup method');
 const control=document.querySelector('[data-copy]');
 control?.setAttribute('aria-label',item.command?(value==='zh'?'复制安装命令':'Copy setup command'):(value==='zh'?'打开使用说明':'Open setup instructions'));
 document.querySelector('.skip-link')?.setAttribute('aria-label',labels.skip);
 const home=document.querySelector('header a');home?.setAttribute('aria-label',item.name+(value==='zh'?' 首页':' home'));
 document.querySelector('[role=tablist]')?.setAttribute('aria-label',value==='zh'?'安装方式':'Setup method');
 const toggle=document.querySelector('#language-toggle');toggle.textContent=value==='zh'?'EN':'中文';toggle.setAttribute('aria-label',value==='zh'?'Switch to English':'切换到中文');
 localStorage.setItem('product-language:'+item.repo,value);
 if(previewWasOpen){labelOperation(activeOperation);updateRail();}
};
document.querySelector('#language-toggle').addEventListener('click',()=>setLanguage(language==='zh'?'en':'zh'));
document.querySelector('[data-copy]')?.addEventListener('click',async()=>{
 if(!item.command){window.open(item.docs,'_blank','noopener,noreferrer');return;}
 try{await navigator.clipboard.writeText(item.command);document.querySelector('[data-label=copy]').textContent=words[language].copied;}
 catch{document.querySelector('code').focus();}
});
setLanguage(language);

const preview=document.querySelector('#operation-preview');
const operationButtons=[...document.querySelectorAll('[data-operation]')];
const operationLabels={zh:{example:'使用示例 · 非实时演示',documentation:'阅读文档 ↗',close:'关闭 ×'},en:{example:'Usage example · not live output',documentation:'Read documentation ↗',close:'Close ×'}};
const labelOperation=index=>{const op=item.locales[language].operations[index];if(!op)return;activeOperation=index;for(const key of ['title','body','code','note'])document.querySelector('[data-operation-field='+key+']').textContent=op[key];for(const label of document.querySelectorAll('[data-operation-label]'))label.textContent=operationLabels[language][label.dataset.operationLabel];};
const updateRail=()=>operationButtons.forEach(button=>{const selected=Number(button.dataset.operation)===activeOperation;button.setAttribute('aria-pressed',String(previewWasOpen&&selected));button.setAttribute('aria-expanded',String(previewWasOpen&&selected));button.setAttribute('aria-label',item.locales[language].operations[Number(button.dataset.operation)].title);const number=button.querySelector('span');if(number)number.textContent=previewWasOpen&&selected?'▸':String(Number(button.dataset.operation)+1).padStart(2,'0');});
const closePreview=({restore=true}={})=>{clearTimeout(previewCloseTimer);previewWasOpen=false;previewPinned=false;preview.hidden=true;preview.setAttribute('aria-hidden','true');for(const rail of document.querySelectorAll('.mobile-rail'))rail.classList.remove('hidden');updateRail();if(restore&&lastTrigger?.isConnected){suppressFocus=true;lastTrigger.focus({preventScroll:true});suppressFocus=false;}};
const openPreview=(index,trigger,pinned=false)=>{clearTimeout(previewCloseTimer);const op=item.locales[language].operations[index];if(!op)return;lastTrigger=trigger;previewWasOpen=true;previewPinned=pinned;labelOperation(index);preview.hidden=false;preview.removeAttribute('aria-hidden');if(pinned&&matchMedia('(max-width: 1023px)').matches)document.querySelector('.mobile-rail')?.classList.add('hidden');updateRail();if(pinned)document.querySelector('#operation-title').focus({preventScroll:true});};
operationButtons.forEach(button=>{const index=Number(button.dataset.operation);button.addEventListener('mouseenter',()=>{if(matchMedia('(min-width:1024px)').matches){previewPinned=false;openPreview(index,button,false);}});button.addEventListener('focus',()=>{if(!suppressFocus&&matchMedia('(min-width:1024px)').matches)openPreview(index,button,false);});button.addEventListener('click',()=>openPreview(index,button,true));});
for(const close of document.querySelectorAll('[data-close-preview]'))close.addEventListener('click',()=>closePreview());
const cancelPreviewClose=()=>{clearTimeout(previewCloseTimer);previewCloseTimer=undefined;};
const schedulePreviewClose=()=>{cancelPreviewClose();if(!previewPinned)previewCloseTimer=setTimeout(()=>{previewCloseTimer=undefined;if(!document.querySelector('.desktop-rail:hover, #operation-preview article:hover, .preview-close:hover'))closePreview({restore:false});},300);};
for(const rail of document.querySelectorAll('.desktop-rail')){
 rail.addEventListener('pointerleave',schedulePreviewClose);
 rail.addEventListener('pointerenter',cancelPreviewClose);
}
document.addEventListener('pointermove',event=>{if(!previewWasOpen||previewPinned)return;if(event.target.closest('.desktop-rail, #operation-preview article, .preview-close'))cancelPreviewClose();else if(!previewCloseTimer) schedulePreviewClose();},{passive:true});
document.addEventListener('click',event=>{if(previewWasOpen&&!event.target.closest('.operation-rail, #operation-preview article, .preview-close'))closePreview({restore:false});});
preview.addEventListener('pointerenter',cancelPreviewClose);
preview.addEventListener('pointerleave',schedulePreviewClose);
preview.addEventListener('click',event=>{if(event.target===preview&&!previewPinned)closePreview({restore:false});});
document.addEventListener('focusout',event=>{if(previewWasOpen&&!previewPinned&&!event.relatedTarget?.closest('.desktop-rail, #operation-preview'))schedulePreviewClose();});
document.addEventListener('keydown',event=>{if(event.key==='Escape'&&previewWasOpen){event.preventDefault();closePreview();}});
preview.addEventListener('touchstart',event=>touchStartX=event.changedTouches[0].clientX,{passive:true});preview.addEventListener('touchend',event=>{const delta=event.changedTouches[0].clientX-touchStartX;if(Math.abs(delta)<48)return;const n=item.locales[language].operations.length;labelOperation((activeOperation+(delta<0?1:n-1))%n);updateRail();},{passive:true});
setLanguage(language);
