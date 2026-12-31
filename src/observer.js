(function installObserver() {
  if (window.top !== window) return;
  // CDP runs new-document scripts before the parser creates <body>.
  if (!document.body) {
    if (!window.__codexObserverWaiting) {
      window.__codexObserverWaiting = true;
      document.addEventListener('DOMContentLoaded', () => {
        window.__codexObserverWaiting = false;
        if (!window.__codexObserverInstalled && document.body) installObserver();
      }, {once:true});
    }
    return;
  }
  const BINDING_NAME = "__codexObserverBinding";
  const GPT_ICON='data:image/png;base64,iVBORw0KGgoAAAANSUhEUgAAAEAAAABACAYAAACqaXHeAAAAAXNSR0IArs4c6QAAAARnQU1BAACxjwv8YQUAAAAJcEhZcwAADsMAAA7DAcdvqGQAAAi4SURBVHhe3Zt70HX1FMej3hRFrimX6YIyKCNRyKCLBpP+SKIUklSGSs1UGApRumeS2zByHSqjcStGQ0WN0KSYcZmacb/k1s31Y77Pu/ZjPd+z9uWcfY55H5+Zd96ZZ6/f75yz9v6t33et9dvrrbdggHsDjwKeBuwBPB14hNv9XwE8DjgF+BbwT2r+CHwOeJmc5HOsSoCnAp8H/u2/todfA0cBa3zOVQFwL+DdwL/8l03Jj+VEn3+dBtgc+K7/kuAfwDeBDwPvBN4InBNPyZ/cOLgLOCTmfhjwEuBE4EzgvcCpwBHALsA9/fv8TwG2AG72XwDcFGv7/j6mAVgfeB7wVR8c3Op/KPgN8CEFVp9/4QAbATfYF7odeOW0dwbYN37MGC4DdvC5FwZwvn2BnwFPcLs+9JQA58VyGYt2nOP8M+YO8EyL9L/XXu92XcQS0FrW2Ao9Ee8HXhEaYof4X0/LG4ArgL/7oODjwMb+mXMD+Fr6MDniOW7TBfDsYvk0/BI4XDuLj3OAzYCTY+k5nwHu4WNGA+zqH+Q2bQBbA5+18Q2K/orwm/i4PoAtgSt9QuAdbjua2I4yj3UbB7gP8Pb4kRVyyjY+bhqADYGP+sTaadx2FMCP0uQ3+PWMHkHgIODnaUzm+1oOPm5WIq5cbp/x09EKMyZWIvMRm7z1EQN2Bq4x+4bfxjpf38eNBXhg4fBXud0g4g4e2CFKDvIxAji2RRYrap+l4OVjKiKp0v4u1XgJ8Bi3qQjnZq53m16ArTruYMPuxTg9LXe4IfAFYDu3rwhtcG6hDf4GnA5s6mMyEQ/8pj3a7VoBdovHtI8nFWM3MZu/Ai9wu4pwnu7e72wOR1vlwV3bXOQcmde4TQnwjJZo/cNCtw9xwMVuUxHi6ns2tg/VG57scwlgL7O90G0m0BorlJmc8Xrpe+Atdm2IAz7mNhngkcCnbUyD4ogyyX1C3VV1Btl8EHiIzSttkLk8X58gHr/rbJCWwU7JZm4OkFSN+ap4IZRGL392jJEI8+/YoEB5dLPlARtYNeq6PNcEwOuSsfgL8HizmYsDgP2LINVwC/DitvUdT+IhEQcqlIrvGbaKPw3X+lzLROHyD8lY7F/YjXIAsGOLZG3QFx6U28fnSDpX8Upo28xb8Zd8jmWAw5KhuMJtxKwOAB4Q21pbgTSjdS5Ju7nPXaEKc9hX8SFzgY9dJqJpZme3ETM64CfAbfa3hqviX4XW9DFDZWxkmJLWbdTbIHBfuzOt+n5GB1RIn+8XSlP/XhR/q9D2u7d/TkXSEZWGuboUUFGXy5zuNg1zcIB6AcdVuX5UlnVNNhUqpA5Sc1En+IBPEHWMDdz4tWa03wqDxAgHSNK+B3iQ2zuyCVuXwUJS+LTyThZEHuNVozPcSBWVzG4rDBIzOuAHwPZu14fqDDG2QlugtsJyq8zElpoDpHaGXbOBsrPMCvGRmdEBEzpgKKH+urh2SCNFd93GXZMvqoeXaa3vrQMOqJaF7q7qFFv4+IZQnR5k12aywKvtwhE+QUPhgAMLm0U6YKdIqyukXI/2ORpUFDH7TzYXVGrOXOSDG4A3m610/Ek5qi/YAUsF09i5cmkuM6FgRewyuR0nh63RBRUPsmbWNjSxTQnl9ckuI7GzT9gs3AFxbU1Unv5sNiujfKKYb20wBD5lFw71wQ3RlGjL4L6s/Nz+thAHJJvnm81ZbtMQLfjMYc0FFTwzChitnZXQ359o0d8eqBbtgG3MpssBu5vtKfmi5wOnrRhdENWj622csy45QEG0to1gmNNH3d0yoGQiP1eEbevu3jijENq+EEJjHaBaZ+ZkN3DBIBn50hVGLQD3i/EuPZt51E0eKoVlW80z1gEqxGSOcgOVkXLjs0Fd2qG1/O069uoxyZAY6wC/wc91GxltGqmjM1U3p2evXkqHw07psFJjV2oVYx2Ql5SC9cR8S6h4kAydwf280BjaNtvOA3UVRFSik77ITHzhoQ6IE2yZq9xmGeB9ZlyhltWgjm7064aWxBSIVeJ68Dx3AeArZrd0EKskBE3GO64NU/X0Y9vMqtNR42W5Ej0vBxTBT52njdxumUgzG+6Ov+0d5amKX3Tl57HOlZer5F2hR33fYtxoB8ihofszR2abCaz5oGCxdOor9LcKlW2RWo77b7Fh7RiJDzU5KvTFTqh2BTHWAcATi/rgt3tPscUBpMyKEnWsT8WJak1LQKkUrnaW2lpVm7xpebXm8GJWB4Q4k+6/067JGf2HuYogWDYrwsNdjY4KtdzLsrsTzY3MEAfoaZP6dJTA7eLjS+L4WuZUt8lEWbttfTfo1IaKlGWccCL19tNflQO2NZuKXw3+8SLUXEaCpnPdRNlJBRNPlfUYvk0HpXxMRYeS1LwTIiyO4nTxjZneTygOQE+UvyqAh8f61hNxkU6auE1F1PK1fqscQDHjGB8jItZU6OSqtr9BT9wEsa35hBOP4Fh6ujmiM2bESfKMnK82WecT20tEUs/1v1g9hrMCPKujnydtoYJt5w+xc0w3+/VRFJUiceFEe2lKInJ3nRjVocremBEnT/M221oPnBmdBUwf0PB14KFu24eWUE9PX07Z2se1EXoj8xS3GU3IWB08dqTp1VTprRNErq913naqQwenB2WYDVHdyXe/+wzQGGKLc1XWoIallOPxwAvjHI/0t16P08sT6tK2BTgdyJLmmCquxKOf55T6LMXaXImKTSV/p0X5hV6SaH2lpo1wrl6uypztdgsjXlxQLWAMKqBOZH9dxHZ5aJFOa6cqk6mFElVkPd5656+PthNhyv9VOmtdAnG+SKdCq5ezVOIadJZoYYReULlJQU4R/oJ4p0Bp7gF69S3sXt4R/dXe0lOlqtGbgHdFx1e1ybYl9x1lpf591mnCUb5+p0UO0TuIG/r8q4Ioqhw5cOlktOVd2nWAY1URhzOVHl9cHNJs0G6hZfDWWbpLq4rIIqUhJL8VYCWXWxu08+I/kDhCmJALwtsAAAAASUVORK5CYII=';
  const TAG = "codex-observer-dragon-v10";

  try {
    if (typeof window.__codexObserverCleanup === "function") {
      window.__codexObserverCleanup();
    }
  } catch (_) {}

  window.__codexObserverCallbacks = new Map();
  window.__codexObserverSeq = Number.isFinite(window.__codexObserverSeq)
    ? window.__codexObserverSeq
    : 0;
  window.__codexObserverLastOk = Date.now();

  window.__codexObserverResolve = (id, data) => {
    const cb = window.__codexObserverCallbacks.get(id);
    if (!cb) return;
    window.__codexObserverCallbacks.delete(id);
    window.__codexObserverLastOk = Date.now();
    cb(data);
  };

  function readStats(threadId) {
    return new Promise((resolve) => {
      const bind = window[BINDING_NAME];
      if (typeof bind !== "function") {
        resolve(null);
        return;
      }
      const id = String(++window.__codexObserverSeq);
      const timer = setTimeout(() => {
        if (window.__codexObserverCallbacks.has(id)) {
          window.__codexObserverCallbacks.delete(id);
          resolve(null);
        }
      }, 10000);
      window.__codexObserverCallbacks.set(id, (data) => {
        clearTimeout(timer);
        resolve(data || null);
      });
      try {
        bind(JSON.stringify({ id, threadId: threadId || "" }));
      } catch (_) {
        clearTimeout(timer);
        window.__codexObserverCallbacks.delete(id);
        resolve(null);
      }
    });
  }

  if (!customElements.get(TAG)) {
    class CodexObserver extends HTMLElement {
      constructor() {
        super();
        this.attachShadow({ mode: "open" }).innerHTML = `
          <style>
            :host {
              display: block;
              width: 100%;
              min-width: 0;
              flex: none;
              grid-column: 1 / -1;
              color: inherit;
              font-family: ui-sans-serif, -apple-system, BlinkMacSystemFont, "Segoe UI", "PingFang SC", "Microsoft YaHei", sans-serif;
              container-type: inline-size;
              user-select: none;
              -webkit-user-select: none;
            }
            details {
              font-size: 12px;
              font-variant-numeric: tabular-nums;
            }
            summary {
              display: flex;
              justify-content: center;
              align-items: center;
              gap: 8px;
              flex-wrap: wrap;
              list-style: none;
              cursor: pointer;
              padding: 7px 0 4px;
              color: color-mix(in srgb, currentColor 68%, transparent);
              line-height: 17px;
              transition: color 0.15s ease;
            }
            #compact-count:not([hidden]){display:inline-flex;align-items:center;padding:0 .4em;border-radius:5px;font-size:.92em;font-weight:600;line-height:1.4;white-space:nowrap;color:light-dark(#a95308,#f6ad48);color-scheme:light dark;background:rgba(227,139,31,.16)}
            #compact-count[hidden]{display:none}
            summary::-webkit-details-marker {
              display: none;
            }
            summary:hover {
              color: inherit;
            }
            span {
              display: inline-flex;
              gap: 5px;
              align-items: center;
              white-space: nowrap;
            }
            svg {
              width: 14px;
              height: 14px;
              fill: none;
              stroke: currentColor;
              stroke-width: 1.45;
              stroke-linecap: round;
              stroke-linejoin: round;
              opacity: 0.8;
              flex: none;
            }
            i {
              font-style: normal;
            }
            em {
              opacity: 0.5;
              font-style: normal;
            }
            strong {
              font-weight: 500;
              display: inline-flex;
              align-items: center;
              gap: 5px;
              color: #10ad84;
            }
            u {
              width: 12px;
              height: 12px;
              border-radius: 50%;
              background: conic-gradient(currentColor var(--p, 0%), #8883 0);
              -webkit-mask: radial-gradient(closest-side, transparent 63%, black 70%);
              mask: radial-gradient(closest-side, transparent 63%, black 70%);
              display: inline-block;
            }
            article {
              display: flex;
              justify-content: center;
              gap: 6px 20px;
              flex-wrap: wrap;
              padding: 4px 0 8px;
              color: color-mix(in srgb, currentColor 64%, transparent);
              font-size: 11.5px;
            }
            @container (max-width: 480px) {
              summary {
                gap: 5px;
                font-size: 11px;
              }
              .dot-speed {
                display: none;
              }
            }
          </style>
          <details>
            <summary title="点击打开上下文观察窗">
              <span>
                <svg viewBox="0 0 18 18"><path d="M2 14a8 8 0 1 1 14 0M9 10l4-4"/><circle cx="9" cy="10" r="1"/></svg>
                <i id="steps" title="任务轮次与累计用量增长步数"></i>
              </span>
              <em class="dot-speed">·</em>
              <span class="speed" title="整轮平均输出速度，包含工具等待">
                <i id="speed"></i>
              </span>
              <span>
                <svg viewBox="0 0 18 18"><ellipse cx="9" cy="4" rx="6" ry="2.4"/><path d="M3 4v10c0 3 12 3 12 0V4M3 9c0 3 12 3 12 0"/></svg>
                <i id="total"></i>
              </span>
              <em>·</em>
              <span id="cache" title="会话累计缓存输入占比"></span>
              <strong id="ring-wrap" title="上下文占用估算">
                <u id="ring"></u>
                <i id="ratio"></i><i id="compact-count" title="当前会话压缩次数，不含开头继承的摘要" hidden></i>
              </strong>
              <span id="shortquota"></span>
            </summary>
            <article>
              <span id="ctx"></span>
              <span id="five"></span>
              <span id="week"></span>
            </article>
          </details>
        `;
        const root=this.shadowRoot;
        const modal=document.createElement("dialog");
        modal.setAttribute("aria-label","上下文观察窗");
        modal.innerHTML=`<style>
dialog{--bg:#141416;--card:#1a1a1d;--line:#ffffff12;--dim:#929299;--green:#50ba89;--mono:Consolas,"Microsoft YaHei UI",monospace;--track:#ffffff18;--sub:#222225;box-sizing:border-box;color-scheme:dark;background:var(--bg);color:#f5f5f7;border:1px solid var(--line);border-radius:14px;width:min(912px,94vw);height:min(944px,86dvh);max-width:none;max-height:none;overflow:hidden;margin:auto;padding:0;box-shadow:0 13px 72px #0006;text-align:left;font:13px/1.4 "Segoe UI","Microsoft YaHei UI",sans-serif;user-select:text;-webkit-user-select:text}
dialog[open]{display:flex;flex-direction:column}dialog::backdrop{background:#0009}
dialog *{box-sizing:border-box}
header,.line,.controls,.head,footer,.buttons,.settings{display:flex;align-items:center;gap:8px}
header{min-height:63px;border-bottom:1px solid var(--line);padding:13px 19px;gap:12px;flex:none}
header b,.head b{display:flex;align-items:center;gap:7px;font-weight:700;white-space:nowrap}
header b{font-size:16px}dialog svg{stroke:currentColor;stroke-width:1.6;stroke-linejoin:round;stroke-linecap:round;fill:none;width:15px;height:15px;flex:none;opacity:.78}
dialog select,dialog button{font:inherit;color:inherit;border-radius:7px;background:var(--sub);border:1px solid var(--line);cursor:pointer;padding:4px 9px;height:28px;min-width:34px}
dialog select{font-size:14px;width:408px;max-width:60%;min-width:0;height:34px;padding:0 13px;background:#1d1d20;text-overflow:ellipsis}
dialog button:hover{background:#343438}dialog button.chosen{background:#fff;color:#101012;font-weight:700}
header button{margin-left:auto;border:0;background:none;color:#818187;font-size:19px;line-height:16px;padding:0;min-width:19px}
main{overflow:auto;overscroll-behavior:contain;scrollbar-width:thin;scrollbar-color:#474749 transparent;flex:1;min-height:0;padding:17px 19px 19px;scrollbar-gutter:stable}
.controls,.card{border:1px solid var(--line);border-radius:11px;background:var(--card);padding:14px 15px;min-width:0}
.controls{padding:10px 14px;flex-wrap:wrap;font-size:14px;margin-bottom:12px}
.controls output,small,.line code,.head code{color:var(--dim);font:12px/1.45 var(--mono)}
.buttons{margin-left:auto;gap:5px;font-size:13px;flex-wrap:wrap}
section{display:grid;gap:12px;grid-template-columns:minmax(0,1fr)}
.metrics,.dual{display:grid;grid-template-columns:repeat(4,minmax(0,1fr));gap:10px}
.metrics .card{min-height:100px;color:var(--dim);font-size:14px}
.metrics b{display:block;color:#fff;font:700 17px/1.48 var(--mono);margin-top:4px;white-space:pre-line}
.metrics .card:nth-child(2) b{color:var(--green)}.metrics .card:nth-child(3) b{color:#6ba6ff}
.head,.line,footer{justify-content:space-between}
.head{margin-bottom:10px;font-size:14px}
.head code,.line code{font-size:13px;text-align:right;flex:none}
.line{min-height:28px;overflow-wrap:anywhere}.line>div,.head b{min-width:0;overflow-wrap:anywhere}.head code,.line code{max-width:100%;overflow-wrap:anywhere}.metrics b{overflow-wrap:anywhere}.head{flex-wrap:wrap}
.line code{color:#ebebed}.meter .line{min-height:20px}
.meter code{color:var(--dim)}
.track{height:5px;border-radius:5px;background:var(--track);overflow:hidden;margin-top:4px}
.track div{height:100%;background:#bababc;border-radius:5px}
.meter{margin-bottom:8px}
.dual{grid-template-columns:repeat(2,minmax(0,1fr))}.dual{gap:12px}
.quota .track div{background:var(--green)}.quota code{color:var(--green)}
.quota small{display:block;text-align:right;font-size:11px;min-height:16px;margin-top:2px}
.quota .meter:last-child{margin-bottom:0}
.dual>.card{min-height:169px}
.settings{margin-top:11px;font-size:11px;flex-wrap:wrap;color:#bdbdc2}.settings button{margin-left:auto}
footer{padding-top:13px;font-size:12px;flex-wrap:wrap;color:#bcbcc1}
footer code{font:12px var(--mono)}
.history{max-height:216px;overflow:auto}
[hidden]{display:none!important}
summary.tiny>*{display:none!important}summary.tiny:after{content:"◉ Observer";font-size:8px}
@media(max-width:784px){.metrics{grid-template-columns:repeat(2,minmax(0,1fr))}.buttons{margin-left:0}.dual{grid-template-columns:1fr}.dual>.card{min-height:0}}
@media(max-width:528px){header{padding:8px 11px;flex-wrap:wrap;gap:6px}header b{font-size:14px}header select{order:3;max-width:100%;width:100%}main{padding:10px}.card,.controls{padding:9px}.line,.head{flex-wrap:wrap;gap:3px}.head b{font-size:13px;white-space:normal}.metrics b{font-size:13px}.metrics .card{font-size:11px;min-height:79px}.buttons button{min-width:23px;padding:4px 6px;font-size:11px}.line code,.head code,small{font-size:10px}.line{font-size:11px}.metrics{gap:5px}}

dialog::backdrop{backdrop-filter:blur(5px)}
.line code,.head code{font-size:13px}
.head button{height:26px;font-size:12px;color:#ccc;padding:2px 8px}
@media(max-width:600px){dialog{width:96vw;height:92dvh}.head,.line{flex-wrap:wrap}.head b{white-space:normal}}
</style>
<header><b>Codex 上下文观察窗口</b><select aria-label="切换会话"></select><button type="button" aria-label="关闭">×</button></header>
<main><div class="controls"><span>Ｔ　底部统计栏字体</span><input type="range" hidden min="9" max="16"><output></output><div class="buttons"></div></div>
<section></section>
<div class="settings"><label><input type="checkbox"> 常显剩余额度</label><label><input id="tiny" type="checkbox"> 收起统计栏</label><button type="button">额度历史</button></div>
<div hidden class="history"></div><footer></footer></main>
`;
        root.append(modal);
        this.modal=modal;
        this.tab=0;
        const $=s=>modal.querySelector(s);
        const size=$('input'),quota=$('input[type=checkbox]');
        const tiny=$('#tiny');
        const save=()=>{
          root.querySelector('summary').classList.toggle('tiny',tiny.checked);
          root.querySelector('summary').style.fontSize=size.value+'px';
          $('output').textContent=size.value+'px';for(const btn of buttons.children)btn.classList.toggle('chosen',btn.dataset.size===size.value);
          root.querySelector('#shortquota').style.display=quota.checked?'inline-flex':'none';
          try{localStorage.setItem('observer.preferences.v2',JSON.stringify([size.value,quota.checked,tiny.checked]))}catch{}
        };
        size.value=12;
        try{const [a,b,c]=JSON.parse(localStorage.getItem('observer.preferences.v2'));size.value=a;quota.checked=b;tiny.checked=!!c}catch{}
        const paths=['M12 2l2.3 7.7L22 12l-7.7 2.3L12 22l-2.3-7.7L2 12l7.7-2.3Z','M2 7l10-5 10 5-10 5Z M2 12l10 5 10-5 M2 17l10 5 10-5','M14 2L3 14h8l-1 8 11-13h-8Z','M21 5l-5 5-3-3 5-5C12 0 8 4 9 10L2 18l4 4 8-8c5 1 9-3 7-9Z','M5 2h15v20H5a2 2 0 0 1-2-2V4a2 2 0 0 1 2-2ZM3 19q0-2 2-2h15','M12 2C12 8 3 11 5 17a7 7 0 0 0 14-2c0-4-2-6-4-7v5Q13 3 12 2Z','M5 2h9l6 6v14H5ZM14 2v6h6'];
        this.icon=i=>{
          const svg=document.createElementNS('http://www.w3.org/2000/svg','svg');
          svg.setAttribute('viewBox','0 0 24 24');
          const path=document.createElementNS(svg.namespaceURI,'path');
          path.setAttribute('d',paths[i]);svg.append(path);return svg
        };
        const brand=document.createElement('img');
        brand.alt='';
        brand.width=16;brand.height=16;
        brand.style.cssText='display:block;flex:none;object-fit:contain';
        brand.src=GPT_ICON;
        $('header b').prepend(brand);
        const buttons=$('.buttons');
        for(const [label,v] of [['−',-1],['小',10],['默认',11],['中',12],['大',14],['超大',16],['+',1]]){
          const btn=document.createElement('button');btn.type='button';btn.textContent=label;btn.dataset.size=v;
          btn.onclick=()=>{size.value=Math.abs(v)===1?Number(size.value)+v:v;save()};buttons.append(btn)
        }
        $('.settings button').onclick=()=>{const h=$('.history');h.hidden=!h.hidden;if(!h.hidden)h.scrollIntoView({block:'nearest'})};
        size.oninput=tiny.onchange=quota.onchange=save;save();
        $('header button').onclick=()=>modal.close();
        modal.onclick=e=>{if(e.target===modal){const r=modal.getBoundingClientRect();if(e.clientX<r.left||e.clientX>r.right||e.clientY<r.top||e.clientY>r.bottom)modal.close()}};
        $('select').onchange=()=>this.pick($('select').value);
        modal.onclose=()=>{if(modal.open)return;clearInterval(this.timer);this.selected='';this.other=null;this.paintKey='';this.seq=(this.seq||0)+1};
        root.querySelector('summary').onclick=e=>{
          e.preventDefault();e.stopPropagation();if(modal.open)return;
          this.seq=(this.seq||0)+1;
          clearInterval(this.timer);this.selected="";this.other=null;this.paintKey='';modal.showModal();this.paint();
          this.timer=setInterval(()=>{this.clock();this.short()},1000)
        };
        this.update({});
      }
      disconnectedCallback(){clearInterval(this.timer);if(this.modal.open)this.modal.close()}
      async pick(id){
        const seq=this.seq=(this.seq||0)+1;
        this.paintKey='';this.modal.querySelector("main").scrollTop=0;this.selected=id;this.other=null;this.paint();
        if(!id)return;
        const stats=await readStats(id);
        if(seq===this.seq){this.paintKey='';this.other=stats?.thread_id===id?stats:false;this.paint()}
      }
      left(d,k){
        const t=d[k+'_reset'];
        return t&&t<=Date.now()/1000?'待更新':Number.isFinite(d[k])?+d[k].toFixed(1)+'%':'待更新'
      }
      short(){
        this.shadowRoot.querySelector('#shortquota').textContent='5h '+this.left(this.data,'five')+' · 周 '+this.left(this.data,'week')
      }
      paint(){
        const m=this.modal;if(!m.open)return;
        const activeSelection=this.shadowRoot.getSelection?.()||document.getSelection?.();
        if(activeSelection&&!activeSelection.isCollapsed&&m.contains(activeSelection.anchorNode))return;
        const d=this.selected?this.other:this.data;
        const live=this.data;
        // A rename, a corrected usage record or a failed lookup may not advance stamp.
        const paintKey=JSON.stringify([
          this.selected, this.toolView, d, live.thread_id, live.model,
          live.turns, live.steps, live.used, live.capacity, live.five, live.week,
          live.five_reset, live.week_reset, live.live_quota_at, live.recent, live.titles,
        ]);
        if(this.paintKey===paintKey)return;
        this.paintKey=paintKey;
        const box=m.querySelector('section'),sel=m.querySelector('select');
        const list=[...new Set([...(this.data.recent||[]),this.selected].filter(Boolean))];
        const names={...this.other?.titles,...this.data.titles};
        const active=this.data.thread_id;
        const choices=['',...list.filter(id=>id!==active||id===this.selected)];
        const labels=choices.map(id=>{
          const title=names[id||active]||'未命名会话';
          return id?title:title+' ('+(this.data.turns||0)+'轮 '+(this.data.steps||0)+'步 · '+(this.data.capacity?(100*this.data.used/this.data.capacity).toFixed(1)+'%':'—')+')';
        });
        const key=JSON.stringify([choices,labels]);
        if(this.menuKey!==key){
          const seen=new Map();
          sel.replaceChildren(...choices.map((id,i)=>{
            const chars=Array.from(labels[i]);
            const short=!id?labels[i]:chars.length>32?chars.slice(0,32).join('')+'…':labels[i];
            const count=(seen.get(short)||0)+1;seen.set(short,count);
            const opt=new Option(short+(count>1?' ('+count+')':''),id);
            opt.title=labels[i];return opt;
          }));
          this.menuKey=key;
        }
        sel.value=this.selected||'';
        sel.title=sel.selectedOptions[0]?.title||'切换会话';
        const main=m.querySelector('main'),scroll=main.scrollTop;
        const el=(host,tag,text='',cls='')=>{const x=document.createElement(tag);x.className=cls;x.textContent=text;host.append(x);return x};
        const footer=m.querySelector('footer'),hist=m.querySelector('.history'),offset=hist.scrollTop;
        box.replaceChildren();footer.replaceChildren();hist.replaceChildren();
        if(d===false){el(box,'div','会话读取失败，请重新选择会话。','card');return}
        if(!d||(!d.total&&!d.used&&!d.compactions&&!d.turns&&!Number.isFinite(live.five)&&!Number.isFinite(live.week))){el(box,'div',!d?'正在读取会话…':'暂无用量记录，等待会话更新。','card');return}
        const fmt=n=>Number.isFinite(n)?n>=1e6?+(n/1e6).toFixed(2)+'M':n>=1000?+(n/1000).toFixed(1)+'K':String(n):'—';
        const pct=n=>Number.isFinite(n)?+n.toFixed(1)+'%':'—';
        const line=(host,label,value)=>{const r=el(host,'div','','line');el(r,'div',label);return el(r,'code',value)};
        const card=(host,title,extra='',icon=1)=>{
          const v=el(host,'div','','card'),hd=el(v,'div','','head'),b=el(hd,'b',title);b.prepend(this.icon(icon));el(hd,'code',extra);return v
        };
        const meter=(host,label,value,amount)=>{
          const v=el(host,'div','','meter');line(v,label,value);
          const track=el(v,'div','','track');el(track,'div').style.width=Math.min(100,Math.max(0,amount||0))+'%';return v
        };
        const metrics=el(box,'div','','metrics');
        const metric=(label,value,note)=>{const v=el(metrics,'div',label,'card');el(v,'b',value);if(note)el(v,'small',note)};
        const ratio=d.used>0&&d.capacity?100*d.used/d.capacity:NaN,cache=d.input?100*d.cached/d.input:NaN;
        metric('轮次 / 步数',d.turns+' 轮 '+d.steps+' 步');
        metric('上下文占用',fmt(d.used||null)+' / '+fmt(d.capacity||null)+'\n('+pct(ratio)+')');
        metric('缓存命中率',pct(cache),'最新 '+pct(d.latest_cache)+' · 全程 '+pct(cache));
        const prev=!Number.isFinite(d.speed)&&['busy','wait'].includes(d.state)&&Number.isFinite(d.previous_speed);
        metric(prev?'生成速度（上轮均值）':'生成速度（整轮均值）',(prev?d.previous_speed:(d.speed??'—'))+' tok/s','TTFT '+(d.ttft!=null?(d.ttft/1000).toFixed(1)+'s':'—')+' · 含等待');
        const parts=d.parts||[],sum=parts.reduce((x,y)=>x+y,0);
        const approx=n=>Number.isFinite(n)?'≈'+fmt(n)+' tok':'—';
        const ctx=card(box,'上下文构成（本地分词）',approx(sum));
        if(d.last_input)ctx.querySelector('code').textContent='最近输入 '+fmt(d.last_input)+' tok · 已分类 '+approx(sum);
        const partsLabels=['System Prompt','MCP Tools','Subagents','Skills','Plugins','Rules','Tools','Chat Messages'];
        partsLabels.forEach((label,i)=>{const v=parts[i],p=100*v/sum;meter(ctx,label,v?approx(v)+' ('+pct(p)+')':'—',p)});
        ctx.title='占比以最近一次压缩后可识别的消息和工具文本为基数。未计入图片、隐藏指令或协议开销。';
        const quotaBox=card(box,'模型额度与重置时间',live.model||'Codex',2);
        const sources=['five','week'].map((key,i)=>{
          const at=live.live_quota_at?.[i];
          return at?'账户查询 '+new Date(at).toLocaleTimeString():Number.isFinite(live[key])?'会话日志':'待更新'
        });
        el(quotaBox,'small',sources[0]===sources[1]?sources[0]:'5h '+sources[0]+' · 周 '+sources[1]);
        const panel=el(quotaBox,'div','','quota');
        for(const [k,label] of [['five','5 小时剩余额度'],['week','每周剩余额度']]){
          const t=live[k+'_reset'],expired=t&&t*1000<=Date.now();
          const v=Number.isFinite(live[k])&&!expired?live[k]:NaN;
          const r=meter(panel,label,Number.isFinite(v)?pct(v):'待更新',v);
          const note=el(r,'small');
          if(t){note.dataset.time=t;note.title=new Date(t*1000).toLocaleString()}
        }
        this.clock();
        const dual=el(box,'div','','dual'),tools=card(dual,'会话工具消耗','',3);
        ['File Reads & Search','Terminal & Tasks','Code Edits & Writes','Subagents & MCP'].forEach((name,i)=>{
          const [n,b]=d.activity?.[i]||[0,0];line(tools,name+' ('+n+')',approx(b))
        });
        const skills=card(dual,'已引用技能与压缩状态','压缩 '+d.compactions+' 次',4);
        if(!d.skills?.length)el(skills,'small','当前会话未识别到额外的 SKILL.md');
        for(const [name,n] of d.skills||[])line(skills,name,n+' 次');
        const heavy=card(box,'最重步骤 Top 5','',5);
        const switcher=el(heavy.querySelector('.head'),'button',this.toolView?'查看模型请求':'查看工具步骤');switcher.type='button';
        switcher.onclick=()=>{this.toolView=!this.toolView;this.paint()};
        if(this.toolView){
          if(d.operations?.length)d.operations.forEach(([name,n],i)=>line(heavy,'#'+(i+1)+' '+name,approx(n)));
          else el(heavy,'small','暂无工具调用');
        }else if(d.request_top?.length){
          d.request_top.forEach(([step,turn,total,input,output],i)=>{
            const v=line(heavy,'#'+(i+1)+' 第 '+turn+' 轮 · 请求 '+step+'　输入 '+fmt(input)+' / 输出 '+fmt(output),total.toLocaleString('en-US')+' tok');
            v.title='模型请求记录，输入含缓存。输入 '+input+' tok · 输出 '+output+' tok'
          });
        }else if(d.heavy?.length)d.heavy.forEach(([step,turn,n],i)=>line(heavy,'#'+(i+1)+' 第 '+turn+' 轮 · 第 '+step+' 步（用量增量）',fmt(n)+' tok'));
        else el(heavy,'small','暂无步骤记录');
        const files=card(box,'高频读写文件','',6);
        if(!d.references?.length)el(files,'small','未识别到文件读写记录');
        for(const [f,r,w,n] of d.references||[])line(files,f+'（读'+r+'/写'+w+'）',approx(n));
        const formatTime=t=>t&&Number.isFinite(Date.parse(t))?new Date(t).toLocaleString():'—';
        el(hist,'small','最近一轮 '+fmt(d.turn_tokens)+' tok · 推理累计 '+fmt(d.reasoning)+' tok · 记录于 '+formatTime(d.stamp));
        line(hist,'本轮额度变化（百分点）',(d.delta||[]).map(x=>Number.isFinite(x)?(-x).toFixed(2):'—').join(' / '));
        el(hist,'small','记录时间 · 轮次　　　　　　　　　5h 剩余 / 周剩余');
        for(const [t,a,b,r] of [...(d.history||[])].reverse())line(hist,formatTime(t)+' · 第 '+r+' 轮',pct(a)+' / '+pct(b));
        if(!d.history?.length)el(hist,'small','暂无额度变化');
        el(footer,'div','≈ 为本地分词估算，多文件按引用均分。请求用量含缓存。Esc 关闭。');
        el(footer,'code','总输入 '+fmt(d.input)+' · 缓存 '+fmt(d.cached)+' · 输出 '+fmt(d.output));
        main.scrollTop=scroll;hist.scrollTop=offset;
      }
      clock(){
        for(const x of this.modal.querySelectorAll('[data-time]')){
          const n=Math.ceil(+x.dataset.time-Date.now()/1000);
          x.textContent=n<=0?'等待新记录':(n>=86400?Math.floor(n/86400)+'天':'')+(n>=3600?Math.floor(n/3600)%24+'小时':'')+(n>=60?Math.floor(n/60)%60+'分':n+'秒')+'后重置';
          if(n<=0){x.parentNode.querySelector('code').textContent='待更新';x.parentNode.querySelector('.track div').style.width='0%'}
        }
      }

      update(d) {
        d = d || {};this.data=d;this.short();this.paint();
        this.shadowRoot.querySelector("summary").title=(d.fallback?"最近活跃会话（未定位当前页）":"当前会话")+" · 5h "+this.left(d,"five")+" · 周 "+this.left(d,"week")+" · 点击打开观察窗";
        const sr = this.shadowRoot;
        const details = sr.querySelector("details");
        details.title = d.stamp
          ? "用量记录 " + new Date(d.stamp).toLocaleString()
          : "";
        const q = (s) => sr.querySelector(s);
        const set = (id, v) => {
          const el = q("#" + id);
          if (el) el.textContent = v;
        };
        const n = (v) => (Number.isFinite(v) ? String(v) : "—");
        const pct = (v) => (Number.isFinite(v) ? +v.toFixed(1) + "%" : "—");
        const fmtInt = (v) =>
          Number.isFinite(v) ? Intl.NumberFormat("en").format(v) : "—";
        const fmtCompact = (v) =>
          Number.isFinite(v)
            ? Intl.NumberFormat("en", {
                notation: "compact",
                maximumFractionDigits: 2,
              }).format(v)
            : "—";

        const p = d.newChat ? 0 : d.used > 0 && d.capacity > 0 ? (100 * d.used) / d.capacity : NaN;
        const cachePct = d.newChat ? 0 : d.input > 0 ? (100 * d.cached) / d.input : NaN;

        set("steps", `${n(d.turns)} 轮 ${n(d.steps)} 步`);
        const previous=!Number.isFinite(d.speed)&&['busy','wait'].includes(d.state)&&Number.isFinite(d.previous_speed);
        set("speed", previous ? '上轮 '+d.previous_speed+' tok/s' : Number.isFinite(d.speed) ? d.speed+' tok/s' : '— tok/s');
        const badge=q('#compact-count');
        badge.hidden=!(d.compactions>0);
        badge.textContent=badge.hidden?'':'压缩 '+d.compactions+'次';
        set("total", `${fmtCompact(d.total ?? null)} tok`);
        set("cache", `缓存命中 ${pct(cachePct)}`);
        set("ratio", Number.isFinite(p) ? `${Math.round(p)}%` : "—");

        const ring = q("#ring");
        if (ring) {
          ring.style.setProperty(
            "--p",
            Number.isFinite(p) ? Math.min(100, p) + "%" : "0%"
          );
        }
        const wrap = q("#ring-wrap");
        if (wrap) {
          wrap.style.color =
            p >= 90 ? "#e56455" : p >= 75 ? "#ce9322" : "#10ad84";
        }
        set("ctx", `上下文估算 ${fmtInt(d.used)} / ${fmtInt(d.capacity)}`);
        set("five", `5h 剩余 ${this.left(d,"five")}`);
        set("week", `本周剩余 ${this.left(d,"week")}`);
      }
    }
    customElements.define(TAG, CodexObserver);
  }

  function isVisible(el) {
    if (!el || !el.isConnected) return false;
    if (el.closest("[inert],[aria-hidden='true']")) return false;
    const r = el.getBoundingClientRect();
    return r.width > 40 && r.height > 10;
  }

  function findComposerSlot() {
    const exact = [...document.querySelectorAll("[data-codex-composer-root]")].filter(
      isVisible
    );
    if (exact.length === 1) return { parent: exact[0], mode: "append" };
    if (exact.length > 1) return { parent: exact[exact.length - 1], mode: "append" };

    // Fallback: locate the main visible composer editor box
    const editors = [
      ...document.querySelectorAll(
        'main [contenteditable="true"], main textarea, [data-composer-surface] [contenteditable="true"], [contenteditable="true"][role="textbox"]'
      ),
    ].filter((el) => {
      if (!isVisible(el)) return false;
      if (el.closest(TAG)) return false;
      return true;
    });
    if (!editors.length) return null;

    const editor = editors[editors.length - 1];
    // Walk up to the rounded composer container / form
    const form = editor.closest("form");
    if (form && isVisible(form)) {
      return { parent: form, mode: "append" };
    }
    const container =
      editor.closest('[class*="composer" i], [data-composer-root]') ||
      editor.parentElement?.parentElement;
    if (container && isVisible(container)) {
      return { parent: container, mode: "append" };
    }
    return null;
  }

  const UUID_RE =
    /[0-9a-f]{8}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{4}-[0-9a-f]{12}/i;

  function detectThreadId(slot) {
    // Codex keeps other conversations mounted. The visible composer and its
    // transcript share a scroll container, even when the URL has no thread ID.
    const pane = slot.closest('.thread-scroll-container');
    const markers = (pane || document).querySelectorAll(
      '[data-response-annotation-conversation], [data-response-update-thread]'
    );
    for (let i = markers.length - 1; i >= 0; i--) {
      const el = markers[i];
      if (el.closest('[hidden],[inert],[aria-hidden="true"]') || !el.getClientRects().length) continue;
      const id = (el.dataset.responseAnnotationConversation || el.dataset.responseUpdateThread || '').match(UUID_RE);
      if (id) return id[0];
    }
    const loc = `${location.pathname || ""} ${location.hash || ""} ${location.search || ""}`;
    const m = loc.match(UUID_RE);
    if (m) return m[0];

    const activeThread = document.querySelector(
      '[data-app-action-sidebar-thread-active="true"][data-app-action-sidebar-thread-id], [aria-current="page"][data-app-action-sidebar-thread-id], [data-sidebar-archive-thread-id][aria-current="page"], [aria-current="page"][href*="/"], [data-active="true"][data-thread-id], [data-thread-id][aria-selected="true"]'
    );
    if (activeThread) {
      const raw =
        activeThread.getAttribute("data-app-action-sidebar-thread-id") ||
        activeThread.getAttribute("data-sidebar-archive-thread-id") ||
        activeThread.getAttribute("data-thread-id") ||
        activeThread.getAttribute("href") ||
        "";
      const m3 = raw.match(UUID_RE);
      if (m3) return m3[0];
    }

    return "";
  }

function mountDragon(bar,readStats){
 const key='observer.whiteDragon.v1', defaults={enabled:true,size:112,alpha:100,bubble:13,scale:100,volume:32,sound:'frost',secs:8,finish:10,edge:0,x:1,y:1,avoid:true,review:true,pat:0,middle:true,progress:false,words:'',blink:true,complete:true};
 let p={...defaults};try{Object.assign(p,JSON.parse(localStorage.getItem(key)||'{}'))}catch{}
 if(!['frost','boing','duck','off'].includes(p.sound))p.sound='frost';
 const save=()=>{try{localStorage.setItem(key,JSON.stringify(p))}catch{}};
 const host=document.createElement('div');host.id='observer-white-dragon';host.style.cssText='position:fixed;inset:0;pointer-events:none;z-index:99990;overflow:hidden';
 const root=host.attachShadow({mode:'open'});
 root.innerHTML=`<style>
 *{box-sizing:border-box} [hidden]{display:none!important}
 :host{font:13px/1.5 "Segoe UI","Microsoft YaHei UI",sans-serif;color:#eee}
 button,select,textarea{color:inherit;font:inherit;background:#ffffff0d;border:1px solid #8884;border-radius:9px;padding:6px 10px;cursor:pointer}
 button:hover{background:#8883}button:focus-visible{outline:2px solid #b7a2fa}
 #pet{all:unset;pointer-events:auto;position:absolute;cursor:grab;user-select:none;touch-action:none;overflow:hidden;display:block;-webkit-app-region:no-drag}
 #pet.drag{transition:none;cursor:grabbing}
 #offset,#pose,#pose img{width:100%;height:100%;display:block;pointer-events:none;transform-origin:50% 94%}
 #offset{transform:translate(var(--dx),var(--dy))}
 #pose{position:relative}#pose img{position:absolute;inset:0;object-fit:contain}
#gn .gn-avatar-flip {
  width: 100%;
  height: 100%;
  position: relative;
  transform-origin: 50% 100%;
  transition: transform 0.24s cubic-bezier(0.34, 1.56, 0.64, 1);
  pointer-events: none;
}
#gn.is-top .gn-avatar-flip {
  transform-origin: 50% 0%;
}
#gn.is-left .gn-avatar-flip {
  transform: scaleX(-1);
}
#gn .gn-avatar-btn.is-pressed .gn-avatar-flip {
  transform: scaleX(1.06) scaleY(0.87) !important;
  transition: transform 0.07s ease-out !important;
}
#gn.is-left .gn-avatar-btn.is-pressed .gn-avatar-flip {
  transform: scaleX(-1.06) scaleY(0.87) !important;
}
#gn .gn-avatar-anim {
  width: 100%;
  height: 100%;
  position: relative;
  pointer-events: none;
  animation: gnNekoFloat 4.4s ease-in-out infinite;
}
#gn[data-pose="eat"] .gn-avatar-anim {
  animation: gnNekoEat 0.68s ease-in-out infinite;
}
#gn[data-pose="xd"] .gn-avatar-anim {
  animation: gnNekoPoke 0.38s ease-out;
}
#gn[data-pose="grin"] .gn-avatar-anim {
  animation: gnNekoGrin 0.55s ease-in-out infinite;
}
#gn[data-pose="wait"] .gn-avatar-anim {
  animation: gnNekoWait 0.9s ease-in-out infinite;
}
@keyframes gnNekoFloat {
  0%, 100% { transform: translateY(0px); }
  50% { transform: translateY(-2.5px); }
}
@keyframes gnNekoEat {
  0%, 100% { transform: translateY(0px) scale(1, 1); }
  35% { transform: translateY(1px) scale(1.02, 0.98); }
  70% { transform: translateY(-2px) scale(0.99, 1.02); }
}
@keyframes gnNekoPoke {
  0% { transform: scale(1.04, 0.94) rotate(-2deg); }
  45% { transform: scale(0.97, 1.04) rotate(2deg); }
  100% { transform: scale(1, 1) rotate(0deg); }
}
@keyframes gnNekoGrin {
  0%, 100% { transform: translateY(0px) rotate(-1deg); }
  50% { transform: translateY(-3px) rotate(1.5deg); }
}
@keyframes gnNekoWait {
  0%, 100% { transform: translateY(0px) rotate(0deg); }
  25% { transform: translateY(-3.5px) rotate(-1.6deg); }
  50% { transform: translateY(0px) rotate(0deg); }
  75% { transform: translateY(-2.5px) rotate(1.6deg); }
}

#gn .gn-frame {
  position: absolute;
  inset: 0;
  width: 100%;
  height: 100%;
  object-fit: contain;
  object-position: bottom right;
  opacity: 0;
  pointer-events: none;
  -webkit-user-drag: none;
  user-select: none;
}
/* Stock 512px frames share a mouth at x217..254, y347..357.
   Keep the neutral expression inside the moving/flipping pose layer. */
#gn[data-pose="idle"] #pose:not(.custom-idle)::after,
#gn[data-pose="blink"] #pose:not(.custom-blink)::after {
  content:"";
  position:absolute;
  inset:0;
  pointer-events:none;
  background:radial-gradient(ellipse 6.8% 3.3% at 46% 68.85%, #fef2ef 72%, transparent 100%);
}
#gn .gn-frame.is-active {
  opacity: 1;
}
#gn .gn-thought-wrap {
  position: absolute;
  bottom: calc(100% - 4px);
  right: 12px;
  width: min(calc(222px * var(--gn-bubble-scale, 1)), calc(100vw - 24px));
  height: calc(152px * var(--gn-bubble-scale, 1));
  pointer-events: none;
  opacity: 0;
  transform: translateY(8px) scale(0.92);
  transform-origin: 76% 96%;
  transition: opacity 0.2s ease, transform 0.22s cubic-bezier(0.34, 1.4, 0.64, 1);
  z-index: 9;
}
#gn.is-left .gn-thought-wrap {
  right: auto;
  left: 12px;
  transform-origin: 24% 96%;
}
#gn.is-top .gn-thought-wrap {
  bottom: auto;
  top: calc(100% - 4px);
  transform: translateY(-8px) scale(0.92);
  transform-origin: 76% 4%;
}
#gn.is-top.is-left .gn-thought-wrap {
  transform-origin: 24% 4%;
}
#gn.is-bubble-open .gn-thought-wrap {
  opacity: 1;
  pointer-events: none;
  transform: translateY(0) scale(1);
}
#gn.is-panel-open .gn-thought-wrap,
#gn.is-panel-open .gn-thought-hit {
  opacity: 0 !important;
  pointer-events: none !important;
}
#gn.is-bubble-passthrough .gn-thought-wrap,
#gn.is-bubble-passthrough .gn-thought-wrap *,
#gn.is-bubble-passthrough .gn-thought-hit {
  pointer-events: none !important;
  cursor: default !important;
}
#gn .gn-thought-svg {
  width: 100%;
  height: 100%;
  display: block;
  overflow: visible;
  pointer-events: none;
  filter: drop-shadow(0 10px 22px rgba(24, 34, 78, 0.24)) drop-shadow(0 2px 6px rgba(99, 102, 241, 0.14));
  transition: transform 0.25s ease;
}
#gn.is-left .gn-thought-svg {
  transform: scaleX(-1);
}
#gn.is-top .gn-thought-svg {
  transform: scaleY(-1);
}
#gn.is-top.is-left .gn-thought-svg {
  transform: scale(-1, -1);
}
#gn .gn-thought-hit {
  position: absolute;
  left: 8%;
  top: 4.8%;
  width: 84%;
  height: 65.6%;
  border-radius: 999px;
  pointer-events: none;
  cursor: pointer;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  text-align: center;
  padding: calc(7px * var(--gn-bubble-scale, 1)) calc(14px * var(--gn-bubble-scale, 1));
  overflow: hidden;
  transition: opacity 0.12s ease;
}
#gn.is-bubble-open .gn-thought-hit {
  pointer-events: auto;
}
#gn.is-top .gn-thought-hit {
  top: 29.6%;
}
#gn .gn-thought-hit.is-fading {
  opacity: 0;
}
.gn-th-label {
  font-size: calc(11px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));
  font-weight: 700;
  color: #3b4b8c;
  line-height: 1.2;
}
#gn.is-turn-done .gn-thought-hit {
  white-space: nowrap;
  border-radius: 50%;
  width: 92%;
  left: 4%;
}
#gn.is-turn-done .gn-th-sub { font-weight: 500; }
.gn-th-hero {
  color: #4fba83;
  font-size: calc(21px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));
  font-weight: 900;
  line-height: 1.1;
  margin: 1px 0 2px;
  letter-spacing: -0.02em;
  font-variant-numeric: tabular-nums;
}
.gn-th-sub {
  font-size: calc(10px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));
  font-weight: 600;
  color: #5b6b88;
  line-height: 1.25;
  font-variant-numeric: tabular-nums;
}
.gn-th-line {
  font-size: calc(13px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));
  font-weight: 800;
  color: #33418c;
  line-height: 1.35;
  word-break: break-word;
  max-width: 100%;
  display: -webkit-box;
  -webkit-line-clamp: 3;
  -webkit-box-orient: vertical;
  overflow: hidden;
}
.gn-th-quota-card {
  width: 100%;
  display: flex;
  flex-direction: column;
  align-items: center;
  justify-content: center;
  gap: calc(3.5px * var(--gn-bubble-scale, 1));
}
.gn-th-q-eyebrow {
  display: inline-flex;
  align-items: center;
  gap: calc(3px * var(--gn-bubble-scale, 1));
  font-size: calc(10px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));
  font-weight: 700;
  color: #526096;
  letter-spacing: 0.04em;
  line-height: 1.1;
}
.gn-th-q-logo {display:block;flex:none;width:1.24em;height:1.24em;background-color:currentColor;mask:url("${GPT_ICON}") center/contain no-repeat;}
.gn-th-q-hero {
  display: inline-flex;
  align-items: baseline;
  justify-content: center;
  gap: calc(2px * var(--gn-bubble-scale, 1));
  line-height: 1;
  margin: calc(0.5px * var(--gn-bubble-scale, 1)) 0;
}
.gn-th-q-prefix {
  font-size: calc(13px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));
  font-weight: 800;
  opacity: 0.85;
  letter-spacing: 0.02em;
}
.gn-th-q-num {
  font-size: calc(27px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));
  font-weight: 900;
  letter-spacing: -0.03em;
  font-variant-numeric: tabular-nums;
  background-image: var(--gn-hero-grad);
  -webkit-background-clip: text;
  background-clip: text;
  -webkit-text-fill-color: transparent;
  filter: drop-shadow(0 2px 6px var(--gn-hero-glow));
}
.gn-th-q-unit {
  font-size: calc(14px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));
  font-weight: 800;
  opacity: 0.9;
}
.gn-th-q-bar {
  width: 58%;
  height: calc(3.5px * var(--gn-bubble-scale, 1));
  border-radius: 999px;
  background: rgba(99, 102, 241, 0.12);
  overflow: hidden;
  margin: calc(1px * var(--gn-bubble-scale, 1)) 0 calc(2px * var(--gn-bubble-scale, 1));
}
.gn-th-q-bar-fill {
  height: 100%;
  border-radius: 999px;
  transition: width 0.3s cubic-bezier(0.22, 1, 0.36, 1);
}
.gn-th-q-week {
  display: inline-flex;
  align-items: center;
  justify-content: center;
  gap: calc(4.5px * var(--gn-bubble-scale, 1));
  padding: calc(2.5px * var(--gn-bubble-scale, 1)) calc(9px * var(--gn-bubble-scale, 1));
  border-radius: 999px;
  background: linear-gradient(135deg, rgba(99, 102, 241, 0.08), rgba(168, 85, 247, 0.06));
  border: 1px solid rgba(99, 102, 241, 0.16);
  font-size: calc(10.5px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));
  font-weight: 700;
  color: #475569;
  line-height: 1.15;
  font-variant-numeric: tabular-nums;
  white-space: nowrap;
}
.gn-th-q-dot {
  width: calc(5.5px * var(--gn-bubble-scale, 1));
  height: calc(5.5px * var(--gn-bubble-scale, 1));
  border-radius: 50%;
  flex-shrink: 0;
}
.gn-th-q-week-val {
  font-weight: 900;
  color: #1e293b;
}
#gn.is-review-alert .gn-thought-svg .gn-th-outline {
  stroke: #d97706 !important;
}
.gn-th-proj {
  font-size: calc(14px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));
  font-weight: 900;
  color: #b45309;
  line-height: 1.25;
  max-width: 100%;
  overflow: hidden;
  text-overflow: ellipsis;
  white-space: nowrap;
}
.gn-th-hint {
  margin-top: 3px;
  font-size: calc(9px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));
  color: #94a3b8;
  font-weight: 600;
}
.gn-th-bars {
  width: 96%;
  display: flex;
  flex-direction: column;
  gap: calc(3.5px * var(--gn-bubble-scale, 1));
}
.gn-th-bar-row {
  display: flex;
  flex-direction: column;
  gap: calc(1.5px * var(--gn-bubble-scale, 1));
}
.gn-th-bar-meta {
  display: flex;
  align-items: center;
  justify-content: space-between;
  gap: calc(4px * var(--gn-bubble-scale, 1));
  white-space: nowrap;
  font-size: calc(10px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));
  font-weight: 800;
  color: #000000;
  line-height: 1.15;
  font-variant-numeric: tabular-nums;
}
.gn-th-bar-track {
  width: 100%;
  height: calc(6px * var(--gn-bubble-scale, 1));
  border-radius: 999px;
  background: rgba(148, 163, 184, 0.25);
  overflow: hidden;
}
.gn-th-bar-fill {
  height: 100%;
  border-radius: 999px;
  transition: width 0.25s ease;
}

.gn-particle {
  position: fixed;
  z-index: 2147482950;
  pointer-events: none;
  font-size: 14px;
  font-weight: 700;
  animation: gnParticleRise 0.92s cubic-bezier(0.22, 1, 0.36, 1) forwards;
}
@keyframes gnParticleRise {
  0% { opacity: 0; transform: translate(-50%, 0) scale(0.6); }
  20% { opacity: 1; transform: translate(-50%, -10px) scale(1.12); }
  100% { opacity: 0; transform: translate(-50%, -48px) scale(0.88); }
}
 #gn{position:absolute;pointer-events:none;line-height:normal;font-family:system-ui,sans-serif}#gn .gn-thought-hit{box-sizing:border-box}#gn .gn-thought-wrap{font-style:normal}#gn #pet{inset:0}#gn .gn-avatar-btn:hover{filter:drop-shadow(0 6px 16px rgba(109,40,217,.34))}
 #panel{pointer-events:auto;position:absolute;box-shadow:0 8px 30px #0003;white-space:pre-line;overflow-wrap:anywhere;line-height:1.6;-webkit-app-region:no-drag}
 #panel{width:min(324px,94vw);max-height:84vh;overflow:auto;padding:15px;border-radius:17px;background:#19191dfc;color:#eee;border:1px solid #ffffff20;z-index:3;overscroll-behavior:contain;color-scheme:dark}
 header,footer,label,.row{display:flex;align-items:center;justify-content:space-between;gap:6px}header{font-weight:bold;font-size:15px;margin-bottom:10px}footer{margin-top:12px}
 label,.row{padding:5px 0}label{flex-wrap:wrap}textarea{cursor:text;width:100%;height:68px;resize:vertical}input{accent-color:#a48bfa;max-width:138px}
 option{background:#222}small{color:#999;display:block}meter{width:100%;height:10px;display:block;accent-color:#53bf9a}strong{color:#6fd7b7}
 #panel button{font-size:12px}#close{border:0;font-size:18px;line-height:1}
 .spark{position:absolute;pointer-events:none;text-shadow:0 1px 3px #4224}
 @media(prefers-reduced-motion:reduce){#pose{animation:none!important}}
 </style>
 <div id="gn" data-pose="idle">          <div class="gn-thought-wrap">
            <svg class="gn-thought-svg" viewBox="0 0 222 152" xmlns="http://www.w3.org/2000/svg" aria-hidden="true">
              <defs>
                <linearGradient id="gn-th-fill" x1="0%" y1="0%" x2="0%" y2="100%">
                  <stop offset="0%" stop-color="#ffffff" />
                  <stop offset="68%" stop-color="#fafbff" />
                  <stop offset="100%" stop-color="#eef2ff" />
                </linearGradient>
                <linearGradient id="gn-th-stroke" x1="0%" y1="0%" x2="100%" y2="100%">
                  <stop offset="0%" stop-color="#6366f1" />
                  <stop offset="50%" stop-color="#3730a3" />
                  <stop offset="100%" stop-color="#4f46e5" />
                </linearGradient>
              </defs>
              <ellipse class="gn-th-outline" cx="111" cy="57" rx="102" ry="50" fill="url(#gn-th-fill)" stroke="url(#gn-th-stroke)" stroke-width="2" />
              <ellipse cx="111" cy="57" rx="99.5" ry="47.5" fill="none" stroke="rgba(255,255,255,0.92)" stroke-width="1.2" />
              <ellipse class="gn-th-outline" cx="150" cy="116" rx="11" ry="7.5" fill="url(#gn-th-fill)" stroke="url(#gn-th-stroke)" stroke-width="1.6" />
              <ellipse class="gn-th-outline" cx="168" cy="134" rx="7" ry="5" fill="url(#gn-th-fill)" stroke="url(#gn-th-stroke)" stroke-width="1.5" />
            </svg>
            <div class="gn-thought-hit"></div>
          </div>
 <button class="gn-avatar-btn" id="pet" title="白龙娘 · 点击查看用量，右键设置，拖动调整位置" aria-label="白龙娘" hidden><div id="offset"><div class="gn-avatar-flip"><div id="pose" class="gn-avatar-anim"></div></div></div></button></div>
 <div id="panel" hidden><header><span>白龙娘</span><button id="close" aria-label="关闭">×</button></header><div id="body"></div><footer><button id="inspect">上下文观察窗</button><button id="prefs">挂件设置</button></footer></div>`;
 const q=s=>root.querySelector(s),pet=q('#pet'),pose=q('#pose'),gn=q('#gn'),bubble=q('.gn-thought-hit'),panel=q('#panel'),body=q('#body');
 if(!p.originalBubble){p.progress=false;if(p.size===152)p.size=112;p.originalBubble=true}
 const controller=new AbortController(), listen=(t,k,f)=>t.addEventListener(k,f,{signal:controller.signal});
 let alive=true,assets=null,drag=null,stage='',mode='',d={},until=0,joy=0,blink=0,nextBlink=Date.now()+4300,last=0,hits=0,hover=false,hideAt=0,waiting=false,phrase='',audio=null,ready=false,preview=false;
 const frames=['idle','eat','xd','grin','wait','blink'], images={};
 const fmt=n=>Number.isFinite(n)?n.toLocaleString('en-US'):'—', pc=n=>Number.isFinite(n)?+n.toFixed(1)+'%':'—',usage=()=>d.used>0&&d.capacity?pc(100*d.used/d.capacity):'—';
 function left(k){return !Number.isFinite(d[k])||(d[k+'_reset']&&d[k+'_reset']<=Date.now()/1000)?'待更新':pc(d[k])}
 function reset(k){let n=Math.ceil((d[k+'_reset']-Date.now()/1000)/60);return n>0?' · '+(n>=1440?Math.floor(n/1440)+'天':'')+(n>=60?Math.floor(n/60)%24+'时':'')+n%60+'分后重置':''}
 function sound(type){
   if(!p.volume||!assets||p.sound==='off')return;
   const name=type==='press'||type==='release'?p.sound+'_'+type:type;
   const src=custom['sound-'+type]||assets[name];if(!src)return;
   if(audio)audio.pause();audio=new Audio(src);audio.volume=p.volume/100;audio.play().catch(()=>{});
 }
 const custom={};
 function dbAsset(id,value){
   return new Promise((resolve,reject)=>{
     const req=indexedDB.open('CodexObserverDragonAssets',1);
     req.onupgradeneeded=()=>req.result.createObjectStore('files');req.onerror=()=>reject(req.error);
     req.onsuccess=()=>{const db=req.result,tx=db.transaction('files',value===undefined?'readonly':'readwrite'),s=tx.objectStore('files');
       const op=value===undefined?s.get(id):value?s.put(value,id):s.delete(id);
       tx.oncomplete=()=>{db.close();resolve(op.result)};tx.onabort=()=>{db.close();reject(tx.error)}
     }
   })
 }
 function useFile(id,file){
   if(custom[id])URL.revokeObjectURL(custom[id]);delete custom[id];
   if(file)custom[id]=URL.createObjectURL(file);
   if(id==='idle'||id==='blink')pose.classList.toggle('custom-'+id,!!custom[id]);
   if(images[id])images[id].src=custom[id]||assets[id]
 }
 const clamp=(x,min,max)=>Math.max(min,Math.min(max,x));
 function bounds(){
   let end=innerWidth;
   if(p.avoid){
     const composer=bar.parentElement?.getBoundingClientRect();
     const pane=bar.closest('main,[role=main]')?.getBoundingClientRect();
     if(pane&&pane.width>300&&pane.height>innerHeight*.55&&pane.right<innerWidth-90)end=pane.right;
     for(const e of document.querySelectorAll('aside,[role=complementary],[data-testid*="side-panel"],[data-panel-id]')){
       const r=e.getBoundingClientRect();if(r.height>innerHeight*.48&&r.width>140&&r.left>innerWidth*.35&&r.left>=(composer?.left||0)+150&&r.right>=innerWidth-36)end=Math.min(end,r.left);
     }
   }
   return Math.max(100,end-p.edge)
 }
 let W=0,H=0,S=0,X=0,Y=0;
 function move(x,y){
   X=clamp(x,0,W-S);Y=clamp(y,0,H-S);
   Object.assign(gn.style,{left:X+'px',top:Y+'px',width:S+'px',height:S+'px',opacity:p.alpha/100});
   pet.style.setProperty('--dx',X>=W-S-1?'8%':X<=1?'-8%':'0%');pet.style.setProperty('--dy',Y>=H-S-1?'2.2%':'0%');
   gn.classList.toggle('is-left',X+S/2<W/2);gn.classList.toggle('is-top',Y<152*p.scale/100&&H-Y-S>Y);
   const wrap=q('.gn-thought-wrap'),bs=Math.min(p.scale/100,(W-24)/222,Math.max(Y,H-Y-S)/152||1);
   gn.style.setProperty('--gn-bubble-scale',String(bs));
   if(stage&&wrap.dataset.fit!==String(bs)){
     wrap.dataset.fit=String(bs);fitThought(bubble)
   }
   const gap=Math.min(12,(X+S/2<W/2?W-X:X+S)-222*bs-2);
   wrap.style.setProperty(X+S/2<W/2?'left':'right',gap+'px');
   wrap.style.removeProperty(X+S/2<W/2?'right':'left');
   for(const el of [panel])if(!el.hidden){
     const z=1,w=el.offsetWidth*z,h=el.offsetHeight*z,side=X>w+8;
     el.classList.toggle('flip',!side);
     el.style.left=clamp(side?X-w+5:X+S-5,6,W-w-6)/z+'px';
     el.style.top=clamp(Y+S-h,8,H-h-8)/z+'px'
   }
 }
 function place(){
   if(drag)return;
   W=bounds();H=innerHeight;S=Math.min(p.size,W,H);
   const slot=bar.parentElement?.getBoundingClientRect();
   if(slot&&p.x===1&&p.y===1&&W-slot.right<S*.84&&slot.bottom>H-S*.9){
     const space=H-slot.bottom;
     if(space>72)S=Math.min(S,space);
     else if(W-slot.right>=76)S=Math.min(S,W-slot.right);
     else if(slot.top>S+20){move(W-S,slot.top-S-6);return}
   }
   move((W-S)*p.x,(H-S)*p.y);
 }
 // MIT: Antigravity Observer, Copyright (c) 2026 yunjuanyunshu114-byte.
 // Port from hud/preload_hud.js. Codex supplies session fields, audio and local preferences.
 const stages=['','info','talk','done','review'];
 const hud={
   get bubbleStage(){return stages.indexOf(stage)},set bubbleStage(i){stage=stages[i]},
   get pokeUntil(){return until},set pokeUntil(t){until=t},
   get celebrateUntil(){return joy},set celebrateUntil(t){joy=t},
   get panelMode(){return mode},set panelMode(v){mode=v},
   get activeReview(){return waiting?{projectName:'Codex',label:'操作待确认',convTitle:d.titles?.[d.thread_id]||''}:null},
   prefs:{
     get patCount(){return p.pat},set patCount(v){p.pat=v},
     get reviewAlertEnabled(){return p.review},
     get turnCostAutoHideSec(){return p.finish},
     get bubbleAutoHideSec(){return p.secs},
     get bubbleStyle(){return p.progress?'bars':'text'},
     get customDialogues(){return p.words.split('\n').filter(Boolean)}
   },
   pokeCombo:0,lastPokeAt:0,bubbleHovered:false
 };
 function getQuotaMetrics(){
   const quota=k=>({remainingPct:left(k)==='待更新'||!Number.isFinite(d[k])?null:+d[k].toFixed(1),resetMs:(d[k+'_reset']||0)*1000});
   return {activeGrp:{label:'Codex'},fiveH:quota('five'),weekly:quota('week'),
     conv:{contextPct:d.used>0&&d.capacity?+(100*d.used/d.capacity).toFixed(1):null,contextTokens:d.used,contextMaxTokens:d.capacity,totalTokens:d.total,modelLabel:d.model||'Codex'}};
 }
 let composerBusy=false;
 function hasStopButton(){
   const scope=bar.parentElement;
   if(!scope)return false;
   const buttons=scope.querySelectorAll('button[aria-label],button[title],button[data-testid]');
   for(const button of buttons){
     if(button.closest('[inert],[aria-hidden="true"]')||!button.getClientRects().length)continue;
     if(['stop-button','stop-generating-button','composer-stop-button'].includes(button.dataset.testid))return true;
     if([button.getAttribute('aria-label'),button.title].some(v=>/^(?:停止(?:生成|响应|回复|回答|运行|任务|处理|思考|当前任务)?|中断(?:当前任务)?|stop(?: generating| response| generation| turn| task| agent)?|interrupt)(?:$|[ (（])/i.test((v||'').trim())))return true;
   }
   return false
 }
 function isThinkingNow(){return composerBusy||(d.state==='busy'&&Date.now()-Date.parse(d.stamp)<600000)}
 function visual(){
   if(!assets)return;
   const next=hasStopButton();
   if(next!==composerBusy){
     composerBusy=next;
     if(next){joy=0;if(stage==='done')show('')}
     else announceFinish();
     due=0;
     queueMicrotask(()=>{if(alive)sync()});
   }
   updatePetPoseDom()
 }
 function playPokeReleaseSound(combo){sound(combo?'combo_chime':'release')}
 function refreshTelemetry(){if(stage==='info')renderThoughtBubbleContent(false)}
 function syncPanelVisibility(){panel.hidden=!mode;gn.classList.toggle('is-panel-open',!!mode)}
 function bubbleText(){if(stage)renderThoughtBubbleContent(false)}
 function show(s){
   clearReviewBubbleTimer();clearPokeBubbleTimer();clearTurnBubbleTimer();
   hud.bubbleStage=0;hud.currentDialogue='';hud.turnSummary=null;
   if(s==='done'){
     showTurnCompletionBubble(d);
     return
   }
   if(s==='review'){
     hud.bubbleStage=4;
     hud.reviewBubbleTimer=setTimeout(()=>{if(stage==='review')show('')},4000)
   }
   renderThoughtBubbleContent(false)
 }
 function poke(x,y){handleCharacterLeftClick({clientX:x,clientY:y})}
 bubble.onclick=handleBubbleLeftClick;
 bubble.onmouseenter=()=>{hud.bubbleHovered=true;clearPokeBubbleTimer()};
 bubble.onmouseleave=()=>{hud.bubbleHovered=false;schedulePokeBubbleAutoHide()};

    const BUILTIN_DIALOGUES = [
      '摸头可以，龙角要轻一点。♥',
      '尾巴收好了，不挡你写代码。',
      '今天的第一个宝藏，会是什么呢？',
      '我来守着进度，你去喝口水吧。',
      '5 小时额度还剩 {quota_5h}%，帮你盯着呢。',
      '上下文已用 {ctx_pct}%，记在龙鳞上了。',
      '聊了 {tokens} tok，够写一卷冒险日记啦。',
      '再戳一下，我可要打喷嚏了……',
      '刚才那颗星星，是我偷偷送你的。',
      '嘘，我在听代码里的风声。'];
    function esc(s) {
      return String(s ?? '')
        .replace(/&/g, '&amp;')
        .replace(/</g, '&lt;')
        .replace(/>/g, '&gt;')
        .replace(/"/g, '&quot;');
    }
    function pctColor(pct, invertForRemaining = false) {
      const val = Number(pct) || 0;
      if (invertForRemaining) {
        if (val <= 15) return '#ef4444';
        if (val <= 35) return '#f59e0b';
        return '#10b981';
      }
      if (val >= 90) return '#ef4444';
      if (val >= 78) return '#f97316';
      if (val >= 62) return '#eab308';
      return '#10b981';
    }
    function fmtTok(n) {
      const v = Number(n) || 0;
      if (v <= 0) return '0';
      if (v >= 1_000_000) return `${(v / 1_000_000).toFixed(v >= 10_000_000 ? 1 : 2).replace(/\.0+$/, '')}M`;
      if (v >= 1_000) return `${(v / 1_000).toFixed(1).replace(/\.0$/, '')}K`;
      return String(Math.round(v));
    }
    function fmtResetCompact(isoOrMs) {
      const ms = typeof isoOrMs === 'number' ? isoOrMs : Date.parse(isoOrMs || '');
      if (!ms || !Number.isFinite(ms)) return '';
      const diff = Math.max(0, ms - Date.now());
      if (diff <= 0) return '即将重置';
      const mins = Math.floor(diff / 60000);
      const hrs = Math.floor(mins / 60);
      const days = Math.floor(hrs / 24);
      if (days > 0) return `${days}d${hrs % 24}h`;
      if (hrs > 0) return `${hrs}h${mins % 60}m`;
      return `${Math.max(1, mins)}m`;
    }
    function computePetPose() {
      const now = Date.now();
      if (now < hud.pokeUntil) return 'xd';
      if (hud.activeReview && hud.prefs.reviewAlertEnabled !== false) return 'wait';
      if (now < hud.celebrateUntil) return 'grin';
      if (isThinkingNow()) return 'eat';
      if(now<blink)return 'blink';
      return 'idle';
    }
    function updatePetPoseDom() {
      const root = gn;
      if (!root) return;
      const pose = computePetPose();
      if (hud.curPose !== pose || root.getAttribute('data-pose') !== pose) {
        hud.curPose = pose;
        root.setAttribute('data-pose', pose);
        const imgs = root.querySelectorAll('.gn-frame');
        for (const img of imgs) {
          img.classList.toggle('is-active', img.getAttribute('data-frame') === pose);
        }
      }
    }
    function clearTurnBubbleTimer() {
      if (hud.turnBubbleTimer) {
        clearTimeout(hud.turnBubbleTimer);
        hud.turnBubbleTimer = null;
      }
    }
    function clearPokeBubbleTimer() {
      if (hud.pokeBubbleTimer) {
        clearTimeout(hud.pokeBubbleTimer);
        hud.pokeBubbleTimer = null;
      }
    }
    function clearReviewBubbleTimer() {
      if (hud.reviewBubbleTimer) {
        clearTimeout(hud.reviewBubbleTimer);
        hud.reviewBubbleTimer = null;
      }
    }
    function clearBubbleFadeTimer() {
      if (hud.bubbleFadeTimer) {
        clearTimeout(hud.bubbleFadeTimer);
        hud.bubbleFadeTimer = null;
      }
    }
    function schedulePokeBubbleAutoHide() {
      clearPokeBubbleTimer();
      const rawSec = Number(hud.prefs.bubbleAutoHideSec);
      const autoSec = Number.isFinite(rawSec) ? rawSec : 8;
      if (autoSec <= 0 || hud.bubbleHovered) return;
      if (hud.bubbleStage !== 1 && hud.bubbleStage !== 2) return;
      hud.pokeBubbleTimer = setTimeout(() => {
        hud.pokeBubbleTimer = null;
        if (hud.bubbleHovered) return;
        if (hud.bubbleStage === 1 || hud.bubbleStage === 2) {
          hud.bubbleStage = 0;
          hud.currentDialogue = '';
          renderThoughtBubbleContent(false);
        }
      }, autoSec * 1000);
    }
    function scheduleTurnBubbleAutoHide() {
      clearTurnBubbleTimer();
      const rawSec = Number(hud.prefs.turnCostAutoHideSec);
      const turnSec = Number.isFinite(rawSec) ? (rawSec <= 0 ? 0 : Math.min(60, Math.round(rawSec))) : 10;
      if (turnSec <= 0) return;
      if (hud.bubbleStage !== 3) return;
      hud.turnBubbleTimer = setTimeout(() => {
        hud.turnBubbleTimer = null;
        if (hud.bubbleStage === 3) {
          hud.bubbleStage = 0;
          hud.turnSummary = null;
          renderThoughtBubbleContent(false);
        }
      }, turnSec * 1000);
    }
    function showTurnCompletionBubble(summary) {
      if (hud.activeReview || hud.bubbleStage === 4) return;
      clearTurnBubbleTimer();
      clearReviewBubbleTimer();
      clearPokeBubbleTimer();
      hud.turnSummary = summary;
      hud.bubbleStage = 3;
      hud.currentDialogue = '';
      renderThoughtBubbleContent(false);
      scheduleTurnBubbleAutoHide();
    }
    function triggerCelebrate(ms = 2200) {
      hud.celebrateUntil = Date.now() + ms;
      if (hud.celebrateTimer) clearTimeout(hud.celebrateTimer);
      hud.celebrateTimer = setTimeout(() => {
        hud.celebrateTimer = null;
        updatePetPoseDom();
      }, ms + 30);
      updatePetPoseDom();
    }
    function pickRandomDialogue() {
      const { conv, fiveH, weekly } = getQuotaMetrics();
      const custom = Array.isArray(hud.prefs.customDialogues) ? hud.prefs.customDialogues : [];
      const pool = [...custom, ...BUILTIN_DIALOGUES];
      let chosen = pool[Math.floor(Math.random() * pool.length)] || '龙角要轻轻摸。♥';
      if (pool.length > 1 && chosen === hud.lastDialogueText) {
        chosen = pool[(pool.indexOf(chosen) + 1) % pool.length];
      }
      hud.lastDialogueText = chosen;

      const ctxPct = conv && conv.contextPct !== null && conv.contextPct !== undefined ? String(conv.contextPct) : '0';
      const q5h = fiveH && typeof fiveH.remainingPct === 'number' ? String(fiveH.remainingPct) : '—';
      const qWeek = weekly && typeof weekly.remainingPct === 'number' ? String(weekly.remainingPct) : '—';
      return String(chosen).replaceAll('{pat}',p.pat).replaceAll('{turns}',d.turns||0).replaceAll('{context}',usage()).replaceAll('{total}',fmt(d.total)).replaceAll('{five}',left('five')).replaceAll('{week}',left('week'))
        .replace(/\{quota_5h\}/g, q5h)
        .replace(/\{quota_week\}/g, qWeek)
        .replace(/\{ctx_pct\}/g, ctxPct)
        .replace(/\{ctx_used\}/g, conv ? fmtTok(conv.contextTokens) : '0')
        .replace(/\{ctx_max\}/g, conv && conv.contextMaxTokens ? fmtTok(conv.contextMaxTokens) : '?')
        .replace(/\{tokens\}/g, conv ? fmtTok(conv.totalTokens) : '0')
        .replace(/\{model\}/g, (conv && conv.modelLabel) || 'Gemini');
    }
    // Fit the real rendered rows, including long reset times and large fonts.
    function fitThought(hit) {
      if (!hit.clientHeight || !hit.clientWidth) return;
      let scale = p.bubble / 13;
      for(let i=0;i<14;i++){
        hit.style.setProperty('--gn-bubble-font-scale',String(scale));
        const clipped = hit.scrollHeight > hit.clientHeight || hit.scrollWidth > hit.clientWidth ||
          [...hit.querySelectorAll('.gn-th-bar-meta')].some(row=>row.scrollWidth>row.clientWidth);
        if (!clipped || scale<=0.55) break;
        scale=Math.max(0.55,scale*0.91);
      }
    }
    function renderThoughtBubbleContent(withFade = false) {
      const root = gn;
      if (!root) return;
      root.classList.toggle('is-bubble-open', hud.bubbleStage > 0);
      root.classList.toggle('is-turn-done', hud.bubbleStage === 3);
      root.classList.toggle('is-bubble-passthrough', hud.bubbleStage === 4);
      const hit = root.querySelector('.gn-thought-hit');
      if (hud.bubbleStage === 0) {
        clearBubbleFadeTimer();
        if (hit) hit.classList.remove('is-fading');
        return;
      }
      if (!hit) return;

      const buildInner = () => {
        const { conv, activeGrp, fiveH, weekly } = getQuotaMetrics();
        if (hud.bubbleStage === 1) {
          const grpShort = activeGrp ? String(activeGrp.label || 'Gemini').replace(/\s*models?\s*/gi, '').trim() : 'Gemini';
          if (hud.prefs.bubbleStyle !== 'bars') {
            const rem5 = fiveH && typeof fiveH.remainingPct === 'number' ? Math.max(0, Math.min(100, fiveH.remainingPct)) : null;
            const remWeek = weekly && typeof weekly.remainingPct === 'number' ? Math.max(0, Math.min(100, weekly.remainingPct)) : null;
            let heroGrad = 'linear-gradient(135deg, #4338ca, #6366f1)';
            let heroGlow = 'rgba(99, 102, 241, 0.22)';
            let heroSolid = '#4338ca';
            if (rem5 !== null) {
              if (rem5 <= 15) {
                heroGrad = 'linear-gradient(135deg, #dc2626, #f43f5e)';
                heroGlow = 'rgba(239, 68, 68, 0.26)';
                heroSolid = '#dc2626';
              } else if (rem5 <= 35) {
                heroGrad = 'linear-gradient(135deg, #d97706, #f59e0b)';
                heroGlow = 'rgba(245, 158, 11, 0.26)';
                heroSolid = '#d97706';
              } else {
                heroGrad = 'linear-gradient(135deg, #059669, #10b981 55%, #0d9488)';
                heroGlow = 'rgba(16, 185, 129, 0.25)';
                heroSolid = '#059669';
              }
            }
            const heroHtml = rem5 !== null
              ? `<div class="gn-th-q-hero" style="color:${heroSolid};--gn-hero-grad:${heroGrad};--gn-hero-glow:${heroGlow};"><span class="gn-th-q-prefix">剩</span><span class="gn-th-q-num">${esc(rem5)}</span><span class="gn-th-q-unit">%</span></div>`
              : `<div class="gn-th-q-hero" style="color:${heroSolid};--gn-hero-grad:${heroGrad};--gn-hero-glow:${heroGlow};"><span class="gn-th-q-num" style="font-size:calc(20px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));">${esc('待更新')}</span></div>`;
            const barHtml = rem5 !== null
              ? `<div class="gn-th-q-bar"><div class="gn-th-q-bar-fill" style="width:${rem5}%;background:${heroGrad};"></div></div>`
              : '';
            const weekCol = remWeek !== null ? pctColor(remWeek, true) : '#94a3b8';
            const weekHtml = remWeek !== null
              ? `<div class="gn-th-q-week"><span class="gn-th-q-dot" style="background:${weekCol};box-shadow:0 0 6px ${weekCol};"></span><span>周剩余</span><span class="gn-th-q-week-val">${esc(remWeek)}%</span></div>`
              : '<div class="gn-th-q-week">周剩余 待更新</div>';
            return `
              <div class="gn-th-quota-card">
                <div class="gn-th-q-eyebrow"><span class="gn-th-q-logo" aria-hidden="true"></span><span>${esc(grpShort)} 5h 额度</span></div>
                ${heroHtml}
                ${barHtml}
                ${weekHtml}
              </div>
            `;
          }

          const rem5 = fiveH && typeof fiveH.remainingPct === 'number' ? Math.max(0, Math.min(100, fiveH.remainingPct)) : null;
          const remWeek = weekly && typeof weekly.remainingPct === 'number' ? Math.max(0, Math.min(100, weekly.remainingPct)) : null;
          const ctxPct = conv && typeof conv.contextPct === 'number' ? Math.max(0, Math.min(100, conv.contextPct)) : null;
          const reset5Compact = fiveH ? fmtResetCompact(fiveH.resetMs || fiveH.resetAtIso || fiveH.resetAtMs) : '';
          const resetWeekCompact = weekly ? fmtResetCompact(weekly.resetMs || weekly.resetAtIso || weekly.resetAtMs) : '';

          const renderBarRow = (label, pct, rightText, fillCol) => {
            const w = pct !== null ? pct : 0;
            return `
              <div class="gn-th-bar-row">
                <div class="gn-th-bar-meta">
                  <span>${esc(label)}</span>
                  <span style="color:#000000;">${esc(rightText)}</span>
                </div>
                <div class="gn-th-bar-track">
                  <div class="gn-th-bar-fill" style="width:${w}%;background:${fillCol};"></div>
                </div>
              </div>
            `;
          };

          const col5h = rem5 !== null ? pctColor(rem5, true) : '#94a3b8';
          const text5h = rem5 !== null ? `剩 ${rem5}%${reset5Compact ? ` · ${reset5Compact}` : ''}` : '待更新';
          const colWeek = remWeek !== null ? pctColor(remWeek, true) : '#94a3b8';
          const textWeek = remWeek !== null ? `剩 ${remWeek}%${resetWeekCompact ? ` · ${resetWeekCompact}` : ''}` : '待更新';
          const colCtx = ctxPct === null ? '#94a3b8' : (ctxPct >= 80 ? '#ef4444' : (ctxPct >= 55 ? '#f59e0b' : '#3b82f6'));
          const textCtx = conv && ctxPct !== null
            ? `${ctxPct}% (${fmtTok(conv.contextTokens)}/${conv.contextMaxTokens ? fmtTok(conv.contextMaxTokens) : '?'})`
            : '暂无对话';
          const tokStr = conv ? `已用 ${fmtTok(conv.totalTokens)} tok` : '已用 -- tok';
          const tokOpacity = conv ? '1' : '0.45';

          return `
            <div class="gn-th-bars">
              ${renderBarRow('5h 额度', rem5, text5h, col5h)}
              ${renderBarRow('周额度', remWeek, textWeek, colWeek)}
              ${renderBarRow('上下文', ctxPct, textCtx, colCtx)}
            </div>
            <div class="gn-th-hint" style="color:#000000;opacity:${tokOpacity};margin-top:calc(2px * var(--gn-bubble-scale, 1));font-size:calc(9.5px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));line-height:1.1;min-height:calc(11px * var(--gn-bubble-scale, 1) * var(--gn-bubble-font-scale, 1));">${esc(tokStr)}</div>
          `;
        }
        if (hud.bubbleStage === 3 && hud.turnSummary) {
          const ts = hud.turnSummary;
          const used=ts.delta?.[0];
          // Subtracting two percentages can put an exact 0.1 just below the threshold.
          const hasDelta = Number.isFinite(used) && used >= 0;
          const heroText = !hasDelta ? '额度 —%'
            : used < 0.1 - 1e-12 ? '额度 <0.1%' : `额度 ${+used.toFixed(2)}%`;
          const tokens = Number.isFinite(ts.turn_tokens) ? `+${fmtTok(ts.turn_tokens)} tok` : '—';
          const context = conv.contextPct === null ? '—' : `${conv.contextPct}%`;
          const rawTurnSec = Number(hud.prefs.turnCostAutoHideSec);
          const turnSec = Number.isFinite(rawTurnSec) ? (rawTurnSec <= 0 ? 0 : Math.min(60, Math.round(rawTurnSec))) : 10;
          const turnHint = turnSec <= 0 ? '手动点击关闭' : `${turnSec}秒后自动关闭 · 点击关闭`;
          return `
            <div class="gn-th-label">对话完成 · ${esc(activeGrp.label)}</div>
            <div class="gn-th-hero" title="${hasDelta?'本轮 5h 总额度消耗（按账户读数差计算）':'缺少同一周期的可比额度读数'}">${esc(heroText)}</div>
            <div class="gn-th-sub">5h 剩 ${esc(left('five'))} · 周剩 ${esc(left('week'))}</div>
            <div class="gn-th-sub">本轮 ${esc(tokens)} · 上下文 ${esc(context)}</div>
            <div class="gn-th-hint">${esc(turnHint)}</div>
          `;
        }
        if (hud.bubbleStage === 4 && hud.activeReview) {
          const r = hud.activeReview;
          const headText = r.extraCount > 0 ? `⚠️ 待确认 (${r.extraCount + 1}个项目)` : '⚠️ 审查确认提醒';
          const detailParts = [r.label || '审查需求待确认'];
          if (r.convTitle && r.convTitle !== r.projectName) {
            detailParts.push(r.convTitle.slice(0, 18));
          }
          return `
            <div class="gn-th-label" style="color:#d97706;">${esc(headText)}</div>
            <div class="gn-th-proj" title="${esc(r.projectName)}">【${esc(r.projectName || '当前项目')}】</div>
            <div class="gn-th-sub" style="color:#1e293b;font-weight:800;">请求主人确认啦！</div>
            <div class="gn-th-sub">${esc(detailParts.join(' · '))}</div>
            <div class="gn-th-hint">4秒后自动收起 · 不遮挡点击</div>
          `;
        }
        const text = hud.currentDialogue || pickRandomDialogue();
        hud.currentDialogue = text;
        return `
          <div class="gn-th-line">${esc(text)}</div>
        `;
      };

      const nextHtml = buildInner();
      clearBubbleFadeTimer();
      hit.classList.remove('is-fading');
      if (hit.__gnHtml !== nextHtml) {
        hit.__gnHtml = nextHtml;
        hit.innerHTML = nextHtml;
        fitThought(hit);
        if (withFade) {
          hit.classList.add('is-fading');
          void hit.offsetWidth;
          hit.classList.remove('is-fading');
        }
      }
    }
    function spawnParticles(clientX, clientY, isCombo) {
      if (!root) return;
      const glyphs = isCombo ? ['✦', '♥', '✨', '♪', '★'] : ['><', '✦', '♥'];
      const colors = ['#a78bfa', '#f472b6', '#60a5fa', '#fbbf24'];
      const count = isCombo ? 6 : 3;
      for (let i = 0; i < count; i++) {
        const el = document.createElement('span');
        el.className = 'gn-particle';
        el.textContent = glyphs[(i + Math.floor(Math.random() * glyphs.length)) % glyphs.length];
        el.style.color = colors[(i + Math.floor(Math.random() * colors.length)) % colors.length];
        el.style.left = `${Math.round(clientX + (Math.random() - 0.5) * 44)}px`;
        el.style.top = `${Math.round(clientY - 12 + (Math.random() - 0.5) * 20)}px`;
        root.appendChild(el);
        setTimeout(() => {
          try { el.remove(); } catch {}
        }, 950);
      }
    }
    function handleCharacterLeftClick(e) {
      const now = Date.now();
      if (now - hud.lastPokeAt <= 1600) {
        hud.pokeCombo += 1;
      } else {
        hud.pokeCombo = 1;
      }
      hud.lastPokeAt = now;

      const isCombo = hud.pokeCombo >= 3;
      if (isCombo) {
        hud.pokeCombo = 0;
        hud.pokeUntil = 0;
        triggerCelebrate(2200);
      } else {
        hud.pokeUntil = now + 1150;
        if (hud.pokeTimer) clearTimeout(hud.pokeTimer);
        hud.pokeTimer = setTimeout(() => {
          hud.pokeTimer = null;
          updatePetPoseDom();
        }, 1170);
      }

      playPokeReleaseSound(isCombo);

      const nextPat = (hud.prefs.patCount || 0) + 1;
      hud.prefs.patCount = nextPat;
      save();

      const root = gn;
      const rect = root ? root.getBoundingClientRect() : null;
      const px = e && Number.isFinite(e.clientX) ? e.clientX : (rect ? rect.left + rect.width * 0.5 : window.innerWidth - 60);
      const py = e && Number.isFinite(e.clientY) ? e.clientY : (rect ? rect.top + rect.height * 0.3 : window.innerHeight - 90);
      spawnParticles(px, py, isCombo);

      // Left-click character cycles: Closed/Alert/TurnEnd -> Stage 1 (Quota) -> Stage 2 (Dialogue) -> Closed
      clearTurnBubbleTimer();
      clearReviewBubbleTimer();
      clearPokeBubbleTimer();
      hud.turnSummary = null;
      if (hud.panelMode) {
        hud.panelMode = '';
        syncPanelVisibility();
      }
      if (hud.bubbleStage === 1) {
        hud.bubbleStage = 2;
        hud.currentDialogue = pickRandomDialogue();
        updatePetPoseDom();
        renderThoughtBubbleContent(true);
        schedulePokeBubbleAutoHide();
      } else if (hud.bubbleStage === 2) {
        hud.bubbleStage = 0;
        hud.currentDialogue = '';
        updatePetPoseDom();
        renderThoughtBubbleContent(false);
      } else {
        const wasOpen = hud.bubbleStage > 0;
        hud.bubbleStage = 1;
        hud.currentDialogue = '';
        updatePetPoseDom();
        renderThoughtBubbleContent(wasOpen);
        schedulePokeBubbleAutoHide();
        refreshTelemetry(true);
      }
    }
    function handleBubbleLeftClick(e) {
      e.stopPropagation();
      if (hud.bubbleStage === 4) {
        return;
      }
      clearTurnBubbleTimer();
      clearReviewBubbleTimer();
      clearPokeBubbleTimer();
      if (hud.bubbleStage === 1) {
        hud.bubbleStage = 2;
        hud.currentDialogue = pickRandomDialogue();
        renderThoughtBubbleContent(true);
        schedulePokeBubbleAutoHide();
      } else {
        hud.bubbleStage = 0;
        hud.currentDialogue = '';
        hud.turnSummary = null;
        renderThoughtBubbleContent(false);
      }
    }
 pet.onpointerdown=e=>{
   if(e.button!==0||drag)return;
   pet.setPointerCapture(e.pointerId);drag={id:e.pointerId,x:e.clientX,y:e.clientY,X,Y,t:Date.now()};pet.classList.add('is-pressed');sound('press')
 };
 pet.onpointermove=e=>{
   if(!drag||drag.id!==e.pointerId)return;
   const dx=e.clientX-drag.x,dy=e.clientY-drag.y;
   if(!drag.moved&&Math.hypot(dx,dy)<5)return;
   drag.moved=true;pet.classList.add('drag');pet.classList.remove('is-pressed');move(drag.X+dx,drag.Y+dy)
 };
 function up(e){
   if(!drag||drag.id!==e.pointerId)return;
   const a=drag;drag=null;pet.classList.remove('is-pressed','drag');
   if(e.type!=='pointerup'){place();return}
   if(!a.moved&&Date.now()-a.t<750){poke(e.clientX,e.clientY);return}
   const x=X+S/2,y=Y+S/2;
   p.x=x>W*.72?1:x<W*.25?0:X/Math.max(1,W-S);
   p.y=y>H*.75?1:y<H*.25?36/Math.max(36,H-S):Y/Math.max(1,H-S);
   const ox=X,oy=Y;save();place();
   if(!matchMedia('(prefers-reduced-motion: reduce)').matches)gn.animate([{transform:'translate('+(ox-X)+'px,'+(oy-Y)+'px)'},{transform:'none'}],{duration:185,easing:'ease-out'})
 }
 pet.onpointerup=pet.onpointercancel=pet.onlostpointercapture=up;
 pet.onclick=e=>{if(!e.detail)poke(X+S/2,Y+S/2)};
 pet.oncontextmenu=e=>{e.preventDefault();openPanel(mode?'':'card')};
 function inspect(){openPanel('');show('');bar.shadowRoot.querySelector('summary').click()}
 pet.onauxclick=e=>{if(e.button===1&&p.middle){e.preventDefault();inspect()}};
 q('#inspect').onclick=inspect;q('#close').onclick=()=>openPanel('');
 q('#prefs').onclick=()=>openPanel(mode==='settings'?'card':'settings');
 function add(parent,tag,text){const el=document.createElement(tag);el.textContent=text;parent.append(el);return el}
 function info(){
   body.replaceChildren();
   const row=(k,v)=>{const r=add(body,'div','');r.className='row';add(r,'span',k);add(r,'strong',v)};
   add(body,'small',(d.fallback?'最近活跃 · ':'')+(d.model||'Codex')+' · '+(waiting?'等待确认':d.state==='busy'?'思考中':'待机'));
   for(const k of ['five','week']){
     row(k==='five'?'5 小时剩余':'每周剩余',left(k));const m=add(body,'meter','');m.max=100;m.value=left(k)==='待更新'?0:d[k]||0;add(body,'small',reset(k).replace(' · ',''))
   }
   row('上下文',usage());row('累计用量',fmt(d.total)+' tok');row('本轮',fmt(d.turn_tokens)+' tok');row('缓存命中',pc(100*d.cached/d.input));row('摸头次数',p.pat)
 }
 function prefs(){
   body.replaceChildren();
   const ctl=(id,text,range)=>{
     const l=add(body,'label',text),input=add(l,Array.isArray(range)&&typeof range[0]==='string'?'select':'input','');
     if(input.tagName==='SELECT'){range.forEach((v,i)=>input.add(new Option(['冰晶','弹簧','小鸭','静音'][i],v)));input.value=p[id]}
     else if(range){input.type='range';input.min=range[0];input.max=range[1];input.step=range[2]||1;input.value=p[id];l.firstChild.data=text+' '+p[id]}
     else{input.type='checkbox';input.checked=p[id]}
     input.oninput=()=>{p[id]=input.type==='checkbox'?input.checked:input.type==='range'?+input.value:input.value;if(input.type==='range')l.firstChild.data=text+' '+p[id];apply()}
   };
   ctl('size','挂件大小',[64,256]);ctl('alpha','不透明度 %',[20,100]);ctl('scale','气泡大小 %',[65,160]);ctl('bubble','气泡字号',[10,22]);ctl('edge','侧边留白',[0,60]);
   ctl('secs','气泡秒数 · 0 常驻',[0,30]);ctl('finish','完成秒数 · 0 常驻',[0,60]);ctl('progress','切换为三行进度条');ctl('avoid','避让侧栏');ctl('middle','中键打开观察窗');ctl('complete','完成播报');ctl('review','确认提醒');ctl('blink','自动眨眼');ctl('sound','音效',['frost','boing','duck','off']);ctl('volume','音量 %',[0,100]);
   const text=add(body,'textarea','');text.placeholder='自定义台词，每行一句';text.value=p.words;text.onchange=()=>{p.words=text.value.slice(0,4000);save()};
   add(body,'small','支持 {model} {turns} {five} {week} {context} {total} {pat}');
   const files=add(body,'details','');add(files,'summary','替换表情和音效');
   [...frames,'sound-press','sound-release','sound-combo_chime','sound-review_alert'].forEach((id,i)=>{
     const l=add(files,'label',['待机','思考','被戳','完成','等待','眨眼','按下','松开','庆祝','提醒'][i]);
     const input=add(l,'input','');input.type='file';input.accept=i<6?'image/png,image/webp':'audio/wav,audio/wave,audio/x-wav,audio/mpeg,audio/mp3,audio/ogg,.wav,.mp3,.ogg';
     const change=async file=>{
       const validExt=i<6?/\.(png|webp)$/i.test(file?.name||''):/\.(wav|mp3|ogg)$/i.test(file?.name||'');
       const validType=file&&input.accept.split(',').includes(file.type);
       if(file&&(file.size>4194304||(!validType&&!validExt))){input.value='';return note.textContent='请选用支持的格式，单个文件不超过 4 MB'}
       try{await dbAsset(id,file);useFile(id,file);note.textContent='已保存'}catch{note.textContent='无法保存文件'}
     };
     input.onchange=()=>{if(input.files[0])change(input.files[0])};add(l,'button','还原').onclick=e=>{e.preventDefault();input.value='';change(null)}
   });
   const note=add(files,'small','仅在此设备保存');
   const reset=add(body,'button','恢复右下角');reset.onclick=()=>{p.x=p.y=1;p.edge=0;apply();prefs()};
   add(body,'button','隐藏桌宠').onclick=()=>{p.enabled=false;apply();openPanel('')};
   const license=add(body,'details','');add(license,'summary','素材与许可');add(license,'small','白龙娘形象参考 EntropyTea/gpt-white-dragon-pet。动作与音效来自 antigravity-observer。\n'+(assets?.license||''))
 }
 function openPanel(k){
   mode=k;panel.hidden=!k;gn.classList.toggle('is-panel-open',!!k);if(!k)return;
   show('');q('header span').textContent=k==='card'?'白龙娘 · 会话用量':'白龙娘 · 挂件设置';q('#prefs').textContent=k==='card'?'挂件设置':'返回';
   if(k==='card')info();else prefs();panel.scrollTop=0;place()
 }
 const toggle=document.createElement('button');toggle.type='button';bar.shadowRoot.querySelector('.settings').append(toggle);
 toggle.onclick=()=>{p.enabled=!p.enabled;apply()};
 function apply(){
   toggle.textContent=p.enabled?'隐藏桌宠':'显示桌宠';gn.style.setProperty('--gn-bubble-font-scale',String(p.bubble/13));
   pet.hidden=gn.hidden=!p.enabled||!assets;save();place();
   if(!p.enabled){show('');openPanel('')}
 }
 function detectReview(){
   const nodes=document.querySelectorAll('[data-testid*="approval"],[data-testid*="request-user-input"],[role=alertdialog]');
   return Array.from(nodes).some(n=>n.getClientRects().length&&n.querySelector('button')&&/批准|同意|允许|确认|Approve|Allow|permission|Submit/i.test(n.textContent))
 }
 function tick(){
   host.hidden=!bar.isConnected||!!bar.modal.open||!p.enabled;
   if(host.hidden||!assets)return;
   const now=Date.now(),review=p.review&&(detectReview()||(d.state==='wait'&&now-Date.parse(d.stamp)<120000));
   if(review!==waiting){waiting=review;if(review){sound('review_alert');if(!mode)show('review')}else if(stage==='review')show('')}
   if(p.blink&&now>=nextBlink){blink=now+145;nextBlink=now+3600+Math.random()*3800}
   
   visual(now);announceFinish();place();
 }
 let pendingFinish=null;
 const announced=new Map();
 function announceFinish(){
   if(!pendingFinish)return;
   if(pendingFinish!==d.completed_at||d.state!=='complete'||Date.now()-Date.parse(pendingFinish)>30000||!p.complete||!p.enabled){pendingFinish=null;return}
   if(host.hidden||!assets||mode||waiting||composerBusy)return;
   announced.set(d.thread_id,pendingFinish);
   if(announced.size>64)announced.delete(announced.keys().next().value);
   pendingFinish=null;
   until=0;triggerCelebrate(2400);show('done');sound('combo_chime')
 }
 function update(data){
   if(!data)return;
   const same=d.thread_id&&data.thread_id===d.thread_id;
   const ended=same&&data.state==='complete'&&data.completed_at&&data.completed_at!==d.completed_at&&Date.now()-Date.parse(data.completed_at)<30000;
   d=data;if(!same){pendingFinish=null;hud.pokeCombo=0;if(stage)show('');joy=until=0;waiting=false}
   if(ended&&waiting){waiting=false;if(stage==="review")show("")}
   if(ended && announced.get(data.thread_id)!==data.completed_at)pendingFinish=data.completed_at;
   if(d.state==='busy'){pendingFinish=null;joy=0;if(stage==='done')show('')}
   if(stage==='done'&&d.completed_at===hud.turnSummary?.completed_at){
     hud.turnSummary=d; bubbleText()
   }
   if(mode==='card')info();if(stage==='info')bubbleText();tick()
 }
 listen(window,'resize',place);listen(document,'pointerdown',e=>{if(!e.composedPath().includes(host)&&mode)openPanel('')});
 listen(document,'keydown',e=>{if(e.key==='Escape'){openPanel('');show('')}});
 document.body.append(host);apply();
 let loading=false,retry=0;
 async function load(){
   if(loading||assets||!alive||Date.now()<retry)return;loading=true;retry=Date.now()+8000;
   try{
     const res=await readStats('observer-white-dragon-v1');if(!alive||!res?.pet_assets)return;
     assets=JSON.parse(res.pet_assets);
     if(!frames.every(k=>typeof assets?.[k]==='string'))throw new Error('Missing dragon frames');
     for(const k of frames){const img=add(pose,'img','');img.src=assets[k];img.alt='';img.draggable=false;img.className='gn-frame';img.dataset.frame=k;images[k]=img}
     for(const k of [...frames,'sound-press','sound-release','sound-combo_chime','sound-review_alert'])dbAsset(k).then(f=>{if(alive&&f)useFile(k,f)}).catch(()=>{});
     apply();tick()
   }catch{
     assets=null;
     pose.replaceChildren();
   }finally{loading=false}
 }
 load();const timer=setInterval(()=>{if(!assets){load();return}if(!host.hidden)visual();},100),slow=setInterval(()=>{tick();if(stage==='info')bubbleText()},650);
 return {update,stop(){alive=false;controller.abort();clearInterval(timer);clearInterval(slow);clearReviewBubbleTimer();clearPokeBubbleTimer();clearTurnBubbleTimer();clearBubbleFadeTimer();clearTimeout(hud.pokeTimer);clearTimeout(hud.celebrateTimer);if(audio)audio.pause();for(const url of Object.values(custom))URL.revokeObjectURL(url);host.remove();toggle.remove()}}
}

  const bar = document.createElement(TAG);
  bar.setAttribute("data-codex-observer", "true");

  const dragon=mountDragon(bar,readStats);
  // An empty bridge ID selects the most recent rollout, even in another window.
  // Request an unmatched ID for account data and never inherit session counters.
  function blankChat(d = {}) {
    const {five, week, five_reset, week_reset, live_quota_at, recent, titles} = d || {};
    return {five, week, five_reset, week_reset, live_quota_at, recent, titles,
      newChat:true, turns:0, steps:0, total:0, input:0, cached:0, output:0,
      reasoning:0, turn_tokens:0, used:0, speed:0, compactions:0, state:'idle'};
  }

  let activeThread = null;
  let generation = 0;
  let disposed = false;
  let pending = false;
  let due = 0;
  const POLL_INTERVAL = 800;

  function sync() {
    if (disposed) return;
    // Even an interrupted bridge must not leave an expired reading on screen.
    const current=bar.data;
    if(current&&['five','week'].some(k=>current[k+'_reset']&&current[k+'_reset']<=Date.now()/1000&&Number.isFinite(current[k]))){
      const clean={...current};
      for(const k of ['five','week'])if(clean[k+'_reset']&&clean[k+'_reset']<=Date.now()/1000){
        clean[k]=null;clean[k+'_reset']=null;
      }
      bar.update(clean);dragon.update(clean);
    }
    const found = findComposerSlot();
    if (!found) {
      if (bar.isConnected) bar.remove();
      return;
    }

    const slot = found.parent;
    const id = detectThreadId(slot);

    if (activeThread !== id) {
      const sameResolved =
        Boolean(id) &&
        Boolean(bar.data?.thread_id) &&
        bar.data.thread_id.toLowerCase() === id.toLowerCase();
      generation++;
      activeThread = id;
      pending = false;
      due = 0;
      if (!sameResolved) {
        if (bar.modal?.open) bar.modal.close();
        const initial = id ? {} : blankChat(bar.data);
        bar.update(initial);
        dragon.update(initial);
        const details = bar.shadowRoot?.querySelector("details");
        if (details) details.open = false;
      }
    }

    if (bar.parentElement !== slot || slot.lastElementChild !== bar) {
      slot.appendChild(bar);
    }

    if (pending || performance.now() < due) return;
    pending = true;
    const myGen = generation;
    readStats(id || "observer-new-chat")
      .then((data) => {
        if (disposed || myGen !== generation) return;
        if(!data)return;
        if (!id) data = blankChat(data);
        dragon.update(data);
        bar.update(data);
      })
      .catch(() => {})
      .finally(() => {
        if (myGen === generation) {
          pending = false;
          due = performance.now() + POLL_INTERVAL;
        }
      });
  }

  const observer = new MutationObserver(() => {
    if (!disposed) sync();
  });
  observer.observe(document.documentElement, {
    childList: true,
    subtree: true,
    attributes: true,
    attributeFilter: ["hidden", "inert", "aria-hidden", "data-codex-composer-root"],
  });

  const timer = setInterval(sync, 400);
  sync();

  window.__codexObserverInstalled = true;
  window.__codexObserverCleanup = () => {
    disposed = true;
    generation++;
    clearInterval(timer);
    observer.disconnect();dragon.stop();
    for (const callback of window.__codexObserverCallbacks.values()) callback(null);
    window.__codexObserverCallbacks.clear();
    bar.remove();
    window.__codexObserverInstalled = false;
  };
})();
