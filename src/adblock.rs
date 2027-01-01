use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet, VecDeque};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, RwLock};
use url::Url;

const MAX_RECENT_LOGS: usize = 40;

/// Never block DRM / streaming CDNs (Netflix, Udemy, Prime Video, Hotstar, Spotify, Widevine/PlayReady).
const DRM_SAFE_ALLOWLIST: &[&str] = &[
    "netflix.com",
    "nflxvideo.net",
    "nflximg.net",
    "nflxext.com",
    "nflxso.net",
    "udemy.com",
    "udemycdn.com",
    "primevideo.com",
    "aiv-cdn.net",
    "hotstar.com",
    "akamaized.net",
    "widevine.com",
    "scdn.co",
    "spotifycdn.com",
];

/// EasyList-style Ad Network & Popup domains (built-in uBlock Shield).
const AD_BLOCKLIST: &[&str] = &[
    "doubleclick.net", "googlesyndication.com", "googleadservices.com",
    "adservice.google.com", "pagead2.googlesyndication.com", "tpc.googlesyndication.com",
    "fundingchoicesmessages.google.com", "adnxs.com", "ib.adnxs.com", "rubiconproject.com",
    "pubmatic.com", "openx.net", "casalemedia.com", "criteo.com", "criteo.net",
    "taboola.com", "outbrain.com", "amazon-adsystem.com", "aax.amazon-adsystem.com",
    "media.net", "advertising.com", "adroll.com", "serving-sys.com", "smartadserver.com",
    "bidswitch.net", "yieldmo.com", "moatads.com", "adsrvr.org", "3lift.com",
    "indexww.com", "sharethrough.com", "sovrn.com", "lijit.com", "teads.tv",
    "spotxchange.com", "springserve.com", "stickyadstv.com", "kargo.com", "gumgum.com",
    "undertone.com", "revcontent.com", "mgid.com", "zergnet.com", "contentabc.com",
    "popads.net", "popcash.net", "propellerads.com", "exoclick.com", "juicyads.com",
    "trafficjunky.net", "adsterra.com", "highperformanceformat.com", "effectivegatecpm.com",
    "profitablecpmrate.com", "clickadu.com", "hilltopads.net", "zedo.com", "buysellads.com",
    "carbonads.net", "adcolony.com", "unityads.unity3d.com", "inmobi.com", "chartboost.com",
    "adtechus.com", "adform.net", "contextweb.com", "rhythmone.com", "triplelift.com",
    "bidvertiser.com", "chitika.net", "infolinks.com", "kontera.com", "leadbolt.com",
    "mintegral.com", "vungle.com", "applovin.com", "ironsrc.com", "fyber.com",
    "monetag.com", "pushub.net", "richpush.co", "megapush.com", "rollerads.com",
    "galaksion.com", "onclickalgo.com", "realsrv.com", "syndication.realsrv.com",
    "a.magsrv.com", "a.exdynsrv.com", "ads.youtube.com", "s.youtube.com",
    "ad.doubleclick.net", "googleads.g.doubleclick.net", "static.doubleclick.net",
    "securepubads.g.doubleclick.net", "adclick.g.doubleclick.net", "cm.g.doubleclick.net",
    "ads.yahoo.com", "gemini.yahoo.com", "bingads.microsoft.com", "ads.twitter.com",
    "ads-twitter.com", "static.ads-twitter.com", "ads.linkedin.com", "px.ads.linkedin.com",
    "ads.tiktok.com", "ads.pinterest.com", "an.facebook.com", "ads-api.twitter.com",
    "adserver.adtech.de", "adserver.snapads.com", "tr.snapchat.com", "ads.reddit.com",
    "alb.reddit.com", "d.reddit.com", "events.redditmedia.com", "pagead2.googleadservices.com",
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

/// uBlock-style cosmetic element hiding + YouTube Ad-Stripping & Instant Auto-Skipper (skips DRM players!).
pub const UBLOCK_COSMETIC_SCRIPT: &str = r####"
(function() {
  if (window.__UBLOCK_SHIELD__) return;
  window.__UBLOCK_SHIELD__ = true;
  const host = (location.hostname || '').toLowerCase();
  if (host.includes('rustbrowser.localhost') || host.includes('netflix.com') || host.includes('udemy.com') || host.includes('primevideo.com') || host.includes('hotstar.com')) return;

  const isYouTube = host.includes('youtube.com');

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

    const origJsonParse = JSON.parse;
    JSON.parse = function () {
      const res = origJsonParse.apply(this, arguments);
      if (res && typeof res === 'object' && (res.adPlacements || res.playerAds || res.adSlots || (res.playerResponse && (res.playerResponse.adPlacements || res.playerResponse.playerAds)))) {
        return stripAds(res);
      }
      return res;
    };

    if (typeof window.fetch === 'function') {
      const origFetch = window.fetch;
      window.fetch = async function () {
        const res = await origFetch.apply(this, arguments);
        try {
          const url = typeof arguments[0] === 'string' ? arguments[0] : (arguments[0] && arguments[0].url) || '';
          if (url.includes('/youtubei/v1/player') || url.includes('/youtubei/v1/reel') || url.includes('/youtubei/v1/next')) {
            const clone = res.clone();
            const text = await clone.text();
            if (text && (text.includes('adPlacements') || text.includes('playerAds') || text.includes('adSlots'))) {
              const data = stripAds(origJsonParse(text));
              return new Response(JSON.stringify(data), {
                status: res.status,
                statusText: res.statusText,
                headers: res.headers,
              });
            }
          }
        } catch (_) {}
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
      // Also dismiss any YouTube anti-adblock popup if it tries to appear
      const enforce = document.querySelector('ytd-enforcement-message-view-model');
      if (enforce) {
        const dialog = enforce.closest('tp-yt-paper-dialog');
        if (dialog) dialog.remove();
        document.querySelectorAll('tp-yt-iron-overlay-backdrop').forEach(b => b.remove());
        if (video && video.paused) { try { video.play(); } catch (_) {} }
      }
    };
    const startObs = () => {
      const target = document.documentElement;
      if (!target) return;
      const obs = new MutationObserver(handleAds);
      obs.observe(target, { subtree: true, childList: true, attributes: true, attributeFilter: ['class'] });
    };
    startObs();
    setInterval(handleAds, 180);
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
                ads, privacy, drm_safe, custom, allowlist,
                per_tab_blocked: HashMap::new(),
                tab_hosts: HashMap::new(),
                recent: VecDeque::with_capacity(MAX_RECENT_LOGS),
            }),
        })
    }

    pub fn is_enabled(&self) -> bool { self.enabled.load(Ordering::Relaxed) }
    pub fn set_enabled(&self, enabled: bool) { self.enabled.store(enabled, Ordering::Relaxed); }
    pub fn total_blocked(&self) -> u64 { self.total_blocked.load(Ordering::Relaxed) }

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
            // Never interfere with DRM/streaming playback!
            if matches_domain_set(&host, &g.drm_safe).is_some() { return None; }
            if let Some(page_host) = g.tab_hosts.get(&tab_id) {
                if !page_host.is_empty() && (matches_domain_set(page_host, &g.allowlist).is_some() || matches_domain_set(page_host, &g.drm_safe).is_some()) {
                    return None;
                }
            }
            if matches_domain_set(&host, &g.allowlist).is_some() { return None; }
            // YouTube first-party ad endpoints
            let lower_url = request_url.to_ascii_lowercase();
            let yt_ad = (host == "youtube.com" || host.ends_with(".youtube.com"))
                && (lower_url.contains("/api/stats/ads")
                    || lower_url.contains("/pagead/")
                    || lower_url.contains("/ptracking")
                    || lower_url.contains("/get_midroll_info"));
            if yt_ad {
                Some("youtube-ads".to_string())
            } else {
                matches_domain_set(&host, &g.custom)
                    .or_else(|| matches_domain_set(&host, &g.ads))
                    .or_else(|| matches_domain_set(&host, &g.privacy))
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
                g.ads.len() + g.privacy.len(),
                g.custom.iter().cloned().collect::<Vec<_>>(),
                g.allowlist.iter().cloned().collect::<Vec<_>>(),
                g.recent.iter().cloned().collect::<Vec<_>>(),
                !active_host.is_empty() && matches_domain_set(&active_host, &g.allowlist).is_some(),
            ),
            None => (0, AD_BLOCKLIST.len() + PRIVACY_BLOCKLIST.len(), vec![], vec![], vec![], false),
        };
        custom.sort(); allow.sort();
        AdBlockSnapshot { enabled: self.is_enabled(), total_blocked: self.total_blocked(), active_tab_blocked: tab_b, builtin_count: count, custom_domains: custom, allowlisted_domains: allow, recent_blocked: recent, current_host_allowlisted: cur_allow }
    }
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
}
