/// Sequoia Browser — Ultra-fast minimalist matte-dark UI rendered on transparent GPU-composited
/// DWM overlay windows for 100% razor-sharp anti-aliased curves, soft shadows, and zero jagged edges.

pub const SIDEBAR_HTML: &str = r####"<!DOCTYPE html>
<html lang="en" data-side="left" data-motion="full" data-open="true">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<style>
  :root {
    --bg: #0c0e13;
    --surface: #151821;
    --hover: #1e2330;
    --active: #252b3b;
    --border: rgba(255, 255, 255, 0.08);
    --text: #f3f5fa;
    --text-2: #8c95ab;
    --text-3: #636b80;
    --accent: #e5e9f2;
    --ease: cubic-bezier(0.22, 1, 0.36, 1);
  }
  * { box-sizing: border-box; margin: 0; padding: 0; user-select: none; }
  @font-face { font-family: "Sequoia Emoji"; src: local("Segoe UI Emoji"); size-adjust: 120%; }
  html, body {
    width: 100%; height: 100%; overflow: hidden;
    background: transparent !important; color: var(--text);
    font-family: "SF Pro Display", "SF Pro Text", "SF Pro Rounded", "Sequoia Emoji", "Segoe UI Emoji", -apple-system, BlinkMacSystemFont, system-ui, sans-serif;
    font-size: 12.8px; -webkit-font-smoothing: antialiased;
  }
  html[data-motion="reduced"] * { transition-duration: 0.01ms !important; animation: none !important; }

  .sidebar {
    position: relative; width: 100%; height: 100%;
    display: flex; flex-direction: column;
    padding: 8px 10px 10px 10px;
    background: var(--bg);
    border-right: 1px solid var(--border);
    transform: translateX(-100%);
    opacity: 0;
    will-change: transform, opacity;
    transition: transform 200ms cubic-bezier(0.16, 1, 0.3, 1), opacity 150ms ease;
  }
  html[data-side="right"] .sidebar {
    border-right: 0; border-left: 1px solid var(--border);
    transform: translateX(100%);
  }
  html[data-open="true"] .sidebar { transform: translateX(0); opacity: 1; }

  .top-grab {
    display: flex; align-items: center; justify-content: center;
    height: 16px; flex-shrink: 0; cursor: grab; margin-bottom: 2px;
  }
  .top-grab:active { cursor: grabbing; }
  .top-grab-bar {
    width: 34px; height: 4px; border-radius: 999px;
    background: rgba(255, 255, 255, 0.16);
    transition: background 140ms var(--ease), width 140ms var(--ease);
  }
  .top-grab:hover .top-grab-bar { background: rgba(255, 255, 255, 0.34); width: 42px; }

  .ws-row {
    display: flex; align-items: center; justify-content: space-between;
    padding: 4px 6px 8px 6px;
    font-size: 12px; color: var(--text); font-weight: 600;
    letter-spacing: -0.01em; flex-shrink: 0; cursor: grab;
  }
  .ws-row:active { cursor: grabbing; }
  .ws-brand { display: flex; align-items: center; gap: 7px; }
  .divider-row { display: flex; align-items: center; gap: 8px; padding: 0 3px; margin-bottom: 10px; flex-shrink: 0; }
  .divider-line { flex: 1; height: 1px; background: var(--border); }
  .clear-btn {
    border: 0; background: transparent; color: var(--text-3);
    font-size: 10.6px; font-weight: 550; cursor: pointer; padding: 2px 7px; border-radius: 6px;
    transition: background 140ms var(--ease), color 140ms var(--ease);
  }
  .clear-btn:hover { color: var(--text); background: var(--hover); }

  .tabs-wrap {
    flex: 1; min-height: 40px; overflow-y: auto; overflow-x: hidden;
    display: flex; flex-direction: column; gap: 3px; scrollbar-width: none;
  }
  .tabs-wrap::-webkit-scrollbar { display: none; }

  .tab {
    position: relative; width: 100%; height: 35px; flex-shrink: 0;
    border: 1px solid transparent; border-radius: 9px; padding: 0 28px 0 10px;
    background: transparent; color: var(--text-2);
    display: flex; align-items: center; gap: 9px;
    font-size: 12.4px; font-weight: 450; text-align: left; cursor: pointer;
    transition: background 120ms var(--ease), color 120ms var(--ease), border-color 120ms var(--ease), transform 140ms var(--ease), opacity 120ms ease;
    will-change: transform;
  }
  .tab.dragging { opacity: 0.42; }
  .tab.drop-before { box-shadow: inset 0 2px 0 var(--accent); }
  .tab.drop-after { box-shadow: inset 0 -2px 0 var(--accent); }
  .tab:hover { background: var(--surface); color: var(--text); transform: translateX(2px); }
  .tab:active { transform: scale(0.975); }
  .tab.active { background: var(--active); border-color: var(--border); color: #fff; font-weight: 550; transform: translateX(0); }
  .tab.active::before {
    content: ""; position: absolute; left: 3px; top: 8px; bottom: 8px; width: 2.5px;
    border-radius: 99px; background: var(--accent); opacity: 0.9;
  }
  .tab-dot { width: 17px; height: 17px; border-radius: 4px; flex-shrink: 0; display: grid; place-items: center; font-size: 9.5px; font-weight: 700; color: var(--text); overflow: hidden; }
  .tab-dot img { width: 15px; height: 15px; object-fit: contain; border-radius: 3.5px; display: block; }
  .tab-dot.loading { border: 1.7px solid rgba(255,255,255,0.2); border-top-color: #fff; border-radius: 50%; animation: spin 0.7s linear infinite; }
  .tab-title { flex: 1; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .tab-close {
    position: absolute; right: 7px; top: 50%; transform: translateY(-50%);
    width: 18px; height: 18px; border-radius: 5px; display: grid; place-items: center;
    color: var(--text-2); opacity: 0; transition: opacity 130ms var(--ease), background 130ms var(--ease);
  }
  .tab:hover .tab-close, .tab.active .tab-close { opacity: 0.75; }
  .tab-close:hover { opacity: 1; background: rgba(255,255,255,0.14); color: #fff; }

  .new-tab-row {
    width: 100%; height: 35px; flex-shrink: 0; margin-top: 2px; border: 0; border-radius: 9px;
    padding: 0 10px; background: transparent; color: var(--text-2);
    display: flex; align-items: center; gap: 9px; font-size: 12.4px; cursor: pointer;
    transition: background 140ms var(--ease), color 140ms var(--ease);
  }
  .new-tab-row:hover { background: var(--surface); color: #fff; }

  .footer { height: 30px; flex-shrink: 0; margin-top: 6px; display: flex; align-items: center; justify-content: space-between; padding: 0 2px; }
  .foot-btn {
    width: 28px; height: 28px; border: 0; border-radius: 7px; background: transparent;
    color: var(--text-2); display: grid; place-items: center; cursor: pointer;
    transition: background 140ms var(--ease), color 140ms var(--ease), transform 140ms var(--ease);
  }
  .foot-btn:hover { background: var(--hover); color: #fff; }
  .foot-btn:active { transform: scale(0.92); }
  .foot-btn.pinned { color: var(--accent); }
  .foot-btn svg { width: 15px; height: 15px; }

  .resize-handle { position: fixed; top: 0; right: 0; width: 6px; height: 100%; cursor: col-resize; z-index: 20; }
  html[data-side="right"] .resize-handle { right: auto; left: 0; }
  .resize-handle::after { content: ""; position: absolute; top: 0; right: 0; width: 2px; height: 100%; background: transparent; transition: background 150ms var(--ease); }
  html[data-side="right"] .resize-handle::after { right: auto; left: 0; }
  .resize-handle:hover::after, .resize-handle.dragging::after { background: rgba(255, 255, 255, 0.36); }
  @keyframes spin { to { transform: rotate(360deg); } }
</style>
</head>
<body>
<div class="sidebar">
  <div class="top-grab" id="drag-top" title="Drag to move window"><div class="top-grab-bar"></div></div>
  <div class="ws-row" id="drag-ws" title="Drag to move window"><div class="ws-brand"><span>Sequoia</span></div></div>
  <div class="divider-row"><div class="divider-line"></div><button class="clear-btn" id="clear-tabs-btn" title="Close other tabs">Clear</button></div>
  <div class="tabs-wrap" id="tabs-wrap"></div>
  <div class="footer" id="drag-foot">
    <button class="foot-btn" id="collapse-btn" title="Hide Sidebar (Ctrl+\)" data-nodrag="1">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="M9 4v16"/></svg>
    </button>
    <button class="foot-btn" id="foot-new-tab" title="New Tab (Ctrl+T)" data-nodrag="1">
      <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg>
    </button>
  </div>
  <div class="resize-handle" id="resize-handle" title="Drag to resize sidebar"></div>
</div>
<script>
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  const tabsWrap = document.getElementById('tabs-wrap');
  const collapseBtn = document.getElementById('collapse-btn');
  const resizeHandle = document.getElementById('resize-handle');
  let state = null, lastTabsSig = '', isResizing = false, startScreenX = 0, startWidth = 240;

  resizeHandle.addEventListener('pointerdown', (e) => {
    if (e.button !== 0) return; e.preventDefault();
    isResizing = true; startScreenX = e.screenX; startWidth = window.innerWidth;
    resizeHandle.classList.add('dragging'); resizeHandle.setPointerCapture(e.pointerId);
  });
  resizeHandle.addEventListener('pointermove', (e) => {
    if (!isResizing) return;
    const isRight = document.documentElement.dataset.side === 'right';
    const delta = isRight ? (startScreenX - e.screenX) : (e.screenX - startScreenX);
    send({ type: 'sidebar_resize', width: Math.max(180, Math.min(420, Math.round(startWidth + delta))) });
  });
  function stopResize(e) {
    if (!isResizing) return; isResizing = false; resizeHandle.classList.remove('dragging');
    try { resizeHandle.releasePointerCapture(e.pointerId); } catch (_) {}
    send({ type: 'sidebar_resize_end' });
  }
  resizeHandle.addEventListener('pointerup', stopResize);
  resizeHandle.addEventListener('pointercancel', stopResize);

  for (const el of [document.getElementById('drag-top'), document.getElementById('drag-ws')]) {
    el.addEventListener('mousedown', (e) => { if (e.button === 0 && !e.target.closest('[data-nodrag], button, .tab, .new-tab-row')) send({ type: 'window_drag' }); });
    el.addEventListener('dblclick', (e) => { if (!e.target.closest('[data-nodrag], button, .tab, .new-tab-row')) send({ type: 'window_toggle_maximize' }); });
  }
  document.getElementById('clear-tabs-btn').addEventListener('click', () => send({ type: 'clear_other_tabs' }));
  document.getElementById('collapse-btn').addEventListener('click', () => send({ type: 'toggle_sidebar' }));
  document.getElementById('foot-new-tab').addEventListener('click', () => send({ type: 'new_tab' }));

  function iconForTab(tab) {
    const u = (tab.url || '').toLowerCase();
    if (u.includes('extensions') || u.includes('sequoia://extensions')) {
      return '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="rgba(255,255,255,0.75)" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z"/></svg>';
    }
    if (u.includes('/welcome')) {
      return '<svg width="14" height="14" viewBox="0 0 24 24" fill="var(--accent)"><path d="M12 2L6.5 10h2.8L5 16h5.5v5h3v-5H19l-4.3-6h2.8L12 2z"/></svg>';
    }
    if (!tab.host || tab.host === 'rustbrowser.localhost') {
      return '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="rgba(255,255,255,0.55)" stroke-width="1.8" stroke-linejoin="round"><path d="M22 19a2 2 0 0 1-2 2H4a2 2 0 0 1-2-2V5a2 2 0 0 1 2-2h5l2 3h9a2 2 0 0 1 2 2z"/></svg>';
    }
    const cleanHost = tab.host.replace(/^www\./, '');
    const letter = cleanHost.charAt(0).toUpperCase();
    const safeHost = encodeURIComponent(cleanHost);
    return `<img loading="lazy" decoding="async" src="https://www.google.com/s2/favicons?domain=${safeHost}&sz=64" alt="${letter}" referrerpolicy="no-referrer" onerror="this.replaceWith(document.createTextNode('${letter}'))" />`;
  }
  let draggedTabId = null;
  function clearDropHints() {
    tabsWrap.querySelectorAll('.tab').forEach(el => el.classList.remove('drop-before', 'drop-after', 'dragging'));
  }
  function renderTabs(tabs, activeId) {
    const sig = tabs.map(t => `${t.id}:${t.title}:${t.host}:${t.is_loading ? 1 : 0}`).join('|') + '#' + activeId;
    if (sig === lastTabsSig) return; lastTabsSig = sig; tabsWrap.innerHTML = '';
    for (const tab of tabs) {
      const btn = document.createElement('button'); btn.type = 'button';
      btn.className = 'tab' + (tab.id === activeId ? ' active' : '');
      btn.title = tab.title || tab.url || 'New Tab';
      btn.draggable = true;
      btn.dataset.tid = String(tab.id);
      const dot = document.createElement('span'); dot.className = 'tab-dot' + (tab.is_loading ? ' loading' : '');
      if (!tab.is_loading) dot.innerHTML = iconForTab(tab);
      const title = document.createElement('span'); title.className = 'tab-title'; title.textContent = tab.title || 'New Tab';
      const close = document.createElement('span'); close.className = 'tab-close';
      close.innerHTML = '<svg width="10" height="10" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.5" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>';
      close.addEventListener('click', (e) => { e.stopPropagation(); send({ type: 'close_tab', id: tab.id }); });
      btn.addEventListener('click', () => send({ type: 'switch_tab', id: tab.id }));
      btn.addEventListener('auxclick', (e) => { if (e.button === 1) { e.preventDefault(); send({ type: 'close_tab', id: tab.id }); } });
      btn.addEventListener('dragstart', (e) => {
        draggedTabId = tab.id;
        btn.classList.add('dragging');
        if (e.dataTransfer) { e.dataTransfer.effectAllowed = 'move'; e.dataTransfer.setData('text/plain', String(tab.id)); }
      });
      btn.addEventListener('dragover', (e) => {
        if (draggedTabId === null || draggedTabId === tab.id) return;
        e.preventDefault();
        const rect = btn.getBoundingClientRect();
        const before = (e.clientY - rect.top) < rect.height * 0.5;
        btn.classList.toggle('drop-before', before);
        btn.classList.toggle('drop-after', !before);
      });
      btn.addEventListener('dragleave', () => {
        btn.classList.remove('drop-before', 'drop-after');
      });
      btn.addEventListener('drop', (e) => {
        e.preventDefault();
        if (draggedTabId === null || draggedTabId === tab.id) { clearDropHints(); draggedTabId = null; return; }
        const rect = btn.getBoundingClientRect();
        const before = (e.clientY - rect.top) < rect.height * 0.5;
        const ids = (state?.tabs || []).map(t => t.id).filter(id => id !== draggedTabId);
        let idx = ids.indexOf(tab.id);
        if (idx < 0) idx = ids.length;
        if (!before) idx += 1;
        ids.splice(idx, 0, draggedTabId);
        clearDropHints();
        draggedTabId = null;
        lastTabsSig = '';
        send({ type: 'reorder_tabs', order: ids });
      });
      btn.addEventListener('dragend', () => { clearDropHints(); draggedTabId = null; });
      btn.appendChild(dot); btn.appendChild(title); btn.appendChild(close); tabsWrap.appendChild(btn);
    }
    const newRow = document.createElement('button'); newRow.type = 'button'; newRow.className = 'new-tab-row';
    newRow.innerHTML = '<svg width="14" height="14" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg><span>New Tab</span>';
    newRow.addEventListener('click', () => send({ type: 'new_tab' }));
    tabsWrap.appendChild(newRow);
  }
  function applyThemePalette(hex) {
    const root = document.documentElement.style;
    if (!hex || hex.length !== 7 || hex[0] !== '#') {
      ['--bg','--surface','--hover','--active','--border','--accent'].forEach(k => root.removeProperty(k));
      return;
    }
    const n = parseInt(hex.slice(1), 16);
    const r = ((n >> 16) & 255) / 255, g = ((n >> 8) & 255) / 255, b = (n & 255) / 255;
    const max = Math.max(r, g, b), min = Math.min(r, g, b), d = max - min, l = (max + min) / 2;
    let h = 0, s = 0;
    if (d > 0.0001) { s = d / (1 - Math.abs(2 * l - 1)); h = max === r ? ((g - b) / d + (g < b ? 6 : 0)) * 60 : max === g ? ((b - r) / d + 2) * 60 : ((r - g) / d + 4) * 60; }
    const ts = Math.round(Math.max(18, Math.min(44, s * 46))), bs = Math.round(Math.max(24, Math.min(68, s * 65)));
    root.setProperty('--bg', `hsl(${Math.round(h)}, ${ts}%, 7%)`);
    root.setProperty('--surface', `hsl(${Math.round(h)}, ${ts}%, 11.5%)`);
    root.setProperty('--hover', `hsl(${Math.round(h)}, ${ts}%, 15.5%)`);
    root.setProperty('--active', `hsl(${Math.round(h)}, ${ts}%, 19.5%)`);
    root.setProperty('--border', `hsla(${Math.round(h)}, ${bs}%, 72%, 0.16)`);
    root.setProperty('--accent', hex);
  }
  window.__SIDEBAR_SET_OPEN__ = (open) => {
    document.documentElement.dataset.open = open ? 'true' : 'false';
  };
  window.__SIDEBAR_SYNC__ = (next) => {
    state = next;
    applyThemePalette(state.theme_color || '');
    document.documentElement.dataset.side = state.sidebar_side === 'right' ? 'right' : 'left';
    document.documentElement.dataset.motion = state.reduced_motion ? 'reduced' : 'full';
    collapseBtn.classList.toggle('pinned', !state.sidebar_collapsed);
    collapseBtn.title = state.sidebar_collapsed ? 'Pin Sidebar Open (Ctrl+\\)' : 'Hide Sidebar (Ctrl+\\)';
    renderTabs(state.tabs, state.active_tab_id);
  };
  function sidebarEdgeDir(e) {
    const isRight = document.documentElement.dataset.side === 'right';
    const edge = 7;
    const nearW = !isRight && e.clientX <= edge;
    const nearE = isRight && e.clientX >= window.innerWidth - edge;
    const nearN = e.clientY <= edge;
    const nearS = e.clientY >= window.innerHeight - edge;
    if (nearN && nearW) return ['NorthWest', 'nwse-resize'];
    if (nearN && nearE) return ['NorthEast', 'nesw-resize'];
    if (nearS && nearW) return ['SouthWest', 'nesw-resize'];
    if (nearS && nearE) return ['SouthEast', 'nwse-resize'];
    if (nearE) return ['East', 'ew-resize'];
    if (nearW) return ['West', 'ew-resize'];
    if (nearS) return ['South', 'ns-resize'];
    if (nearN) return ['North', 'ns-resize'];
    return null;
  }
  window.addEventListener('mousemove', (e) => {
    if (isResizing) return;
    const hit = !e.target.closest('#resize-handle, button, input, .tab, .new-tab-row') ? sidebarEdgeDir(e) : null;
    document.documentElement.style.cursor = hit ? hit[1] : '';
  });
  window.addEventListener('mousedown', (e) => {
    if (e.button !== 0 || e.target.closest('#resize-handle, button, input, .tab, .new-tab-row')) return;
    const hit = sidebarEdgeDir(e);
    if (hit) { e.preventDefault(); send({ type: 'resize_window', dir: hit[0] }); }
  }, true);
  window.addEventListener('keydown', (e) => {
    const mod = e.ctrlKey || e.metaKey; const key = e.key.toLowerCase();
    if (mod && key === 't') { e.preventDefault(); send({ type: 'new_tab' }); }
    else if (mod && key === 'w') { e.preventDefault(); send({ type: 'close_active_tab' }); }
    else if (mod && key === 'l') { e.preventDefault(); send({ type: 'show_topbar_focus' }); }
    else if (mod && e.key === '\\') { e.preventDefault(); send({ type: 'toggle_sidebar' }); }
    else if ((mod && key === 'r') || e.key === 'F5') { e.preventDefault(); send({ type: 'reload' }); }
    else if (mod && key === 'd') { e.preventDefault(); send({ type: 'toggle_bookmark' }); }
    else if (mod && key === 'b') { e.preventDefault(); send({ type: 'toggle_panel', panel: 'bookmarks' }); }
    else if (mod && key === 'h') { e.preventDefault(); send({ type: 'toggle_panel', panel: 'history' }); }
    else if (mod && key === 'j') { e.preventDefault(); send({ type: 'toggle_panel', panel: 'downloads' }); }
    else if (mod && e.shiftKey && key === 'a') { e.preventDefault(); send({ type: 'toggle_panel', panel: 'adblock' }); }
    else if (mod && e.key === 'Tab') { e.preventDefault(); send({ type: 'cycle_tab', forward: !e.shiftKey }); }
    else if (mod && e.key >= '1' && e.key <= '9') { e.preventDefault(); send({ type: 'switch_tab_index', index: Number(e.key) - 1 }); }
    else if (e.altKey && e.key === 'ArrowLeft') { e.preventDefault(); send({ type: 'go_back' }); }
    else if (e.altKey && e.key === 'ArrowRight') { e.preventDefault(); send({ type: 'go_forward' }); }
    else if (e.key === 'Escape') { send({ type: 'close_panel' }); }
  });
  send({ type: 'ready' });
</script>
</body>
</html>
"####;

/// Razor-sharp GPU anti-aliased floating Search Pill + separate buttons on a transparent DWM overlay!
/// ZERO SetWindowRgn jaggies, soft shadows, symmetrical IN/OUT cascades, smooth expanding recommendations.
pub const TOPBAR_HTML: &str = r####"<!DOCTYPE html>
<html lang="en" data-motion="full" data-open="false">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<style>
  :root {
    --bg: #14171f;
    --bg-hover: #212635;
    --border: rgba(255, 255, 255, 0.13);
    --text: #f5f7fb;
    --text-2: #9aa3b8;
    --green: #c9d1e0;
    --amber: #f59e0b;
    --accent: #e5e9f2;
    --ease: cubic-bezier(0.22, 1, 0.36, 1);
    --sleek: cubic-bezier(0.16, 1, 0.3, 1);
    --spring: cubic-bezier(0.26, 1.24, 0.44, 1);
    --out: cubic-bezier(0.4, 0, 0.2, 1);
  }
  * { box-sizing: border-box; margin: 0; padding: 0; user-select: none; }
  @font-face { font-family: "Sequoia Emoji"; src: local("Segoe UI Emoji"); size-adjust: 120%; }
  html, body {
    width: 100%; height: 100%; overflow: hidden;
    background: transparent !important; color: var(--text);
    font-family: "SF Pro Display", "SF Pro Text", "SF Pro Rounded", "Sequoia Emoji", "Segoe UI Emoji", -apple-system, BlinkMacSystemFont, system-ui, sans-serif;
    font-size: 13px; -webkit-font-smoothing: antialiased;
  }
  html[data-motion="reduced"] * { transition-duration: 0.01ms !important; }

  .cluster {
    width: 100%; padding: 10px 24px 28px 24px;
    display: flex; align-items: flex-start; gap: 8px;
  }

  .item {
    position: relative;
    border-radius: 22px; background: var(--bg);
    border: 1px solid var(--border);
    box-shadow: 0 5px 14px rgba(0, 0, 0, 0.28), 0 1px 3px rgba(0, 0, 0, 0.18);
    will-change: transform, opacity;
  }

  /* Symmetrical IN & OUT cascading transitions on the ENTIRE button shape + border + shadow + icon */
  #pill, #back-btn, #forward-btn, #reload-btn, #star-btn {
    opacity: 0;
    transition: transform 280ms var(--out), opacity 210ms var(--out), background 140ms var(--ease), border-color 140ms var(--ease);
  }
  #pill       { transform: translateY(-18px) scale(0.84); z-index: 6; transition-delay: 140ms; }
  #reload-btn { transform: translateX(28px) scale(0.58);  z-index: 3; transition-delay: 95ms; }
  #star-btn   { transform: translateX(-28px) scale(0.58); z-index: 4; transition-delay: 75ms; }
  #forward-btn{ transform: translateX(36px) scale(0.58);  z-index: 2; transition-delay: 45ms; }
  #back-btn   { transform: translateX(44px) scale(0.58);  z-index: 1; transition-delay: 0ms; }

  html[data-open="true"] #pill,
  html[data-open="true"] #reload-btn,
  html[data-open="true"] #star-btn,
  html[data-open="true"] #forward-btn,
  html[data-open="true"] #back-btn {
    opacity: 1;
    transform: translate(0, 0) scale(1);
    transition: transform 330ms var(--spring), opacity 220ms var(--ease), background 140ms var(--ease), border-color 140ms var(--ease);
  }
  html[data-open="true"] #pill       { transition-delay: 0ms; }
  html[data-open="true"] #reload-btn { transition-delay: 55ms; }
  html[data-open="true"] #star-btn   { transition-delay: 75ms; }
  html[data-open="true"] #forward-btn{ transition-delay: 110ms; }
  html[data-open="true"] #back-btn   { transition-delay: 165ms; }

  .circle-btn {
    width: 44px; height: 44px; flex-shrink: 0; border-radius: 50%;
    color: var(--text); display: grid; place-items: center; cursor: pointer;
  }
  .circle-btn:hover:not(:disabled) { background: var(--bg-hover); border-color: rgba(255,255,255,0.24); }
  .circle-btn:active:not(:disabled) .inner { transform: scale(0.84); }
  .circle-btn:disabled { color: rgba(255,255,255,0.28); cursor: default; }
  .circle-btn.bookmarked { color: var(--amber); border-color: rgba(245,158,11,0.42); }
  .circle-btn svg { width: 16px; height: 16px; stroke-width: 2; display: block; }
  .inner { display: grid; place-items: center; transition: transform 140ms var(--ease); }

  .pill {
    flex: 1; min-width: 180px;
    display: flex; flex-direction: column; overflow: hidden;
  }
  .pill:focus-within { border-color: rgba(255, 255, 255, 0.28); }

  .pill-top {
    position: relative; width: 100%; height: 42px; flex-shrink: 0;
    display: flex; align-items: center; justify-content: center; padding: 0 9px;
    cursor: text;
  }

  .url-status {
    position: absolute; left: 14px; top: 50%; transform: translateY(-50%);
    display: grid; place-items: center; color: var(--text-2); pointer-events: none;
  }
  .url-status.secure { color: var(--green); }
  .url-status svg { width: 13.5px; height: 13.5px; }

  #address-input {
    width: 100%; min-width: 0; border: 0; outline: 0; background: transparent;
    padding: 0 64px;
    color: #fff; font-size: 13.6px; font-weight: 500; letter-spacing: -0.01em; font-family: inherit;
    text-align: center; user-select: text; cursor: text; caret-color: #ffffff;
  }
  #address-input::placeholder { color: var(--text-2); font-weight: 450; }

  .pill-right {
    position: absolute; right: 9px; top: 50%; transform: translateY(-50%);
    display: flex; align-items: center; gap: 5px;
  }
  .yt-dl-btn {
    display: none; width: 27px; height: 27px; border-radius: 50%; border: 0;
    background: rgba(255,255,255,0.10); color: #eef1f7; cursor: pointer;
    place-items: center; flex-shrink: 0; transition: background 140ms var(--ease);
  }
  .yt-dl-btn.show { display: grid; }
  .yt-dl-btn:hover { background: rgba(255,255,255,0.20); color: #fff; }

  .shield-pill {
    height: 26px; padding: 0 9px; border-radius: 999px; border: 0;
    background: rgba(255,255,255,0.09); color: #dce2ee;
    font-size: 11px; font-weight: 700; font-variant-numeric: tabular-nums;
    display: inline-flex; align-items: center; gap: 4px; cursor: pointer; flex-shrink: 0;
    transition: background 140ms var(--ease), color 140ms var(--ease);
  }
  .shield-pill:hover { background: rgba(255,255,255,0.18); color: #fff; }
  .shield-pill.off { background: rgba(255,255,255,0.05); color: var(--text-2); }
  .shield-pill svg { width: 12px; height: 12px; }

  /* Silky, unhurried Apple-style expanding recommendations drawer */
  .recs-wrap {
    max-height: 0; opacity: 0; overflow: hidden;
    transition: max-height 440ms var(--sleek), opacity 340ms var(--sleek);
  }
  .recs-wrap.has-items { max-height: 332px; opacity: 1; }
  .recs {
    border-top: 1px solid rgba(255,255,255,0.07);
    padding: 6px 7px 7px 7px;
    display: flex; flex-direction: column; gap: 2px;
    max-height: 332px; overflow-y: auto; scrollbar-width: none;
  }
  .recs::-webkit-scrollbar { display: none; }
  .rec-row {
    height: 38px; flex-shrink: 0; border: 0; border-radius: 12px;
    background: transparent; color: var(--text); width: 100%;
    padding: 0 7px 0 11px; display: flex; align-items: center; gap: 10px;
    text-align: left; cursor: pointer;
    transition: background 150ms var(--sleek), color 150ms var(--sleek);
    animation: recIn 340ms var(--sleek) both;
  }
  @keyframes recIn { from { opacity: 0; transform: translateY(-7px); } to { opacity: 1; transform: translateY(0); } }
  .rec-row:hover, .rec-row.selected { background: #232938; color: #fff; }
  .rec-icon {
    width: 24px; height: 24px; border-radius: 7px; flex-shrink: 0;
    background: rgba(255,255,255,0.06); color: var(--text-2);
    display: grid; place-items: center;
  }
  .rec-row.selected .rec-icon, .rec-row:hover .rec-icon { background: rgba(255,255,255,0.14); color: #fff; }
  .rec-icon svg { width: 13px; height: 13px; }
  .rec-main { flex: 1; min-width: 0; display: flex; align-items: baseline; gap: 8px; }
  .rec-title { font-size: 12.8px; font-weight: 550; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .rec-sub { font-size: 11px; color: var(--text-2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; flex-shrink: 1; }
  .rec-tag { font-size: 9.8px; font-weight: 600; text-transform: uppercase; letter-spacing: 0.04em; color: rgba(255,255,255,0.34); flex-shrink: 0; }
  .rec-del {
    width: 22px; height: 22px; border-radius: 6px; border: 0; flex-shrink: 0;
    background: transparent; color: rgba(255,255,255,0.42);
    display: grid; place-items: center; cursor: pointer; opacity: 0.55;
    transition: opacity 120ms var(--ease), background 120ms var(--ease), color 120ms var(--ease);
  }
  .rec-row:hover .rec-del, .rec-row.selected .rec-del { opacity: 1; }
  .rec-del:hover { background: rgba(255,255,255,0.16); color: #fff; }
  .rec-del svg { width: 11px; height: 11px; }
</style>
</head>
<body>
<div class="cluster">
  <button class="item circle-btn" id="back-btn" title="Back (Alt+Left)">
    <span class="inner"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"><path d="m15 18-6-6 6-6"/></svg></span>
  </button>
  <button class="item circle-btn" id="forward-btn" title="Forward (Alt+Right)">
    <span class="inner"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"><path d="m9 18 6-6-6-6"/></svg></span>
  </button>
  <button class="item circle-btn" id="reload-btn" title="Reload (Ctrl+R)">
    <span class="inner" id="reload-inner"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-2.64-6.36L21 8"/><path d="M21 3v5h-5"/></svg></span>
  </button>

  <div class="item pill" id="pill">
    <div class="pill-top">
      <span class="url-status" id="url-status">
        <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>
      </span>
      <input id="address-input" type="text" spellcheck="false" autocomplete="off" placeholder="Search or enter website" />
      <div class="pill-right">
        <button class="yt-dl-btn" id="yt-dl-btn" title="Universal Downloader">
          <svg width="13.5" height="13.5" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.3" stroke-linecap="round" stroke-linejoin="round"><path d="M12 3v12m0 0-4-4m4 4 4-4M4 19h16"/></svg>
        </button>
        <button class="shield-pill" id="shield-btn" title="Sequoia Shield">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg>
          <span id="shield-count">0</span>
        </button>
      </div>
    </div>
    <div class="recs-wrap" id="recs-wrap"><div class="recs" id="recs"></div></div>
  </div>

  <button class="item circle-btn" id="star-btn" title="Bookmark (Ctrl+D)">
    <span class="inner"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg></span>
  </button>
</div>

<script>
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  const addressInput = document.getElementById('address-input');
  const recsWrap = document.getElementById('recs-wrap');
  const recsEl = document.getElementById('recs');
  const backBtn = document.getElementById('back-btn');
  const forwardBtn = document.getElementById('forward-btn');
  const reloadBtn = document.getElementById('reload-btn');
  const reloadInner = document.getElementById('reload-inner');
  const starBtn = document.getElementById('star-btn');
  const shieldBtn = document.getElementById('shield-btn');
  const shieldCount = document.getElementById('shield-count');
  const urlStatus = document.getElementById('url-status');
  const ytDlBtn = document.getElementById('yt-dl-btn');

  let state = null, currentFullUrl = '', suggestions = [], selIdx = -1, queryTimer = null, allowEditFocus = false;

  const PRETTY_HOSTS = {
    'youtube.com': 'YouTube.com', 'youtu.be': 'YouTube.com', 'music.youtube.com': 'YouTube Music',
    'github.com': 'GitHub.com', 'google.com': 'Google.com', 'reddit.com': 'Reddit.com',
    'instagram.com': 'Instagram.com', 'whatsapp.com': 'WhatsApp.com', 'web.whatsapp.com': 'WhatsApp.com',
    'pinterest.com': 'Pinterest.com', 'chatgpt.com': 'ChatGPT.com', 'mail.google.com': 'Gmail.com',
    'netflix.com': 'Netflix.com', 'udemy.com': 'Udemy.com', 'primevideo.com': 'PrimeVideo.com',
    'hotstar.com': 'Hotstar.com', 'spotify.com': 'Spotify.com', 'open.spotify.com': 'Spotify.com',
    'wikipedia.org': 'Wikipedia.org', 'news.ycombinator.com': 'Hacker News', 'rust-lang.org': 'Rust-Lang.org',
    'x.com': 'X.com', 'twitter.com': 'X.com', 'linkedin.com': 'LinkedIn.com', 'twitch.tv': 'Twitch.tv',
    'discord.com': 'Discord.com', 'stackoverflow.com': 'StackOverflow.com',
  };
  function generalizeUrl(raw) {
    if (!raw) return '';
    if (raw === 'sequoia://extensions' || raw.includes('rustbrowser.localhost/extensions')) return 'Extensions';
    try {
      const u = new URL(raw);
      const host = u.hostname.toLowerCase().replace(/^www\./, '').replace(/^m\./, '');
      const path = (u.pathname || '').toLowerCase();
      if (host === 'rustbrowser.localhost') return '';
      if (host.startsWith('maps.google.') || ((host === 'google.com' || /^google\.[a-z.]+$/.test(host)) && (path === '/maps' || path.startsWith('/maps/')))) {
        return 'Maps.google.com';
      }
      if (PRETTY_HOSTS[host]) return PRETTY_HOSTS[host];
      const parts = host.split('.');
      if (parts.length >= 2) {
        const main = parts.slice(-2).join('.');
        if (PRETTY_HOSTS[main]) return PRETTY_HOSTS[main];
        parts[0] = parts[0].split('-').map(p => p ? p[0].toUpperCase() + p.slice(1) : '').join('-');
        return parts.join('.');
      }
      return host;
    } catch { return raw; }
  }

  function recIconSvg(kind) {
    if (kind === 'bookmark') return '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="12 2 15.09 8.26 22 9.27 17 14.14 18.18 21.02 12 17.77 5.82 21.02 7 14.14 2 9.27 8.91 8.26 12 2"/></svg>';
    if (kind === 'history') return '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="12" cy="12" r="9"/><path d="M12 7v5l3 2"/></svg>';
    if (kind === 'url' || kind === 'site' || kind === 'shortcut') return '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M18 13v6a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2V8a2 2 0 0 1 2-2h6"/><polyline points="15 3 21 3 21 9"/><line x1="10" y1="14" x2="21" y2="3"/></svg>';
    return '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>';
  }
  function recTag(kind) {
    if (kind === 'bookmark') return 'Saved';
    if (kind === 'history') return 'History';
    if (kind === 'shortcut') return 'Shortcut';
    if (kind === 'site') return 'Site';
    if (kind === 'url') return 'Open';
    return '';
  }

  function renderSuggestions(list) {
    const prevKeys = new Set(suggestions.map(s => s.kind + ':' + s.value));
    suggestions = list || [];
    if (selIdx >= suggestions.length) selIdx = -1;
    recsEl.innerHTML = '';
    if (!suggestions.length) { recsWrap.classList.remove('has-items'); return; }
    let freshCount = 0;
    suggestions.forEach((item, idx) => {
      const btn = document.createElement('div');
      const isFresh = !prevKeys.has(item.kind + ':' + item.value);
      btn.className = 'rec-row' + (idx === selIdx ? ' selected' : '');
      if (isFresh) {
        btn.style.animationDelay = Math.min(freshCount * 32, 160) + 'ms';
        freshCount++;
      } else {
        btn.style.animation = 'none';
      }
      const tag = recTag(item.kind);
      const showDel = !(item.subtitle.startsWith('Search with ') || item.subtitle === 'Go to website');
      btn.innerHTML = `<span class="rec-icon">${recIconSvg(item.kind)}</span><span class="rec-main"><span class="rec-title"></span><span class="rec-sub"></span></span>${tag ? `<span class="rec-tag">${tag}</span>` : ''}${showDel ? '<button type="button" class="rec-del" title="Remove suggestion"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg></button>' : ''}`;
      btn.querySelector('.rec-title').textContent = item.title;
      btn.querySelector('.rec-sub').textContent = item.subtitle;
      const delBtn = btn.querySelector('.rec-del');
      if (delBtn) {
        delBtn.addEventListener('mousedown', (e) => {
          e.preventDefault();
          e.stopPropagation();
          send({ type: 'dismiss_suggestion', kind: item.kind, value: item.value });
          const next = suggestions.filter((_, i) => i !== idx);
          if (selIdx === idx) selIdx = -1;
          else if (selIdx > idx) selIdx -= 1;
          renderSuggestions(next);
          if (!next.length) send({ type: 'close_suggestions' });
        });
      }
      btn.addEventListener('mousedown', (e) => {
        if (e.target.closest('.rec-del')) return;
        e.preventDefault();
        goTo(item.value);
      });
      recsEl.appendChild(btn);
    });
    recsWrap.classList.add('has-items');
  }
  function updateSelHighlight() {
    recsEl.querySelectorAll('.rec-row').forEach((r, idx) => r.classList.toggle('selected', idx === selIdx));
  }
  function clearAddressFocus() {
    allowEditFocus = false;
    clearTimeout(queryTimer);
    suggestions = []; selIdx = -1; recsWrap.classList.remove('has-items');
    send({ type: 'close_suggestions' });
    try { addressInput.setSelectionRange(0, 0); } catch (_) {}
    addressInput.blur();
    try { window.getSelection()?.removeAllRanges(); } catch (_) {}
    addressInput.value = generalizeUrl(currentFullUrl);
    send({ type: 'topbar_focus', focused: false });
  }
  function goTo(inputVal) {
    send({ type: 'navigate', input: inputVal });
    clearAddressFocus();
    send({ type: 'hide_topbar' });
  }

  window.__TOPBAR_SET_OPEN__ = (open) => {
    document.documentElement.dataset.open = open ? 'true' : 'false';
    if (!open) {
      clearAddressFocus();
    } else if (!allowEditFocus) {
      try { addressInput.setSelectionRange(0, 0); } catch (_) {}
      addressInput.blur();
      try { window.getSelection()?.removeAllRanges(); } catch (_) {}
      addressInput.value = generalizeUrl(currentFullUrl);
    }
  };
  window.__TOPBAR_SUGGESTIONS__ = (list) => {
    if (!allowEditFocus || document.activeElement !== addressInput) return;
    renderSuggestions(list);
  };

  backBtn.addEventListener('click', () => send({ type: 'go_back' }));
  forwardBtn.addEventListener('click', () => send({ type: 'go_forward' }));
  reloadBtn.addEventListener('click', () => {
    const active = state?.tabs?.find(t => t.id === state.active_tab_id);
    if (active && active.is_loading) send({ type: 'stop' }); else send({ type: 'reload' });
  });
  ytDlBtn.addEventListener('click', () => send({ type: 'toggle_panel', panel: 'extensions' }));
  starBtn.addEventListener('click', () => send({ type: 'toggle_bookmark' }));
  shieldBtn.addEventListener('click', () => send({ type: 'toggle_panel', panel: 'adblock' }));
  addressInput.addEventListener('mousedown', () => { allowEditFocus = true; });
  document.querySelector('.pill-top').addEventListener('mousedown', (e) => {
    if (e.target.closest('button, input')) return;
    e.preventDefault();
    allowEditFocus = true;
    addressInput.focus();
  });

  addressInput.addEventListener('focus', () => {
    if (!allowEditFocus) {
      try { addressInput.setSelectionRange(0, 0); } catch (_) {}
      addressInput.blur();
      try { window.getSelection()?.removeAllRanges(); } catch (_) {}
      addressInput.value = generalizeUrl(currentFullUrl);
      return;
    }
    send({ type: 'topbar_focus', focused: true });
    if (currentFullUrl) addressInput.value = currentFullUrl;
    addressInput.select();
    selIdx = -1;
    // Never pop suggestions on hover / empty focus — only when typing!
  });
  addressInput.addEventListener('input', () => {
    selIdx = -1;
    clearTimeout(queryTimer);
    const q = addressInput.value.trim();
    if (!q) {
      suggestions = [];
      recsWrap.classList.remove('has-items');
      send({ type: 'close_suggestions' });
      return;
    }
    send({ type: 'query_suggestions', query: addressInput.value });
  });
  addressInput.addEventListener('blur', () => {
    allowEditFocus = false;
    clearTimeout(queryTimer);
    suggestions = []; selIdx = -1; recsWrap.classList.remove('has-items');
    send({ type: 'close_suggestions' });
    send({ type: 'topbar_focus', focused: false });
    try { window.getSelection()?.removeAllRanges(); } catch (_) {}
    addressInput.value = generalizeUrl(currentFullUrl);
  });
  addressInput.addEventListener('keydown', (e) => {
    if (e.key === 'ArrowDown') {
      if (suggestions.length) { e.preventDefault(); selIdx = (selIdx + 1) % suggestions.length; updateSelHighlight(); }
    } else if (e.key === 'ArrowUp') {
      if (suggestions.length) { e.preventDefault(); selIdx = selIdx <= 0 ? suggestions.length - 1 : selIdx - 1; updateSelHighlight(); }
    } else if (e.key === 'Enter') {
      e.preventDefault();
      if (selIdx >= 0 && suggestions[selIdx]) goTo(suggestions[selIdx].value);
      else goTo(addressInput.value);
    } else if (e.key === 'Escape') {
      e.preventDefault();
      clearAddressFocus();
      send({ type: 'hide_topbar' });
    }
  });

  window.__FOCUS_ADDRESS__ = () => {
    allowEditFocus = true;
    if (currentFullUrl) addressInput.value = currentFullUrl;
    addressInput.focus();
    addressInput.select();
  };
  function applyTopbarTheme(hex) {
    const root = document.documentElement.style;
    if (!hex || hex.length !== 7 || hex[0] !== '#') {
      ['--bg','--bg-hover','--border','--accent'].forEach(k => root.removeProperty(k));
      return;
    }
    const n = parseInt(hex.slice(1), 16);
    const r = ((n >> 16) & 255) / 255, g = ((n >> 8) & 255) / 255, b = (n & 255) / 255;
    const max = Math.max(r, g, b), min = Math.min(r, g, b), d = max - min, l = (max + min) / 2;
    let h = 0, s = 0;
    if (d > 0.0001) { s = d / (1 - Math.abs(2 * l - 1)); h = max === r ? ((g - b) / d + (g < b ? 6 : 0)) * 60 : max === g ? ((b - r) / d + 2) * 60 : ((r - g) / d + 4) * 60; }
    const ts = Math.round(Math.max(18, Math.min(44, s * 46))), bs = Math.round(Math.max(24, Math.min(68, s * 65)));
    root.setProperty('--bg', `hsl(${Math.round(h)}, ${ts}%, 10.5%)`);
    root.setProperty('--bg-hover', `hsl(${Math.round(h)}, ${ts}%, 16%)`);
    root.setProperty('--border', `hsla(${Math.round(h)}, ${bs}%, 72%, 0.22)`);
    root.setProperty('--accent', hex);
  }
  window.__TOPBAR_SYNC__ = (next) => {
    state = next;
    applyTopbarTheme(state.theme_color || '');
    document.documentElement.dataset.motion = state.reduced_motion ? 'reduced' : 'full';
    const active = state.tabs.find(t => t.id === state.active_tab_id);
    if (!active) return;
    currentFullUrl = active.display_url || '';
    if (document.activeElement !== addressInput) addressInput.value = generalizeUrl(currentFullUrl);
    const u = (active.url || '').toLowerCase();
    ytDlBtn.classList.toggle('show', u.includes('youtube.com/watch') || u.includes('youtube.com/shorts/') || u.includes('youtu.be/') || u.includes('music.youtube.com/watch'));
    backBtn.disabled = !active.can_go_back; forwardBtn.disabled = !active.can_go_forward;
    starBtn.classList.toggle('bookmarked', !!active.is_bookmarked);
    starBtn.querySelector('svg').setAttribute('fill', active.is_bookmarked ? 'currentColor' : 'none');
    reloadInner.innerHTML = active.is_loading ? '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>' : '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 1 1-2.64-6.36L21 8"/><path d="M21 3v5h-5"/></svg>';
    if (!active.display_url) { urlStatus.classList.remove('secure'); urlStatus.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg>'; }
    else if (active.is_secure) { urlStatus.classList.add('secure'); urlStatus.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg>'; }
    else { urlStatus.classList.remove('secure'); urlStatus.innerHTML = '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="10"/><path d="M2 12h20"/></svg>'; }
    shieldCount.textContent = active.blocked_count > 99 ? '99+' : String(active.blocked_count || 0);
    shieldBtn.classList.toggle('off', !state.adblock_enabled);
  };
  send({ type: 'ready' });
</script>
</body>
</html>
"####;

/// Single razor-sharp anti-aliased Windows Controls Pill (`⋯ — □ ×`) on a transparent DWM overlay!
pub const WINCTL_HTML: &str = r####"<!DOCTYPE html>
<html lang="en" data-open="false">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<style>
  :root {
    --surface: #14171f; --hover: #242a3a; --active: #2b3246; --border: rgba(255,255,255,0.13);
    --ease: cubic-bezier(0.22, 1, 0.36, 1);
    --sleek: cubic-bezier(0.16, 1, 0.3, 1);
    --spring: cubic-bezier(0.26, 1.24, 0.44, 1);
    --out: cubic-bezier(0.4, 0, 0.2, 1);
  }
  * { box-sizing: border-box; margin: 0; padding: 0; user-select: none; }
  html, body { width: 100%; height: 100%; overflow: hidden; background: transparent !important; }
  .wrap { width: 100%; height: 100%; padding: 10px 20px 28px 20px; display: flex; align-items: flex-start; justify-content: flex-end; }
  .controls {
    width: 152px; height: 36px; border-radius: 999px;
    display: grid; grid-template-columns: repeat(4, 1fr); padding: 3px; gap: 2px;
    background: var(--surface); border: 1px solid var(--border);
    box-shadow: 0 5px 14px rgba(0, 0, 0, 0.28), 0 1px 3px rgba(0, 0, 0, 0.18);
    opacity: 0; transform: translateY(-16px) scale(0.86);
    transition: transform 240ms var(--out), opacity 190ms var(--out);
  }
  html[data-open="true"] .controls {
    opacity: 1; transform: translateY(0) scale(1);
    transition: transform 300ms var(--spring), opacity 200ms var(--ease);
  }
  .wbtn {
    position: relative;
    border: 0; border-radius: 50%; background: transparent; color: rgba(255,255,255,0.9);
    display: grid; place-items: center; cursor: pointer;
    transition: background 120ms var(--ease), color 120ms var(--ease), transform 140ms var(--ease);
  }
  .wbtn.has-update::after {
    content: ""; position: absolute; top: 5px; right: 5px; width: 7px; height: 7px;
    border-radius: 50%; background: #3b82f6; box-shadow: 0 0 0 2px var(--surface);
  }
  .wbtn:hover { background: var(--hover); color: #fff; }
  .wbtn:active { transform: scale(0.88); }
  .wbtn.active { background: var(--active); }
  .wbtn.close:hover { background: #e81123; color: #fff; }
  .wbtn svg { width: 10.5px; height: 10.5px; stroke-width: 1.55; }
  .wbtn.menu svg { width: 14px; height: 14px; }
</style>
</head>
<body>
<div class="wrap">
  <div class="controls">
    <button class="wbtn menu" id="menu-btn" title="Sequoia Menu & Settings"><svg viewBox="0 0 24 24" fill="currentColor"><circle cx="5" cy="12" r="2"/><circle cx="12" cy="12" r="2"/><circle cx="19" cy="12" r="2"/></svg></button>
    <button class="wbtn" id="min-btn" title="Minimize"><svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-linecap="round"><path d="M1.5 6h9"/></svg></button>
    <button class="wbtn" id="max-btn" title="Maximize"><svg id="max-icon" viewBox="0 0 12 12" fill="none" stroke="currentColor"><rect x="1.8" y="1.8" width="8.4" height="8.4" rx="1.4"/></svg></button>
    <button class="wbtn close" id="close-btn" title="Close"><svg viewBox="0 0 12 12" fill="none" stroke="currentColor" stroke-linecap="round"><path d="M2 2l8 8M10 2l-8 8"/></svg></button>
  </div>
</div>
<script>
  const send = (type) => window.ipc.postMessage(JSON.stringify({ type }));
  window.__WINCTL_SET_OPEN__ = (open) => { document.documentElement.dataset.open = open ? 'true' : 'false'; };
  window.__APPLY_THEME__ = (hex) => {
    const root = document.documentElement.style;
    if (!hex || hex.length !== 7 || hex[0] !== '#') { ['--surface','--hover','--active','--border'].forEach(k => root.removeProperty(k)); return; }
    const n = parseInt(hex.slice(1), 16), r = ((n>>16)&255)/255, g = ((n>>8)&255)/255, b = (n&255)/255;
    const max = Math.max(r,g,b), min = Math.min(r,g,b), d = max-min, l = (max+min)/2;
    let h = 0, s = 0; if (d > 0.0001) { s = d/(1-Math.abs(2*l-1)); h = max===r ? ((g-b)/d+(g<b?6:0))*60 : max===g ? ((b-r)/d+2)*60 : ((r-g)/d+4)*60; }
    const ts = Math.round(Math.max(18, Math.min(44, s*46))), bs = Math.round(Math.max(24, Math.min(68, s*65)));
    root.setProperty('--surface', `hsl(${Math.round(h)}, ${ts}%, 10.5%)`);
    root.setProperty('--hover', `hsl(${Math.round(h)}, ${ts}%, 16%)`);
    root.setProperty('--active', `hsl(${Math.round(h)}, ${ts}%, 20%)`);
    root.setProperty('--border', `hsla(${Math.round(h)}, ${bs}%, 72%, 0.22)`);
  };
  window.__SET_MENU_ACTIVE__ = (open) => document.getElementById('menu-btn').classList.toggle('active', !!open);
  window.__SET_UPDATE_BADGE__ = (avail) => document.getElementById('menu-btn').classList.toggle('has-update', !!avail);
  window.__SET_MAXIMIZED__ = (isMax) => {
    const icon = document.getElementById('max-icon'); const btn = document.getElementById('max-btn');
    if (isMax) { btn.title = 'Restore'; icon.innerHTML = '<rect x="1.8" y="3.8" width="6.5" height="6.5" rx="1.2"/><path d="M3.8 3.8V2.5a1 1 0 0 1 1-1h4.7a1 1 0 0 1 1 1v4.7a1 1 0 0 1-1 1H8.3"/>'; }
    else { btn.title = 'Maximize'; icon.innerHTML = '<rect x="1.8" y="1.8" width="8.4" height="8.4" rx="1.4"/>'; }
  };
  document.getElementById('menu-btn').addEventListener('click', () => send('toggle_menu'));
  document.getElementById('min-btn').addEventListener('click', () => send('window_minimize'));
  document.getElementById('max-btn').addEventListener('click', () => send('window_toggle_maximize'));
  document.getElementById('close-btn').addEventListener('click', () => send('window_close'));
  send('ready');
</script>
</body>
</html>
"####;

pub const MENU_HTML: &str = r####"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<style>
  :root { --surface: #14171f; --hover: #222734; --border: rgba(255,255,255,0.12); }
  * { box-sizing: border-box; margin: 0; padding: 0; user-select: none; }
  @font-face { font-family: "Sequoia Emoji"; src: local("Segoe UI Emoji"); size-adjust: 120%; }
  html, body { width: 100%; height: 100%; overflow: hidden; background: transparent !important; color: #f3f5fa; font-family: "SF Pro Display", "SF Pro Text", "SF Pro Rounded", "Sequoia Emoji", "Segoe UI Emoji", -apple-system, BlinkMacSystemFont, system-ui, sans-serif; font-size: 12.6px; -webkit-font-smoothing: antialiased; }
  .wrap { width: 100%; height: 100%; padding: 12px 24px 32px 24px; }
  .menu {
    width: 100%; height: 100%; padding: 7px; border-radius: 16px;
    border: 1px solid var(--border); background: var(--surface);
    box-shadow: 0 8px 18px rgba(0,0,0,0.34), 0 2px 6px rgba(0,0,0,0.20);
    display: flex; flex-direction: column; gap: 2px;
    animation: popIn 160ms cubic-bezier(0.22, 1, 0.36, 1);
  }
  @keyframes popIn { from { opacity: 0; transform: scale(0.95) translateY(-6px); } to { opacity: 1; transform: scale(1) translateY(0); } }
  .mitem { width: 100%; height: 32px; border: 0; border-radius: 9px; background: transparent; color: rgba(243,245,250,0.92); display: flex; align-items: center; gap: 10px; padding: 0 10px; cursor: pointer; font-size: 12.4px; font-weight: 500; transition: background 120ms ease, color 120ms ease; }
  .mitem:hover { background: var(--hover); color: #fff; }
  .mitem svg { width: 14.5px; height: 14.5px; color: #8c95ab; flex-shrink: 0; }
  .mitem .meta { margin-left: auto; font-size: 10.5px; color: #636b80; font-family: "SF Mono", ui-monospace, Consolas, monospace; }
  .mitem .pill-badge { margin-left: auto; padding: 1px 7px; border-radius: 99px; background: rgba(255,255,255,0.10); color: #dce2ee; font-size: 10.5px; font-weight: 700; }
  .sep { height: 1px; background: rgba(255,255,255,0.08); margin: 4px 8px; }
</style>
</head>
<body>
<div class="wrap">
  <div class="menu">
    <button class="mitem" data-act="settings"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.01a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.01a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg><span>Settings</span></button>
    <button class="mitem" data-act="home"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M9 22V12h6v10"/></svg><span>Customize Home Page</span></button>
    <button class="mitem" data-act="adblock"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg><span>Sequoia Shield</span><span class="pill-badge" id="shield-cnt">0</span></button>
    <button class="mitem" data-act="extensions_page"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z"/></svg><span>Sequoia Store</span></button>
    <button class="mitem" data-act="bookmarks"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/></svg><span>Bookmarks</span><span class="meta">Ctrl+B</span></button>
    <button class="mitem" data-act="history"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l3 2"/></svg><span>History</span><span class="meta">Ctrl+H</span></button>
    <button class="mitem" data-act="downloads"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg><span>Downloads</span><span class="meta">Ctrl+J</span></button>
    <div class="sep"></div>
    <button class="mitem" data-act="toggle_pin_chrome"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M12 17v5"/><path d="M5 17h14v-1.76a2 2 0 0 0-1.11-1.79l-1.78-.9A2 2 0 0 1 15 10.76V6h1a2 2 0 0 0 0-4H8a2 2 0 0 0 0 4h1v4.76a2 2 0 0 1-1.11 1.79l-1.78.9A2 2 0 0 0 5 15.24Z"/></svg><span id="pin-label">Always Show Top Bar</span></button>
    <button class="mitem" data-act="toggle_sidebar_side"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M8 3 4 7l4 4"/><path d="M4 7h16"/><path d="m16 21 4-4-4-4"/><path d="M20 17H4"/></svg><span id="side-label">Move Sidebar to Right</span></button>
    <button class="mitem" data-act="toggle_sidebar"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="4" width="18" height="16" rx="2.5"/><path d="M9 4v16"/></svg><span id="sb-label">Hide Sidebar</span><span class="meta">Ctrl+\</span></button>
    <button class="mitem" data-act="search"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><circle cx="11" cy="11" r="8"/><path d="m21 21-4.3-4.3"/></svg><span>Search Bar</span><span class="meta">Ctrl+L</span></button>
    <button class="mitem" data-act="new_tab"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round"><path d="M12 5v14M5 12h14"/></svg><span>New Tab</span><span class="meta">Ctrl+T</span></button>
    <div class="sep"></div>
    <button class="mitem" data-act="updates"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M21 12a9 9 0 0 0-9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/><path d="M12 12v4"/><path d="M12 16l2-2"/><path d="M12 16l-2-2"/></svg><span>Updates</span><span class="pill-badge" id="upd-badge" style="display:none;background:#3b82f6;color:#fff;">New</span></button>
  </div>
</div>
<script>
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  document.querySelectorAll('.mitem').forEach(btn => btn.addEventListener('click', () => send({ type: 'action', name: btn.dataset.act })));
  window.__MENU_SYNC__ = (s) => {
    const root = document.documentElement.style;
    const hex = s.theme_color || '';
    if (!hex || hex.length !== 7 || hex[0] !== '#') { ['--surface','--hover','--border'].forEach(k => root.removeProperty(k)); }
    else {
      const n = parseInt(hex.slice(1), 16), r = ((n>>16)&255)/255, g = ((n>>8)&255)/255, b = (n&255)/255;
      const max = Math.max(r,g,b), min = Math.min(r,g,b), d = max-min, l = (max+min)/2;
      let h = 0, sat = 0; if (d > 0.0001) { sat = d/(1-Math.abs(2*l-1)); h = max===r ? ((g-b)/d+(g<b?6:0))*60 : max===g ? ((b-r)/d+2)*60 : ((r-g)/d+4)*60; }
      const ts = Math.round(Math.max(18, Math.min(44, sat*46))), bs = Math.round(Math.max(24, Math.min(68, sat*65)));
      root.setProperty('--surface', `hsl(${Math.round(h)}, ${ts}%, 10.5%)`);
      root.setProperty('--hover', `hsl(${Math.round(h)}, ${ts}%, 16%)`);
      root.setProperty('--border', `hsla(${Math.round(h)}, ${bs}%, 72%, 0.22)`);
    }
    document.getElementById('shield-cnt').textContent = s.blocked_count > 99 ? '99+' : String(s.blocked_count || 0);
    document.getElementById('pin-label').textContent = s.pin_chrome ? 'Auto-Hide Top Bar' : 'Always Show Top Bar';
    document.getElementById('sb-label').textContent = s.sidebar_collapsed ? 'Show Sidebar' : 'Hide Sidebar';
    document.getElementById('side-label').textContent = s.sidebar_side === 'right' ? 'Move Sidebar to Left' : 'Move Sidebar to Right';
    const ub = document.getElementById('upd-badge');
    if (ub) { ub.style.display = s.update_available ? 'inline-flex' : 'none'; ub.textContent = s.latest_version ? ('v' + s.latest_version) : 'New'; }
  };
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape') send({ type: 'close' }); });
</script>
</body>
</html>
"####;

/// Floating top-center Exit Fullscreen button (native overlay window so it floats above YouTube, Netflix, DRM & iframe players!).
pub const FS_EXIT_HTML: &str = r####"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<style>
  html, body {
    margin: 0; padding: 0; width: 100%; height: 100%;
    background: transparent !important;
    overflow: hidden;
    user-select: none;
    -webkit-user-select: none;
    display: flex;
    align-items: flex-start;
    justify-content: center;
    padding-top: 16px;
    box-sizing: border-box;
  }
  .fs-exit-btn {
    width: 42px; height: 42px;
    border-radius: 50%;
    border: 1px solid rgba(255, 255, 255, 0.24);
    background: rgba(18, 21, 29, 0.86);
    backdrop-filter: blur(18px);
    -webkit-backdrop-filter: blur(18px);
    color: #f5f7fb;
    display: grid;
    place-items: center;
    cursor: pointer;
    box-shadow: 0 12px 30px rgba(0, 0, 0, 0.56), inset 0 1px 0 rgba(255, 255, 255, 0.14);
    opacity: 0;
    transform: translateY(-18px) scale(0.84);
    pointer-events: none;
    transition:
      opacity 180ms cubic-bezier(0.22, 1, 0.36, 1),
      transform 230ms cubic-bezier(0.22, 1, 0.36, 1),
      background 140ms ease,
      border-color 140ms ease;
  }
  body.open .fs-exit-btn {
    opacity: 1;
    transform: translateY(0) scale(1);
    pointer-events: auto;
  }
  .fs-exit-btn:hover {
    background: rgba(239, 68, 68, 0.90);
    border-color: rgba(255, 255, 255, 0.36);
    transform: translateY(0) scale(1.06);
  }
  .fs-exit-btn:active {
    transform: translateY(0) scale(0.94);
  }
  body.reduced-motion .fs-exit-btn {
    transition: none !important;
  }
</style>
</head>
<body>
  <button type="button" class="fs-exit-btn" id="btn" title="Exit Fullscreen (Esc)" aria-label="Exit Fullscreen">
    <svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.4" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>
  </button>
<script>
  const send = (obj) => window.ipc.postMessage(JSON.stringify(obj));
  const btn = document.getElementById('btn');
  btn.addEventListener('click', (e) => {
    e.preventDefault();
    e.stopPropagation();
    document.body.classList.remove('open');
    send({ type: 'exit' });
  });
  window.__FS_EXIT_SET_OPEN__ = (open) => {
    document.body.classList.toggle('open', Boolean(open));
  };
  window.__FS_EXIT_REDUCED__ = (r) => {
    document.body.classList.toggle('reduced-motion', Boolean(r));
  };
</script>
</body>
</html>
"####;

/// Apple-like Sequoia floating Downloads popover (replaces Edge's built-in popup while keeping Sequoia's theme!).
pub const DOWNLOAD_POPUP_HTML: &str = r####"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<style>
  :root {
    --surface: #12151d;
    --card: rgba(255, 255, 255, 0.042);
    --hover: rgba(255, 255, 255, 0.085);
    --border: rgba(255, 255, 255, 0.13);
    --text: #f5f7fb;
    --text-2: #8e98ae;
    --accent: #3b82f6;
    --green: #34d399;
    --red: #f87171;
    --ease: cubic-bezier(0.22, 1, 0.36, 1);
  }
  @font-face { font-family: "Sequoia Emoji"; src: local("Segoe UI Emoji"); size-adjust: 120%; }
  * { box-sizing: border-box; margin: 0; padding: 0; user-select: none; }
  html, body {
    width: 100%; height: 100%; overflow: hidden;
    background: transparent !important; color: var(--text);
    font-family: "SF Pro Display", "SF Pro Text", "SF Pro Rounded", "Sequoia Emoji", "Segoe UI Emoji", -apple-system, BlinkMacSystemFont, system-ui, sans-serif;
    font-size: 12.6px; -webkit-font-smoothing: antialiased;
  }
  .wrap { width: 100%; height: 100%; padding: 10px 20px 26px 20px; }
  .pop {
    width: 100%; max-height: 100%;
    border-radius: 19px;
    border: 1px solid var(--border);
    background: var(--surface);
    box-shadow: 0 18px 44px rgba(0, 0, 0, 0.50), 0 4px 12px rgba(0, 0, 0, 0.28), inset 0 1px 0 rgba(255, 255, 255, 0.08);
    display: flex; flex-direction: column; overflow: hidden;
    animation: dlIn 200ms var(--ease);
  }
  @keyframes dlIn {
    from { opacity: 0; transform: translateY(-8px) scale(0.96); }
    to { opacity: 1; transform: translateY(0) scale(1); }
  }
  .head {
    display: flex; align-items: center; justify-content: space-between;
    padding: 13px 13px 10px 16px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.07);
  }
  .head h3 { font-size: 14px; font-weight: 680; letter-spacing: -0.02em; }
  .head-acts { display: flex; align-items: center; gap: 3px; }
  .ibtn {
    width: 28px; height: 28px; border: 0; border-radius: 999px;
    background: transparent; color: var(--text-2);
    display: grid; place-items: center; cursor: pointer;
    transition: background 140ms var(--ease), color 140ms var(--ease), transform 120ms var(--ease);
  }
  .ibtn:hover { background: var(--hover); color: #fff; }
  .ibtn:active { transform: scale(0.92); }
  .ibtn svg { width: 14.5px; height: 14.5px; }

  .list {
    padding: 8px 10px;
    display: flex; flex-direction: column; gap: 6px;
    overflow-y: auto; max-height: 238px;
  }
  .list::-webkit-scrollbar { width: 4px; }
  .list::-webkit-scrollbar-thumb { background: rgba(255,255,255,0.16); border-radius: 99px; }

  .row {
    display: flex; align-items: center; gap: 11px;
    padding: 9px 10px; border-radius: 13px;
    background: var(--card); border: 1px solid rgba(255,255,255,0.055);
    transition: background 140ms var(--ease), border-color 140ms var(--ease);
  }
  .row:hover { background: var(--hover); border-color: rgba(255,255,255,0.10); }
  .orb {
    width: 34px; height: 34px; border-radius: 11px; flex-shrink: 0;
    background: rgba(59, 130, 246, 0.16); color: #60a5fa;
    display: grid; place-items: center;
  }
  .orb.done { background: rgba(52, 211, 153, 0.15); color: var(--green); }
  .orb.fail { background: rgba(248, 113, 113, 0.14); color: var(--red); }
  .orb svg { width: 16px; height: 16px; }

  .meta { flex: 1; min-width: 0; }
  .name {
    font-size: 12.6px; font-weight: 600; letter-spacing: -0.01em;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .sub {
    margin-top: 2px; font-size: 11px; color: var(--text-2);
    font-variant-numeric: tabular-nums;
    white-space: nowrap; overflow: hidden; text-overflow: ellipsis;
  }
  .sub.fail { color: var(--red); }
  .bar {
    width: 100%; height: 3.5px; border-radius: 999px;
    background: rgba(255, 255, 255, 0.10); overflow: hidden; margin-top: 6px;
  }
  .fill {
    height: 100%; border-radius: 999px;
    background: var(--accent);
    transition: width 220ms var(--ease);
  }
  .acts { display: flex; align-items: center; gap: 3px; flex-shrink: 0; }
  .pill-open {
    height: 24px; padding: 0 9px; border: 0; border-radius: 999px;
    background: rgba(255,255,255,0.10); color: #fff;
    font-size: 11px; font-weight: 600; cursor: pointer; font-family: inherit;
    transition: background 130ms var(--ease);
  }
  .pill-open:hover { background: var(--accent); }
  .xbtn {
    width: 22px; height: 22px; border: 0; border-radius: 50%;
    background: transparent; color: var(--text-2); font-size: 11px;
    display: grid; place-items: center; cursor: pointer;
    transition: background 130ms var(--ease), color 130ms var(--ease);
  }
  .xbtn:hover { background: rgba(248, 113, 113, 0.22); color: var(--red); }

  .foot {
    padding: 8px 10px 10px 10px;
    border-top: 1px solid rgba(255, 255, 255, 0.065);
  }
  .all-btn {
    width: 100%; height: 32px; border: 0; border-radius: 10px;
    background: rgba(255, 255, 255, 0.06); color: #eef2fa;
    font-size: 12px; font-weight: 600; font-family: inherit; cursor: pointer;
    transition: background 140ms var(--ease);
  }
  .all-btn:hover { background: rgba(255, 255, 255, 0.12); }
  .empty { text-align: center; color: var(--text-2); padding: 26px 12px; font-size: 12.2px; }
</style>
</head>
<body>
<div class="wrap">
  <div class="pop">
    <div class="head">
      <h3>Downloads</h3>
      <div class="head-acts">
        <button class="ibtn" id="btn-dir" title="Open Downloads Folder">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M4 20h16a2 2 0 0 0 2-2V8a2 2 0 0 0-2-2h-7.93a2 2 0 0 1-1.66-.9l-.82-1.2A2 2 0 0 0 7.93 3H4a2 2 0 0 0-2 2v13c0 1.1.9 2 2 2Z"/></svg>
        </button>
        <button class="ibtn" id="btn-close" title="Close">
          <svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg>
        </button>
      </div>
    </div>
    <div class="list" id="list"></div>
    <div class="foot">
      <button class="all-btn" id="btn-all">Show All Downloads</button>
    </div>
  </div>
</div>
<script>
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  const listEl = document.getElementById('list');
  const esc = (s) => String(s || '').replace(/[&<>"']/g, c => ({ '&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;' }[c]));
  const fmtBytes = (b) => {
    const n = Number(b || 0);
    if (!n || n <= 0) return '0 B';
    if (n < 1024) return n + ' B';
    if (n < 1048576) return (n / 1024).toFixed(1) + ' KB';
    if (n < 1073741824) return (n / 1048576).toFixed(1) + ' MB';
    return (n / 1073741824).toFixed(2) + ' GB';
  };
  const fmtEta = (s) => {
    if (s === null || s === undefined || isNaN(s) || s <= 0) return '';
    const v = Math.round(Number(s));
    if (v < 60) return v + 's left';
    const m = Math.floor(v / 60);
    if (m < 60) return `${m}m ${v % 60}s left`;
    return `${Math.floor(m / 60)}h ${m % 60}m left`;
  };
  const kindSvg = (k) => k === 'video'
    ? '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="5 3 19 12 5 21 5 3"/></svg>'
    : (k === 'audio'
        ? '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>'
        : (k === 'image'
            ? '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8.5" cy="8.5" r="1.5"/><path d="m21 15-5-5L5 21"/></svg>'
            : '<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>'));

  function applyTheme(hex, accent) {
    const root = document.documentElement.style;
    if (accent && accent.startsWith('#')) root.setProperty('--accent', accent);
    else if (hex && hex.startsWith('#')) root.setProperty('--accent', hex);
    else root.setProperty('--accent', '#3b82f6');
    if (!hex || hex.length !== 7 || hex[0] !== '#') {
      root.removeProperty('--surface'); root.removeProperty('--border');
      return;
    }
    const n = parseInt(hex.slice(1), 16);
    const r = ((n>>16)&255)/255, g = ((n>>8)&255)/255, b = (n&255)/255;
    const max = Math.max(r,g,b), min = Math.min(r,g,b), d = max-min, l = (max+min)/2;
    let h = 0, s = 0;
    if (d > 0.0001) { s = d/(1-Math.abs(2*l-1)); h = max===r ? ((g-b)/d+(g<b?6:0))*60 : max===g ? ((b-r)/d+2)*60 : ((r-g)/d+4)*60; }
    const ts = Math.round(Math.max(18, Math.min(44, s*46))), bs = Math.round(Math.max(24, Math.min(68, s*65)));
    root.setProperty('--surface', `hsl(${Math.round(h)}, ${ts}%, 10%)`);
    root.setProperty('--border', `hsla(${Math.round(h)}, ${bs}%, 72%, 0.22)`);
  }

  window.__DL_SYNC__ = (p) => {
    applyTheme(p.theme_color || '', p.accent_color || '');
    const items = (p.items || []).slice(0, 4);
    if (!items.length) {
      listEl.innerHTML = '<div class="empty">No recent downloads.</div>';
      return;
    }
    listEl.innerHTML = items.map(it => {
      if (!it.done) {
        const sz = it.total_bytes > 0 ? `${fmtBytes(it.bytes_received)} of ${fmtBytes(it.total_bytes)}` : fmtBytes(it.bytes_received);
        const spd = it.speed_bps > 0 ? `${fmtBytes(it.speed_bps)}/s` : '';
        const eta = fmtEta(it.eta_secs);
        const sub = [spd, sz, eta].filter(Boolean).join(' · ');
        return `<div class="row">
          <div class="orb">${kindSvg(it.kind)}</div>
          <div class="meta">
            <div class="name" title="${esc(it.file_name)}">${esc(it.file_name || 'Downloading...')}</div>
            <div class="sub">${esc(sub || 'Starting...')}</div>
            <div class="bar"><div class="fill" style="width:${Math.max(3, Math.min(100, it.progress || 0))}%"></div></div>
          </div>
          <div class="acts"><button class="xbtn" data-x="${it.id}" title="Cancel">✕</button></div>
        </div>`;
      }
      const cls = it.failed ? 'fail' : 'done';
      const sz = it.total_bytes > 0 ? fmtBytes(it.total_bytes) : (it.bytes_received > 0 ? fmtBytes(it.bytes_received) : '');
      const sub = it.failed ? (it.status || 'Canceled') : (['Completed', sz].filter(Boolean).join(' · '));
      return `<div class="row">
        <div class="orb ${cls}">${kindSvg(it.kind)}</div>
        <div class="meta">
          <div class="name" title="${esc(it.file_name)}">${esc(it.file_name || it.status || 'File')}</div>
          <div class="sub ${cls}">${esc(sub)}</div>
        </div>
        <div class="acts">
          ${!it.failed && it.file_path ? `<button class="pill-open" data-open="${esc(it.file_path)}">Open</button>` : ''}
          <button class="xbtn" data-x="${it.id}" title="Remove">✕</button>
        </div>
      </div>`;
    }).join('');
    listEl.querySelectorAll('[data-open]').forEach(b => b.addEventListener('click', () => send({ type: 'open_file', path: b.dataset.open })));
    listEl.querySelectorAll('[data-x]').forEach(b => b.addEventListener('click', () => send({ type: 'cancel_or_remove', id: Number(b.dataset.x) })));
  };

  document.getElementById('btn-dir').addEventListener('click', () => send({ type: 'open_dir' }));
  document.getElementById('btn-all').addEventListener('click', () => send({ type: 'open_all' }));
  document.getElementById('btn-close').addEventListener('click', () => send({ type: 'close' }));
  document.addEventListener('keydown', (e) => { if (e.key === 'Escape') send({ type: 'close' }); });
</script>
</body>
</html>
"####;

/// Unified centered macOS-style Sequoia Settings window with 0ms instant client-side section switching!
pub const PANEL_HTML: &str = r####"<!DOCTYPE html>
<html lang="en" data-motion="full">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<style>
  :root {
    --bg: #12151c; --rail: #0c0e13; --card: #1a1e28; --hover: #232836;
    --border: rgba(255,255,255,0.11);
    --text: #f3f5fa; --text-2: #8c95ab;
    --accent: #3b82f6; --accent-soft: rgba(59,130,246,0.22); --accent-border: rgba(59,130,246,0.62); --accent-text: #ffffff;
    --blue: #3b82f6; --green: #22c55e;
    --ease: cubic-bezier(0.22, 1, 0.36, 1);
  }
  @font-face { font-family: "Sequoia Emoji"; src: local("Segoe UI Emoji"); size-adjust: 120%; }
  * { box-sizing: border-box; margin: 0; padding: 0; }
  html, body { width: 100%; height: 100%; overflow: hidden; background: transparent !important; color: var(--text); font-family: "SF Pro Display", "SF Pro Text", "SF Pro Rounded", "Sequoia Emoji", "Segoe UI Emoji", -apple-system, BlinkMacSystemFont, system-ui, sans-serif; font-size: 13px; -webkit-font-smoothing: antialiased; }
  button, input, select, textarea { font-family: inherit; }
  html[data-motion="reduced"] * { transition-duration: 0.01ms !important; animation: none !important; }

  .wrap { width: 100%; height: 100%; padding: 32px; }
  .modal {
    display: flex; width: 100%; height: 100%;
    border-radius: 20px; border: 1px solid var(--border);
    background: var(--bg); overflow: hidden;
    box-shadow: 0 8px 18px rgba(0, 0, 0, 0.34), 0 2px 6px rgba(0, 0, 0, 0.20);
    animation: modalIn 190ms var(--ease);
  }
  @keyframes modalIn { from { opacity: 0; transform: scale(0.96); } to { opacity: 1; transform: scale(1); } }

  .rail {
    width: 214px; flex-shrink: 0; background: var(--rail);
    border-right: 1px solid rgba(255,255,255,0.07);
    display: flex; flex-direction: column; padding: 18px 12px 14px 12px; gap: 4px;
  }
  .rail-brand {
    display: flex; align-items: center; gap: 9px;
    padding: 4px 10px 14px 10px; margin-bottom: 4px;
    border-bottom: 1px solid rgba(255,255,255,0.06);
    cursor: grab;
  }
  .rail-brand:active { cursor: grabbing; }
  .brand-mark {
    width: 28px; height: 28px; border-radius: 8px;
    overflow: hidden; flex-shrink: 0;
    box-shadow: 0 2px 8px rgba(0, 0, 0, 0.35);
  }
  .rail-brand h1 { font-size: 14.5px; font-weight: 700; letter-spacing: -0.02em; }
  .rail-brand span { font-size: 10.5px; color: var(--text-2); display: block; margin-top: 1px; }

  .nav-btn {
    width: 100%; height: 36px; border: 0; border-radius: 10px;
    background: transparent; color: var(--text-2);
    display: flex; align-items: center; gap: 10px; padding: 0 11px;
    font-size: 12.6px; font-weight: 550; cursor: pointer; text-align: left;
    transition: background 140ms var(--ease), color 140ms var(--ease);
  }
  .nav-btn:hover { background: #161a24; color: var(--text); }
  .nav-btn.active { background: #222736; color: #fff; font-weight: 600; }
  .nav-btn svg { width: 15.5px; height: 15.5px; flex-shrink: 0; opacity: 0.85; }
  .nav-btn.active svg { color: var(--accent); opacity: 1; }
  .nav-badge { margin-left: auto; padding: 1px 7px; border-radius: 99px; background: rgba(34,197,94,0.18); color: #4ade80; font-size: 10.2px; font-weight: 700; }

  .main { flex: 1; min-width: 0; display: flex; flex-direction: column; background: var(--bg); }
  .main-head {
    height: 54px; flex-shrink: 0; padding: 0 18px 0 24px;
    border-bottom: 1px solid rgba(255,255,255,0.06);
    display: flex; align-items: center; justify-content: space-between;
    cursor: grab;
  }
  .main-head:active { cursor: grabbing; }
  .main-head h2 { font-size: 17px; font-weight: 700; letter-spacing: -0.02em; }
  .close-btn {
    width: 30px; height: 30px; border: 0; border-radius: 9px;
    background: transparent; color: var(--text-2); cursor: pointer;
    display: grid; place-items: center; transition: background 140ms var(--ease), color 140ms var(--ease);
  }
  .close-btn:hover { background: var(--hover); color: #fff; }

  .content { flex: 1; overflow-y: auto; padding: 20px 26px 28px 26px; }
  .content::-webkit-scrollbar { width: 6px; }
  .content::-webkit-scrollbar-thumb { background: rgba(255,255,255,0.14); border-radius: 99px; }
  .grid-2 { display: grid; grid-template-columns: 1fr 1fr; gap: 14px; align-items: start; }
  .settings-stack { display: flex; flex-direction: column; gap: 14px; width: 100%; }
  .theme-grid { display: flex; flex-wrap: wrap; gap: 8px; margin-top: 12px; }
  .theme-pill { position: relative; display: inline-flex; align-items: center; gap: 7px; padding: 7px 12px; border-radius: 999px; border: 1px solid rgba(255,255,255,0.09); background: rgba(255,255,255,0.03); color: var(--text-2); font-size: 11.8px; font-weight: 550; white-space: nowrap; cursor: pointer; transition: all 140ms var(--ease); }
  .theme-pill:hover { background: rgba(255,255,255,0.07); color: #fff; }
  .theme-pill.active { background: var(--accent-soft); border-color: var(--accent-border); color: #fff; font-weight: 600; }
  .theme-dot { width: 13px; height: 13px; border-radius: 50%; flex-shrink: 0; border: 1px solid rgba(255,255,255,0.28); }
  .theme-dot.rainbow { background: conic-gradient(#ef4444, #f59e0b, #10b981, #06b6d4, #3b82f6, #8b5cf6, #ec4899, #ef4444); }
  .swatch-pick { position: relative; width: 24px; height: 24px; border-radius: 50%; border: 2px solid rgba(255,255,255,0.28); background: conic-gradient(#ef4444, #f59e0b, #10b981, #06b6d4, #3b82f6, #8b5cf6, #ec4899, #ef4444); cursor: pointer; overflow: hidden; flex-shrink: 0; transition: transform 140ms var(--ease); }
  .swatch-pick:hover { transform: scale(1.1); }
  .hidden-color-input { position: absolute; inset: 0; width: 100%; height: 100%; opacity: 0; cursor: pointer; border: 0; padding: 0; }
  .font-preview { margin-top: 10px; padding: 12px 14px; border-radius: 12px; background: rgba(255,255,255,0.035); border: 1px solid rgba(255,255,255,0.07); display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .font-preview strong { font-size: 13.5px; font-weight: 650; letter-spacing: -0.02em; }
  .font-preview span { font-size: 17px; letter-spacing: 2px; }
  @media (max-width: 720px) { .grid-2 { grid-template-columns: 1fr; } .theme-grid { grid-template-columns: repeat(2, 1fr); } .rail { width: 178px; } }

  .section-title { font-size: 10.8px; font-weight: 650; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-2); margin: 14px 0 8px 2px; }
  .section-title:first-child { margin-top: 2px; }
  .search-box { width: 100%; height: 35px; padding: 0 12px; border-radius: 10px; border: 1px solid rgba(255,255,255,0.09); background: #0c0e13; color: var(--text); font-size: 12.6px; outline: 0; margin-bottom: 11px; }
  .search-box:focus { border-color: var(--accent); }
  .btn { border: 1px solid rgba(255,255,255,0.09); border-radius: 10px; padding: 8px 13px; background: var(--hover); color: #fff; font-size: 12px; font-weight: 600; cursor: pointer; display: inline-flex; align-items: center; justify-content: center; gap: 5px; transition: background 140ms var(--ease); }
  .btn:hover { background: #2b3244; }
  .btn-primary { background: var(--blue); border-color: transparent; }
  .btn-primary:hover { background: #2563eb; }
  .btn-emerald { background: var(--accent); border-color: transparent; color: var(--accent-text); }
  .btn-emerald:hover { filter: brightness(1.1); background: var(--accent); }
  .btn-green { background: #16a34a; border-color: transparent; }
  .btn-green:hover { background: #15803d; }
  .btn-danger { background: rgba(239,68,68,0.16); border-color: rgba(239,68,68,0.35); color: #fca5a5; }
  .btn-full { width: 100%; margin-bottom: 10px; }
  .row-actions { display: flex; gap: 8px; margin-bottom: 11px; }

  .item { display: flex; align-items: center; gap: 11px; padding: 9px 11px; border-radius: 11px; margin-bottom: 5px; cursor: pointer; background: var(--card); border: 1px solid transparent; transition: background 130ms var(--ease), border-color 130ms var(--ease); }
  .item:hover { background: var(--hover); border-color: rgba(255,255,255,0.09); }
  .item-badge { width: 30px; height: 30px; border-radius: 8px; flex-shrink: 0; background: #252b3b; color: #fff; display: grid; place-items: center; font-size: 12px; font-weight: 700; }
  .item-main { flex: 1; min-width: 0; }
  .item-title { font-size: 12.6px; font-weight: 600; white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }
  .item-sub { font-size: 11px; color: var(--text-2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; margin-top: 1px; }
  .item-actions { display: flex; gap: 3px; opacity: 0; transition: opacity 120ms var(--ease); }
  .item:hover .item-actions { opacity: 1; }
  .mini-btn { width: 25px; height: 25px; border: 0; border-radius: 6px; background: transparent; color: var(--text-2); cursor: pointer; display: grid; place-items: center; }
  .mini-btn:hover { background: rgba(255,255,255,0.14); color: #fff; }
  .mini-btn.del:hover { background: rgba(239,68,68,0.28); color: #fca5a5; }
  .empty { text-align: center; color: var(--text-2); padding: 40px 16px; font-size: 12.8px; line-height: 1.5; }

  .card { background: rgba(255,255,255,0.032); border: 1px solid rgba(255,255,255,0.075); border-radius: 15px; padding: 16px 18px; margin-bottom: 0; }
  .card + .card { margin-top: 12px; }
  .settings-stack .card + .card { margin-top: 0; }
  .card-title-sm { font-size: 11px; font-weight: 650; text-transform: uppercase; letter-spacing: 0.06em; color: var(--text-2); margin: 2px 0 8px 4px; }
  .wp-preview { width: 100%; height: 108px; border-radius: 10px; margin: 10px 0; background-size: cover; background-position: center; border: 1px solid rgba(255,255,255,0.08); position: relative; overflow: hidden; }
  .wp-preview-dim { position: absolute; inset: 0; background: #000; pointer-events: none; }
  .wp-btns { display: flex; gap: 8px; }
  .wp-btns .btn { flex: 1; }

  .switch { position: relative; width: 44px; height: 24px; flex-shrink: 0; border-radius: 999px; border: 0; background: #2c3242; cursor: pointer; transition: background 180ms var(--ease); }
  .switch.on { background: var(--green); }
  .switch.accent.on { background: var(--accent); }
  .switch::after { content: ""; position: absolute; left: 3px; top: 3px; width: 18px; height: 18px; border-radius: 50%; background: #fff; transition: transform 200ms var(--ease); }
  .switch.on::after { transform: translateX(20px); }

  .slider-row { margin-top: 11px; }
  .slider-top { display: flex; justify-content: space-between; font-size: 11.6px; color: var(--text-2); margin-bottom: 6px; }
  .slider-top strong { color: var(--text); font-weight: 600; font-variant-numeric: tabular-nums; }
  input[type="range"] { -webkit-appearance: none; appearance: none; width: 100%; height: 5px; border-radius: 99px; background: #0c0e13; outline: 0; cursor: pointer; }
  input[type="range"]::-webkit-slider-thumb { -webkit-appearance: none; appearance: none; width: 16px; height: 16px; border-radius: 50%; background: #fff; border: 2px solid var(--accent); box-shadow: 0 2px 6px rgba(0,0,0,0.4); }

  .swatches { display: flex; gap: 8px; margin-top: 8px; flex-wrap: wrap; }
  .swatch { width: 24px; height: 24px; border-radius: 50%; border: 2px solid rgba(255,255,255,0.16); cursor: pointer; transition: transform 140ms var(--ease), border-color 140ms var(--ease); }
  .swatch:hover { transform: scale(1.1); }
  .swatch.active { border-color: #fff; box-shadow: 0 0 0 2px var(--accent); }

  .weight-row { display: grid; grid-template-columns: repeat(3, 1fr); gap: 6px; margin-top: 8px; }
  .mini-seg { padding: 7px 4px; border-radius: 8px; border: 1px solid rgba(255,255,255,0.09); background: #0c0e13; color: var(--text-2); font-size: 11.4px; font-weight: 600; cursor: pointer; transition: background 140ms var(--ease), color 140ms var(--ease); }
  .mini-seg.active { background: var(--accent-soft); border-color: var(--accent-border); color: #fff; }

  .shield-hero { display: flex; align-items: center; justify-content: space-between; gap: 10px; }
  .shield-left { display: flex; align-items: center; gap: 11px; }
  .shield-orb { width: 36px; height: 36px; border-radius: 10px; background: rgba(34,197,94,0.16); color: #4ade80; display: grid; place-items: center; flex-shrink: 0; }
  .shield-orb.off { background: #252b3b; color: var(--text-2); }
  .shield-orb.blue { background: rgba(59,130,246,0.18); color: #60a5fa; }
  .shield-orb.red { background: rgba(239,68,68,0.18); color: #f87171; }
  .shield-hero h3 { font-size: 13.8px; font-weight: 650; }
  .shield-hero p { font-size: 11.2px; color: var(--text-2); margin-top: 1px; }

  .stats-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 10px; margin-bottom: 12px; }
  .stat-val { font-size: 24px; font-weight: 700; font-variant-numeric: tabular-nums; }
  .stat-lbl { font-size: 11.2px; color: var(--text-2); }
  .add-row { display: flex; gap: 7px; margin-bottom: 9px; }
  .add-row input { flex: 1; height: 34px; padding: 0 11px; border-radius: 9px; border: 1px solid rgba(255,255,255,0.09); background: #0c0e13; color: var(--text); font-size: 12.2px; outline: 0; }
  .add-row input:focus { border-color: var(--accent); }
  .chip-list { display: flex; flex-wrap: wrap; gap: 6px; }
  .chip { display: inline-flex; align-items: center; gap: 5px; padding: 3px 10px; border-radius: 999px; font-size: 11.2px; background: #232836; }
  .chip button { border: 0; background: transparent; color: var(--text-2); cursor: pointer; font-size: 13px; }
  .log-row { display: flex; justify-content: space-between; align-items: center; padding: 6px 10px; border-radius: 8px; margin-bottom: 4px; background: #161a24; font-size: 11.4px; }
  .log-domain { color: #fca5a5; font-family: "SF Mono", ui-monospace, Consolas, monospace; font-size: 10.8px; }
  .log-time { color: var(--text-2); font-size: 10.4px; }

  .dl-bar { width: 100%; height: 6px; border-radius: 999px; background: #0c0e13; overflow: hidden; margin: 6px 0 4px; }
  .dl-bar-fill { height: 100%; border-radius: 999px; background: var(--accent); transition: width 180ms var(--ease); }
  .dl-status { font-size: 11px; color: var(--text-2); white-space: nowrap; overflow: hidden; text-overflow: ellipsis; }

  .setting-row { display: flex; align-items: center; justify-content: space-between; gap: 12px; }
  .setting-row + .setting-row { margin-top: 12px; padding-top: 12px; border-top: 1px solid rgba(255,255,255,0.06); }
  .setting-label { font-size: 12.8px; font-weight: 600; }
  .setting-desc { font-size: 11.2px; color: var(--text-2); margin-top: 2px; line-height: 1.38; }
  .side-seg { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; margin-top: 9px; }
  .side-seg.tri { grid-template-columns: repeat(3, 1fr); }
  .side-btn { padding: 8px; border-radius: 9px; border: 1px solid rgba(255,255,255,0.09); background: #0c0e13; color: var(--text-2); font-size: 12px; font-weight: 600; cursor: pointer; transition: background 140ms var(--ease), color 140ms var(--ease); }
  .side-btn.active { background: var(--accent-soft); border-color: var(--accent-border); color: #fff; }
  .engine-grid { display: grid; grid-template-columns: 1fr 1fr; gap: 7px; margin-top: 9px; }
  .engine-btn { padding: 8px; border-radius: 9px; border: 1px solid rgba(255,255,255,0.09); background: #0c0e13; color: var(--text-2); font-size: 12px; font-weight: 600; cursor: pointer; transition: background 140ms var(--ease), color 140ms var(--ease); }
  .engine-btn.active { background: var(--accent-soft); border-color: var(--accent-border); color: #fff; }
  .color-pick { width: 24px; height: 24px; border: 0; padding: 0; background: transparent; cursor: pointer; border-radius: 50%; overflow: hidden; }
  .accent-dot { width: 10px; height: 10px; border-radius: 50%; display: inline-block; margin-right: 5px; vertical-align: middle; }
  .path-box { margin-top: 7px; padding: 8px 10px; border-radius: 9px; background: #0c0e13; font-family: "SF Mono", ui-monospace, Consolas, monospace; font-size: 10.6px; color: var(--text-2); word-break: break-all; }
  .kbd-row { display: flex; justify-content: space-between; padding: 6px 0; font-size: 12px; border-bottom: 1px solid rgba(255,255,255,0.06); }
  .kbd-row:last-child { border-bottom: 0; }
  kbd { font-family: "SF Mono", ui-monospace, Consolas, monospace; font-size: 10.6px; padding: 2px 7px; border-radius: 5px; background: #232836; color: #fff; }
  .sc-row { display: flex; align-items: center; gap: 10px; padding: 8px 10px; border-radius: 10px; background: #141821; border: 1px solid rgba(255,255,255,0.05); margin-bottom: 5px; }
  .sc-dot { width: 28px; height: 28px; border-radius: 7px; background: #222736; display: grid; place-items: center; font-size: 11.5px; font-weight: 700; flex-shrink: 0; }
</style>
</head>
<body>
<div class="wrap">
  <div class="modal">
    <aside class="rail">
      <div class="rail-brand" id="drag-brand" title="Drag to move Settings">
        <div class="brand-mark">
          <img src="/app-icon.png" alt="Sequoia" style="width:100%;height:100%;object-fit:cover;display:block;" />
        </div>
        <div><h1>Sequoia</h1><span>Settings</span></div>
      </div>

      <button class="nav-btn" data-panel="settings"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><circle cx="12" cy="12" r="3"/><path d="M19.4 15a1.65 1.65 0 0 0 .33 1.82l.06.06a2 2 0 1 1-2.83 2.83l-.06-.06a1.65 1.65 0 0 0-1.82-.33 1.65 1.65 0 0 0-1 1.51V21a2 2 0 1 1-4 0v-.09a1.65 1.65 0 0 0-1-1.51 1.65 1.65 0 0 0-1.82.33l-.06.06a2 2 0 1 1-2.83-2.83l.06-.06a1.65 1.65 0 0 0 .33-1.82 1.65 1.65 0 0 0-1.51-1H3a2 2 0 1 1 0-4h.09a1.65 1.65 0 0 0 1.51-1 1.65 1.65 0 0 0-.33-1.82l-.06-.06a2 2 0 1 1 2.83-2.83l.06.06a1.65 1.65 0 0 0 1.82.33h.01a1.65 1.65 0 0 0 1-1.51V3a2 2 0 1 1 4 0v.09a1.65 1.65 0 0 0 1 1.51 1.65 1.65 0 0 0 1.82-.33l.06-.06a2 2 0 1 1 2.83 2.83l-.06.06a1.65 1.65 0 0 0-.33 1.82v.01a1.65 1.65 0 0 0 1.51 1H21a2 2 0 1 1 0 4h-.09a1.65 1.65 0 0 0-1.51 1z"/></svg><span>General</span></button>
      <button class="nav-btn" data-panel="appearance"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><circle cx="13.5" cy="6.5" r=".5" fill="currentColor"/><circle cx="17.5" cy="10.5" r=".5" fill="currentColor"/><circle cx="8.5" cy="7.5" r=".5" fill="currentColor"/><circle cx="6.5" cy="12.5" r=".5" fill="currentColor"/><path d="M12 2C6.5 2 2 6.5 2 12s4.5 10 10 10c.926 0 1.648-.746 1.648-1.688 0-.437-.18-.835-.437-1.125-.29-.289-.438-.652-.438-1.125a1.64 1.64 0 0 1 1.668-1.668h1.996c3.051 0 5.555-2.503 5.555-5.554C21.965 6.012 17.461 2 12 2z"/></svg><span>Appearance</span></button>
      <button class="nav-btn" data-panel="home"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="m3 9 9-7 9 7v11a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2z"/><path d="M9 22V12h6v10"/></svg><span>Home Page</span></button>
      <div style="height:1px;background:rgba(255,255,255,0.06);margin:6px 10px;"></div>
      <button class="nav-btn" data-panel="adblock"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg><span>Shield</span><span class="nav-badge" id="nav-shield">0</span></button>
      <button class="nav-btn" data-panel="extensions"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="M14.7 6.3a1 1 0 0 0 0 1.4l1.6 1.6a1 1 0 0 0 1.4 0l3.77-3.77a6 6 0 0 1-7.94 7.94l-6.91 6.91a2.12 2.12 0 0 1-3-3l6.91-6.91a6 6 0 0 1 7.94-7.94l-3.76 3.76z"/></svg><span>Extensions</span></button>
      <div style="height:1px;background:rgba(255,255,255,0.06);margin:6px 10px;"></div>
      <button class="nav-btn" data-panel="bookmarks"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="m19 21-7-4-7 4V5a2 2 0 0 1 2-2h10a2 2 0 0 1 2 2v16z"/></svg><span>Bookmarks</span></button>
      <button class="nav-btn" data-panel="history"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9"><path d="M3 12a9 9 0 1 0 3-6.7L3 8"/><path d="M3 3v5h5"/><path d="M12 7v5l3 2"/></svg><span>History</span></button>
      <button class="nav-btn" data-panel="downloads"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg><span>Downloads</span><span class="nav-badge" id="nav-dl" style="display:none;background:rgba(59,130,246,0.22);color:#60a5fa;">0</span></button>
      <button class="nav-btn" data-panel="updates" style="margin-top:auto;"><svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.9" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg><span>Updates</span><span class="nav-badge" id="nav-update" style="display:none;background:rgba(59,130,246,0.22);color:#60a5fa;">1</span></button>
    </aside>

    <section class="main">
      <div class="main-head" id="drag-head" title="Drag to move Settings">
        <h2 id="page-title">Settings</h2>
        <button class="close-btn" id="close-btn" title="Close (Esc)"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M18 6 6 18M6 6l12 12"/></svg></button>
      </div>
      <div class="content" id="content"></div>
    </section>
  </div>
</div>
<script>
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  const contentEl = document.getElementById('content');
  const titleEl = document.getElementById('page-title');
  const navShield = document.getElementById('nav-shield');
  const navDl = document.getElementById('nav-dl');
  const navUpdate = document.getElementById('nav-update');
  const TITLES = { settings: 'General', appearance: 'Appearance', home: 'Home Page', adblock: 'Sequoia Shield', extensions: 'Extensions', bookmarks: 'Bookmarks', history: 'History', downloads: 'Downloads', updates: 'Updates' };
  let state = null, searchQuery = '', newScColor = '#60a5fa';

  document.getElementById('close-btn').addEventListener('click', () => send({ type: 'close_panel' }));
  for (const el of [document.getElementById('drag-brand'), document.getElementById('drag-head')]) {
    el.addEventListener('mousedown', (e) => {
      if (e.button === 0 && !e.target.closest('button, input, a')) {
        send({ type: 'drag_panel' });
      }
    });
  }
  // 0ms instant client-side section switching (zero IPC stall!)
  document.querySelectorAll('.nav-btn').forEach(btn => btn.addEventListener('click', () => {
    const target = btn.dataset.panel;
    searchQuery = '';
    if (state) {
      state.panel = target;
      renderActiveSection();
    }
    send({ type: 'switch_panel', panel: target });
  }));

  function esc(s) { return String(s || '').replace(/[&<>"']/g, c => ({ '&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;' }[c])); }
  function hostOf(url) { try { return new URL(url).hostname.replace(/^www\./, ''); } catch { return ''; } }
  function relTime(ts) { if (!ts) return ''; const d = Math.max(0, Math.floor(Date.now()/1000) - ts); if (d < 10) return 'just now'; if (d < 60) return d + 's ago'; if (d < 3600) return Math.floor(d/60) + 'm ago'; if (d < 86400) return Math.floor(d/3600) + 'h ago'; return Math.floor(d/86400) + 'd ago'; }

  function renderBookmarks() {
    const can = state.active_url && state.active_url.startsWith('http') && !state.active_url.includes('rustbrowser.localhost');
    contentEl.innerHTML = `<div class="row-actions"><input class="search-box" id="panel-search" style="margin:0;flex:1;" placeholder="Search bookmarks..." value="${esc(searchQuery)}" />${can ? `<button class="btn btn-emerald" id="bm-toggle">${state.active_bookmarked ? '★ Saved' : '☆ Save Page'}</button>` : ''}</div><div id="list"></div>`;
    const tb = document.getElementById('bm-toggle'); if (tb) tb.addEventListener('click', () => send({ type: 'toggle_bookmark' }));
    document.getElementById('panel-search').addEventListener('input', (e) => { searchQuery = e.target.value; renderList(); });
    function renderList() {
      const q = searchQuery.trim().toLowerCase();
      const filtered = (state.bookmarks || []).filter(b => !q || b.title.toLowerCase().includes(q) || b.url.toLowerCase().includes(q));
      const listEl = document.getElementById('list');
      if (!filtered.length) { listEl.innerHTML = `<div class="empty">${q ? 'No matching bookmarks.' : 'No bookmarks yet. Press Ctrl+D on any page to save it.'}</div>`; return; }
      listEl.innerHTML = '';
      for (const b of filtered) {
        const host = hostOf(b.url); const row = document.createElement('div'); row.className = 'item';
        row.innerHTML = `<div class="item-badge">${esc((host || 'B').charAt(0).toUpperCase())}</div><div class="item-main"><div class="item-title">${esc(b.title)}</div><div class="item-sub">${esc(host || b.url)}</div></div><div class="item-actions"><button class="mini-btn open-new">↗</button><button class="mini-btn del">✕</button></div>`;
        row.addEventListener('click', () => send({ type: 'open_url', url: b.url, new_tab: false }));
        row.querySelector('.open-new').addEventListener('click', (e) => { e.stopPropagation(); send({ type: 'open_url', url: b.url, new_tab: true }); });
        row.querySelector('.del').addEventListener('click', (e) => { e.stopPropagation(); send({ type: 'remove_bookmark', id: b.id }); });
        listEl.appendChild(row);
      }
    }
    renderList();
  }

  function renderHistory() {
    contentEl.innerHTML = `<div class="row-actions"><input class="search-box" id="panel-search" style="margin:0;flex:1;" placeholder="Search history..." value="${esc(searchQuery)}" /><button class="btn btn-danger" id="clear-hist">Clear All</button></div><div id="list"></div>`;
    document.getElementById('clear-hist').addEventListener('click', () => send({ type: 'clear_history' }));
    document.getElementById('panel-search').addEventListener('input', (e) => { searchQuery = e.target.value; renderList(); });
    function renderList() {
      const q = searchQuery.trim().toLowerCase();
      const filtered = (state.history || []).filter(h => !q || h.title.toLowerCase().includes(q) || h.url.toLowerCase().includes(q));
      const listEl = document.getElementById('list');
      if (!filtered.length) { listEl.innerHTML = `<div class="empty">${q ? 'No matching history.' : 'Your browsing history will appear here.'}</div>`; return; }
      listEl.innerHTML = '';
      for (const h of filtered) {
        const host = hostOf(h.url); const row = document.createElement('div'); row.className = 'item';
        row.innerHTML = `<div class="item-badge">${esc((host || 'H').charAt(0).toUpperCase())}</div><div class="item-main"><div class="item-title">${esc(h.title)}</div><div class="item-sub">${esc(host)} · ${relTime(h.visited_at)}${h.visit_count > 1 ? ' · ' + h.visit_count + '×' : ''}</div></div><div class="item-actions"><button class="mini-btn open-new">↗</button><button class="mini-btn del">✕</button></div>`;
        row.addEventListener('click', () => send({ type: 'open_url', url: h.url, new_tab: false }));
        row.querySelector('.open-new').addEventListener('click', (e) => { e.stopPropagation(); send({ type: 'open_url', url: h.url, new_tab: true }); });
        row.querySelector('.del').addEventListener('click', (e) => { e.stopPropagation(); send({ type: 'remove_history', url: h.url }); });
        listEl.appendChild(row);
      }
    }
    renderList();
  }

  function renderAdblock() {
    const ab = state.adblock; const activeHost = hostOf(state.active_url);
    contentEl.innerHTML = `
      <div class="card shield-hero"><div class="shield-left"><div class="shield-orb ${ab.enabled ? '' : 'off'}"><svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg></div><div><h3>Sequoia Shield</h3><p>${ab.enabled ? ab.builtin_count + '+ filters · Anti-Redirect &amp; Ad Blocker · DRM-safe' : 'Protection paused'}</p></div></div><button class="switch ${ab.enabled ? 'on' : ''}" id="ab-toggle"></button></div>
      <div class="stats-grid"><div class="card" style="margin:0;"><div class="stat-val" style="color:${ab.enabled ? '#4ade80' : 'var(--text-2)'}">${ab.active_tab_blocked}</div><div class="stat-lbl">Blocked this tab</div></div><div class="card" style="margin:0;"><div class="stat-val">${ab.total_blocked}</div><div class="stat-lbl">Blocked this session</div></div></div>
      ${activeHost && activeHost !== 'rustbrowser.localhost' ? `<button class="btn btn-full ${ab.current_host_allowlisted ? 'btn-primary' : ''}" id="allow-host-btn">${ab.current_host_allowlisted ? '✓ Whitelisted: ' + esc(activeHost) : 'Allow ads on ' + esc(activeHost)}</button>` : ''}
      <div class="grid-2">
        <div class="card" style="margin:0;"><div class="section-title" style="margin-top:0;">Custom Blocklist</div>
          <div class="add-row"><input id="custom-domain-input" placeholder="e.g. ads.example.com" /><button class="btn btn-primary" id="add-custom-btn">Block</button></div>
          <div class="chip-list" id="custom-chips"></div>
        </div>
        <div class="card" style="margin:0;"><div class="section-title" style="margin-top:0;">Recently Blocked</div><div id="recent-logs"></div></div>
      </div>`;
    document.getElementById('ab-toggle').addEventListener('click', () => send({ type: 'set_adblock_enabled', enabled: !ab.enabled }));
    const al = document.getElementById('allow-host-btn'); if (al) al.addEventListener('click', () => send({ type: 'toggle_allowlist', domain: activeHost }));
    const inp = document.getElementById('custom-domain-input');
    const sub = () => { if (inp.value.trim()) { send({ type: 'add_custom_block', domain: inp.value.trim() }); inp.value = ''; } };
    document.getElementById('add-custom-btn').addEventListener('click', sub);
    inp.addEventListener('keydown', (e) => { if (e.key === 'Enter') sub(); });
    const cc = document.getElementById('custom-chips');
    if (!ab.custom_domains.length) cc.innerHTML = '<span style="font-size:11.5px;color:var(--text-2);">No custom rules yet.</span>';
    else for (const d of ab.custom_domains) { const c = document.createElement('span'); c.className = 'chip'; c.innerHTML = `${esc(d)} <button>×</button>`; c.querySelector('button').addEventListener('click', () => send({ type: 'remove_custom_block', domain: d })); cc.appendChild(c); }
    const lg = document.getElementById('recent-logs');
    if (!ab.recent_blocked.length) lg.innerHTML = '<div style="font-size:11.5px;color:var(--text-2);">No trackers blocked yet.</div>';
    else for (const e of ab.recent_blocked.slice(0, 12)) { const r = document.createElement('div'); r.className = 'log-row'; r.innerHTML = `<span class="log-domain">${esc(e.domain)}</span><span class="log-time">${relTime(e.timestamp)}</span>`; lg.appendChild(r); }
  }

  function renderExtensions() {
    const dl = state.downloader || { yt_dlp_ready: false, ffmpeg_ready: false, installing_tools: false, install_status: '', items: [] };
    const isYt = (state.active_url || '').toLowerCase().includes('youtube.com/watch') || (state.active_url || '').toLowerCase().includes('youtu.be/') || (state.active_url || '').toLowerCase().includes('youtube.com/shorts/') || (state.active_url || '').toLowerCase().includes('music.youtube.com/watch');
    contentEl.innerHTML = `
      <div class="card">
        <div class="shield-hero" style="margin-bottom:10px;"><div class="shield-left"><div class="shield-orb red"><svg width="17" height="17" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 3v12m0 0-4-4m4 4 4-4M4 19h16"/></svg></div><div><h3>Universal Downloader</h3><p>${dl.yt_dlp_ready ? (dl.ffmpeg_ready ? '1,000+ sites, carousels, images &amp; direct links (max quality)' : 'Install ffmpeg for max quality video &amp; MP3 audio') : 'Needs yt-dlp &amp; ffmpeg'}</p></div></div>
          <div style="display:flex;gap:7px;">
            <button class="btn" id="dl-pick-btn">Change Folder</button>
            <button class="btn" id="dl-open-btn">Open Downloads</button>
          </div>
        </div>
        <div class="path-box" style="margin-bottom:10px;display:flex;align-items:center;justify-content:space-between;gap:8px;"><span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;" title="${esc(dl.output_dir || '')}">${esc(dl.output_dir || '')}</span><button class="btn" id="dl-reset-dir-btn" style="height:22px;padding:0 8px;font-size:10.4px;flex-shrink:0;">Default</button></div>
        ${!dl.yt_dlp_ready || !dl.ffmpeg_ready ? `<button class="btn btn-primary btn-full" id="dl-install-btn" ${dl.installing_tools ? 'disabled' : ''}>${dl.installing_tools ? 'Installing...' : 'Install yt-dlp &amp; ffmpeg (1-Click)'}</button>` : ''}
        ${dl.install_status ? `<div class="dl-status" style="margin-bottom:8px;">${esc(dl.install_status)}</div>` : ''}
        <div class="add-row" style="margin-bottom:0;">
          <input id="yt-url-input" placeholder="Paste any video, audio, or direct media URL..." value="${isYt ? esc(state.active_url) : ''}" />
          <button class="btn btn-primary" id="dl-video-btn">Download Video</button>
          <button class="btn btn-green" id="dl-audio-btn">Download Audio</button>
        </div>
        <div style="display:flex;justify-content:flex-end;margin-top:8px;">
          <button class="btn" id="dl-view-hist-btn" style="height:26px;padding:0 10px;font-size:11px;">View Download History →</button>
        </div>
      </div>
      <div class="grid-2">
        <div>
          <div class="section-title" style="margin-top:4px;">Built-in Extensions</div>
          <div class="card"><div class="setting-row"><div class="shield-left"><div class="shield-orb ${state.adblock.enabled ? '' : 'off'}"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg></div><div><div class="setting-label">Sequoia Shield</div><div class="setting-desc">Ads, trackers, fishy redirects &amp; popunder blocker.</div></div></div><button class="switch ${state.adblock.enabled ? 'on' : ''}" id="ext-ublock"></button></div></div>
          <div class="card">
            <div class="setting-row"><div class="shield-left"><div class="shield-orb blue"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg></div><div><div class="setting-label">Sequoia Dark</div><div class="setting-desc">Smart dark mode without distorting photos or colors.</div></div></div><button class="switch accent ${state.dark_mode_sites ? 'on' : ''}" id="ext-dark"></button></div>
            <div class="slider-row">
              <div class="slider-top"><span>Brightness</span><strong id="dk-b-val">${state.dark_mode_brightness ?? 100}%</strong></div>
              <input type="range" id="dk-b-slider" min="70" max="115" value="${state.dark_mode_brightness ?? 100}" />
            </div>
            <div class="slider-row">
              <div class="slider-top"><span>Contrast</span><strong id="dk-c-val">${state.dark_mode_contrast ?? 100}%</strong></div>
              <input type="range" id="dk-c-slider" min="85" max="125" value="${state.dark_mode_contrast ?? 100}" />
            </div>
            ${(() => {
              const h = hostOf(state.active_url);
              if (!h || h === 'rustbrowser.localhost') return '';
              const paused = (state.dark_mode_disabled_hosts || []).includes(h);
              return `<button class="btn btn-full" id="dk-site-btn" style="margin-top:10px;margin-bottom:0;">${paused ? 'Enable Sequoia Dark on ' + esc(h) : 'Pause Sequoia Dark on ' + esc(h)}</button>`;
            })()}
          </div>
          <div class="card">
            <div class="setting-row"><div class="shield-left"><div class="shield-orb ${state.volume_boost_enabled ? '' : 'off'}" style="${state.volume_boost_enabled ? 'background:var(--accent-soft);color:var(--accent);' : ''}"><svg width="15" height="15" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/></svg></div><div><div class="setting-label">Volume Booster</div><div class="setting-desc">Clean peak-limited boost up to 600% (no clipping).</div></div></div><button class="switch accent ${state.volume_boost_enabled ? 'on' : ''}" id="ext-vol"></button></div>
            <div class="slider-row">
              <div class="slider-top"><span>Boost Level</span><strong id="vb-val">${state.volume_boost_pct ?? 100}%</strong></div>
              <input type="range" id="vb-slider" min="100" max="600" step="10" value="${state.volume_boost_pct ?? 100}" />
            </div>
            <div class="side-seg" style="grid-template-columns:repeat(4,1fr);margin-top:8px;">
              ${[100,200,300,500].map(v => `<button class="mini-seg ${(state.volume_boost_pct ?? 100) === v ? 'active' : ''}" data-vb="${v}">${v}%</button>`).join('')}
            </div>
            <div class="setting-row" style="margin-top:10px;padding-top:9px;border-top:1px solid rgba(255,255,255,0.06);"><div><div class="setting-label" style="font-size:12px;">Anti-Clip Limiter</div><div class="setting-desc">Preserves audio clarity at high gain.</div></div><button class="switch accent ${state.volume_boost_limiter !== false ? 'on' : ''}" id="ext-vol-lim"></button></div>
          </div>
        </div>
        <div>
          <div class="section-title" style="margin-top:4px;">Password Managers &amp; Extensions</div>
          <div class="card">
            <div class="setting-desc">1-click install Proton Pass, Bitwarden, or any Chrome / Edge extension.</div>
            <div style="display:grid;grid-template-columns:1fr 1fr;gap:7px;margin-top:9px;margin-bottom:9px;">
              <button class="btn btn-blue" id="ext-pp-btn" style="font-size:11.6px;">${(state.loaded_extensions || []).some(n => n.toLowerCase().includes('proton pass')) ? 'Open Proton Pass' : '+ Proton Pass'}</button>
              <button class="btn btn-blue" id="ext-bw-btn" style="font-size:11.6px;">${(state.loaded_extensions || []).some(n => n.toLowerCase().includes('bitwarden')) ? 'Open Bitwarden' : '+ Bitwarden'}</button>
            </div>
            <div class="path-box">${esc(state.extensions_dir || '')}</div>
            <button class="btn btn-full" id="ext-open-dir" style="margin-top:9px;margin-bottom:7px;">Open Extensions Folder</button>
            <button class="btn btn-emerald btn-full" id="ext-open-page" style="margin-bottom:0;">Open Sequoia Store (Themes &amp; Extensions)</button>
            ${(state.loaded_extensions || []).length ? `<div class="chip-list" style="margin-top:8px;">${state.loaded_extensions.map(n => `<span class="chip">✓ ${esc(n)}</span>`).join('')}</div>` : ''}
          </div>
        </div>
      </div>`;
    const ib = document.getElementById('dl-install-btn'); if (ib) ib.addEventListener('click', () => send({ type: 'install_dl_tools' }));
    const ui = document.getElementById('yt-url-input');
    document.getElementById('dl-video-btn').addEventListener('click', () => { const u = ui.value.trim() || state.active_url; if (u) send({ type: 'download_media', url: u, mode: 'video' }); });
    document.getElementById('dl-audio-btn').addEventListener('click', () => { const u = ui.value.trim() || state.active_url; if (u) send({ type: 'download_media', url: u, mode: 'audio' }); });
    document.getElementById('dl-open-btn').addEventListener('click', () => send({ type: 'open_downloads_dir' }));
    document.getElementById('dl-pick-btn').addEventListener('click', () => send({ type: 'pick_download_dir' }));
    document.getElementById('dl-reset-dir-btn').addEventListener('click', () => send({ type: 'reset_download_dir' }));
    document.getElementById('ext-ublock').addEventListener('click', () => send({ type: 'set_adblock_enabled', enabled: !state.adblock.enabled }));
    document.getElementById('ext-dark').addEventListener('click', () => send({ type: 'set_dark_mode_sites', enabled: !state.dark_mode_sites }));
    document.getElementById('ext-vol').addEventListener('click', () => send({ type: 'set_volume_booster', enabled: !state.volume_boost_enabled, boost: state.volume_boost_pct ?? 100, limiter: state.volume_boost_limiter !== false }));
    document.getElementById('ext-vol-lim').addEventListener('click', () => send({ type: 'set_volume_booster', enabled: !!state.volume_boost_enabled, boost: state.volume_boost_pct ?? 100, limiter: state.volume_boost_limiter === false }));
    const vbs = document.getElementById('vb-slider');
    vbs.addEventListener('input', () => {
      const v = Number(vbs.value);
      document.getElementById('vb-val').textContent = v + '%';
      send({ type: 'set_volume_booster', enabled: v > 100 ? true : !!state.volume_boost_enabled, boost: v, limiter: state.volume_boost_limiter !== false });
    });
    contentEl.querySelectorAll('[data-vb]').forEach(b => b.addEventListener('click', () => {
      const v = Number(b.dataset.vb);
      send({ type: 'set_volume_booster', enabled: v > 100, boost: v, limiter: state.volume_boost_limiter !== false });
    }));
    const dkb = document.getElementById('dk-b-slider');
    dkb.addEventListener('input', () => { document.getElementById('dk-b-val').textContent = dkb.value + '%'; send({ type: 'set_dark_mode_tuning', brightness: Number(dkb.value), contrast: Number(document.getElementById('dk-c-slider').value) }); });
    const dkc = document.getElementById('dk-c-slider');
    dkc.addEventListener('input', () => { document.getElementById('dk-c-val').textContent = dkc.value + '%'; send({ type: 'set_dark_mode_tuning', brightness: Number(dkb.value), contrast: Number(dkc.value) }); });
    const dks = document.getElementById('dk-site-btn');
    if (dks) dks.addEventListener('click', () => send({ type: 'toggle_dark_mode_host', domain: hostOf(state.active_url) }));
    document.getElementById('ext-open-dir').addEventListener('click', () => send({ type: 'open_extensions_dir' }));
    document.getElementById('ext-open-page').addEventListener('click', () => send({ type: 'open_extensions_page' }));
    const ppBtn = document.getElementById('ext-pp-btn');
    if (ppBtn) ppBtn.addEventListener('click', () => {
      const installed = (state.loaded_extensions || []).some(n => n.toLowerCase().includes('proton pass'));
      if (installed) send({ type: 'open_extension_popup', folder: 'proton-pass' });
      else send({ type: 'install_cws_extension', id: 'ghmbeldphafepmbegfdlkpapadhbakde', slug: 'proton-pass' });
    });
    const bwBtn = document.getElementById('ext-bw-btn');
    if (bwBtn) bwBtn.addEventListener('click', () => {
      const installed = (state.loaded_extensions || []).some(n => n.toLowerCase().includes('bitwarden'));
      if (installed) send({ type: 'open_extension_popup', folder: 'bitwarden' });
      else send({ type: 'install_cws_extension', id: 'nngceckbapebfimnlniiiahkandclblb', slug: 'bitwarden' });
    });
    const dvh = document.getElementById('dl-view-hist-btn');
    if (dvh) dvh.addEventListener('click', () => { state.panel = 'downloads'; renderActiveSection(); send({ type: 'switch_panel', panel: 'downloads' }); });
  }

  function renderHome() {
    const hc = state.home_config;
    const wpUrl = `/wallpaper.img?v=${state.wallpaper_version ?? 0}`;
    const colors = ['#ffffff', '#fbcfe8', '#bae6fd', '#bbf7d0', '#fde68a', '#ddd6fe'];
    const scColors = ['#60a5fa', '#ff4d4d', '#34d399', '#e879f9', '#fbbf24', '#f97316'];
    const weights = [[200,'Thin'],[300,'Light'],[400,'Regular'],[500,'Medium'],[600,'SemiBold'],[700,'Bold']];
    contentEl.innerHTML = `
      <div class="grid-2">
        <div>
          <div class="section-title" style="margin-top:0;">Wallpaper</div>
          <div class="card">
            <div class="wp-preview" style="background-image:url('${wpUrl}')"><div class="wp-preview-dim" id="wp-dim-preview" style="opacity:${(hc.wallpaper_dim || 0)/100}"></div></div>
            <div class="wp-btns"><button class="btn btn-emerald" id="wp-pick-btn">Choose Photo…</button>${state.has_custom_wallpaper ? '<button class="btn" id="wp-reset-btn">Reset</button>' : ''}</div>
            <input type="file" id="wp-file-input" accept="image/*" style="display:none" />
            <div class="slider-row">
              <div class="slider-top"><span>Background Dim</span><strong id="wp-dim-val">${hc.wallpaper_dim || 0}%</strong></div>
              <input type="range" id="wp-dim-slider" min="0" max="70" value="${hc.wallpaper_dim || 0}" />
            </div>
          </div>

          <div class="section-title">Clock</div>
          <div class="card">
            <div class="setting-row"><div><div class="setting-label">Show Clock</div></div><button class="switch accent ${hc.show_clock ? 'on' : ''}" id="hc-show-clock"></button></div>
            <div class="setting-row"><div><div class="setting-label">Show Seconds</div></div><button class="switch accent ${hc.show_seconds ? 'on' : ''}" id="hc-show-sec"></button></div>
            <div class="setting-row"><div><div class="setting-label">Show Date</div></div><button class="switch accent ${hc.show_date ? 'on' : ''}" id="hc-show-date"></button></div>
            <div class="side-seg" style="margin-top:11px;">
              <button class="side-btn ${!hc.clock_24h ? 'active' : ''}" id="hc-fmt-12">12-Hour</button>
              <button class="side-btn ${hc.clock_24h ? 'active' : ''}" id="hc-fmt-24">24-Hour</button>
            </div>
            <div class="slider-row">
              <div class="slider-top"><span>Clock Size</span><strong id="hc-size-val">${hc.clock_size}%</strong></div>
              <input type="range" id="hc-size-slider" min="60" max="140" value="${hc.clock_size}" />
            </div>
            <div class="section-title" style="margin:12px 0 4px 0;">Font Weight</div>
            <div class="weight-row">${weights.map(([w, lbl]) => `<button class="mini-seg ${hc.clock_weight === w ? 'active' : ''}" data-weight="${w}">${lbl}</button>`).join('')}</div>
            <div class="section-title" style="margin:12px 0 2px 0;">Clock Color</div>
            <div class="swatches">${colors.map(c => `<button class="swatch ${hc.clock_color.toLowerCase() === c ? 'active' : ''}" data-ccolor="${c}" style="background:${c}"></button>`).join('')}</div>
            <div class="setting-row" style="margin-top:12px;padding-top:11px;border-top:1px solid rgba(255,255,255,0.06);"><div><div class="setting-label">Pill Background</div></div><button class="switch accent ${hc.clock_pill ? 'on' : ''}" id="hc-pill"></button></div>
            <div class="slider-row">
              <div class="slider-top"><span>Pill Opacity</span><strong id="hc-alpha-val">${hc.clock_pill_alpha}%</strong></div>
              <input type="range" id="hc-alpha-slider" min="0" max="90" value="${hc.clock_pill_alpha}" />
            </div>
            <div class="section-title" style="margin:12px 0 5px 0;">Greeting (Optional)</div>
            <input class="search-box" id="hc-greeting" style="margin-bottom:0;" placeholder="e.g. Good evening" value="${esc(hc.greeting || '')}" />
          </div>
        </div>

        <div>
          <div class="section-title" style="margin-top:0;">Home Shortcuts</div>
          <div class="card">
            <div class="setting-row" style="margin-bottom:11px;"><div><div class="setting-label">Show Shortcuts</div><div class="setting-desc">Displayed cleanly below the clock on New Tab.</div></div><button class="switch accent ${hc.show_shortcuts ? 'on' : ''}" id="hc-show-sc"></button></div>
            <div class="add-row"><input id="sc-title" placeholder="Name (e.g. YouTube)" /></div>
            <div class="add-row"><input id="sc-url" placeholder="URL (e.g. youtube.com)" /><button class="btn btn-emerald" id="sc-add-btn">Add</button></div>
            <div class="swatches" style="margin:0 0 11px 0;">${scColors.map(c => `<button class="swatch ${newScColor === c ? 'active' : ''}" data-scolor="${c}" style="width:20px;height:20px;background:${c}"></button>`).join('')}</div>
            <div id="sc-list"></div>
            <button class="btn btn-full" id="sc-reset-btn" style="margin:10px 0 0 0;">Restore Default Shortcuts</button>
          </div>
        </div>
      </div>`;

    const patchHome = (patch) => send({ type: 'update_home_config', patch });
    const fi = document.getElementById('wp-file-input');
    document.getElementById('wp-pick-btn').addEventListener('click', () => fi.click());
    fi.addEventListener('change', () => {
      const f = fi.files && fi.files[0]; if (!f) return;
      const ext = (f.name.split('.').pop() || 'jpg').toLowerCase();
      const r = new FileReader();
      r.onload = () => { const res = String(r.result || ''); const c = res.indexOf(','); if (c >= 0) send({ type: 'set_custom_wallpaper', ext, data_b64: res.slice(c + 1) }); };
      r.readAsDataURL(f);
    });
    const rb = document.getElementById('wp-reset-btn'); if (rb) rb.addEventListener('click', () => send({ type: 'reset_wallpaper' }));
    const dimSl = document.getElementById('wp-dim-slider');
    dimSl.addEventListener('input', () => {
      document.getElementById('wp-dim-val').textContent = dimSl.value + '%';
      document.getElementById('wp-dim-preview').style.opacity = String(dimSl.value / 100);
      patchHome({ wallpaper_dim: Number(dimSl.value) });
    });

    document.getElementById('hc-show-clock').addEventListener('click', () => patchHome({ show_clock: !hc.show_clock }));
    document.getElementById('hc-show-sec').addEventListener('click', () => patchHome({ show_seconds: !hc.show_seconds }));
    document.getElementById('hc-show-date').addEventListener('click', () => patchHome({ show_date: !hc.show_date }));
    document.getElementById('hc-fmt-12').addEventListener('click', () => patchHome({ clock_24h: false }));
    document.getElementById('hc-fmt-24').addEventListener('click', () => patchHome({ clock_24h: true }));
    const szSl = document.getElementById('hc-size-slider');
    szSl.addEventListener('input', () => { document.getElementById('hc-size-val').textContent = szSl.value + '%'; patchHome({ clock_size: Number(szSl.value) }); });
    contentEl.querySelectorAll('[data-weight]').forEach(b => b.addEventListener('click', () => patchHome({ clock_weight: Number(b.dataset.weight) })));
    contentEl.querySelectorAll('[data-ccolor]').forEach(b => b.addEventListener('click', () => patchHome({ clock_color: b.dataset.ccolor })));
    document.getElementById('hc-pill').addEventListener('click', () => patchHome({ clock_pill: !hc.clock_pill }));
    const alSl = document.getElementById('hc-alpha-slider');
    alSl.addEventListener('input', () => { document.getElementById('hc-alpha-val').textContent = alSl.value + '%'; patchHome({ clock_pill_alpha: Number(alSl.value) }); });
    document.getElementById('hc-greeting').addEventListener('input', (e) => patchHome({ greeting: e.target.value }));

    document.getElementById('hc-show-sc').addEventListener('click', () => patchHome({ show_shortcuts: !hc.show_shortcuts }));
    contentEl.querySelectorAll('[data-scolor]').forEach(b => b.addEventListener('click', () => {
      newScColor = b.dataset.scolor;
      contentEl.querySelectorAll('[data-scolor]').forEach(x => x.classList.toggle('active', x.dataset.scolor === newScColor));
    }));
    const addSc = () => {
      const title = document.getElementById('sc-title').value.trim();
      const url = document.getElementById('sc-url').value.trim();
      if (!url) return;
      send({ type: 'add_home_shortcut', title, url, color: newScColor });
      document.getElementById('sc-title').value = '';
      document.getElementById('sc-url').value = '';
    };
    document.getElementById('sc-add-btn').addEventListener('click', addSc);
    document.getElementById('sc-url').addEventListener('keydown', (e) => { if (e.key === 'Enter') addSc(); });
    document.getElementById('sc-reset-btn').addEventListener('click', () => send({ type: 'reset_home_shortcuts' }));

    const list = document.getElementById('sc-list');
    const items = hc.shortcuts || [];
    if (!items.length) list.innerHTML = '<div style="font-size:11.5px;color:var(--text-2);text-align:center;padding:12px 0;">No shortcuts yet. Add one above!</div>';
    else for (const s of items) {
      const row = document.createElement('div'); row.className = 'sc-row';
      row.innerHTML = `<div class="sc-dot" style="color:${esc(s.color)}">${esc((s.short || s.title || 'W').slice(0,2))}</div><div class="item-main"><div class="item-title">${esc(s.title)}</div><div class="item-sub">${esc(hostOf(s.url) || s.url)}</div></div><button class="mini-btn del" title="Remove">✕</button>`;
      row.querySelector('.del').addEventListener('click', () => send({ type: 'remove_home_shortcut', url: s.url }));
      list.appendChild(row);
    }
  }

  function renderAppearance() {
    const accentSwatches = ['#3b82f6', '#10b981', '#8b5cf6', '#ec4899', '#f59e0b', '#06b6d4', '#ef4444'];
    const themeSwatches = [
      ['', '#0c0e13', 'Obsidian'],
      ['#2563eb', '#2563eb', 'Sapphire'],
      ['#10b981', '#10b981', 'Pine'],
      ['#8b5cf6', '#8b5cf6', 'Plum'],
      ['#f43f5e', '#f43f5e', 'Rose'],
      ['#f59e0b', '#f59e0b', 'Amber'],
      ['#06b6d4', '#06b6d4', 'Ocean'],
    ];
    const tColor = state.theme_color || '';
    const isCustomTheme = Boolean(tColor) && !themeSwatches.some(([val]) => val.toLowerCase() === tColor.toLowerCase());
    const aMode = state.accent_mode || 'wallpaper';
    const aColor = state.accent_color || '#3b82f6';
    const wpAccent = state.wallpaper_accent_color || '#3b82f6';
    contentEl.innerHTML = `
      <div class="grid-2">
        <div class="settings-stack">
          <div>
            <div class="card-title-sm">Theme Color</div>
            <div class="card">
              <div style="display:flex;justify-content:space-between;align-items:center;gap:10px;">
                <div>
                  <div class="setting-label">Browser Theme</div>
                  <div class="setting-desc">Tints Sequoia surfaces, controls, and the default wallpaper live.</div>
                </div>
                ${tColor ? `<button class="btn" id="theme-reset-btn" style="height:26px;padding:0 10px;font-size:11px;flex-shrink:0;">Reset</button>` : ''}
              </div>
              <div class="theme-grid">
                ${themeSwatches.map(([val, bg, name]) => `<button class="theme-pill ${(tColor || '').toLowerCase() === val.toLowerCase() ? 'active' : ''}" data-theme="${val}"><span class="theme-dot" style="background:${bg};"></span>${name}</button>`).join('')}
                <label class="theme-pill ${isCustomTheme ? 'active' : ''}" title="Pick any custom theme color">
                  <span class="theme-dot ${isCustomTheme ? '' : 'rainbow'}" ${isCustomTheme ? `style="background:${esc(tColor)};"` : ''}></span>
                  ${isCustomTheme ? esc(tColor.toUpperCase()) : 'Custom'}
                  <input type="color" class="hidden-color-input" id="theme-custom-pick" value="${esc(tColor || '#2563eb')}" />
                </label>
              </div>
            </div>
          </div>
          <div>
            <div class="card-title-sm">Accent Color</div>
            <div class="card">
              <div class="setting-label">Accent Source</div>
              <div class="setting-desc">Used for highlights when Theme Color is set to Obsidian.</div>
              <div class="side-seg tri">
                <button class="side-btn ${aMode === 'wallpaper' ? 'active' : ''}" data-amode="wallpaper"><span class="accent-dot" style="background:${esc(wpAccent)}"></span>Wallpaper</button>
                <button class="side-btn ${aMode === 'custom' ? 'active' : ''}" data-amode="custom">Custom</button>
                <button class="side-btn ${aMode === 'off' ? 'active' : ''}" data-amode="off">Off</button>
              </div>
              ${aMode === 'custom' ? `<div class="swatches" style="margin-top:11px;align-items:center;">${accentSwatches.map(c => `<button class="swatch ${aColor.toLowerCase() === c ? 'active' : ''}" data-acolor="${c}" style="background:${c}"></button>`).join('')}<label class="swatch-pick" title="Pick custom accent color"><input type="color" class="hidden-color-input" id="accent-custom-pick" value="${esc(aColor)}" /></label></div>` : ''}
            </div>
          </div>
        </div>

        <div class="settings-stack">
          <div>
            <div class="card-title-sm">Website Dark Mode</div>
            <div class="card">
              <div class="setting-row"><div><div class="setting-label">Dark Mode on Websites</div><div class="setting-desc">Color-safe dark mode across every site (including maps).</div></div><button class="switch accent ${state.dark_mode_sites ? 'on' : ''}" id="app-dark-toggle"></button></div>
              ${state.dark_mode_sites ? `
                <div class="slider-row"><div class="slider-top"><span>Brightness</span><strong id="app-dk-b-val">${state.dark_mode_brightness ?? 96}%</strong></div><input type="range" id="dk-b-slider" min="65" max="115" value="${state.dark_mode_brightness ?? 96}" /></div>
                <div class="slider-row"><div class="slider-top"><span>Contrast</span><strong id="app-dk-c-val">${state.dark_mode_contrast ?? 102}%</strong></div><input type="range" id="dk-c-slider" min="80" max="125" value="${state.dark_mode_contrast ?? 102}" /></div>` : ''}
            </div>
          </div>
          <div>
            <div class="card-title-sm">Motion &amp; Themes</div>
            <div class="card">
              <div class="setting-row"><div><div class="setting-label">Reduced Motion</div><div class="setting-desc">Turns off slide, spring &amp; reveal animations.</div></div><button class="switch accent ${state.reduced_motion ? 'on' : ''}" id="motion-toggle"></button></div>
              <div style="display:flex;gap:8px;margin-top:12px;">
                <button class="btn" id="open-home-cfg-btn" style="flex:1;">Customize Home Page</button>
                <button class="btn btn-emerald" id="open-store-themes-btn" style="flex:1;">Sequoia Store ↗</button>
              </div>
            </div>
          </div>
        </div>
      </div>`;
    contentEl.querySelectorAll('[data-theme]').forEach(b => b.addEventListener('click', () => send({ type: 'set_theme_color', color: b.dataset.theme })));
    const tp = document.getElementById('theme-custom-pick'); if (tp) tp.addEventListener('input', (e) => send({ type: 'set_theme_color', color: e.target.value }));
    const tr = document.getElementById('theme-reset-btn'); if (tr) tr.addEventListener('click', () => send({ type: 'set_theme_color', color: '' }));
    contentEl.querySelectorAll('[data-amode]').forEach(b => b.addEventListener('click', () => send({ type: 'set_accent_mode', mode: b.dataset.amode })));
    contentEl.querySelectorAll('[data-acolor]').forEach(b => b.addEventListener('click', () => send({ type: 'set_accent_color', color: b.dataset.acolor })));
    const cp = document.getElementById('accent-custom-pick'); if (cp) cp.addEventListener('input', (e) => send({ type: 'set_accent_color', color: e.target.value }));
    document.getElementById('app-dark-toggle').addEventListener('click', () => send({ type: 'set_dark_mode_sites', enabled: !state.dark_mode_sites }));
    const dkb = document.getElementById('dk-b-slider');
    const dkc = document.getElementById('dk-c-slider');
    if (dkb && dkc) {
      dkb.addEventListener('input', () => { document.getElementById('app-dk-b-val').textContent = dkb.value + '%'; send({ type: 'set_dark_mode_tuning', brightness: Number(dkb.value), contrast: Number(dkc.value) }); });
      dkc.addEventListener('input', () => { document.getElementById('app-dk-c-val').textContent = dkc.value + '%'; send({ type: 'set_dark_mode_tuning', brightness: Number(dkb.value), contrast: Number(dkc.value) }); });
    }
    document.getElementById('motion-toggle').addEventListener('click', () => send({ type: 'set_reduced_motion', enabled: !state.reduced_motion }));
    document.getElementById('open-home-cfg-btn').addEventListener('click', () => { state.panel = 'home'; renderActiveSection(); send({ type: 'switch_panel', panel: 'home' }); });
    document.getElementById('open-store-themes-btn').addEventListener('click', () => send({ type: 'open_extensions_page' }));
  }

  function renderSettings() {
    const engines = [['duckduckgo', 'DuckDuckGo'], ['google', 'Google'], ['brave', 'Brave Search'], ['bing', 'Bing']];
    const side = state.sidebar_side === 'right' ? 'right' : 'left';
    contentEl.innerHTML = `
      <div class="settings-stack">
        <div class="grid-2">
          <div class="settings-stack">
            <div>
              <div class="card-title-sm">Browser &amp; Layout</div>
              <div class="card">
                <div class="setting-row">
                  <div>
                    <div class="setting-label">Sidebar Position</div>
                    <div class="setting-desc">Dock tabs sidebar on the left or right edge.</div>
                  </div>
                  <div class="side-seg" style="margin:0;width:152px;">
                    <button class="side-btn ${side === 'left' ? 'active' : ''}" data-side="left" style="padding:6px 8px;">Left</button>
                    <button class="side-btn ${side === 'right' ? 'active' : ''}" data-side="right" style="padding:6px 8px;">Right</button>
                  </div>
                </div>
                <div class="setting-row"><div><div class="setting-label">Always Show Top Bar</div><div class="setting-desc">Keep search bar &amp; window buttons visible permanently.</div></div><button class="switch accent ${state.pin_chrome ? 'on' : ''}" id="pin-chrome-toggle"></button></div>
                <div class="setting-row"><div><div class="setting-label">DRM Streaming Ready</div><div class="setting-desc">PlayReady &amp; Widevine for Netflix &amp; Udemy.</div></div><span class="chip" style="color:#4ade80;">Active</span></div>
              </div>
            </div>

            <div>
              <div class="card-title-sm">Default Search Engine</div>
              <div class="card">
                <div class="engine-grid" style="margin-top:0;">${engines.map(([id, l]) => `<button class="engine-btn ${state.search_engine === id ? 'active' : ''}" data-engine="${id}">${l}</button>`).join('')}</div>
              </div>
            </div>
          </div>

          <div class="settings-stack">
            <div>
              <div class="card-title-sm">On Startup</div>
              <div class="card">
                <div class="setting-label">Launch Behavior</div>
                <div class="setting-desc">Choose what opens whenever you start Sequoia.</div>
                <div class="side-seg tri" style="margin-top:10px;">
                  <button class="side-btn ${(state.startup_mode || 'start_new') === 'start_new' ? 'active' : ''}" data-smode="start_new">Start New</button>
                  <button class="side-btn ${state.startup_mode === 'continue' ? 'active' : ''}" data-smode="continue">Pick Up</button>
                  <button class="side-btn ${state.startup_mode === 'selected' ? 'active' : ''}" data-smode="selected">Selected</button>
                </div>
                ${state.startup_mode === 'selected' ? `
                  <div class="add-row" style="margin-top:10px;margin-bottom:0;">
                    <input id="startup-url-input" placeholder="https://github.com or youtube.com" />
                    <button class="btn btn-emerald" id="add-startup-btn">Add</button>
                  </div>
                  <div style="display:flex;flex-direction:column;gap:5px;margin-top:8px;">
                    ${(state.startup_urls || []).length
                      ? (state.startup_urls || []).map(u => `<div class="item-row" style="display:flex;align-items:center;justify-content:space-between;padding:7px 10px;border-radius:9px;background:rgba(255,255,255,0.03);border:1px solid rgba(255,255,255,0.06);"><span class="item-sub" style="color:var(--text);margin:0;">${esc(u)}</span><button class="mini-btn del" data-rm-startup="${esc(u)}" title="Remove">✕</button></div>`).join('')
                      : `<div class="setting-desc">No startup sites added yet.</div>`}
                  </div>` : ''}
              </div>
            </div>

            <div>
              <div class="card-title-sm">Keyboard Shortcuts</div>
              <div class="card">
                <div class="kbd-row"><span>Show / hide sidebar</span><kbd>Ctrl + \\</kbd></div>
                <div class="kbd-row"><span>Show search bar</span><kbd>Ctrl + L</kbd></div>
                <div class="kbd-row"><span>New / Close tab</span><kbd>Ctrl + T / W</kbd></div>
                <div class="kbd-row"><span>Bookmark page</span><kbd>Ctrl + D</kbd></div>
                <div class="kbd-row"><span>Bookmarks / History</span><kbd>Ctrl + B / H</kbd></div>
                <div class="kbd-row"><span>Sequoia Shield</span><kbd>Ctrl + Shift + A</kbd></div>
              </div>
            </div>
          </div>
        </div>

        <div class="grid-2">
          <div>
            <div class="card-title-sm">Import Browser Data</div>
            <div class="card">
              <div class="setting-desc">Transfer Bookmarks &amp; History from Brave, Zen, Firefox, Chrome, Edge, Arc, Vivaldi, or Opera.</div>
              <div id="import-browsers" style="display:flex;flex-direction:column;gap:6px;margin-top:10px;">
                ${(state.detected_browsers || []).length
                  ? (state.detected_browsers || []).map(b => `
                    <div style="display:flex;align-items:center;justify-content:space-between;padding:8px 10px;border-radius:10px;background:rgba(255,255,255,0.03);border:1px solid rgba(255,255,255,0.06);">
                      <div class="item-main">
                        <div class="item-title">${esc(b.name)}</div>
                        <div class="item-sub">${[b.has_bookmarks ? 'Bookmarks' : '', b.has_history ? 'History' : ''].filter(Boolean).join(' · ')}</div>
                      </div>
                      <button class="btn btn-emerald" data-imp-id="${esc(b.id)}" style="height:27px;padding:0 12px;font-size:11.2px;">Import</button>
                    </div>`).join('')
                  : `<div class="setting-desc" style="margin:2px 0;">No browser profiles detected automatically.</div>`}
              </div>
              <button class="btn btn-full" id="import-html-btn" style="margin-top:10px;margin-bottom:0;">Import Bookmarks HTML...</button>
              ${state.import_status ? `<div class="dl-status" style="margin-top:8px;color:#4ade80;">${esc(state.import_status)}</div>` : ''}
            </div>
          </div>

          <div>
            <div class="card-title-sm">Storage &amp; Setup</div>
            <div class="card">
              <div class="setting-label">Local Profile Folder</div>
              <div class="setting-desc">All bookmarks, history, extensions &amp; settings stay on your PC.</div>
              <div class="path-box" style="margin-top:10px;">${esc(state.storage_path)}</div>
              <button class="btn btn-full" id="replay-welcome-btn" style="margin-top:12px;margin-bottom:0;">Replay Welcome Setup</button>
            </div>
          </div>
        </div>
      </div>`;
    contentEl.querySelectorAll('[data-imp-id]').forEach(b => b.addEventListener('click', () => {
      b.disabled = true; b.textContent = 'Importing...';
      send({ type: 'import_browser_data', browser_id: b.dataset.impId, bookmarks: true, history: true });
    }));
    const ih = document.getElementById('import-html-btn'); if (ih) ih.addEventListener('click', () => send({ type: 'import_bookmarks_html' }));
    const rw = document.getElementById('replay-welcome-btn'); if (rw) rw.addEventListener('click', () => send({ type: 'open_welcome_page' }));
    contentEl.querySelectorAll('.side-btn[data-side]').forEach(b => b.addEventListener('click', () => send({ type: 'set_sidebar_side', side: b.dataset.side })));
    contentEl.querySelectorAll('[data-smode]').forEach(b => b.addEventListener('click', () => send({ type: 'set_startup_mode', mode: b.dataset.smode })));
    const asb = document.getElementById('add-startup-btn');
    const sui = document.getElementById('startup-url-input');
    if (asb && sui) {
      const addSu = () => { if (sui.value.trim()) { send({ type: 'add_startup_url', url: sui.value.trim() }); sui.value = ''; } };
      asb.addEventListener('click', addSu);
      sui.addEventListener('keydown', (e) => { if (e.key === 'Enter') addSu(); });
    }
    contentEl.querySelectorAll('[data-rm-startup]').forEach(b => b.addEventListener('click', () => send({ type: 'remove_startup_url', url: b.dataset.rmStartup })));
    document.getElementById('pin-chrome-toggle').addEventListener('click', () => send({ type: 'set_pin_chrome', enabled: !state.pin_chrome }));
    contentEl.querySelectorAll('.engine-btn').forEach(b => b.addEventListener('click', () => send({ type: 'set_search_engine', engine: b.dataset.engine })));
  }

  function hexToRgb(hex) {
    const clean = String(hex || '').replace('#', '');
    if (clean.length !== 6) return [59, 130, 246];
    const n = parseInt(clean, 16);
    return [(n >> 16) & 255, (n >> 8) & 255, n & 255];
  }
  function applyAccentCss(mode, customHex, wpHex, themeHex) {
    const root = document.documentElement.style;
    if (themeHex && themeHex.length === 7 && themeHex[0] === '#') {
      const n = parseInt(themeHex.slice(1), 16);
      const r = ((n >> 16) & 255) / 255, g = ((n >> 8) & 255) / 255, b = (n & 255) / 255;
      const max = Math.max(r, g, b), min = Math.min(r, g, b), d = max - min, l = (max + min) / 2;
      let h = 0, s = 0;
      if (d > 0.0001) { s = d / (1 - Math.abs(2 * l - 1)); h = max === r ? ((g - b) / d + (g < b ? 6 : 0)) * 60 : max === g ? ((b - r) / d + 2) * 60 : ((r - g) / d + 4) * 60; }
      const ts = Math.round(Math.max(18, Math.min(44, s * 46))), bs = Math.round(Math.max(24, Math.min(68, s * 65)));
      const lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
      root.setProperty('--bg', `hsl(${Math.round(h)}, ${ts}%, 8.5%)`);
      root.setProperty('--rail', `hsl(${Math.round(h)}, ${ts}%, 6.5%)`);
      root.setProperty('--card', `hsl(${Math.round(h)}, ${ts}%, 12%)`);
      root.setProperty('--hover', `hsl(${Math.round(h)}, ${ts}%, 16%)`);
      root.setProperty('--border', `hsla(${Math.round(h)}, ${bs}%, 72%, 0.16)`);
      root.setProperty('--accent', themeHex);
      root.setProperty('--accent-soft', `rgba(${(n>>16)&255},${(n>>8)&255},${n&255},0.22)`);
      root.setProperty('--accent-border', `rgba(${(n>>16)&255},${(n>>8)&255},${n&255},0.65)`);
      root.setProperty('--accent-text', lum > 0.62 ? '#0c0e13' : '#ffffff');
      return;
    }
    ['--bg','--rail','--card','--hover','--border'].forEach(k => root.removeProperty(k));
    if (mode === 'off') {
      root.setProperty('--accent', '#e5e9f2');
      root.setProperty('--accent-soft', 'rgba(255,255,255,0.12)');
      root.setProperty('--accent-border', 'rgba(255,255,255,0.34)');
      root.setProperty('--accent-text', '#0c0e13');
      return;
    }
    const hex = mode === 'custom' ? (customHex || '#3b82f6') : (wpHex || '#3b82f6');
    const [r, g, b] = hexToRgb(hex);
    const lum = (0.2126 * r + 0.7152 * g + 0.0722 * b) / 255;
    root.setProperty('--accent', hex);
    root.setProperty('--accent-soft', `rgba(${r},${g},${b},0.22)`);
    root.setProperty('--accent-border', `rgba(${r},${g},${b},0.65)`);
    root.setProperty('--accent-text', lum > 0.62 ? '#0c0e13' : '#ffffff');
  }

  let lastExtractedWpVer = -1;
  function extractWallpaperAccent(ver) {
    if (ver === lastExtractedWpVer) return;
    lastExtractedWpVer = ver;
    const img = new Image();
    img.crossOrigin = 'anonymous';
    img.onload = () => {
      try {
        const cv = document.createElement('canvas'); cv.width = 32; cv.height = 32;
        const ctx = cv.getContext('2d'); ctx.drawImage(img, 0, 0, 32, 32);
        const data = ctx.getImageData(0, 0, 32, 32).data;
        let wr = 0, wg = 0, wb = 0, wsum = 0;
        for (let i = 0; i < data.length; i += 4) {
          const r = data[i], g = data[i+1], b = data[i+2];
          const max = Math.max(r, g, b), min = Math.min(r, g, b);
          const sat = max > 0 ? (max - min) / max : 0;
          const lum = (0.2126*r + 0.7152*g + 0.0722*b) / 255;
          if (lum > 0.14 && lum < 0.86 && sat > 0.18) {
            const w = sat * sat * (1 - Math.abs(lum - 0.5) * 1.2);
            wr += r * w; wg += g * w; wb += b * w; wsum += w;
          }
        }
        if (wsum > 0.05) {
          const boost = (v) => Math.max(0, Math.min(255, Math.round(v)));
          const r = boost(wr / wsum), g = boost(wg / wsum), b = boost(wb / wsum);
          const hex = '#' + [r, g, b].map(x => x.toString(16).padStart(2, '0')).join('');
          send({ type: 'set_wallpaper_accent', color: hex });
        }
      } catch (_) {}
    };
    img.src = `/wallpaper.img?v=${ver}`;
  }

  function renderUpdates() {
    const u = state.updater || { current_version: '0.3.0', checking: false, update_available: false, latest_version: '0.3.0', release_notes: '', release_url: 'https://github.com/AnuragSharma944/Sequoia/releases', installer_url: '', status: 'Not checked yet.', last_checked: 0, downloading: false, download_status: '' };
    const checkedTxt = u.last_checked ? ('Last checked: ' + new Date(u.last_checked * 1000).toLocaleTimeString()) : 'Checks GitHub Releases automatically on startup.';
    contentEl.innerHTML = `
      <div class="card">
        <div class="shield-hero" style="margin-bottom:12px;">
          <div class="shield-left">
            <div class="shield-orb ${u.update_available ? 'blue' : ''}" style="${u.update_available ? 'background:var(--accent-soft);color:var(--accent);' : ''}">
              <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.1" stroke-linecap="round" stroke-linejoin="round"><path d="M21 15v4a2 2 0 0 1-2 2H5a2 2 0 0 1-2-2v-4"/><polyline points="7 10 12 15 17 10"/><line x1="12" y1="15" x2="12" y2="3"/></svg>
            </div>
            <div>
              <h3>Sequoia v${esc(u.current_version)} ${u.update_available ? `<span class="chip" style="color:#60a5fa;margin-left:6px;">v${esc(u.latest_version)} Available</span>` : `<span class="chip" style="color:#4ade80;margin-left:6px;">Up to date</span>`}</h3>
              <p>${esc(u.status)}</p>
            </div>
          </div>
          <button class="btn ${u.update_available ? '' : 'btn-emerald'}" id="upd-check-btn" ${u.checking ? 'disabled' : ''}>${u.checking ? 'Checking...' : 'Check for Updates'}</button>
        </div>
        <div class="setting-desc" style="margin-bottom:${u.update_available ? '12px' : '0'};">${esc(checkedTxt)}</div>
        ${u.update_available ? `
          <div style="display:flex;gap:8px;flex-wrap:wrap;margin-bottom:12px;">
            ${u.installer_url ? `<button class="btn btn-emerald" id="upd-install-btn" ${u.downloading ? 'disabled' : ''}>${u.downloading ? 'Downloading...' : 'Download &amp; Install v' + esc(u.latest_version)}</button>` : ''}
            <button class="btn" id="upd-open-gh">View Release on GitHub ↗</button>
          </div>
          ${u.download_status ? `<div class="dl-status" style="margin-bottom:10px;">${esc(u.download_status)}</div>` : ''}
          ${u.release_notes ? `<div class="path-box" style="white-space:pre-wrap;font-family:inherit;line-height:1.5;max-height:220px;overflow-y:auto;">${esc(u.release_notes)}</div>` : ''}
        ` : `<div style="margin-top:12px;"><button class="btn" id="upd-open-gh">View Releases on GitHub ↗</button></div>`}
      </div>
      <div class="card">
        <div class="setting-label">GitHub Repository</div>
        <div class="setting-desc">Sequoia checks <strong>github.com/AnuragSharma944/Sequoia</strong> for new releases automatically and shows a badge on the menu and Updates tab when one arrives.</div>
      </div>`;
    const cb = document.getElementById('upd-check-btn'); if (cb) cb.addEventListener('click', () => send({ type: 'check_updates' }));
    const ib = document.getElementById('upd-install-btn'); if (ib) ib.addEventListener('click', () => send({ type: 'install_update' }));
    const gh = document.getElementById('upd-open-gh'); if (gh) gh.addEventListener('click', () => send({ type: 'open_url', url: u.release_url || 'https://github.com/AnuragSharma944/Sequoia/releases', new_tab: true }));
  }

  function fmtBytes(b) {
    const n = Number(b || 0);
    if (!n || n <= 0) return '0 B';
    if (n < 1024) return n + ' B';
    if (n < 1048576) return (n / 1024).toFixed(1) + ' KB';
    if (n < 1073741824) return (n / 1048576).toFixed(1) + ' MB';
    return (n / 1073741824).toFixed(2) + ' GB';
  }
  function fmtEta(secs) {
    if (secs === null || secs === undefined || isNaN(secs) || secs < 0) return '';
    const s = Math.round(Number(secs));
    if (s <= 0) return '';
    if (s < 60) return s + 's left';
    const m = Math.floor(s / 60), rem = s % 60;
    if (m < 60) return `${m}m ${rem}s left`;
    const h = Math.floor(m / 60);
    return `${h}h ${m % 60}m left`;
  }
  function renderDownloads() {
    const dl = state.downloader || { output_dir: '', items: [] };
    const items = dl.items || [];
    const active = items.filter(i => !i.done);
    const done = items.filter(i => i.done);
    const kindLabel = (it) => it.kind === 'video' ? 'Video' : (it.kind === 'audio' ? 'Audio' : (it.kind === 'image' ? 'Image' : 'File'));
    const kindIcon = (it) => it.kind === 'video'
      ? '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="5 3 19 12 5 21 5 3"/></svg>'
      : (it.kind === 'audio'
          ? '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M9 18V5l12-2v13"/><circle cx="6" cy="18" r="3"/><circle cx="18" cy="16" r="3"/></svg>'
          : (it.kind === 'image'
              ? '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="3" width="18" height="18" rx="2"/><circle cx="8.5" cy="8.5" r="1.5"/><path d="m21 15-5-5L5 21"/></svg>'
              : '<svg width="16" height="16" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M14 2H6a2 2 0 0 0-2 2v16a2 2 0 0 0 2 2h12a2 2 0 0 0 2-2V8z"/><polyline points="14 2 14 8 20 8"/></svg>'));

    const activeHtml = active.length ? `
      <div class="card-title-sm" style="margin-top:4px;">Downloading (${active.length})</div>
      ${active.map(it => {
        const sizeStr = it.total_bytes > 0 ? `${fmtBytes(it.bytes_received)} / ${fmtBytes(it.total_bytes)}` : (it.bytes_received > 0 ? fmtBytes(it.bytes_received) : 'Preparing...');
        const spdStr = it.speed_bps > 0 ? `${fmtBytes(it.speed_bps)}/s` : '';
        const etaStr = fmtEta(it.eta_secs);
        const meta = [sizeStr, spdStr, etaStr].filter(Boolean).join('  ·  ');
        return `<div class="card" style="margin-bottom:10px;">
          <div style="display:flex;align-items:center;gap:12px;">
            <div class="shield-orb blue">${kindIcon(it)}</div>
            <div style="flex:1;min-width:0;">
              <div style="display:flex;align-items:center;justify-content:space-between;gap:8px;">
                <div class="item-title" style="font-size:13px;">${esc(it.file_name || it.url)}</div>
                <span class="chip" style="color:#60a5fa;flex-shrink:0;">${Math.round(it.progress || 0)}%</span>
              </div>
              <div class="dl-bar" style="margin:7px 0 6px;"><div class="dl-bar-fill" style="width:${Math.max(2, Math.min(100, it.progress || 0))}%;"></div></div>
              <div style="display:flex;justify-content:space-between;gap:10px;font-size:11.2px;color:var(--text-2);">
                <span>${esc(meta || it.status)}</span>
                <span>${kindLabel(it)}</span>
              </div>
            </div>
          </div>
        </div>`;
      }).join('')}` : '';

    const histHtml = done.length ? `
      <div class="card-title-sm" style="margin-top:${active.length ? '14px' : '4px'};">History (${done.length})</div>
      ${done.map(it => {
        const sizeTxt = it.total_bytes > 0 ? fmtBytes(it.total_bytes) : (it.bytes_received > 0 ? fmtBytes(it.bytes_received) : '');
        const sub = [kindLabel(it), sizeTxt, it.failed ? (it.status || 'Failed') : relTime(it.timestamp)].filter(Boolean).join('  ·  ');
        return `<div class="card" style="margin-bottom:8px;padding:12px 14px;">
          <div style="display:flex;align-items:center;gap:12px;">
            <div class="shield-orb ${it.failed ? 'red' : 'off'}" style="width:34px;height:34px;">${kindIcon(it)}</div>
            <div style="flex:1;min-width:0;">
              <div class="item-title" style="font-size:12.8px;">${esc(it.file_name || it.status || it.url)}</div>
              <div class="item-sub" style="color:${it.failed ? '#f87171' : 'var(--text-2)'};">${esc(sub)}</div>
            </div>
            <div style="display:flex;align-items:center;gap:6px;flex-shrink:0;">
              ${!it.failed && it.file_path ? `<button class="btn" data-dl-open="${esc(it.file_path)}" style="height:28px;padding:0 11px;font-size:11.2px;">Open</button>` : ''}
              ${!it.failed && it.file_path ? `<button class="btn" data-dl-show="${esc(it.file_path)}" style="height:28px;padding:0 11px;font-size:11.2px;">Folder</button>` : ''}
              <button class="mini-btn del" data-dl-rm="${it.id}" title="Remove from history">✕</button>
            </div>
          </div>
        </div>`;
      }).join('')}` : (!active.length ? `<div class="empty">No downloads yet.<br/>Download any app, file, video, audio, or image and track live speed, progress &amp; ETA here.</div>` : '');

    contentEl.innerHTML = `
      <div class="row-actions" style="align-items:center;justify-content:space-between;flex-wrap:wrap;">
        <div class="path-box" style="margin:0;flex:1;min-width:220px;overflow:hidden;text-overflow:ellipsis;white-space:nowrap;" title="${esc(dl.output_dir || '')}">${esc(dl.output_dir || '')}</div>
        <div style="display:flex;gap:7px;">
          <button class="btn" id="dlp-pick">Change Folder</button>
          <button class="btn" id="dlp-open-dir">Open Folder</button>
          ${done.length ? `<button class="btn btn-danger" id="dlp-clear">Clear History</button>` : ''}
        </div>
      </div>
      ${activeHtml}${histHtml}`;
    document.getElementById('dlp-pick').addEventListener('click', () => send({ type: 'pick_download_dir' }));
    document.getElementById('dlp-open-dir').addEventListener('click', () => send({ type: 'open_downloads_dir' }));
    const clr = document.getElementById('dlp-clear'); if (clr) clr.addEventListener('click', () => send({ type: 'clear_download_history' }));
    contentEl.querySelectorAll('[data-dl-open]').forEach(b => b.addEventListener('click', () => send({ type: 'open_download_file', path: b.dataset.dlOpen })));
    contentEl.querySelectorAll('[data-dl-show]').forEach(b => b.addEventListener('click', () => send({ type: 'reveal_download_file', path: b.dataset.dlShow })));
    contentEl.querySelectorAll('[data-dl-rm]').forEach(b => b.addEventListener('click', () => send({ type: 'remove_download_item', id: Number(b.dataset.dlRm) })));
  }

  function renderActiveSection() {
    applyAccentCss(state.accent_mode, state.accent_color, state.wallpaper_accent_color, state.theme_color);
    extractWallpaperAccent(state.wallpaper_version ?? 0);
    titleEl.textContent = TITLES[state.panel] || 'Settings';
    navShield.textContent = state.adblock?.active_tab_blocked > 99 ? '99+' : String(state.adblock?.active_tab_blocked || 0);
    const activeDls = (state.downloader?.items || []).filter(i => !i.done).length;
    if (navDl) { navDl.textContent = String(activeDls); navDl.style.display = activeDls > 0 ? 'inline-flex' : 'none'; }
    if (navUpdate) navUpdate.style.display = state.updater?.update_available ? 'inline-flex' : 'none';
    document.querySelectorAll('.nav-btn').forEach(b => b.classList.toggle('active', b.dataset.panel === state.panel));
    if (state.panel === 'bookmarks') renderBookmarks();
    else if (state.panel === 'history') renderHistory();
    else if (state.panel === 'downloads') renderDownloads();
    else if (state.panel === 'adblock') renderAdblock();
    else if (state.panel === 'extensions') renderExtensions();
    else if (state.panel === 'home') renderHome();
    else if (state.panel === 'appearance') renderAppearance();
    else if (state.panel === 'updates') renderUpdates();
    else renderSettings();
  }

  window.__PANEL_SYNC__ = (next) => {
    const prev = state?.panel; state = next;
    document.documentElement.dataset.motion = state.reduced_motion ? 'reduced' : 'full';
    const el = document.activeElement;
    if (prev === state.panel && (
      el?.id === 'panel-search' || el?.id === 'custom-domain-input' || el?.id === 'yt-url-input' ||
      el?.id === 'hc-greeting' || el?.id === 'sc-title' || el?.id === 'sc-url' || el?.id === 'startup-url-input' ||
      el?.id === 'wp-dim-slider' || el?.id === 'hc-size-slider' || el?.id === 'hc-alpha-slider' ||
      el?.id === 'dk-b-slider' || el?.id === 'dk-c-slider' || el?.id === 'vb-slider'
    )) return;
    renderActiveSection();
  };
  window.addEventListener('keydown', (e) => { if (e.key === 'Escape') send({ type: 'close_panel' }); });
  send({ type: 'ready' });
</script>
</body>
</html>
"####;

/// Clean, ultra-fast Sequoia New Tab / Home Page (no floating Customize button — customize via Settings!).
pub fn render_newtab_html(
    home_config_json: &str,
    reduced_motion: bool,
    wallpaper_version: u64,
    has_custom_wp: bool,
    theme_tint_hex: &str,
    monochrome_tint: bool,
) -> String {
    let motion_attr = if reduced_motion { "reduced" } else { "full" };
    let tint_js = serde_json::to_string(theme_tint_hex).unwrap_or_else(|_| "\"\"".to_string());
    let custom_js = if has_custom_wp { "true" } else { "false" };
    let mono_js = if monochrome_tint { "true" } else { "false" };
    format!(
        r####"<!DOCTYPE html>
<html lang="en" data-motion="{motion_attr}">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>New Tab</title>
<style>
  * {{ box-sizing: border-box; margin: 0; padding: 0; user-select: none; }}
  @font-face {{ font-family: "Sequoia Emoji"; src: local("Segoe UI Emoji"); size-adjust: 120%; }}
  html, body {{
    width: 100%; height: 100%; overflow: hidden; background: #0c0e13;
    font-family: "SF Pro Display", "SF Pro Text", "SF Pro Rounded", "Sequoia Emoji", "Segoe UI Emoji", -apple-system, BlinkMacSystemFont, system-ui, sans-serif;
    -webkit-font-smoothing: antialiased;
  }}
  .wallpaper {{
    position: fixed; inset: -12px; z-index: 0;
    background: url("/wallpaper.img?v={wallpaper_version}") center center / cover no-repeat;
    transition: filter 320ms ease;
  }}
  .wp-tint {{
    position: fixed; inset: 0; z-index: 1; pointer-events: none;
    mix-blend-mode: soft-light; opacity: 0; transition: background 320ms ease, opacity 320ms ease;
  }}
  .dim {{ position: fixed; inset: 0; z-index: 2; background: #000; opacity: 0; pointer-events: none; transition: opacity 200ms ease; }}
  .stage {{
    position: relative; z-index: 3; width: 100%; height: 100%;
    display: grid; grid-template-rows: 1fr auto 1fr; align-items: center; justify-items: center;
    padding: 32px; gap: 22px;
  }}
  .greeting {{
    align-self: end;
    font-size: clamp(16px, 2vw, 24px); font-weight: 500; letter-spacing: -0.01em;
    color: rgba(255,255,255,0.94); text-shadow: 0 2px 14px rgba(0,0,0,0.45);
    display: none;
  }}
  .clock-wrap {{ grid-row: 2; display: flex; flex-direction: column; align-items: center; gap: 10px; }}
  .clock-pill {{
    display: inline-flex; flex-direction: column; align-items: center; justify-content: center;
    padding: clamp(18px, 2.8vw, 34px) clamp(38px, 5.8vw, 72px);
    border-radius: clamp(38px, 6.2vw, 72px);
    background: rgba(14, 16, 22, 0.56);
    border: 1px solid rgba(255, 255, 255, 0.20);
    box-shadow: 0 20px 56px rgba(0, 0, 0, 0.30);
    transition: background 180ms ease, border-color 180ms ease, box-shadow 180ms ease;
  }}
  .clock-pill.no-pill {{
    background: transparent !important; border-color: transparent !important; box-shadow: none !important;
    padding: 0;
  }}
  .clock {{
    font-family: "SF Pro Display", "SF Pro Text", "SF Pro", system-ui, sans-serif;
    font-size: clamp(58px, 11vw, 152px); font-weight: 400; line-height: 1;
    letter-spacing: -0.022em; color: #fff; font-variant-numeric: tabular-nums;
    white-space: nowrap; text-shadow: 0 4px 24px rgba(0,0,0,0.28);
  }}
  .date {{
    margin-top: 8px; font-size: clamp(13px, 1.4vw, 18px); font-weight: 500;
    color: rgba(255,255,255,0.84); letter-spacing: 0.01em;
    text-shadow: 0 2px 10px rgba(0,0,0,0.35);
    display: none;
  }}
  .shortcuts {{
    grid-row: 3; align-self: start;
    display: flex; flex-wrap: wrap; align-items: center; justify-content: center;
    gap: 10px; max-width: 760px;
  }}
  .sc-tile {{
    position: relative;
    display: flex; flex-direction: column; align-items: center; gap: 6px;
    width: 74px; padding: 10px 6px 8px 6px; border-radius: 16px; border: 1px solid rgba(255,255,255,0.14);
    background: rgba(16, 19, 27, 0.72); color: #f4f6fb; text-decoration: none; cursor: pointer;
    box-shadow: 0 10px 26px rgba(0,0,0,0.26);
    transition: transform 180ms cubic-bezier(0.22, 1, 0.36, 1), background 160ms ease, border-color 160ms ease;
  }}
  .sc-tile:hover {{ transform: translateY(-3px) scale(1.04); background: rgba(28, 33, 46, 0.88); border-color: rgba(255,255,255,0.28); }}
  .sc-tile:active {{ transform: scale(0.95); }}
  .sc-rm {{
    position: absolute; top: -6px; right: -6px;
    width: 20px; height: 20px; border-radius: 50%;
    border: 1px solid rgba(255,255,255,0.22); background: rgba(22, 26, 36, 0.96);
    color: rgba(255,255,255,0.9); font-size: 10.5px; font-weight: 700; line-height: 1;
    display: grid; place-items: center; cursor: pointer;
    opacity: 0; transform: scale(0.75); pointer-events: none;
    box-shadow: 0 4px 10px rgba(0,0,0,0.45);
    transition: opacity 140ms ease, transform 160ms cubic-bezier(0.22, 1, 0.36, 1), background 140ms ease, color 140ms ease;
  }}
  .sc-tile:hover .sc-rm {{ opacity: 1; transform: scale(1); pointer-events: auto; }}
  .sc-rm:hover {{ background: #ef4444; border-color: #f87171; color: #fff; }}
  .sc-icon {{ width: 32px; height: 32px; border-radius: 10px; background: rgba(255,255,255,0.08); display: grid; place-items: center; }}
  .sc-icon svg {{ width: 17px; height: 17px; }}
  .sc-letter {{ font-size: 14px; font-weight: 700; }}
  .sc-name {{ font-size: 11px; font-weight: 500; color: rgba(255,255,255,0.88); max-width: 100%; overflow: hidden; text-overflow: ellipsis; white-space: nowrap; }}
</style>
</head>
<body>
<div class="wallpaper" id="wp"></div>
<div class="wp-tint" id="wp-tint"></div>
<div class="dim" id="dim"></div>
<div class="stage">
  <div class="greeting" id="greeting"></div>
  <div class="clock-wrap" id="clock-wrap">
    <div class="clock-pill" id="clock-pill">
      <div class="clock" id="clock"></div>
      <div class="date" id="date"></div>
    </div>
  </div>
  <div class="shortcuts" id="shortcuts"></div>
</div>
<script>
  const send = (p) => {{ try {{ window.ipc && window.ipc.postMessage(JSON.stringify(p)); }} catch (_) {{}} }};
  let cfg = {home_config_json};
  let isCustomWp = {custom_js};
  let tintHex = {tint_js};
  let monoTint = {mono_js};
  const wpEl = document.getElementById('wp');
  const tintEl = document.getElementById('wp-tint');
  const clockWrap = document.getElementById('clock-wrap');
  const clockPill = document.getElementById('clock-pill');
  const clockEl = document.getElementById('clock');
  const dateEl = document.getElementById('date');
  const greetEl = document.getElementById('greeting');
  const scEl = document.getElementById('shortcuts');
  const dimEl = document.getElementById('dim');

  function brandIcon(e) {{
    const u = (e.url || '').toLowerCase(); const c = e.color || '#f3f4f7';
    if (u.includes('github.com')) return `<svg viewBox="0 0 24 24" fill="${{c}}"><path d="M12 .5a12 12 0 0 0-3.8 23.4c.6.1.8-.3.8-.6v-2.2c-3.3.7-4-1.4-4-1.4-.5-1.4-1.3-1.8-1.3-1.8-1.1-.7.1-.7.1-.7 1.2.1 1.9 1.3 1.9 1.3 1.1 1.8 2.8 1.3 3.5 1 .1-.8.4-1.3.8-1.6-2.7-.3-5.5-1.3-5.5-6 0-1.3.5-2.4 1.3-3.2-.1-.3-.6-1.5.1-3.2 0 0 1-.3 3.3 1.2a11.4 11.4 0 0 1 6 0C17.3 5 18.3 5.3 18.3 5.3c.7 1.7.2 2.9.1 3.2.8.8 1.3 1.9 1.3 3.2 0 4.7-2.8 5.7-5.5 6 .4.4.8 1.1.8 2.2v3.3c0 .3.2.7.8.6A12 12 0 0 0 12 .5z"/></svg>`;
    if (u.includes('youtube.com')) return `<svg viewBox="0 0 24 24" fill="${{c}}"><path d="M23.5 6.2a3 3 0 0 0-2.1-2.1C19.5 3.6 12 3.6 12 3.6s-7.5 0-9.4.5A3 3 0 0 0 .5 6.2 31 31 0 0 0 0 12a31 31 0 0 0 .5 5.8 3 3 0 0 0 2.1 2.1c1.9.5 9.4.5 9.4.5s7.5 0 9.4-.5a3 3 0 0 0 2.1-2.1A31 31 0 0 0 24 12a31 31 0 0 0-.5-5.8zM9.6 15.6V8.4l6.2 3.6-6.2 3.6z"/></svg>`;
    if (u.includes('whatsapp.com')) return `<svg viewBox="0 0 24 24" fill="${{c}}"><path d="M12 2a10 10 0 0 0-8.6 15.1L2 22l5-1.3A10 10 0 1 0 12 2zm5.5 14.1c-.2.6-1.3 1.2-1.8 1.2-.5.1-1 .2-3.4-.8-2.9-1.2-4.7-4.1-4.8-4.3-.1-.2-1.1-1.5-1.1-2.9s.7-2 1-2.3c.2-.3.6-.3.8-.3h.6c.2 0 .4 0 .6.5.2.5.8 1.9.9 2.1.1.2.1.3 0 .5l-.4.5c-.2.2-.3.3-.1.6.2.3.8 1.3 1.7 2.1 1.2 1.1 2.2 1.4 2.5 1.5.3.1.5.1.7-.1l.8-1c.2-.2.4-.2.6-.1l1.9.9c.3.1.5.2.5.4.1.2.1.8-.1 1.4z"/></svg>`;
    if (u.includes('instagram.com')) return `<svg viewBox="0 0 24 24" fill="none" stroke="${{c}}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="3" y="3" width="18" height="18" rx="5"/><circle cx="12" cy="12" r="4"/><circle cx="17.5" cy="6.5" r="1" fill="${{c}}" stroke="none"/></svg>`;
    if (u.includes('mail.google.com')) return `<svg viewBox="0 0 24 24" fill="none" stroke="${{c}}" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect x="2.5" y="4.5" width="19" height="15" rx="2"/><path d="m3 6 9 7 9-7"/></svg>`;
    if (u.includes('chatgpt.com')) return `<svg viewBox="0 0 24 24" fill="none" stroke="${{c}}" stroke-width="1.9"><circle cx="12" cy="12" r="8"/><path d="M12 4v16M4 12h16M6.3 6.3l11.4 11.4M17.7 6.3 6.3 17.7" opacity="0.65"/></svg>`;
    if (u.includes('pinterest.com')) return `<svg viewBox="0 0 24 24"><circle cx="12" cy="12" r="9.5" fill="none" stroke="${{c}}" stroke-width="2"/><text x="12" y="16" text-anchor="middle" font-size="12" font-weight="800" fill="${{c}}" font-family="system-ui">P</text></svg>`;
    if (u.includes('reddit.com')) return `<svg viewBox="0 0 24 24" fill="${{c}}"><circle cx="12" cy="13" r="6.5"/><circle cx="9.6" cy="12.6" r="1" fill="#0c0e13"/><circle cx="14.4" cy="12.6" r="1" fill="#0c0e13"/><circle cx="17.5" cy="6.5" r="1.5"/></svg>`;
    return `<span class="sc-letter" style="color:${{c}}">${{(e.short || e.title || 'W').slice(0,2)}}</span>`;
  }}

  function tick() {{
    const now = new Date();
    let h = now.getHours();
    const m = String(now.getMinutes()).padStart(2, '0');
    const s = String(now.getSeconds()).padStart(2, '0');
    if (cfg.clock_24h) {{
      clockEl.textContent = `${{String(h).padStart(2, '0')}}:${{m}}${{cfg.show_seconds ? ':' + s : ''}}`;
    }} else {{
      const ap = h >= 12 ? 'PM' : 'AM';
      h = h % 12 || 12;
      clockEl.textContent = `${{h}}:${{m}}${{cfg.show_seconds ? ':' + s : ''}} ${{ap}}`;
    }}
    dateEl.textContent = now.toLocaleDateString(undefined, {{ weekday: 'long', month: 'long', day: 'numeric' }});
  }}

  function applyConfig() {{
    dimEl.style.opacity = String(Math.max(0, Math.min(70, cfg.wallpaper_dim || 0)) / 100);
    if (cfg.greeting && cfg.greeting.trim()) {{ greetEl.textContent = cfg.greeting.trim(); greetEl.style.display = 'block'; }}
    else {{ greetEl.style.display = 'none'; }}
    clockWrap.style.display = cfg.show_clock ? 'flex' : 'none';
    const scale = Math.max(60, Math.min(140, cfg.clock_size || 100)) / 100;
    clockEl.style.fontSize = `calc(clamp(58px, 11vw, 152px) * ${{scale}})`;
    clockEl.style.fontWeight = String(cfg.clock_weight || 400);
    clockEl.style.color = cfg.clock_color || '#ffffff';
    dateEl.style.display = cfg.show_date ? 'block' : 'none';
    clockPill.classList.toggle('no-pill', !cfg.clock_pill);
    if (cfg.clock_pill) {{
      const a = Math.max(0, Math.min(90, cfg.clock_pill_alpha ?? 56)) / 100;
      clockPill.style.background = `rgba(14, 16, 22, ${{a.toFixed(2)}})`;
    }}

    scEl.innerHTML = '';
    if (cfg.show_shortcuts && (cfg.shortcuts || []).length) {{
      scEl.style.display = 'flex';
      for (const item of cfg.shortcuts) {{
        const a = document.createElement('a');
        a.className = 'sc-tile'; a.href = item.url;
        a.title = item.title;
        a.innerHTML = `<button class="sc-rm" type="button" title="Remove shortcut">✕</button><div class="sc-icon">${{brandIcon(item)}}</div><div class="sc-name"></div>`;
        a.querySelector('.sc-name').textContent = item.title;
        a.querySelector('.sc-rm').addEventListener('click', (ev) => {{ ev.preventDefault(); ev.stopPropagation(); send({{ type: 'remove_home_shortcut', url: item.url }}); }});
        a.addEventListener('contextmenu', (ev) => {{ ev.preventDefault(); send({{ type: 'remove_home_shortcut', url: item.url }}); }});
        scEl.appendChild(a);
      }}
    }} else {{ scEl.style.display = 'none'; }}
    tick();
  }}

  function applyWallpaperTint() {{
    if (isCustomWp) {{
      wpEl.style.filter = 'none';
      tintEl.style.opacity = '0';
      return;
    }}
    if (monoTint && !tintHex) {{
      wpEl.style.filter = 'saturate(0.08) brightness(0.90)';
      tintEl.style.opacity = '0';
      return;
    }}
    if (!tintHex || tintHex.length !== 7 || tintHex[0] !== '#') {{
      wpEl.style.filter = 'none';
      tintEl.style.opacity = '0';
      return;
    }}
    const n = parseInt(tintHex.slice(1), 16);
    const r = ((n >> 16) & 255) / 255, g = ((n >> 8) & 255) / 255, b = (n & 255) / 255;
    const max = Math.max(r, g, b), min = Math.min(r, g, b), d = max - min, l = (max + min) / 2;
    let h = 218, s = 0;
    if (d > 0.0001) {{
      s = d / (1 - Math.abs(2 * l - 1));
      h = max === r ? ((g - b) / d + (g < b ? 6 : 0)) * 60 : max === g ? ((b - r) / d + 2) * 60 : ((r - g) / d + 4) * 60;
    }}
    if (s < 0.08) {{
      wpEl.style.filter = 'saturate(0.08) brightness(0.90)';
      tintEl.style.opacity = '0';
      return;
    }}
    // Default abstract blue wallpaper sits around hue 218°
    const delta = Math.round(h - 218);
    const sat = (0.78 + Math.min(0.65, s * 0.72)).toFixed(2);
    wpEl.style.filter = `hue-rotate(${{delta}}deg) saturate(${{sat}})`;
    tintEl.style.background = `radial-gradient(75% 75% at 50% 45%, ${{tintHex}}55 0%, transparent 75%)`;
    tintEl.style.opacity = '0.45';
  }}

  window.__SET_WALLPAPER__ = (ver, customFlag) => {{
    if (typeof customFlag === 'boolean') isCustomWp = customFlag;
    wpEl.style.backgroundImage = `url("/wallpaper.img?v=${{ver}}")`;
    applyWallpaperTint();
  }};
  window.__HOME_SYNC__ = (nextCfg, wpVer, customFlag, nextTint, nextMono) => {{
    cfg = nextCfg;
    if (typeof customFlag === 'boolean') isCustomWp = customFlag;
    if (typeof nextTint === 'string') tintHex = nextTint;
    if (typeof nextMono === 'boolean') monoTint = nextMono;
    if (typeof wpVer === 'number') window.__SET_WALLPAPER__(wpVer, isCustomWp);
    applyConfig();
    applyWallpaperTint();
  }};

  applyWallpaperTint();
  applyConfig();
  setInterval(tick, 1000);
</script>
</body>
</html>
"####
    )
}

pub fn render_extensions_page_html(state_json: &str) -> String {
    format!(
        r####"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Extensions</title>
<style>
  :root {{
    --bg: #0c0e13; --card: #151821; --card-hover: #1b202c;
    --border: rgba(255,255,255,0.09); --text: #f3f5fa; --text-2: #8c95ab;
    --accent: #3b82f6; --accent-soft: rgba(59,130,246,0.20); --accent-border: rgba(59,130,246,0.55); --accent-text: #ffffff;
    --blue: #3b82f6; --green: #22c55e; --red: #ef4444;
    --ease: cubic-bezier(0.22, 1, 0.36, 1);
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; }}
  @font-face {{ font-family: "Sequoia Emoji"; src: local("Segoe UI Emoji"); size-adjust: 120%; }}
  html, body {{
    min-height: 100%; background: var(--bg); color: var(--text);
    font-family: "SF Pro Display", "SF Pro Text", "SF Pro Rounded", "Sequoia Emoji", "Segoe UI Emoji", -apple-system, BlinkMacSystemFont, system-ui, sans-serif;
    -webkit-font-smoothing: antialiased;
  }}
  .page {{ max-width: 1020px; margin: 0 auto; padding: 52px 32px 64px 32px; }}
  .header {{
    display: flex; align-items: center; justify-content: space-between; gap: 16px;
    flex-wrap: wrap; margin-bottom: 26px; padding-bottom: 20px; border-bottom: 1px solid var(--border);
  }}
  .brand {{ display: flex; align-items: center; gap: 14px; }}
  .brand-orb {{
    width: 46px; height: 46px; border-radius: 13px;
    overflow: hidden; flex-shrink: 0;
    box-shadow: 0 6px 18px rgba(0, 0, 0, 0.36);
  }}
  .header h1 {{ font-size: 24px; font-weight: 700; letter-spacing: -0.025em; }}
  .header p {{ font-size: 13px; color: var(--text-2); margin-top: 2px; }}
  .actions {{ display: flex; align-items: center; gap: 9px; flex-wrap: wrap; }}
  .search {{
    width: 240px; height: 38px; padding: 0 14px; border-radius: 999px;
    border: 1px solid var(--border); background: #14171f; color: var(--text);
    font-size: 13px; outline: 0;
  }}
  .search:focus {{ border-color: var(--accent); }}
  .btn {{
    height: 38px; padding: 0 15px; border-radius: 11px; border: 1px solid var(--border);
    background: #1b202c; color: #fff; font-size: 12.6px; font-weight: 600;
    cursor: pointer; display: inline-flex; align-items: center; gap: 7px;
    transition: background 140ms var(--ease), transform 140ms var(--ease);
  }}
  .btn:hover {{ background: #242b3b; }}
  .btn:active {{ transform: scale(0.96); }}
  .btn-emerald {{ background: var(--accent); border-color: transparent; color: var(--accent-text); }}
  .btn-emerald:hover {{ filter: brightness(1.1); background: var(--accent); }}
  .btn-blue {{ background: var(--blue); border-color: transparent; }}
  .btn-blue:hover {{ background: #2563eb; }}
  .btn-green {{ background: #16a34a; border-color: transparent; }}
  .btn-green:hover {{ background: #15803d; }}

  .tabs-bar {{ display: flex; align-items: center; gap: 6px; margin-bottom: 18px; flex-wrap: wrap; }}
  .view-tab {{
    height: 36px; padding: 0 16px; border-radius: 10px; border: 1px solid var(--border);
    background: #14171f; color: var(--text-2); font-size: 13px; font-weight: 600; cursor: pointer;
    transition: background 140ms var(--ease), color 140ms var(--ease), border-color 140ms var(--ease);
  }}
  .view-tab:hover {{ color: #fff; background: #1d2230; }}
  .view-tab.active {{ background: var(--accent-soft); border-color: var(--accent-border); color: #fff; }}
  .cat-bar {{ display: flex; align-items: center; gap: 7px; margin-left: auto; flex-wrap: wrap; }}
  .cat-pill {{
    height: 30px; padding: 0 12px; border-radius: 999px; border: 1px solid var(--border);
    background: transparent; color: var(--text-2); font-size: 11.8px; font-weight: 550; cursor: pointer;
    transition: background 130ms var(--ease), color 130ms var(--ease);
  }}
  .cat-pill:hover {{ background: #1c202b; color: #fff; }}
  .cat-pill.active {{ background: #232836; border-color: rgba(255,255,255,0.22); color: #fff; }}
  .sec-title {{
    font-size: 11.4px; font-weight: 700; text-transform: uppercase;
    letter-spacing: 0.06em; color: var(--text-2); margin: 22px 0 12px 2px;
  }}
  .grid {{ display: grid; grid-template-columns: repeat(auto-fill, minmax(300px, 1fr)); gap: 14px; }}
  .card {{
    background: var(--card); border: 1px solid var(--border); border-radius: 16px;
    padding: 18px; display: flex; flex-direction: column; gap: 12px;
    transition: background 150ms var(--ease), border-color 150ms var(--ease);
  }}
  .card:hover {{ background: var(--card-hover); border-color: rgba(255,255,255,0.16); }}
  .card-wide {{ grid-column: 1 / -1; }}
  .card-top {{ display: flex; align-items: flex-start; gap: 13px; }}
  .ext-icon {{
    width: 40px; height: 40px; border-radius: 11px; flex-shrink: 0;
    display: grid; place-items: center; font-size: 15px; font-weight: 700;
    background: rgba(255,255,255,0.06); color: #fff;
  }}
  .ext-icon.green {{ background: rgba(34,197,94,0.16); color: #4ade80; }}
  .ext-icon.red {{ background: rgba(239,68,68,0.16); color: #f87171; }}
  .ext-icon.blue {{ background: rgba(59,130,246,0.16); color: #60a5fa; }}
  .ext-icon.emerald {{ background: rgba(16,185,129,0.16); color: #6ee7b7; }}
  .card-meta {{ flex: 1; min-width: 0; }}
  .card-title {{ font-size: 14.5px; font-weight: 650; display: flex; align-items: center; gap: 7px; }}
  .ver {{ font-size: 10.6px; color: var(--text-2); font-weight: 500; }}
  .card-desc {{ font-size: 12.2px; color: var(--text-2); line-height: 1.45; margin-top: 3px; }}
  .card-foot {{ display: flex; align-items: center; justify-content: space-between; gap: 8px; margin-top: auto; padding-top: 8px; border-top: 1px solid rgba(255,255,255,0.06); }}
  .badge {{ padding: 3px 9px; border-radius: 999px; font-size: 11px; font-weight: 650; background: rgba(255,255,255,0.07); color: var(--text-2); }}
  .badge.green {{ background: rgba(34,197,94,0.16); color: #4ade80; }}
  .badge.emerald {{ background: rgba(16,185,129,0.16); color: #6ee7b7; }}
  .switch {{ position: relative; width: 44px; height: 24px; flex-shrink: 0; border-radius: 999px; border: 0; background: #2c3242; cursor: pointer; transition: background 180ms var(--ease); }}
  .switch.on {{ background: var(--green); }}
  .switch.accent.on {{ background: var(--accent); }}
  .switch::after {{ content: ""; position: absolute; left: 3px; top: 3px; width: 18px; height: 18px; border-radius: 50%; background: #fff; transition: transform 200ms var(--ease); }}
  .switch.on::after {{ transform: translateX(20px); }}

  .dl-row {{ display: flex; gap: 9px; flex-wrap: wrap; }}
  .dl-input {{ flex: 1; min-width: 240px; height: 38px; padding: 0 13px; border-radius: 10px; border: 1px solid var(--border); background: #0c0e13; color: var(--text); font-size: 12.8px; outline: 0; }}
  .dl-input:focus {{ border-color: var(--accent); }}
  .dl-bar {{ width: 100%; height: 6px; border-radius: 99px; background: #0c0e13; overflow: hidden; margin: 5px 0 3px; }}
  .dl-fill {{ height: 100%; background: var(--accent); transition: width 180ms var(--ease); }}
  .path-box {{ padding: 9px 12px; border-radius: 10px; background: #0c0e13; font-family: "SF Mono", ui-monospace, Consolas, monospace; font-size: 11px; color: var(--text-2); word-break: break-all; border: 1px solid rgba(255,255,255,0.06); }}
  .empty {{ padding: 28px; text-align: center; color: var(--text-2); font-size: 13px; line-height: 1.55; background: var(--card); border: 1px dashed rgba(255,255,255,0.14); border-radius: 16px; }}
</style>
</head>
<body>
<div class="page">
  <header class="header">
    <div class="brand">
      <div class="brand-orb">
        <img src="/app-icon.png" alt="Sequoia" style="width:100%;height:100%;object-fit:cover;display:block;" />
      </div>
      <div><h1>Sequoia Store</h1><p>Themes, built-in features, and Chrome / Edge extensions.</p></div>
    </div>
    <div class="actions">
      <input class="search" id="ext-search" placeholder="Search store &amp; installed..." />
      <button class="btn" id="refresh-btn">Refresh</button>
      <button class="btn btn-emerald" id="load-unpacked-btn">+ Load Unpacked</button>
    </div>
  </header>

  <div class="tabs-bar">
    <button class="view-tab active" data-view="store">Store</button>
    <button class="view-tab" data-view="themes">Themes</button>
    <button class="view-tab" data-view="installed">Installed</button>
    <div class="cat-bar" id="cat-bar">
      <button class="cat-pill active" data-cat="All">All</button>
      <button class="cat-pill" data-cat="Privacy">Privacy</button>
      <button class="cat-pill" data-cat="Appearance">Appearance</button>
      <button class="cat-pill" data-cat="Media">Media</button>
      <button class="cat-pill" data-cat="Security">Security</button>
      <button class="cat-pill" data-cat="Productivity">Productivity</button>
    </div>
  </div>

  <div id="store-view">
    <div class="sec-title" style="margin-top:4px;">Featured Themes</div>
    <div class="grid" id="store-themes-preview" style="margin-bottom:10px;"></div>
    <div class="sec-title">Featured Sequoia Extensions</div>
    <div class="grid" id="store-grid"></div>
    <div class="sec-title">Curated Web Extensions</div>
    <div class="grid" id="rec-grid"></div>
  </div>

  <div id="themes-view" style="display:none;">
    <div class="sec-title" style="margin-top:4px;">Sequoia Themes — Instant Live Color &amp; Wallpaper Tint</div>
    <div class="grid" id="themes-grid"></div>
  </div>

  <div id="installed-view" style="display:none;">
    <div class="sec-title" style="margin-top:4px;">Built-in Extensions</div>
    <div class="grid" id="builtin-grid"></div>
    <div class="sec-title">Installed Unpacked Extensions</div>
    <div id="unpacked-area"></div>
  </div>
</div>
<script>
  const send = (p) => {{ try {{ window.ipc && window.ipc.postMessage(JSON.stringify(p)); }} catch (_) {{}} }};
  let st = {state_json};
  let q = '', view = 'store', activeCat = 'All';
  const esc = (s) => String(s || '').replace(/[&<>"']/g, c => ({{ '&':'&amp;','<':'&lt;','>':'&gt;','"':'&quot;',"'":'&#39;' }}[c]));

  const STORE_THEMES = [
    {{ id: '', name: 'Obsidian', desc: 'Classic matte dark with midnight sapphire wallpaper.', grad: 'linear-gradient(135deg, #0c0e13, #1c2e59)' }},
    {{ id: '#2563eb', name: 'Midnight Sapphire', desc: 'Deep cobalt glass surfaces with bright sapphire accents.', grad: 'linear-gradient(135deg, #071226, #2563eb)' }},
    {{ id: '#10b981', name: 'Deep Pine', desc: 'Calm forest emerald chrome with tinted green waves.', grad: 'linear-gradient(135deg, #061812, #10b981)' }},
    {{ id: '#8b5cf6', name: 'Royal Plum', desc: 'Velvet violet obsidian with luminous lavender edges.', grad: 'linear-gradient(135deg, #120924, #8b5cf6)' }},
    {{ id: '#f43f5e', name: 'Velvet Rose', desc: 'Warm dark wine aesthetic with soft rose highlights.', grad: 'linear-gradient(135deg, #1e0810, #f43f5e)' }},
    {{ id: '#f59e0b', name: 'Sunset Amber', desc: 'Cozy espresso dark mode with golden amber warmth.', grad: 'linear-gradient(135deg, #1c1204, #f59e0b)' }},
    {{ id: '#06b6d4', name: 'Pacific Ocean', desc: 'Crisp deep teal surfaces with coastal cyan glow.', grad: 'linear-gradient(135deg, #05161b, #06b6d4)' }},
    {{ id: '#6366f1', name: 'Nordic Indigo', desc: 'Clean Apple-inspired slate indigo for daily focus.', grad: 'linear-gradient(135deg, #0b0d24, #6366f1)' }},
    {{ id: '#dc2626', name: 'Crimson Noir', desc: 'Bold carbon dark paired with sharp crimson accents.', grad: 'linear-gradient(135deg, #1c0707, #dc2626)' }},
    {{ id: '#64748b', name: 'Graphite Slate', desc: 'Understated monochrome steel for zero distractions.', grad: 'linear-gradient(135deg, #0e1116, #64748b)' }},
  ];

  const DEFAULT_CURATED = [
    {{ name: 'Proton Pass', desc: 'Private, end-to-end encrypted passwords & email aliases (native MV3 extension).', url: 'https://pass.proton.me/', cat: 'Security', cws_id: 'ghmbeldphafepmbegfdlkpapadhbakde', slug: 'proton-pass' }},
    {{ name: 'Bitwarden', desc: 'Open-source encrypted password manager & autofill (native MV3 extension).', url: 'https://vault.bitwarden.com/', cat: 'Security', cws_id: 'nngceckbapebfimnlniiiahkandclblb', slug: 'bitwarden' }},
    {{ name: 'uBlock Origin Lite', desc: 'Official gorhill MV3 ad & tracker blocker — works directly inside Sequoia.', url: 'https://github.com/gorhill/uBlock/releases', cat: 'Privacy', cws_id: 'ddkjiahejlhfcafbddmgiahcphecmpfh', slug: 'ublock-origin-lite' }},
    {{ name: 'SponsorBlock', desc: 'Skip sponsored segments in YouTube videos automatically.', url: 'https://sponsor.ajay.app/', cat: 'Media' }},
    {{ name: 'Dark Reader', desc: 'Customizable dark theme for every website.', url: 'https://darkreader.org/', cat: 'Appearance' }},
    {{ name: 'JSON Formatter', desc: 'Readable, collapsible JSON viewer for developers.', url: 'https://github.com/callumlocke/json-formatter', cat: 'Productivity' }},
  ];

  function applyExtAccent() {{
    const root = document.documentElement.style;
    const th = st.theme_color || '';
    if (th && th.length === 7 && th[0] === '#') {{
      const n = parseInt(th.slice(1), 16), r = ((n>>16)&255)/255, g = ((n>>8)&255)/255, b = (n&255)/255;
      const max = Math.max(r,g,b), min = Math.min(r,g,b), d = max-min, l = (max+min)/2;
      let h = 0, s = 0; if (d > 0.0001) {{ s = d/(1-Math.abs(2*l-1)); h = max===r ? ((g-b)/d+(g<b?6:0))*60 : max===g ? ((b-r)/d+2)*60 : ((r-g)/d+4)*60; }}
      const ts = Math.round(Math.max(18, Math.min(44, s*46))), bs = Math.round(Math.max(24, Math.min(68, s*65)));
      const lum = 0.2126*r + 0.7152*g + 0.0722*b;
      root.setProperty('--bg', `hsl(${{Math.round(h)}}, ${{ts}}%, 7%)`);
      root.setProperty('--card', `hsl(${{Math.round(h)}}, ${{ts}}%, 11.5%)`);
      root.setProperty('--card-hover', `hsl(${{Math.round(h)}}, ${{ts}}%, 15%)`);
      root.setProperty('--border', `hsla(${{Math.round(h)}}, ${{bs}}%, 72%, 0.16)`);
      root.setProperty('--accent', th);
      root.setProperty('--accent-soft', `rgba(${{(n>>16)&255}},${{(n>>8)&255}},${{n&255}},0.22)`);
      root.setProperty('--accent-border', `rgba(${{(n>>16)&255}},${{(n>>8)&255}},${{n&255}},0.60)`);
      root.setProperty('--accent-text', lum > 0.62 ? '#0c0e13' : '#ffffff');
      return;
    }}
    ['--bg','--card','--card-hover','--border'].forEach(k => root.removeProperty(k));
    if (st.accent_mode === 'off') {{
      root.setProperty('--accent', '#e5e9f2');
      root.setProperty('--accent-soft', 'rgba(255,255,255,0.12)');
      root.setProperty('--accent-border', 'rgba(255,255,255,0.34)');
      root.setProperty('--accent-text', '#0c0e13');
      return;
    }}
    const hex = st.accent_mode === 'custom' ? (st.accent_color || '#3b82f6') : (st.wallpaper_accent_color || '#3b82f6');
    const clean = hex.replace('#', '');
    const n = clean.length === 6 ? parseInt(clean, 16) : 0x3b82f6;
    const r = (n >> 16) & 255, g = (n >> 8) & 255, b = n & 255;
    const lum = (0.2126*r + 0.7152*g + 0.0722*b) / 255;
    root.setProperty('--accent', hex);
    root.setProperty('--accent-soft', `rgba(${{r}},${{g}},${{b}},0.22)`);
    root.setProperty('--accent-border', `rgba(${{r}},${{g}},${{b}},0.60)`);
    root.setProperty('--accent-text', lum > 0.62 ? '#0c0e13' : '#ffffff');
  }}

  function render() {{
    applyExtAccent();
    const match = (s, cat) => (!q || String(s || '').toLowerCase().includes(q)) && (activeCat === 'All' || !cat || cat === activeCat);
    const ab = st.adblock || {{ enabled: true, total_blocked: 0, builtin_count: 200 }};
    const dl = st.downloader || {{ yt_dlp_ready: false, ffmpeg_ready: false, installing_tools: false, install_status: '', items: [] }};

    document.getElementById('store-view').style.display = view === 'store' ? 'block' : 'none';
    document.getElementById('themes-view').style.display = view === 'themes' ? 'block' : 'none';
    document.getElementById('installed-view').style.display = view === 'installed' ? 'block' : 'none';
    document.getElementById('cat-bar').style.display = view === 'store' ? 'flex' : 'none';
    document.querySelectorAll('.view-tab').forEach(b => b.classList.toggle('active', b.dataset.view === view));
    document.querySelectorAll('.cat-pill').forEach(b => b.classList.toggle('active', b.dataset.cat === activeCat));

    const curTheme = (st.theme_color || '').toLowerCase();
    const buildThemeCard = (t) => {{
      const isAct = curTheme === t.id.toLowerCase();
      const c = document.createElement('div'); c.className = 'card';
      c.style.padding = '12px';
      c.innerHTML = `<div style="height:68px;border-radius:11px;background:${{t.grad}};border:1px solid rgba(255,255,255,0.14);display:flex;align-items:flex-end;padding:9px 11px;"><span style="font-size:12px;font-weight:700;color:#fff;text-shadow:0 2px 8px rgba(0,0,0,0.45);">${{esc(t.name)}}</span></div>
        <div class="card-desc" style="margin-top:2px;">${{esc(t.desc)}}</div>
        <div class="card-foot" style="padding-top:8px;"><span class="badge ${{isAct ? 'emerald' : ''}}">${{isAct ? 'Active' : 'Theme'}}</span><button class="btn ${{isAct ? '' : 'btn-emerald'}}" style="height:29px;padding:0 12px;font-size:11.6px;">${{isAct ? 'Applied' : 'Apply'}}</button></div>`;
      c.querySelector('button').addEventListener('click', () => {{
        st.theme_color = t.id;
        send({{ type: 'set_theme_color', color: t.id }});
        render();
      }});
      return c;
    }};

    const thPreview = document.getElementById('store-themes-preview');
    thPreview.innerHTML = '';
    for (const t of STORE_THEMES.slice(0, 3).filter(x => match(x.name + ' ' + x.desc + ' theme', 'Appearance'))) {{
      thPreview.appendChild(buildThemeCard(t));
    }}
    const thGrid = document.getElementById('themes-grid');
    thGrid.innerHTML = '';
    for (const t of STORE_THEMES.filter(x => !q || (x.name + ' ' + x.desc).toLowerCase().includes(q))) {{
      thGrid.appendChild(buildThemeCard(t));
    }}

    const storeGrid = document.getElementById('store-grid');
    storeGrid.innerHTML = '';
    const storeBuiltins = [
      {{ name: 'Sequoia Shield', cat: 'Privacy', desc: `${{ab.builtin_count}}+ ad, malware & tracker rules, anti-redirect, popunder blocker & DRM-safe playback.`, tone: 'green', on: !!ab.enabled, toggle: () => send({{ type: 'set_adblock_enabled', enabled: !ab.enabled }}), cfg: 'adblock' }},
      {{ name: 'Sequoia Dark', cat: 'Appearance', desc: 'Smart color-preserving dark mode that leaves photos, logos, and brand colors pure.', tone: 'blue', on: !!st.dark_mode_sites, toggle: () => send({{ type: 'set_dark_mode_sites', enabled: !st.dark_mode_sites }}), cfg: 'appearance' }},
      {{ name: 'Volume Booster', cat: 'Media', desc: 'Clean peak-limited boost up to 600% with zero distortion or clipping. DRM-safe.', tone: 'blue', on: !!st.volume_boost_enabled, toggle: () => send({{ type: 'set_volume_booster', enabled: !st.volume_boost_enabled, boost: st.volume_boost_pct ?? 100, limiter: st.volume_boost_limiter !== false }}), cfg: 'extensions' }},
      {{ name: 'Universal Downloader', cat: 'Media', desc: 'Download videos, audio & high-quality images from 1,000+ sites, carousels, and direct links.', tone: 'red', on: !!(dl.yt_dlp_ready && dl.ffmpeg_ready), toggle: () => send({{ type: 'install_dl_tools' }}), cfg: 'extensions' }},
      {{ name: 'DRM Playback Engine', cat: 'Media', desc: 'Hardware PlayReady & Widevine playback ready for Netflix, Udemy, Prime Video, and Spotify.', tone: 'emerald', on: true, locked: true }},
    ];
    for (const item of storeBuiltins) {{
      if (!match(item.name + ' ' + item.desc, item.cat)) continue;
      const c = document.createElement('div'); c.className = 'card';
      c.innerHTML = `<div class="card-top"><div class="ext-icon ${{item.tone}}">${{item.name.charAt(0)}}</div><div class="card-meta"><div class="card-title">${{esc(item.name)}} <span class="ver">${{item.cat}}</span></div><div class="card-desc">${{esc(item.desc)}}</div></div></div><div class="card-foot"><span class="badge ${{item.on ? 'emerald' : ''}}">${{item.on ? 'Active' : 'Off'}}</span><div style="display:flex;gap:7px;">${{item.cfg ? '<button class="btn" style="height:30px;padding:0 11px;font-size:11.6px;" data-cfg="1">Options</button>' : ''}}${{item.locked ? '' : `<button class="btn ${{item.on ? '' : 'btn-emerald'}}" style="height:30px;padding:0 12px;font-size:11.6px;" data-act="1">${{item.name === 'Universal Downloader' ? (item.on ? 'Ready' : 'Setup') : (item.on ? 'Disable' : 'Enable')}}</button>`}}</div></div>`;
      const cfgB = c.querySelector('[data-cfg]'); if (cfgB) cfgB.addEventListener('click', () => send({{ type: 'toggle_panel', panel: item.cfg }}));
      const actB = c.querySelector('[data-act]'); if (actB) actB.addEventListener('click', item.toggle);
      storeGrid.appendChild(c);
    }}

    const builtin = document.getElementById('builtin-grid');
    builtin.innerHTML = '';

    if (match('sequoia shield ublock adblock privacy', null)) {{
      const c = document.createElement('div'); c.className = 'card';
      c.innerHTML = `<div class="card-top"><div class="ext-icon green"><svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M12 22s8-4 8-10V5l-8-3-8 3v7c0 6 8 10 8 10z"/></svg></div><div class="card-meta"><div class="card-title">Sequoia Shield <span class="ver">Built-in</span></div><div class="card-desc">${{ab.builtin_count}}+ ad, malware &amp; tracker filters, anti-redirect, and popunder blocker. DRM-safe for Netflix &amp; Udemy.</div></div></div><div class="card-foot"><span class="badge green">${{ab.total_blocked}} blocked</span><div style="display:flex;gap:8px;align-items:center;"><button class="btn" style="height:30px;padding:0 11px;font-size:11.6px;" id="cfg-ublock">Configure</button><button class="switch ${{ab.enabled ? 'on' : ''}}" id="sw-ublock"></button></div></div>`;
      c.querySelector('#cfg-ublock').addEventListener('click', () => send({{ type: 'toggle_panel', panel: 'adblock' }}));
      c.querySelector('#sw-ublock').addEventListener('click', () => send({{ type: 'set_adblock_enabled', enabled: !ab.enabled }}));
      builtin.appendChild(c);
    }}

    if (match('sequoia dark mode theme color', null)) {{
      const c = document.createElement('div'); c.className = 'card';
      c.innerHTML = `<div class="card-top"><div class="ext-icon blue"><svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><path d="M21 12.79A9 9 0 1 1 11.21 3 7 7 0 0 0 21 12.79z"/></svg></div><div class="card-meta"><div class="card-title">Sequoia Dark <span class="ver">v1.0 · Built-in &amp; MV3</span></div><div class="card-desc">Smart color-preserving dark mode — keeps photos, videos, logos, and brand colors pure. Also packaged for Chrome, Edge, Brave &amp; Arc!</div></div></div><div class="card-foot"><span class="badge emerald">${{st.dark_mode_sites ? 'Active' : 'Paused'}}</span><div style="display:flex;gap:8px;align-items:center;"><button class="btn" style="height:30px;padding:0 11px;font-size:11.6px;" id="cfg-dark">Configure</button><button class="switch accent ${{st.dark_mode_sites ? 'on' : ''}}" id="sw-dark"></button></div></div>`;
      c.querySelector('#cfg-dark').addEventListener('click', () => send({{ type: 'toggle_panel', panel: 'extensions' }}));
      c.querySelector('#sw-dark').addEventListener('click', () => send({{ type: 'set_dark_mode_sites', enabled: !st.dark_mode_sites }}));
      builtin.appendChild(c);
    }}

    if (match('volume booster audio sound 600% limiter', null)) {{
      const pct = st.volume_boost_pct ?? 100;
      const lim = st.volume_boost_limiter !== false;
      const c = document.createElement('div'); c.className = 'card';
      c.innerHTML = `<div class="card-top"><div class="ext-icon blue"><svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><polygon points="11 5 6 9 2 9 2 15 6 15 11 19 11 5"/><path d="M15.54 8.46a5 5 0 0 1 0 7.07"/><path d="M19.07 4.93a10 10 0 0 1 0 14.14"/></svg></div><div class="card-meta"><div class="card-title">Sequoia Volume Booster <span class="ver">v1.0 · Built-in &amp; MV3</span></div><div class="card-desc">Boost any video/audio up to 600% with a studio soft-knee peak limiter so sound stays crystal clear with zero clipping.</div></div></div>
        <div style="display:flex;align-items:center;gap:10px;margin-top:4px;"><input type="range" id="ext-vb-sl" min="100" max="600" step="10" value="${{pct}}" style="flex:1;accent-color:var(--accent);" /><strong id="ext-vb-val" style="min-width:44px;text-align:right;font-size:12.6px;">${{pct}}%</strong></div>
        <div class="card-foot"><span class="badge emerald">${{st.volume_boost_enabled ? (pct + '% · ' + (lim ? 'Limiter On' : 'Raw')) : 'Ready'}}</span><div style="display:flex;gap:8px;align-items:center;"><button class="btn" style="height:30px;padding:0 11px;font-size:11.6px;" id="cfg-vol">Configure</button><button class="switch accent ${{st.volume_boost_enabled ? 'on' : ''}}" id="sw-vol"></button></div></div>`;
      c.querySelector('#cfg-vol').addEventListener('click', () => send({{ type: 'toggle_panel', panel: 'extensions' }}));
      c.querySelector('#sw-vol').addEventListener('click', () => send({{ type: 'set_volume_booster', enabled: !st.volume_boost_enabled, boost: pct, limiter: lim }}));
      const sl = c.querySelector('#ext-vb-sl');
      sl.addEventListener('input', () => {{
        const v = Number(sl.value);
        c.querySelector('#ext-vb-val').textContent = v + '%';
        send({{ type: 'set_volume_booster', enabled: v > 100 ? true : !!st.volume_boost_enabled, boost: v, limiter: lim }});
      }});
      builtin.appendChild(c);
    }}

    if (match('drm netflix udemy widevine playready', null)) {{
      const c = document.createElement('div'); c.className = 'card';
      c.innerHTML = `<div class="card-top"><div class="ext-icon emerald"><svg width="19" height="19" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2"><rect x="3" y="11" width="18" height="11" rx="2"/><path d="M7 11V7a5 5 0 0 1 10 0v4"/></svg></div><div class="card-meta"><div class="card-title">DRM Playback Engine <span class="ver">Built-in</span></div><div class="card-desc">Hardware-accelerated PlayReady &amp; Widevine playback for Netflix, Udemy, Prime Video, and Spotify.</div></div></div><div class="card-foot"><span class="badge emerald">Active</span><span class="ver">HEVC Ready</span></div>`;
      builtin.appendChild(c);
    }}

    if (match('universal downloader media video audio song mp3 4k image', null)) {{
      const c = document.createElement('div'); c.className = 'card card-wide';
      c.innerHTML = `<div class="card-top"><div class="ext-icon red"><svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round"><path d="M12 3v12m0 0-4-4m4 4 4-4M4 19h16"/></svg></div><div class="card-meta"><div class="card-title">Universal Downloader <span class="ver">Built-in</span></div><div class="card-desc">${{dl.yt_dlp_ready ? (dl.ffmpeg_ready ? 'Supports 1,000+ sites, carousels, high-quality images &amp; direct links. Right-click any media!' : 'yt-dlp found — install ffmpeg to merge max quality video / MP3 audio.') : 'One-click install yt-dlp & ffmpeg to download media from 1,000+ websites in highest quality.'}}</div></div><div style="display:flex;gap:8px;"><button class="btn" id="pick-dl">Change Folder</button><button class="btn" id="open-dl">Open Downloads</button></div></div>
        <div class="path-box" style="margin:6px 0;display:flex;align-items:center;justify-content:space-between;gap:8px;"><span style="overflow:hidden;text-overflow:ellipsis;white-space:nowrap;" title="${{esc(dl.output_dir || '')}}">${{esc(dl.output_dir || '')}}</span><button class="btn" id="reset-dl-dir" style="height:24px;padding:0 10px;font-size:11px;flex-shrink:0;">Default</button></div>
        ${{!dl.yt_dlp_ready || !dl.ffmpeg_ready ? `<button class="btn btn-blue" id="inst-dl" ${{dl.installing_tools ? 'disabled' : ''}}>${{dl.installing_tools ? 'Installing yt-dlp & ffmpeg...' : 'Install yt-dlp & ffmpeg (1-Click)'}}</button>` : ''}}
        ${{dl.install_status ? `<div class="ver">${{esc(dl.install_status)}}</div>` : ''}}
        <div class="dl-row"><input class="dl-input" id="yt-url" placeholder="Paste any video, audio, or media URL..." /><button class="btn btn-blue" id="go-vid">Download Video</button><button class="btn btn-green" id="go-aud">Download Audio</button></div>
        <div style="display:flex;justify-content:flex-end;margin-top:8px;"><button class="btn" id="open-dl-hist" style="height:28px;padding:0 12px;font-size:11.4px;">View Download History →</button></div>`;
      c.querySelector('#open-dl').addEventListener('click', () => send({{ type: 'open_downloads_dir' }}));
      c.querySelector('#pick-dl').addEventListener('click', () => send({{ type: 'pick_download_dir' }}));
      c.querySelector('#reset-dl-dir').addEventListener('click', () => send({{ type: 'reset_download_dir' }}));
      c.querySelector('#open-dl-hist').addEventListener('click', () => send({{ type: 'toggle_panel', panel: 'downloads' }}));
      const ib = c.querySelector('#inst-dl'); if (ib) ib.addEventListener('click', () => send({{ type: 'install_dl_tools' }}));
      const inp = c.querySelector('#yt-url');
      c.querySelector('#go-vid').addEventListener('click', () => {{ if (inp.value.trim()) send({{ type: 'download_media', url: inp.value.trim(), mode: 'video' }}); }});
      c.querySelector('#go-aud').addEventListener('click', () => {{ if (inp.value.trim()) send({{ type: 'download_media', url: inp.value.trim(), mode: 'audio' }}); }});
      builtin.appendChild(c);
    }}

    const area = document.getElementById('unpacked-area');
    const cwsBox = `<div class="card card-wide" style="margin-bottom:12px;">
      <div class="card-top"><div class="ext-icon">+</div><div class="card-meta"><div class="card-title">Install Chrome Web Store Extension</div><div class="card-desc">Paste any Chrome Web Store link or extension ID (works with Proton Pass, Bitwarden, and Manifest V3 extensions).</div></div></div>
      <div class="dl-row" style="margin-top:6px;"><input class="dl-input" id="cws-input" placeholder="https://chromewebstore.google.com/detail/... or 32-char ID" /><button class="btn btn-blue" id="cws-install-btn">Install Extension</button></div>
      ${{st.ext_status ? `<div class="ver" style="margin-top:6px;color:#93c5fd;">${{esc(st.ext_status)}}</div>` : ''}}
    </div>`;
    const exts = (st.extensions || []).filter(e => match(e.name + ' ' + e.description + ' ' + e.folder, null));
    if (!exts.length) {{
      area.innerHTML = cwsBox + `<div class="empty">No Chrome / Edge extensions installed yet.<br/>Use 1-click install for <b>Proton Pass</b> &amp; <b>Bitwarden</b> in the Store tab, paste a Chrome Web Store link above, or drop an unpacked folder into the folder below.</div><div class="path-box" style="margin-top:10px;">${{esc(st.extensions_dir || '')}}</div>`;
    }} else {{
      const g = document.createElement('div'); g.className = 'grid';
      for (const e of exts) {{
        const c = document.createElement('div'); c.className = 'card';
        c.innerHTML = `<div class="card-top"><div class="ext-icon">${{esc((e.name || 'E').charAt(0).toUpperCase())}}</div><div class="card-meta"><div class="card-title">${{esc(e.name)}} <span class="ver">v${{esc(e.version || '1.0')}}</span></div><div class="card-desc">${{esc(e.description || 'Chrome / Edge MV3 extension.')}}</div></div></div><div class="card-foot"><span class="badge emerald">Loaded</span><div style="display:flex;gap:6px;">${{e.has_popup ? `<button class="btn btn-blue" data-open="${{esc(e.folder)}}" style="height:28px;padding:0 11px;font-size:11.4px;">Open Popup</button>` : ''}}<button class="btn" data-rm="${{esc(e.folder)}}" style="height:28px;padding:0 11px;font-size:11.4px;color:#f87171;">Remove</button></div></div>`;
        const ob = c.querySelector('[data-open]'); if (ob) ob.addEventListener('click', () => send({{ type: 'open_extension_popup', folder: e.folder }}));
        c.querySelector('[data-rm]').addEventListener('click', () => send({{ type: 'uninstall_extension', folder: e.folder }}));
        g.appendChild(c);
      }}
      area.innerHTML = cwsBox; area.appendChild(g);
      const p = document.createElement('div'); p.className = 'path-box'; p.style.marginTop = '10px'; p.textContent = st.extensions_dir || ''; area.appendChild(p);
    }}
    const cwsBtn = area.querySelector('#cws-install-btn');
    const cwsInp = area.querySelector('#cws-input');
    if (cwsBtn && cwsInp) {{
      cwsBtn.addEventListener('click', () => {{ const v = cwsInp.value.trim(); if (v) send({{ type: 'install_cws_extension', id: v, slug: '' }}); }});
      cwsInp.addEventListener('keydown', (e) => {{ if (e.key === 'Enter' && cwsInp.value.trim()) send({{ type: 'install_cws_extension', id: cwsInp.value.trim(), slug: '' }}); }});
    }}

    const catalog = (st.store_catalog && st.store_catalog.length) ? st.store_catalog : DEFAULT_CURATED;
    const rec = document.getElementById('rec-grid');
    rec.innerHTML = '';
    for (const r of catalog.filter(x => match(x.name + ' ' + x.desc, x.cat || x.tag))) {{
      const installed = r.slug ? (st.extensions || []).some(e => e.folder === r.slug) : false;
      const c = document.createElement('div'); c.className = 'card';
      const actionHtml = r.cws_id
        ? (installed
            ? `<div style="display:flex;gap:6px;"><button class="btn btn-blue" data-act="popup" style="height:30px;padding:0 12px;font-size:11.6px;">Open Popup</button><button class="btn" data-act="vault" style="height:30px;padding:0 10px;font-size:11.4px;">Vault ↗</button></div>`
            : `<div style="display:flex;gap:6px;"><button class="btn btn-blue" data-act="install" style="height:30px;padding:0 12px;font-size:11.6px;">Install Extension</button><button class="btn" data-act="vault" style="height:30px;padding:0 10px;font-size:11.4px;">Web ↗</button></div>`)
        : `<button class="btn" data-act="get" style="height:30px;padding:0 12px;font-size:11.6px;">Get ↗</button>`;
      c.innerHTML = `<div class="card-top"><div class="ext-icon">${{esc((r.name || 'E').charAt(0))}}</div><div class="card-meta"><div class="card-title">${{esc(r.name)}} ${{installed ? '<span class="ver" style="color:#4ade80;">Installed</span>' : ''}}</div><div class="card-desc">${{esc(r.desc)}}</div></div></div><div class="card-foot"><span class="badge">${{esc(r.cat || r.tag || 'Extension')}}</span>${{actionHtml}}</div>`;
      const bi = c.querySelector('[data-act="install"]'); if (bi) bi.addEventListener('click', () => send({{ type: 'install_cws_extension', id: r.cws_id, slug: r.slug || '' }}));
      const bp = c.querySelector('[data-act="popup"]'); if (bp) bp.addEventListener('click', () => send({{ type: 'open_extension_popup', folder: r.slug || '' }}));
      const bv = c.querySelector('[data-act="vault"]'); if (bv) bv.addEventListener('click', () => send({{ type: 'open_url_new_tab', url: r.url }}));
      const bg = c.querySelector('[data-act="get"]'); if (bg) bg.addEventListener('click', () => send({{ type: 'open_url_new_tab', url: r.url }}));
      rec.appendChild(c);
    }}
  }}

  document.querySelectorAll('.view-tab').forEach(b => b.addEventListener('click', () => {{ view = b.dataset.view; render(); }}));
  document.querySelectorAll('.cat-pill').forEach(b => b.addEventListener('click', () => {{ activeCat = b.dataset.cat; render(); }}));
  document.getElementById('ext-search').addEventListener('input', (e) => {{ q = e.target.value.trim().toLowerCase(); render(); }});
  document.getElementById('refresh-btn').addEventListener('click', () => send({{ type: 'refresh_extensions' }}));
  document.getElementById('load-unpacked-btn').addEventListener('click', () => send({{ type: 'open_extensions_dir' }}));
  window.__EXT_PAGE_SYNC__ = (next) => {{ st = next; render(); }};
  render();
</script>
</body>
</html>
"####
    )
}

pub fn render_welcome_html(state_json: &str) -> String {
    format!(
        r####"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8" />
<meta name="viewport" content="width=device-width, initial-scale=1.0" />
<title>Welcome to Sequoia</title>
<style>
  :root {{
    --bg: #0c0e13; --surface: #141720; --card: #191d28; --hover: #212636;
    --border: rgba(255,255,255,0.10); --text: #f3f5fa; --text-2: #9aa3b8;
    --accent: #3b82f6; --accent-soft: rgba(59,130,246,0.22); --accent-border: rgba(59,130,246,0.65); --accent-text: #ffffff;
    --ease: cubic-bezier(0.22, 1, 0.36, 1);
  }}
  * {{ box-sizing: border-box; margin: 0; padding: 0; user-select: none; }}
  @font-face {{ font-family: "Sequoia Emoji"; src: local("Segoe UI Emoji"); size-adjust: 120%; }}
  html, body {{
    width: 100%; height: 100%; overflow: hidden;
    background: var(--bg); color: var(--text);
    font-family: "SF Pro Display", "SF Pro Text", "SF Pro Rounded", "Sequoia Emoji", "Segoe UI Emoji", -apple-system, BlinkMacSystemFont, system-ui, sans-serif;
    -webkit-font-smoothing: antialiased;
    transition: background 280ms var(--ease);
  }}
  .ambient {{
    position: fixed; inset: 0; pointer-events: none;
    background: radial-gradient(60% 55% at 50% 10%, var(--accent-soft), transparent 70%);
    opacity: 0.9; transition: background 280ms var(--ease);
  }}
  .shell {{
    position: relative; width: 100%; height: 100%;
    display: grid; place-items: center; padding: 28px;
  }}
  .panel {{
    width: min(680px, 100%); background: var(--surface);
    border: 1px solid var(--border); border-radius: 26px;
    padding: 36px 38px 30px 38px;
    box-shadow: 0 28px 80px rgba(0,0,0,0.45);
    display: flex; flex-direction: column; gap: 22px;
    animation: rise 420ms var(--ease);
  }}
  @keyframes rise {{ from {{ opacity: 0; transform: translateY(14px) scale(0.985); }} to {{ opacity: 1; transform: translateY(0) scale(1); }} }}
  .brand {{ display: flex; align-items: center; gap: 14px; }}
  .orb {{
    width: 48px; height: 48px; border-radius: 15px;
    background: var(--accent-soft); border: 1px solid var(--accent-border);
    display: grid; place-items: center; color: var(--accent);
  }}
  h1 {{ font-size: 28px; font-weight: 700; letter-spacing: -0.03em; }}
  .sub {{ font-size: 13.6px; color: var(--text-2); margin-top: 3px; }}
  .dots {{ display: flex; gap: 6px; margin-left: auto; }}
  .dot {{ width: 8px; height: 8px; border-radius: 99px; background: rgba(255,255,255,0.16); transition: width 220ms var(--ease), background 220ms var(--ease); }}
  .dot.active {{ width: 24px; background: var(--accent); }}
  .step {{ display: none; flex-direction: column; gap: 14px; min-height: 225px; }}
  .step.active {{ display: flex; animation: fadeIn 260ms var(--ease); }}
  @keyframes fadeIn {{ from {{ opacity: 0; transform: translateY(8px); }} to {{ opacity: 1; transform: translateY(0); }} }}
  .label {{ font-size: 12.2px; font-weight: 600; color: var(--text-2); text-transform: uppercase; letter-spacing: 0.06em; }}
  .swatches {{ display: flex; gap: 12px; flex-wrap: wrap; align-items: center; }}
  .swatch {{
    width: 44px; height: 44px; border-radius: 14px; border: 2px solid rgba(255,255,255,0.16);
    cursor: pointer; transition: transform 160ms var(--ease), border-color 160ms var(--ease), box-shadow 160ms var(--ease);
  }}
  .swatch:hover {{ transform: scale(1.08); }}
  .swatch.active {{ border-color: #fff; box-shadow: 0 0 0 3px var(--accent-soft); transform: scale(1.06); }}
  .color-pick {{ width: 44px; height: 44px; border: 0; border-radius: 14px; background: transparent; cursor: pointer; }}
  .preview-box {{
    margin-top: 6px; padding: 14px 16px; border-radius: 16px;
    background: var(--card); border: 1px solid var(--border);
    display: flex; align-items: center; justify-content: space-between;
  }}
  .preview-pill {{
    padding: 6px 14px; border-radius: 999px; background: var(--accent); color: var(--accent-text);
    font-size: 12px; font-weight: 600;
  }}
  .seg {{ display: grid; grid-template-columns: repeat(2, 1fr); gap: 9px; }}
  .seg.four {{ grid-template-columns: repeat(4, 1fr); }}
  .choice {{
    height: 44px; border-radius: 13px; border: 1px solid var(--border);
    background: var(--card); color: var(--text); font-size: 13px; font-weight: 550;
    cursor: pointer; transition: background 140ms var(--ease), border-color 140ms var(--ease);
  }}
  .choice:hover {{ background: var(--hover); }}
  .choice.active {{ background: var(--accent-soft); border-color: var(--accent-border); color: #fff; }}
  .trow {{
    padding: 13px 16px; border-radius: 14px; background: var(--card); border: 1px solid var(--border);
    display: flex; align-items: center; justify-content: space-between; gap: 14px;
  }}
  .trow strong {{ display: block; font-size: 13.5px; }}
  .trow span {{ display: block; font-size: 12px; color: var(--text-2); margin-top: 2px; }}
  .switch {{
    width: 44px; height: 25px; border-radius: 999px; border: 0;
    background: rgba(255,255,255,0.16); position: relative; cursor: pointer; flex-shrink: 0;
    transition: background 180ms var(--ease);
  }}
  .switch::after {{
    content: ""; position: absolute; top: 3px; left: 3px; width: 19px; height: 19px;
    border-radius: 50%; background: #fff; transition: transform 180ms var(--ease);
  }}
  .switch.on {{ background: var(--accent); }}
  .switch.on::after {{ transform: translateX(19px); }}
  .foot {{ display: flex; align-items: center; justify-content: space-between; padding-top: 10px; border-top: 1px solid var(--border); }}
  .btn {{
    height: 42px; padding: 0 20px; border-radius: 13px; border: 1px solid var(--border);
    background: var(--card); color: var(--text); font-size: 13.2px; font-weight: 600;
    display: inline-flex; align-items: center; justify-content: center; line-height: 1;
    cursor: pointer; transition: background 140ms var(--ease), transform 140ms var(--ease);
  }}
  .btn:hover {{ background: var(--hover); }}
  .btn:active {{ transform: scale(0.97); }}
  .btn-primary {{ background: var(--accent); border-color: transparent; color: var(--accent-text); }}
  .btn-primary:hover {{ filter: brightness(1.08); background: var(--accent); }}
  .skip {{ background: transparent; border: 0; color: var(--text-2); font-size: 12.6px; cursor: pointer; }}
  .skip:hover {{ color: #fff; }}
</style>
</head>
<body>
<div class="ambient"></div>
<div class="shell">
  <div class="panel">
    <div class="brand">
      <div class="orb" style="overflow:hidden;border:0;padding:0;box-shadow:0 6px 18px rgba(0,0,0,0.35);"><img src="/app-icon.png" alt="Sequoia" style="width:100%;height:100%;object-fit:cover;display:block;" /></div>
      <div>
        <h1>Welcome to Sequoia</h1>
        <div class="sub">Personalize your fast, distraction-free browser in seconds.</div>
      </div>
      <div class="dots"><div class="dot active" id="d0"></div><div class="dot" id="d1"></div><div class="dot" id="d2"></div></div>
    </div>

    <div class="step active" id="step-0">
      <div class="label">Choose Your Theme Color</div>
      <div class="swatches" id="swatches"></div>
      <div class="preview-box">
        <div>
          <strong style="font-size:14px;" id="theme-name">Obsidian</strong>
          <div style="font-size:12px;color:var(--text-2);margin-top:2px;">Tints the background, sidebar, menus, and accents everywhere live.</div>
        </div>
        <span class="preview-pill">Live Preview</span>
      </div>
    </div>

    <div class="step" id="step-1">
      <div class="label">Sidebar Position</div>
      <div class="seg">
        <button class="choice" data-side="left">Left Sidebar</button>
        <button class="choice" data-side="right">Right Sidebar</button>
      </div>
      <div class="label" style="margin-top:6px;">Default Search Engine</div>
      <div class="seg four">
        <button class="choice" data-eng="duckduckgo">DuckDuckGo</button>
        <button class="choice" data-eng="google">Google</button>
        <button class="choice" data-eng="brave">Brave</button>
        <button class="choice" data-eng="bing">Bing</button>
      </div>
      <div class="label" style="margin-top:6px;">New Tab Clock Format</div>
      <div class="seg">
        <button class="choice" data-c24="0">12-Hour (AM/PM)</button>
        <button class="choice" data-c24="1">24-Hour</button>
      </div>
    </div>

    <div class="step" id="step-2">
      <div class="label">Built-in Power-ups</div>
      <div class="trow"><div><strong>Sequoia Shield</strong><span>Blocks ads, trackers, popunders &amp; fishy redirects. DRM-safe.</span></div><button class="switch on" id="sw-ab"></button></div>
      <div class="trow"><div><strong>Sequoia Dark</strong><span>Smart color-preserving dark mode across websites &amp; maps.</span></div><button class="switch on" id="sw-dk"></button></div>
      <div class="trow"><div><strong>Volume Booster (up to 600%)</strong><span>Studio peak-limited boost for crystal clear louder audio.</span></div><button class="switch" id="sw-vb"></button></div>
    </div>

    <div class="foot">
      <button class="skip" id="skip-btn">Skip setup</button>
      <div style="display:flex;gap:10px;">
        <button class="btn" id="back-btn" style="display:none;">Back</button>
        <button class="btn btn-primary" id="next-btn">Continue</button>
      </div>
    </div>
  </div>
</div>
<script>
  const send = (p) => window.ipc.postMessage(JSON.stringify(p));
  let st = {state_json};
  let step = 0;
  const THEMES = [
    ['', '#0c0e13', 'Obsidian'],
    ['#2563eb', '#2563eb', 'Sapphire'],
    ['#10b981', '#10b981', 'Pine'],
    ['#8b5cf6', '#8b5cf6', 'Plum'],
    ['#f43f5e', '#f43f5e', 'Rose'],
    ['#f59e0b', '#f59e0b', 'Amber'],
    ['#06b6d4', '#06b6d4', 'Ocean'],
    ['#6366f1', '#6366f1', 'Indigo'],
  ];

  function applyTheme(hex) {{
    const root = document.documentElement.style;
    if (!hex || hex.length !== 7 || hex[0] !== '#') {{
      ['--bg','--surface','--card','--hover','--border','--accent','--accent-soft','--accent-border','--accent-text'].forEach(k => root.removeProperty(k));
      return;
    }}
    const n = parseInt(hex.slice(1), 16), r = ((n>>16)&255)/255, g = ((n>>8)&255)/255, b = (n&255)/255;
    const max = Math.max(r,g,b), min = Math.min(r,g,b), d = max-min, l = (max+min)/2;
    let h = 0, s = 0; if (d > 0.0001) {{ s = d/(1-Math.abs(2*l-1)); h = max===r ? ((g-b)/d+(g<b?6:0))*60 : max===g ? ((b-r)/d+2)*60 : ((r-g)/d+4)*60; }}
    const ts = Math.round(Math.max(18, Math.min(44, s*46))), bs = Math.round(Math.max(24, Math.min(68, s*65)));
    const lum = 0.2126*r + 0.7152*g + 0.0722*b;
    root.setProperty('--bg', `hsl(${{Math.round(h)}}, ${{ts}}%, 7%)`);
    root.setProperty('--surface', `hsl(${{Math.round(h)}}, ${{ts}}%, 11%)`);
    root.setProperty('--card', `hsl(${{Math.round(h)}}, ${{ts}}%, 14.5%)`);
    root.setProperty('--hover', `hsl(${{Math.round(h)}}, ${{ts}}%, 19%)`);
    root.setProperty('--border', `hsla(${{Math.round(h)}}, ${{bs}}%, 72%, 0.16)`);
    root.setProperty('--accent', hex);
    root.setProperty('--accent-soft', `rgba(${{(n>>16)&255}},${{(n>>8)&255}},${{n&255}},0.22)`);
    root.setProperty('--accent-border', `rgba(${{(n>>16)&255}},${{(n>>8)&255}},${{n&255}},0.65)`);
    root.setProperty('--accent-text', lum > 0.62 ? '#0c0e13' : '#ffffff');
  }}

  function render() {{
    applyTheme(st.theme_color || '');
    const sw = document.getElementById('swatches');
    sw.innerHTML = THEMES.map(([v, bg, name]) => `<button class="swatch ${{(st.theme_color || '').toLowerCase() === v.toLowerCase() ? 'active' : ''}}" data-v="${{v}}" title="${{name}}" style="background:${{bg}};"></button>`).join('') + `<input type="color" class="color-pick" id="pick" value="${{st.theme_color || '#2563eb'}}" title="Custom color" />`;
    const match = THEMES.find(t => t[0].toLowerCase() === (st.theme_color || '').toLowerCase());
    document.getElementById('theme-name').textContent = match ? match[2] : (st.theme_color || 'Custom').toUpperCase();
    sw.querySelectorAll('.swatch').forEach(b => b.addEventListener('click', () => {{ st.theme_color = b.dataset.v; send({{ type: 'set_theme_color', color: st.theme_color }}); render(); }}));
    sw.querySelector('#pick').addEventListener('input', (e) => {{ st.theme_color = e.target.value; send({{ type: 'set_theme_color', color: st.theme_color }}); applyTheme(st.theme_color); document.getElementById('theme-name').textContent = st.theme_color.toUpperCase(); }});

    document.querySelectorAll('[data-side]').forEach(b => b.classList.toggle('active', (st.sidebar_side || 'left') === b.dataset.side));
    document.querySelectorAll('[data-eng]').forEach(b => b.classList.toggle('active', (st.search_engine || 'duckduckgo') === b.dataset.eng));
    document.querySelectorAll('[data-c24]').forEach(b => b.classList.toggle('active', Boolean(st.clock_24h) === (b.dataset.c24 === '1')));
    document.getElementById('sw-ab').classList.toggle('on', st.adblock_enabled !== false);
    document.getElementById('sw-dk').classList.toggle('on', st.dark_mode_sites !== false);
    document.getElementById('sw-vb').classList.toggle('on', !!st.volume_boost_enabled);

    for (let i = 0; i < 3; i++) {{
      document.getElementById('step-' + i).classList.toggle('active', i === step);
      document.getElementById('d' + i).classList.toggle('active', i === step);
    }}
    document.getElementById('back-btn').style.display = step > 0 ? 'inline-flex' : 'none';
    document.getElementById('next-btn').textContent = step === 2 ? 'Start Browsing' : 'Continue';
  }}

  document.querySelectorAll('[data-side]').forEach(b => b.addEventListener('click', () => {{ st.sidebar_side = b.dataset.side; send({{ type: 'set_sidebar_side', side: st.sidebar_side }}); render(); }}));
  document.querySelectorAll('[data-eng]').forEach(b => b.addEventListener('click', () => {{ st.search_engine = b.dataset.eng; send({{ type: 'set_search_engine', engine: st.search_engine }}); render(); }}));
  document.querySelectorAll('[data-c24]').forEach(b => b.addEventListener('click', () => {{ st.clock_24h = b.dataset.c24 === '1'; send({{ type: 'set_clock_24h', enabled: st.clock_24h }}); render(); }}));
  document.getElementById('sw-ab').addEventListener('click', () => {{ st.adblock_enabled = !(st.adblock_enabled !== false); send({{ type: 'set_adblock_enabled', enabled: st.adblock_enabled }}); render(); }});
  document.getElementById('sw-dk').addEventListener('click', () => {{ st.dark_mode_sites = !(st.dark_mode_sites !== false); send({{ type: 'set_dark_mode_sites', enabled: st.dark_mode_sites }}); render(); }});
  document.getElementById('sw-vb').addEventListener('click', () => {{ st.volume_boost_enabled = !st.volume_boost_enabled; send({{ type: 'set_volume_booster', enabled: st.volume_boost_enabled, boost: st.volume_boost_enabled ? 150 : 100, limiter: true }}); render(); }});
  document.getElementById('back-btn').addEventListener('click', () => {{ if (step > 0) {{ step--; render(); }} }});
  document.getElementById('next-btn').addEventListener('click', () => {{ if (step < 2) {{ step++; render(); }} else send({{ type: 'complete_onboarding' }}); }});
  document.getElementById('skip-btn').addEventListener('click', () => send({{ type: 'complete_onboarding' }}));
  render();
</script>
</body>
</html>
"####
    )
}

pub const CONTENT_INIT_SCRIPT: &str = r####"
(function() {
  if (window.__SEQUOIA_SHORTCUTS__) return;
  window.__SEQUOIA_SHORTCUTS__ = true;
  const send = (p) => { try { window.ipc && window.ipc.postMessage(JSON.stringify(p)); } catch (_) {} };
  window.__SQ_CHROME_INFO__ = window.__SQ_CHROME_INFO__ || { left: true, right: true, max: false };
  function edgeHit(e) {
    const info = window.__SQ_CHROME_INFO__ || { left: true, right: true, max: false };
    if (info.max) return null;
    const edge = 7;
    const nearW = info.left && e.clientX <= edge;
    const nearE = info.right && e.clientX >= window.innerWidth - edge;
    const nearN = e.clientY <= edge;
    const nearS = e.clientY >= window.innerHeight - edge;
    if (nearN && nearW) return ['NorthWest', 'nwse-resize'];
    if (nearN && nearE) return ['NorthEast', 'nesw-resize'];
    if (nearS && nearW) return ['SouthWest', 'nesw-resize'];
    if (nearS && nearE) return ['SouthEast', 'nwse-resize'];
    if (nearE) return ['East', 'ew-resize'];
    if (nearW) return ['West', 'ew-resize'];
    if (nearS) return ['South', 'ns-resize'];
    if (nearN) return ['North', 'ns-resize'];
    return null;
  }
  let lastEdgeCursor = '';
  window.addEventListener('mousemove', (e) => {
    const skip = e.target && e.target.closest && e.target.closest('input, textarea, select, [contenteditable="true"]');
    const hit = skip ? null : edgeHit(e);
    const next = hit ? hit[1] : '';
    if (next !== lastEdgeCursor) {
      lastEdgeCursor = next;
      if (document.documentElement) document.documentElement.style.cursor = next;
    }
  }, { passive: true });
  window.addEventListener('mousedown', (e) => {
    if (e.button !== 0 || (e.target && e.target.closest && e.target.closest('input, textarea, select, [contenteditable="true"]'))) return;
    const hit = edgeHit(e);
    if (hit) { send({ type: 'resize_window', dir: hit[0] }); }
  }, true);

  // Apply SF Pro font + Apple iOS Color Emoji everywhere without breaking website icon fonts!
  const injectSequoiaFonts = () => {
    try {
      if (document.getElementById('__sq_font_override__')) return;
      const st = document.createElement('style');
      st.id = '__sq_font_override__';
      st.textContent = `
        @font-face { font-family: "Sequoia Emoji"; src: local("Segoe UI Emoji"); size-adjust: 120%; }
        @font-face { font-family: "Apple Color Emoji"; src: local("Segoe UI Emoji"); size-adjust: 120%; }
        @font-face { font-family: "Noto Color Emoji"; src: local("Segoe UI Emoji"); size-adjust: 120%; }
        @font-face { font-family: "Twemoji Mozilla"; src: local("Segoe UI Emoji"); size-adjust: 120%; }
        @font-face { font-family: "EmojiOne Color"; src: local("Segoe UI Emoji"); size-adjust: 120%; }
        html, body {
          font-family: "SF Pro Text", "SF Pro Display", "SF Pro Rounded", "Sequoia Emoji", "Apple Color Emoji", "Segoe UI Emoji", -apple-system, BlinkMacSystemFont, system-ui, sans-serif;
        }
        code, pre, kbd, samp {
          font-family: "SF Mono", ui-monospace, Consolas, monospace;
        }
      `;
      (document.head || document.documentElement).appendChild(st);
    } catch (_) {}
  };
  injectSequoiaFonts();
  document.addEventListener('DOMContentLoaded', injectSequoiaFonts, { once: true });

  // Sleek matte-dark right-click Download Media menu (appears on <video>, <audio>, <img>, or media links!)
  const MEDIA_EXT_RE = /\.(mp4|mkv|webm|mov|m4v|avi|mp3|wav|flac|m4a|ogg|png|jpe?g|webp|gif|avif)(\?|$)/i;
  let sqCtxEl = null;
  const closeCtx = () => { if (sqCtxEl) { sqCtxEl.remove(); sqCtxEl = null; } };
  const showToast = (msg) => {
    const t = document.createElement('div');
    t.textContent = msg;
    Object.assign(t.style, {
      position: 'fixed', bottom: '22px', right: '22px', zIndex: '2147483647',
      padding: '10px 15px', borderRadius: '12px', background: '#14171f', color: '#f3f5fa',
      border: '1px solid rgba(255,255,255,0.16)', boxShadow: '0 10px 28px rgba(0,0,0,0.45)',
      fontFamily: '"SF Pro Display", "SF Pro Text", "Sequoia Emoji", "Segoe UI Emoji", system-ui, sans-serif', fontSize: '12.5px', fontWeight: '550',
      opacity: '0', transform: 'translateY(8px)', transition: 'all 180ms cubic-bezier(0.16, 1, 0.3, 1)',
    });
    (document.body || document.documentElement).appendChild(t);
    requestAnimationFrame(() => { t.style.opacity = '1'; t.style.transform = 'translateY(0)'; });
    setTimeout(() => { t.style.opacity = '0'; setTimeout(() => t.remove(), 220); }, 2400);
  };
  document.addEventListener('click', closeCtx, true);
  window.addEventListener('blur', closeCtx);
  window.addEventListener('scroll', closeCtx, true);
  // Carousel-accurate, highest-quality image resolver (pierces transparent overlays & picks best srcset/original!)
  const parseBestSrcset = (srcset) => {
    if (!srcset) return null;
    let bestUrl = null, bestScore = -1;
    for (const part of String(srcset).split(',')) {
      const seg = part.trim().split(/\s+/);
      const rawUrl = seg[0];
      if (!rawUrl || !/^https?:\/\//i.test(rawUrl)) continue;
      let score = 1;
      const desc = seg[1] || '';
      const wm = desc.match(/^(\d+)w$/i);
      const xm = desc.match(/^([\d.]+)x$/i);
      if (wm) score = Number(wm[1]);
      else if (xm) score = Number(xm[1]) * 1000;
      if (score > bestScore) { bestScore = score; bestUrl = rawUrl; }
    }
    return bestUrl;
  };
  const upgradeToHighRes = (rawUrl) => {
    try {
      const u = new URL(rawUrl, location.href);
      const h = u.hostname.toLowerCase();
      // X / Twitter original full resolution
      if (h === 'pbs.twimg.com' && u.pathname.startsWith('/media/')) {
        u.searchParams.set('name', 'orig');
        return u.toString();
      }
      // Pinterest original full resolution
      if (h === 'i.pinimg.com' && /\/(236x|474x|564x|736x)\//i.test(u.pathname)) {
        return rawUrl.replace(/\/(236x|474x|564x|736x)\//i, '/originals/');
      }
      // Wikimedia thumbnail -> original
      if (h.includes('wikimedia.org') && u.pathname.includes('/thumb/')) {
        const parts = u.pathname.split('/');
        if (parts.length > 5) {
          parts.pop();
          const idx = parts.indexOf('thumb');
          if (idx >= 0) parts.splice(idx, 1);
          u.pathname = parts.join('/');
          return u.toString();
        }
      }
      // Shopify CDN size suffix -> original
      if (h.includes('shopify.com') && /_(small|medium|large|grande|\d+x\d*)\.(jpe?g|png|webp)/i.test(u.pathname)) {
        u.pathname = u.pathname.replace(/_(small|medium|large|grande|\d+x\d*)(\.(?:jpe?g|png|webp))/i, '$2');
        return u.toString();
      }
    } catch (_) {}
    return rawUrl;
  };
  const detectImageExt = (rawUrl) => {
    const s = String(rawUrl || '');
    const dm = s.match(/^data:image\/([a-z0-9+]+);/i);
    if (dm) {
      const m = dm[1].toLowerCase();
      return m === 'jpeg' ? 'jpg' : m;
    }
    try {
      const u = new URL(s, location.href);
      const qf = (u.searchParams.get('format') || u.searchParams.get('fm') || u.searchParams.get('ext') || '').toLowerCase();
      if (/^(jpe?g|png|webp|gif|avif)$/.test(qf)) return qf === 'jpeg' ? 'jpg' : qf;
      const pm = u.pathname.match(/\.(jpe?g|png|webp|gif|avif)$/i);
      if (pm) return pm[1].toLowerCase() === 'jpeg' ? 'jpg' : pm[1].toLowerCase();
    } catch (_) {}
    return '';
  };
  const pickImageUnderPoint = (x, y) => {
    const pointHits = (document.elementsFromPoint ? document.elementsFromPoint(x, y) : []);
    const isVisibleRect = (el) => {
      const r = el.getBoundingClientRect();
      if (r.width < 28 || r.height < 28) return false;
      if (x < r.left - 2 || x > r.right + 2 || y < r.top - 2 || y > r.bottom + 2) return false;
      const cs = getComputedStyle(el);
      return cs.display !== 'none' && cs.visibility !== 'hidden' && parseFloat(cs.opacity) > 0.05;
    };
    const resolveImgObj = (imgEl) => {
      let best = '';
      // Prefer <picture><source srcset> max-res candidate
      const pic = imgEl.closest ? imgEl.closest('picture') : null;
      if (pic) {
        for (const src of pic.querySelectorAll('source[srcset]')) {
          const cand = parseBestSrcset(src.getAttribute('srcset'));
          if (cand) best = cand;
        }
      }
      const fromSet = parseBestSrcset(imgEl.getAttribute('srcset'));
      if (fromSet) best = fromSet;
      for (const attr of ['data-original', 'data-full-src', 'data-highres', 'data-zoom-image', 'data-large-src', 'data-src']) {
        const val = imgEl.getAttribute(attr);
        if (val && /^https?:\/\//i.test(val) && !best) best = val;
      }
      const base = imgEl.currentSrc || imgEl.src || '';
      if (!best && base) best = base;
      if (!best || (!/^https?:\/\//i.test(best) && !/^data:image\//i.test(best))) return null;
      const upgraded = /^https?:\/\//i.test(best) ? upgradeToHighRes(best) : best;
      const fallback = (base && /^https?:\/\//i.test(base)) ? base : best;
      return { url: upgraded, fallback_url: upgraded !== fallback ? fallback : (best !== upgraded ? best : ''), ext: detectImageExt(best) || detectImageExt(base) };
    };

    // 1. Direct visible <img> under cursor (pierces carousel overlay buttons/links!)
    for (const el of pointHits) {
      if (el.tagName === 'IMG' && isVisibleRect(el)) {
        const found = resolveImgObj(el);
        if (found) return found;
      }
    }
    // 2. Child <img> inside a hovered carousel slide wrapper / <picture> / <a> whose rect contains (x, y)
    for (const el of pointHits) {
      if (!el.querySelectorAll) continue;
      if (el === document.body || el === document.documentElement) continue;
      const imgs = el.querySelectorAll('img');
      if (!imgs.length || imgs.length > 12) continue;
      let bestImg = null, bestArea = 0;
      for (const im of imgs) {
        if (isVisibleRect(im)) {
          const r = im.getBoundingClientRect();
          const area = r.width * r.height;
          if (area > bestArea) { bestArea = area; bestImg = im; }
        }
      }
      if (bestImg) {
        const found = resolveImgObj(bestImg);
        if (found) return found;
      }
    }
    // 3. CSS background-image carousel slide under cursor
    for (const el of pointHits) {
      if (el === document.body || el === document.documentElement) continue;
      if (!isVisibleRect(el)) continue;
      const bg = getComputedStyle(el).backgroundImage || '';
      const m = bg.match(/url\(['"]?(https?:\/\/[^'")]+)['"]?\)/i);
      if (m && m[1]) {
        const up = upgradeToHighRes(m[1]);
        return { url: up, fallback_url: up !== m[1] ? m[1] : '', ext: detectImageExt(m[1]) };
      }
    }
    return null;
  };

  // Carousel-accurate video detector (pierces transparent overlays, buttons, controls & poster images!)
  const pickVideoUnderPoint = (x, y) => {
    const pointHits = (document.elementsFromPoint ? document.elementsFromPoint(x, y) : []);
    const isHitRect = (el) => {
      const r = el.getBoundingClientRect();
      if (r.width < 32 || r.height < 32) return false;
      if (x < r.left - 4 || x > r.right + 4 || y < r.top - 4 || y > r.bottom + 4) return false;
      const cs = getComputedStyle(el);
      return cs.display !== 'none' && cs.visibility !== 'hidden';
    };
    // 1. Direct <video> under cursor
    for (const el of pointHits) {
      if (el.tagName === 'VIDEO' && isHitRect(el)) return el;
    }
    // 2. <video> inside the hovered carousel slide wrapper / article / link / player container
    for (const el of pointHits) {
      if (!el.querySelectorAll) continue;
      if (el === document.body || el === document.documentElement) continue;
      const vids = el.querySelectorAll('video');
      if (!vids.length || vids.length > 6) continue;
      for (const v of vids) {
        if (isHitRect(v)) return v;
      }
    }
    return null;
  };
  const closestPostPermalink = (el, fallbackUrl) => {
    try {
      const scope = el && el.closest ? el.closest('article, [role="dialog"], [data-testid="tweet"], shreddit-post') : null;
      if (scope) {
        const a = scope.querySelector('a[href*="/reel/"], a[href*="/reels/"], a[href*="/p/"], a[href*="/status/"], a[href*="/video/"], a[href*="/comments/"]');
        if (a && a.href && /^https?:\/\//i.test(a.href)) return a.href;
      }
    } catch (_) {}
    return fallbackUrl;
  };

  window.addEventListener('contextmenu', (e) => {
    closeCtx();
    // Never show custom download menu on Home Page / New Tab / Sequoia internal pages!
    if (location.hostname === 'rustbrowser.localhost' || location.protocol === 'rustbrowser:' || location.href.startsWith('http://rustbrowser.localhost')) return;
    const target = e.target;
    if (!target || !target.closest) return;
    const items = [];
    const vid = pickVideoUnderPoint(e.clientX, e.clientY) || target.closest('video');
    const aud = target.closest('audio');
    const lnk = target.closest('a[href]');
    const pageUrl = location.href;
    const imgInfo = (!vid && !aud) ? pickImageUnderPoint(e.clientX, e.clientY) : null;

    if (vid || (pageUrl && /(youtube\.com\/watch|youtube\.com\/shorts|tiktok\.com|instagram\.com\/reel|vimeo\.com|x\.com\/.*\/status|reddit\.com\/r\/)/i.test(pageUrl) && !imgInfo && !target.closest('input, textarea, a'))) {
      const postUrl = closestPostPermalink(vid || target, pageUrl);
      const rawVidSrc = vid ? (vid.currentSrc || vid.src || '') : '';
      const src = (rawVidSrc && /^https?:\/\//i.test(rawVidSrc)) ? rawVidSrc : postUrl;
      items.push(['Download Video', () => { send({ type: 'download_media', url: src, referer: pageUrl, mode: 'video' }); showToast('Downloading video in highest quality...'); }]);
      items.push(['Download Audio', () => { send({ type: 'download_media', url: postUrl, referer: pageUrl, mode: 'audio' }); showToast('Downloading audio (MP3)...'); }]);
    } else if (aud) {
      const src = (aud.currentSrc || aud.src || pageUrl);
      items.push(['Download Audio', () => { send({ type: 'download_media', url: src, referer: pageUrl, mode: src.startsWith('blob:') ? 'audio' : 'direct' }); showToast('Downloading audio...'); }]);
    } else if (imgInfo) {
      const extUpper = imgInfo.ext ? imgInfo.ext.toUpperCase() : '';
      const sendImg = (wantExt, labelText) => {
        send({ type: 'download_media', url: imgInfo.url, fallback_url: imgInfo.fallback_url || '', referer: pageUrl, desired_ext: wantExt || '', mode: 'direct' });
        showToast('Downloading ' + labelText + ' (high quality)...');
      };
      if (extUpper === 'JPG' || extUpper === 'JPEG') {
        items.push(['Download Image (JPG)', () => sendImg('jpg', 'JPG image')]);
      } else if (extUpper === 'PNG') {
        items.push(['Download Image (PNG)', () => sendImg('png', 'PNG image')]);
      } else if (extUpper === 'GIF') {
        items.push(['Download Image (GIF)', () => sendImg('gif', 'GIF image')]);
      } else if (extUpper === 'WEBP') {
        items.push(['Download Image (WEBP)', () => sendImg('webp', 'WEBP image')]);
        items.push(['Download Image (PNG)', () => sendImg('png', 'PNG image')]);
      } else if (extUpper === 'AVIF') {
        items.push(['Download Image (AVIF)', () => sendImg('avif', 'AVIF image')]);
        items.push(['Download Image (PNG)', () => sendImg('png', 'PNG image')]);
      } else {
        items.push(['Download Image (JPG / PNG)', () => sendImg('', 'image')]);
      }
      if (/^https?:\/\//i.test(imgInfo.url)) {
        items.push(['Copy Image URL', () => { try { navigator.clipboard.writeText(imgInfo.url); showToast('High-res image URL copied'); } catch (_) {} }]);
      }
    } else if (lnk && MEDIA_EXT_RE.test(lnk.href || '')) {
      items.push(['Download File', () => { send({ type: 'download_media', url: lnk.href, referer: pageUrl, mode: 'direct' }); showToast('Downloading file...'); }]);
    }
    if (!items.length) return;
    e.preventDefault();
    const menu = document.createElement('div');
    Object.assign(menu.style, {
      position: 'fixed', left: Math.min(e.clientX, window.innerWidth - 220) + 'px', top: Math.min(e.clientY, window.innerHeight - 140) + 'px',
      zIndex: '2147483647', minWidth: '205px', padding: '6px', borderRadius: '13px',
      background: '#14171f', border: '1px solid rgba(255,255,255,0.16)', boxShadow: '0 14px 36px rgba(0,0,0,0.5)',
      fontFamily: '"SF Pro Display", "SF Pro Text", "Sequoia Emoji", "Segoe UI Emoji", system-ui, sans-serif', fontSize: '12.4px', color: '#f3f5fa',
    });
    for (const [label, fn] of items) {
      const btn = document.createElement('div');
      btn.textContent = label;
      Object.assign(btn.style, { padding: '8px 11px', borderRadius: '8px', cursor: 'pointer', fontWeight: '500' });
      btn.addEventListener('mouseenter', () => { btn.style.background = '#232938'; });
      btn.addEventListener('mouseleave', () => { btn.style.background = 'transparent'; });
      btn.addEventListener('mousedown', (ev) => { ev.preventDefault(); ev.stopPropagation(); closeCtx(); fn(); });
      menu.appendChild(btn);
    }
    (document.body || document.documentElement).appendChild(menu);
    sqCtxEl = menu;
  }, true);
  // Native overlay handles the fullscreen top-center Exit button so it floats above YouTube, Netflix, DRM & iframe players.
  window.__SQ_SET_FS__ = () => {};

  window.addEventListener('keydown', (e) => {
    const mod = e.ctrlKey || e.metaKey;
    const key = (e.key || '').toLowerCase();
    if (mod && key === 't') { e.preventDefault(); send({ type: 'new_tab' }); }
    else if (mod && key === 'w') { e.preventDefault(); send({ type: 'close_active_tab' }); }
    else if (mod && key === 'l') { e.preventDefault(); send({ type: 'focus_address' }); }
    else if (mod && e.key === '\\') { e.preventDefault(); send({ type: 'toggle_sidebar' }); }
    else if ((mod && key === 'r') || e.key === 'F5') { e.preventDefault(); send({ type: 'reload' }); }
    else if (mod && key === 'd') { e.preventDefault(); send({ type: 'toggle_bookmark' }); }
    else if (mod && key === 'b') { e.preventDefault(); send({ type: 'toggle_panel', panel: 'bookmarks' }); }
    else if (mod && key === 'h') { e.preventDefault(); send({ type: 'toggle_panel', panel: 'history' }); }
    else if (mod && key === 'j') { e.preventDefault(); send({ type: 'toggle_panel', panel: 'downloads' }); }
    else if (mod && e.shiftKey && key === 'a') { e.preventDefault(); send({ type: 'toggle_panel', panel: 'adblock' }); }
    else if (mod && e.key === 'Tab') { e.preventDefault(); send({ type: 'cycle_tab', forward: !e.shiftKey }); }
    else if (mod && e.key >= '1' && e.key <= '9') { e.preventDefault(); send({ type: 'switch_tab_index', index: Number(e.key) - 1 }); }
    else if (e.altKey && e.key === 'ArrowLeft') { e.preventDefault(); send({ type: 'go_back' }); }
    else if (e.altKey && e.key === 'ArrowRight') { e.preventDefault(); send({ type: 'go_forward' }); }
    else if (e.key === 'Escape') { send({ type: 'close_panel' }); }
  }, true);
})();
"####;
