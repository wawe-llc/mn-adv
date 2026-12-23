import init from './mn-adv.js';

const loading = document.getElementById('loading');
const titleTheme = document.getElementById('title-theme');
const gameBgm = document.getElementById('game-bgm');
const wasmUrl = new URL('./mn-adv_bg.wasm', import.meta.url);
const namespace = document.querySelector('meta[name="mn-adv-save-namespace"]')?.content || 'mn-adv';
const preferencesKey = `${namespace}:preferences`;

function playTitleTheme() {
  if (!titleTheme || titleTheme.dataset.active === 'false') return Promise.resolve();
  try {
    const prefs = JSON.parse(localStorage.getItem(preferencesKey));
    const master = Number.isFinite(prefs?.master_volume) ? prefs.master_volume : 1;
    const bgm = Number.isFinite(prefs?.bgm_volume) ? prefs.bgm_volume : 1;
    titleTheme.volume = Math.max(0, Math.min(1, master * bgm));
  } catch {
    titleTheme.volume = 1;
  }
  return titleTheme.play().catch(() => {});
}

function resumeActiveMusic() {
  playTitleTheme();
  if (gameBgm?.dataset.active === 'true') {
    gameBgm.play().catch(() => {});
  }
}

async function compileGame() {
  const response = await fetch(wasmUrl);
  if (!response.ok) throw new Error(`WASM ${response.status}`);
  if (WebAssembly.compileStreaming) {
    const fallback = response.clone();
    try {
      return await WebAssembly.compileStreaming(response);
    } catch {
      return WebAssembly.compile(await fallback.arrayBuffer());
    }
  }
  return WebAssembly.compile(await response.arrayBuffer());
}

try {
  const module = await compileGame();
  loading.textContent = 'Click or press any key to start';
  loading.classList.add('ready');
  loading.setAttribute('aria-disabled', 'false');

  let started = false;
  const start = async (event) => {
    if (started) return;
    if (event.type === 'keydown' && ['Alt', 'Control', 'Meta', 'Shift', 'Tab'].includes(event.key)) {
      return;
    }
    started = true;
    window.removeEventListener('keydown', start);
    try {
      const titlePlayback = playTitleTheme();
      await init({ module_or_path: module });
      loading.remove();
      await titlePlayback;
    } catch (error) {
      console.error(error);
      loading.textContent = `Load error: ${error}`;
      loading.classList.remove('ready');
    }
  };
  loading.addEventListener('pointerdown', start, { once: true });
  window.addEventListener('keydown', start);
  window.addEventListener('pointerdown', () => { if (started) resumeActiveMusic(); }, { capture: true });
  window.addEventListener('keydown', () => { if (started) resumeActiveMusic(); }, { capture: true });
} catch (error) {
  console.error(error);
  loading.textContent = `Load error: ${error}`;
}
