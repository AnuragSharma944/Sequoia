const DEFAULTS = { enabled: true, disabledHosts: [], brightness: 100, contrast: 100 };
let state = Object.assign({}, DEFAULTS);
let currentHost = "";

const toggleAll = document.getElementById("toggle-all");
const toggleSite = document.getElementById("toggle-site");
const bSlider = document.getElementById("brightness");
const cSlider = document.getElementById("contrast");
const bVal = document.getElementById("b-val");
const cVal = document.getElementById("c-val");

function render() {
  toggleAll.classList.toggle("on", !!state.enabled);
  bSlider.value = state.brightness;
  cSlider.value = state.contrast;
  bVal.textContent = state.brightness + "%";
  cVal.textContent = state.contrast + "%";
  if (!currentHost) {
    toggleSite.disabled = true;
    toggleSite.textContent = "Not available on this page";
  } else {
    const paused = state.disabledHosts.includes(currentHost);
    toggleSite.disabled = false;
    toggleSite.textContent = paused ? `Enable on ${currentHost}` : `Pause on ${currentHost}`;
  }
}

function save(patch) {
  state = Object.assign({}, state, patch);
  chrome.storage.local.set(state, render);
}

toggleAll.addEventListener("click", () => save({ enabled: !state.enabled }));
toggleSite.addEventListener("click", () => {
  if (!currentHost) return;
  const list = new Set(state.disabledHosts || []);
  if (list.has(currentHost)) list.delete(currentHost);
  else list.add(currentHost);
  save({ disabledHosts: Array.from(list) });
});
bSlider.addEventListener("input", () => save({ brightness: Number(bSlider.value) }));
cSlider.addEventListener("input", () => save({ contrast: Number(cSlider.value) }));

chrome.tabs.query({ active: true, currentWindow: true }, (tabs) => {
  try {
    const u = new URL((tabs[0] && tabs[0].url) || "");
    if (u.protocol.startsWith("http")) currentHost = u.hostname.toLowerCase().replace(/^www\./, "");
  } catch (_) {}
  chrome.storage.local.get(DEFAULTS, (saved) => {
    state = Object.assign({}, DEFAULTS, saved || {});
    render();
  });
});
