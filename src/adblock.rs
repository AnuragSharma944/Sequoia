use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use std::thread;
use std::time::{Duration, SystemTime};
use url::Url;

const MAX_RECENT_LOGS: usize = 40;
const LIST_CACHE_MAX_AGE_SECS: u64 = 24 * 60 * 60;

/// Community filter lists (same sources powering Brave Shields / uBlock Origin / AdGuard).
const COMMUNITY_LIST_SOURCES: &[(&str, &str)] = &[
    (
        "peter_lowe.txt",
        "https://pgl.yoyo.org/adservers/serverlist.php?hostformat=plain&showintro=0&mimetype=plaintext",
    ),
    ("adaway.txt", "https://adaway.org/hosts.txt"),
    ("urlhaus.txt", "https://urlhaus.abuse.ch/downloads/hostfile/"),
    (
        "stevenblack.txt",
        "https://raw.githubusercontent.com/StevenBlack/hosts/master/hosts",
    ),
];

/// Domains required for DRM / streaming / SSO / password manager flows — never blocked or hijacked.
const DRM_SAFE_ALLOWLIST: &[&str] = &[
    // DRM / Streaming
    "widevine.com", "playready.microsoft.com", "netflix.com", "nflxvideo.net",
    "nflximg.net", "nflxext.com", "nflxso.net", "udemy.com", "udemycdn.com",
    "primevideo.com", "aiv-cdn.net", "aiv-delivery.net", "pv-cdn.net",
    "disneyplus.com", "bamgrid.com", "dssott.com", "hotstar.com", "hstar.com",
    "spotify.com", "scdn.co", "spotifycdn.com", "apple.com", "itunes.apple.com",
    "tv.apple.com", "max.com", "hbo.com", "hbomax.com", "hulu.com",
    "crunchyroll.com", "vrv.co", "twitch.tv", "jtvnw.net", "ttvnw.net",
    "vimeocdn.com", "cloudflarestream.com", "akamaized.net", "mux.com",
    "cloudfront.net", "bitmovin.com", "drmtoday.com", "license.pallycon.com",
    "lic.drmtoday.com", "entitlements.jwplayer.com",
    // SSO / Auth / Password Managers / Bot checks
    "accounts.google.com", "login.microsoftonline.com", "login.live.com",
    "appleid.apple.com", "auth0.com", "okta.com", "github.com",
    "proton.me", "account.proton.me", "pass.proton.me", "protonmail.com",
    "bitwarden.com", "vault.bitwarden.com", "identity.bitwarden.com", "bitwarden.eu",
    "challenges.cloudflare.com", "hcaptcha.com", "recaptcha.net",
];

/// Built-in EasyList / Brave Shields-style ad, popunder, malvertising & scam shortener domains.
const AD_BLOCKLIST: &[&str] = &[
    "doubleclick.net", "googlesyndication.com", "googleadservices.com",
    "adservice.google.com", "pagead2.googlesyndication.com", "tpc.googlesyndication.com",
    "partner.googleadservices.com", "admob.com", "ads.google.com", "adsense.google.com",
    "2mdn.net", "imasdk.googleapis.com", "adnxs.com", "adsrvr.org", "adform.net",
    "adroll.com", "adtech.de", "adtechus.com", "advertising.com", "adblade.com",
    "adbrite.com", "adbutler.com", "adcolony.com", "adfox.ru", "adgear.com",
    "adition.com", "adkernel.com", "admanmedia.com", "admixer.net", "adnium.com",
    "adpushup.com", "adriver.ru", "adscale.de", "adsymptotic.com", "adtrue.com",
    "adversal.com", "advolution.de", "adyoulike.com", "amazon-adsystem.com",
    "aax-us-east.amazon-adsystem.com", "media.net", "contextual.media.net",
    "criteo.com", "criteo.net", "pubmatic.com", "rubiconproject.com", "openx.net",
    "casalemedia.com", "indexww.com", "smartadserver.com", "triplelift.com",
    "sharethrough.com", "yieldmo.com", "spotxchange.com", "teads.tv", "sovrn.com",
    "lijit.com", "conversantmedia.com", "fastclick.net", "tribalfusion.com",
    "exponential.com", "bidswitch.net", "33across.com", "districtm.io", "gumgum.com",
    "kargo.com", "nativery.com", "nativo.com", "outbrain.com", "taboola.com",
    "undertone.com", "revcontent.com", "mgid.com", "zergnet.com", "contentabc.com",
    "popads.net", "popcash.net", "propellerads.com", "exoclick.com", "juicyads.com",
    "trafficjunky.net", "trafficstars.com", "clickadu.com", "hilltopads.net",
    "monetag.com", "adsterra.com", "bidvertiser.com", "infolinks.com", "buysellads.com",
    "carbonads.net", "servedbyadbutler.com", "serving-sys.com", "flashtalking.com",
    "moatads.com", "doubleverify.com", "adsafeprotected.com", "innovid.com",
    "springserve.com", "tremorhub.com", "fwmrm.net", "v.fwmrm.net", "aniview.com",
    "connatix.com", "primis.tech", "playwire.com", "ezoic.net", "ezojs.com",
    "mediavine.com", "raptive.com", "adthrive.com", "freestar.com", "snigelweb.com",
    "venatusmedia.com", "playbuzz.com", "ads.yahoo.com", "ad.yieldmanager.com",
    "ads.twitter.com", "static.ads-twitter.com", "ads.tiktok.com",
    "analytics.ads.linkedin.com", "ads.linkedin.com", "ads.pinterest.com",
    "ads.reddit.com", "events.redditmedia.com", "advertising.apple.com",
    "iadsdk.apple.com", "ads.unity3d.com", "unityads.unity3d.com", "applovin.com",
    "chartboost.com", "inmobi.com", "vungle.com", "ironsrc.com", "supersonicads.com",
    "fyber.com", "tapjoy.com", "mintegral.com", "pangle-ads.com",
    // Aggressive popunder / fishy redirect / scam / ad-shortener networks
    "highrevenuegate.com", "highperformanceformat.com", "profitablegatecpm.com",
    "profitabledisplaynetwork.com", "effectivegatecpm.com", "topcreativeformat.com",
    "revenuecpmgate.com", "adsco.re", "admaven.com", "go.admaven.com",
    "d3iz6lralvg779.cloudfront.net", "syndication.realsrv.com", "realsrv.com",
    "a.realsrv.com", "s.optnx.com", "optnx.com", "alwingulla.com", "glugunny.com",
    "pushame.com", "pushub.net", "evadav.com", "notix.io", "pushails.com",
    "richpush.co", "richads.com", "galaksion.com", "rollerads.com", "kadam.net",
    "adcash.com", "acscdn.com", "onclckmn.com", "popmyads.com", "bidmag.com",
    "clksite.com", "clkrev.com", "adf.ly", "shorte.st", "ouo.io", "ouo.press",
    "linkvertise.com", "loot-link.com", "lootdest.org", "work.ink", "cuty.io",
    "exe.io", "shrinkme.io", "fc.lc", "clk.sh", "bc.vc", "za.gl", "gplinks.co",
    "droplink.co", "rocklinks.net", "v2links.com", "tnshort.net", "sh.st",
    "gestyy.com", "festyy.com", "corneey.com", "destyy.com", "ay.gy",
    "onclickperformance.com", "onclickmax.com", "onclickalgo.com", "onclicksuper.com",
    "pemsrv.com", "syndication.exdynsrv.com", "go.oclasrv.com", "go.onclasrv.com",
    "oclasrv.com", "onclasrv.com", "go.nordvpn.net", "betway.com", "1xbet.com",
    "mostbet.com", "stake.com", "parimatch.com", "melbet.com", "22bet.com",
    "track.adtrue.com", "adx.adform.net", "trafficforce.com", "ero-advertising.com",
    "exosrv.com", "magsrv.com", "tsyndicate.com", "wpadmngr.com", "greatdexchange.com",
    "xml-v4.pushub.net", "clevernt.com", "popunder.net", "popads.media", "adskeeper.com",
    "adskeeper.co.uk", "traffichunt.com", "plugrush.com", "chaturbate.com",
    "bongacams.com", "stripchat.com", "camsoda.com", "jerkmate.com", "bongamodels.com",
    "xlirdr.com", "doppiocdn.com", "livejasmin.com", "cam4.com", "myfreecams.com",
    "bngpt.com", "bngdyn.com", "mnaspm.com", "tsyndicate.com", "adtng.com",
    "trafficfactory.biz", "t.facdn.com", "a.magsrv.com", "go.magsrv.com",
    "wayfarerorthodox.com", "newyorktimes.pw", "dolohen.com", "bvtpk.com",
    "s0.2mdn.net", "propu.sh", "pushwhy.com", "whouring.com", "izcle.com",
    "oackish.com", "grunoaph.net", "upgulpinon.com", "woapix.com", "toupia.com",
    "cointraffic.io", "coinzilla.com", "bitmedia.io", "a-ads.com",
    "ad-maven.com", "dcbbwymp1bhlf.cloudfront.net", "d19n9s6k5b4c1q.cloudfront.net",
    "yllix.com", "revenuehits.com", "clkmein.com", "adnetworkperformance.com",
    "superonclick.com", "mobpush.net", "megapu.sh", "datspush.com", "push.house",
];

/// Suspicious popup/redirect query & path patterns blocked like Brave Shields.
const SUSPICIOUS_REDIRECT_PATTERNS: &[&str] = &[
    "/popunder", "/pop_under", "popunder=", "pop_under=", "click_id=", "clickid=",
    "adurl=", "utm_source=pop", "utm_medium=pop", "/afu.php", "zoneid=", "zone_id=",
    "bnid=", "directlink=", "redirect?ad=", "redir?url=http", "r.php?url=http",
    "/redirect.php?", "/out.php?", "/go.php?", "/click.php?", "/jump.php?",
    "/pop.js", "/popunder.js", "/adserver/", "sub_id=", "subid=", "campid=",
    "offer_id=", "bannerid=", "aff_id=", "affiliate_id=", "btag=",
];

/// High-risk throwaway TLDs heavily abused for popunders, fake virus alerts & scam redirects.
/// Only enforced on CROSS-SITE redirects, unsolicited navigations, and `window.open` popups!
const FISHY_REDIRECT_TLDS: &[&str] = &[
    ".cfd", ".sbs", ".cyou", ".buzz", ".click", ".icu", ".rest", ".monster",
    ".hair", ".beauty", ".autos", ".boats", ".quest", ".bond", ".mom", ".skin",
    ".makeup", ".yachts", ".homes", ".motorcycles", ".lol", ".loan", ".win",
    ".bid", ".date", ".racing", ".review", ".gdn", ".trade", ".webcam", ".faith",
    ".party", ".cricket", ".science", ".accountant", ".men", ".kim", ".country",
    ".gq", ".tk", ".ml", ".cf", ".ga", ".xin", ".vip", ".cam", ".casa", ".surf",
    ".pw", ".uno", ".work", ".bar", ".top", ".xyz", ".shop", ".fun", ".online",
    ".site", ".website", ".space", ".club", ".live", ".host", ".press",
];

/// EasyPrivacy-style Tracker, Analytics & Session-Replay domains.
const PRIVACY_BLOCKLIST: &[&str] = &[
    "google-analytics.com", "ssl.google-analytics.com", "analytics.google.com",
    "googletagmanager.com", "googletagservices.com", "connect.facebook.net",
    "pixel.facebook.com", "analytics.twitter.com", "analytics.tiktok.com",
    "log.pinterest.com", "trk.pinterest.com", "sc-static.net", "scorecardresearch.com",
    "quantserve.com", "hotjar.com", "static.hotjar.com", "mixpanel.com",
    "api.mixpanel.com", "amplitude.com", "api.amplitude.com", "segment.io",
    "api.segment.io", "cdn.segment.com", "fullstory.com", "clarity.ms", "bat.bing.com",
    "analytics.yahoo.com", "chartbeat.com", "chartbeat.net", "omtrdc.net", "demdex.net",
    "everesttech.net", "bluekai.com", "krxd.net", "rlcdn.com", "agkn.com", "exelator.com",
    "eyeota.net", "lotame.com", "crwdcntrl.net", "branch.io", "app.link", "adjust.com",
    "appsflyer.com", "bugsnag.com", "newrelic.com", "bam.nr-data.net",
    "js-agent.newrelic.com", "mouseflow.com", "luckyorange.com", "inspectlet.com",
    "crazyegg.com", "optimizely.com", "cdn.optimizely.com", "heapanalytics.com",
    "kissmetrics.com", "onetrust.com", "cdn.cookielaw.org", "consent.cookiebot.com",
    "flurry.com", "sentry-cdn.com", "stats.wp.com", "pixel.wp.com", "tracking.epicgames.com",
    "telemetry.microsoft.com", "vortex.data.microsoft.com", "mc.yandex.ru", "log.byteoversea.com",
];

/// Brave Shields / uBlock-style anti-redirect, popup killer, click-trap destroyer,
/// cosmetic element hiding & YouTube Ad-Stripper (skips DRM & password manager apps!).
pub const UBLOCK_COSMETIC_SCRIPT: &str = r####"
(function() {
  if (window.__UBLOCK_SHIELD__) return;
  window.__UBLOCK_SHIELD__ = true;
  const host = (location.hostname || '').toLowerCase();

  // Toast helper (also invoked from Rust when NavigationStarting cancels a fishy redirect!)
  window.__SQ_TOAST__ = function(msg) {
    try {
      const id = '__sq_shield_toast__';
      let t = document.getElementById(id);
      if (!t) {
        t = document.createElement('div');
        t.id = id;
        Object.assign(t.style, {
          position: 'fixed', bottom: '22px', right: '22px', zIndex: '2147483647',
          padding: '10px 15px', borderRadius: '12px', background: '#14171f', color: '#f3f5fa',
          border: '1px solid rgba(52, 211, 153, 0.35)', boxShadow: '0 10px 28px rgba(0,0,0,0.48)',
          fontFamily: '"SF Pro Display", "SF Pro Text", "Sequoia Emoji", "Segoe UI Emoji", system-ui, sans-serif', fontSize: '12.4px', fontWeight: '550',
          opacity: '0', transform: 'translateY(8px)', transition: 'all 180ms cubic-bezier(0.16, 1, 0.3, 1)',
          pointerEvents: 'none', maxWidth: '340px', overflow: 'hidden', textOverflow: 'ellipsis', whiteSpace: 'nowrap',
        });
        (document.body || document.documentElement).appendChild(t);
      }
      t.textContent = msg;
      requestAnimationFrame(() => { t.style.opacity = '1'; t.style.transform = 'translateY(0)'; });
      clearTimeout(t.__sqTimer);
      t.__sqTimer = setTimeout(() => { t.style.opacity = '0'; t.style.transform = 'translateY(8px)'; }, 2600);
    } catch (_) {}
  };

  if (
    host.includes('rustbrowser.localhost') ||
    host.includes('netflix.com') ||
    host.includes('udemy.com') ||
    host.includes('primevideo.com') ||
    host.includes('hotstar.com') ||
    host.endsWith('proton.me') ||
    host.endsWith('bitwarden.com')
  ) return;

  const isYouTube = host.includes('youtube.com');
  const notifyBlock = (targetHost, kind) => {
    try { window.ipc && window.ipc.postMessage(JSON.stringify({ type: 'shield_blocked', host: String(targetHost || '') })); } catch (_) {}
    window.__SQ_TOAST__('Shield blocked ' + (kind || 'redirect') + (targetHost ? ': ' + targetHost : ''));
  };

  const baseDomain = (h) => {
    const parts = String(h || '').toLowerCase().replace(/\.$/, '').split('.').filter(Boolean);
    if (parts.length <= 2) return parts.join('.');
    return parts.slice(-2).join('.');
  };
  const pageBase = baseDomain(host);
  const parseUrl = (u) => {
    try { return new URL(String(u || ''), location.href); } catch (_) { return null; }
  };

  const FISHY_RE = /(doubleclick\.net|googlesyndication\.com|propellerads|adsterra|exoclick|popads|popcash|popunder|highrevenuegate|highperformanceformat|profitablegatecpm|topcreativeformat|effectivegatecpm|revenuecpmgate|admaven|adcash|onclck|onclickperformance|onclickmax|onclickalgo|trafficjunky|trafficstars|juicyads|mgid\.com|clickadu|hilltopads|monetag|evadav|notix\.io|propu\.sh|richpush|galaksion|rollerads|kadam\.net|linkvertise|loot-link|lootdest|work\.ink|ouo\.io|ouo\.press|adf\.ly|shorte\.st|cuty\.io|exe\.io|shrinkme|fc\.lc|clk\.sh|bc\.vc|gplinks|droplink|rocklinks|chaturbate|bongacams|stripchat|camsoda|livejasmin|jerkmate|1xbet|betway|mostbet|parimatch|melbet|stake\.com|realsrv|magsrv|exosrv|tsyndicate|adtng|oclasrv|onclasrv|zoneid=|zone_id=|popunder=|pop_under=|click_id=|clickid=|\/afu\.php|\/pop\.js|\/redirect\.php\?|\/out\.php\?|\/go\.php\?|\/click\.php\?|sub_id=|campid=|offer_id=|aff_id=|btag=)/i;
  const FISHY_TLD_RE = /\.(cfd|sbs|cyou|buzz|click|icu|rest|monster|hair|beauty|autos|boats|quest|bond|mom|skin|makeup|yachts|homes|motorcycles|lol|loan|win|bid|date|racing|review|gdn|trade|webcam|faith|party|cricket|science|accountant|men|kim|country|gq|tk|ml|cf|ga|xin|vip|cam|casa|surf|pw|uno|work|bar|top|xyz|shop|fun|online|site|website|space|club|live|host|press)$/i;
  const SAFE_SSO_RE = /(google\.com|microsoftonline\.com|live\.com|apple\.com|github\.com|gitlab\.com|auth0\.com|okta\.com|discord\.com|twitter\.com|x\.com|facebook\.com|instagram\.com|youtube\.com|reddit\.com|proton\.me|bitwarden\.com|cloudflare\.com|stripe\.com|paypal\.com|amazon\.com|amazon\.in)$/i;

  const isFishyUrl = (raw, allowSameSite = true) => {
    const s = String(raw || '').trim();
    if (!s) return false;
    if (/^(javascript:|data:text\/html)/i.test(s)) return false;
    const u = parseUrl(s);
    if (!u || (u.protocol !== 'http:' && u.protocol !== 'https:')) return false;
    const h = u.hostname.toLowerCase();
    if (allowSameSite && baseDomain(h) === pageBase) return false;
    if (SAFE_SSO_RE.test(h)) return false;
    if (FISHY_RE.test(s)) return true;
    if (FISHY_TLD_RE.test(h)) return true;
    if (/^\d{1,3}(\.\d{1,3}){3}$/.test(h)) return true;
    return false;
  };

  // Track genuine user interaction on visible links/buttons
  let lastTrustedClickAt = 0;
  let lastClickedHref = '';
  let lastClickedOnRealControl = false;
  const recordInteraction = (e) => {
    if (!e || !e.isTrusted) return;
    lastTrustedClickAt = Date.now();
    const el = e.target;
    const a = el && el.closest ? el.closest('a[href]') : null;
    const btn = el && el.closest ? el.closest('button, [role="button"], input[type="submit"], input[type="button"]') : null;
    lastClickedHref = a ? (a.href || '') : '';
    lastClickedOnRealControl = Boolean(a || btn);
    // Strict trap killer: block clicks on invisible full-screen overlays BEFORE ad scripts react!
    try {
      if (el && el.nodeType === 1) {
        const cs = getComputedStyle(el);
        const r = el.getBoundingClientRect();
        const covers = r.width >= window.innerWidth * 0.4 && r.height >= window.innerHeight * 0.4;
        const invisible = parseFloat(cs.opacity) < 0.08 || cs.backgroundColor === 'rgba(0, 0, 0, 0)' || cs.backgroundColor === 'transparent';
        const floating = (cs.position === 'fixed' || cs.position === 'absolute') && (parseFloat(cs.zIndex) >= 100);
        if (floating && covers && invisible && !el.querySelector('video, input, textarea, select') && !el.textContent.trim()) {
          e.preventDefault();
          e.stopImmediatePropagation();
          el.remove();
          notifyBlock('', 'click-trap');
          return;
        }
        if (a && a.target === '_blank' && isFishyUrl(a.href, true)) {
          e.preventDefault();
          e.stopImmediatePropagation();
          const u = parseUrl(a.href);
          notifyBlock(u ? u.hostname : '', 'redirect');
        }
      }
    } catch (_) {}
  };
  document.addEventListener('pointerdown', recordInteraction, true);
  document.addEventListener('mousedown', recordInteraction, true);
  document.addEventListener('click', recordInteraction, true);

  // STRICT window.open blocker (Brave Shields-style popunder killer!)
  if (typeof window.open === 'function') {
    const origOpen = window.open;
    window.open = function (url, name, specs) {
      const s = String(url || '').trim();
      const u = parseUrl(s);
      const targetHost = u ? u.hostname.toLowerCase() : '';
      const sameSite = u && baseDomain(targetHost) === pageBase;
      const recentClick = (Date.now() - lastTrustedClickAt) < 800;

      // Always block fishy URLs, fishy TLDs, and blank popunder traps
      if (!s || s === 'about:blank') {
        notifyBlock('about:blank', 'popup');
        return null;
      }
      if (isFishyUrl(s, true)) {
        notifyBlock(targetHost, 'popup');
        return null;
      }
      // Block unsolicited popups not fired inside a genuine user click
      if (!recentClick) {
        notifyBlock(targetHost, 'popup');
        return null;
      }
      // Block cross-origin popunders fired when clicking a video / blank background / non-control!
      if (!sameSite && !SAFE_SSO_RE.test(targetHost)) {
        const matchesClickedLink = lastClickedHref && (lastClickedHref === s || (u && lastClickedHref.includes(targetHost)));
        if (!lastClickedOnRealControl || !matchesClickedLink) {
          notifyBlock(targetHost, 'popunder');
          return null;
        }
      }
      return origOpen.apply(this, arguments);
    };
  }

  // Block synthetic <a target="_blank">.click() popunder bypasses
  try {
    const origAnchorClick = HTMLAnchorElement.prototype.click;
    HTMLAnchorElement.prototype.click = function () {
      const href = this.getAttribute('href') || this.href || '';
      const tgt = (this.getAttribute('target') || '').toLowerCase();
      if (href && isFishyUrl(href, true)) {
        const u = parseUrl(href);
        notifyBlock(u ? u.hostname : '', 'redirect');
        return;
      }
      if (tgt === '_blank' && href) {
        const u = parseUrl(href);
        const sameSite = u && baseDomain(u.hostname) === pageBase;
        const connected = this.isConnected;
        const recentClick = (Date.now() - lastTrustedClickAt) < 800;
        if (!sameSite && (!connected || !recentClick)) {
          notifyBlock(u ? u.hostname : '', 'popup');
          return;
        }
      }
      return origAnchorClick.apply(this, arguments);
    };
  } catch (_) {}

  // Strip <meta http-equiv="refresh"> pointing to cross-site fishy URLs
  const stripMetaRefresh = () => {
    try {
      document.querySelectorAll('meta[http-equiv="refresh" i]').forEach((m) => {
        const c = m.getAttribute('content') || '';
        const match = c.match(/url\s*=\s*['"]?([^'"]+)/i);
        if (match && isFishyUrl(match[1], true)) {
          const u = parseUrl(match[1]);
          m.remove();
          notifyBlock(u ? u.hostname : '', 'meta-redirect');
        }
      });
    } catch (_) {}
  };

  // Continuous invisible full-screen click-jacking overlay trap killer
  const stripClickTraps = () => {
    stripMetaRefresh();
    try {
      const els = document.querySelectorAll('a[target="_blank"], div[onclick], div[style*="z-index"], ins, iframe[src]');
      for (let i = 0; i < els.length && i < 120; i++) {
        const el = els[i];
        if (el.tagName === 'IFRAME' && isFishyUrl(el.src, true)) {
          el.remove();
          continue;
        }
        const cs = getComputedStyle(el);
        if ((cs.position === 'fixed' || cs.position === 'absolute') && parseFloat(cs.zIndex) >= 900) {
          const r = el.getBoundingClientRect();
          const large = r.width >= window.innerWidth * 0.45 && r.height >= window.innerHeight * 0.45;
          const transparent = parseFloat(cs.opacity) < 0.08 || cs.backgroundColor === 'rgba(0, 0, 0, 0)' || cs.backgroundColor === 'transparent';
          if (large && transparent) {
            if (el.tagName === 'A' && isFishyUrl(el.href || '', true)) { el.remove(); }
            else if (el.children.length === 0 && !el.textContent.trim()) { el.style.pointerEvents = 'none'; }
          }
        }
      }
    } catch (_) {}
  };
  document.addEventListener('DOMContentLoaded', stripClickTraps, { once: true });
  setTimeout(stripClickTraps, 900);
  setTimeout(stripClickTraps, 2400);
  let trapTimer = null;
  const startTrapObserver = () => {
    if (!document.documentElement) return;
    const obs = new MutationObserver(() => {
      if (trapTimer) return;
      trapTimer = setTimeout(() => { trapTimer = null; stripClickTraps(); }, 350);
    });
    obs.observe(document.documentElement, { childList: true, subtree: true });
  };
  if (document.documentElement) startTrapObserver();
  else document.addEventListener('DOMContentLoaded', startTrapObserver, { once: true });

  // YouTube pre-roll / mid-roll ad payload stripper (same core strategy as uBlock Origin scriptlets!)
  if (isYouTube) {
    const AD_KEYS = ['adPlacements', 'playerAds', 'adSlots', 'adBreakHeartbeatParams', 'adBreakParams'];
    const stripAds = (obj) => {
      if (!obj || typeof obj !== 'object') return obj;
      try {
        for (const k of AD_KEYS) {
          if (k in obj) {
            if (Array.isArray(obj[k])) obj[k] = [];
            else delete obj[k];
          }
        }
        if (obj.playerResponse && typeof obj.playerResponse === 'object') stripAds(obj.playerResponse);
        if (obj.response && typeof obj.response === 'object') stripAds(obj.response);
        if (obj.onResponseReceivedEndpoints && Array.isArray(obj.onResponseReceivedEndpoints)) {
          obj.onResponseReceivedEndpoints = obj.onResponseReceivedEndpoints.filter(ep => !ep || !ep.adSlotRenderer);
        }
      } catch (_) {}
      return obj;
    };

    try {
      let _ytInit = window.ytInitialPlayerResponse;
      if (_ytInit) stripAds(_ytInit);
      Object.defineProperty(window, 'ytInitialPlayerResponse', {
        configurable: true,
        get() { return _ytInit; },
        set(v) { _ytInit = stripAds(v); },
      });
    } catch (_) {}

    // Strip ad payloads from JSON.parse (catches SPA nav, inline scripts & XHR!)
    try {
      const origParse = JSON.parse;
      JSON.parse = function () {
        const parsed = origParse.apply(this, arguments);
        if (parsed && typeof parsed === 'object' && !Array.isArray(parsed)) {
          if ('adPlacements' in parsed || 'playerAds' in parsed || 'adSlots' in parsed || 'adBreakParams' in parsed || 'playerResponse' in parsed) {
            stripAds(parsed);
          }
        }
        return parsed;
      };
    } catch (_) {}

    // Strip ad payloads from Response.prototype.json()
    try {
      const origJson = Response.prototype.json;
      Response.prototype.json = async function () {
        const data = await origJson.apply(this, arguments);
        if (data && typeof data === 'object' && ('adPlacements' in data || 'playerAds' in data || 'adSlots' in data || 'adBreakParams' in data || 'playerResponse' in data)) {
          return stripAds(data);
        }
        return data;
      };
    } catch (_) {}

    // Abort YouTube ad XHRs before they reach the player
    try {
      const origXhrOpen = XMLHttpRequest.prototype.open;
      XMLHttpRequest.prototype.open = function (method, url) {
        const u = String(url || '');
        if (u && (/\/youtubei\/v1\/player\/ad_break/i.test(u) || /\/api\/stats\/ads/i.test(u) || /\/pagead\//i.test(u) || /\/get_midroll_info/i.test(u))) {
          this.__sqBlockAd = true;
        }
        return origXhrOpen.apply(this, arguments);
      };
      const origXhrSend = XMLHttpRequest.prototype.send;
      XMLHttpRequest.prototype.send = function () {
        if (this.__sqBlockAd) { try { this.abort(); } catch (_) {} return; }
        return origXhrSend.apply(this, arguments);
      };
    } catch (_) {}

    if (typeof window.fetch === 'function') {
      const origFetch = window.fetch;
      window.fetch = async function () {
        const arg0 = arguments[0];
        const url = typeof arg0 === 'string' ? arg0 : (arg0 && arg0.url) || '';
        if (url && (/\/youtubei\/v1\/player\/ad_break/i.test(url) || /\/api\/stats\/ads/i.test(url) || /\/pagead\//i.test(url))) {
          return new Response('{}', { status: 200, headers: { 'Content-Type': 'application/json' } });
        }
        const res = await origFetch.apply(this, arguments);
        if (url && url.includes('/youtubei/v1/player')) {
          try {
            const text = await res.clone().text();
            if (text && (text.includes('"adPlacements"') || text.includes('"playerAds"') || text.includes('"adSlots"'))) {
              const data = stripAds(JSON.parse(text));
              return new Response(JSON.stringify(data), {
                status: res.status,
                statusText: res.statusText,
                headers: res.headers,
              });
            }
          } catch (_) {}
        }
        return res;
      };
    }
  }

  const css = `
    .adsbygoogle, ins.adsbygoogle, [id^="google_ads_iframe"], [id^="div-gpt-ad"],
    .ad-container, .ad-banner, .ad-wrapper, .ad-slot, .ad-box, .sponsored-post,
    .taboola-widget, .OUTBRAIN, #taboola-below-article-thumbnails,
    ytd-ad-slot-renderer, ytd-in-feed-ad-layout-renderer, ytd-banner-promo-renderer,
    ytd-display-ad-renderer, ytd-promoted-sparkles-web-renderer, ytd-promoted-video-renderer,
    ytd-search-pyv-renderer, ytd-statement-banner-renderer, ytd-merch-shelf-renderer,
    ytd-rich-item-renderer:has(ytd-ad-slot-renderer),
    ytd-video-masthead-ad-v3-renderer, ytd-primetime-promo-renderer,
    #masthead-ad, #player-ads, .ytp-ad-overlay-container, .ytp-ad-text-overlay,
    .ytp-ad-action-interstitial, .ytp-ad-image-overlay, .ytp-ad-player-overlay-flyout-cta,
    ytd-companion-slot-renderer, ytd-engagement-panel-section-list-renderer[target-id="engagement-panel-ads"],
    ytd-enforcement-message-view-model, tp-yt-paper-dialog:has(ytd-enforcement-message-view-model)
    { display: none !important; visibility: hidden !important; height: 0 !important; min-height: 0 !important; }
  `;
  const inject = () => {
    if (!document.head) return;
    if (document.getElementById('__ublock_shield_css__')) return;
    const style = document.createElement('style');
    style.id = '__ublock_shield_css__';
    style.textContent = css;
    document.head.appendChild(style);
  };
  inject();
  document.addEventListener('DOMContentLoaded', inject);

  if (isYouTube) {
    let wasMuted = false;
    let handlingAd = false;
    const clickSkip = () => {
      const selectors = [
        '.ytp-skip-ad-button',
        '.ytp-ad-skip-button',
        '.ytp-ad-skip-button-modern',
        '.ytp-ad-skip-button-slot button',
        'button[id^="skip-button"]',
        'button[class*="skip-ad"]',
      ];
      for (const s of selectors) {
        const btn = document.querySelector(s);
        if (btn) {
          try {
            btn.click();
            btn.dispatchEvent(new MouseEvent('click', { bubbles: true, cancelable: true }));
          } catch (_) {}
        }
      }
    };
    const handleAds = () => {
      clickSkip();
      const player = document.querySelector('.html5-video-player');
      if (!player) return;
      const adShowing = player.classList.contains('ad-showing') || player.classList.contains('ad-interrupting');
      const video = player.querySelector('video');
      if (adShowing && video) {
        if (!handlingAd) {
          handlingAd = true;
          wasMuted = video.muted;
        }
        video.muted = true;
        if (isFinite(video.duration) && !isNaN(video.duration) && video.duration > 0) {
          try { video.currentTime = video.duration; } catch (_) {}
        } else {
          try { video.playbackRate = 16; } catch (_) {}
        }
        clickSkip();
      } else if (handlingAd && video) {
        handlingAd = false;
        video.muted = wasMuted;
        try { if (video.playbackRate > 2) video.playbackRate = 1; } catch (_) {}
      }
      const enforce = document.querySelector('ytd-enforcement-message-view-model');
      if (enforce) {
        const dialog = enforce.closest('tp-yt-paper-dialog');
        if (dialog) dialog.remove();
        document.querySelectorAll('tp-yt-iron-overlay-backdrop').forEach(b => b.remove());
        if (video && video.paused) { try { video.play(); } catch (_) {} }
      }
    };
    let observedPlayer = null;
    const attachPlayerObserver = () => {
      const player = document.querySelector('.html5-video-player');
      if (player && player !== observedPlayer) {
        observedPlayer = player;
        const obs = new MutationObserver(handleAds);
        obs.observe(player, { attributes: true, attributeFilter: ['class'] });
      }
    };
    setInterval(() => {
      attachPlayerObserver();
      handleAds();
    }, 100);
  }
})();
"####;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BlockedEntry {
    pub domain: String,
    pub tab_id: u64,
    pub timestamp: u64,
}

#[derive(Debug, Clone, Serialize)]
pub struct AdBlockSnapshot {
    pub enabled: bool,
    pub total_blocked: u64,
    pub active_tab_blocked: u64,
    pub builtin_count: usize,
    pub custom_domains: Vec<String>,
    pub allowlisted_domains: Vec<String>,
    pub recent_blocked: Vec<BlockedEntry>,
    pub current_host_allowlisted: bool,
}

struct AdBlockLists {
    ads: HashSet<String>,
    privacy: HashSet<String>,
    community: HashSet<String>,
    drm_safe: HashSet<String>,
    custom: HashSet<String>,
    allowlist: HashSet<String>,
    per_tab_blocked: HashMap<u64, u64>,
    tab_hosts: HashMap<u64, String>,
    recent: VecDeque<BlockedEntry>,
}

pub struct AdBlocker {
    enabled: AtomicBool,
    total_blocked: AtomicU64,
    lists: RwLock<AdBlockLists>,
}

impl AdBlocker {
    pub fn new(enabled: bool, custom_domains: &[String], allowlisted_domains: &[String]) -> Arc<Self> {
        let ads: HashSet<String> = AD_BLOCKLIST.iter().map(|d| d.to_ascii_lowercase()).collect();
        let privacy: HashSet<String> = PRIVACY_BLOCKLIST.iter().map(|d| d.to_ascii_lowercase()).collect();
        let drm_safe: HashSet<String> = DRM_SAFE_ALLOWLIST.iter().map(|d| d.to_ascii_lowercase()).collect();
        let custom: HashSet<String> = custom_domains.iter().filter_map(|d| normalize_domain(d)).collect();
        let allowlist: HashSet<String> = allowlisted_domains.iter().filter_map(|d| normalize_domain(d)).collect();

        Arc::new(Self {
            enabled: AtomicBool::new(enabled),
            total_blocked: AtomicU64::new(0),
            lists: RwLock::new(AdBlockLists {
                ads,
                privacy,
                community: HashSet::new(),
                drm_safe,
                custom,
                allowlist,
                per_tab_blocked: HashMap::new(),
                tab_hosts: HashMap::new(),
                recent: VecDeque::with_capacity(MAX_RECENT_LOGS),
            }),
        })
    }

    /// Loads cached community ad/malware/popup lists immediately and refreshes stale lists in background.
    pub fn start_community_lists(self: &Arc<Self>, app_data_dir: &Path) {
        let dir = app_data_dir.join("adblock_lists");
        let _ = std::fs::create_dir_all(&dir);
        let me = self.clone();
        thread::spawn(move || {
            // Step 1: load existing cache immediately
            let mut merged = HashSet::new();
            let mut stale = Vec::new();
            for (file, url) in COMMUNITY_LIST_SOURCES {
                let path = dir.join(file);
                if path.is_file() {
                    if let Ok(text) = std::fs::read_to_string(&path) {
                        parse_hosts_or_domains(&text, &mut merged);
                    }
                    let is_fresh = std::fs::metadata(&path)
                        .and_then(|m| m.modified())
                        .ok()
                        .and_then(|t| SystemTime::now().duration_since(t).ok())
                        .map(|d| d < Duration::from_secs(LIST_CACHE_MAX_AGE_SECS))
                        .unwrap_or(false);
                    if !is_fresh {
                        stale.push((path, *url));
                    }
                } else {
                    stale.push((path, *url));
                }
            }
            if !merged.is_empty() {
                if let Ok(mut g) = me.lists.write() {
                    g.community = merged.clone();
                }
            }
            // Step 2: download any missing/stale lists via curl.exe
            if stale.is_empty() {
                return;
            }
            let mut updated = false;
            for (path, url) in stale {
                if fetch_list_to(&path, url) {
                    if let Ok(text) = std::fs::read_to_string(&path) {
                        parse_hosts_or_domains(&text, &mut merged);
                        updated = true;
                    }
                }
            }
            if updated && !merged.is_empty() {
                if let Ok(mut g) = me.lists.write() {
                    g.community = merged;
                }
            }
        });
    }

    pub fn is_enabled(&self) -> bool { self.enabled.load(Ordering::Relaxed) }
    pub fn set_enabled(&self, enabled: bool) { self.enabled.store(enabled, Ordering::Relaxed); }
    pub fn total_blocked(&self) -> u64 { self.total_blocked.load(Ordering::Relaxed) }

    pub fn record_external_block(&self, tab_id: u64, label: &str) {
        let domain = if label.trim().is_empty() { "popup/trap".to_string() } else { label.trim().to_string() };
        self.total_blocked.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut g) = self.lists.write() {
            *g.per_tab_blocked.entry(tab_id).or_insert(0) += 1;
            if g.recent.len() >= MAX_RECENT_LOGS { g.recent.pop_back(); }
            g.recent.push_front(BlockedEntry { domain, tab_id, timestamp: crate::storage::now_unix() });
        }
    }

    pub fn set_tab_host(&self, tab_id: u64, url: &str) {
        let host = extract_host(url).unwrap_or_default();
        if let Ok(mut g) = self.lists.write() { g.tab_hosts.insert(tab_id, host); }
    }
    pub fn reset_tab_count(&self, tab_id: u64) {
        if let Ok(mut g) = self.lists.write() { g.per_tab_blocked.insert(tab_id, 0); }
    }
    pub fn remove_tab(&self, tab_id: u64) {
        if let Ok(mut g) = self.lists.write() { g.per_tab_blocked.remove(&tab_id); g.tab_hosts.remove(&tab_id); }
    }
    pub fn tab_blocked_count(&self, tab_id: u64) -> u64 {
        self.lists.read().ok().and_then(|g| g.per_tab_blocked.get(&tab_id).copied()).unwrap_or(0)
    }

    pub fn add_custom_domain(&self, raw: &str) -> Option<String> {
        let d = normalize_domain(raw)?;
        if let Ok(mut g) = self.lists.write() { g.custom.insert(d.clone()); }
        Some(d)
    }
    pub fn remove_custom_domain(&self, raw: &str) {
        if let Some(d) = normalize_domain(raw) {
            if let Ok(mut g) = self.lists.write() { g.custom.remove(&d); }
        }
    }
    pub fn toggle_allowlist(&self, raw: &str) -> Option<(String, bool)> {
        let d = normalize_domain(raw)?;
        let mut g = self.lists.write().ok()?;
        let added = if g.allowlist.contains(&d) { g.allowlist.remove(&d); false } else { g.allowlist.insert(d.clone()); true };
        Some((d, added))
    }
    pub fn remove_allowlist_domain(&self, raw: &str) {
        if let Some(d) = normalize_domain(raw) {
            if let Ok(mut g) = self.lists.write() { g.allowlist.remove(&d); }
        }
    }
    pub fn custom_domains(&self) -> Vec<String> {
        self.lists.read().map(|g| { let mut v: Vec<_> = g.custom.iter().cloned().collect(); v.sort(); v }).unwrap_or_default()
    }
    pub fn allowlisted_domains(&self) -> Vec<String> {
        self.lists.read().map(|g| { let mut v: Vec<_> = g.allowlist.iter().cloned().collect(); v.sort(); v }).unwrap_or_default()
    }

    pub fn check_and_record(&self, tab_id: u64, request_url: &str) -> Option<String> {
        if !self.is_enabled() { return None; }
        if !request_url.starts_with("http://") && !request_url.starts_with("https://") { return None; }
        let host = extract_host(request_url)?;
        if host.is_empty() || host == "rustbrowser.localhost" { return None; }

        let matched = {
            let g = self.lists.read().ok()?;
            if matches_domain_set(&host, &g.drm_safe).is_some() { return None; }
            if let Some(page_host) = g.tab_hosts.get(&tab_id) {
                if !page_host.is_empty() && (matches_domain_set(page_host, &g.allowlist).is_some() || matches_domain_set(page_host, &g.drm_safe).is_some()) {
                    return None;
                }
            }
            if matches_domain_set(&host, &g.allowlist).is_some() { return None; }
            let lower_url = request_url.to_ascii_lowercase();
            let yt_ad = ((host == "youtube.com" || host.ends_with(".youtube.com"))
                && (lower_url.contains("/api/stats/ads")
                    || lower_url.contains("/pagead/")
                    || lower_url.contains("/ptracking")
                    || lower_url.contains("/get_midroll_info")
                    || lower_url.contains("/youtubei/v1/player/ad_break")
                    || lower_url.contains("adformat=")
                    || lower_url.contains("ad_type=")))
                || (host.ends_with(".googlevideo.com")
                    && lower_url.contains("/videoplayback")
                    && (lower_url.contains("&oad=") || lower_url.contains("&ad_type=") || lower_url.contains("&ctier=l")));
            let fishy = SUSPICIOUS_REDIRECT_PATTERNS.iter().any(|p| lower_url.contains(p));
            if yt_ad {
                Some("youtube-ads".to_string())
            } else if let Some(d) = matches_domain_set(&host, &g.custom)
                .or_else(|| matches_domain_set(&host, &g.ads))
                .or_else(|| matches_domain_set(&host, &g.community))
                .or_else(|| matches_domain_set(&host, &g.privacy))
            {
                Some(d)
            } else if fishy {
                Some(format!("{host} (redirect)"))
            } else {
                None
            }
        }?;

        self.total_blocked.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut g) = self.lists.write() {
            *g.per_tab_blocked.entry(tab_id).or_insert(0) += 1;
            if g.recent.len() >= MAX_RECENT_LOGS { g.recent.pop_back(); }
            g.recent.push_front(BlockedEntry { domain: matched.clone(), tab_id, timestamp: crate::storage::now_unix() });
        }
        Some(matched)
    }

    /// Strict Brave Shields-style guard for top-level / frame navigations & popups.
    /// Blocks known ad/malware/community domains AND cross-site unsolicited redirects to fishy TLDs.
    pub fn check_navigation(&self, tab_id: u64, target_url: &str, is_redirected: bool, is_user_initiated: bool) -> Option<String> {
        if let Some(hit) = self.check_and_record(tab_id, target_url) {
            return Some(hit);
        }
        if !self.is_enabled() { return None; }
        if !target_url.starts_with("http://") && !target_url.starts_with("https://") { return None; }
        let host = extract_host(target_url)?;
        if host.is_empty() || host == "rustbrowser.localhost" { return None; }

        let matched = {
            let g = self.lists.read().ok()?;
            if matches_domain_set(&host, &g.drm_safe).is_some() { return None; }
            if matches_domain_set(&host, &g.allowlist).is_some() { return None; }
            let page_host = g.tab_hosts.get(&tab_id).map(String::as_str).unwrap_or("");
            if page_host.is_empty() || base_domain(page_host) == base_domain(&host) {
                return None;
            }
            if matches_domain_set(page_host, &g.allowlist).is_some() || matches_domain_set(page_host, &g.drm_safe).is_some() {
                return None;
            }
            let cross_site_auto = is_redirected || !is_user_initiated;
            if cross_site_auto && has_fishy_tld(&host) {
                Some(format!("{host} (fishy redirect)"))
            } else {
                None
            }
        }?;

        self.total_blocked.fetch_add(1, Ordering::Relaxed);
        if let Ok(mut g) = self.lists.write() {
            *g.per_tab_blocked.entry(tab_id).or_insert(0) += 1;
            if g.recent.len() >= MAX_RECENT_LOGS { g.recent.pop_back(); }
            g.recent.push_front(BlockedEntry { domain: matched.clone(), tab_id, timestamp: crate::storage::now_unix() });
        }
        Some(matched)
    }

    pub fn snapshot(&self, active_tab_id: u64, active_url: &str) -> AdBlockSnapshot {
        let active_host = extract_host(active_url).unwrap_or_default();
        let g = self.lists.read().ok();
        let (tab_b, count, mut custom, mut allow, recent, cur_allow) = match g {
            Some(g) => (
                g.per_tab_blocked.get(&active_tab_id).copied().unwrap_or(0),
                g.ads.len() + g.privacy.len() + g.community.len(),
                g.custom.iter().cloned().collect::<Vec<_>>(),
                g.allowlist.iter().cloned().collect::<Vec<_>>(),
                g.recent.iter().cloned().collect::<Vec<_>>(),
                !active_host.is_empty() && matches_domain_set(&active_host, &g.allowlist).is_some(),
            ),
            None => (0, AD_BLOCKLIST.len() + PRIVACY_BLOCKLIST.len(), vec![], vec![], vec![], false),
        };
        custom.sort(); allow.sort();
        AdBlockSnapshot {
            enabled: self.is_enabled(),
            total_blocked: self.total_blocked(),
            active_tab_blocked: tab_b,
            builtin_count: count,
            custom_domains: custom,
            allowlisted_domains: allow,
            recent_blocked: recent,
            current_host_allowlisted: cur_allow,
        }
    }
}

fn fetch_list_to(dest: &PathBuf, url: &str) -> bool {
    let tmp = dest.with_extension("tmp");
    let mut cmd = Command::new("curl.exe");
    cmd.args(["-fsSL", "--max-time", "20", "-o"]).arg(&tmp).arg(url);
    #[cfg(target_os = "windows")]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    match cmd.status() {
        Ok(s) if s.success() && tmp.is_file() => {
            if std::fs::metadata(&tmp).map(|m| m.len() > 256).unwrap_or(false) {
                let _ = std::fs::rename(&tmp, dest);
                return true;
            }
            let _ = std::fs::remove_file(&tmp);
            false
        }
        _ => {
            let _ = std::fs::remove_file(&tmp);
            false
        }
    }
}

fn parse_hosts_or_domains(text: &str, out: &mut HashSet<String>) {
    for raw in text.lines() {
        let line = raw.split('#').next().unwrap_or("").trim();
        if line.is_empty() { continue; }
        let candidate = if let Some(rest) = line.strip_prefix("0.0.0.0")
            .or_else(|| line.strip_prefix("127.0.0.1"))
        {
            rest.split_whitespace().next().unwrap_or("")
        } else {
            line.split_whitespace().next().unwrap_or("")
        };
        if candidate.is_empty() || candidate == "localhost" || candidate.eq_ignore_ascii_case("localhost.localdomain") {
            continue;
        }
        let d = candidate.trim_start_matches("*.").trim_matches('.').to_ascii_lowercase();
        if d.contains('.') && !d.contains('/') && !d.contains(':') && d.len() <= 253 {
            out.insert(d);
        }
    }
}

pub fn has_fishy_tld(host: &str) -> bool {
    let h = host.to_ascii_lowercase();
    FISHY_REDIRECT_TLDS.iter().any(|tld| h.ends_with(tld))
}

fn base_domain(host: &str) -> String {
    let parts: Vec<&str> = host.trim_end_matches('.').split('.').filter(|s| !s.is_empty()).collect();
    if parts.len() <= 2 { parts.join(".") } else { parts[parts.len() - 2..].join(".") }
}

pub fn extract_host(raw_url: &str) -> Option<String> {
    let parsed = Url::parse(raw_url).ok()?;
    let host = parsed.host_str()?.trim_end_matches('.').to_ascii_lowercase();
    if host.is_empty() { None } else { Some(host) }
}

pub fn normalize_domain(raw: &str) -> Option<String> {
    let trimmed = raw.trim().to_ascii_lowercase();
    if trimmed.is_empty() { return None; }
    let no_scheme = trimmed.strip_prefix("https://").or_else(|| trimmed.strip_prefix("http://")).unwrap_or(&trimmed);
    let host = no_scheme.split('/').next()?.split('?').next()?.split('#').next()?.split(':').next()?
        .trim_start_matches("*.").trim_start_matches("www.").trim_matches('.');
    if host.is_empty() || !host.contains('.') || host.contains(' ') { None } else { Some(host.to_string()) }
}

fn matches_domain_set(host: &str, set: &HashSet<String>) -> Option<String> {
    let mut c = host;
    loop {
        if set.contains(c) { return Some(c.to_string()); }
        match c.find('.') { Some(i) => c = &c[i + 1..], None => return None }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blocks_exact_and_subdomains() {
        let ab = AdBlocker::new(true, &["ads.custom.test".into()], &[]);
        assert_eq!(ab.check_and_record(1, "https://sub.doubleclick.net/pixel.gif"), Some("doubleclick.net".into()));
        assert_eq!(ab.check_and_record(1, "https://cdn.ads.custom.test/a.js"), Some("ads.custom.test".into()));
        assert_eq!(ab.check_and_record(1, "https://www.rust-lang.org/"), None);
        assert_eq!(ab.tab_blocked_count(1), 2);
        assert_eq!(ab.total_blocked(), 2);
    }

    #[test]
    fn protects_drm_domains() {
        let ab = AdBlocker::new(true, &[], &[]);
        assert_eq!(ab.check_and_record(1, "https://ipv4-c001.nflxvideo.net/range"), None);
        ab.set_tab_host(5, "https://www.netflix.com/watch/12345");
        assert_eq!(ab.check_and_record(5, "https://google-analytics.com/collect"), None);
    }

    #[test]
    fn respects_allowlist_and_toggle() {
        let ab = AdBlocker::new(true, &[], &["trusted.example".into()]);
        ab.set_tab_host(2, "https://www.trusted.example/article");
        assert_eq!(ab.check_and_record(2, "https://pagead2.googlesyndication.com/ad.js"), None);
        ab.set_enabled(false);
        assert_eq!(ab.check_and_record(3, "https://doubleclick.net/ad"), None);
    }

    #[test]
    fn normalizes_custom_domains() {
        assert_eq!(normalize_domain("https://www.Ads.Example.com/foo?bar=1"), Some("ads.example.com".into()));
        assert_eq!(normalize_domain("*.tracker.io"), Some("tracker.io".into()));
        assert_eq!(normalize_domain("not a domain"), None);
    }

    #[test]
    fn blocks_popunder_and_redirect_traps() {
        let ab = AdBlocker::new(true, &[], &[]);
        assert!(ab.check_and_record(1, "https://highrevenuegate.com/abc").is_some());
        assert!(ab.check_and_record(1, "https://example.org/go?popunder=1").is_some());
        ab.set_tab_host(9, "https://movies-stream.org/watch");
        assert!(ab.check_navigation(9, "https://spam9982.cfd/jump", true, false).is_some());
        assert!(ab.check_navigation(9, "https://spam9982.sbs/offer", false, false).is_some());
        // Direct same-site navigation allowed
        assert!(ab.check_navigation(9, "https://movies-stream.org/next", false, false).is_none());
        // Password manager SSO stays allowed
        assert!(ab.check_navigation(9, "https://pass.proton.me/", false, false).is_none());
        assert!(ab.check_navigation(9, "https://vault.bitwarden.com/", false, false).is_none());
    }

    #[test]
    fn parses_hosts_and_plain_domains() {
        let mut set = HashSet::new();
        parse_hosts_or_domains("# comment\n0.0.0.0 bad-ads.com # inline\n127.0.0.1 localhost\nscam.click\n", &mut set);
        assert!(set.contains("bad-ads.com"));
        assert!(set.contains("scam.click"));
        assert!(!set.contains("localhost"));
    }
}
