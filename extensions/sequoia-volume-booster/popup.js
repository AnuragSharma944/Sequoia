const toggle = document.getElementById("toggle");
const limiter = document.getElementById("limiter");
const slider = document.getElementById("slider");
const val = document.getElementById("val");
const presets = document.querySelectorAll(".presets button");

let state = { enabled: false, boost: 100, limiter: true };

function render() {
  toggle.classList.toggle("on", !!state.enabled);
  limiter.classList.toggle("on", !!state.limiter);
  slider.value = state.boost;
  val.textContent = state.boost + "%";
  presets.forEach((b) => b.classList.toggle("active", Number(b.dataset.v) === Number(state.boost)));
}
function save() {
  chrome.storage.local.set(state);
  render();
}
chrome.storage.local.get(state, (saved) => {
  state = Object.assign(state, saved || {});
  render();
});
toggle.addEventListener("click", () => { state.enabled = !state.enabled; save(); });
limiter.addEventListener("click", () => { state.limiter = !state.limiter; save(); });
slider.addEventListener("input", () => {
  state.boost = Number(slider.value);
  if (state.boost > 100) state.enabled = true;
  save();
});
presets.forEach((b) => b.addEventListener("click", () => {
  state.boost = Number(b.dataset.v);
  state.enabled = state.boost > 100;
  save();
}));
