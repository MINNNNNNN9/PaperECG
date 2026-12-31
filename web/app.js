let wasm, rows, samples, image, region, sampleId, filename, reduced;
let mode = null,
  marker = null,
  autoPitch = 0,
  manualPitch = false,
  manualZero = null;
let median, baseline, coverage, rate;
let tilt = 0;
function chooseSample(index) {
  if (!wasm) return;
  original(index >= 3 ? sampleSheet([3, 6, 12][index - 3]) : sample(index), index, '', false);
}
function original(el, id, name, scaled) {
  sampleId = id;
  filename = name;
  source = el;
  reduced = scaled;
  rotation = 0;
  region = { x: 0, y: 0, w: el.width, h: el.height };
  $('overlay').checked = false;
  $('compare').hidden = true;
  $('split').value = 50;
  $('split').style.setProperty('--pct', '50%');
  setImage(el);
}
function setImage(el) {
  const { x, y, w, h } = region;
  pageImage = image = canvas(w, h);
  const ctx = image.getContext('2d');
  ctx.drawImage(el, x, y, w, h, 0, 0, w, h);
  const addr = wasm.prepare(w, h);
  if (!addr) throw Error('Invalid size');
  new Uint8Array(wasm.memory.buffer, addr, w * h * 4).set(ctx.getImageData(0, 0, w, h).data);
  // Show the leveled page, so that the overlay and the cursor match the trace.
  const page = straighten(wasm);
  tilt = page.angle;
  if (tilt) {
    pageImage = image = canvas(page.w, page.h);
    const pixels = new Uint8ClampedArray(wasm.memory.buffer, wasm.pixels(), page.w * page.h * 4);
    image.getContext('2d').putImageData(new ImageData(pixels.slice(), page.w, page.h), 0, 0);
  }
  sheet = null;
  selected = 1;
  $('layout').value = '0';
  reset();
}
let sensitivityFrame = 0;
function reset() {
  if (sensitivityFrame) {
    cancelAnimationFrame(sensitivityFrame);
    sensitivityFrame = 0;
  }
  isolated = false;
  sheetStrips().forEach((l) => (l.zero = null));
  mode = null;
  marker = null;
  manualPitch = false;
  manualZero = null;
  $('sensitivity').value = 50;
  document.querySelector('[name=speed][value="25"]').checked = true;
  document.querySelector('[name=gain][value="10"]').checked = true;
  document.querySelector('[name=exportRate][value="0"]').checked = true;
  $('position').value = 500;
  $('position').style.setProperty('--pct', '50%');
  zoom = 1;
  analyze();
  zoomTo(1);
}
function analyze() {
  const sensitivity = Number($('sensitivity').value);
  $('value').textContent = sensitivity + '%';
  $('sensitivity').style.setProperty('--pct', sensitivity + '%');
  if (analyzePage(sensitivity)) return;
  const ptr = wasm.analyze(sensitivity);
  if (!ptr) throw Error('Extraction failed');
  const state = new Float32Array(wasm.memory.buffer, ptr, image.width + 3);
  [autoPitch, median, coverage] = state;
  rows = state.slice(3);
  if (!manualPitch) $('pitch').value = autoPitch ? Number(autoPitch.toFixed(3)) : '';
  update();
}
function update() {
  if (!rows) return;
  const name = sampleId === null ? filename : t('sample' + sampleId) + ' · ' + t('synthetic');
  $('filename').textContent = name;
  $('filename').title = name + ' (' + pageImage.width + ' × ' + pageImage.height + ')';
  all('[data-sample]').forEach((btn) =>
    btn.setAttribute('aria-pressed', String(sampleId === Number(btn.dataset.sample))),
  );
  $('samplePng').hidden = sampleId === null;
  const pitch = manualPitch || !sheet ? Number($('pitch').value) : autoPitch,
    speed = Number(document.querySelector('[name=speed]:checked').value);
  const gain = Number(document.querySelector('[name=gain]:checked').value);
  baseline = manualZero ?? median;
  rate = pitch * speed;
  const scaled = Number.isFinite(pitch) && pitch >= 0.5 && pitch <= 500;
  samples =
    scaled && !uncertain
      ? calibrated(wasm, sheet ? selected : 0, image.width, pitch, speed, gain, baseline)
      : null;
  $('duration').textContent = samples ? (image.width / rate).toFixed(2) + ' s' : '—';
  $('rate').textContent = samples ? Number(rate.toFixed(2)) + ' Hz' : '—';
  $('coverage').textContent = Number((coverage * 100).toFixed(1)) + '%';
  const issue = uncertain ? 'failLayout' : coverage < 0.3 ? 'noTrace' : !samples ? 'noGrid' : null;
  $('empty').hidden = !issue;
  $('empty').textContent = issue ? t(issue) : '';
  $('save').disabled = !!issue;
  const warnings = [];
  sheetControls(issue, warnings);
  if (!issue && coverage < 0.995) warnings.push(t('warn'));
  if (tilt) warnings.push(t('leveled') + ' ' + Math.abs(tilt).toFixed(2) + '°');
  if (reduced) warnings.push(t('resized') + ' · ' + source.width + ' × ' + source.height + ' px');
  $('alert').hidden = warnings.length === 0;
  $('alert').textContent = warnings.join(' ');
  for (const [id, manual] of [
    ['autoGrid', manualPitch],
    ['autoZero', manualZero !== null],
  ]) {
    $(id).textContent = t(manual ? 'manual' : 'auto');
    $(id).classList.toggle('manual', manual);
    $(id).disabled = !manual;
  }
  $('hint').hidden = !mode;
  $('hint').firstElementChild.textContent = t(
    mode === 'zero' ? 'baseline' : marker === null ? 'first' : 'second',
  );
  $('pick').setAttribute('aria-pressed', String(mode === 'zero'));
  $('ruler').setAttribute('aria-pressed', String(mode === 'ruler'));
  render();
}
function cancelMode() {
  mode = null;
  marker = null;
  update();
}
function tool(next) {
  mode = mode === next ? null : next;
  marker = null;
  update();
  if (mode) $('scan').scrollIntoView({ block: 'nearest' });
}
$('ruler').onclick = () => tool('ruler');
$('pick').onclick = () => tool('zero');
$('photo').onclick = (e) => {
  const [x, y] = xy(e);
  if (overview()) {
    chooseCell(x, y);
    return;
  }
  const col = view.start + x * view.size - 0.5;
  if (mode === 'zero') {
    const active = currentLead();
    const row = active ? active.viewTop + y * active.viewHeight : y * image.height;
    manualZero = Math.max(0, Math.min(image.height - 1, row - 0.5));
    if (active) active.zero = manualZero;
    cancelMode();
  } else if (mode === 'ruler') {
    if (marker === null) {
      marker = col;
      update();
      return;
    }
    const pitch = (col - marker) / 5;
    if (pitch < 0.5 || pitch > 500) {
      marker = col;
      update();
      return;
    }
    $('pitch').value = Number(pitch.toFixed(3));
    manualPitch = true;
    cancelMode();
  }
};
$('autoGrid').onclick = () => {
  manualPitch = false;
  analyze();
};
$('autoZero').onclick = () => {
  if (currentLead()) currentLead().zero = null;
  manualZero = null;
  cancelMode();
};
$('pitch').oninput = () => {
  manualPitch = true;
  cancelMode();
};
$('sensitivity').oninput = () => {
  const sensitivity = Number($('sensitivity').value);
  $('value').textContent = sensitivity + '%';
  $('sensitivity').style.setProperty('--pct', sensitivity + '%');
  if (!sensitivityFrame) {
    sensitivityFrame = requestAnimationFrame(() => {
      sensitivityFrame = 0;
      analyze();
    });
  }
};
all('input[type=radio]').forEach((el) => (el.onchange = update));
$('reset').onclick = reset;
$('save').onclick = () => {
  if (!$('save').disabled) exportSignal(!!sheet);
};
function menu(open) {
  $('menu').hidden = !open;
  $('samples').setAttribute('aria-expanded', String(open));
}
$('samples').onclick = () => menu($('menu').hidden);
all('[data-sample]').forEach(
  (btn) =>
    (btn.onclick = () => {
      menu(false);
      chooseSample(Number(btn.dataset.sample));
    }),
);
$('samplePng').onclick = () => {
  menu(false);
  source.toBlob((blob) => download(blob, 'paperecg-sample.png'));
};
document.addEventListener('click', (e) => {
  if (!e.target.closest('.chooser')) menu(false);
});
document.addEventListener('keydown', (e) => {
  if (e.key === 'Escape') {
    menu(false);
    if (document.querySelector('.large')) $('expand').click();
    if (mode) cancelMode();
    return;
  }
  if (e.metaKey || e.ctrlKey || e.altKey || document.querySelector('dialog[open]')) return;
  const tag = document.activeElement?.tagName;
  if (tag === 'INPUT' || tag === 'SELECT' || tag === 'TEXTAREA') return;
  if (sheet && (e.key === 'ArrowLeft' || e.key === 'ArrowRight')) {
    e.preventDefault();
    const total = sheetStrips().length;
    selectLead((selected + (e.key === 'ArrowRight' ? 1 : total - 1)) % total);
  } else if (e.key === ' ' && tag !== 'BUTTON' && tag !== 'A') {
    e.preventDefault();
    $('overlay').checked = !$('overlay').checked;
    $('compare').hidden = !$('overlay').checked;
    render();
  } else if ((e.key === '+' || e.key === '=') && !$('plus').disabled) {
    e.preventDefault();
    zoomTo(zoom * 2);
  } else if ((e.key === '-' || e.key === '_') && !$('minus').disabled) {
    e.preventDefault();
    zoomTo(zoom / 2);
  } else if (e.key === '0' && zoom !== 1) {
    e.preventDefault();
    zoomTo(1);
  }
});
$('lang').onclick = () => {
  zh = !zh;
  language();
  update();
};
$('guide').onclick = () => $('instructions').showModal();
all('.close').forEach((btn) => (btn.onclick = () => btn.closest('dialog').close()));
document.querySelector('.cancel').onclick = cancelMode;
language();
const guarded = all('main button,main input,main select');
guarded.forEach((el) => (el.disabled = true));
async function boot() {
  const embedded = $('embedded-wasm');
  $('offline').hidden = !!embedded;
  const binary = embedded
    ? Uint8Array.from(atob(embedded.textContent.trim()), (c) => c.charCodeAt(0))
    : await (await fetch('paperecg.wasm')).arrayBuffer();
  wasm = (await WebAssembly.instantiate(binary)).instance.exports;
  guarded.forEach((el) => (el.disabled = false));
  chooseSample(3);
}
boot().catch((err) => {
  console.error(err);
  $('alert').hidden = false;
  $('alert').textContent = t('error');
});
