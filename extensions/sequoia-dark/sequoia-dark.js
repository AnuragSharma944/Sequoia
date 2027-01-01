/*
 * Sequoia Dark — Smart Color-Preserving Dark Mode Engine
 * Works identically as:
 *   1) Built-in script inside Sequoia Browser (Rust / WebView2)
 *   2) Standalone Manifest V3 extension in Chrome, Edge, Brave, Arc, Vivaldi, etc.
 *
 * Strategy:
 *   - Skips internal pages, media/DRM players, and sites that are already dark.
 *   - Only remaps LOW-SATURATION (neutral) light backgrounds -> matte dark surfaces.
 *   - Only remaps LOW-SATURATION (neutral) dark text -> crisp soft light text.
 *   - Leaves brand/accent colors, buttons, syntax highlighting, <img>, <video>, <svg>, <canvas> untouched!
 */
(function () {
  if (window.__SEQUOIA_DARK_ENGINE__) return;
  window.__SEQUOIA_DARK_ENGINE__ = true;

  const SKIP_HOSTS = [
    "rustbrowser.localhost",
    "youtube.com",
    "netflix.com",
    "primevideo.com",
    "hotstar.com",
    "open.spotify.com",
    "discord.com",
  ];

  const MAP_CANVAS_HOSTS = [
    "maps.google.",
    "google.com/maps",
    "openstreetmap.org",
    "bing.com/maps",
    "here.com",
    "waze.com",
    "mapquest.com",
    "excalidraw.com",
    "tldraw.com",
    "app.diagrams.net",
  ];

  // Neutral dark palette (harmonizes with Sequoia matte-dark UI)
  const PALETTE = [
    [15, 18, 25],   // page root (#0f1219)
    [21, 24, 33],   // primary surface (#151821)
    [28, 32, 43],   // elevated card (#1c202b)
    [35, 40, 54],   // input / hover (#232836)
  ];

  const STYLE_ID = "__sequoia_dark_base_css__";
  const DYN_STYLE_ID = "__sequoia_dark_dyn_css__";
  const ATTR_BG = "data-sq-bg";
  const ATTR_FG = "data-sq-fg";
  const ATTR_CV = "data-sq-dark-canvas";
  let processed = new WeakSet();
  let processedSheets = new WeakSet();
  let dynRules = [];
  let dynFlushTimer = 0;
  let observer = null;
  let rafId = 0;
  let rescanTimer = 0;
  let pendingNodes = new Set();
  let active = false;

  const DEFAULT_CFG = {
    enabled: true,
    disabledHosts: [],
    brightness: 100,
    contrast: 100,
  };

  let cfg = Object.assign({}, DEFAULT_CFG, window.__SEQUOIA_DARK_CONFIG__ || {});

  function hostName() {
    return (location.hostname || "").toLowerCase().replace(/^www\./, "");
  }

  function isSkippedHost(h) {
    if (!h) return true;
    for (const s of SKIP_HOSTS) {
      if (h === s || h.endsWith("." + s)) return true;
    }
    return false;
  }

  function isDisabledForHost(h) {
    if (!Array.isArray(cfg.disabledHosts)) return false;
    return cfg.disabledHosts.some((d) => {
      const clean = String(d || "").toLowerCase().replace(/^www\./, "").trim();
      return clean && (h === clean || h.endsWith("." + clean));
    });
  }

  function parseRgba(str) {
    if (!str || str === "transparent") return null;
    const m = str.match(/rgba?\(\s*([\d.]+)[,\s]+([\d.]+)[,\s]+([\d.]+)(?:[,\s\/]+([\d.]+))?\s*\)/i);
    if (!m) return null;
    return {
      r: Number(m[1]),
      g: Number(m[2]),
      b: Number(m[3]),
      a: m[4] === undefined ? 1 : Number(m[4]),
    };
  }

  // Returns perceived luminance 0..1 and HSL saturation 0..1
  function colorStats(c) {
    const r = c.r / 255;
    const g = c.g / 255;
    const b = c.b / 255;
    const max = Math.max(r, g, b);
    const min = Math.min(r, g, b);
    const l = (max + min) * 0.5;
    const d = max - min;
    let s = 0;
    if (d > 0.001) {
      s = d / (1 - Math.abs(2 * l - 1));
    }
    // sRGB perceived luminance (better than simple lightness for blues/yellows)
    const lum = 0.2126 * r + 0.7152 * g + 0.0722 * b;
    return { lum, l, s, max, min };
  }

  function scaleTone(rgb, factor) {
    const c = (cfg.contrast || 100) / 100;
    const b = (cfg.brightness || 100) / 100;
    const clamp = (v) => Math.max(0, Math.min(255, Math.round(v)));
    return [
      clamp(((rgb[0] - 128) * c + 128) * b * factor),
      clamp(((rgb[1] - 128) * c + 128) * b * factor),
      clamp(((rgb[2] - 128) * c + 128) * b * factor),
    ];
  }

  function parseAnyColor(str) {
    if (!str || str === "transparent" || str === "inherit" || str === "initial" || str === "unset" || str === "currentcolor") return null;
    const rgba = parseRgba(str);
    if (rgba) return rgba;
    const s = str.trim().toLowerCase();
    if (s === "white") return { r: 255, g: 255, b: 255, a: 1 };
    if (s === "black") return { r: 0, g: 0, b: 0, a: 1 };
    if (s.startsWith("#")) {
      const hex = s.slice(1);
      if (hex.length === 3 || hex.length === 4) {
        return {
          r: parseInt(hex[0] + hex[0], 16),
          g: parseInt(hex[1] + hex[1], 16),
          b: parseInt(hex[2] + hex[2], 16),
          a: hex.length === 4 ? parseInt(hex[3] + hex[3], 16) / 255 : 1,
        };
      }
      if (hex.length === 6 || hex.length === 8) {
        return {
          r: parseInt(hex.slice(0, 2), 16),
          g: parseInt(hex.slice(2, 4), 16),
          b: parseInt(hex.slice(4, 6), 16),
          a: hex.length === 8 ? parseInt(hex.slice(6, 8), 16) / 255 : 1,
        };
      }
    }
    return null;
  }

  function darkBgFor(c, isRoot) {
    const st = colorStats(c);
    // Preserve saturated brand/colored backgrounds (buttons, banners, badges, alerts)!
    if (st.s > 0.25 || c.a < 0.08) return null;
    // Remap light & pale neutral grays (catches Google Maps #fff, #f8f9fa, #f1f3f4, #e8eaed, #dadce0)
    if (st.lum < 0.60) return null;

    let tier = 0;
    if (isRoot) tier = 0;
    else if (st.lum > 0.94) tier = 1;
    else if (st.lum > 0.85) tier = 2;
    else tier = 3;

    // Tiny subtle tint retention so cool/warm grays still feel faithful to the original design
    const base = scaleTone(PALETTE[tier], 1.0);
    const tint = 0.04;
    const r = Math.min(255, Math.max(0, Math.round(base[0] * (1 - tint) + (c.r * 0.18) * tint)));
    const g = Math.min(255, Math.max(0, Math.round(base[1] * (1 - tint) + (c.g * 0.18) * tint)));
    const b = Math.min(255, Math.max(0, Math.round(base[2] * (1 - tint) + (c.b * 0.18) * tint)));
    return c.a < 0.99 ? `rgba(${r}, ${g}, ${b}, ${Math.max(0.86, c.a).toFixed(2)})` : `rgb(${r}, ${g}, ${b})`;
  }

  function darkTextFor(c) {
    const st = colorStats(c);
    // Preserve colored links, syntax colors, status colors!
    if (st.s > 0.24 || c.a < 0.1) return null;
    // Only brighten dark neutral text (black, charcoal, dark gray)
    if (st.lum > 0.48) return null;

    const b = (cfg.brightness || 100) / 100;
    // Map very dark black text -> crisp #e4e8f2; softer gray text -> #b4bdd0
    const target = st.lum < 0.18 ? [228, 232, 242] : st.lum < 0.34 ? [198, 206, 222] : [168, 178, 198];
    const clamp = (v) => Math.max(120, Math.min(248, Math.round(v)));
    const r = clamp(target[0] * (0.65 + 0.35 * b));
    const g = clamp(target[1] * (0.65 + 0.35 * b));
    const bl = clamp(target[2] * (0.65 + 0.35 * b));
    return c.a < 0.99 ? `rgba(${r}, ${g}, ${bl}, ${c.a.toFixed(2)})` : `rgb(${r}, ${g}, ${bl})`;
  }

  function darkBorderColor(c) {
    const st = colorStats(c);
    if (st.s > 0.20 || c.a < 0.05) return null;
    if (st.lum > 0.72) return "rgba(255, 255, 255, 0.12)";
    if (st.lum < 0.35 && c.a > 0.2) return "rgba(255, 255, 255, 0.14)";
    return null;
  }

  function pageLooksAlreadyDark() {
    // Check explicit dark mode markers used by major sites (YouTube, GitHub, Reddit, etc.)
    const html = document.documentElement;
    if (!html) return false;
    const cs = getComputedStyle(html);
    if (cs.colorScheme && cs.colorScheme.includes("dark") && !cs.colorScheme.includes("light")) {
      // Double-check body background isn't white anyway
      const bodyBg = document.body ? parseRgba(getComputedStyle(document.body).backgroundColor) : null;
      if (!bodyBg || bodyBg.a < 0.2 || colorStats(bodyBg).lum < 0.38) return true;
    }
    const htmlBg = parseRgba(cs.backgroundColor);
    if (htmlBg && htmlBg.a > 0.5 && colorStats(htmlBg).lum < 0.32) return true;
    if (document.body) {
      const bBg = parseRgba(getComputedStyle(document.body).backgroundColor);
      if (bBg && bBg.a > 0.5 && colorStats(bBg).lum < 0.32) return true;
    }
    return false;
  }

  function injectBaseStyles() {
    if (document.getElementById(STYLE_ID) || !document.head) return;
    const style = document.createElement("style");
    style.id = STYLE_ID;
    style.textContent = `
      html[data-sequoia-dark="on"] {
        color-scheme: dark !important;
        background-color: #0f1219 !important;
      }
      html[data-sequoia-dark="on"] body {
        background-color: #0f1219;
        color: #e4e8f2;
      }
      /* Keep media, photos, videos, and logos 100% pure — only smartly darken light map/diagram canvases! */
      html[data-sequoia-dark="on"] img:not([data-sq-dark-tile="1"]),
      html[data-sequoia-dark="on"] video,
      html[data-sequoia-dark="on"] picture,
      html[data-sequoia-dark="on"] svg image {
        filter: none !important;
      }
      /* Cool charcoal-slate Dark Reader-grade transform for bright map canvases (no brownish mud!) */
      html[data-sequoia-dark="on"] canvas[${ATTR_CV}="1"],
      html[data-sequoia-dark="on"] img[data-sq-dark-tile="1"],
      html[data-sequoia-dark="on"] .leaflet-tile-pane,
      html[data-sequoia-dark="on"] .gm-style .gm-style-mtc + div img {
        filter: invert(0.93) hue-rotate(180deg) saturate(0.34) brightness(0.94) contrast(1.12) !important;
      }
      /* Google Maps light chrome: left rail, search box, white buttons & panels */
      html[data-sequoia-dark="on"][data-sq-map="1"] #omnibox-container,
      html[data-sequoia-dark="on"][data-sq-map="1"] #omnibox,
      html[data-sequoia-dark="on"][data-sq-map="1"] #searchbox,
      html[data-sequoia-dark="on"][data-sq-map="1"] .searchbox,
      html[data-sequoia-dark="on"][data-sq-map="1"] .pzfvzf,
      html[data-sequoia-dark="on"][data-sq-map="1"] .ZKCDEc,
      html[data-sequoia-dark="on"][data-sq-map="1"] .nhb85d,
      html[data-sequoia-dark="on"][data-sq-map="1"] form.NhWQq,
      html[data-sequoia-dark="on"][data-sq-map="1"] .UL4V4d,
      html[data-sequoia-dark="on"][data-sq-map="1"] .tactile-searchbox-input,
      html[data-sequoia-dark="on"][data-sq-map="1"] .gsst_a,
      html[data-sequoia-dark="on"][data-sq-map="1"] .searchbox-hamburger-container,
      html[data-sequoia-dark="on"][data-sq-map="1"] .searchbox-directions-container,
      html[data-sequoia-dark="on"][data-sq-map="1"] .searchbox-searchbutton-container,
      html[data-sequoia-dark="on"][data-sq-map="1"] .widget-pane,
      html[data-sequoia-dark="on"][data-sq-map="1"] .bJzME,
      html[data-sequoia-dark="on"][data-sq-map="1"] .wR3cXd,
      html[data-sequoia-dark="on"][data-sq-map="1"] .lXJj5c,
      html[data-sequoia-dark="on"][data-sq-map="1"] .hYBOP,
      html[data-sequoia-dark="on"][data-sq-map="1"] .S9kvJb,
      html[data-sequoia-dark="on"][data-sq-map="1"] .k7jAl,
      html[data-sequoia-dark="on"][data-sq-map="1"] .e07Vkf,
      html[data-sequoia-dark="on"][data-sq-map="1"] .id-content-container,
      html[data-sequoia-dark="on"][data-sq-map="1"] [data-sq-map-rail="1"],
      html[data-sequoia-dark="on"][data-sq-map="1"] ul[role="list"],
      html[data-sequoia-dark="on"][data-sq-map="1"] div[role="navigation"] {
        background: #151821 !important;
        background-color: #151821 !important;
        color: #e6eaf2 !important;
        border-color: rgba(255, 255, 255, 0.08) !important;
      }
      html[data-sequoia-dark="on"][data-sq-map="1"] [data-sq-map-rail="1"] button,
      html[data-sequoia-dark="on"][data-sq-map="1"] [data-sq-map-rail="1"] li,
      html[data-sequoia-dark="on"][data-sq-map="1"] [data-sq-map-rail="1"] div {
        background-color: transparent !important;
        color: #cfd6e4 !important;
      }
      html[data-sequoia-dark="on"][data-sq-map="1"] [data-sq-map-rail="1"] button:hover {
        background-color: rgba(255, 255, 255, 0.08) !important;
        color: #ffffff !important;
      }
      html[data-sequoia-dark="on"][data-sq-map="1"] [data-sq-map-rail="1"] svg,
      html[data-sequoia-dark="on"][data-sq-map="1"] [data-sq-map-rail="1"] span {
        color: #cfd6e4 !important;
        fill: #cfd6e4 !important;
      }
      html[data-sequoia-dark="on"][data-sq-map="1"] #searchboxinput,
      html[data-sequoia-dark="on"][data-sq-map="1"] input[name="q"] {
        background: transparent !important;
        background-color: transparent !important;
        color: #f3f5fa !important;
        caret-color: #fff !important;
      }
      html[data-sequoia-dark="on"][data-sq-map="1"] #searchboxinput::placeholder {
        color: #8c95ab !important;
      }
      html[data-sequoia-dark="on"][data-sq-map="1"] .searchbox button,
      html[data-sequoia-dark="on"][data-sq-map="1"] div[role="navigation"] button,
      html[data-sequoia-dark="on"][data-sq-map="1"] .app-vertical-widget-holder button {
        color: #c8d0df !important;
        background-color: transparent !important;
      }
      html[data-sequoia-dark="on"][data-sq-map="1"] div[role="navigation"] span,
      html[data-sequoia-dark="on"][data-sq-map="1"] div[role="navigation"] div {
        color: #c8d0df !important;
      }
      html[data-sequoia-dark="on"][data-sq-map="1"] div[role="navigation"] svg,
      html[data-sequoia-dark="on"][data-sq-map="1"] #searchbox svg {
        fill: #c8d0df !important;
        color: #c8d0df !important;
      }
      html[data-sequoia-dark="on"][data-sq-map="1"] .m6QErb,
      html[data-sequoia-dark="on"][data-sq-map="1"] .section-layout {
        background-color: #151821 !important;
        color: #e6eaf2 !important;
      }
      /* Form fields stay readable without shifting accent buttons */
      html[data-sequoia-dark="on"] input:not([type="checkbox"]):not([type="radio"]):not([type="range"]):not([type="color"]):not([type="submit"]):not([type="button"]),
      html[data-sequoia-dark="on"] textarea,
      html[data-sequoia-dark="on"] select {
        background-color: #181c26;
        color: #eef1f7;
        border-color: rgba(255, 255, 255, 0.14);
      }
      html[data-sequoia-dark="on"] ::placeholder {
        color: #8c95ab;
      }
      html[data-sequoia-dark="on"] hr {
        border-color: rgba(255, 255, 255, 0.10);
      }
      html[data-sequoia-dark="on"] ::selection {
        background: rgba(16, 185, 129, 0.36);
        color: #fff;
      }
      html[data-sequoia-dark="on"] ::-webkit-scrollbar {
        width: 10px; height: 10px;
      }
      html[data-sequoia-dark="on"] ::-webkit-scrollbar-track {
        background: #0c0e13;
      }
      html[data-sequoia-dark="on"] ::-webkit-scrollbar-thumb {
        background: rgba(255, 255, 255, 0.18);
        border-radius: 99px;
      }
    `;
    document.head.appendChild(style);
  }

  function isMapLikePage() {
    const href = (location.href || "").toLowerCase();
    for (const pat of MAP_CANVAS_HOSTS) {
      if (href.includes(pat)) return true;
    }
    return false;
  }

  function canvasLooksLight(cv) {
    try {
      const w = cv.width, h = cv.height;
      if (w < 64 || h < 64) return false;
      const sample = document.createElement("canvas");
      sample.width = 16; sample.height = 16;
      const sctx = sample.getContext("2d", { willReadFrequently: true });
      if (!sctx) return false;
      sctx.drawImage(cv, 0, 0, 16, 16);
      const data = sctx.getImageData(0, 0, 16, 16).data;
      let sumLum = 0, counted = 0;
      for (let i = 0; i < data.length; i += 4) {
        const a = data[i + 3];
        if (a < 180) continue;
        const r = data[i] / 255, g = data[i + 1] / 255, b = data[i + 2] / 255;
        sumLum += 0.2126 * r + 0.7152 * g + 0.0722 * b;
        counted++;
      }
      if (counted < 24) return false;
      return (sumLum / counted) > 0.62;
    } catch (_) {
      return false;
    }
  }

  function scanCanvasesAndTiles() {
    if (!active) return;
    const isMap = isMapLikePage();
    if (document.documentElement) {
      if (isMap) document.documentElement.dataset.sqMap = "1";
      else delete document.documentElement.dataset.sqMap;
    }
    const isSatellite = isMap && /data=.*!3m1!1e3|t=k|satellite/i.test(location.href || "");

    const canvases = document.querySelectorAll("canvas");
    for (const cv of canvases) {
      const rect = cv.getBoundingClientRect();
      if (rect.width < 200 || rect.height < 140) continue;
      if (isMap && !isSatellite) {
        cv.setAttribute(ATTR_CV, "1");
      } else if (!isMap && canvasLooksLight(cv)) {
        // Smartly darken bright whiteboards, PDF canvases, chart/diagram canvases!
        cv.setAttribute(ATTR_CV, "1");
      } else if (isSatellite) {
        cv.removeAttribute(ATTR_CV);
      }
    }

    if (isMap && !isSatellite) {
      document.querySelectorAll("img").forEach((img) => {
        const src = (img.src || "").toLowerCase();
        if (
          src.includes("tile.openstreetmap") ||
          src.includes("/maps/vt/") ||
          src.includes("api.mapbox.com/styles") ||
          src.includes("tiles.stadiamaps") ||
          src.includes("cartocdn.com")
        ) {
          img.setAttribute("data-sq-dark-tile", "1");
        }
      });
      // Semantic left-rail detection (zero dependence on Google Maps obfuscated class names!)
      document.querySelectorAll("button, a, div, ul, nav, aside").forEach((el) => {
        const r = el.getBoundingClientRect();
        if (r.left <= 6 && r.width >= 36 && r.width <= 96 && r.height >= window.innerHeight * 0.45) {
          el.setAttribute("data-sq-map-rail", "1");
          el.style.setProperty("background-color", "#151821", "important");
          return;
        }
        if (el.tagName === "BUTTON") {
          const txt = ((el.innerText || el.getAttribute("aria-label") || "")).trim();
          if (r.left <= 18 && r.width <= 110 && /^(Saved|Recents|Get app|Contribute|Menu)$/i.test(txt)) {
            let p = el.parentElement;
            for (let depth = 0; depth < 3 && p && p !== document.body; depth++) {
              const pr = p.getBoundingClientRect();
              if (pr.left <= 8 && pr.width >= 40 && pr.width <= 104 && pr.height >= 260) {
                p.setAttribute("data-sq-map-rail", "1");
                p.style.setProperty("background-color", "#151821", "important");
                break;
              }
              p = p.parentElement;
            }
          }
        }
      });
    }
    rewriteStylesheets();
  }

  // Dark Reader-style CSS stylesheet rewriter: catches ::before/::after, :hover, obfuscated classes & dynamic panels!
  function walkCssRules(rules, out) {
    if (!rules) return;
    for (let i = 0; i < rules.length; i++) {
      const rule = rules[i];
      if (!rule) continue;
      if (rule.cssRules) {
        if (rule.constructor && rule.constructor.name === "CSSMediaRule") {
          const inner = [];
          walkCssRules(rule.cssRules, inner);
          if (inner.length) out.push(`@media ${rule.conditionText} { ${inner.join("\n")} }`);
        } else {
          walkCssRules(rule.cssRules, out);
        }
        continue;
      }
      if (!rule.selectorText || !rule.style) continue;
      const sel = rule.selectorText;
      if (sel.includes("data-sequoia-dark") || sel.includes("::selection")) continue;

      const decls = [];
      const bgVal = rule.style.backgroundColor;
      if (bgVal) {
        const c = parseAnyColor(bgVal);
        if (c) {
          const next = darkBgFor(c, /^(html|body)$/i.test(sel.trim()));
          if (next) decls.push(`background-color: ${next} !important`);
        }
      }
      const bgImg = rule.style.backgroundImage;
      if (bgImg && /gradient\(/i.test(bgImg) && /(#fff|white|rgb\(\s*2[3-5]\d|rgba\(\s*2[3-5]\d)/i.test(bgImg)) {
        decls.push(`background-image: none !important; background-color: #151821 !important`);
      }
      const fgVal = rule.style.color;
      if (fgVal) {
        const c = parseAnyColor(fgVal);
        if (c) {
          const next = darkTextFor(c);
          if (next) decls.push(`color: ${next} !important`);
        }
      }
      const bcVal = rule.style.borderColor || rule.style.borderTopColor || rule.style.borderRightColor;
      if (bcVal) {
        const c = parseAnyColor(bcVal);
        if (c) {
          const next = darkBorderColor(c);
          if (next) decls.push(`border-color: ${next} !important`);
        }
      }
      if (decls.length) {
        const prefixed = sel
          .split(",")
          .map((s) => s.trim())
          .filter(Boolean)
          .map((s) => `html[data-sequoia-dark="on"] ${s}`)
          .join(", ");
        if (prefixed) out.push(`${prefixed} { ${decls.join("; ")}; }`);
      }
    }
  }

  function flushDynStyle() {
    dynFlushTimer = 0;
    if (!active || !document.head || !dynRules.length) return;
    let st = document.getElementById(DYN_STYLE_ID);
    if (!st) {
      st = document.createElement("style");
      st.id = DYN_STYLE_ID;
      document.head.appendChild(st);
    }
    st.textContent = dynRules.join("\n");
  }

  function rewriteStylesheets() {
    if (!active) return;
    let added = false;
    const sheets = document.styleSheets;
    for (let i = 0; i < sheets.length; i++) {
      const sheet = sheets[i];
      if (!sheet || processedSheets.has(sheet)) continue;
      if (sheet.ownerNode && (sheet.ownerNode.id === STYLE_ID || sheet.ownerNode.id === DYN_STYLE_ID)) {
        processedSheets.add(sheet);
        continue;
      }
      let rules = null;
      try { rules = sheet.cssRules; } catch (_) { processedSheets.add(sheet); continue; }
      processedSheets.add(sheet);
      const chunk = [];
      walkCssRules(rules, chunk);
      if (chunk.length) {
        for (const line of chunk) dynRules.push(line);
        added = true;
      }
    }
    if (added && !dynFlushTimer) {
      dynFlushTimer = setTimeout(flushDynStyle, 30);
    }
  }

  function processElement(el) {
    if (!active || !el || el.nodeType !== 1) return;
    const tag = el.tagName;
    if (tag === "CANVAS") {
      scanCanvasesAndTiles();
      return;
    }
    if (tag === "IMG" || tag === "VIDEO" || tag === "AUDIO" || tag === "SVG" || tag === "PATH" || tag === "SCRIPT" || tag === "STYLE" || tag === "LINK" || tag === "META" || tag === "NOSCRIPT") {
      return;
    }
    if (processed.has(el)) return;
    processed.add(el);

    const cs = getComputedStyle(el);
    const isRoot = tag === "HTML" || tag === "BODY";

    // Remap neutral light backgrounds only
    const bg = parseRgba(cs.backgroundColor);
    if (bg) {
      const nextBg = darkBgFor(bg, isRoot);
      if (nextBg) {
        el.dataset.sqOrigBg = el.style.backgroundColor || "";
        el.style.setProperty("background-color", nextBg, "important");
        el.setAttribute(ATTR_BG, "1");
      }
    }

    // Remap neutral dark text only
    const fg = parseRgba(cs.color);
    if (fg) {
      const nextFg = darkTextFor(fg);
      if (nextFg) {
        el.dataset.sqOrigFg = el.style.color || "";
        el.style.setProperty("color", nextFg, "important");
        el.setAttribute(ATTR_FG, "1");
      }
    }

    // Soften harsh light/dark neutral borders
    if (parseFloat(cs.borderTopWidth) > 0 || parseFloat(cs.borderBottomWidth) > 0 || parseFloat(cs.borderLeftWidth) > 0 || parseFloat(cs.borderRightWidth) > 0) {
      const bc = parseRgba(cs.borderTopColor || cs.borderBottomColor || cs.borderLeftColor);
      if (bc) {
        const nextBc = darkBorderColor(bc);
        if (nextBc) {
          el.dataset.sqOrigBc = el.style.borderColor || "";
          el.style.setProperty("border-color", nextBc, "important");
          el.setAttribute("data-sq-bc", "1");
        }
      }
    }
  }

  function flushPending() {
    rafId = 0;
    if (!active) { pendingNodes.clear(); return; }
    let count = 0;
    for (const el of pendingNodes) {
      pendingNodes.delete(el);
      processElement(el);
      if (++count > 300) {
        // Yield smoothly so scrolling & typing never stutter!
        rafId = requestAnimationFrame(flushPending);
        return;
      }
    }
  }

  function queueSubtree(root) {
    if (!active || !root || root.nodeType !== 1) return;
    pendingNodes.add(root);
    const list = root.querySelectorAll ? root.querySelectorAll("*") : [];
    for (let i = 0; i < list.length; i++) {
      pendingNodes.add(list[i]);
    }
    if (!rafId) rafId = requestAnimationFrame(flushPending);
  }

  function startObserver() {
    if (observer || !document.documentElement) return;
    observer = new MutationObserver((mutations) => {
      if (!active) return;
      let sawCanvas = false;
      for (const m of mutations) {
        if (m.type === "attributes" && m.target && m.target.nodeType === 1) {
          processed.delete(m.target);
          pendingNodes.add(m.target);
          continue;
        }
        for (const n of m.addedNodes) {
          if (n.nodeType === 1) {
            if (n.tagName === "CANVAS") sawCanvas = true;
            queueSubtree(n);
          }
        }
      }
      if (sawCanvas) scanCanvasesAndTiles();
      if (!rafId && pendingNodes.size) rafId = requestAnimationFrame(flushPending);
    });
    observer.observe(document.documentElement, {
      childList: true,
      subtree: true,
      attributes: true,
      attributeFilter: ["style", "class", "aria-selected", "hidden"],
    });
    // Periodic gentle canvas check for SPA map/satellite toggles (lightweight!)
    if (!rescanTimer) {
      rescanTimer = setInterval(scanCanvasesAndTiles, 1200);
    }
  }

  function clearChanges() {
    active = false;
    processed = new WeakSet();
    processedSheets = new WeakSet();
    dynRules = [];
    if (dynFlushTimer) { clearTimeout(dynFlushTimer); dynFlushTimer = 0; }
    if (rafId) { cancelAnimationFrame(rafId); rafId = 0; }
    if (rescanTimer) { clearInterval(rescanTimer); rescanTimer = 0; }
    pendingNodes.clear();
    if (observer) { observer.disconnect(); observer = null; }
    const s = document.getElementById(STYLE_ID);
    if (s) s.remove();
    const ds = document.getElementById(DYN_STYLE_ID);
    if (ds) ds.remove();
    if (document.documentElement) {
      delete document.documentElement.dataset.sequoiaDark;
      delete document.documentElement.dataset.sqMap;
    }

    document.querySelectorAll(`[${ATTR_CV}]`).forEach((el) => el.removeAttribute(ATTR_CV));
    document.querySelectorAll("[data-sq-dark-tile]").forEach((el) => el.removeAttribute("data-sq-dark-tile"));
    document.querySelectorAll("[data-sq-map-rail]").forEach((el) => el.removeAttribute("data-sq-map-rail"));

    document.querySelectorAll(`[${ATTR_BG}]`).forEach((el) => {
      el.style.backgroundColor = el.dataset.sqOrigBg || "";
      delete el.dataset.sqOrigBg;
      el.removeAttribute(ATTR_BG);
    });
    document.querySelectorAll(`[${ATTR_FG}]`).forEach((el) => {
      el.style.color = el.dataset.sqOrigFg || "";
      delete el.dataset.sqOrigFg;
      el.removeAttribute(ATTR_FG);
    });
    document.querySelectorAll("[data-sq-bc]").forEach((el) => {
      el.style.borderColor = el.dataset.sqOrigBc || "";
      delete el.dataset.sqOrigBc;
      el.removeAttribute("data-sq-bc");
    });
  }

  function applyNow() {
    const h = hostName();
    if (!cfg.enabled || isSkippedHost(h) || isDisabledForHost(h)) {
      clearChanges();
      return;
    }
    if (!document.body) return;

    // Respect sites that are already natively dark (never skip map/diagram sites)!
    if (!isMapLikePage() && pageLooksAlreadyDark() && !active) {
      return;
    }

    active = true;
    document.documentElement.dataset.sequoiaDark = "on";
    if (isMapLikePage()) document.documentElement.dataset.sqMap = "1";
    injectBaseStyles();
    queueSubtree(document.documentElement);
    scanCanvasesAndTiles();
    setTimeout(scanCanvasesAndTiles, 350);
    setTimeout(scanCanvasesAndTiles, 1100);
    startObserver();
  }

  window.__SEQUOIA_DARK_APPLY__ = (nextCfg) => {
    const prevKey = `${cfg.brightness}:${cfg.contrast}`;
    cfg = Object.assign({}, DEFAULT_CFG, nextCfg || {});
    const nextKey = `${cfg.brightness}:${cfg.contrast}`;
    if (prevKey !== nextKey && active) {
      clearChanges();
    }
    applyNow();
  };

  function boot() {
    // If running inside Chrome/Edge/Brave as a standalone MV3 extension, load settings from chrome.storage.local
    if (typeof chrome !== "undefined" && chrome.storage && chrome.storage.local && !window.__SEQUOIA_DARK_BUILTIN__) {
      chrome.storage.local.get(DEFAULT_CFG, (saved) => {
        cfg = Object.assign({}, DEFAULT_CFG, saved || {});
        applyNow();
      });
      if (chrome.storage.onChanged) {
        chrome.storage.onChanged.addListener(() => {
          chrome.storage.local.get(DEFAULT_CFG, (saved) => {
            clearChanges();
            cfg = Object.assign({}, DEFAULT_CFG, saved || {});
            applyNow();
          });
        });
      }
      return;
    }
    applyNow();
  }

  if (document.readyState === "loading") {
    document.addEventListener("DOMContentLoaded", () => {
      // Short micro-delay lets site CSS settle so we detect already-dark pages accurately
      setTimeout(boot, 25);
    }, { once: true });
  } else {
    boot();
  }
})();
