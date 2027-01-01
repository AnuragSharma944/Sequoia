/*
 * Sequoia Volume Booster — Studio-Quality Distortion-Free Audio Booster
 * Works identically as:
 *   1) Built-in script inside Sequoia Browser (Rust / WebView2)
 *   2) Standalone Manifest V3 extension in Chrome, Edge, Brave, Arc, Vivaldi, etc.
 *
 * Signal Chain:
 *   <video>/<audio> -> MediaElementSource -> GainNode (1.0x - 6.0x, smooth ramp)
 *                   -> Soft-Knee DynamicsCompressorNode (transparent peak limiter)
 *                   -> Headroom Trim -> AudioContext.destination
 *
 * DRM Safety:
 *   - Automatically skips EME/DRM-protected streams (mediaKeys) so Netflix/Udemy/Spotify never break.
 */
(function () {
  if (window.__SEQUOIA_VOLUME_ENGINE__) return;
  window.__SEQUOIA_VOLUME_ENGINE__ = true;

  const DEFAULT_CFG = {
    enabled: false,
    boost: 100, // 100..600 (%)
    limiter: true,
  };

  let cfg = Object.assign({}, DEFAULT_CFG, window.__SEQUOIA_VOLUME_CONFIG__ || {});
  let ctx = null;
  let masterGain = null;
  let limiterNode = null;
  let trimNode = null;
  let connected = new WeakSet();
  let observer = null;
  let scanTimer = 0;

  function ensureContext() {
    if (ctx) return ctx;
    const AudioCtx = window.AudioContext || window.webkitAudioContext;
    if (!AudioCtx) return null;
    try {
      ctx = new AudioCtx({ latencyHint: "playback" });
      masterGain = ctx.createGain();
      limiterNode = ctx.createDynamicsCompressor();
      trimNode = ctx.createGain();

      // Transparent studio peak limiter: untouched below -2 dB, catches peaks smoothly above!
      limiterNode.threshold.value = -2.0;
      limiterNode.knee.value = 8.0;
      limiterNode.ratio.value = 18.0;
      limiterNode.attack.value = 0.002;
      limiterNode.release.value = 0.09;

      masterGain.gain.value = 1.0;
      trimNode.gain.value = 1.0;

      masterGain.connect(limiterNode);
      limiterNode.connect(trimNode);
      trimNode.connect(ctx.destination);
      return ctx;
    } catch (_) {
      return null;
    }
  }

  function applyGainParams() {
    if (!ctx || !masterGain || !limiterNode || !trimNode) return;
    const t = ctx.currentTime;
    const pct = Math.max(100, Math.min(600, Number(cfg.boost) || 100));
    const active = !!cfg.enabled && pct > 100;
    const targetGain = active ? pct / 100 : 1.0;
    const targetTrim = active ? 0.94 : 1.0;

    // Smooth click-free exponential ramping (no pops while sliding!)
    masterGain.gain.cancelScheduledValues(t);
    masterGain.gain.setTargetAtTime(targetGain, t, 0.022);
    trimNode.gain.cancelScheduledValues(t);
    trimNode.gain.setTargetAtTime(targetTrim, t, 0.022);

    if (active && cfg.limiter) {
      limiterNode.threshold.setTargetAtTime(-2.0, t, 0.02);
      limiterNode.ratio.setTargetAtTime(18.0, t, 0.02);
      limiterNode.knee.setTargetAtTime(8.0, t, 0.02);
    } else {
      // Bypass limiter transparently when disabled or boost == 100%
      limiterNode.threshold.setTargetAtTime(0.0, t, 0.02);
      limiterNode.ratio.setTargetAtTime(1.0, t, 0.02);
    }

    if (ctx.state === "suspended" && active) {
      ctx.resume().catch(() => {});
    }
  }

  function attachMedia(el) {
    if (!el || connected.has(el)) return;
    if (!cfg.enabled || (Number(cfg.boost) || 100) <= 100) return;

    // Never touch DRM/EME-protected media (Netflix, Udemy, Prime Video, Spotify)
    if (el.mediaKeys || el.getAttribute("data-drm") === "true") return;
    const host = (location.hostname || "").toLowerCase();
    if (
      host.includes("netflix.com") ||
      host.includes("primevideo.com") ||
      host.includes("hotstar.com") ||
      host.includes("disneyplus.com")
    ) {
      return;
    }

    const c = ensureContext();
    if (!c || !masterGain) return;
    try {
      const src = c.createMediaElementSource(el);
      src.connect(masterGain);
      connected.add(el);
      el.addEventListener(
        "play",
        () => {
          if (c.state === "suspended") c.resume().catch(() => {});
        },
        { passive: true }
      );
    } catch (_) {
      // Cross-origin CORS-locked or already-connected media — skip silently without muting!
    }
  }

  function scanMedia() {
    if (!cfg.enabled || (Number(cfg.boost) || 100) <= 100) return;
    const list = document.querySelectorAll("video, audio");
    for (let i = 0; i < list.length; i++) {
      attachMedia(list[i]);
    }
  }

  function startWatching() {
    if (observer || !document.documentElement) return;
    observer = new MutationObserver((mutations) => {
      if (!cfg.enabled || (Number(cfg.boost) || 100) <= 100) return;
      for (const m of mutations) {
        for (const n of m.addedNodes) {
          if (n.nodeType !== 1) continue;
          if (n.tagName === "VIDEO" || n.tagName === "AUDIO") attachMedia(n);
          else if (n.querySelectorAll) {
            n.querySelectorAll("video, audio").forEach(attachMedia);
          }
        }
      }
    });
    observer.observe(document.documentElement, { childList: true, subtree: true });
    if (!scanTimer) scanTimer = setInterval(scanMedia, 1500);
  }

  function onUserGesture() {
    if (ctx && ctx.state === "suspended" && cfg.enabled && (Number(cfg.boost) || 100) > 100) {
      ctx.resume().catch(() => {});
    }
  }

  function applyNow() {
    const pct = Math.max(100, Math.min(600, Number(cfg.boost) || 100));
    if (cfg.enabled && pct > 100) {
      scanMedia();
      startWatching();
    }
    applyGainParams();
  }

  window.__SEQUOIA_VOLUME_APPLY__ = (nextCfg) => {
    cfg = Object.assign({}, DEFAULT_CFG, nextCfg || {});
    applyNow();
  };

  window.addEventListener("pointerdown", onUserGesture, { passive: true, capture: true });
  window.addEventListener("keydown", onUserGesture, { passive: true, capture: true });

  function boot() {
    if (typeof chrome !== "undefined" && chrome.storage && chrome.storage.local && !window.__SEQUOIA_VOLUME_BUILTIN__) {
      chrome.storage.local.get(DEFAULT_CFG, (saved) => {
        cfg = Object.assign({}, DEFAULT_CFG, saved || {});
        applyNow();
      });
      if (chrome.storage.onChanged) {
        chrome.storage.onChanged.addListener(() => {
          chrome.storage.local.get(DEFAULT_CFG, (saved) => {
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
    document.addEventListener("DOMContentLoaded", boot, { once: true });
  } else {
    boot();
  }
})();
