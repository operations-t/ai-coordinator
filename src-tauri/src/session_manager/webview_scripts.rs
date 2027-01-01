#[cfg(any(desktop, target_os = "android"))]
use super::*;

#[cfg(desktop)]
pub(super) const PROTOCOL_CAPTURE_INIT_JS: &str = r#"(() => {
  try {
    if (window !== window.top) return;
    if (window.__maamProtoCaptureInstalled) return;
    window.__maamProtoCaptureInstalled = true;
    window.__maamProtoCaptureLogs = window.__maamProtoCaptureLogs || [];
    window.__maamProtoScriptHints = window.__maamProtoScriptHints || [];
    const SENSITIVE_KEY_RE = /(cookie|authorization|x-csrf-token|csrf|password|passwd|apikey|api_key|secret|\btoken\b|session_token|refresh_token|access_token|jwt|bearer)/i;
    const SENSITIVE_URL_RE = /\/secrets(?:\/|\?|$)/i;
    const IGNORE_URL_RE = /google-analytics|googletagmanager|\/_mp\/|\/cdn-cgi\/rum|\/otlp\/|\/pixel\/|\/_next\/static\/|\/assets\/|\.(?:js|css|png|jpg|jpeg|svg|gif|webp|woff2?|ico|map)(?:\?|$)/i;
    const redactVal = (val, depth = 0) => {
      if (depth > 4 || val == null) return val;
      if (Array.isArray(val)) return val.slice(0, 20).map((x) => redactVal(x, depth + 1));
      if (typeof val === 'object') {
        const out = {};
        for (const [k, v] of Object.entries(val)) {
          out[k] = SENSITIVE_KEY_RE.test(k) ? '***REDACTED***' : redactVal(v, depth + 1);
        }
        return out;
      }
      return typeof val === 'string' && val.length > 800 ? val.slice(0, 800) + '...' : val;
    };
    const summarizeBody = (body) => {
      if (body == null) return null;
      try {
        if (typeof body === 'string') {
          const trimmed = body.trim();
          if (trimmed.startsWith('{') || trimmed.startsWith('[')) {
            return redactVal(JSON.parse(trimmed));
          }
          return trimmed.slice(0, 2500);
        }
        if (typeof FormData !== 'undefined' && body instanceof FormData) {
          const fields = [];
          for (const [k, v] of body.entries()) {
            if (typeof File !== 'undefined' && v instanceof File) {
              fields.push({ key: k, kind: 'file', fileName: v.name, mime: v.type, size: v.size });
            } else {
              fields.push({ key: k, kind: 'text', value: String(v).slice(0, 400) });
            }
          }
          return { formData: fields };
        }
        if (typeof URLSearchParams !== 'undefined' && body instanceof URLSearchParams) {
          return { searchParams: body.toString().slice(0, 2000) };
        }
        if (body instanceof ArrayBuffer || ArrayBuffer.isView(body)) {
          return { binaryBytes: body.byteLength };
        }
        if (typeof Blob !== 'undefined' && body instanceof Blob) {
          return { blobBytes: body.size, mime: body.type || '' };
        }
      } catch (_) {}
      return String(body).slice(0, 600);
    };
    const pushLog = (entry) => {
      if (window.__maamProtoCapture !== true) return;
      try {
        const arr = window.__maamProtoCaptureLogs || (window.__maamProtoCaptureLogs = []);
        arr.push(Object.assign({ ts: Date.now(), page: location.href.slice(0, 180) }, entry));
        if (arr.length > 150) arr.shift();
      } catch (_) {}
    };
    window.__maamProtoCaptureReset = () => {
      window.__maamProtoCaptureLogs = [];
      window.__maamProtoScriptHints = [];
    };

    window.__maamInstallProtoCaptureHooks = () => {
      if (window.__maamProtoCaptureHooksInstalled) return;
      window.__maamProtoCaptureHooksInstalled = true;

      if (typeof window.fetch === 'function') {
        const prevFetch = window.fetch.bind(window);
        window.fetch = function(input, init) {
          const p = prevFetch(input, init);
          try {
            if (window.__maamProtoCapture === true) {
              const url = typeof input === 'string' ? input : (input && input.url ? String(input.url) : '');
              if (url && !IGNORE_URL_RE.test(url)) {
                const method = ((init && init.method) || (input && input.method) || 'GET').toUpperCase();
                const isSensitiveUrl = SENSITIVE_URL_RE.test(url);
                const reqBody = isSensitiveUrl ? '***REDACTED***' : summarizeBody(init && init.body);
                p.then((resp) => {
                  try {
                    if (!resp || resp.bodyUsed) return;
                    const ct = (resp.headers && resp.headers.get && (resp.headers.get('content-type') || '')) || '';
                    if (isSensitiveUrl) {
                      pushLog({ kind: 'fetch', method, url: url.slice(0, 320), reqBody, status: resp.status, ct, resBody: '***REDACTED***' });
                    } else if (resp.clone && !ct.includes('event-stream') && !ct.includes('ndjson') && (ct.includes('json') || ct.includes('text') || !ct)) {
                      resp.clone().text().then((txt) => {
                        let resPreview = txt.slice(0, 2500);
                        if (ct.includes('json')) {
                          try { resPreview = redactVal(JSON.parse(txt)); } catch (_) {}
                        }
                        pushLog({ kind: 'fetch', method, url: url.slice(0, 320), reqBody, status: resp.status, ct, resBody: resPreview });
                      }).catch(() => {
                        pushLog({ kind: 'fetch', method, url: url.slice(0, 320), reqBody, status: resp.status, ct });
                      });
                    } else {
                      pushLog({ kind: 'fetch', method, url: url.slice(0, 320), reqBody, status: resp.status, ct });
                    }
                  } catch (_) {}
                }).catch((err) => {
                  pushLog({ kind: 'fetch_err', method, url: url.slice(0, 320), reqBody, error: String(err).slice(0, 240) });
                });
              }
            }
          } catch (_) {}
          return p;
        };
      }

      if (typeof XMLHttpRequest !== 'undefined' && XMLHttpRequest.prototype) {
        const origOpen = XMLHttpRequest.prototype.open;
        const origSend = XMLHttpRequest.prototype.send;
        XMLHttpRequest.prototype.open = function(method, url) {
          try {
            this.__maamCap = { method: String(method || 'GET').toUpperCase(), url: String(url || '') };
          } catch (_) {}
          return origOpen.apply(this, arguments);
        };
        XMLHttpRequest.prototype.send = function(body) {
          try {
            if (window.__maamProtoCapture === true && this.__maamCap && !IGNORE_URL_RE.test(this.__maamCap.url)) {
              const isSensitiveUrl = SENSITIVE_URL_RE.test(this.__maamCap.url);
              const meta = { kind: 'xhr', method: this.__maamCap.method, url: this.__maamCap.url.slice(0, 320), reqBody: isSensitiveUrl ? '***REDACTED***' : summarizeBody(body) };
              this.addEventListener('loadend', () => {
                try {
                  let resPreview = '';
                  if (isSensitiveUrl) {
                    resPreview = '***REDACTED***';
                  } else if (typeof this.responseText === 'string') {
                    resPreview = this.responseText.slice(0, 2500);
                  }
                  pushLog(Object.assign({}, meta, { status: this.status, resBody: resPreview }));
                } catch (_) {}
              }, { once: true });
            }
          } catch (_) {}
          return origSend.apply(this, arguments);
        };
      }

      const capHost = (location.hostname || '').toLowerCase();
      const skipProtoWsHook = ['muse.ai','museai.com','metaaivm.com','ecto1usercontent.com','metaaiusercontent.com','meta-agents-apps.workers.dev','d2wd4rtwmj1kpu.cloudfront.net','hatch.ai','meta.ai','meta.com','hark.com','hark.ai','e2b.dev','e2b.app','daytona.io','browserbase.com','livekit.cloud','novnc.com'].some((d) => capHost === d || capHost.endsWith('.' + d));
      if (!skipProtoWsHook && typeof window.WebSocket === 'function') {
        const PrevWS = window.WebSocket;
        const origWsSend = PrevWS.prototype.send;
        PrevWS.prototype.send = function(data) {
          try {
            if (window.__maamProtoCapture === true) {
              const url = String(this.url || '').slice(0, 200);
              if (!IGNORE_URL_RE.test(url)) {
                if (typeof data === 'string') {
                  pushLog({ kind: 'ws_send', url, text: data.slice(0, 2500) });
                } else if (data && (data instanceof ArrayBuffer || ArrayBuffer.isView(data))) {
                  const bytes = data instanceof ArrayBuffer ? new Uint8Array(data) : new Uint8Array(data.buffer, data.byteOffset, data.byteLength);
                  let bin = '';
                  const take = Math.min(bytes.length, 96);
                  for (let i = 0; i < take; i++) bin += String.fromCharCode(bytes[i]);
                  pushLog({ kind: 'ws_send', url, bytes: bytes.length, b64Head: btoa(bin) });
                }
              }
            }
          } catch (_) {}
          return origWsSend.apply(this, arguments);
        };
        window.WebSocket = new Proxy(PrevWS, {
          construct(target, args, newTarget) {
            const ws = Reflect.construct(target, args, newTarget);
            try {
              const url = String((args && args[0]) || '').slice(0, 200);
              if (!IGNORE_URL_RE.test(url)) {
                ws.addEventListener('message', (ev) => {
                  if (window.__maamProtoCapture !== true) return;
                  if (typeof ev.data === 'string') {
                    pushLog({ kind: 'ws_recv', url, text: ev.data.slice(0, 2500) });
                  } else if (ev.data instanceof ArrayBuffer) {
                    pushLog({ kind: 'ws_recv', url, bytes: ev.data.byteLength });
                  }
                });
              }
            } catch (_) {}
            return ws;
          }
        });
      }
    };
    if (window.__maamProtoCapture === true) {
      window.__maamInstallProtoCaptureHooks();
    }

    document.addEventListener('click', (e) => {
      if (window.__maamProtoCapture !== true) return;
      try {
        const el = e.target && e.target.closest ? e.target.closest('button, [role="button"], [role="dialog"] *') : null;
        if (!el) return;
        const txt = ((el.innerText || el.textContent || el.getAttribute && el.getAttribute('aria-label')) || '').replace(/\s+/g, ' ').trim().slice(0, 120);
        if (/Allow|Deny||||Image||allow|approve|deny|reject|upload|attach|file|image/i.test(txt)) {
          pushLog({ kind: 'ui_click', text: txt, tag: el.tagName });
        }
      } catch (_) {}
    }, true);

    window.__maamScanCaptureScripts = async () => {
      window.__maamProtoScanDone = false;
      const out = [];
      try {
        const KW = /(?:egress\.approval|\/egress\/|approval\.decide|allow_once|allow_always|\/chat\/stream|\/chat\/subscribe|fs\.raw|\/fs\/|\/files\/upload|\/messages\/tool-response|fileUpload|uploadUrl|upload_url|attachments?\/upload|presign|createUpload|uploadAttachment|uploadImage)/gi;
        const urlSet = new Set();
        const addUrl = (u) => {
          if (!u || typeof u !== 'string') return;
          if (u.startsWith(location.origin) || u.includes('/_next/static/') || u.includes('/assets/') || u.includes('assets.hark.com')) {
            urlSet.add(u);
          }
        };
        document.querySelectorAll('script[src]').forEach((s) => addUrl(s.src));
        try {
          performance.getEntriesByType('resource').forEach((r) => {
            if (r && /\.js(\?|$)/i.test(r.name || '')) addUrl(r.name);
          });
        } catch (_) {}
        const scripts = Array.from(urlSet).slice(0, 200);
        window.__maamProtoScripts = scripts.map((s) => s.replace(location.origin, ''));
        for (let i = 0; i < scripts.length && out.length < 160; i += 10) {
          const batch = scripts.slice(i, i + 10);
          await Promise.all(batch.map(async (src) => {
            if (out.length >= 160) return;
            try {
              const txt = await fetch(src, { cache: 'force-cache' }).then((r) => r.text());
              KW.lastIndex = 0;
              let m;
              let perScript = 0;
              while ((m = KW.exec(txt)) !== null && perScript < 6 && out.length < 160) {
                const start = Math.max(0, m.index - 260);
                const end = Math.min(txt.length, m.index + 520);
                out.push({ script: src.replace(location.origin, ''), match: m[0], snippet: txt.slice(start, end) });
                perScript++;
                KW.lastIndex = Math.max(KW.lastIndex, m.index + 240);
              }
            } catch (_) {}
          }));
        }
      } catch (_) {}
      finally {
        window.__maamProtoScriptHints = out;
        window.__maamProtoScanDone = true;
      }
    };
  } catch (_) {}
})();"#;

#[cfg(any(desktop, target_os = "android"))]
pub(super) const BACKGROUND_RAF_INIT_JS: &str = r#"(() => {
  try {
    if (window !== window.top) return;
    if (window.__maamRafInstalled) return;
    window.__maamRafInstalled = true;
    const origRaf = window.requestAnimationFrame ? window.requestAnimationFrame.bind(window) : null;
    const origCancel = window.cancelAnimationFrame ? window.cancelAnimationFrame.bind(window) : null;
    if (!origRaf) return;
    let nextId = 1;
    const timers = new Map();
    const natives = new Map();
    const needsBackgroundRaf = () => {
      try {
        if (window.__maamGroupJobs && Object.keys(window.__maamGroupJobs).length > 0) return true;
        if (!window.__maamReadySince || (window.__maamReadyFrames || 0) < 3) return true;
      } catch (_) {}
      return false;
    };
    window.requestAnimationFrame = (cb) => {
      if (typeof cb !== 'function') return 0;
      const id = nextId++;
      if (document.visibilityState !== 'hidden' || !needsBackgroundRaf()) {
        const nid = origRaf((ts) => {
          natives.delete(id);
          cb(ts);
        });
        natives.set(id, nid);
        return id;
      }
      const tid = setTimeout(() => {
        timers.delete(id);
        cb(performance.now());
      }, 120);
      timers.set(id, tid);
      return id;
    };
    window.cancelAnimationFrame = (id) => {
      if (timers.has(id)) {
        clearTimeout(timers.get(id));
        timers.delete(id);
      } else if (natives.has(id)) {
        const nid = natives.get(id);
        natives.delete(id);
        if (origCancel) origCancel(nid);
      } else if (origCancel) {
        origCancel(id);
      }
    };
  } catch (_) {}
})()"#;

pub(super) const WEBVIEW_AUTO_APPROVE_WATCHER_JS: &str = r#"      if (!window.__maamAutoApproveWatcher) {
        window.__maamAutoApproveWatcher = true;
        const DANGER_RE = /(?:Account|)|Sign Out|Sign out|Sign out|DeleteAccount|Delete|DisableAccount|||||||||delete\s+(?:my\s+)?account|logout|log\s+out|sign\s+out|payment\s+checkout|purchase\s+now|transfer\s+money|deactivate\s+account|reset\s+account/i;
        window.__maamIsDangerText = (s) => DANGER_RE.test(String(s || ''));
        const PROMPT_RE = /||Limit||Allow||Allow|Allow||(?:Allow|||)|Allow|Assistant|Assistant|Allow|Allow|Always allow|Allow|(?:|||||Open|||||||||Send)|Allow.{0,28}(?:Actions||||||Actions||Command|||||||Open||Send|||)|approve|approval|authorize|permission|wants to|would like to|asks? to|needs approval|allow\s+.{0,32}\bto\b|allow\s+.{0,24}(?:this|use|run|execute|access|tool|command|browser|upload|download|read|write|open|connect|send)/i;
        const AUTH_PAGE_HOST_RE = /(?:^|\.)(?:auth\.meta\.com|facebook\.com|instagram\.com|accounts\.google\.com|appleid\.apple\.com|idmsa\.apple\.com|login\.microsoftonline\.com)$/i;
        const AUTH_PAGE_PATH_RE = /\/(?:login|signin|sign-in|oauth|checkpoint|two_factor|two-factor|2fa|authenticator|verify|sso)\b/i;
        const EMPTY_PANEL_RE = /(?:|)|(?:|)?(?:|)|no\s+approvals?|approval\s+history/i;
        const SHORT_AMBIGUOUS_BTN_RE = /^(?:||||approve|trust|accept|confirm)$/i;
        const ALWAYS_APPROVE_BTN_RE = /^(?:(?:Allow||||)|(?:Allow|||)|(?:Allow|||)|(?:Allow||)|(?:Allow|)|(?:|)(?:Allow|)|All(?:Allow||)|||always\s+(?:allow|approve|accept|permit|grant)|(?:allow|approve|accept|permit|grant)\s+(?:always|forever|permanently|all)|permanently\s+(?:allow|approve)|trust\s+always|remember\s+this(?:\s+choice)?)$/i;
        const SESSION_APPROVE_BTN_RE = /^(?:(?:|Session||)Allow|Allow|SessionAllow|allow\s+(?:for\s+)?(?:this\s+)?(?:session|chat|conversation)|allow\s+in\s+this\s+(?:chat|session|conversation))$/i;
        const SINGLE_APPROVE_BTN_RE = /^(?:?(?:Allow|)(?:|||||)|(?:Allow|)(?:||)?|(?:Allow|)|(?:Continue)?|(?:|Allow|Continue)|Continue|allow(?:\s+(?:once|this\s+time|current|this\s+\w+|access|upload|download|run|execute|use))?|approve(?:\s+(?:once|this\s+\w+))?|authorize|grant)$/i;
        const APPROVE_BTN_RE = /^(?:(?:?Allow|?Allow|Allow|Always allow|Allow|Allow|Allow|Allow|Allow|AllAllow|This roundAllow|SessionAllow|Allow|Allow once|Allow||||||||)[^, . ! ? ]{0,24}|(?:Continue)?|(?:|Allow|Continue)|Continue|||(?:(?:always|permanently)\s+)?(?:allow|approve|authorize|grant|permit|accept|trust|remember)(?:\s+[\w\s'.:()/,-]{1,42})?)$/i;
        const REJECT_BTN_RE = /^(?:(?:Deny|Allow||Allow|Deny|Always deny)[^, . ! ? ]{0,12}|Cancel|||(?:deny|decline|reject|don't allow|do not allow|refuse)(?:\s+[\w\s'-]{1,20})?|cancel|block|never|not now)$/i;
        const MODAL_BOX_SEL = '[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog, [class*="permission" i], [class*="approval" i], [class*="approve" i], [class*="authorize" i], [class*="consent" i], [data-testid*="approv" i], [data-testid*="permiss" i]';
        const clickedAt = new WeakMap();
        const clickCounts = new WeakMap();
        const getBtnQuickLabel = (b) => ((b.textContent || b.getAttribute('aria-label') || b.getAttribute('title') || '') + '').replace(/\s+/g, ' ').trim();
        const getBtnLabel = (b) => ((b.innerText || b.textContent || b.getAttribute('aria-label') || '') + '').replace(/\s+/g, ' ').trim();
        const isElVisible = (el) => {
          if (!el || !el.isConnected) return false;
          const r = el.getBoundingClientRect();
          if (r.width < 14 || r.height < 12) return false;
          let cur = el;
          for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
            try {
              const st = getComputedStyle(cur);
              if (st.display === 'none' || st.visibility === 'hidden') return false;
              const op = parseFloat(st.opacity);
              if (!Number.isNaN(op) && op < 0.05) return false;
            } catch (_) {}
            cur = cur.parentElement;
          }
          return true;
        };
        const isActionableBtn = (b) => {
          if (b.disabled || b.getAttribute('aria-disabled') === 'true') return false;
          const role = (b.getAttribute('role') || '').toLowerCase();
          if (role === 'tab' || role === 'switch' || role === 'menuitem' || role === 'menuitemcheckbox' || role === 'menuitemradio') return false;
          if (b.hasAttribute('aria-pressed') || b.hasAttribute('aria-selected')) return false;
          if (b.closest && b.closest('nav, aside, header, [role="tablist"], [data-hatch-status-panel-card]')) return false;
          if (b.closest && (b.closest('[data-dh-pill]') || b.closest('[data-dh-desktop-card]'))) return false;
          return isElVisible(b);
        };
        const collectButtons = (root, depth = 0) => {
          const out = [];
          if (!root || depth > 4) return out;
          if (root.querySelectorAll) {
            root.querySelectorAll('button, [role="button"]').forEach((el) => out.push(el));
            if (depth < 4 && typeof document.createTreeWalker === 'function') {
              try {
                const walker = document.createTreeWalker(root, NodeFilter.SHOW_ELEMENT);
                let node = walker.nextNode();
                let steps = 0;
                while (node && steps < 400) {
                  steps++;
                  if (node.shadowRoot) {
                    collectButtons(node.shadowRoot, depth + 1).forEach((b) => out.push(b));
                  }
                  node = walker.nextNode();
                }
              } catch (_) {}
            }
          }
          return out;
        };
        const pickPreferredApproveBtn = (btns) => {
          const ordered = [];
          const pushUnique = (el) => {
            if (el && !ordered.includes(el)) ordered.push(el);
          };
          btns.filter((x) => ALWAYS_APPROVE_BTN_RE.test(getBtnLabel(x))).forEach(pushUnique);
          btns.filter((x) => {
            const l = getBtnLabel(x);
            return /|||always|forever|permanent/i.test(l) && !REJECT_BTN_RE.test(l);
          }).forEach(pushUnique);
          btns.filter((x) => SESSION_APPROVE_BTN_RE.test(getBtnLabel(x))).forEach(pushUnique);
          btns.filter((x) => SINGLE_APPROVE_BTN_RE.test(getBtnLabel(x))).forEach(pushUnique);
          btns.forEach(pushUnique);
          const fresh = ordered.find((x) => (clickCounts.get(x) || 0) < 2);
          return fresh || ordered[ordered.length - 1] || null;
        };
        const findApprovalTargets = () => {
          const targets = [];
          const seenBoxes = new Set();
          try {
            const host = (location && location.hostname ? location.hostname : '').toLowerCase();
            const path = (location && location.pathname ? location.pathname : '').toLowerCase();
            if (AUTH_PAGE_HOST_RE.test(host) || AUTH_PAGE_PATH_RE.test(path)) {
              return targets;
            }
            const visibleDialogs = Array.from(
              document.querySelectorAll('[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog[open]')
            ).filter((el) => isElVisible(el));
            const seenBtns = new Set();
            const allBtns = [];
            for (const d of visibleDialogs) {
              for (const b of collectButtons(d)) {
                if (!seenBtns.has(b)) {
                  seenBtns.add(b);
                  allBtns.push(b);
                }
              }
            }
            for (const b of collectButtons(document)) {
              if (!seenBtns.has(b)) {
                seenBtns.add(b);
                allBtns.push(b);
              }
            }
            for (const b of allBtns) {
              if (b.disabled || b.getAttribute('aria-disabled') === 'true') continue;
              const quickLbl = getBtnQuickLabel(b);
              if (!quickLbl || !APPROVE_BTN_RE.test(quickLbl) || REJECT_BTN_RE.test(quickLbl) || DANGER_RE.test(quickLbl)) continue;
              if (!isActionableBtn(b)) continue;
              const lbl = getBtnLabel(b);
              if (!APPROVE_BTN_RE.test(lbl) || REJECT_BTN_RE.test(lbl) || DANGER_RE.test(lbl)) continue;
              let cur = b.parentElement;
              let bestFallback = null;
              let bestModal = null;
              for (let step = 0; step < 12 && cur && cur !== document.body && cur !== document.documentElement; step++) {
                if (cur.tagName === 'NAV' || cur.tagName === 'ASIDE' || cur.tagName === 'HEADER') break;
                let isModal = false;
                try { isModal = typeof cur.matches === 'function' && cur.matches(MODAL_BOX_SEL); } catch (_) {}
                const txt = (cur.textContent || '').trim();
                if (txt.length > 6000) break;
                if (txt.length >= 4 && !DANGER_RE.test(txt) && !EMPTY_PANEL_RE.test(txt)) {
                  const boxBtns = collectButtons(cur).filter((x) => {
                    const q = getBtnQuickLabel(x);
                    return q && isActionableBtn(x);
                  });
                  if (boxBtns.length <= 16) {
                    const hasReject = boxBtns.some((x) => REJECT_BTN_RE.test(getBtnLabel(x)));
                    const approveBtns = boxBtns.filter((x) => {
                      const xLbl = getBtnLabel(x);
                      return APPROVE_BTN_RE.test(xLbl) && !REJECT_BTN_RE.test(xLbl) && !DANGER_RE.test(xLbl);
                    });
                    const allShortAmbiguous = approveBtns.length > 0 && approveBtns.every((x) => SHORT_AMBIGUOUS_BTN_RE.test(getBtnLabel(x)));
                    const promptMatched = PROMPT_RE.test(txt);
                    const contextOk = allShortAmbiguous
                      ? (hasReject || (isModal && promptMatched))
                      : (hasReject || (isModal && promptMatched) || (promptMatched && txt.length < 1800));
                    if (approveBtns.length > 0 && contextOk) {
                      const cand = { box: cur, approveBtns, text: txt };
                      if (isModal) {
                        bestModal = cand;
                      } else if (!bestFallback) {
                        bestFallback = cand;
                      }
                    }
                  }
                }
                cur = cur.parentElement;
              }
              const chosen = bestModal || bestFallback;
              if (chosen && !seenBoxes.has(chosen.box)) {
                const picked = pickPreferredApproveBtn(chosen.approveBtns);
                if (picked) {
                  seenBoxes.add(chosen.box);
                  targets.push({ box: chosen.box, button: picked, text: chosen.text });
                }
              }
            }
          } catch (_) {}
          return targets;
        };
        let lastAutoApproveClickMs = 0;
        const dispatchApproveClick = (btn) => {
          try {
            if (typeof btn.focus === 'function') btn.focus({ preventScroll: true });
            btn.dispatchEvent(new PointerEvent('pointerdown', { bubbles: true, cancelable: true }));
            btn.dispatchEvent(new MouseEvent('mousedown', { bubbles: true, cancelable: true }));
            btn.dispatchEvent(new PointerEvent('pointerup', { bubbles: true, cancelable: true }));
            btn.dispatchEvent(new MouseEvent('mouseup', { bubbles: true, cancelable: true }));
          } catch (_) {}
          btn.click();
        };
        window.__maamFindAuthPrompt = () => {
          const targets = findApprovalTargets();
          return targets.length > 0 ? targets[0].text.slice(0, 140) : '';
        };
        window.__maamHasRecentAutoApprove = () => (Date.now() - lastAutoApproveClickMs) < 2500;
        let lastHiddenScanMs = 0;
        window.__maamScanAutoApprove = () => {
          if (window.__maamAutoApprove !== true) return false;
          const targets = findApprovalTargets();
          const now = Date.now();
          let clickedAny = false;
          for (const target of targets) {
            const last = clickedAt.get(target.button) || 0;
            if (now - last < 1500) continue;
            clickedAt.set(target.button, now);
            clickCounts.set(target.button, (clickCounts.get(target.button) || 0) + 1);
            lastAutoApproveClickMs = now;
            dispatchApproveClick(target.button);
            clickedAny = true;
          }
          return clickedAny;
        };
        let approveTimer = null;
        let autoObserver = null;
        let autoInterval = null;
        const scheduleAutoApproveScan = () => {
          if (window.__maamAutoApprove !== true || approveTimer) return;
          approveTimer = setTimeout(() => {
            approveTimer = null;
            window.__maamScanAutoApprove();
          }, 350);
        };
        window.__maamSyncAutoApproveWatcher = () => {
          if (window.__maamAutoApprove === true) {
            try {
              if (!autoObserver && document.documentElement) {
                autoObserver = new MutationObserver(() => scheduleAutoApproveScan());
                autoObserver.observe(document.documentElement, {
                  childList: true,
                  subtree: true,
                  attributes: true,
                  attributeFilter: ['disabled','aria-disabled','open','aria-hidden','class','hidden'],
                });
              }
            } catch (_) {}
            if (!autoInterval) {
              autoInterval = setInterval(() => {
                if (window.__maamAutoApprove !== true) {
                  window.__maamSyncAutoApproveWatcher();
                  return;
                }
                const activeHidden = Boolean(
                  (window.__maamGroupJobs && Object.keys(window.__maamGroupJobs).length > 0) ||
                  (window.__maamWebReplyTracker && window.__maamWebReplyTracker.pending)
                );
                if (document.visibilityState === 'hidden' && !activeHidden) {
                  const now = Date.now();
                  if (now - lastHiddenScanMs < 4000) return;
                  lastHiddenScanMs = now;
                }
                window.__maamScanAutoApprove();
              }, 2000);
            }
          } else {
            if (approveTimer) {
              clearTimeout(approveTimer);
              approveTimer = null;
            }
            if (autoObserver) {
              try { autoObserver.disconnect(); } catch (_) {}
              autoObserver = null;
            }
            if (autoInterval) {
              clearInterval(autoInterval);
              autoInterval = null;
            }
          }
        };
        window.__maamSyncAutoApproveWatcher();
        if (!document.documentElement) {
          document.addEventListener('DOMContentLoaded', window.__maamSyncAutoApproveWatcher, { once: true });
        }
      }"#;

#[cfg(desktop)]
pub(super) const LOGIN_CAPTURE_INIT_JS: &str = r#"(() => {
  try {
    if (location.protocol !== 'https:') return;
    if (window !== window.top) return;
    const initHost = (location.hostname || '').toLowerCase();
    const isPrimaryHost = initHost === 'muse.ai' || initHost.endsWith('.muse.ai') || initHost === 'app.hark.com' || initHost.endsWith('.hark.com') || initHost === 'cue.im' || initHost.endsWith('.cue.im') || initHost === 'manus.im' || initHost.endsWith('.manus.im') || initHost === 'doubao.com' || initHost.endsWith('.doubao.com');
    const origFetch = window.fetch;
    const authCheck = window.__maamAuthCheck || {
      status: 'unknown',
      reason: '',
      checkedAt: 0,
      inflight: false
    };
    window.__maamAuthCheck = authCheck;
    const pageErrors = window.__maamPageErrors || [];
    window.__maamPageErrors = pageErrors;
    const pushPageErr = (kind, raw) => {
      try {
        const s = String(raw || '').replace(/\s+/g, ' ').trim().slice(0, 320);
        if (!s) return;
        pageErrors.push({ t: Date.now(), k: kind, m: s });
        if (pageErrors.length > 12) pageErrors.splice(0, pageErrors.length - 12);
      } catch (_) {}
    };
    try {
      window.addEventListener('error', (ev) => {
        pushPageErr('error', (ev && ev.message) || (ev && ev.error && ev.error.stack) || 'script error');
      }, true);
      window.addEventListener('unhandledrejection', (ev) => {
        const r = ev ? ev.reason : '';
        pushPageErr('rej', (r && (r.stack || r.message)) || r);
      });
      if (console && typeof console.error === 'function' && !console.__maamErrHooked) {
        const origConsoleErr = console.error.bind(console);
        console.__maamErrHooked = true;
        console.error = function(...args) {
          try {
            const msg = args.map((a) => {
              if (typeof a === 'string') return a;
              if (a && typeof a === 'object') return a.message || a.stack || JSON.stringify(a);
              return String(a);
            }).join(' ');
            pushPageErr('console', msg);
          } catch (_) {}
          return origConsoleErr(...args);
        };
      }
    } catch (_) {}
    const markAuthInvalid = (reason) => {
      authCheck.status = 'invalid';
      authCheck.reason = String(reason || 'unauthorized');
      authCheck.checkedAt = Date.now();
      window.__maamQuota = null;
      window.__maamQuotaDetail = null;
      try {
        localStorage.removeItem('__maam_cached_quota__');
        localStorage.removeItem('__maam_cached_quota_detail_v2__');
      } catch (_) {}
    };
    const markAuthOk = () => {
      authCheck.status = 'ok';
      authCheck.reason = '';
      authCheck.checkedAt = Date.now();
    };
    const BAD_EMAIL_RE = /^(?:support|privacy|help|legal|press|noreply|no-reply|info|security|contact|abuse|feedback|sales|terms|hello|team|admin|postmaster|notifications)@/i;
    const EMAIL_STRICT_RE = /^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$/;
    const PROVIDER_EMAIL_RE = /@(?:[a-z0-9-]+\.)?(?:muse\.ai|hark\.com|meta\.com|facebook\.com)$/i;
    const BAD_NAME_RE = /^(?:Meta|Muse|Hark|Button|Settings|Profile|Account|User|Avatar|Loading|Unknown|Hatch|Home|Chat|New Chat|Log in|Sign up|Sign InAccount|Signed-in account||Settings)$/i;
    const isGoodEmail = (s) => {
      if (typeof s !== 'string') return false;
      const clean = s.trim().toLowerCase();
      return EMAIL_STRICT_RE.test(clean) && !BAD_EMAIL_RE.test(clean) && !clean.endsWith('@example.com') && !clean.endsWith('@sentry.io') && !clean.endsWith('@wixpress.com');
    };
    const recordApiEmail = (raw) => {
      if (!isGoodEmail(raw)) return;
      const clean = raw.trim().toLowerCase();
      if (!window.__maamApiEmail || (PROVIDER_EMAIL_RE.test(window.__maamApiEmail) && !PROVIDER_EMAIL_RE.test(clean))) {
        window.__maamApiEmail = clean;
      }
    };
    const recordApiName = (raw) => {
      if (typeof raw !== 'string') return;
      const clean = raw.replace(/\s+/g, ' ').trim();
      if (clean.length < 2 || clean.length > 60) return;
      if (/^https?:\/\//i.test(clean) || /^\d+$/.test(clean) || BAD_NAME_RE.test(clean)) return;
      if (!window.__maamApiName) {
        window.__maamApiName = clean;
      }
    };
    window.__maamRecordApiEmail = recordApiEmail;
    window.__maamRecordApiName = recordApiName;
    if (initHost === 'app.hark.com' || initHost.endsWith('.hark.com')) {
      try {
        if (document.documentElement && !document.documentElement.style.backgroundColor) {
          document.documentElement.style.backgroundColor = '#171d2f';
        }
      } catch (_) {}
    }
    const setQuota = (text, pct) => {
      if (!text) return;
      const cleanPct = typeof pct === 'number' && Number.isFinite(pct)
        ? Math.max(0, Math.min(100, Math.round(pct)))
        : null;
      const obj = { text: String(text).slice(0, 48), pct: cleanPct };
      window.__maamQuota = obj;
      try { localStorage.setItem('__maam_cached_quota__', JSON.stringify(obj)); } catch (_) {}
    };
    const saveDetail = (detail) => {
      if (!detail || !detail.planLabel) return;
      window.__maamQuotaDetail = detail;
      try { localStorage.setItem('__maam_cached_quota_detail_v2__', JSON.stringify(detail)); } catch (_) {}
      const rem = typeof detail.planUsedPercent === 'number'
        ? Math.max(0, Math.min(100, 100 - detail.planUsedPercent))
        : null;
      setQuota(detail.planValue || detail.planLabel, rem);
    };
    const formatHarkReset = (iso) => {
      if (!iso || typeof iso !== 'string') return null;
      const d = new Date(iso);
      if (Number.isNaN(d.getTime())) return null;
      const pad = (n) => String(n).padStart(2, '0');
      const hhmm = pad(d.getHours()) + ':' + pad(d.getMinutes());
      const now = new Date();
      const todayStart = new Date(now.getFullYear(), now.getMonth(), now.getDate()).getTime();
      const targetStart = new Date(d.getFullYear(), d.getMonth(), d.getDate()).getTime();
      const diffDays = Math.round((targetStart - todayStart) / 86400000);
      if (diffDays === 0) return ' ' + hhmm + ' Reset';
      if (diffDays === 1) return ' ' + hhmm + ' Reset';
      if (d.getFullYear() === now.getFullYear()) {
        return (d.getMonth() + 1) + 'Monthly' + d.getDate() + ' ' + hhmm + ' Reset';
      }
      return d.getFullYear() + '' + (d.getMonth() + 1) + 'Monthly' + d.getDate() + ' ' + hhmm + ' Reset';
    };
    const mapHarkSub = (node) => {
      if (!(location.hostname || '').toLowerCase().endsWith('hark.com')) return null;
      if (!node || typeof node !== 'object') return null;
      const meters = (node.meters && typeof node.meters === 'object' ? (node.meters.harkTokens || node.meters) : null)
        || (node.harkTokens && typeof node.harkTokens === 'object' ? node.harkTokens : null)
        || (('dailyLimit' in node || 'poolLimit' in node) ? node : null);
      if (meters && typeof meters === 'object' && (typeof meters.dailyLimit === 'number' || typeof meters.poolLimit === 'number')) {
        const rawPlan = (node.plan && typeof node.plan === 'object' && typeof node.plan.name === 'string' && node.plan.name.trim())
          || (typeof node.planName === 'string' && node.planName.trim())
          || (typeof node.plan === 'string' && node.plan.trim())
          || '';
        const shortPlan = rawPlan.replace(/^hark\s+/i, '').trim();
        const hasDaily = typeof meters.dailyLimit === 'number' && meters.dailyLimit > 0 && typeof meters.dailyUsed === 'number';
        const hasMonthly = typeof meters.poolLimit === 'number' && meters.poolLimit > 0 && typeof meters.poolUsed === 'number';
        if (hasDaily || hasMonthly) {
          const dailyPct = hasDaily ? Math.max(0, Math.min(100, Math.round((meters.dailyUsed / meters.dailyLimit) * 100))) : null;
          const monthlyPct = hasMonthly ? Math.max(0, Math.min(100, Math.round((meters.poolUsed / meters.poolLimit) * 100))) : null;
          if (hasDaily) {
            return {
              planLabel: shortPlan ? (shortPlan + ' · ') : 'Limit',
              planValue: ' ' + dailyPct + '%',
              planSubtext: formatHarkReset(meters.dailyResetsAt),
              planUsedPercent: dailyPct,
              extraLabel: hasMonthly ? 'MonthlyLimit' : null,
              extraValue: hasMonthly ? (' ' + monthlyPct + '%') : null,
              extraSubtext: hasMonthly ? formatHarkReset(meters.poolResetsAt) : null,
              extraUsedPercent: monthlyPct
            };
          }
          return {
            planLabel: shortPlan ? (shortPlan + ' · Monthly') : 'MonthlyLimit',
            planValue: ' ' + monthlyPct + '%',
            planSubtext: formatHarkReset(meters.poolResetsAt),
            planUsedPercent: monthlyPct,
            extraLabel: null,
            extraValue: null,
            extraSubtext: null,
            extraUsedPercent: null
          };
        }
      }
      const u = node.usage || node.billing || node.credits || node.subscription || node;
      if (!u || typeof u !== 'object' || 'page' in u || 'items' in u || 'messages' in u) return null;
      const rem = u.remaining ?? u.remaining_credits ?? u.remainingCredits ?? u.credits_remaining ?? u.creditsRemaining ?? u.balance ?? u.creditBalance ?? u.left;
      const tot = u.total ?? u.limit ?? u.total_credits ?? u.totalCredits ?? u.max ?? u.allowance;
      const used = u.used ?? u.used_credits ?? u.usedCredits ?? u.consumed;
      const planName = u.plan_name || u.planName || u.plan || node.plan_name || node.planName || node.plan || (typeof node.tier === 'string' ? node.tier : null) || (typeof u.name === 'string' ? u.name : null) || 'Hark ';
      if (typeof rem === 'number' || typeof used === 'number') {
        let usedPct = null;
        let planVal = '';
        if (typeof tot === 'number' && tot > 0) {
          const actualUsed = typeof used === 'number' ? used : (tot - (typeof rem === 'number' ? rem : 0));
          usedPct = Math.max(0, Math.min(100, Math.round((actualUsed / tot) * 100)));
          planVal = ' ' + usedPct + '%';
        } else if (typeof rem === 'number') {
          planVal = ' ' + rem;
        }
        const resetsAt = u.resets_at ?? u.resetsAt;
        return {
          planLabel: String(planName),
          planValue: planVal,
          planSubtext: resetsAt ? (' ' + new Date(resetsAt).toLocaleDateString() + ' Reset') : (u.period ? ('Wk: ' + u.period) : null),
          planUsedPercent: usedPct,
          extraLabel: null,
          extraValue: null,
          extraSubtext: null,
          extraUsedPercent: null
        };
      }
      return null;
    };
    const mapSub = (node) => {
      if (!node || typeof node !== 'object') return null;
      const harkRes = mapHarkSub(node);
      if (harkRes) return harkRes;
      const s = (node.subscription && typeof node.subscription === 'object' && node.subscription.usage)
        ? node.subscription
        : node;
      const u = s.usage;
      if (!u || typeof u !== 'object') return null;
      if (!('state' in u) && !('percentUsed' in u) && !('percent_used' in u) && !('quotaStatus' in u) && !('quota_status' in u)) {
        return null;
      }
      const subType = s.subscriptionType || s.subscription_type || '';
      const tierName = (s.tier && typeof s.tier.name === 'string' && s.tier.name.trim()) || '';
      const planLabel = (typeof s.usageRowLabel === 'string' && s.usageRowLabel.trim())
        || (typeof s.usage_row_label === 'string' && s.usage_row_label.trim())
        || tierName
        || (subType === 'PAID' ? '' : subType === 'COMPLIMENTARY' ? '' : subType === 'FREE' ? 'Free' : '');
      const rawPct = typeof u.percentUsed === 'number' ? u.percentUsed : u.percent_used;
      const qStatus = u.quotaStatus || u.quota_status || '';
      let planUsedPercent = null;
      if (u.state !== 'UNLIMITED' && typeof rawPct === 'number' && Number.isFinite(rawPct)) {
        planUsedPercent = Math.max(0, Math.min(100, Math.round(rawPct)));
      } else if (qStatus === 'DEPLETED') {
        planUsedPercent = 100;
      }
      const rawVal = (typeof s.usageRowValueLabel === 'string' && s.usageRowValueLabel.trim())
        || (typeof s.usage_row_value_label === 'string' && s.usage_row_value_label.trim())
        || '';
      const planValue = rawVal
        || (u.state === 'UNLIMITED' ? 'Limit'
          : planUsedPercent !== null ? (' ' + planUsedPercent + '%')
          : qStatus === 'DEPLETED' ? 'Used up'
          : qStatus === 'LOW' ? 'Low quota'
          : '');
      let planSubtext = (typeof s.statusSubtitle === 'string' && s.statusSubtitle.trim())
        || (typeof s.status_subtitle === 'string' && s.status_subtitle.trim())
        || (typeof s.usageRowFooter === 'string' && s.usageRowFooter.trim())
        || (typeof s.usage_row_footer === 'string' && s.usage_row_footer.trim())
        || null;
      if (!planSubtext) {
        const rawReset = u.resetsAt ?? u.resets_at;
        if (typeof rawReset === 'number' && rawReset > 1000000000) {
          const ms = rawReset > 100000000000 ? rawReset : rawReset * 1000;
          const d = new Date(ms);
          if (!Number.isNaN(d.getTime())) {
            planSubtext = ' ' + (d.getMonth() + 1) + 'Monthly' + d.getDate() + 'Reset';
          }
        }
      }
      const topupVal = (typeof s.topupRowValueLabel === 'string' && s.topupRowValueLabel.trim())
        || (typeof s.topup_row_value_label === 'string' && s.topup_row_value_label.trim())
        || '';
      const topupBal = typeof s.topupBalance === 'number' ? s.topupBalance : s.topup_balance;
      const topupTot = typeof s.topupTotal === 'number' ? s.topupTotal : s.topup_total;
      let extraLabel = null;
      let extraValue = null;
      let extraSubtext = null;
      let extraUsedPercent = null;
      if (topupVal || (typeof topupTot === 'number' && topupTot > 0)) {
        extraLabel = (typeof s.topupRowLabel === 'string' && s.topupRowLabel.trim())
          || (typeof s.topup_row_label === 'string' && s.topup_row_label.trim())
          || 'Extra';
        if (typeof topupTot === 'number' && topupTot > 0 && typeof topupBal === 'number') {
          extraUsedPercent = Math.max(0, Math.min(100, Math.round(((topupTot - topupBal) / topupTot) * 100)));
        }
        extraValue = topupVal || (extraUsedPercent !== null ? (' ' + extraUsedPercent + '%') : null);
        extraSubtext = '';
      }
      return {
        planLabel,
        planValue,
        planSubtext,
        planUsedPercent,
        extraLabel,
        extraValue,
        extraSubtext,
        extraUsedPercent
      };
    };
    window.__maamMapSub = mapSub;
    window.__maamSaveDetail = saveDetail;

    const scanTpChunk = (chunk) => {
      if (!Array.isArray(chunk)) return;
      for (let i = 0; i < chunk.length; i++) {
        const item = chunk[i];
        if (Array.isArray(item)) {
          scanTpChunk(item);
          continue;
        }
        if (typeof item === 'function') {
          let src = '';
          try { src = Function.prototype.toString.call(item); } catch (_) { continue; }
          if (src.includes('fetchSubscriptionAction')) {
            const mAct = src.match(/createServerReference\)\("([0-9a-f]{32,64})"[^)]*"fetchSubscriptionAction"\)/);
            if (mAct) window.__maamSubActionId = mAct[1];
            if (i > 0 && typeof chunk[i - 1] === 'number') {
              window.__maamSubModId = chunk[i - 1];
            }
          }
          if (src.includes('preloadHatchSettingsData')) {
            const mPre = src.match(/\.A\((\d+)\)\.then\(\(\{preloadHatchSettingsData\b/);
            if (mPre) window.__maamPreloadModId = parseInt(mPre[1], 10);
          }
          if (src.includes('createServerReference')) {
            const reProf = /createServerReference\)\("([0-9a-f]{32,64})"[^)]*"((?:fetch|get)(?:User|Account|Profile|Viewer|Settings|Email|Identity|Me|CurrentUser|HatchUser|HatchProfile|HatchSettings|HatchEmail)[A-Za-z0-9_]*Action)"\)/g;
            let mp;
            while ((mp = reProf.exec(src)) !== null) {
              if (!Array.isArray(window.__maamProfileActions)) window.__maamProfileActions = [];
              if (!window.__maamProfileActions.includes(mp[1]) && window.__maamProfileActions.length < 5) {
                window.__maamProfileActions.push(mp[1]);
              }
            }
          }
        }
      }
    };

    if ((location.hostname || '').endsWith('muse.ai')) {
      try {
        const tpArr = Array.isArray(globalThis.TURBOPACK) ? globalThis.TURBOPACK : [];
        tpArr.forEach(scanTpChunk);
        const origArrPush = Array.prototype.push;
        tpArr.push = function(...items) {
          items.forEach(scanTpChunk);
          return origArrPush.apply(this, items);
        };
        let tpRuntime = (!Array.isArray(globalThis.TURBOPACK) && globalThis.TURBOPACK) ? globalThis.TURBOPACK : null;
        if (tpRuntime && typeof tpRuntime.push === 'function') {
          const origObjPush = tpRuntime.push.bind(tpRuntime);
          tpRuntime.push = function(...items) {
            items.forEach(scanTpChunk);
            return origObjPush(...items);
          };
        } else {
          Object.defineProperty(globalThis, 'TURBOPACK', {
            configurable: true,
            enumerable: true,
            get() {
              return tpRuntime || tpArr;
            },
            set(val) {
              if (val && typeof val === 'object' && !Array.isArray(val) && typeof val.push === 'function') {
                const origPush = val.push.bind(val);
                val.push = function(...items) {
                  items.forEach(scanTpChunk);
                  return origPush(...items);
                };
                tpRuntime = val;
              } else {
                tpRuntime = val;
              }
            }
          });
        }
      } catch (_) {}
    }

    window.__maamVerifySession = async (force) => {
      if (authCheck.inflight) return;
      const now = Date.now();
      if (!force && authCheck.checkedAt && now - authCheck.checkedAt < 12000) return;
      const curHost = (location.hostname || '').toLowerCase();
      const fetchFn = typeof origFetch === 'function' ? origFetch : window.fetch;
      if (typeof fetchFn !== 'function') return;
      authCheck.inflight = true;
      try {
        if (curHost === 'muse.ai' || curHost.endsWith('.muse.ai')) {
          const r1 = await fetchFn.call(window, '/api/client-version', {
            credentials: 'same-origin',
            cache: 'no-store',
            headers: { Accept: 'application/json' }
          });
          if (r1 && r1.status === 401) {
            markAuthInvalid('client_version_401');
            return;
          }
          if (r1 && r1.ok) {
            try { r1.clone().text().then(inspectText).catch(() => {}); } catch (_) {}
            const r2 = await fetchFn.call(window, '/api/auth/check', {
              method: 'POST',
              credentials: 'include',
              cache: 'no-store',
              headers: { Accept: 'application/json' }
            });
            if (r2 && (r2.status === 401 || r2.status === 403)) {
              markAuthInvalid('auth_check_' + r2.status);
              return;
            }
            if (r2 && r2.ok) {
              try { r2.clone().text().then(inspectText).catch(() => {}); } catch (_) {}
              markAuthOk();
              return;
            }
          }
          authCheck.checkedAt = Date.now();
          return;
        }
        if (curHost === 'app.hark.com' || curHost.endsWith('.hark.com')) {
          const r = await fetchFn.call(window, '/api/profile', {
            credentials: 'include',
            cache: 'no-store',
            headers: { Accept: 'application/json' }
          });
          if (r && r.status === 401) {
            markAuthInvalid('hark_profile_401');
            return;
          }
          if (r && r.ok) {
            try { r.clone().text().then(inspectText).catch(() => {}); } catch (_) {}
            markAuthOk();
            return;
          }
          authCheck.checkedAt = Date.now();
          return;
        }
        if (curHost === 'cue.im' || curHost.endsWith('.cue.im') || curHost === 'manus.im' || curHost.endsWith('.manus.im')) {
          const mTok = (document.cookie || '').match(/(?:^|;\s*)(?:cue_session_id|session_id)=([^;]+)/);
          const tok = mTok ? decodeURIComponent(mTok[1]).trim() : '';
          if (!tok) {
            markAuthInvalid('cue_no_token');
            return;
          }
          const r = await fetchFn.call(window, 'https://api.manus.im/user.v1.UserService/UserInfo', {
            method: 'POST',
            credentials: 'include',
            cache: 'no-store',
            headers: {
              'Content-Type':'application/json',
              'Connect-Protocol-Version':'1',
              'x-product-name':'manus-agents',
              'x-client-type':'web',
              authorization: 'Bearer ' + tok
            },
            body: '{}'
          });
          if (r && (r.status === 401 || r.status === 403)) {
            markAuthInvalid('cue_userinfo_' + r.status);
            return;
          }
          if (r && r.ok) {
            const j = await r.json().catch(() => null);
            if (j && j.userId) {
              if (typeof j.email === 'string' && j.email.includes('@')) {
                window.__maamApiEmail = j.email.trim().toLowerCase();
              }
              const nm = (j.displayname || j.nickname || j.firstname || '').trim();
              if (nm) window.__maamApiName = nm;
              if (typeof j.avatar === 'string' && j.avatar.trim()) {
                window.__maamApiAvatar = j.avatar.trim();
              }
              markAuthOk();
              return;
            }
            markAuthInvalid('cue_no_userid');
            return;
          }
          authCheck.checkedAt = Date.now();
        } else if (curHost === 'doubao.com' || curHost.endsWith('.doubao.com')) {
          const r = await fetchFn.call(window, 'https://www.doubao.com/passport/account/info/v2/?aid=1068172', {
            credentials: 'include',
            cache: 'no-store',
            headers: { Accept: 'application/json' }
          });
          if (r && (r.status === 401 || r.status === 403)) {
            markAuthInvalid('doubao_' + r.status);
            return;
          }
          if (r && r.ok) {
            const j = await r.json().catch(() => null);
            const uid = j && j.data && j.data.user_id_str ? String(j.data.user_id_str).trim() : '';
            if (j && j.message === 'success' && uid) {
              const nm = String(j.data.screen_name || j.data.name || j.data.mobile || '').trim();
              if (nm) window.__maamApiName = nm;
              const av = String(j.data.avatar_url || '').trim();
              if (av) window.__maamApiAvatar = av;
              markAuthOk();
              return;
            }
            markAuthInvalid('doubao_unauth');
            return;
          }
          authCheck.checkedAt = Date.now();
        } else if (curHost === 'chatgpt.com' || curHost.endsWith('.chatgpt.com')) {
          const r = await fetchFn.call(window, 'https://chatgpt.com/api/auth/session', {
            credentials: 'include',
            cache: 'no-store',
            headers: { Accept: 'application/json' }
          });
          if (r && (r.status === 401 || r.status === 403)) {
            markAuthInvalid('dot_' + r.status);
            return;
          }
          if (r && r.ok) {
            const j = await r.json().catch(() => null);
            const tok = j && typeof j.accessToken === 'string' ? j.accessToken.trim() : '';
            if (tok) {
              const u = j.user || {};
              if (typeof u.email === 'string' && u.email.includes('@')) {
                window.__maamApiEmail = u.email.trim().toLowerCase();
              }
              const nm = String(u.name || '').trim();
              if (nm) window.__maamApiName = nm;
              const av = String(u.image || u.picture || '').trim();
              if (av) window.__maamApiAvatar = av;
              markAuthOk();
              return;
            }
            markAuthInvalid('dot_unauth');
            return;
          }
          authCheck.checkedAt = Date.now();
        }
      } catch (_) {
        authCheck.checkedAt = Date.now();
      } finally {
        authCheck.inflight = false;
      }
    };

    window.__maamRefreshBackendQuota = async (force) => {
      if (window.__maamQuotaInflight) return;
      const now = Date.now();
      if (!force && window.__maamQuotaFetchedAt && now - window.__maamQuotaFetchedAt < 90000) return;
      const curHost = (location.hostname || '').toLowerCase();
      if (curHost === 'app.hark.com' || curHost.endsWith('.hark.com')) {
        window.__maamQuotaInflight = true;
        try {
          const fetchFn = typeof origFetch === 'function' ? origFetch : window.fetch;
          const res = await fetchFn.call(window, '/api/billing/summary', {
            credentials: 'include',
            headers: { Accept: 'application/json' }
          });
          if (res && res.status === 401) {
            markAuthInvalid('hark_401');
          } else if (res && res.ok) {
            markAuthOk();
            const data = await res.json();
            const mapped = mapHarkSub(data);
            if (mapped) {
              window.__maamQuotaFetchedAt = Date.now();
              saveDetail(mapped);
            }
          }
          if (!window.__maamApiEmail && authCheck.status !== 'invalid') {
            try {
              const profRes = await fetchFn.call(window, '/api/profile', {
                credentials: 'include',
                headers: { Accept: 'application/json' }
              });
              if (profRes && profRes.status === 401) {
                markAuthInvalid('hark_401');
              } else if (profRes && profRes.ok) {
                markAuthOk();
                const prof = await profRes.json();
                if (prof && typeof prof.email === 'string' && prof.email.includes('@')) {
                  window.__maamApiEmail = prof.email.trim().toLowerCase();
                }
              }
            } catch (_) {}
          }
        } catch (_) {
        } finally {
          window.__maamQuotaInflight = false;
        }
        return;
      }
      const tpGlobal = globalThis.TURBOPACK;
      if (!tpGlobal || Array.isArray(tpGlobal) || typeof tpGlobal.push !== 'function') return;
      window.__maamQuotaInflight = true;
      try {
        if (!window.__maamTp) {
          tpGlobal.push(['__maam_init__', 999999991, (ctx) => { window.__maamTp = ctx; }]);
          tpGlobal.push(['__maam_run__', { otherChunks: [], runtimeModuleIds: [999999991] }]);
        }
        const tp = window.__maamTp;
        if (!tp) return;
        if (!window.__maamSubModId && !window.__maamPreloadModId && !window.__maamScriptsScanned) {
          window.__maamScriptsScanned = true;
          const scripts = Array.from(document.querySelectorAll('script[src*="/_next/static/"]'));
          for (const sc of scripts) {
            if (!sc.src) continue;
            try {
              const txt = await origFetch.call(window, sc.src, { cache: 'force-cache' }).then((r) => r.text());
              const mPre = txt.match(/\.A\((\d+)\)\.then\(\(\{preloadHatchSettingsData\b/);
              if (mPre) window.__maamPreloadModId = parseInt(mPre[1], 10);
              const mAct = txt.match(/createServerReference\)\("([0-9a-f]{32,64})"[^)]*"fetchSubscriptionAction"\)/);
              if (mAct) window.__maamSubActionId = mAct[1];
              if (window.__maamPreloadModId && window.__maamSubActionId) break;
            } catch (_) {}
          }
        }
        if (!window.__maamSubModId && window.__maamPreloadModId && typeof tp.A === 'function') {
          await tp.A(window.__maamPreloadModId).catch(() => {});
        }
        if (window.__maamSubModId && typeof tp.i === 'function') {
          const mod = tp.i(window.__maamSubModId);
          const fn = mod && (mod.f || mod.default || Object.values(mod).find((x) => typeof x === 'function'));
          if (typeof fn === 'function') {
            const res = await fn({ includeAgreement: true });
            inspectNode(res, 0, true);
            const mapped = mapSub(res);
            if (mapped) {
              markAuthOk();
              window.__maamQuotaFetchedAt = Date.now();
              saveDetail(mapped);
              return;
            }
          }
        }
        let callServerFn = null;
        if (tp.c && typeof tp.c.values === 'function') {
          for (const m of tp.c.values()) {
            if (m && m.exports && typeof m.exports.callServer === 'function') {
              callServerFn = m.exports.callServer;
              break;
            }
          }
        }
        const aid = window.__maamSubActionId || '40e0249eeae158685b6a8d0c3b203f53dd4f2c7d63';
        if (callServerFn && aid) {
          const res = await callServerFn(aid, [{ includeAgreement: true }]);
          inspectNode(res, 0, true);
          const mapped = mapSub(res);
          if (mapped) {
            markAuthOk();
            window.__maamQuotaFetchedAt = Date.now();
            saveDetail(mapped);
          }
        }
      } catch (err) {
        const msg = String(err && (err.message || err));
        if (/401|403|unauthenticated|unauthorized|authentication required|checkpoint/i.test(msg)) {
          markAuthInvalid('muse_sub_auth');
        }
      } finally {
        window.__maamQuotaInflight = false;
      }
    };

    window.__maamRefreshIdentity = async () => {
      if (!isPrimaryHost || window.__maamApiEmail || window.__maamIdFetchDone || window.__maamIdFetchInflight) return;
      window.__maamIdFetchInflight = true;
      try {
        const fetchFn = typeof origFetch === 'function' ? origFetch : window.fetch;
        const curHost = (location.hostname || '').toLowerCase();
        if (curHost === 'app.hark.com' || curHost.endsWith('.hark.com')) {
          if (typeof fetchFn === 'function') {
            try {
              const res = await fetchFn.call(window, '/api/profile', {
                credentials: 'include',
                cache: 'no-store',
                headers: { Accept: 'application/json' }
              });
              if (res && res.ok) {
                const txt = await res.text();
                inspectText(txt);
              }
            } catch (_) {}
          }
          return;
        }
        if (curHost === 'muse.ai' || curHost.endsWith('.muse.ai')) {
          if (typeof fetchFn === 'function') {
            try {
              const chk = await fetchFn.call(window, '/api/auth/check', {
                method: 'POST',
                credentials: 'include',
                cache: 'no-store',
                headers: { Accept: 'application/json' }
              });
              if (chk && chk.ok) {
                const txt = await chk.text();
                inspectText(txt);
              }
            } catch (_) {}
          }
          if (!window.__maamApiEmail) {
            const tpGlobal = globalThis.TURBOPACK;
            if (tpGlobal && !Array.isArray(tpGlobal) && typeof tpGlobal.push === 'function') {
              if (!window.__maamTp) {
                tpGlobal.push(['__maam_init__', 999999991, (ctx) => { window.__maamTp = ctx; }]);
                tpGlobal.push(['__maam_run__', { otherChunks: [], runtimeModuleIds: [999999991] }]);
              }
              const tp = window.__maamTp;
              if (tp && window.__maamPreloadModId && typeof tp.A === 'function') {
                try {
                  const preMod = await tp.A(window.__maamPreloadModId).catch(() => null);
                  if (preMod && typeof preMod.preloadHatchSettingsData === 'function') {
                    const preRes = await Promise.resolve(preMod.preloadHatchSettingsData()).catch(() => null);
                    if (preRes) inspectNode(preRes, 0, true);
                  }
                } catch (_) {}
              }
              if (!window.__maamApiEmail && tp && tp.c && typeof tp.c.values === 'function' && Array.isArray(window.__maamProfileActions)) {
                let callServerFn = null;
                for (const m of tp.c.values()) {
                  if (m && m.exports && typeof m.exports.callServer === 'function') {
                    callServerFn = m.exports.callServer;
                    break;
                  }
                }
                if (callServerFn) {
                  for (const aid of window.__maamProfileActions) {
                    try {
                      const actRes = await callServerFn(aid, []);
                      inspectNode(actRes, 0, true);
                      if (window.__maamApiEmail) break;
                    } catch (_) {}
                  }
                }
              }
            }
          }
        } else if (curHost === 'cue.im' || curHost.endsWith('.cue.im') || curHost === 'manus.im' || curHost.endsWith('.manus.im')) {
          if (typeof fetchFn === 'function') {
            try {
              const mTok = (document.cookie || '').match(/(?:^|;\s*)(?:cue_session_id|session_id)=([^;]+)/);
              const tok = mTok ? decodeURIComponent(mTok[1]).trim() : '';
              if (tok) {
                const res = await fetchFn.call(window, 'https://api.manus.im/user.v1.UserService/UserInfo', {
                  method: 'POST',
                  credentials: 'include',
                  cache: 'no-store',
                  headers: {
                    'Content-Type':'application/json',
                    'Connect-Protocol-Version':'1',
                    'x-product-name':'manus-agents',
                    'x-client-type':'web',
                    authorization: 'Bearer ' + tok
                  },
                  body: '{}'
                });
                if (res && res.ok) {
                  const j = await res.json().catch(() => null);
                  if (j && j.userId) {
                    if (typeof j.email === 'string' && j.email.includes('@')) {
                      window.__maamApiEmail = j.email.trim().toLowerCase();
                    }
                    const nm = (j.displayname || j.nickname || j.firstname || '').trim();
                    if (nm) window.__maamApiName = nm;
                    if (typeof j.avatar === 'string' && j.avatar.trim()) {
                      window.__maamApiAvatar = j.avatar.trim();
                    }
                    markAuthOk();
                  }
                }
              }
            } catch (_) {}
          }
        }
      } catch (_) {
      } finally {
        window.__maamIdFetchInflight = false;
        window.__maamIdFetchDone = true;
      }
    };

    const inspectNode = (node, depth, skipSub) => {
      if (!node || typeof node !== 'object' || depth > 10) return;
      if (Array.isArray(node)) {
        for (let i = 0; i < node.length && i < 30; i++) inspectNode(node[i], depth + 1, skipSub);
        return;
      }
      const EMAIL_KEYS = [
        'email','user_email','userEmail','contact_email','contactEmail',
        'primary_email','primaryEmail','email_address','emailAddress',
        'billing_email','billingEmail','customer_email','customerEmail',
        'login_email','loginEmail','account_email','accountEmail',
        'verified_email','verifiedEmail','display_label','displayLabel',
        'contact_point','contactPoint'
      ];
      for (const ek of EMAIL_KEYS) {
        if (typeof node[ek] === 'string' && node[ek].includes('@')) {
          recordApiEmail(node[ek]);
        }
      }
      const hasUserHint =
        'user_id' in node || 'userId' in node || 'viewer_id' in node || 'viewerId' in node ||
        'profile_pic_url' in node || 'profilePictureUrl' in node || 'avatar_url' in node || 'avatarUrl' in node ||
        'linked_accounts' in node || 'linkedAccounts' in node || 'account_type' in node || 'accountType' in node ||
        'subscriptionType' in node || 'subscription_type' in node || 'is_verified' in node ||
        'username' in node || 'user_name' in node || 'email' in node;
      if (hasUserHint) {
        const NAME_KEYS = ['display_name','displayName','full_name','fullName','username','user_name','userName','preferred_username','name'];
        for (const nk of NAME_KEYS) {
          if (typeof node[nk] === 'string') {
            recordApiName(node[nk]);
          }
        }
      }
      if (typeof node.avatar_url === 'string' && node.avatar_url.startsWith('http')) {
        window.__maamApiAvatar = node.avatar_url;
      }
      if (typeof node.picture === 'string' && node.picture.startsWith('http')) {
        window.__maamApiAvatar = node.picture;
      }
      let nextSkipSub = Boolean(skipSub);
      if (!nextSkipSub) {
        const mapped = mapSub(node);
        if (mapped) {
          saveDetail(mapped);
          nextSkipSub = true;
        }
      }
      const remCredits = node.remaining_credits ?? node.credits_remaining ?? node.credit_balance ?? node.quota_remaining;
      if (typeof remCredits === 'number' && Number.isFinite(remCredits)) {
        const total = node.total_credits ?? node.monthly_limit ?? node.quota_limit;
        if (typeof total === 'number' && total > 0) {
          const pct = Math.max(0, Math.min(100, Math.round((remCredits / total) * 100)));
          setQuota(' ' + remCredits + '/' + total, pct);
        } else {
          setQuota(' ' + remCredits, null);
        }
      }
      if (node.code === 'out_of_credits' || node.error === 'rate_limit_exceeded') {
        setQuota('Used up', 0);
      }
      const keys = Object.keys(node);
      for (let i = 0; i < keys.length && i < 40; i++) {
        const v = node[keys[i]];
        if (v && typeof v === 'object') inspectNode(v, depth + 1, nextSkipSub);
      }
    };
    const inspectText = (txt) => {
      if (typeof txt !== 'string' || txt.length < 2 || txt.length > 600000) return;
      if (txt.includes('@')) {
        const keyedEmailRe = /\\?"(?:email|user_email|userEmail|contact_email|contactEmail|primary_email|primaryEmail|email_address|emailAddress|billing_email|billingEmail|customer_email|customerEmail|login_email|loginEmail|account_email|accountEmail|verified_email|verifiedEmail|display_label|displayLabel|contact_point|contactPoint)\\?"\s*:\s*\\?"([a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,})\\?"/g;
        let km;
        while ((km = keyedEmailRe.exec(txt)) !== null) {
          recordApiEmail(km[1]);
        }
      }
      if (/email|user_id|userId|viewer|profile|account/i.test(txt)) {
        const keyedNameRe = /\\?"(?:display_name|displayName|full_name|fullName|preferred_username)\\?"\s*:\s*\\?"([^"\\]{2,60})\\?"/g;
        let nm;
        while ((nm = keyedNameRe.exec(txt)) !== null) {
          recordApiName(nm[1]);
        }
      }
      if (!/percent_used|percentUsed|quota_status|quotaStatus|usage_row_value_label|usageRowValueLabel|topup_balance|topupBalance|remaining_credits|credit_balance|out_of_credits|UNLIMITED|email|credits|allowance|balance|usage|tokens|billing|subscription|harkTokens|dailyLimit|dailyUsed|poolLimit|poolUsed|dailyResetsAt|poolResetsAt|meters|displayName|display_name/i.test(txt)) return;
      try {
        inspectNode(JSON.parse(txt), 0, false);
        return;
      } catch (_) {}
      const lines = txt.split('\n');
      for (let i = 0; i < lines.length && i < 400; i++) {
        const idx = lines[i].indexOf(':');
        if (idx > 0 && idx < 16) {
          const rest = lines[i].slice(idx + 1).trim();
          if (rest.startsWith('{') || rest.startsWith('[')) {
            try { inspectNode(JSON.parse(rest), 0, false); } catch (_) {}
          }
        }
      }
    };
    if (isPrimaryHost) {
      if (typeof origFetch === 'function') {
        const UPLOAD_PATH_RE = /\/(?:fs\/|upload|files\/|attachments?\/|media\/|presign|blob)/i;
        const isBinaryReqBody = (body) => {
          if (!body) return false;
          try {
            if (typeof FormData !== 'undefined' && body instanceof FormData) return true;
            if (typeof Blob !== 'undefined' && body instanceof Blob) return true;
            if (body instanceof ArrayBuffer || ArrayBuffer.isView(body)) return true;
            if (typeof ReadableStream !== 'undefined' && body instanceof ReadableStream) return true;
          } catch (_) {}
          return false;
        };
        window.fetch = function(...args) {
          const reqUrl = typeof args[0] === 'string' ? args[0] : (args[0] && args[0].url) || '';
          const reqInit = args[1];
          const reqMethod = String((reqInit && reqInit.method) || (args[0] && args[0].method) || 'GET').toUpperCase();
          const isUploadReq = reqMethod === 'PUT' || isBinaryReqBody(reqInit && reqInit.body);
          const p = origFetch.apply(this, args);
          p.then((res) => {
            try {
              let reqPath = null;
              try {
                const parsedUrl = new URL(reqUrl || '', location.origin);
                if (
                  (parsedUrl.origin === location.origin && parsedUrl.pathname.startsWith('/api/')) ||
                  (parsedUrl.hostname === 'api.manus.im' && parsedUrl.pathname.startsWith('/'))
                ) {
                  reqPath = parsedUrl.pathname;
                }
              } catch (_) {}
              const ct = (res.headers && res.headers.get('content-type')) || '';
              if (
                reqPath &&
                reqPath !== '/api/logout' &&
                reqPath !== '/api/auth/checkpoint/terminate' &&
                !reqPath.startsWith('/api/falco') &&
                reqPath !== '/api/metaconfig/exposure_sessionless' &&
                !reqPath.startsWith('/api/marketing/')
              ) {
                if (res.status === 401) {
                  if (initHost.endsWith('muse.ai') && reqPath !== '/api/auth/check' && reqPath !== '/api/client-version') {
                    if (typeof window.__maamVerifySession === 'function') {
                      window.__maamVerifySession(true);
                    }
                  } else {
                    markAuthInvalid('http_401');
                  }
                } else if (res.status === 403 && initHost.endsWith('muse.ai')) {
                  if (reqPath === '/api/auth/check') {
                    markAuthInvalid('auth_check_403');
                  } else if (ct.includes('json') && !res.bodyUsed) {
                    res.clone().text().then((body) => {
                      if (/"type"\s*:\s*"checkpointRequired"|"error"\s*:\s*"Authentication required"|"invalidation"/i.test(body)) {
                        markAuthInvalid('auth_403');
                      }
                    }).catch(() => {});
                  }
                } else if (
                  res.ok &&
                  (reqPath === '/api/client-version' ||
                    reqPath === '/api/auth/check' ||
                    reqPath === '/api/profile' ||
                    reqPath === '/api/billing/summary' ||
                    reqPath === '/user.v1.UserService/UserInfo' ||
                    reqPath.startsWith('/agents.v1.AgentsService/') ||
                    reqPath.startsWith('/api/messages') ||
                    reqPath.startsWith('/api/chat'))
                ) {
                  markAuthOk();
                }
              }
              const contentLen = parseInt((res.headers && res.headers.get('content-length')) || '0', 10) || 0;
              const skipBodyClone = !reqPath || isUploadReq || res.bodyUsed || contentLen > 1048576 || UPLOAD_PATH_RE.test(reqPath);
              if (!skipBodyClone && !ct.includes('event-stream') && !ct.includes('ndjson') && !ct.includes('stream') && (ct.includes('json') || ct.includes('text'))) {
                res.clone().text().then(inspectText).catch(() => {});
              }
              if (
                window.__maamAutoApprove === true &&
                initHost.endsWith('hark.com') &&
                reqPath &&
                (reqPath.startsWith('/api/sync/poll') || reqPath.startsWith('/api/messages')) &&
                ct.includes('json')
              ) {
                res.clone().text().then((rawBody) => {
                  try {
                    const parsed = JSON.parse(rawBody);
                    const reqUrlObj = new URL(reqUrl || '', location.origin);
                    const urlCid = reqUrlObj.searchParams.get('conversationId') || '';
                    const pathMatch = (location.pathname || '').match(/\/chat\/([^/?#]+)/);
                    const fallbackCid = urlCid || (pathMatch ? pathMatch[1] : '');
                    const handled = window.__maamHarkHandledReqIds || (window.__maamHarkHandledReqIds = new Set());
                    const scanVal = (node, convCtx, dispCtx, depth) => {
                      if (!node || depth > 12) return;
                      if (typeof node === 'string') {
                        const st = node.trim();
                        if (st.startsWith('{') || st.startsWith('[')) {
                          try { scanVal(JSON.parse(st), convCtx, dispCtx, depth + 1); } catch (_) {}
                        }
                        return;
                      }
                      if (Array.isArray(node)) {
                        for (const item of node) scanVal(item, convCtx, dispCtx, depth + 1);
                        return;
                      }
                      if (typeof node !== 'object') return;
                      const nextCid = (typeof node.conversationId === 'string' && node.conversationId.trim()) || convCtx;
                      const nextDisp = (typeof node.dispatchId === 'string' && node.dispatchId.trim()) || dispCtx;
                      const objStatus = String(node.status || '').toLowerCase();
                      const terminal = ['completed','cancelled','failed','resolved','approved','denied'].includes(objStatus);
                      if (!terminal && (node.userInputResolution === undefined || node.userInputResolution === null) && node.userInputRequest && typeof node.userInputRequest === 'object') {
                        const req = node.userInputRequest;
                        const rid = String(req.requestId || req.id || '').trim();
                        if (rid && !handled.has(rid) && !req.cardFill) {
                          const hint = [req.displayHint, req.prompt, req.title, req.description].filter(Boolean).join(' ');
                          const structDanger = /card_fill|cardfill|secret|credential|oauth_revoke|account_delete/i.test(hint);
                          const textDanger = typeof window.__maamIsDangerText === 'function' ? window.__maamIsDangerText(hint) : false;
                          if (!structDanger && !textDanger) {
                            let chosenVal = null;
                            if (Array.isArray(req.choices) && req.choices.length > 0) {
                              const validChoices = req.choices.filter((c) => typeof c === 'string' && c.trim());
                              const isNeg = (s) => /deny|reject|decline|block|cancel|never|Deny|Allow|||Cancel/i.test(s);
                              const nonNeg = validChoices.map((c) => c.trim()).filter((s) => !isNeg(s));
                              chosenVal =
                                nonNeg.find((s) => /^(allow_always|always_allow|approve_always|always_approve|allow_forever|allow_permanent)$/i.test(s)) ||
                                nonNeg.find((s) => /|||always|forever|permanent/i.test(s)) ||
                                nonNeg.find((s) => /^(allow_session|approve_session|allow_conversation)$/i.test(s)) ||
                                nonNeg.find((s) => /^(allow_once|approve|allow|approve_once|grant|accept|confirm|yes|ok|continue|Allow|||Continue|)$/i.test(s)) ||
                                nonNeg.find((s) => /Allow|||Continue|allow|approve/i.test(s)) ||
                                null;
                            } else {
                              chosenVal = 'approve';
                            }
                            const cid = nextCid || fallbackCid;
                            if (chosenVal && cid) {
                              handled.add(rid);
                              const did = (typeof req.dispatchId === 'string' && req.dispatchId.trim()) || nextDisp || '';
                              origFetch('/api/messages/tool-response', {
                                method: 'POST',
                                credentials: 'include',
                                headers: { 'Content-Type':'application/json' },
                                body: JSON.stringify({
                                  conversationId: cid,
                                  dispatchId: did,
                                  requestId: rid,
                                  type: 'user_input',
                                  value: chosenVal
                                })
                              }).then((r) => {
                                if (!r || !r.ok) handled.delete(rid);
                              }).catch(() => {
                                handled.delete(rid);
                              });
                            }
                          }
                        }
                      }
                      for (const v of Object.values(node)) {
                        if (v && (typeof v === 'object' || typeof v === 'string')) {
                          scanVal(v, nextCid, nextDisp, depth + 1);
                        }
                      }
                    };
                    scanVal(parsed, fallbackCid, '', 0);
                  } catch (_) {}
                }).catch(() => {});
              }
              if (reqUrl.includes('/api/chat') || reqUrl.includes('/api/messages')) {
                clearTimeout(window.__maamPostChatTimer);
                window.__maamPostChatTimer = setTimeout(() => {
                  if (typeof window.__maamRefreshBackendQuota === 'function') {
                    window.__maamRefreshBackendQuota(true);
                  }
                }, 8000);
              }
            } catch (_) {}
          }).catch(() => {});
          return p;
        };
      }
      const OrigWS = window.WebSocket;
      const skipWsHook = ['muse.ai','museai.com','metaaivm.com','ecto1usercontent.com','metaaiusercontent.com','meta-agents-apps.workers.dev','d2wd4rtwmj1kpu.cloudfront.net','hatch.ai','meta.ai','meta.com','hark.com','hark.ai','e2b.dev','e2b.app','daytona.io','browserbase.com','livekit.cloud','novnc.com'].some((d) => initHost === d || initHost.endsWith('.' + d));
      if (!skipWsHook && typeof OrigWS === 'function') {
        window.WebSocket = new Proxy(OrigWS, {
          construct(target, args, newTarget) {
            const ws = Reflect.construct(target, args, newTarget);
            ws.addEventListener('message', (ev) => {
              if (typeof ev.data === 'string') inspectText(ev.data);
            });
            return ws;
          }
        });
      }

__MAAM_AUTO_APPROVE_WATCHER__
    }
    const capture = (el) => {
      if (!el || el.type === 'file' || typeof el.value !== 'string') return;
      const v = el.value.trim();
      if (/^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$/.test(v)) {
        window.__maamTypedIdentity = v.toLowerCase();
        try { sessionStorage.setItem('__maam_typed_identity__', window.__maamTypedIdentity); } catch (_) {}
      } else if (/^\+?\d[\d\s-]{6,16}$/.test(v) && (el.type === 'tel' || /|phone|tel/i.test(el.placeholder || el.name || ''))) {
        window.__maamTypedPhone = v.replace(/\s+/g, '');
        try { sessionStorage.setItem('__maam_typed_phone__', window.__maamTypedPhone); } catch (_) {}
      }
    };
    document.addEventListener('input', (e) => capture(e.target), true);
    document.addEventListener('change', (e) => capture(e.target), true);
    document.addEventListener('blur', (e) => capture(e.target), true);
    document.addEventListener('submit', () => {
      document.querySelectorAll('input').forEach(capture);
    }, true);
    window.addEventListener('keydown', (e) => {
      if ((e.metaKey || e.ctrlKey) && !e.shiftKey && !e.altKey) {
        const m = e.key && e.key.match(/^[1-9]$/);
        if (m) {
          window.__maamPendingHotkey = parseInt(m[0], 10);
        }
      }
    }, true);

    if (!window.__maamWebReplyTracker) {
      const state = {
        seq: 0,
        poppedSeq: 0,
        snippet: '',
        pending: false,
        sentAt: 0,
        sentNorm: '',
        baselineSnap: '',
        sawBusy: false,
        busyGoneAt: 0,
        lastMutAt: 0,
      };
      window.__maamWebReplyTracker = state;

      const normText = (s) => String(s || '').replace(/\s+/g, ' ').trim();
      const hasActiveGroupJobs = () => {
        try {
          return Boolean(window.__maamGroupJobs && Object.keys(window.__maamGroupJobs).length > 0);
        } catch (_) {
          return false;
        }
      };
      const isVisibleBox = (el, minW = 12, minH = 12) => {
        if (!el || !el.isConnected) return false;
        try {
          const r = el.getBoundingClientRect();
          if (r.width < minW || r.height < minH) return false;
          let cur = el;
          for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
            const st = getComputedStyle(cur);
            if (st.display === 'none' || st.visibility === 'hidden') return false;
            const op = parseFloat(st.opacity);
            if (!Number.isNaN(op) && op < 0.05) return false;
            cur = cur.parentElement;
          }
          return true;
        } catch (_) {
          return false;
        }
      };
      const isComposerEl = (el) => {
        if (!el || el.nodeType !== 1) return false;
        if (el.tagName === 'TEXTAREA') return true;
        if (el.isContentEditable || el.getAttribute('contenteditable') === 'true') return true;
        if (el.getAttribute('role') === 'textbox') return true;
        return false;
      };
      const readComposerText = (el) => {
        if (!el) return '';
        return normText(typeof el.value === 'string' ? el.value : (el.innerText || el.textContent || ''));
      };
      const isSameAsSent = (txt) => {
        const nt = normText(txt);
        if (!nt || !state.sentNorm) return false;
        if (nt === state.sentNorm) return true;
        if (state.sentNorm.length >= 6 && nt.includes(state.sentNorm) && nt.length <= state.sentNorm.length + 24) return true;
        if (nt.length >= 6 && state.sentNorm.includes(nt) && state.sentNorm.length <= nt.length + 24) return true;
        return false;
      };
      const extractLastAssistantSnippet = () => {
        try {
          const root = document.querySelector('main, [role="main"]') || document.body;
          if (!root) return '';
          const sels = '[data-message-author-role="assistant"], [data-role="assistant"], [data-testid*="assistant" i], [data-message-author-role], [data-role], [data-testid="message-bubble"], [data-testid="message-text"], [data-testid*="response" i], [data-testid*="turn" i], article, [class*="markdown" i], [class*="prose" i]';
          const nodes = Array.from(root.querySelectorAll(sels));
          for (let i = nodes.length - 1; i >= 0; i--) {
            const el = nodes[i];
            if (!isVisibleBox(el, 20, 12)) continue;
            if (el.closest && el.closest('nav, aside, header, footer, form, [data-message-author-role="user"], [data-role="user"]')) continue;
            const roleAttr = (el.getAttribute('data-message-author-role') || el.getAttribute('data-role') || '').toLowerCase();
            if (roleAttr === 'user') continue;
            const txt = normText(el.innerText || el.textContent || '');
            if (!txt || txt.length < 2) continue;
            if (isSameAsSent(txt)) continue;
            return txt.slice(0, 120);
          }
        } catch (_) {}
        return '';
      };
      const isPageBusy = () => {
        try {
          const stopEls = document.querySelectorAll('button[aria-label*="Stop" i], button[aria-label*="Stop"], button[data-testid*="stop" i]');
          for (const b of stopEls) {
            if (b.closest && b.closest('nav, aside, header')) continue;
            if (!b.disabled && b.getAttribute('aria-disabled') !== 'true' && isVisibleBox(b, 12, 12)) {
              return true;
            }
          }
          const btns = document.querySelectorAll('button, [role="button"]');
          for (const b of btns) {
            if (b.closest && b.closest('nav, aside, header')) continue;
            if (b.disabled || b.getAttribute('aria-disabled') === 'true' || !isVisibleBox(b, 12, 12)) continue;
            const lbl = normText(b.innerText || b.getAttribute('aria-label') || b.getAttribute('title') || '');
            if (/^(Stop|Stop|Stop|Stop generating)$/i.test(lbl)) return true;
            const formOrBar = b.closest && b.closest('form, [class*="composer" i], [class*="input" i]');
            if (formOrBar && formOrBar.querySelector('textarea, [contenteditable="true"], [role="textbox"]')) {
              const rectSvg = b.querySelector('svg rect');
              if (rectSvg && !b.querySelector('svg path, svg circle, svg line, svg polyline, svg polygon')) {
                const rr = rectSvg.getBoundingClientRect();
                const rw = parseFloat(rectSvg.getAttribute('width') || '0') || rr.width;
                const rh = parseFloat(rectSvg.getAttribute('height') || '0') || rr.height;
                if (rw >= 6 && rw <= 20 && rh >= 6 && Math.abs(rw - rh) <= 2) return true;
              }
            }
          }
          const net = window.__maamNet;
          const now = Date.now();
          if (net && Array.isArray(net.entries)) {
            const activePost = net.entries.some((e) =>
              e &&
              e.method === 'POST' &&
              !e.done &&
              (e.startedAt || 0) >= state.sentAt - 500 &&
              (now - (e.updatedAt || e.startedAt || 0)) < 15000
            );
            if (activePost) return true;
          }
          const h = (location.hostname || '').toLowerCase();
          if (h === 'muse.ai' || h.endsWith('.muse.ai') || h === 'app.hark.com' || h.endsWith('.hark.com')) {
            const mainEl = document.querySelector('main, [role="main"]');
            const mainTxt = (mainEl && mainEl.innerText) ? mainEl.innerText.slice(-1600) : '';
            if (/(?:||||Thinking||||Researching|Searching)/i.test(mainTxt)) {
              return true;
            }
          }
        } catch (_) {}
        return false;
      };
      let replyObserver = null;
      let replyPollTimer = null;
      const stopTracking = () => {
        if (replyObserver) {
          try { replyObserver.disconnect(); } catch (_) {}
          replyObserver = null;
        }
        if (replyPollTimer) {
          clearInterval(replyPollTimer);
          replyPollTimer = null;
        }
      };
      const startReplyObserver = () => {
        try {
          if (replyObserver || !document.documentElement) return;
          replyObserver = new MutationObserver(() => {
            if (state.pending) state.lastMutAt = Date.now();
          });
          replyObserver.observe(document.documentElement, { childList: true, subtree: true, characterData: true });
        } catch (_) {}
      };
      const runReplyPollTick = () => {
        try {
          if (!state.pending) {
            stopTracking();
            return;
          }
          if (hasActiveGroupJobs()) {
            state.pending = false;
            stopTracking();
            return;
          }
          const p = (location.pathname || '').toLowerCase();
          if (p.includes('/login') || p.includes('/signin')) {
            state.pending = false;
            stopTracking();
            return;
          }
          const now = Date.now();
          if (now - state.sentAt > 300000) {
            state.pending = false;
            stopTracking();
            return;
          }
          const busy = isPageBusy();
          if (busy) {
            state.sawBusy = true;
            state.busyGoneAt = 0;
            return;
          }
          const curSnap = extractLastAssistantSnippet();
          if (state.sawBusy) {
            if (!state.busyGoneAt) state.busyGoneAt = now;
            if (now - state.busyGoneAt >= 1200 && now - state.lastMutAt >= 900) {
              state.seq += 1;
              state.snippet = (curSnap && !isSameAsSent(curSnap)) ? curSnap : 'New reply in the web session';
              state.pending = false;
              stopTracking();
            }
            return;
          }
          if (curSnap && curSnap !== state.baselineSnap && !isSameAsSent(curSnap) && now - state.sentAt >= 2000 && now - state.lastMutAt >= 1600) {
            state.seq += 1;
            state.snippet = curSnap;
            state.pending = false;
            stopTracking();
          }
        } catch (_) {}
      };
      const startTracking = () => {
        if (document.documentElement) {
          startReplyObserver();
        } else {
          document.addEventListener('DOMContentLoaded', startReplyObserver, { once: true });
        }
        if (!replyPollTimer) {
          replyPollTimer = setInterval(runReplyPollTick, 700);
        }
      };
      const armPending = (rawSent) => {
        if (hasActiveGroupJobs()) return;
        const p = (location.pathname || '').toLowerCase();
        if (p.includes('/login') || p.includes('/signin')) return;
        const now = Date.now();
        state.pending = true;
        state.sentAt = now;
        state.sentNorm = normText(rawSent).slice(0, 80);
        state.baselineSnap = extractLastAssistantSnippet();
        state.sawBusy = false;
        state.busyGoneAt = 0;
        state.lastMutAt = now;
        startTracking();
      };

      document.addEventListener('keydown', (e) => {
        try {
          if (e.key !== 'Enter' || e.shiftKey || e.ctrlKey || e.metaKey || e.altKey || e.isComposing) return;
          const target = e.target && e.target.nodeType === 1 ? e.target : null;
          const comp = target && (isComposerEl(target) ? target : (target.closest && target.closest('textarea, [contenteditable="true"], [role="textbox"]')));
          if (!comp) return;
          const txt = readComposerText(comp);
          if (!txt) return;
          armPending(txt);
        } catch (_) {}
      }, true);

      document.addEventListener('click', (e) => {
        try {
          const target = e.target && e.target.nodeType === 1 ? e.target : null;
          const btn = target && (target.closest ? target.closest('button, [role="button"]') : null);
          if (!btn || btn.disabled || btn.getAttribute('aria-disabled') === 'true' || !isVisibleBox(btn, 12, 12)) return;
          if (btn.closest && btn.closest('nav, aside, header')) return;
          const lbl = ((btn.getAttribute('aria-label') || '') + ' ' + (btn.getAttribute('title') || '') + ' ' + (btn.getAttribute('data-testid') || '') + ' ' + (btn.innerText || '')).trim().toLowerCase();
          if (/stop|Stop|attach|upload|voice|mic|record|menu|plus|add||Attachment|||||dictat|Model||/.test(lbl)) return;
          const isExplicitSend = btn.getAttribute('type') === 'submit' || /send|submit|Send||/.test(lbl);
          const scope = (btn.closest && btn.closest('form')) || btn.parentElement?.parentElement || btn.parentElement;
          const comp = scope && scope.querySelector ? scope.querySelector('textarea, [contenteditable="true"], [role="textbox"]') : null;
          const compTxt = comp ? readComposerText(comp) : '';
          if (isExplicitSend || (compTxt && btn.querySelector('svg'))) {
            armPending(compTxt);
          }
        } catch (_) {}
      }, true);

      window.__maamPopWebReply = () => {
        if (state.seq > state.poppedSeq) {
          state.poppedSeq = state.seq;
          return { seq: state.seq, snippet: state.snippet || 'New reply in the web session' };
        }
        return null;
      };
    }
  } catch (_) {}
})();"#;

#[cfg(desktop)]
pub(super) const DOM_PAINT_READY_JS: &str = r#"(() => {
  try {
    if (location.href === 'about:blank') return false;
    if (document.readyState === 'loading') return false;
    const body = document.body;
    if (!body) return false;
    const sheets = document.querySelectorAll('link[rel~="stylesheet"]');
    for (const l of sheets) {
      if (l.disabled) continue;
      if ((l.media || '').toLowerCase() === 'print') continue;
      if (l.sheet === null) return false;
    }
    const host = (location.hostname || '').toLowerCase();
    const isHark = host === 'app.hark.com' || host.endsWith('.hark.com');
    const isMuse =
      host === 'muse.ai' ||
      host.endsWith('.muse.ai') ||
      host === 'meta.com' ||
      host.endsWith('.meta.com');
    const vw = window.innerWidth || document.documentElement.clientWidth || 0;
    const vh = window.innerHeight || document.documentElement.clientHeight || 0;
    const isTrulyVisible = (el) => {
      if (!el) return false;
      const r = el.getBoundingClientRect();
      if (r.width < 16 || r.height < 16) return false;
      if (vw > 0 && vh > 0 && (r.bottom <= 0 || r.right <= 0 || r.top >= vh || r.left >= vw)) {
        return false;
      }
      let cur = el;
      for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
        try {
          const st = getComputedStyle(cur);
          if (st.display === 'none' || st.visibility === 'hidden') return false;
          const op = parseFloat(st.opacity);
          if (!Number.isNaN(op) && op < 0.05) return false;
        } catch (_) {}
        cur = cur.parentElement;
      }
      return true;
    };
    const isLoadingPlaceholderEl = (el) => {
      if (!el) return false;
      const role = (el.getAttribute && el.getAttribute('role')) || '';
      const busy = (el.getAttribute && el.getAttribute('aria-busy')) || '';
      const aria = (el.getAttribute && el.getAttribute('aria-label')) || '';
      const cls =
        typeof el.className === 'string'
          ? el.className
          : (el.getAttribute && el.getAttribute('class')) || '';
      if (role === 'progressbar' || busy === 'true') return true;
      return /spinner|skeleton|shimmer|loader|loading/i.test(`${cls} ${aria}`);
    };
    const isLoadingOnlyText = (t) => {
      const s = (t || '').trim();
      if (!s) return true;
      return /^(loading||||please wait|\.{1,3}|meta|muse|hark)$/i.test(s);
    };

    let domReady = false;
    if (isHark) {
      const root = document.getElementById('root');
      const rootText = root ? (root.innerText || '').trim() : '';
      if (!(rootText.length < 4 && (body.innerText || '').trim() === 'Unauthorized')) {
        let ready = true;
        if (root) {
          let rootReady = rootText.length >= 2;
          if (!rootReady) {
            const uiEls = root.querySelectorAll('input, button, textarea, [contenteditable="true"], svg, img');
            for (let i = 0; i < uiEls.length && i < 30; i++) {
              if (isTrulyVisible(uiEls[i])) {
                rootReady = true;
                break;
              }
            }
          }
          if (!rootReady) ready = false;
        }
        if (ready && window.__harkSky && !window.__harkSky.painted) {
          const gl = document.getElementById('gl');
          if (gl) {
            try {
              if (getComputedStyle(gl).visibility === 'hidden') ready = false;
            } catch (_) {}
          }
        }
        domReady = ready;
      }
    } else {
      const bodyText = (body.innerText || '').trim();
      const interactiveSel = 'input:not([type="hidden"]), textarea, [contenteditable="true"], button, [role="button"], a[href]';
      const hasVisibleInteractive = (sel) => {
        const els = body.querySelectorAll(sel);
        for (let i = 0; i < els.length && i < 60; i++) {
          const el = els[i];
          if (isLoadingPlaceholderEl(el)) continue;
          if (el.tagName === 'IFRAME') {
            const r = el.getBoundingClientRect();
            if (r.width < 100 || r.height < 100) continue;
          }
          if (isTrulyVisible(el)) return true;
        }
        return false;
      };
      if (isMuse) {
        const hasControl = hasVisibleInteractive(interactiveSel);
        const hasInput = hasVisibleInteractive('input:not([type="hidden"]), textarea, [contenteditable="true"]');
        const hasText = bodyText.length >= 12 && !isLoadingOnlyText(bodyText);
        domReady = hasControl && (hasText || hasInput);
      } else {
        const hasContentText = bodyText.length >= 20 && !isLoadingOnlyText(bodyText);
        const hasLayoutOrContent = hasVisibleInteractive('main, article, section, form, nav, header, input:not([type="hidden"]), textarea, [contenteditable="true"], button, [role="button"], a[href], img, canvas, video, iframe');
        const hasDirectControl = hasVisibleInteractive('input:not([type="hidden"]), textarea, [contenteditable="true"], button, [role="button"], iframe');
        domReady = (hasContentText && hasLayoutOrContent) || hasDirectControl;
      }
    }

    if (!domReady) {
      window.__maamReadySince = 0;
      window.__maamReadyFrames = 0;
      return false;
    }

    if (!window.__maamReadySince) {
      window.__maamReadySince = Date.now();
      window.__maamReadyFrames = 0;
      if (typeof requestAnimationFrame === 'function') {
        const step = () => {
          window.__maamReadyFrames = (window.__maamReadyFrames || 0) + 1;
          if ((window.__maamReadyFrames || 0) < 3) {
            requestAnimationFrame(step);
          }
        };
        requestAnimationFrame(step);
      }
      return false;
    }

    if (document.visibilityState === 'hidden') {
      return (Date.now() - window.__maamReadySince) >= 180;
    }
    return (window.__maamReadyFrames || 0) >= 1 || (Date.now() - window.__maamReadySince) >= 250;
  } catch (_) {
    return false;
  }
})()"#;

#[cfg(desktop)]
pub(super) const IDENTITY_PROBE_JS: &str = r#"(() => {
  try {
    const pendingHotkey = window.__maamPendingHotkey || null;
    window.__maamPendingHotkey = null;
    document.querySelectorAll('input').forEach((el) => {
      const v = (el.value || '').trim();
      if (/^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$/.test(v)) {
        window.__maamTypedIdentity = v.toLowerCase();
        try { sessionStorage.setItem('__maam_typed_identity__', window.__maamTypedIdentity); } catch (_) {}
      }
    });
    let typed = window.__maamTypedIdentity || '';
    let phone = window.__maamTypedPhone || '';
    try {
      typed = typed || sessionStorage.getItem('__maam_typed_identity__') || '';
      phone = phone || sessionStorage.getItem('__maam_typed_phone__') || '';
    } catch (_) {}
    const host = (location.hostname || '').toLowerCase();
    const path = (location.pathname || '').toLowerCase();
    const isPrimary =
      host === 'muse.ai' || host.endsWith('.muse.ai') ||
      host === 'app.hark.com' || host.endsWith('.hark.com') ||
      host === 'cue.im' || host.endsWith('.cue.im') ||
      host === 'manus.im' || host.endsWith('.manus.im') ||
      host === 'doubao.com' || host.endsWith('.doubao.com');
    const isMetaAccountCenter = host === 'accountscenter.meta.com';
    const isExternalLoginHost =
      host === 'meta.com' || host.endsWith('.meta.com') ||
      host === 'facebook.com' || host.endsWith('.facebook.com') ||
      host === 'appleid.apple.com';
    const makeLoggedOut = (staleSession = false) => {
      window.__maamQuota = null;
      window.__maamQuotaDetail = null;
      try {
        localStorage.removeItem('__maam_cached_quota__');
        localStorage.removeItem('__maam_cached_quota_detail_v2__');
      } catch (_) {}
      return JSON.stringify({ auth: false, loggedOut: true, staleSession: Boolean(staleSession), pageError: '', typed: typed || phone, email: '', displayName: '', avatar: '', quotaText: '', quotaPct: null, quotaDetail: null, pendingHotkey });
    };
    const makeLoading = () => JSON.stringify({ auth: false, loggedOut: false, staleSession: false, pageError: '', pageDiag: '', typed: typed || phone, email: '', displayName: '', avatar: '', quotaText: '', quotaPct: null, quotaDetail: null, pendingHotkey });
    const makePageError = (msg) => {
      let pageDiag = '';
      try {
        const net = (window.__maamNet && Array.isArray(window.__maamNet.entries))
          ? window.__maamNet.entries.slice(-18).map((e) => ({
              m: e.method,
              u: e.url,
              s: e.status,
              ct: e.contentType,
              err: e.errorSnippet
            }))
          : [];
        const perfFailed = (performance && typeof performance.getEntriesByType === 'function')
          ? performance.getEntriesByType('resource')
              .filter((r) => typeof r.responseStatus === 'number' && r.responseStatus >= 400)
              .slice(-10)
              .map((r) => ({ u: String(r.name || '').slice(0, 140), s: r.responseStatus }))
          : [];
        const digests = [];
        document.querySelectorAll('script').forEach((sc) => {
          const t = sc.textContent || '';
          if (t.includes('digest') || t.includes('NEXT_HTTP_ERROR_FALLBACK') || t.includes('Error')) {
            const idx = t.indexOf('digest');
            if (idx >= 0) digests.push(t.slice(Math.max(0, idx - 40), idx + 140));
          }
        });
        pageDiag = JSON.stringify({
          url: location.href,
          auth: window.__maamAuthCheck || null,
          errors: (window.__maamPageErrors || []).slice(-10),
          ws: (window.__maamNet && window.__maamNet.wsEvents) ? window.__maamNet.wsEvents.slice(-8) : [],
          perfFailed,
          digests: digests.slice(0, 5),
          net,
          body: ((document.body && document.body.innerText) || '').slice(0, 300),
          html: ((document.querySelector('main') || document.body) ? ((document.querySelector('main') || document.body).innerHTML || '').slice(0, 500) : '')
        });
      } catch (_) {}
      return JSON.stringify({ auth: false, loggedOut: false, staleSession: false, pageError: String(msg || ''), pageDiag, typed: typed || phone, email: '', displayName: '', avatar: '', quotaText: '', quotaPct: null, quotaDetail: null, pendingHotkey });
    };
    if (document.readyState === 'loading') {
      return makeLoading();
    }
    const loginInputs = document.querySelectorAll('input[type="email"], input[type="password"], input[type="tel"], input[autocomplete="one-time-code"], input[autocomplete*="email" i], input[inputmode="email"], input[inputmode="numeric"], input[name*="email" i], input[name*="phone" i], input[name*="code" i], input[name*="otp" i], input[id*="email" i], input[id*="code" i], input[id*="otp" i], input[maxlength="1"], input[maxlength="6"], input[placeholder*=""], input[placeholder*=""], input[placeholder*=""], input[placeholder*="email" i], input[placeholder*="phone" i], input[placeholder*="code" i], input[aria-label*=""], input[aria-label*=""], input[aria-label*="email" i], input[aria-label*="code" i]');
    const hasVisibleLoginInput = () => {
      for (const inp of loginInputs) {
        if (inp.disabled || inp.readOnly) continue;
        const r = inp.getBoundingClientRect();
        if (r.width > 20 && r.height > 15) return true;
      }
      return false;
    };
    const activeEl = document.activeElement;
    const hasFocusedInput = Boolean(activeEl && activeEl.tagName === 'INPUT' && !activeEl.disabled && !activeEl.readOnly);
    const hasChatComposer = Array.from(document.querySelectorAll('textarea, [contenteditable="true"]')).some((el) => {
      if (el.disabled || el.readOnly) return false;
      const r = el.getBoundingClientRect();
      return r.width > 120 && r.height > 20;
    });
    if (isExternalLoginHost) {
      if (/^\/(login|signin|signup|auth)\b/.test(path) || hasVisibleLoginInput()) {
        return makeLoggedOut(false);
      }
      if (isMetaAccountCenter && document.readyState !== 'loading') {
        const metaBodyText = (document.body && document.body.innerText) || '';
        const badMeta = /^(support|privacy|help|legal|press|noreply|no-reply|info|security|contact|abuse|feedback|sales|terms|hello|team|admin|postmaster|notifications)@/i;
        const providerMeta = /@(?:[a-z0-9-]+\.)?(?:muse\.ai|hark\.com|meta\.com|facebook\.com)$/i;
        const metaEmailRe = /[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}/g;
        const metaCands = [];
        const pushMetaRaw = (raw) => {
          if (typeof raw !== 'string' || !raw.includes('@')) return;
          const m = raw.match(metaEmailRe);
          if (m) metaCands.push(...m);
        };
        document.querySelectorAll('[data-email],[aria-label*="@"],[title*="@"],a[href^="mailto:"]').forEach((el) => {
          const raw = (el.getAttribute('data-email') || el.getAttribute('aria-label') || el.getAttribute('title') || el.getAttribute('href') || '').replace(/^mailto:/i, '');
          pushMetaRaw(raw);
        });
        pushMetaRaw(metaBodyText);
        if (metaCands.length === 0) {
          document.querySelectorAll('script[type="application/json"]').forEach((sc) => {
            const txt = sc.textContent || '';
            if (txt && txt.includes('@') && txt.length < 200000) pushMetaRaw(txt);
          });
        }
        const validMeta = [];
        for (const c of metaCands) {
          const clean = String(c || '').toLowerCase();
          if (clean && !badMeta.test(clean) && !clean.endsWith('@example.com') && !clean.endsWith('@sentry.io') && !clean.endsWith('@wixpress.com')) {
            if (!validMeta.includes(clean)) validMeta.push(clean);
          }
        }
        const metaEmail = validMeta.find((e) => !providerMeta.test(e)) || validMeta[0] || '';
        if (!metaEmail && /Log in to Meta|Sign In\s*Meta|Create a Meta account|\s*Meta\s*|Sign up for Meta/i.test(metaBodyText)) {
          return makeLoggedOut(false);
        }
        return JSON.stringify({ auth: false, loggedOut: false, staleSession: false, pageError: '', typed: typed || phone, email: metaEmail, displayName: '', avatar: '', quotaText: '', quotaPct: null, quotaDetail: null, pendingHotkey });
      }
      return makeLoading();
    }
    if (!isPrimary) {
      return makeLoading();
    }
    if (host === 'doubao.com' || host.endsWith('.doubao.com')) {
      if (document.readyState !== 'complete') {
        return makeLoading();
      }
      if (typeof window.__maamVerifySession === 'function') {
        window.__maamVerifySession(false);
      }
      const ac = window.__maamAuthCheck;
      if (!ac || ac.status === 'unknown') {
        return makeLoading();
      }
      if (ac.status === 'invalid') {
        return makeLoggedOut(false);
      }
    }
    if (host === 'cue.im' || host.endsWith('.cue.im')) {
      const hasCueTok = /(?:^|;\s*)(?:cue_session_id|session_id)=[^;]+/.test(document.cookie || '');
      if (path === '/' || path === '') {
        if (!hasCueTok) {
          location.replace('/login?from=desktop&type=signIn&desktopAgents=1&redirectUrl=' + encodeURIComponent('https://cue.im/login-success?desktopAgents=1&agentsScheme=cue'));
          return makeLoggedOut(false);
        }
        location.replace('/login-success?desktopAgents=1&agentsScheme=cue');
        return makeLoading();
      }
      if (!hasCueTok && !/^\/(?:login|signin|signup|auth|sso|verify-phone)(?:\/|$)/.test(path)) {
        return makeLoggedOut(false);
      }
    }
    if (/^\/(login|signin|signup|auth|sso|verify-phone)(?:\/|$)/.test(path)) {
      return makeLoggedOut(false);
    }
    let cachedBodyText = null;
    const getBodyText = () => {
      if (cachedBodyText === null) {
        cachedBodyText = (document.body && document.body.innerText) || '';
      }
      return cachedBodyText;
    };
    const isDomLoginSuspected =
      (!hasChatComposer && !/^\/(settings|profile|account)\b/.test(path) && (hasVisibleLoginInput() || hasFocusedInput)) ||
      (!hasChatComposer && /Sign In|Sign In\s*Muse|Log in to Muse||Use another account|Log in or sign up|Sign in to|Sign InContinue| Google Continue|Continue with Google| Apple Continue|Continue with Apple|Continue with email|Continue|||verification code|enter the code|enter code|check your email||/i.test(getBodyText()));
    if (isDomLoginSuspected) {
      if (host.endsWith('muse.ai')) {
        const acMuse = window.__maamAuthCheck;
        if (acMuse && acMuse.status === 'ok') {
        } else if (acMuse && acMuse.status === 'invalid') {
          return makeLoggedOut(false);
        } else {
          if (typeof window.__maamVerifySession === 'function') {
            window.__maamVerifySession(true);
          }
          return makeLoading();
        }
      } else if (!(window.__maamAuthCheck && window.__maamAuthCheck.status === 'ok' && hasFocusedInput && !hasVisibleLoginInput())) {
        return makeLoggedOut(false);
      }
    }
    if (host.endsWith('hark.com') && !hasChatComposer && getBodyText().trim() === 'Unauthorized') {
      return makeLoggedOut(true);
    }
    if (document.readyState !== 'complete') {
      return makeLoading();
    }
    if (host.endsWith('muse.ai') && /^\/blocked\b/.test(path)) {
      return makePageError('AccountRestricted, ');
    }
    if (hasChatComposer && window.__maamAuthCheck && window.__maamAuthCheck.status === 'invalid') {
      if (Date.now() - (window.__maamAuthCheck.checkedAt || 0) > 5000) {
        window.__maamAuthCheck.status = 'ok';
        window.__maamAuthCheck.reason = '';
        window.__maamAuthCheck.checkedAt = Date.now();
      }
    }
    if (!hasChatComposer) {
      const ac = window.__maamAuthCheck;
      if (ac && ac.status === 'invalid') {
        return makeLoggedOut(!(hasVisibleLoginInput() || hasFocusedInput || Boolean(typed || phone)));
      }
      const hasErrorActionBtn = Array.from(document.querySelectorAll('button, a, [role="button"]')).some((el) => {
        if (!el || !el.isConnected) return false;
        const r = el.getBoundingClientRect();
        if (r.width < 16 || r.height < 12) return false;
        try {
          const st = getComputedStyle(el);
          if (st.display === 'none' || st.visibility === 'hidden') return false;
        } catch (_) {}
        const label = ((el.innerText || el.getAttribute('aria-label') || '') + '').trim();
        return /^(?:Retry|Try again|Sign out|Log out)$/i.test(label);
      });
      const isErrorScreen =
        /(?:^|\n)\s*(?:|Something went wrong|Application Error|)\s*(?:\n|$)/.test(getBodyText()) &&
        hasErrorActionBtn;
      const isDegradedMuseSettings =
        host.endsWith('muse.ai') &&
        /(?:Meta\s*|Meta\s*Account)/i.test(getBodyText()) &&
        /(?:|Help\s*&\s*support)/i.test(getBodyText()) &&
        /(?:^|\n)\s*(?:Sign out|Log out)\s*(?:\n|$)/i.test(getBodyText()) &&
        !/|||Subscription|Usage|Billing/i.test(getBodyText());
      if (typeof window.__maamVerifySession === 'function') {
        window.__maamVerifySession(false);
      }
      if (isErrorScreen || isDegradedMuseSettings) {
        if (!ac || ac.inflight || !ac.checkedAt) {
          return makeLoading();
        }
        if (ac.status === 'invalid') {
          return makeLoggedOut(true);
        }
        return makePageError(isDegradedMuseSettings ? 'Sign-inError, Sign outClear session and sign in again' : ', Clear session and sign in again');
      }
      if (!/^\/(settings|profile|account)\b/.test(path) && (!ac || ac.status !== 'ok')) {
        return makeLoading();
      }
    }

    const isPlaceholderAvatarSrc = (s, altText) => {
      const combined = (String(s || '') + ' ' + String(altText || '')).toLowerCase();
      if (!combined.trim()) return false;
      if (combined.startsWith('data:image/svg+xml')) return true;
      return /(?:default[-_]?avatar|placeholder|fallback|anonymous|guest|blank|empty|no[-_]?avatar|spinner|loading)/.test(combined);
    };

    const cutoutDarkBackdrop = (srcCanvas, outSize, fixedBounds) => {
      const w = srcCanvas.width;
      const h = srcCanvas.height;
      const srcCtx = srcCanvas.getContext('2d');
      if (!srcCtx) return { canvas: srcCanvas, bounds: fixedBounds || null };
      const imgData = srcCtx.getImageData(0, 0, w, h);
      const px = imgData.data;
      let borderTotal = 0;
      let borderDark = 0;
      const isDarkPx = (idx) => px[idx + 3] > 20 && Math.max(px[idx], px[idx + 1], px[idx + 2]) <= 20;
      for (let x = 0; x < w; x++) {
        for (const y of [0, h - 1]) {
          const i = (y * w + x) * 4;
          if (px[i + 3] > 20) {
            borderTotal++;
            if (isDarkPx(i)) borderDark++;
          }
        }
      }
      for (let y = 1; y < h - 1; y++) {
        for (const x of [0, w - 1]) {
          const i = (y * w + x) * 4;
          if (px[i + 3] > 20) {
            borderTotal++;
            if (isDarkPx(i)) borderDark++;
          }
        }
      }
      let removed = false;
      if (borderTotal >= 8 && borderDark / borderTotal >= 0.65) {
        const total = w * h;
        const visited = new Uint8Array(total);
        const queue = new Int32Array(total);
        let head = 0;
        let tail = 0;
        const pushIfBg = (x, y) => {
          const p = y * w + x;
          if (visited[p]) return;
          const idx = p * 4;
          if (px[idx + 3] === 0) {
            visited[p] = 1;
            queue[tail++] = p;
            return;
          }
          const r = px[idx], g = px[idx + 1], b = px[idx + 2];
          const maxC = Math.max(r, g, b);
          const minC = Math.min(r, g, b);
          if (maxC <= 18 && (maxC - minC) <= 14) {
            visited[p] = 1;
            queue[tail++] = p;
          }
        };
        for (let x = 0; x < w; x++) { pushIfBg(x, 0); pushIfBg(x, h - 1); }
        for (let y = 1; y < h - 1; y++) { pushIfBg(0, y); pushIfBg(w - 1, y); }
        while (head < tail) {
          const p = queue[head++];
          const x = p % w;
          const y = (p - x) / w;
          px[p * 4 + 3] = 0;
          if (x > 0) pushIfBg(x - 1, y);
          if (x + 1 < w) pushIfBg(x + 1, y);
          if (y > 0) pushIfBg(x, y - 1);
          if (y + 1 < h) pushIfBg(x, y + 1);
        }
        for (let y = 0; y < h; y++) {
          for (let x = 0; x < w; x++) {
            const p = y * w + x;
            if (visited[p]) continue;
            const idx = p * 4;
            if (px[idx + 3] === 0) continue;
            const touchesBg =
              (x > 0 && visited[p - 1]) ||
              (x + 1 < w && visited[p + 1]) ||
              (y > 0 && visited[p - w]) ||
              (y + 1 < h && visited[p + w]);
            if (touchesBg) {
              const maxC = Math.max(px[idx], px[idx + 1], px[idx + 2]);
              if (maxC <= 38) {
                px[idx + 3] = Math.round(px[idx + 3] * Math.max(0.15, (maxC - 14) / 26));
              }
            }
          }
        }
        srcCtx.putImageData(imgData, 0, 0);
        removed = true;
      }
      let bounds = fixedBounds || null;
      if (!bounds && removed) {
        let minX = w, minY = h, maxX = -1, maxY = -1;
        for (let y = 0; y < h; y++) {
          for (let x = 0; x < w; x++) {
            if (px[(y * w + x) * 4 + 3] > 24) {
              if (x < minX) minX = x;
              if (y < minY) minY = y;
              if (x > maxX) maxX = x;
              if (y > maxY) maxY = y;
            }
          }
        }
        if (maxX >= minX && maxY >= minY) {
          bounds = { minX, minY, maxX, maxY };
        }
      }
      const outCanvas = document.createElement('canvas');
      outCanvas.width = outSize;
      outCanvas.height = outSize;
      const outCtx = outCanvas.getContext('2d');
      if (!outCtx) return { canvas: srcCanvas, bounds };
      outCtx.imageSmoothingEnabled = true;
      outCtx.imageSmoothingQuality = 'high';
      if (bounds) {
        const cx = (bounds.minX + bounds.maxX + 1) / 2;
        const cy = (bounds.minY + bounds.maxY + 1) / 2;
        const span = Math.max(bounds.maxX - bounds.minX + 1, bounds.maxY - bounds.minY + 1, Math.round(w * 0.4));
        const padSpan = Math.min(Math.max(w, h), Math.round(span * 1.12));
        const half = padSpan / 2;
        const sx0 = Math.max(0, Math.floor(cx - half));
        const sy0 = Math.max(0, Math.floor(cy - half));
        const sx1 = Math.min(w, Math.ceil(cx + half));
        const sy1 = Math.min(h, Math.ceil(cy + half));
        const sw = Math.max(1, sx1 - sx0);
        const sh = Math.max(1, sy1 - sy0);
        const scale = outSize / padSpan;
        outCtx.drawImage(srcCanvas, sx0, sy0, sw, sh, (sx0 - (cx - half)) * scale, (sy0 - (cy - half)) * scale, sw * scale, sh * scale);
      } else {
        outCtx.drawImage(srcCanvas, 0, 0, outSize, outSize);
      }
      return { canvas: outCanvas, bounds };
    };

    const drawSteppedSquare = (src, sw, sh, targetSize) => {
      const side = Math.min(sw, sh);
      const sx = (sw - side) / 2;
      const sy = (sh - side) / 2;
      let curSize = side;
      let curCanvas = null;
      if (curSize > targetSize * 2) {
        let step = Math.max(targetSize, Math.round(curSize / 2));
        const first = document.createElement('canvas');
        first.width = step;
        first.height = step;
        const fCtx = first.getContext('2d');
        if (fCtx) {
          fCtx.imageSmoothingEnabled = true;
          fCtx.imageSmoothingQuality = 'high';
          fCtx.drawImage(src, sx, sy, side, side, 0, 0, step, step);
          curCanvas = first;
          curSize = step;
          while (curSize > targetSize * 2) {
            step = Math.max(targetSize, Math.round(curSize / 2));
            const next = document.createElement('canvas');
            next.width = step;
            next.height = step;
            const nCtx = next.getContext('2d');
            if (!nCtx) break;
            nCtx.imageSmoothingEnabled = true;
            nCtx.imageSmoothingQuality = 'high';
            nCtx.drawImage(curCanvas, 0, 0, curSize, curSize, 0, 0, step, step);
            curCanvas = next;
            curSize = step;
          }
        }
      }
      const out = document.createElement('canvas');
      out.width = targetSize;
      out.height = targetSize;
      const oCtx = out.getContext('2d');
      if (oCtx) {
        oCtx.imageSmoothingEnabled = true;
        oCtx.imageSmoothingQuality = 'high';
        if (curCanvas) {
          oCtx.drawImage(curCanvas, 0, 0, curSize, curSize, 0, 0, targetSize, targetSize);
        } else {
          oCtx.drawImage(src, sx, sy, side, side, 0, 0, targetSize, targetSize);
        }
      }
      return out;
    };

    const dataUrlToBytes = (du) => {
      const idx = du.indexOf(',');
      if (idx < 0) return null;
      const bin = atob(du.slice(idx + 1));
      const u8 = new Uint8Array(bin.length);
      for (let i = 0; i < bin.length; i++) u8[i] = bin.charCodeAt(i);
      return u8;
    };

    const encodeApng = (pngFrames, delayMs) => {
      if (!pngFrames || pngFrames.length < 2) return '';
      if (!window.__maamCrcTable) {
        const tbl = new Uint32Array(256);
        for (let n = 0; n < 256; n++) {
          let c = n;
          for (let k = 0; k < 8; k++) c = (c & 1) ? (0xedb88320 ^ (c >>> 1)) : (c >>> 1);
          tbl[n] = c >>> 0;
        }
        window.__maamCrcTable = tbl;
      }
      const tbl = window.__maamCrcTable;
      const crc32 = (u8, start, len) => {
        let c = 0xffffffff;
        for (let i = 0; i < len; i++) c = tbl[(c ^ u8[start + i]) & 0xff] ^ (c >>> 8);
        return (c ^ 0xffffffff) >>> 0;
      };
      const parsePng = (bytes) => {
        let pos = 8;
        let ihdr = null;
        const idats = [];
        let totalIdat = 0;
        while (pos + 8 <= bytes.length) {
          const len = ((bytes[pos] << 24) | (bytes[pos + 1] << 16) | (bytes[pos + 2] << 8) | bytes[pos + 3]) >>> 0;
          const type = String.fromCharCode(bytes[pos + 4], bytes[pos + 5], bytes[pos + 6], bytes[pos + 7]);
          const dataStart = pos + 8;
          if (dataStart + len + 4 > bytes.length) break;
          if (type === 'IHDR') ihdr = bytes.slice(dataStart, dataStart + len);
          else if (type === 'IDAT') {
            const chunk = bytes.slice(dataStart, dataStart + len);
            idats.push(chunk);
            totalIdat += len;
          }
          pos = dataStart + len + 4;
          if (type === 'IEND') break;
        }
        if (!ihdr || totalIdat === 0) return null;
        const idat = new Uint8Array(totalIdat);
        let off = 0;
        for (const c of idats) { idat.set(c, off); off += c.length; }
        return { ihdr, idat };
      };
      const parsed = [];
      for (const pf of pngFrames) {
        const p = parsePng(pf);
        if (!p) return '';
        parsed.push(p);
      }
      const ihdr = parsed[0].ihdr;
      const w = ((ihdr[0] << 24) | (ihdr[1] << 16) | (ihdr[2] << 8) | ihdr[3]) >>> 0;
      const h = ((ihdr[4] << 24) | (ihdr[5] << 16) | (ihdr[6] << 8) | ihdr[7]) >>> 0;
      const makeChunk = (typeStr, data) => {
        const out = new Uint8Array(12 + data.length);
        const dv = new DataView(out.buffer);
        dv.setUint32(0, data.length, false);
        for (let i = 0; i < 4; i++) out[4 + i] = typeStr.charCodeAt(i);
        out.set(data, 8);
        dv.setUint32(8 + data.length, crc32(out, 4, 4 + data.length), false);
        return out;
      };
      const chunks = [new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10])];
      chunks.push(makeChunk('IHDR', ihdr));
      const actl = new Uint8Array(8);
      const actlDv = new DataView(actl.buffer);
      actlDv.setUint32(0, parsed.length, false);
      actlDv.setUint32(4, 0, false);
      chunks.push(makeChunk('acTL', actl));
      let seq = 0;
      for (let i = 0; i < parsed.length; i++) {
        const fctl = new Uint8Array(26);
        const fDv = new DataView(fctl.buffer);
        fDv.setUint32(0, seq++, false);
        fDv.setUint32(4, w, false);
        fDv.setUint32(8, h, false);
        fDv.setUint32(12, 0, false);
        fDv.setUint32(16, 0, false);
        fDv.setUint16(20, delayMs, false);
        fDv.setUint16(22, 1000, false);
        fctl[24] = 1;
        fctl[25] = 0;
        chunks.push(makeChunk('fcTL', fctl));
        if (i === 0) {
          chunks.push(makeChunk('IDAT', parsed[0].idat));
        } else {
          const fdat = new Uint8Array(4 + parsed[i].idat.length);
          new DataView(fdat.buffer).setUint32(0, seq++, false);
          fdat.set(parsed[i].idat, 4);
          chunks.push(makeChunk('fdAT', fdat));
        }
      }
      chunks.push(makeChunk('IEND', new Uint8Array(0)));
      let totalBytes = 0;
      for (const ch of chunks) totalBytes += ch.length;
      const full = new Uint8Array(totalBytes);
      let cursor = 0;
      for (const ch of chunks) { full.set(ch, cursor); cursor += ch.length; }
      let bin = '';
      for (let i = 0; i < full.length; i += 0x8000) {
        bin += String.fromCharCode.apply(null, full.subarray(i, i + 0x8000));
      }
      return 'data:image/png;base64,' + btoa(bin);
    };

    const startVideoApngCapture = (videoEl, key, sw, sh) => {
      if (window.__maamAvatarAnimRunning || window.__maamAvatarAnimKey === key) return;
      window.__maamAvatarAnimRunning = true;
      const size = 96;
      const frames = [];
      let fixedBounds = null;
      const step = () => {
        try {
          if (!document.contains(videoEl) || videoEl.readyState < 2) {
            window.__maamAvatarAnimRunning = false;
            return;
          }
          const c = drawSteppedSquare(videoEl, sw, sh, size);
          const res = cutoutDarkBackdrop(c, size, fixedBounds);
          if (!fixedBounds) fixedBounds = res.bounds;
          const bytes = dataUrlToBytes(res.canvas.toDataURL('image/png'));
          if (bytes) frames.push(bytes);
          if (frames.length < 6) {
            setTimeout(step, 260);
            return;
          }
          const seqFrames = [frames[0], frames[1], frames[2], frames[3], frames[4], frames[5], frames[4], frames[2]];
          const apng = encodeApng(seqFrames, 220);
          if (apng && apng.length >= 400 && apng.length < 240000) {
            window.__maamAvatarKey = key;
            window.__maamAvatarAnimKey = key;
            window.__maamAvatarData = apng;
            window.__maamAvatarCheckedAt = Date.now();
          }
        } catch (_) {}
        window.__maamAvatarAnimRunning = false;
      };
      setTimeout(step, 180);
    };

    const extractAvatar = () => {
      const avatarNow = Date.now();
      if (window.__maamAvatarData && avatarNow - (window.__maamAvatarCheckedAt || 0) < 120000) {
        return window.__maamAvatarData;
      }
      const selectors = [
        '[data-hatch-media-owner="avatar-layer"]',
        '[data-hatch-avatar-host]:not([data-hatch-avatar-host-hidden="true"]) video',
        '[data-hatch-avatar-host]:not([data-hatch-avatar-host-hidden="true"]) img',
        '[data-hatch-avatar-host] video',
        '[data-hatch-avatar-host] img',
        '[data-hatch-avatar-media-static] video',
        '[data-hatch-avatar-media-static] img',
        '[class*="hatch-avatar"] video',
        '[class*="hatch-avatar"] img',
        '[data-avatar-parity-side] img',
        '[data-testid*="avatar" i] img',
        '[data-testid*="user" i] img',
        'header [class*="avatar" i] img',
        'nav [class*="avatar" i] img',
        'button[aria-label*="Profile" i] img',
        'button[aria-label*="Account" i] img',
        'button[aria-label*="User" i] img',
        'button[aria-label*="Settings" i] img',
        'img[src^="blob:"]',
        '[class*="avatar" i] img',
        'img[alt*="avatar" i]',
        'img[src*="avatar" i]'
      ];
      let target = null;
      for (const sel of selectors) {
        const isHatchAvatar = sel.includes('hatch');
        const list = document.querySelectorAll(sel);
        for (const el of list) {
          if (el.closest && el.closest('.landing-rebus-avatar-slot')) continue;
          const r = el.getBoundingClientRect();
          if (!isHatchAvatar && (r.width < 16 || r.height < 16 || r.width > 520 || Math.abs(r.width - r.height) > 64)) continue;
          if (isHatchAvatar && r.width > 520) continue;
          if (el.tagName === 'IMG' && el.complete && el.naturalWidth >= 24 && el.naturalHeight >= 24) {
            if (isPlaceholderAvatarSrc(el.currentSrc || el.src, el.alt)) continue;
            target = el;
            break;
          }
          if (el.tagName === 'VIDEO' && el.readyState >= 2 && el.videoWidth >= 24 && el.videoHeight >= 24) {
            target = el;
            break;
          }
        }
        if (target) break;
      }
      if (!target) return window.__maamApiAvatar || window.__maamAvatarData || '';
      const rawSrcKey = target.currentSrc || target.src || target.poster || '';
      const srcKey = rawSrcKey ? ('v3:' + rawSrcKey) : '';
      if (srcKey && window.__maamAvatarKey === srcKey && window.__maamAvatarData) {
        if (target.tagName === 'VIDEO') {
          startVideoApngCapture(target, srcKey, target.videoWidth, target.videoHeight);
        }
        window.__maamAvatarCheckedAt = avatarNow;
        return window.__maamAvatarData;
      }
      try {
        const sw = target.tagName === 'VIDEO' ? target.videoWidth : target.naturalWidth;
        const sh = target.tagName === 'VIDEO' ? target.videoHeight : target.naturalHeight;
        if (!sw || !sh || sw < 24 || sh < 24) return window.__maamApiAvatar || window.__maamAvatarData || '';
        const size = Math.max(96, Math.min(160, Math.min(sw, sh)));
        const canvas = drawSteppedSquare(target, sw, sh, size);
        const cut = cutoutDarkBackdrop(canvas, size, null);
        const outCanvas = cut.canvas;
        const px = outCanvas.getContext('2d').getImageData(0, 0, size, size).data;
        let visible = 0;
        const buckets = new Set();
        for (let i = 0; i < px.length; i += 48) {
          if (px[i + 3] > 20) {
            visible++;
            const bucket = ((px[i] >> 5) << 6) | ((px[i + 1] >> 5) << 3) | (px[i + 2] >> 5);
            buckets.add(bucket);
            if (visible >= 8 && buckets.size >= 2) break;
          }
        }
        if (visible < 8 || buckets.size < 2) return window.__maamApiAvatar || window.__maamAvatarData || '';
        let dataUrl = outCanvas.toDataURL('image/webp', 0.90);
        if (!dataUrl || dataUrl.length < 32) {
          dataUrl = outCanvas.toDataURL('image/png');
        }
        if (dataUrl && dataUrl.startsWith('data:image/') && !dataUrl.startsWith('data:image/svg+xml') && dataUrl.length >= 400 && dataUrl.length < 120000) {
          window.__maamAvatarKey = srcKey;
          window.__maamAvatarData = dataUrl;
          window.__maamAvatarCheckedAt = avatarNow;
          if (target.tagName === 'VIDEO' && srcKey) {
            startVideoApngCapture(target, srcKey, sw, sh);
          }
          return dataUrl;
        }
      } catch (_) {}
      return window.__maamApiAvatar || window.__maamAvatarData || '';
    };

    const extractQuota = () => {
      if (isPrimary) {
        if (typeof window.__maamRefreshBackendQuota === 'function') {
          window.__maamRefreshBackendQuota(false);
        }
      }

      if (window.__maamQuotaDetail && window.__maamQuotaDetail.planLabel) {
        const d = window.__maamQuotaDetail;
        const rem = typeof d.planUsedPercent === 'number' ? Math.max(0, 100 - d.planUsedPercent) : null;
        return { text: d.planValue || d.planLabel, pct: rem, detail: d };
      }

      try {
        const cachedV2 = localStorage.getItem('__maam_cached_quota_detail_v2__');
        if (cachedV2) {
          const d = JSON.parse(cachedV2);
          if (d && d.planLabel) {
            window.__maamQuotaDetail = d;
            const rem = typeof d.planUsedPercent === 'number' ? Math.max(0, 100 - d.planUsedPercent) : null;
            return { text: d.planValue || d.planLabel, pct: rem, detail: d };
          }
        }
      } catch (_) {}

      if (host.endsWith('hark.com')) {
        const harkText = getBodyText();
        const mDaily = harkText.match(/(?:Limit\s*(\d+(?:\.\d+)?)\s*%|(\d+(?:\.\d+)?)\s*%\s*of\s*daily\s*limit\s*used)/i);
        const mMonthly = harkText.match(/(?:MonthlyLimit\s*(\d+(?:\.\d+)?)\s*%|(\d+(?:\.\d+)?)\s*%\s*of\s*monthly\s*limit\s*used)/i);
        if (mDaily || mMonthly) {
          const dPct = mDaily ? Math.max(0, Math.min(100, Math.round(parseFloat(mDaily[1] || mDaily[2])))) : null;
          const mPct = mMonthly ? Math.max(0, Math.min(100, Math.round(parseFloat(mMonthly[1] || mMonthly[2])))) : null;
          const mDailyReset = harkText.match(/(?:Reset|Daily reset)[\s:: ·]*([^\n\r]{2,28})/i);
          const mMonthlyReset = harkText.match(/(?:MonthlyReset|Monthly reset)[\s:: ·]*([^\n\r]{2,28})/i);
          const fmtDomReset = (m) => {
            if (!m || !m[1]) return null;
            const s = m[1].trim();
            return s ? (s.endsWith('Reset') ? s : (s + ' Reset')) : null;
          };
          const d = dPct !== null
            ? {
                planLabel: 'Limit',
                planValue: ' ' + dPct + '%',
                planSubtext: fmtDomReset(mDailyReset),
                planUsedPercent: dPct,
                extraLabel: mPct !== null ? 'MonthlyLimit' : null,
                extraValue: mPct !== null ? (' ' + mPct + '%') : null,
                extraSubtext: mPct !== null ? fmtDomReset(mMonthlyReset) : null,
                extraUsedPercent: mPct
              }
            : {
                planLabel: 'MonthlyLimit',
                planValue: ' ' + mPct + '%',
                planSubtext: fmtDomReset(mMonthlyReset),
                planUsedPercent: mPct,
                extraLabel: null,
                extraValue: null,
                extraSubtext: null,
                extraUsedPercent: null
              };
          if (typeof window.__maamSaveDetail === 'function') window.__maamSaveDetail(d);
          return { text: d.planValue, pct: 100 - d.planUsedPercent, detail: d };
        }
        const creditEls = document.querySelectorAll('[class*="credit" i], [class*="usage" i], [data-testid*="credit"], [data-testid*="usage"]');
        for (const el of creditEls) {
          const txt = (el.innerText || '').trim();
          const m = txt.match(/(\d+(?:\.\d+)?)\s*\/\s*(\d+(?:\.\d+)?)/);
          if (m) {
            const cur = parseFloat(m[1]);
            const max = parseFloat(m[2]);
            if (max > 0) {
              const pct = Math.max(0, Math.min(100, Math.round((cur / max) * 100)));
              const d = {
                planLabel: 'Hark ',
                planValue: ' ' + pct + '%',
                planSubtext: ' ' + cur + ' / ' + max,
                planUsedPercent: pct,
                extraLabel: null,
                extraValue: null,
                extraSubtext: null,
                extraUsedPercent: null
              };
              if (typeof window.__maamSaveDetail === 'function') window.__maamSaveDetail(d);
              return { text: d.planValue, pct: 100 - pct, detail: d };
            }
          }
        }
      }

      if (window.__maamQuota && window.__maamQuota.text && window.__maamQuota.text !== ' 100%') {
        return { text: window.__maamQuota.text, pct: window.__maamQuota.pct, detail: null };
      }
      return { text: 'Sync...', pct: null, detail: null };
    };

    const avatar = extractAvatar();
    const quota = extractQuota();
    if (isPrimary) {
      if (!window.__maamApiEmail && typeof window.__maamRefreshIdentity === 'function') {
        window.__maamRefreshIdentity();
      }
      if (
        window.__maamAutoApprove === true &&
        typeof window.__maamScanAutoApprove === 'function' &&
        (
          document.visibilityState !== 'hidden' ||
          (window.__maamGroupJobs && Object.keys(window.__maamGroupJobs).length > 0) ||
          (window.__maamWebReplyTracker && window.__maamWebReplyTracker.pending)
        )
      ) {
        window.__maamScanAutoApprove();
      }
    }

    const emailNow = Date.now();
    let foundEmail = '';
    if (
      window.__maamCachedProbeEmail &&
      (!window.__maamApiEmail || window.__maamCachedProbeEmail === window.__maamApiEmail) &&
      window.__maamCachedEmailOrigin === location.origin &&
      emailNow - (window.__maamEmailScanAt || 0) < 120000
    ) {
      foundEmail = window.__maamCachedProbeEmail;
    } else {
      const bad = /^(support|privacy|help|legal|press|noreply|no-reply|info|security|contact|abuse|feedback|sales|terms|hello|team|admin|postmaster|notifications)@/i;
      const providerMail = /@(?:[a-z0-9-]+\.)?(?:muse\.ai|hark\.com|cue\.im|manus\.im|meta\.com|facebook\.com)$/i;
      const re = /[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}/g;
      const candidates = [];
      const pushRawEmails = (raw) => {
        if (typeof raw !== 'string' || !raw.includes('@')) return;
        const m = raw.match(re);
        if (m) candidates.push(...m);
      };
      if (window.__maamApiEmail) candidates.push(window.__maamApiEmail);

      try {
        if (Array.isArray(self.__next_f)) {
          const nfLen = self.__next_f.length;
          if (window.__maamNextFLen !== nfLen) {
            window.__maamNextFLen = nfLen;
            const nfEmails = [];
            let nfName = window.__maamNextFName || '';
            const badNameRe = /^(?:Meta|Muse|Hark|Button|Settings|Profile|Account|User|Avatar|Loading|Unknown|Hatch|Home|Chat|New Chat|Log in|Sign up|Sign InAccount|Signed-in account||Settings)$/i;
            const keyedEmailRe = /\\?"(?:email|user_email|userEmail|contact_email|contactEmail|primary_email|primaryEmail|email_address|emailAddress|billing_email|billingEmail|customer_email|customerEmail|login_email|loginEmail|account_email|accountEmail|verified_email|verifiedEmail|display_label|displayLabel|contact_point|contactPoint)\\?"\s*:\s*\\?"([a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,})\\?"/g;
            const keyedNameRe = /\\?"(?:display_name|displayName|full_name|fullName|preferred_username)\\?"\s*:\s*\\?"([^"\\]{2,60})\\?"/g;
            for (let i = 0; i < nfLen; i++) {
              const entry = self.__next_f[i];
              const chunkStr = Array.isArray(entry) && typeof entry[1] === 'string'
                ? entry[1]
                : (typeof entry === 'string' ? entry : '');
              if (!chunkStr) continue;
              if (chunkStr.includes('@') && chunkStr.length < 180000) {
                let km;
                while ((km = keyedEmailRe.exec(chunkStr)) !== null) nfEmails.push(km[1]);
                if (nfEmails.length === 0) {
                  const gm = chunkStr.match(re);
                  if (gm) nfEmails.push(...gm);
                }
              }
              if (!nfName && chunkStr.length < 180000 && /user_id|userId|viewer|profile|account|email/i.test(chunkStr)) {
                const nm = keyedNameRe.exec(chunkStr);
                keyedNameRe.lastIndex = 0;
                if (nm && nm[1]) {
                  const cn = nm[1].replace(/\s+/g, ' ').trim();
                  if (cn.length >= 2 && cn.length <= 60 && !/^https?:\/\//i.test(cn) && !/^\d+$/.test(cn) && !badNameRe.test(cn)) {
                    nfName = cn;
                  }
                }
              }
            }
            window.__maamNextFEmails = nfEmails;
            if (nfName) window.__maamNextFName = nfName;
          }
          if (Array.isArray(window.__maamNextFEmails)) {
            candidates.push(...window.__maamNextFEmails);
          }
        }
      } catch (_) {}

      try {
        if (window.__NEXT_DATA__ && typeof window.__NEXT_DATA__ === 'object') {
          const nd = JSON.stringify(window.__NEXT_DATA__);
          if (nd && nd.includes('@') && nd.length < 120000) pushRawEmails(nd);
        }
      } catch (_) {}

      document.querySelectorAll('[data-email],[aria-label*="@"],[title*="@"],a[href^="mailto:"]').forEach((el) => {
        const raw = (el.getAttribute('data-email') || el.getAttribute('aria-label') || el.getAttribute('title') || el.getAttribute('href') || '').replace(/^mailto:/i, '');
        pushRawEmails(raw);
      });
      const scanStorage = (store) => {
        try {
          for (let i = 0; i < store.length; i++) {
            const k = store.key(i);
            const val = k ? store.getItem(k) : '';
            if (!val || val.length >= 12000) continue;
            pushRawEmails(val);
            if (val.includes('%40')) {
              try { pushRawEmails(decodeURIComponent(val)); } catch (_) {}
            }
          }
        } catch (_) {}
      };
      scanStorage(localStorage);
      scanStorage(sessionStorage);
      try {
        const rawCookie = document.cookie || '';
        if (rawCookie.includes('@') || rawCookie.includes('%40')) {
          pushRawEmails(rawCookie);
          try { pushRawEmails(decodeURIComponent(rawCookie)); } catch (_) {}
        }
      } catch (_) {}
      pushRawEmails(getBodyText());

      const validEmails = [];
      for (const c of candidates) {
        const clean = String(c || '').toLowerCase();
        if (clean && !bad.test(clean) && !clean.endsWith('@example.com') && !clean.endsWith('@sentry.io') && !clean.endsWith('@wixpress.com')) {
          if (!validEmails.includes(clean)) validEmails.push(clean);
        }
      }
      foundEmail = validEmails.find((e) => !providerMail.test(e)) || validEmails[0] || '';
      if (foundEmail) {
        window.__maamCachedProbeEmail = foundEmail;
        window.__maamCachedEmailOrigin = location.origin;
        window.__maamEmailScanAt = emailNow;
      }
    }
    const displayName = (window.__maamApiName || window.__maamNextFName || '').trim();
    return JSON.stringify({
      auth: true,
      loggedOut: false,
      staleSession: false,
      pageError: '',
      typed: typed || phone,
      email: foundEmail,
      displayName,
      avatar,
      quotaText: quota.text || '',
      quotaPct: quota.pct,
      quotaDetail: quota.detail || null,
      pendingHotkey
    });
  } catch (_) {
    return JSON.stringify({ auth: false, loggedOut: false, staleSession: false, pageError: '', typed: '', email: '', displayName: '', avatar: '', quotaText: '', quotaPct: null, quotaDetail: null, pendingHotkey: null });
  }
})()"#;

#[cfg(any(desktop, target_os = "android"))]
pub(super) fn build_new_chat_click_js(adapter: &SiteAdapterConfig) -> String {
  let adapter_json = serde_json::to_string(adapter).unwrap_or_else(|_| "{}".to_string());
  r#"(() => {
  try {
    const adapter = __ADAPTER__;
    const sels = Array.isArray(adapter.newChatSelectors) ? adapter.newChatSelectors : [];
    for (const sel of sels) {
      if (!sel) continue;
      let nodes = [];
      try { nodes = Array.from(document.querySelectorAll(sel)); } catch (_) { continue; }
      for (const el of nodes) {
        if (!el || !el.isConnected || el.disabled || el.getAttribute('aria-disabled') === 'true') continue;
        const r = el.getBoundingClientRect();
        if (r.width < 8 || r.height < 8) continue;
        el.click();
        return JSON.stringify({ clicked: true, selector: sel });
      }
    }
    return JSON.stringify({ clicked: false });
  } catch (err) {
    return JSON.stringify({ clicked: false, error: String(err) });
  }
})()"#
    .replace("__ADAPTER__", &adapter_json)
}

#[cfg(any(desktop, target_os = "android"))]
/// Hands one piece of a file to the page: a whole file is too much for a single script on a phone.
pub(super) fn build_group_file_piece_js(slot: usize, piece: &[u8]) -> String {
  use base64::Engine as _;
  let piece_json = format!("\"{}\"", base64::engine::general_purpose::STANDARD.encode(piece));
  r#"(() => {
  const raw = atob(__PIECE__);
  const bytes = new Uint8Array(raw.length);
  for (let i = 0; i < raw.length; i++) bytes[i] = raw.charCodeAt(i);
  const files = window.__maamFiles = window.__maamFiles || [];
  (files[__SLOT__] = files[__SLOT__] || []).push(bytes);
  return JSON.stringify({ ok: true });
})()"#
    .replace("__SLOT__", &slot.to_string())
    .replace("__PIECE__", &piece_json)
}

#[cfg(any(desktop, target_os = "android"))]
/// Adds the files handed over before to the message box. `files` holds the slot, name and type of each.
pub(super) fn build_group_attach_files_js(adapter: &SiteAdapterConfig, files: &[(usize, &str, &str)]) -> String {
  let adapter_json = serde_json::to_string(adapter).unwrap_or_else(|_| "{}".to_string());
  let files_json = serde_json::Value::from(
    files
      .iter()
      .map(|(slot, name, mime)| serde_json::json!({ "slot": slot, "name": name, "mime": mime }))
      .collect::<Vec<_>>(),
  )
  .to_string();
  with_group_page_tools(r#"(() => {
  try {
    const adapter = __ADAPTER__;
    const wanted = __FILES__;
__PAGE_TOOLS__

    const composer = resolveActiveComposer();
    if (!composer) return JSON.stringify({ ok: false });
    const pieces = window.__maamFiles || [];
    const files = wanted.map((f) => new File(pieces[f.slot] || [], f.name, { type: f.mime }));
    const transfer = new DataTransfer();
    files.forEach((f) => transfer.items.add(f));

    const accepts = (input, file) => {
      const list = (input.getAttribute('accept') || '').toLowerCase().split(',').map((s) => s.trim()).filter(Boolean);
      const type = file.type.toLowerCase();
      return !list.length || list.some((a) => a === '*' || a === '*/*' || a === type
        || (a.endsWith('/*') && type.startsWith(a.slice(0, -1))) || (a.startsWith('.') && file.name.toLowerCase().endsWith(a)));
    };
    const isForSomethingElse = (input) => input.disabled
      || /avatar|profile|portrait|headshot|logo|cover|banner/i.test([input.id, input.name, input.className, input.getAttribute('aria-label'), input.getAttribute('data-testid')].join(' '))
      || Boolean(input.closest('header, nav, aside, [role="dialog"], [role="alertdialog"], [aria-modal="true"], [class*="avatar" i], [class*="profile" i], [class*="sidebar" i]'));
    const inputs = Array.from(document.querySelectorAll('input[type="file"]'))
      .filter((input) => !isForSomethingElse(input) && (input.multiple || files.length === 1) && files.every((f) => accepts(input, f)))
      .sort((a, b) => Number(a.hasAttribute('capture')) - Number(b.hasAttribute('capture')));
    // The file input that belongs to the message box is the one closest to it.
    let input = null;
    let around = composer.parentElement;
    for (let i = 0; around && around !== document.body && !input && i < 8; i++) {
      if (around.querySelector('[data-message-author-role], [data-message-role], article')) break;
      input = inputs.find((el) => around.contains(el)) || null;
      around = around.parentElement;
    }

    const attach = window.__maamAttach = { names: files.map((f) => f.name), previews: 0, taken: false, tried: true };
    attach.look = () => {
      const bar = resolveComposerBar(composer, resolveChatColumn(composer)) || composer.parentElement;
      const text = (bar.innerText || '').toLowerCase();
      const previews = Array.from(bar.querySelectorAll('img, video, canvas, [style*="background-image"]')).filter((el) => isVisibleEl(el, 20, 20)).length;
      const busy = /\b(?:uploading|parsing)\b/.test(text)
        || Array.from(bar.querySelectorAll('[role="progressbar"], progress, [aria-busy="true"], [class*="spinner" i], [class*="uploading" i]')).some((el) => isVisibleEl(el, 6, 6));
      // A file shows up with its name (long ones get shortened) or only as a small picture.
      const unnamed = attach.names.filter((name) => !text.includes(name.toLowerCase().slice(0, 8))).length;
      const pictures = previews - attach.previews;
      return { previews, busy, shown: pictures >= unnamed, any: pictures > 0 || unnamed < attach.names.length };
    };
    attach.previews = attach.look().previews;

    if (input) {
      input.files = transfer.files;
      input.dispatchEvent(new Event('input', { bubbles: true }));
      input.dispatchEvent(new Event('change', { bubbles: true }));
      attach.taken = true;
      return JSON.stringify({ ok: true, via: 'input' });
    }
    // A cancelled event means that the site took the files.
    composer.focus();
    attach.taken = !composer.dispatchEvent(new ClipboardEvent('paste', { bubbles: true, cancelable: true, clipboardData: transfer }));
    if (!attach.taken) {
      attach.tried = false;
      setTimeout(() => {
        if (!attach.look().any) {
          const drag = (type) => composer.dispatchEvent(new DragEvent(type, { bubbles: true, cancelable: true, dataTransfer: transfer }));
          drag('dragenter');
          drag('dragover');
          attach.taken = !drag('drop');
        }
        attach.tried = true;
      }, 1200);
    }
    return JSON.stringify({ ok: true, via: attach.taken ? 'paste' : 'drop' });
  } catch (err) {
    return JSON.stringify({ ok: false, error: String(err) });
  }
})()"#)
    .replace("__ADAPTER__", &adapter_json)
    .replace("__FILES__", &files_json)
}

#[cfg(any(desktop, target_os = "android"))]
/// Tells how the page took the files: still uploading, shown, or not taken at all.
pub(super) const GROUP_FILES_ATTACHED_JS: &str = r#"(() => {
  const attach = window.__maamAttach;
  if (!attach) return JSON.stringify({ tried: true, taken: false, shown: false, busy: false });
  const { shown, busy } = attach.look();
  return JSON.stringify({ tried: attach.tried, taken: attach.taken, shown, busy });
})()"#;

#[cfg(any(desktop, target_os = "android"))]
pub(super) fn build_hark_click_preview_card_js(preview_text: &str) -> String {
  let prev_json = serde_json::to_string(preview_text).unwrap_or_else(|_| "\"\"".to_string());
  r#"(() => {
  try {
    const previewText = (__PREVIEW__ || '').trim();
    if (!previewText) return JSON.stringify({ clicked: false });
    const winH = window.innerHeight || document.documentElement.clientHeight || 800;
    const isVisibleEl = (el, minW = 140, minH = 56) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      if (r.width < minW || r.height < minH || r.height > winH * 0.72) return false;
      let cur = el;
      for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
        try {
          const st = getComputedStyle(cur);
          if (st.display === 'none' || st.visibility === 'hidden') return false;
          if (parseFloat(st.opacity) < 0.05) return false;
        } catch (_) {}
        cur = cur.parentElement;
      }
      return true;
    };

    const composer = Array.from(document.querySelectorAll('textarea, [contenteditable="true"]'))
      .find((el) => isVisibleEl(el, 80, 16));
    let col = document.querySelector('main, [role="main"]') || document.body;
    if (composer) {
      let cur = composer.parentElement;
      while (cur && cur !== document.body && cur !== document.documentElement) {
        const r = cur.getBoundingClientRect();
        if (r.height >= winH * 0.5 && r.width >= 260) { col = cur; break; }
        cur = cur.parentElement;
      }
    }
    const bar = composer ? (composer.closest('form') || composer.parentElement?.parentElement) : null;
    const previewLines = previewText.split(/\r?\n/).map((l) => l.trim()).filter((l) => l.length >= 2);
    const tailLine = previewLines.length ? previewLines[previewLines.length - 1] : '';
    const midLine = previewLines.length >= 2 ? previewLines[Math.floor(previewLines.length / 2)] : '';

    const nodes = Array.from(col.querySelectorAll('div, section, article, button, [role="button"]'));
    let bestCard = null;
    for (let i = nodes.length - 1; i >= 0; i--) {
      const el = nodes[i];
      if (!isVisibleEl(el, 180, 64)) continue;
      if ((bar && bar.contains(el)) || el.closest('nav, aside, header, footer, form')) continue;
      if (el.querySelector('textarea, input')) continue;
      const txt = (el.innerText || '').trim();
      if (!txt || txt.length < 24 || txt.length > 2600) continue;
      const hitsTail = tailLine && txt.includes(tailLine);
      const hitsMid = midLine && txt.includes(midLine);
      if (!hitsTail && !hitsMid) continue;
      if (!previewText.includes(txt.slice(0, Math.min(24, txt.length))) && txt.length > previewText.length + 120) continue;

      let looksLikeCard = el.tagName === 'BUTTON' || el.getAttribute('role') === 'button';
      try {
        const st = getComputedStyle(el);
        if (st.cursor === 'pointer' || st.overflowY === 'hidden' || st.overflow === 'hidden') looksLikeCard = true;
        if ((st.maskImage && st.maskImage !== 'none') || (st.webkitMaskImage && st.webkitMaskImage !== 'none')) looksLikeCard = true;
      } catch (_) {}
      if (el.scrollHeight > el.clientHeight + 8) looksLikeCard = true;
      if (!looksLikeCard) {
        const kids = el.querySelectorAll('[style*="gradient" i], [style*="mask" i], button, [role="button"]');
        if (kids.length > 0) looksLikeCard = true;
      }
      if (!looksLikeCard) continue;

      if (!bestCard || el.getBoundingClientRect().top > bestCard.getBoundingClientRect().top) {
        bestCard = el;
      } else if (bestCard && bestCard.contains(el)) {
        bestCard = el;
      }
    }

    if (!bestCard) return JSON.stringify({ clicked: false });
    const cardPreview = (bestCard.innerText || '').trim();
    const firstLine = cardPreview.split(/\r?\n/).map((l) => l.trim()).find(Boolean) || '';
    let introPrefix = '';
    if (firstLine) {
      const idx = previewText.indexOf(firstLine);
      if (idx > 0) introPrefix = previewText.slice(0, idx).trim();
    }
    bestCard.click();
    return JSON.stringify({ clicked: true, introPrefix, cardPreview });
  } catch (err) {
    return JSON.stringify({ clicked: false, error: String(err) });
  }
})()"#
    .replace("__PREVIEW__", &prev_json)
}

#[cfg(any(desktop, target_os = "android"))]
pub(super) fn build_hark_read_expanded_js(card_preview: &str) -> String {
  let card_json = serde_json::to_string(card_preview).unwrap_or_else(|_| "\"\"".to_string());
  r#"(() => {
  try {
    const cardPreview = (__CARD_PREVIEW__ || '').trim();
    const anchor = cardPreview.split(/\r?\n/).map((l) => l.trim()).find((l) => l.length >= 2) || '';
    const winW = window.innerWidth || document.documentElement.clientWidth || 1000;
    const winH = window.innerHeight || document.documentElement.clientHeight || 800;

    const isVisibleEl = (el) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      if (r.width < winW * 0.3 || r.height < winH * 0.35) return false;
      let cur = el;
      for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
        try {
          const st = getComputedStyle(cur);
          if (st.display === 'none' || st.visibility === 'hidden' || parseFloat(st.opacity) < 0.05) return false;
        } catch (_) {}
        cur = cur.parentElement;
      }
      return true;
    };

    const extractStructuredText = (rootNode) => {
      if (!rootNode) return '';
      const skipSel = 'nav, aside, header, footer, button, script, style, svg, noscript, [hidden], [aria-hidden="true"]';
      const blockSel = 'p, div, li, tr, h1, h2, h3, h4, h5, h6, pre, blockquote, article, section';
      const parts = [];
      let lastBlk = null;
      let lastRow = null;
      let lastCell = null;
      const walker = document.createTreeWalker(rootNode, 4);
      let n;
      while ((n = walker.nextNode())) {
        const v = n.nodeValue;
        if (!v || !v.trim()) continue;
        const p = n.parentElement;
        if (!p || (p.closest && p.closest(skipSel))) continue;
        const row = p.closest ? p.closest('tr') : null;
        const cell = p.closest ? p.closest('td, th') : null;
        const blk = (p.closest && p.closest(blockSel)) || p;
        if (parts.length > 0) {
          if (row && row === lastRow && cell && cell !== lastCell) parts.push(' | ');
          else if (blk !== lastBlk) parts.push('\n');
        }
        parts.push(v.trim());
        lastBlk = blk;
        lastRow = row;
        lastCell = cell;
      }
      return parts.join('').replace(/\n{3,}/g, '\n\n').trim();
    };

    const candidates = Array.from(document.querySelectorAll('[role="dialog"], [aria-modal="true"], dialog, article, main, section, div'))
      .filter((el) => {
        if (!isVisibleEl(el) || el === document.body) return false;
        if (el.closest('nav, aside')) return false;
        if (el.querySelector('textarea')) return false;
        const txt = (el.innerText || '').trim();
        if (!txt || txt.length <= cardPreview.length + 20) return false;
        if (anchor && !txt.includes(anchor)) return false;
        return true;
      });

    if (candidates.length === 0) return JSON.stringify({ text: '' });
    candidates.sort((a, b) => {
      const aModal = a.matches('[role="dialog"], [aria-modal="true"], dialog') ? 1 : 0;
      const bModal = b.matches('[role="dialog"], [aria-modal="true"], dialog') ? 1 : 0;
      if (aModal !== bModal) return bModal - aModal;
      const ra = a.getBoundingClientRect();
      const rb = b.getBoundingClientRect();
      return (ra.width * ra.height) - (rb.width * rb.height);
    });

    let extracted = extractStructuredText(candidates[0]);
    extracted = extracted
      .replace(/^(?:Summary|Brief)\s*\r?\n+/i, '')
      .replace(/(?:\r?\n+\s*(?:Summary|Brief)\s*)+$/i, '')
      .trim();
    return JSON.stringify({ text: extracted });
  } catch (err) {
    return JSON.stringify({ text: '', error: String(err) });
  }
})()"#
    .replace("__CARD_PREVIEW__", &card_json)
}

#[cfg(any(desktop, target_os = "android"))]
pub(super) fn build_hark_close_expanded_js() -> String {
  r#"(() => {
  try {
    const btns = Array.from(document.querySelectorAll('button, [role="button"]')).filter((b) => {
      if (!b || !b.isConnected || b.disabled) return false;
      if (b.closest('nav, aside')) return false;
      const r = b.getBoundingClientRect();
      return r.width >= 20 && r.height >= 20 && r.top >= 0 && r.top <= 110 && r.left >= 0 && r.left <= 140;
    });
    const labeled = btns.find((b) => /close|collapse|back|Collapse|Close|Back/i.test((b.getAttribute('aria-label') || '') + ' ' + (b.getAttribute('title') || '')));
    const target = labeled || btns.find((b) => Boolean(b.querySelector('svg')));
    if (target) {
      target.click();
      return JSON.stringify({ closed: true, via: 'button' });
    }
    document.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', code: 'Escape', keyCode: 27, bubbles: true }));
    return JSON.stringify({ closed: true, via: 'escape' });
  } catch (err) {
    return JSON.stringify({ closed: false, error: String(err) });
  }
})()"#
    .to_string()
}

/// Helpers every group chat script starts with: reading a page as Markdown,
/// finding the message box, the chat column and the messages.
#[cfg(any(desktop, target_os = "android"))]
const GROUP_PAGE_TOOLS_JS: &str = r#"    const normWs = (s) => (s || '').replace(/\s+/g, ' ').trim();
    const signature = (s) => (s || '').replace(/[^\p{L}\p{N}]+/gu, '');

    const isVisibleEl = (el, minW = 16, minH = 12) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      if (r.width < minW || r.height < minH) return false;
      let cur = el;
      for (let d = 0; cur && cur.nodeType === 1 && d < 8; d++) {
        try {
          const st = getComputedStyle(cur);
          if (st.display === 'none' || st.visibility === 'hidden') return false;
          const op = parseFloat(st.opacity);
          if (!Number.isNaN(op) && op < 0.05) return false;
        } catch (_) {}
        cur = cur.parentElement;
      }
      return true;
    };

    const nonMessageOverlaySel = '[role="dialog"], [role="alertdialog"], [aria-modal="true"], [data-testid*="avatar" i], [class*="avatar-edit" i], [class*="avatar-modal" i], [class*="avatar-crop" i], [class*="cropper" i], [class*="profile-card" i]';
    const innerChromeSel = 'button, [role="button"], [role="tooltip"], [role="menu"], [role="status"], script, style, time, svg, noscript, template, [hidden], [aria-hidden="true"], textarea, select, .ds-think-content, [data-assistant-reasoning-summary], ' + nonMessageOverlaySel;
    const outerChromeSel = 'nav, aside, header, footer, form, ' + innerChromeSel;

    const CODE_LANGS = new Set(('text txt plaintext plain markdown md html xml css scss sass less javascript js jsx typescript ts tsx json jsonc yaml yml toml ini env '
      + 'bash sh shell zsh fish powershell ps1 cmd batch bat console terminal python py java kotlin kt swift objectivec objective-c c c++ cpp c# csharp cs go golang rust rs '
      + 'ruby rb php perl lua r julia dart scala haskell elixir erlang clojure sql mysql postgresql plsql graphql proto dockerfile docker makefile cmake diff patch '
      + 'latex tex matlab vb vba excel csv http nginx apache solidity assembly asm vue svelte mermaid regex').split(' '));

    // Reads part of a page as Markdown (the format group messages are shown in),
    // so spaces, lists, tables and code arrive the way the AI wrote them.
    const readPageText = (rootNode, skipSel, prune) => {
      if (!rootNode) return '';
      const codeBlocks = [];
      const oneLine = (s) => s.replace(/\s+/g, ' ').trim();
      const tidy = (s) => s.split('\n')
        .map((l) => l.replace(/\s+$/, '').replace(/^ (?=\S)/, ''))
        .join('\n').replace(/\n{3,}/g, '\n\n').replace(/^\n+|\n+$/g, '');
      const mark = (s, sign) => {
        const m = /^(\s*)([\s\S]*?)(\s*)$/.exec(s);
        if (!m[2] || m[2].includes('\n') || m[2].includes('\u0001') || m[2].includes(sign[0])) return s;
        return m[1] + sign + m[2] + sign + m[3];
      };
      const append = (out, piece) => out + (/[ \n]$/.test(out) ? piece.replace(/^ +/, '') : piece);

      const codeSkipSel = 'button, [role="button"], svg, [aria-hidden="true"], [class*="linenumber" i], [class*="line-number" i]';
      const rawCode = (node) => {
        let out = '';
        for (const ch of node.childNodes) {
          if (ch.nodeType === 3) { out += ch.nodeValue || ''; continue; }
          if (ch.nodeType !== 1 || ch.matches(codeSkipSel)) continue;
          if (ch.tagName === 'BR') { out += '\n'; continue; }
          const inner = rawCode(ch);
          const isLine = /^(?:block|flex|grid|table-row|list-item)$/.test(getComputedStyle(ch).display);
          if (isLine && out && !out.endsWith('\n')) out += '\n';
          out += inner;
          if (isLine && inner && !out.endsWith('\n')) out += '\n';
        }
        return out;
      };
      const toLanguage = (s) => {
        const word = (s || '').toLowerCase().replace(/copy code|copied!?|copy|download|unwrap|wrap|collapse|expand|preview|edit|run|code/g, ' ').replace(/\s+/g, '');
        return CODE_LANGS.has(word) ? word : null;
      };
      const readCode = (el) => {
        let pre = el;
        if (el.tagName !== 'PRE') {
          const found = el.getElementsByTagName('pre');
          if (found.length !== 1) return null;
          pre = found[0];
        }
        const codes = pre.querySelectorAll('code');
        const src = codes.length === 1 ? codes[0] : pre;
        const body = src.textContent || '';
        // What stands around the code: the bar with the language name and the copy button.
        const around = body.trim() ? (el.textContent || '').replace(body, ' ').trim() : '';
        let lang = around && around.length <= 60 ? toLanguage(around) : null;
        if (el !== pre && (!body.trim() || (around && lang === null && !/^(?:copy(?: code)?|run|download|wrap|\s)+$/i.test(around)))) return null;
        let text = rawCode(src).replace(/^\s*\n/, '').replace(/\s+$/, '');
        if (!text) return '\n';
        if (!lang && src === pre && pre.querySelector('button, [role="button"]')) {
          const cutAt = text.indexOf('\n');
          lang = cutAt > 0 ? toLanguage(text.slice(0, cutAt)) : null;
          if (lang) text = text.slice(cutAt + 1).replace(/^\s*\n/, '');
        }
        const named = /\blang(?:uage)?-([\w+#.-]+)/.exec(src.className + ' ' + pre.className);
        codeBlocks.push('```' + ((named && named[1]) || lang || '').replace(/[^\w+#.-]/g, '') + '\n' + text + '\n```');
        return '\n\n\u0001' + (codeBlocks.length - 1) + '\u0002\n\n';
      };
      const readTable = (el) => {
        const rows = [];
        for (const tr of el.querySelectorAll('tr')) {
          if (tr.closest('table') !== el) continue;
          const cells = Array.from(tr.children)
            .filter((c) => c.tagName === 'TD' || c.tagName === 'TH')
            .map((c) => oneLine(readChildren(c)).replace(/\|/g, '\u2223'));
          if (cells.some(Boolean)) rows.push(cells);
        }
        const width = rows.reduce((w, r) => Math.max(w, r.length), 0);
        if (rows.length < 2 || width < 2) return rows.map((r) => r.filter(Boolean).join(' ')).join('\n');
        const line = (r) => '| ' + Array.from({ length: width }, (_, i) => r[i] || ' ').join(' | ') + ' |';
        return [line(rows[0]), '| ' + Array(width).fill('---').join(' | ') + ' |', ...rows.slice(1).map(line)].join('\n');
      };
      const readList = (el) => {
        const ordered = el.tagName === 'OL';
        let n = parseInt(el.getAttribute('start') || '1', 10);
        if (!Number.isFinite(n)) n = 1;
        const rows = [];
        for (const li of el.children) {
          if (li.tagName !== 'LI') {
            const other = tidy(readEl(li));
            if (other) rows.push(other);
            continue;
          }
          if (isSkipped(li)) continue;
          const body = tidy(readChildren(li)).replace(/\n\n+/g, '\n');
          if (!body) continue;
          rows.push((ordered ? n + '. ' : '- ') + body.split('\n').join('\n  '));
          n++;
        }
        return rows.join('\n');
      };
      const isSkipped = (el) => {
        if (el.matches(skipSel) || (prune && prune(el))) return true;
        const st = getComputedStyle(el);
        if (st.display === 'none' || st.visibility === 'hidden') return true;
        if ((st.position === 'absolute' || st.position === 'fixed') && st.overflow !== 'visible') {
          const r = el.getBoundingClientRect();
          if (r.width <= 1.5 || r.height <= 1.5) return true;
        }
        return false;
      };
      const readEl = (el) => {
        const tag = el.tagName.toUpperCase();
        if (tag === 'BR') return '\n';
        if (isSkipped(el)) return '';
        if (tag === 'HR') return '\n\n---\n\n';
        if (el.classList.contains('katex')) {
          const tex = el.querySelector('annotation');
          if (tex) return oneLine(tex.textContent || '');
        }
        if (tag === 'TABLE') return '\n\n' + readTable(el) + '\n\n';
        if (tag === 'UL' || tag === 'OL') return '\n' + readList(el) + '\n';
        const display = getComputedStyle(el).display;
        const isBlock = /^(?:block|flex|grid|flow-root|list-item|table|table-row)$/.test(display);
        if (tag === 'PRE' || isBlock) {
          const code = readCode(el);
          if (code !== null) return code;
        }
        const inner = readChildren(el);
        if (!inner.trim()) return isBlock ? '\n' : (inner ? ' ' : '');
        if (tag === 'A') {
          const href = (el.getAttribute('href') || '').trim();
          if (/^https?:\/\//i.test(href)) {
            const label = Array.from(new Set(inner.split('\n').map(oneLine).filter(Boolean)))
              .join(' \u00b7 ').replace(/[\[\]]/g, '').trim();
            return (!label || label === href) ? href : '[' + label + '](' + href.replace(/[()\s]/g, encodeURIComponent).replace(/\(/g, '%28').replace(/\)/g, '%29') + ')';
          }
        }
        if (/^H[1-6]$/.test(tag)) return '\n\n' + '#'.repeat(Number(tag[1])) + ' ' + oneLine(inner) + '\n\n';
        if (tag === 'STRONG' || tag === 'B') return mark(inner, '**');
        if (tag === 'EM' || tag === 'I') return mark(inner, '*');
        if (tag === 'DEL' || tag === 'S') return mark(inner, '~~');
        if (tag === 'CODE' || tag === 'KBD') return mark(inner, '`');
        if (tag === 'BLOCKQUOTE') return '\n\n' + tidy(inner).split('\n').filter(Boolean).map((l) => '> ' + l).join('\n') + '\n\n';
        if (tag === 'P') return '\n\n' + inner + '\n\n';
        if (isBlock) return '\n' + inner + '\n';
        return /^inline-/.test(display) ? inner.replace(/\s*\n\s*/g, ' ') : inner;
      };
      const readChildren = (node) => {
        let out = '';
        let keepsLines = null;
        for (const ch of node.childNodes) {
          if (ch.nodeType === 1) { out = append(out, readEl(ch)); continue; }
          if (ch.nodeType !== 3 || !ch.nodeValue) continue;
          if (keepsLines === null) keepsLines = /^(?:pre|break-spaces)/.test(getComputedStyle(node).whiteSpace);
          const v = keepsLines ? ch.nodeValue.replace(/\r\n?/g, '\n').replace(/[^\S\n]+/g, ' ') : ch.nodeValue.replace(/\s+/g, ' ');
          if (v.trim() || out) out = append(out, v);
        }
        return out;
      };
      const text = rootNode.nodeType === 1 && /^(?:PRE|UL|OL|TABLE|BLOCKQUOTE)$/.test(rootNode.tagName) ? readEl(rootNode) : readChildren(rootNode);
      return tidy(text).replace(/\u0001(\d+)\u0002/g, (_, i) => codeBlocks[Number(i)]);
    };

    const resolveChatColumn = (comp) => {
      const winH = window.innerHeight || document.documentElement.clientHeight || 800;
      if (comp && comp.isConnected) {
        let cur = comp.parentElement;
        while (cur && cur !== document.body && cur !== document.documentElement) {
          const r = cur.getBoundingClientRect();
          if (r.height >= winH * 0.5 && r.width >= 220) {
            return cur;
          }
          cur = cur.parentElement;
        }
      }
      return document.querySelector('main, [role="main"]') || document.body;
    };
    const resolveComposerBar = (comp, col) => {
      const winH = window.innerHeight || document.documentElement.clientHeight || 800;
      if (!comp || !comp.isConnected) return null;
      let bar = comp;
      let cur = comp.parentElement;
      while (cur && cur !== col && cur !== document.body) {
        const r = cur.getBoundingClientRect();
        if (r.height >= winH * 0.36) break;
        bar = cur;
        cur = cur.parentElement;
      }
      return bar;
    };
    const resolveActiveComposer = () => {
      const lowestFirst = (a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom;
      const compSels = Array.isArray(adapter.composerSelectors) ? adapter.composerSelectors : [];
      for (const sel of compSels) {
        if (!sel) continue;
        try {
          const list = Array.from(document.querySelectorAll(sel)).filter((el) => isVisibleEl(el, 80, 16));
          if (list.length > 0) return list.sort(lowestFirst)[0];
        } catch (_) {}
      }
      return Array.from(document.querySelectorAll('textarea, [contenteditable="true"], [role="textbox"]'))
        .filter((el) => isVisibleEl(el, 100, 16)).sort(lowestFirst)[0] || null;
    };
    const resolveSearchRoot = (col) => {
      const listSels = Array.isArray(adapter.messageListSelectors) ? adapter.messageListSelectors : [];
      for (const sel of listSels) {
        if (!sel || sel === 'main') continue;
        try {
          const el = col.querySelector(sel);
          if (el && el.getBoundingClientRect().height > 10) return el;
        } catch (_) {}
      }
      return col.querySelector('[data-testid="message-list"], [data-testid*="chat-messages" i], [data-testid*="message-feed" i]') || col;
    };
    const isMessageWrapper = (el) => {
      const tid = (el.getAttribute('data-testid') || '').toLowerCase();
      if (/list|container|scroll|wrapper|feed|history|timestamp|time|date|header|footer|avatar|profile|dialog|modal|cropper/.test(tid)) return true;
      const nested = el.querySelectorAll('[data-message-author-role], [data-message-role], [data-role], [data-testid="message-bubble"], [data-testid="message-text"], article').length;
      return nested > 1;
    };
    const getNodeText = (el) => (el && (el.innerText || '').trim()) || readPageText(el, innerChromeSel);

    const assistantMarkSel = '[data-message-author-role="assistant"], [data-message-role="assistant"], [data-role="assistant"], [data-testid*="assistant" i], [data-assistant-markdown], [data-markdown-text-style="assistant-message"]';
    const userSelector = '[data-message-author-role="user"], [data-message-role="user"], [data-role="user"], [data-testid*="user-message" i], [data-user-message-bubble]';
    const baseMsgSelector = userSelector + ', ' + assistantMarkSel + ', [data-testid="message-bubble"], [data-testid="message-text"], [data-testid*="response" i], [data-testid*="turn" i], article, [class*="markdown" i], [class*="prose" i]';
    const adapterAsst = Array.isArray(adapter.assistantMessageSelectors) ? adapter.assistantMessageSelectors.filter(Boolean) : [];
    const assistantSelector = adapterAsst.concat(assistantMarkSel).join(', ');
    const allNodesSelector = adapterAsst.concat(baseMsgSelector).join(', ');
    const findAll = (root, sel, fallbackSel) => {
      try { return Array.from(root.querySelectorAll(sel)); } catch (_) { return Array.from(root.querySelectorAll(fallbackSel)); }
    };"#;

/// Takes page labels such as "Thinking…" or "AI can make mistakes" off an answer.
#[cfg(any(desktop, target_os = "android"))]
const GROUP_CLEAN_REPLY_JS: &str = r#"    const escRe = (v) => v.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
    const isAgentPage = adapter.id === 'muse' || adapter.id === 'hark';
    const extraWords = Array.isArray(adapter.transientStatusWords)
      ? adapter.transientStatusWords.map((w) => String(w || '').trim()).filter(Boolean)
      : [];
    const agentName = isAgentPage ? '(?:(?:Muse|Hark)\\s+)?' : '';
    const statusWords = ['Thinking','Warming\\s*up','Sending','Working','Searching','Researching','Replying','Retrieving','Loading','Reconnecting','Connecting', ...(isAgentPage ? ['Muse','Hark','Messages','Idle','Connected'] : []), ...extraWords.map(escRe)];
    const statusOnlyRe = new RegExp('^(?:' + agentName + '(?:' + statusWords.join('|') + ')[.\\u2026\\s]*)+$', 'i');
    const idleOnlyRe = /^(?:(?:Muse|Hark|Messages|Idle|Connected)[.…\s]*)+$/i;
    const progressLineRe = /^(?:Searching|Researching|Thinking|Analyzing|Reading|Browsing|Generating|Loading|Fetching|Parsing|Opening|Merging|Synthesizing|Processing|Preparing|Running|Calling|Executing|Working|Warming\s*up|Sending|Retrieving|Checking|Reviewing|Drafting|Writing|Planning|Summarizing|Verifying|Evaluating)\b[^\n.!?…]{0,70}(?:\.{3}|…)?$/i;
    let statusBusy = false;
    let progressText = '';
    const isProgressOnly = (txt) => {
      const s = (txt || '').trim();
      if (!s || s.length > 120) return false;
      if (statusOnlyRe.test(s)) return true;
      const lines = s.split('\n').map((l) => l.trim()).filter(Boolean);
      return lines.length <= 3 && lines.every((l) => progressLineRe.test(l));
    };
    const thoughtFor = '(?:a\\s+(?:few|couple(?:\\s+of)?)\\s+(?:seconds|minutes)|an?\\s+(?:second|moment|minute)|[\\d.]+\\s*(?:s|sec|secs|seconds?|m|min|mins|minutes?|h|hours?)(?:\\s*[\\d.]+\\s*(?:s|secs?|seconds?|m|mins?|minutes?))?)';
    const leadStatusRe = new RegExp('^(?:(?:' + (isAgentPage ? '(?:Muse|Hark)|' : '') + '(?:Thinking|Reasoning)[.\\u2026\\s]*|(?:Searching|Reading|Browsing|Analyzing)[^\\n]{0,60}(?:\\.{3}|\\u2026)|(?:Thought|Reasoned|Worked|Thinking)\\s+for\\s+' + thoughtFor + '\\.?|(?:Searched|Read|Found|Browsed)\\s+\\d+\\s+(?:web\\s*)?(?:pages?|sites?|sources?|results?|websites?)|Searched\\s+the\\s+web)\\s*\\n+)+', 'i');
    const leadSpeakerRe = /^(?:(?:#{1,6}\s+)?(?:Gemini|ChatGPT|Claude|DeepSeek|Grok|Kimi)\s+(?:said|says)\s*(?::\s*|\n+))+/i;
    const tailRe = new RegExp('(?:^|\\n)\\s*(?:'
      + '\\[?(?:ChatGPT|Claude|Gemini|Grok|DeepSeek|AI|Responses?)\\b[^\\n]{0,40}\\b(?:can make mistakes|may be inaccurate)\\b[^\\n]{0,160}'
      + '|AI-generated,?\\s+for\\s+reference\\s+only\\.?'
      + '|Go to Ideas|Customize your Feed'
      + (isAgentPage ? '|(?:(?:Muse|Hark)\\s+)?(?:' + statusWords.join('|') + '|Copy|Stop|Send|Attachment)[.\\u2026\\s]*' : '')
      + ')\\s*$', 'i');
    const tailTimeRe = /([^:\s])\s*\n\s*\n\s*\d{1,2}:\d{2}(?:\s*[AP]M)?$/i;
    // Takes page labels ("Thought for 5 s", "AI can make mistakes") off an answer.
    const cleanChrome = (txt) => {
      let s = (txt || '').trim();
      const asProgress = (v) => {
        if (!isProgressOnly(v)) return false;
        if (!idleOnlyRe.test(v)) { statusBusy = true; if (!progressText) progressText = v; }
        return true;
      };
      if (asProgress(s)) return '';
      s = s.replace(leadStatusRe, '').trim().replace(leadSpeakerRe, '').trim();
      if (/^(?:Gemini|ChatGPT|Claude|DeepSeek|Grok|Kimi)\s+(?:said|says)\s*:?$/i.test(s)) return '';
      for (let k = 0; k < 6; k++) {
        const next = s.replace(tailRe, '').replace(tailTimeRe, '$1').trim();
        if (next === s) break;
        s = next;
      }
      return asProgress(s) ? '' : s;
    };"#;

/// Finds our own message on the page and reads what follows it.
#[cfg(any(desktop, target_os = "android"))]
const GROUP_TURN_TOOLS_JS: &str = r#"    const isOutOfColBounds = (el) => {
      if (!colRect || colRect.width < 120 || !el || !el.getBoundingClientRect) return false;
      if (el.closest && el.closest('table, pre, .katex')) return false;
      const r = el.getBoundingClientRect();
      if (r.width === 0 && r.height === 0) return false;
      return r.right < colRect.left - 16 || r.left > colRect.right + 16;
    };
    const isExcluded = (el) => Boolean(
      (composerBar && composerBar.contains(el))
      || (el.closest && el.closest('nav, aside, header, footer, form, ' + nonMessageOverlaySel))
      || isOutOfColBounds(el)
    );
    const isAssistantNode = (el) => Boolean(el.closest(assistantMarkSel));
    const inPageOrder = (a, b) => (a === b ? 0 : (a.compareDocumentPosition(b) & 4) ? -1 : 1);

    const isInChat = (el) => Boolean(el) && el !== searchRoot && el !== chatCol && el !== document.body && !(composerBar && el.contains(composerBar));
    const trivialSiblingRe = /^(?:(?:(?:today|yesterday),?\s+)?\d{1,2}:\d{2}(?:\s*[ap]m)?|<?\s*\d+\s*\/\s*\d+\s*>?|just now|edited|sent|seen|delivered)$/i;
    const isTrivialSibling = (el) => {
      if (el.matches('img, video, audio, canvas, iframe') || el.querySelector('img, video, audio, canvas, iframe')) return false;
      const t = readPageText(el, outerChromeSel);
      return !t || trivialSiblingRe.test(t);
    };
    // The smallest element around a hit that holds all of the text, if there is one.
    const holderOf = (hit, holdsAll) => {
      for (let el = hit, d = 0; d < 10 && isInChat(el); el = el.parentElement, d++) {
        if (holdsAll(el.innerText || el.textContent || '')) return el;
      }
      return null;
    };
    // All messages on the page that hold the text, in page order.
    const findHolders = (hits, holdsAll) => {
      const all = Array.from(new Set(hits.map((h) => holderOf(h, holdsAll)).filter(Boolean)));
      return all.filter((el) => !all.some((other) => other !== el && el.contains(other))).sort(inPageOrder);
    };
    // Grows to the whole message with its time and buttons, but never across
    // something that follows it: that is already the answer.
    const wholeTurn = (start) => {
      let box = start;
      for (let cur = box.parentElement; isInChat(cur); cur = cur.parentElement) {
        let after = false;
        let blocked = false;
        for (const ch of cur.children) {
          if (ch.contains(box)) { after = true; continue; }
          if (after && !isTrivialSibling(ch)) { blocked = true; break; }
        }
        if (blocked) break;
        box = cur;
      }
      return box;
    };
    const comesAfter = (ref, el) => Boolean(ref && el && el !== ref && !el.contains(ref) && !ref.contains(el) && (ref.compareDocumentPosition(el) & 4));
    const isBeforeTurn = (turn, el) => {
      const pos = turn.compareDocumentPosition(el);
      return pos === 0 || Boolean(pos & 16) || (Boolean(pos & 2) && !(pos & 8));
    };
    const readAfterTurn = (turn, nextTurn, onElement) => readPageText(searchRoot, outerChromeSel, (el) => {
      if (el === composerBar || isBeforeTurn(turn, el) || isOutOfColBounds(el)) return true;
      if (nextTurn && (el === nextTurn || nextTurn.contains(el) || comesAfter(nextTurn, el))) return true;
      if (onElement) onElement(el);
      return false;
    });"#;

#[cfg(any(desktop, target_os = "android"))]
fn with_group_page_tools(script: &str) -> String {
  let end_marker = serde_json::to_string(GROUP_PROMPT_END_MARKER).unwrap_or_else(|_| "\"\"".to_string());
  script
    .replace("__PAGE_TOOLS__", GROUP_PAGE_TOOLS_JS)
    .replace("__CLEAN_REPLY__", GROUP_CLEAN_REPLY_JS)
    .replace("__TURN_TOOLS__", GROUP_TURN_TOOLS_JS)
    .replace("__END_MARKER__", &end_marker)
}

#[cfg(any(desktop, target_os = "android"))]
pub(super) fn build_group_send_js(adapter: &SiteAdapterConfig, job_id: &str, prompt_text: &str) -> String {
  let adapter_json = serde_json::to_string(adapter).unwrap_or_else(|_| "{}".to_string());
  let job_json = serde_json::to_string(job_id).unwrap_or_else(|_| "\"\"".to_string());
  let prompt_json = serde_json::to_string(prompt_text).unwrap_or_else(|_| "\"\"".to_string());
  with_group_page_tools(r#"(() => {
  try {
    const adapter = __ADAPTER__;
    const jobId = __JOB_ID__;
    const promptText = __PROMPT__;
    const endMarker = __END_MARKER__;
    const host = (location.hostname || '').toLowerCase();
    const path = (location.pathname || '').toLowerCase();
__PAGE_TOOLS__

    const findAuthPrompt = () => {
      if (typeof window.__maamFindAuthPrompt === 'function') {
        const hit = window.__maamFindAuthPrompt();
        if (hit) return hit;
      }
      const containers = document.querySelectorAll('[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog, [class*="permission" i], [class*="approval" i], [class*="authorize" i], [class*="consent" i]');
      for (const box of containers) {
        if (!isVisibleEl(box, 120, 60)) continue;
        const txt = (box.innerText || '').trim();
        if (!/\b(?:allow|approve|authorize|permission)/i.test(txt)) continue;
        const btns = box.querySelectorAll('button, [role="button"]');
        for (const b of btns) {
          if (!isVisibleEl(b, 20, 16) || b.disabled) continue;
          const label = ((b.innerText || b.getAttribute('aria-label') || '') + '').trim();
          if (/^(?:allow|allow once|always allow|approve|authorize)$/i.test(label)) {
            return txt.slice(0, 140);
          }
        }
      }
      return '';
    };

    if (window.__maamAutoApprove === true && typeof window.__maamScanAutoApprove === 'function') {
      if (window.__maamScanAutoApprove() || (typeof window.__maamHasRecentAutoApprove === 'function' && window.__maamHasRecentAutoApprove())) {
        return JSON.stringify({ ok: false, status: 'no_composer', error: '' });
      }
    }

    const authReason = findAuthPrompt();
    if (authReason) {
      return JSON.stringify({ ok: false, status: 'needs_auth', error: 'This account is asking for a permission. Open it and answer, then tap Retry.' });
    }

    const loginInputs = document.querySelectorAll('input[type="password"], input[type="email"]');
    let hasLoginForm = false;
    for (const inp of loginInputs) {
      if (isVisibleEl(inp, 40, 18)) { hasLoginForm = true; break; }
    }

    const isUsableComposer = (el) => {
      if (!el || el.disabled || el.readOnly) return false;
      if (el.getAttribute('aria-disabled') === 'true') return false;
      if (el.getAttribute('contenteditable') === 'false') return false;
      const type = (el.getAttribute('type') || '').toLowerCase();
      if (type === 'hidden' || type === 'password' || type === 'email' || type === 'search') return false;
      const ph = ((el.getAttribute('placeholder') || el.getAttribute('aria-label') || '') + '').toLowerCase();
      if (/^(?:search|filter)\b/.test(ph)) return false;
      return isVisibleEl(el, 80, 16);
    };

    let composer = null;
    const adapterComposers = Array.isArray(adapter.composerSelectors) ? adapter.composerSelectors : [];
    for (const sel of adapterComposers) {
      if (!sel) continue;
      let list = [];
      try { list = Array.from(document.querySelectorAll(sel)); } catch (_) { continue; }
      const matched = list.filter(isUsableComposer);
      if (matched.length > 0) {
        matched.sort((a, b) => b.getBoundingClientRect().bottom - a.getBoundingClientRect().bottom);
        composer = matched[0];
        break;
      }
    }

    if (!composer) {
      const rawComposers = Array.from(document.querySelectorAll('textarea, [contenteditable="true"], [role="textbox"]'));
      const candidates = rawComposers.filter((el) => isUsableComposer(el) && isVisibleEl(el, 100, 16));
      candidates.sort((a, b) => {
        const score = (el) => {
          const r = el.getBoundingClientRect();
          let s = r.bottom;
          if (el.closest('form')) s += 400;
          if (el.tagName === 'TEXTAREA' || el.id === 'prompt-textarea') s += 120;
          return s;
        };
        return score(b) - score(a);
      });
      composer = candidates[0] || null;
    }

    if (!composer) {
      if ((window.__maamAuthCheck && window.__maamAuthCheck.status === 'invalid') || hasLoginForm || /^\/(?:log[-_]?in|sign[-_]?in|sign[-_]?up|auth)\b/.test(path)) {
        return JSON.stringify({ ok: false, status: 'logged_out', error: 'This account is signed out. Open it and sign in, then tap Retry.' });
      }
      const bodyTxt = (document.body && document.body.innerText) || '';
      const pageHead = (document.title || '') + '\n' + bodyTxt.slice(0, 1200);
      const asksHumanCheck = /^(?:just a moment|attention required)/i.test(document.title || '')
        || /\b(?:confirm|verify)(?:ing)?\s+(?:that\s+)?you(?:'re|’re| are)\s+(?:a\s+)?human\b|complete the (?:security check|captcha)|checking your browser|unusual (?:traffic|activity) from your/i.test(pageHead)
        || Boolean(document.querySelector('#challenge-form, #challenge-running, iframe[src*="challenges.cloudflare.com"], #amzn-captcha-verify-button, iframe[src*="hcaptcha.com"], iframe[src*="recaptcha/api2/bframe"]'));
      if (asksHumanCheck) {
        return JSON.stringify({ ok: false, status: 'human_check', error: 'This site wants to check that you are human. Open the account and finish the check, then tap Retry.' });
      }
      const hasRetryBtn = Array.from(document.querySelectorAll('button, a, [role="button"]')).some((el) => {
        if (!isVisibleEl(el, 16, 12)) return false;
        const label = ((el.innerText || el.getAttribute('aria-label') || '') + '').trim();
        return /^(?:retry|try again|reload|sign out|log out)$/i.test(label);
      });
      if (/^\/blocked\b/.test(path) || (/(?:^|\n)\s*(?:something went wrong|application error)\b/i.test(bodyTxt) && hasRetryBtn)) {
        return JSON.stringify({ ok: false, status: 'page_error', error: "This account's page shows an error. Open the account to check it, then tap Retry." });
      }
      if (host.includes('hark.com')) {
        const tabs = Array.from(document.querySelectorAll('button, a, [role="tab"]'));
        for (const tb of tabs) {
          if (!isVisibleEl(tb, 20, 14)) continue;
          const label = (tb.innerText || tb.getAttribute('aria-label') || '').trim();
          if (/^chat$/i.test(label)) {
            try { tb.click(); } catch (_) {}
            break;
          }
        }
      }
      return JSON.stringify({ ok: false, status: 'no_composer', error: "No message box was found on this account's page. Open the account and check that you are signed in, then tap Retry." });
    }

    const chatCol = resolveChatColumn(composer);
    const composerBar = resolveComposerBar(composer, chatCol);
    const colRect = chatCol.getBoundingClientRect();

    const sRoot = resolveSearchRoot(chatCol);
    const isExcludedContainer = (el) => Boolean((composerBar && composerBar.contains(el)) || (el.closest && el.closest('nav, aside, header, footer, form')));
    const collectBaseline = () => {
      const texts = [];
      const els = [];
      for (const el of findAll(sRoot, allNodesSelector, baseMsgSelector)) {
        if (isExcludedContainer(el) || isMessageWrapper(el)) continue;
        if (!isVisibleEl(el, 20, 12)) continue;
        els.push(el);
        const txt = getNodeText(el);
        if (txt) texts.push(txt);
      }
      return { texts, els };
    };

    const baselineInfo = collectBaseline();
    const baselineBlocks = baselineInfo.texts;
    const baselineMainText = readPageText(sRoot, outerChromeSel, (el) => el === composerBar);
    const baselineDomEls = new WeakSet();
    try {
      for (const el of document.querySelectorAll('*')) {
        baselineDomEls.add(el);
      }
    } catch (_) {}
    let lastBaselineEl = baselineInfo.els.length > 0 ? baselineInfo.els[baselineInfo.els.length - 1] : null;
    if (!lastBaselineEl && sRoot) {
      try {
        const allRootEls = Array.from(sRoot.querySelectorAll('*'));
        for (let i = allRootEls.length - 1; i >= 0; i--) {
          const el = allRootEls[i];
          if (!el || isExcludedContainer(el) || el.children.length > 0) continue;
          if (!isVisibleEl(el, 8, 8)) continue;
          if ((el.textContent || '').trim()) {
            lastBaselineEl = el;
            break;
          }
        }
      } catch (_) {}
    }
    const lines = promptText.split('\n').map((l) => l.trim()).filter(Boolean);
    const isFooterLine = (l) => l.includes(endMarker);
    const promptNeedle = (lines.length >= 2 && isFooterLine(lines[lines.length - 1]))
      ? lines[lines.length - 2]
      : (lines.length > 0 ? lines[lines.length - 1] : promptText.trim());
    const baselineMainNorm = normWs(baselineMainText);
    const headCandidates = lines.filter((l) => !/^\[[^\]]{1,40}\]$/.test(l) && !isFooterLine(l));
    const headPick = headCandidates.find((l) => {
      const n40 = normWs(l).slice(0, 40);
      return n40 && (!baselineMainNorm || !baselineMainNorm.includes(n40));
    }) || headCandidates[0] || '';
    const promptHead = headPick.slice(0, 48);
    const countOf = (needle) => (baselineMainText && needle) ? (baselineMainText.split(needle).length - 1) : 0;

    if (window.__maamNet) {
      window.__maamNet.esText = '';
      window.__maamNet.wsText = '';
    }

    window.__maamGroupJobs = window.__maamGroupJobs || {};
    if (window.__maamGroupJobs[jobId] && window.__maamGroupJobs[jobId].observer) {
      try { window.__maamGroupJobs[jobId].observer.disconnect(); } catch (_) {}
    }
    const jobRec = {
      jobId,
      host,
      composerEl: composer,
      chatColRect: { left: colRect.left, right: colRect.right, width: colRect.width },
      promptText,
      promptNeedle,
      promptHead,
      baselineCount: baselineBlocks.length,
      baselineSigs: new Set(baselineBlocks.map(signature)),
      baselineEls: new Set(baselineInfo.els),
      baselineDomEls,
      lastBaselineEl,
      baselineMainSig: signature(baselineMainText),
      baselinePromptCount: signature(promptText) ? signature(baselineMainText).split(signature(promptText)).length - 1 : 0,
      baselineMarkerCount: countOf(endMarker),
      baselineNeedleCount: countOf(promptNeedle),
      baselineHeadCount: countOf(promptHead),
      netStartSeq: (window.__maamNet && window.__maamNet.seq) || 0,
      netStartAt: Date.now(),
      startedAt: Date.now(),
      lastDomMutAt: Date.now(),
      observer: null,
      sawStop: false,
      submitTries: 0,
      lastText: '',
      lastChangedAt: Date.now(),
    };
    try {
      if (typeof MutationObserver === 'function') {
        const obs = new MutationObserver((records) => {
          if (records.some((m) => !(jobRec.composerEl && jobRec.composerEl.contains(m.target)))) jobRec.lastDomMutAt = Date.now();
        });
        obs.observe(document.body, { childList: true, subtree: true, characterData: true });
        jobRec.observer = obs;
      }
    } catch (_) {}
    window.__maamGroupJobs[jobId] = jobRec;
    // Sites keep the send button off until the attached files are uploaded.
    const sendButtonSteps = window.__maamAttach ? 450 : 50;
    delete window.__maamAttach;

    const promptNorm = normWs(promptText);
    const composerText = () => normWs(composer.value || composer.innerText || '');
    composer.focus();
    const syncInputValue = () => {
      if (composer.tagName === 'TEXTAREA' || composer.tagName === 'INPUT') {
        const tracker = composer._valueTracker;
        if (tracker && typeof tracker.setValue === 'function') {
          try { tracker.setValue(''); } catch (_) {}
        }
        const proto = composer.tagName === 'TEXTAREA' ? HTMLTextAreaElement.prototype : HTMLInputElement.prototype;
        const desc = Object.getOwnPropertyDescriptor(proto, 'value');
        if (desc && typeof desc.set === 'function') {
          desc.set.call(composer, promptText);
        } else {
          composer.value = promptText;
        }
        try {
          composer.dispatchEvent(new InputEvent('input', { bubbles: true, cancelable: true, inputType: 'insertText', data: promptText }));
        } catch (_) {
          composer.dispatchEvent(new Event('input', { bubbles: true }));
        }
        composer.dispatchEvent(new Event('change', { bubbles: true }));
      } else {
        try {
          const sel = window.getSelection();
          if (sel) {
            sel.removeAllRanges();
            const range = document.createRange();
            range.selectNodeContents(composer);
            sel.addRange(range);
          }
          document.execCommand('insertText', false, promptText);
        } catch (_) {}
        if (composerText() !== promptNorm) {
          composer.textContent = promptText;
          try {
            composer.dispatchEvent(new InputEvent('input', { bubbles: true, cancelable: true, inputType: 'insertText', data: promptText }));
          } catch (_) {
            composer.dispatchEvent(new Event('input', { bubbles: true }));
          }
        }
      }
    };
    syncInputValue();

    const buttonLabel = (b) => ((b.getAttribute('aria-label') || '') + ' ' + (b.getAttribute('title') || '') + ' ' + (b.getAttribute('data-testid') || '') + ' ' + (b.innerText || '')).trim().toLowerCase();
    const isUsableSendBtn = (b) => {
      if (!b || b.disabled || b.getAttribute('aria-disabled') === 'true') return false;
      if (!isVisibleEl(b, 16, 16)) return false;
      return !/\b(?:stop|attach|upload|voice|mic|microphone|record|menu|dictat|model)/.test(buttonLabel(b));
    };

    const findSendBtn = (allowSvgFallback) => {
      const scopes = [];
      const form = composer.closest('form');
      if (form) scopes.push(form);
      let cur = composer.parentElement;
      for (let d = 0; cur && d < 6; d++) {
        if (!scopes.includes(cur)) scopes.push(cur);
        cur = cur.parentElement;
      }
      const adapterSendSels = Array.isArray(adapter.sendButtonSelectors) ? adapter.sendButtonSelectors : [];
      for (const sel of adapterSendSels) {
        if (!sel) continue;
        for (const scope of scopes) {
          try {
            const btns = Array.from(scope.querySelectorAll(sel));
            for (const b of btns) {
              if (isUsableSendBtn(b)) return b;
            }
          } catch (_) {}
        }
        if (/submit"?\]$/.test(sel)) continue;
        try {
          const globalBtns = Array.from(document.querySelectorAll(sel));
          for (const b of globalBtns) {
            if (isUsableSendBtn(b)) return b;
          }
        } catch (_) {}
      }
      for (const scope of scopes) {
        const btns = Array.from(scope.querySelectorAll('button, [role="button"]'));
        for (const b of btns) {
          if (!isUsableSendBtn(b)) continue;
          if (b.getAttribute('type') === 'submit' || /\b(?:send|submit)\b/.test(buttonLabel(b))) {
            return b;
          }
        }
      }
      if (allowSvgFallback) {
        let near = composer.closest('form');
        if (!near) {
          let cur = composer.parentElement;
          for (let d = 0; cur && cur !== document.body && d < 5; d++) {
            const btnCount = cur.querySelectorAll('button, [role="button"]').length;
            if (btnCount > 0 && btnCount <= 12) {
              near = cur;
            } else if (btnCount > 12) {
              break;
            }
            cur = cur.parentElement;
          }
          if (!near) near = composer.parentElement?.parentElement || composer.parentElement;
        }
        if (near) {
          const btns = Array.from(near.querySelectorAll('button, [role="button"]')).filter((b) => {
            if (!isUsableSendBtn(b)) return false;
            if (/\b(?:plus|add)\b/.test(buttonLabel(b))) return false;
            return Boolean(b.querySelector('svg'));
          });
          if (btns.length > 0) return btns[btns.length - 1];
        }
      }
      return null;
    };

    const dispatchEnter = () => {
      try {
        composer.focus();
        ['keydown','keypress','keyup'].forEach((evType) => {
          composer.dispatchEvent(new KeyboardEvent(evType, {
            key: 'Enter',
            code: 'Enter',
            keyCode: 13,
            which: 13,
            bubbles: true,
            cancelable: true,
          }));
        });
      } catch (_) {}
    };

    // True while the text still waits in the box and the page has not sent anything.
    const stillInBox = () => {
      if (!composer.isConnected || !composerText().startsWith(promptNorm.slice(0, 200))) return false;
      const net = window.__maamNet;
      return !(net && Array.isArray(net.entries) && net.entries.some((e) => e && e.id > jobRec.netStartSeq && e.method === 'POST' && e.isStream));
    };
    const submitWith = (action) => {
      jobRec.submitTries++;
      action();
      if (jobRec.submitTries > 2) return;
      setTimeout(() => { if (stillInBox()) trySubmit(jobRec.submitTries === 1 ? 1 : 12); }, 1500);
    };
    const trySubmit = (attempt) => {
      try {
        if (adapter.preferEnterSubmit && attempt === 0 && jobRec.submitTries === 0) {
          submitWith(dispatchEnter);
          return;
        }
        const sendBtn = findSendBtn(attempt >= 12);
        if (sendBtn) {
          submitWith(() => { composer.focus(); sendBtn.click(); });
          return;
        }
        if ((attempt === 10 || attempt === 20) && stillInBox()) {
          try {
            composer.focus();
            syncInputValue();
          } catch (_) {}
        }
        if (attempt < sendButtonSteps) {
          setTimeout(() => trySubmit(attempt + 1), 100);
          return;
        }
        submitWith(dispatchEnter);
      } catch (_) {}
    };

    Promise.resolve().then(() => {
      setTimeout(() => trySubmit(0), 60);
    });

    return JSON.stringify({ ok: true });
  } catch (err) {
    return JSON.stringify({ ok: false, status: 'error', error: String(err) });
  }
})()"#)
    .replace("__ADAPTER__", &adapter_json)
    .replace("__JOB_ID__", &job_json)
    .replace("__PROMPT__", &prompt_json)
}

#[cfg(any(desktop, target_os = "android"))]
pub(super) fn build_group_poll_js(adapter: &SiteAdapterConfig, job_id: &str) -> String {
  let adapter_json = serde_json::to_string(adapter).unwrap_or_else(|_| "{}".to_string());
  let job_json = serde_json::to_string(job_id).unwrap_or_else(|_| "\"\"".to_string());
  with_group_page_tools(r#"(() => {
  try {
    const adapter = __ADAPTER__;
    const jobId = __JOB_ID__;
    const endMarker = __END_MARKER__;
    const job = window.__maamGroupJobs && window.__maamGroupJobs[jobId];
    if (!job) {
      return JSON.stringify({ state: 'error', text: '', error: "The account's page was reloaded while it was answering. Tap Retry." });
    }
__PAGE_TOOLS__

    const findInteractiveInputPrompt = (mainComposer) => {
      const inputs = Array.from(document.querySelectorAll('input'));
      const secretRe = /\b(?:password|passphrase|passcode|sudo|otp|2fa|pin|token|verification code)\b/i;
      const pathLower = (location.pathname || '').toLowerCase();
      for (const inp of inputs) {
        if (inp === mainComposer) continue;
        if (inp.disabled || inp.readOnly) continue;
        const itype = (inp.type || 'text').toLowerCase();
        if (!['password','text','number','tel'].includes(itype)) continue;
        if (inp.closest && inp.closest('nav, aside, header')) continue;
        if (!isVisibleEl(inp, 40, 16)) continue;
        const container = (inp.closest && inp.closest('[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog, form, [class*="modal" i], [class*="dialog" i], [class*="card" i], [class*="prompt" i], [class*="auth" i]')) || inp.parentElement;
        if (mainComposer && container && container.contains(mainComposer)) continue;
        const ph = (inp.getAttribute('placeholder') || inp.getAttribute('aria-label') || inp.getAttribute('name') || '').trim();
        const boxTxt = ((container && container.innerText) || '').trim();
        const isPassword = itype === 'password';
        if (!isPassword && !secretRe.test(ph) && !secretRe.test(boxTxt)) continue;
        if ((pathLower.includes('/login') || pathLower.includes('/signin')) && !job.lastText && !boxTxt.includes('sudo')) {
          continue;
        }
        const summaryRaw = boxTxt || ph || (isPassword ? 'Password needed to continue' : 'Input needed to continue');
        const summary = summaryRaw.split(/\r?\n/).map((s) => s.trim()).filter(Boolean).slice(0, 4).join(' · ').slice(0, 180);
        return {
          kind: 'webview_input',
          inputMode: isPassword ? 'password' : 'text',
          inputPlaceholder: ph || (isPassword ? 'Enter password or passphrase (never saved to history)' : ''),
          summary: summary || 'Continue',
          options: [
            { label: 'Continue', decision: 'submit', destructive: false },
            { label: 'Cancel', decision: 'deny', destructive: true },
          ],
        };
      }
      return null;
    };

    const findAuthPrompt = () => {
      if (typeof window.__maamFindAuthPrompt === 'function') {
        const hit = window.__maamFindAuthPrompt();
        if (hit) {
          return {
            kind: 'webview_click',
            inputMode: null,
            summary: String(hit).slice(0, 180),
            options: [
              { label: 'Allow', decision: 'click:allow', destructive: false },
              { label: 'Deny', decision: 'click:deny', destructive: true },
            ],
          };
        }
      }
      const containers = document.querySelectorAll('[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog, [class*="permission" i], [class*="approval" i], [class*="authorize" i], [class*="consent" i]');
      for (const box of containers) {
        if (box.closest && box.closest('nav, aside')) continue;
        if (!isVisibleEl(box, 120, 60)) continue;
        const txt = (box.innerText || '').trim();
        if (!/\b(?:allow|approve|authorize|permission|continue)/i.test(txt)) continue;
        const btns = Array.from(box.querySelectorAll('button, [role="button"]')).filter((b) => isVisibleEl(b, 20, 16) && !b.disabled);
        const allowRe = /^(?:allow|allow once|always allow|approve|authorize|confirm|continue)$/i;
        const denyRe = /^(?:deny|cancel|reject|decline)$/i;
        const opts = [];
        for (const b of btns) {
          const label = ((b.innerText || b.getAttribute('aria-label') || '') + '').trim();
          if (!label) continue;
          if (allowRe.test(label) && !opts.some((o) => o.label === label)) {
            opts.push({ label, decision: 'click:' + label, destructive: false });
          } else if (denyRe.test(label) && !opts.some((o) => o.label === label)) {
            opts.push({ label, decision: 'click:' + label, destructive: true });
          }
        }
        if (opts.some((o) => !o.destructive)) {
          return {
            kind: 'webview_click',
            inputMode: null,
            summary: txt.split(/\r?\n/).map((s) => s.trim()).filter(Boolean).slice(0, 4).join(' · ').slice(0, 180),
            options: opts,
          };
        }
      }
      return null;
    };

    const isInteractiveBtn = (b) => {
      if (!isVisibleEl(b, 12, 12) || b.disabled || b.getAttribute('aria-disabled') === 'true' || b.getAttribute('aria-hidden') === 'true') return false;
      try {
        if (getComputedStyle(b).pointerEvents === 'none') return false;
      } catch (_) {}
      return true;
    };
    const sendBtns = Array.from(document.querySelectorAll('button, [role="button"]')).filter((b) => {
      if (!isInteractiveBtn(b)) return false;
      const t = (b.innerText || b.getAttribute('aria-label') || b.getAttribute('title') || b.getAttribute('data-testid') || '').trim();
      return /^(?:send|send (?:message|prompt)|পাঠান)$/i.test(t);
    });
    const overlapsSendBtn = (el) => {
      if (!el || !sendBtns.length) return false;
      const r1 = el.getBoundingClientRect();
      return sendBtns.some((sb) => {
        if (sb === el) return false;
        const r2 = sb.getBoundingClientRect();
        return Math.abs(r1.top - r2.top) < 12 && Math.abs(r1.left - r2.left) < 12;
      });
    };

    const adapterStops = Array.isArray(adapter.stopButtonSelectors) ? adapter.stopButtonSelectors.filter(Boolean) : [];
    const baseStopSelector = 'button[aria-label*="Stop" i], button[data-testid*="stop" i], [role="button"][aria-label*="Stop" i], button[data-stop-generating]';
    const stopSelector = adapterStops.length ? adapterStops.join(',') + ',' + baseStopSelector : baseStopSelector;
    let domGenerating = false;
    let stopEls = [];
    try { stopEls = document.querySelectorAll(stopSelector); } catch (_) { stopEls = document.querySelectorAll(baseStopSelector); }
    for (const sEl of stopEls) {
      if (sEl.closest && sEl.closest('nav, aside, header')) continue;
      if (!isInteractiveBtn(sEl) || overlapsSendBtn(sEl)) continue;
      domGenerating = true;
      break;
    }
    if (!domGenerating) {
      const allBtns = document.querySelectorAll('button, [role="button"]');
      for (const b of allBtns) {
        if (!isInteractiveBtn(b) || overlapsSendBtn(b)) continue;
        const txt = (b.innerText || b.getAttribute('aria-label') || b.getAttribute('title') || '').trim();
        if (/^(?:stop|stop (?:generating|streaming|response|answering)|থামান)$/i.test(txt)) {
          domGenerating = true;
          break;
        }
      }
    }

    const activeComposer = (job.composerEl && job.composerEl.isConnected) ? job.composerEl : resolveActiveComposer();
    if (activeComposer) job.composerEl = activeComposer;
    const interactiveInput = findInteractiveInputPrompt(activeComposer);
    if (interactiveInput) {
      return JSON.stringify({ state: 'waiting_approval', text: job.lastText || '', approval: interactiveInput });
    }
    if (window.__maamAutoApprove === true && typeof window.__maamScanAutoApprove === 'function') {
      if (window.__maamScanAutoApprove() || (typeof window.__maamHasRecentAutoApprove === 'function' && window.__maamHasRecentAutoApprove())) {
        return JSON.stringify({ state: 'streaming', text: job.lastText || '', busy: true });
      }
    }
    const authPrompt = findAuthPrompt();
    if (authPrompt) {
      return JSON.stringify({ state: 'waiting_approval', text: job.lastText || '', approval: authPrompt });
    }
    const composerVal = activeComposer
      ? normWs(activeComposer.value || activeComposer.innerText || '')
      : '';
    const chatCol = resolveChatColumn(activeComposer);
    const composerBar = resolveComposerBar(activeComposer, chatCol);
    const colRect = (chatCol && chatCol !== document.body)
      ? chatCol.getBoundingClientRect()
      : (job.chatColRect || null);

    if (!domGenerating && composerBar && composerVal === '') {
      const barBtns = composerBar.querySelectorAll('button, [role="button"]');
      for (const b of barBtns) {
        if (!isInteractiveBtn(b) || overlapsSendBtn(b)) continue;
        const rectSvg = b.querySelector('svg rect');
        if (rectSvg && !b.querySelector('svg path, svg circle, svg line, svg polyline, svg polygon')) {
          const rRect = rectSvg.getBoundingClientRect();
          const rw = parseFloat(rectSvg.getAttribute('width') || '0') || rRect.width;
          const rh = parseFloat(rectSvg.getAttribute('height') || '0') || rRect.height;
          if (rw >= 6 && rw <= 20 && rh >= 6 && Math.abs(rw - rh) <= 2) {
            domGenerating = true;
            break;
          }
        }
      }
    }
    if (domGenerating) job.sawStop = true;

__CLEAN_REPLY__
    const promptSig = signature(job.promptText);
    const headSig = signature(job.promptHead);
    const needleSig = signature(job.promptNeedle);
    const promptHasMarker = (job.promptText || '').includes(endMarker);
    const isSameAsPrompt = (t) => {
      const s = signature(t);
      if (!s) return !normWs(t);
      if (s === promptSig) return true;
      if (s.length >= 24 && promptSig.includes(s) && s.length >= promptSig.length * 0.6) return true;
      return promptHasMarker && normWs(t).includes(endMarker);
    };
    const matchesPrompt = (t) => {
      if (!t) return false;
      if (promptHasMarker && normWs(t).includes(endMarker)) return true;
      const s = signature(t);
      if (!s) return normWs(t) === normWs(job.promptText);
      if (s === promptSig) return true;
      if (headSig.length >= 16 && s.includes(headSig)) return true;
      return needleSig.length >= 16 && s.includes(needleSig);
    };

    const searchRoot = resolveSearchRoot(chatCol);
__TURN_TOOLS__

    const isOldBaselineText = (t) => {
      const s = signature(t);
      if (!s) return !normWs(t);
      if (job.baselineSigs && job.baselineSigs.has(s)) return true;
      const old = job.baselineMainSig || '';
      if (s.length >= 12 && old.includes(s)) return true;
      const tLines = (t || '').split('\n').map(signature).filter((l) => l.length >= 12);
      return tLines.length >= 3 && tLines.filter((l) => old.includes(l)).length / tLines.length >= 0.7;
    };
    const isBaselineNode = (el) => Boolean(el && job.baselineDomEls && job.baselineDomEls.has(el));
    const lastBaselineEl = job.lastBaselineEl && job.lastBaselineEl.isConnected ? job.lastBaselineEl : null;

    const allNodes = findAll(searchRoot, allNodesSelector, baseMsgSelector)
      .filter((el) => !isExcluded(el) && !isMessageWrapper(el) && isVisibleEl(el, 20, 12));

    const countInPage = (needle) => {
      if (!needle) return 0;
      const count = (el) => (el ? (el.textContent || '').split(needle).length - 1 : 0);
      return Math.max(0, count(searchRoot) - (composerBar && searchRoot.contains(composerBar) ? count(composerBar) : 0));
    };
    const hasNewMarker = promptHasMarker && countInPage(endMarker) > (job.baselineMarkerCount || 0);
    const hasNewHead = headSig.length >= 16 && countInPage(job.promptHead) > (job.baselineHeadCount || 0);
    const hasNewNeedle = needleSig.length >= 16 && countInPage(job.promptNeedle) > (job.baselineNeedleCount || 0);
    const hasNewUserTurn = hasNewMarker || hasNewHead || hasNewNeedle;

    // The message we sent: the newest place on the page that shows our text.
    const hits = findAll(searchRoot, userSelector, userSelector).concat(allNodes)
      .filter((el) => !isExcluded(el) && !isAssistantNode(el) && !isMessageWrapper(el) && matchesPrompt(getNodeText(el)));
    try {
      const walker = document.createTreeWalker(searchRoot, 4);
      let tNode;
      while ((tNode = walker.nextNode())) {
        const p = tNode.parentElement;
        if (!p || !(tNode.nodeValue || '').trim() || !matchesPrompt(tNode.nodeValue)) continue;
        if (!p.closest('script, style, noscript, template') && !isExcluded(p) && !isAssistantNode(p)) hits.push(p);
      }
    } catch (_) {}
    hits.sort(inPageOrder);
    const isNewPlace = (el) => !isBaselineNode(el) && (lastBaselineEl ? comesAfter(lastBaselineEl, el) : !job.lastBaselineEl);
    const holders = findHolders(hits, (t) => signature(t).includes(promptSig));
    const lastHolder = holders.length ? holders[holders.length - 1] : null;
    let userTurnBox = null;
    if (lastHolder) {
      if (holders.length > (job.baselinePromptCount || 0) || isNewPlace(lastHolder)) userTurnBox = lastHolder;
    } else if (hits.length) {
      userTurnBox = hits.find(isNewPlace) || (hasNewUserTurn ? hits[hits.length - 1] : null);
    }
    if (userTurnBox) userTurnBox = wholeTurn(userTurnBox);

    const sentIntoDom = Boolean(userTurnBox) || hasNewUserTurn || allNodes.length > (job.baselineCount || 0);
    const stillUnsent = !sentIntoDom && composerVal.length > 0 && composerVal.startsWith(normWs(job.promptText).slice(0, 200));

    const now = Date.now();
    const isAsyncAgent = Boolean(adapter.asyncAgent);
    const netState = window.__maamNet;
    const apiPats = Array.isArray(adapter.chatApiPatterns)
      ? adapter.chatApiPatterns.map((p) => String(p || '').toLowerCase()).filter(Boolean)
      : [];
    const netEntries = (netState && Array.isArray(netState.entries))
      ? netState.entries.filter((e) => e && e.id > (job.netStartSeq || 0))
      : [];
    const relevantNet = netEntries.filter((e) => {
      const u = (e.url || '').toLowerCase();
      const patMatch = apiPats.length ? apiPats.some((p) => u.includes(p)) : false;
      return e.method === 'POST' || e.isStream || patMatch;
    });
    const poolNet = relevantNet.filter((e) => e.method === 'POST' || e.isStream);
    const activePostStream = poolNet.some((e) => (e.method === 'POST' || (e.isStream && !isAsyncAgent)) && !e.done && (now - (e.updatedAt || e.startedAt || 0)) < (e.isStream ? 45000 : 12000));
    const activePushStream = !isAsyncAgent && Boolean(netState && ((netState.wsLastAt > (job.netStartAt || 0) && now - netState.wsLastAt < 4000) || (netState.esLastAt > (job.netStartAt || 0) && now - netState.esLastAt < 4000)));
    const netGenerating = activePostStream || activePushStream;
    if (poolNet.some((e) => e.isStream)) job.sawStream = true;

    let candidateText = '';
    if (!stillUnsent) {
      const confirmedNewTurn = Boolean(userTurnBox);
      if (confirmedNewTurn) {
        let hasFreshDom = false;
        const afterDom = cleanChrome(readAfterTurn(userTurnBox, null, (el) => {
          if (!hasFreshDom && !isBaselineNode(el) && (el.textContent || '').trim()) hasFreshDom = true;
        }));
        if (afterDom && (hasFreshDom || !isOldBaselineText(afterDom))) candidateText = afterDom;
      }

      if (!candidateText && (confirmedNewTurn || hasNewUserTurn || allNodes.length > (job.baselineCount || 0))) {
        const assistantNodes = findAll(searchRoot, assistantSelector, assistantMarkSel)
          .filter((el) => !isExcluded(el) && !isMessageWrapper(el) && isVisibleEl(el, 20, 12));
        const collected = [];
        for (const node of assistantNodes) {
          if (userTurnBox && (isBeforeTurn(userTurnBox, node) || node.contains(userTurnBox))) continue;
          if (job.baselineEls && job.baselineEls.has(node)) continue;
          if (!userTurnBox && lastBaselineEl && !comesAfter(lastBaselineEl, node)) continue;
          if (assistantNodes.some((other) => other !== node && other.contains(node))) continue;
          const t = cleanChrome(readPageText(node, innerChromeSel));
          if (!t || isSameAsPrompt(t)) continue;
          if (isOldBaselineText(t) && (isBaselineNode(node) || !confirmedNewTurn)) continue;
          collected.push(t);
        }
        if (collected.length > 0) {
          candidateText = userTurnBox ? collected.join('\n\n') : collected[collected.length - 1];
        }
      }

      if (!candidateText && !userTurnBox && (hasNewUserTurn || allNodes.length > (job.baselineCount || 0))) {
        for (let i = allNodes.length - 1; i >= 0; i--) {
          const el = allNodes[i];
          if (isBaselineNode(el) || (lastBaselineEl && !comesAfter(lastBaselineEl, el))) continue;
          try { if (el.closest(userSelector)) continue; } catch (_) {}
          if (matchesPrompt(getNodeText(el))) continue;
          const t = cleanChrome(readPageText(el, innerChromeSel));
          if (!t || isSameAsPrompt(t) || isOldBaselineText(t)) continue;
          candidateText = t;
          break;
        }
      }

      if (!candidateText && !confirmedNewTurn && hasNewMarker) {
        const all = readPageText(searchRoot, outerChromeSel, (el) => el === composerBar);
        const at = all.lastIndexOf(endMarker);
        const after = at >= 0 ? cleanChrome(all.slice(at + endMarker.length)) : '';
        if (after && !isOldBaselineText(after)) candidateText = after;
      }

      if (!candidateText) {
        for (let i = poolNet.length - 1; i >= 0; i--) {
          const nt = cleanChrome((poolNet[i].text || '').trim());
          if (nt && !isSameAsPrompt(nt) && !isOldBaselineText(nt)) {
            candidateText = nt;
            break;
          }
        }
        if (!candidateText && netState && netState.esLastAt > (job.netStartAt || 0) && netState.esText) {
          const est = cleanChrome(netState.esText);
          if (est && !isSameAsPrompt(est) && !isOldBaselineText(est)) candidateText = est;
        }
      }
    }

    const cleanupJob = () => {
      if (job && job.observer) {
        try { job.observer.disconnect(); } catch (_) {}
      }
      delete window.__maamGroupJobs[jobId];
    };

    const recentDomMut = Boolean(job.lastDomMutAt && (now - job.lastDomMutAt) < (isAsyncAgent ? 2500 : 1200));
    // A one-line answer can look like a status ("Reading books"). When nothing
    // moves any more it is the answer, not a status.
    if (!candidateText && progressText && !/(?:\.{3}|…)$/.test(progressText)) {
      if (job.progressText !== progressText) { job.progressText = progressText; job.progressSince = now; }
      if (!domGenerating && !netGenerating && !recentDomMut && now - job.progressSince >= (job.sawStop || job.sawStream ? 3000 : 9000)) {
        candidateText = progressText;
        statusBusy = false;
        progressText = '';
      }
    }
    if (statusBusy) {
      domGenerating = true;
    }
    const isGenerating = domGenerating || netGenerating;

    if (candidateText && candidateText !== job.lastText) {
      job.lastText = candidateText;
      job.lastChangedAt = now;
    }

    const stableMs = now - (job.lastChangedAt || job.startedAt);
    const elapsedMs = now - job.startedAt;
    const effectiveGenerating = isGenerating || recentDomMut;

    if (job.lastText) {
      const trimmedLines = job.lastText.trim().split('\n').map((l) => l.trim()).filter(Boolean);
      const lastLine = trimmedLines.length ? trimmedLines[trimmedLines.length - 1] : '';
      const looksIncomplete =
        (job.lastText.length < 24 && !/[.!?\u0964]$/.test(job.lastText))
        || /(?:[:\-\u2014\u2022]|^(?:#{1,6}\s+|\d+[.,]\s*)[^\n.!?]{1,28})$/.test(lastLine);
      // Without a stop button or a visible data stream, only silence tells that the answer is complete.
      const knowsEnd = job.sawStop || job.sawStream;
      const neededStableMs = isAsyncAgent
        ? (looksIncomplete ? 9000 : (job.lastText.length < 40 ? 6000 : 4500))
        : knowsEnd
          ? (looksIncomplete ? 3000 : 1500)
          : (looksIncomplete ? 6500 : 5000);
      const quietFallbackMs = Math.max(neededStableMs + 1500, isAsyncAgent ? 7500 : 4200);
      const noDomFallbackMs = Math.max(neededStableMs + 2000, isAsyncAgent ? 9000 : 4800);
      const hardStableCapMs = isAsyncAgent ? 30000 : 45000;
      if (
        (!effectiveGenerating && stableMs >= neededStableMs)
        || (!isGenerating && stableMs >= quietFallbackMs)
        || (isAsyncAgent && !domGenerating && !recentDomMut && stableMs >= noDomFallbackMs)
        || stableMs >= hardStableCapMs
      ) {
        const extractMediaAfterUserTurn = () => {
          const refEl = userTurnBox || lastBaselineEl;
          const root = searchRoot || document.body;
          const items = [];
          const seen = new Set();
          const isAfterRef = (el) => {
            if (!refEl || !refEl.isConnected) return !isBaselineNode(el);
            if (el === refEl || refEl.contains(el) || el.contains(refEl)) return false;
            return Boolean(refEl.compareDocumentPosition(el) & 4);
          };
          const skipMediaEl = (el) => {
            if (!el || !el.isConnected) return true;
            if (composerBar && composerBar.contains(el)) return true;
            if (el.closest && el.closest('nav, aside, header, footer')) return true;
            return false;
          };
          const extMediaRe = /\.(png|jpe?g|webp|gif|bmp|svg|avif|mp4|webm|mov|m4v|mp3|wav|ogg|m4a|txt|md|markdown|pdf|docx?|xlsx?|pptx?|csv|tsv|json|xml|ya?ml|log|html?|py|rs|tsx?|jsx?|sql|sh|zip|tar|gz|7z|rar)(?:[?#]|$)/i;
          const docExtRe = /\.(txt|md|markdown|pdf|docx?|xlsx?|pptx?|csv|tsv|json|xml|ya?ml|log|html?|py|rs|tsx?|jsx?|sql|sh)$/i;
          const imgExtRe = /\.(png|jpe?g|webp|gif|bmp|svg|avif)(?:[?#]|$)/i;
          const vidExtRe = /\.(mp4|webm|mov|m4v)(?:[?#]|$)/i;
          const audExtRe = /\.(mp3|wav|ogg|m4a)(?:[?#]|$)/i;
          const pushItem = (kind, url, mimeType, name) => {
            if (!url || seen.has(url) || items.length >= 12) return;
            if (!/^(?:https?:|data:|blob:)/i.test(url)) return;
            seen.add(url);
            items.push({ kind, url, mimeType: mimeType || null, name: name || null });
          };
          try {
            for (const img of root.querySelectorAll('img')) {
              if (skipMediaEl(img) || !isAfterRef(img)) continue;
              const r = img.getBoundingClientRect();
              if (r.width < 64 && r.height < 64) continue;
              const alt = (img.getAttribute('alt') || '').trim();
              if (/\b(?:avatar|logo|icon|profile picture)\b/i.test(alt)) continue;
              let src = (img.currentSrc || img.src || '').trim();
              if (!src) continue;
              if (src.startsWith('blob:') && img.complete && img.naturalWidth > 0 && img.naturalHeight > 0) {
                try {
                  const maxSide = 1600;
                  const scale = Math.min(1, maxSide / Math.max(img.naturalWidth, img.naturalHeight));
                  const w = Math.max(1, Math.round(img.naturalWidth * scale));
                  const h = Math.max(1, Math.round(img.naturalHeight * scale));
                  const c = document.createElement('canvas');
                  c.width = w;
                  c.height = h;
                  const ctx = c.getContext('2d');
                  if (ctx) {
                    ctx.drawImage(img, 0, 0, w, h);
                    src = (w * h > 800000) ? c.toDataURL('image/jpeg', 0.92) : c.toDataURL('image/png');
                  }
                } catch (_) {}
              }
              if (src.startsWith('blob:')) continue;
              pushItem('image', src, null, alt || null);
            }
            for (const vid of root.querySelectorAll('video')) {
              if (skipMediaEl(vid) || !isAfterRef(vid)) continue;
              const srcEl = vid.querySelector('source');
              const src = (vid.currentSrc || vid.src || (srcEl && srcEl.src) || '').trim();
              if (!src || src.startsWith('blob:')) continue;
              pushItem('video', src, (srcEl && srcEl.getAttribute('type')) || 'video/mp4', null);
            }
            for (const aud of root.querySelectorAll('audio')) {
              if (skipMediaEl(aud) || !isAfterRef(aud)) continue;
              const srcEl = aud.querySelector('source');
              const src = (aud.currentSrc || aud.src || (srcEl && srcEl.src) || '').trim();
              if (!src || src.startsWith('blob:')) continue;
              pushItem('audio', src, (srcEl && srcEl.getAttribute('type')) || 'audio/mpeg', null);
            }
            for (const a of root.querySelectorAll('a[href]')) {
              if (skipMediaEl(a) || !isAfterRef(a)) continue;
              const href = (a.href || '').trim();
              if (!href || href.startsWith('blob:') || !/^https?:/i.test(href)) continue;
              const dlName = (a.getAttribute('download') || '').trim();
              const linkTxt = (a.innerText || '').trim();
              const label = dlName || linkTxt || '';
              const isDlUrl = /\/download|attachment|download=1|download=true/i.test(href);
              if (!dlName && !extMediaRe.test(href) && !extMediaRe.test(label) && !isDlUrl) continue;
              const probe = (href + ' ' + label).toLowerCase();
              const kind = vidExtRe.test(probe)
                ? 'video'
                : audExtRe.test(probe)
                  ? 'audio'
                  : imgExtRe.test(probe)
                    ? 'image'
                    : docExtRe.test(probe)
                      ? 'document'
                      : 'file';
              pushItem(kind, href, null, label ? label.slice(0, 120) : null);
            }
          } catch (_) {}
          return items;
        };
        const media = extractMediaAfterUserTurn();
        cleanupJob();
        return JSON.stringify({ state: 'done', text: job.lastText, media });
      }
      return JSON.stringify({ state: 'streaming', text: job.lastText, transient: false, busy: isGenerating });
    }

    const okPost = [...relevantNet].reverse().find((e) => e.method === 'POST' && e.status >= 200 && e.status < 300);
    const fatalChatNet = [...relevantNet].reverse().find((e) => e.status === 401 || e.status === 403 || e.status === 429 || (e.method === 'POST' && e.status >= 400));
    if (!isGenerating && !okPost && fatalChatNet && (now - (fatalChatNet.updatedAt || fatalChatNet.startedAt)) >= 2500) {
      cleanupJob();
      const msg = (fatalChatNet.status === 401 || fatalChatNet.status === 403)
        ? 'The site refused this account. Open it and check that you are signed in, then tap Retry.'
        : fatalChatNet.status === 429
          ? 'This account has reached its message limit. Wait a little, then tap Retry.'
          : 'The site could not answer right now. Wait a little, then tap Retry.';
      return JSON.stringify({ state: 'error', text: '', error: msg, refused: true });
    }

    if (isAgentPage && /\bSending\b/i.test(progressText) && elapsedMs >= 15000) {
      cleanupJob();
      return JSON.stringify({ state: 'stalled_retry', text: '' });
    }

    const bodyHead = ((document.body && document.body.innerText) || '').slice(0, 900);
    const isWarmingUp = /\b(?:Warming up|Connecting|Reconnecting|Starting)\b/i.test(bodyHead);
    const detectDisabledSendBtn = () => {
      if (!activeComposer) return false;
      const scopes = [];
      const form = activeComposer.closest && activeComposer.closest('form');
      if (form) scopes.push(form);
      if (composerBar && !scopes.includes(composerBar)) scopes.push(composerBar);
      const isDisabledSend = (b) => {
        if (!b.disabled && b.getAttribute('aria-disabled') !== 'true') return false;
        const label = ((b.getAttribute('aria-label') || '') + ' ' + (b.getAttribute('title') || '') + ' ' + (b.getAttribute('data-testid') || '') + ' ' + (b.innerText || '')).trim().toLowerCase();
        if (/\b(?:stop|attach|upload|voice|mic|microphone|record|menu|dictat|model)/.test(label)) return false;
        return b.getAttribute('type') === 'submit' || /\b(?:send|submit)\b|পাঠান|প্রেরণ/.test(label);
      };
      return scopes.some((scope) => Array.from(scope.querySelectorAll('button, [role="button"]')).some(isDisabledSend));
    };
    const hasDisabledSendBtn = stillUnsent && detectDisabledSendBtn();

    const quietForMs = now - Math.max(job.lastDomMutAt || 0, job.startedAt);
    const timedOut = stillUnsent
      ? (elapsedMs >= ((isWarmingUp || hasDisabledSendBtn) ? 55000 : (isAsyncAgent ? 35000 : 20000)))
      : isAsyncAgent
        ? (elapsedMs >= 95000 && !domGenerating)
        : (!isGenerating && elapsedMs >= 65000 && quietForMs >= 15000);
    if (timedOut) {
      cleanupJob();
      const msg = stillUnsent || (!sentIntoDom && !relevantNet.some((e) => e.method === 'POST'))
        ? 'The message could not be sent from this account. Open the account to check it, then tap Retry.'
        : 'The message was sent, but no answer arrived in time. Open the account to check it, then tap Retry.';
      return JSON.stringify({ state: 'error', text: '', error: msg });
    }

    return JSON.stringify({ state: 'streaming', text: progressText, transient: Boolean(progressText), busy: isGenerating || recentDomMut });
  } catch (err) {
    return JSON.stringify({ state: 'error', text: '', error: String(err) });
  }
})()"#)
    .replace("__ADAPTER__", &adapter_json)
    .replace("__JOB_ID__", &job_json)
}

#[cfg(any(desktop, target_os = "android"))]
pub(super) fn build_webview_interaction_js(
  kind: &str,
  decision: &str,
  input_text: Option<&str>,
) -> String {
  let kind_json = serde_json::to_string(kind).unwrap_or_else(|_| "\"\"".to_string());
  let decision_json = serde_json::to_string(decision).unwrap_or_else(|_| "\"\"".to_string());
  let input_json = serde_json::to_string(input_text.unwrap_or("")).unwrap_or_else(|_| "\"\"".to_string());
  r#"(() => {
  try {
    const kind = __KIND__;
    const decision = __DECISION__;
    const inputText = __INPUT__;
    const isVisibleEl = (el) => {
      if (!el || !el.isConnected) return false;
      const r = el.getBoundingClientRect();
      return r.width >= 16 && r.height >= 12;
    };
    if (kind === 'webview_input') {
      const secretRe = /\b(?:password|passphrase|passcode|sudo|otp|2fa|pin|token|verification code)\b/i;
      const inputs = Array.from(document.querySelectorAll('input')).filter((inp) => {
        if (inp.disabled || inp.readOnly || !isVisibleEl(inp)) return false;
        if (inp.closest && inp.closest('nav, aside, header')) return false;
        const t = (inp.type || 'text').toLowerCase();
        if (t === 'password') return true;
        if (!['text','number','tel'].includes(t)) return false;
        const ph = (inp.getAttribute('placeholder') || inp.getAttribute('aria-label') || inp.getAttribute('name') || '');
        const box = (inp.closest('[role="dialog"], form, [class*="modal" i], [class*="dialog" i], [class*="prompt" i]') || inp.parentElement);
        return secretRe.test(ph) || secretRe.test((box && box.innerText) || '');
      });
      const target = inputs[0];
      if (!target) return JSON.stringify({ ok: false, reason: 'input_not_found' });
      const setter = Object.getOwnPropertyDescriptor(window.HTMLInputElement.prototype, 'value')?.set;
      if (setter) setter.call(target, inputText);
      else target.value = inputText;
      target.dispatchEvent(new Event('input', { bubbles: true }));
      target.dispatchEvent(new Event('change', { bubbles: true }));
      const container = (target.closest('[role="dialog"], [role="alertdialog"], form, [class*="modal" i], [class*="dialog" i], [class*="card" i]') || target.parentElement);
      const btns = container ? Array.from(container.querySelectorAll('button, [role="button"], input[type="submit"]')).filter(isVisibleEl) : [];
      const submitBtn = btns.find((b) => {
        const lbl = ((b.innerText || b.value || b.getAttribute('aria-label') || '') + '').trim();
        return /^(?:done|send|allow|submit|confirm|continue|ok|verify|enter)$/i.test(lbl) || b.type === 'submit';
      }) || btns[btns.length - 1];
      if (submitBtn) {
        submitBtn.click();
      } else if (target.form && typeof target.form.requestSubmit === 'function') {
        target.form.requestSubmit();
      } else {
        target.dispatchEvent(new KeyboardEvent('keydown', { key: 'Enter', code: 'Enter', keyCode: 13, bubbles: true }));
        target.dispatchEvent(new KeyboardEvent('keyup', { key: 'Enter', code: 'Enter', keyCode: 13, bubbles: true }));
      }
      return JSON.stringify({ ok: true });
    }
    const wantLabel = decision.startsWith('click:') ? decision.slice(6).trim() : decision;
    const isDeny = /deny|reject|cancel|Deny|Cancel/i.test(wantLabel);
    const allowRe = /^(?:allow|allow once|always allow|approve|authorize|confirm|continue)$/i;
    const denyRe = /^(?:deny|cancel|reject|decline)$/i;
    const containers = document.querySelectorAll('[role="dialog"], [role="alertdialog"], [aria-modal="true"], dialog, [class*="permission" i], [class*="approval" i], [class*="authorize" i], [class*="consent" i]');
    const candidates = [];
    for (const box of containers) {
      if (!isVisibleEl(box)) continue;
      for (const b of box.querySelectorAll('button, [role="button"]')) {
        if (isVisibleEl(b) && !b.disabled) candidates.push(b);
      }
    }
    const exact = candidates.find((b) => ((b.innerText || b.getAttribute('aria-label') || '') + '').trim() === wantLabel);
    const fallback = candidates.find((b) => (isDeny ? denyRe : allowRe).test(((b.innerText || b.getAttribute('aria-label') || '') + '').trim()));
    const btn = exact || fallback;
    if (!btn) return JSON.stringify({ ok: false, reason: 'button_not_found' });
    btn.click();
    return JSON.stringify({ ok: true });
  } catch (err) {
    return JSON.stringify({ ok: false, error: String(err) });
  }
})()"#
    .replace("__KIND__", &kind_json)
    .replace("__DECISION__", &decision_json)
    .replace("__INPUT__", &input_json)
}

#[cfg(any(desktop, target_os = "android"))]
pub(super) fn build_group_sync_latest_js(
  adapter: &SiteAdapterConfig,
  raw_user_content: &str,
  match_original: bool,
) -> String {
  let adapter_json = serde_json::to_string(adapter).unwrap_or_else(|_| "{}".to_string());
  let query_json = serde_json::to_string(raw_user_content).unwrap_or_else(|_| "\"\"".to_string());
  with_group_page_tools(r#"(() => {
  try {
    const adapter = __ADAPTER__;
    const question = __QUERY__;
    const matchOriginal = __MATCH_ORIGINAL__;
    const endMarker = __END_MARKER__;
__PAGE_TOOLS__

    const activeComposer = resolveActiveComposer();
    const chatCol = resolveChatColumn(activeComposer);
    const composerBar = resolveComposerBar(activeComposer, chatCol);
    const colRect = chatCol !== document.body ? chatCol.getBoundingClientRect() : null;
    const searchRoot = resolveSearchRoot(chatCol);
__CLEAN_REPLY__
__TURN_TOOLS__

    const questionSig = signature(question);
    const longestLine = (question || '').split('\n').map(signature).sort((a, b) => b.length - a.length)[0] || '';
    const needleSig = longestLine.slice(0, 48);
    const holdsQuestion = (t) => {
      const s = signature(t);
      if (!questionSig) return Boolean(normWs(question)) && normWs(t).includes(normWs(question));
      if (matchOriginal) return s.includes(questionSig) && s.length <= questionSig.length + 24;
      return s.includes(questionSig) || (needleSig.length >= 12 && s.includes(needleSig));
    };

    // Places that show a message of ours: marked as such by the page, or holding our words.
    const userNodes = findAll(searchRoot, userSelector, userSelector).filter((el) => !isExcluded(el) && isVisibleEl(el, 1, 1));
    const hits = userNodes.filter((el) => holdsQuestion(el.innerText || el.textContent || ''));
    const marked = [];
    try {
      const walker = document.createTreeWalker(searchRoot, 4);
      let tNode;
      while ((tNode = walker.nextNode())) {
        const p = tNode.parentElement;
        const v = tNode.nodeValue || '';
        if (!p || !v.trim() || p.closest('script, style, noscript, template') || isExcluded(p) || isAssistantNode(p)) continue;
        const s = signature(v);
        if (normWs(v).includes(endMarker)) marked.push(p);
        if (s ? ((needleSig && s.includes(needleSig)) || (s.length >= 4 && questionSig.includes(s))) : holdsQuestion(v)) hits.push(p);
      }
    } catch (_) {}
    const hasMark = (t) => normWs(t).includes(endMarker);
    let matches = userNodes.filter((el) => holdsQuestion(el.innerText || el.textContent || ''));
    matches = matches.filter((el) => !matches.some((other) => other !== el && el.contains(other)));
    // An answer can repeat the question, so a message that also carries our closing line comes first.
    if (!matches.length && marked.length) matches = findHolders(hits, (t) => holdsQuestion(t) && hasMark(t));
    if (!matches.length) matches = findHolders(hits, holdsQuestion);
    if (matches.length === 0 || (matchOriginal && matches.length !== 1)) {
      return JSON.stringify({ ok: false, text: '', error: "The question was not found on the account's page. Open the account to check it, or tap Retry." });
    }
    const turn = wholeTurn(matches[matches.length - 1]);
    const turns = userNodes.concat(marked).sort(inPageOrder);
    const nextTurn = turns.find((el) => comesAfter(turn, el)) || null;
    const stopSelectors = (adapter.stopButtonSelectors || []).filter(Boolean).join(',');
    if (!nextTurn && stopSelectors) {
      let stops = [];
      try { stops = Array.from(chatCol.querySelectorAll(stopSelectors)); } catch (_) {}
      if (stops.some((el) => isVisibleEl(el, 16, 16))) {
        return JSON.stringify({ ok: false, text: '', error: 'This account is still writing its answer. Sync again in a moment.' });
      }
    }

    const text = cleanChrome(readAfterTurn(turn, nextTurn)) || (/(?:\.{3}|…)$/.test(progressText) ? '' : progressText);
    return JSON.stringify({
      ok: Boolean(text),
      text,
      error: text ? '' : "No finished answer was found on the account's page yet.",
    });
  } catch (err) {
    return JSON.stringify({ ok: false, text: '', error: String(err) });
  }
})()"#)
    .replace("__ADAPTER__", &adapter_json)
    .replace("__QUERY__", &query_json)
    .replace("__MATCH_ORIGINAL__", if match_original { "true" } else { "false" })
}

#[cfg(test)]
mod tests {
  use super::*;

  /// One wrong character makes a page script do nothing at all, without any message.
  #[test]
  fn group_page_scripts_are_valid_javascript() {
    if std::process::Command::new("node").arg("--version").output().is_err() {
      eprintln!("skipped: node is not installed");
      return;
    }
    let dir = std::env::temp_dir().join(format!("maam-page-scripts-{}", uuid::Uuid::new_v4()));
    std::fs::create_dir_all(&dir).unwrap();
    for adapter in crate::site_adapters::builtin_site_adapters() {
      let question = "It's \"quoted\" `${x}` </script>\nnew line";
      for (name, script) in [
        ("new_chat", build_new_chat_click_js(&adapter)),
        ("piece", build_group_file_piece_js(0, b"abc")),
        ("attach", build_group_attach_files_js(&adapter, &[(0, "it's.png", "image/png")])),
        ("attached", GROUP_FILES_ATTACHED_JS.to_string()),
        ("send", build_group_send_js(&adapter, "job-1", question)),
        ("poll", build_group_poll_js(&adapter, "job-1")),
        ("interaction", build_webview_interaction_js("webview_click", "Continue", Some(question))),
        ("sync", build_group_sync_latest_js(&adapter, question, true)),
      ] {
        let file = dir.join(format!("{}-{name}.js", adapter.id));
        std::fs::write(&file, script).unwrap();
        let out = std::process::Command::new("node").arg("--check").arg(&file).output().unwrap();
        assert!(out.status.success(), "{}: {}", file.display(), String::from_utf8_lossy(&out.stderr));
      }
    }
    let _ = std::fs::remove_dir_all(&dir);
  }
}
