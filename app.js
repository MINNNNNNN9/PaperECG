(() => {
'use strict';
const $ = (id) => document.getElementById(id);
const all = (selector) => [...document.querySelectorAll(selector)];
const icons = {
  book: 'M12 6c-3-2-6-2-10-1v14c4-1 7-1 10 1 3-2 6-2 10-1V5c-4-1-7-1-10 1v14',
  globe: 'M22 12A10 10 0 1 1 2 12a10 10 0 1 1 20 0M2 12h20M12 2q-8 10 0 20 8-10 0-20',
  github:
    'M12 .7a11.6 11.6 0 0 0-3.67 22.6c.59.1.79-.25.79-.56v-2.16c-3.24.7-3.92-1.37-3.92-1.37-.54-1.34-1.3-1.7-1.3-1.7-1.06-.73.07-.71.07-.71 1.17.08 1.8 1.2 1.8 1.2 1.04 1.78 2.72 1.27 3.39.97.1-.76.41-1.27.74-1.57-2.58-.29-5.3-1.3-5.3-5.77 0-1.28.46-2.33 1.2-3.14-.11-.3-.51-1.49.12-3.1 0 0 .98-.32 3.2 1.19a11 11 0 0 1 5.82 0c2.22-1.51 3.2-1.19 3.2-1.19.63 1.61.23 2.8.12 3.1.75.81 1.2 1.86 1.2 3.14 0 4.48-2.72 5.47-5.31 5.76.42.36.79 1.07.79 2.17v3.18c0 .31.21.67.8.56A11.6 11.6 0 0 0 12 .7Z',
  arrow: 'M6 18 18 6M7 6h11v11',
  layers: 'm12 2 10 5-10 5L2 7zM2 12l10 5 10-5M2 17l10 5 10-5',
  chevron: 'm6 9 6 6 6-6',
  upload: 'M12 15V3m-5 5 5-5 5 5M3 15v4q0 2 2 2h14q2 0 2-2v-4',
  image:
    'M5 3h14q2 0 2 2v14q0 2-2 2H5q-2 0-2-2V5q0-2 2-2ZM21 15l-5-5L5 21M10 8a1.5 1.5 0 1 1-3 0 1.5 1.5 0 1 1 3 0',
  crop: 'M6 2v14q0 2 2 2h14M2 6h14q2 0 2 2v14',
  wave: 'M1.5 13H7l3.5-10L15 21l3-12 1.5 4h3',
  minus: 'M5 12h14',
  plus: 'M5 12h14M12 5v14',
  expand: 'M9 4H4v5m11-5h5v5M4 15v5h5m11-5v5h-5',
  clock: 'M22 12A10 10 0 1 1 2 12a10 10 0 1 1 20 0M12 6v6l4 2',
  rate: 'M3 11v3m4-7v10m5-14v18m5-14v10m4-6v3',
  scan: 'M8 3H4v4m12-4h4v4M4 17v4h4m12-4v4h-4M3 12h18',
  settings:
    'M3 6h3m4 0h11M3 18h3m4 0h11M3 12h11m4 0h3M10 6a2 2 0 1 1-4 0 2 2 0 1 1 4 0M18 12a2 2 0 1 1-4 0 2 2 0 1 1 4 0M10 18a2 2 0 1 1-4 0 2 2 0 1 1 4 0',
  reset: 'M3 10a9 9 0 1 1 2 8M3 4v6h6',
  ruler: 'M2 16 16 2l6 6L8 22zM6 12l3 3m0-6 2 2m1-5 3 3',
  target: 'M20 12A8 8 0 1 1 4 12a8 8 0 1 1 16 0M12 2v5m0 10v5M2 12h5m10 0h5M12 12h.01',
  download: 'M12 3v12m-5-5 5 5 5-5M3 16v3q0 2 2 2h14q2 0 2-2v-3',
  shield: 'm12 2 8 3v6c0 5-3 8-8 11-5-3-8-6-8-11V5zM8 12l3 3 5-6',
  x: 'M5 5l14 14M19 5 5 19',
  rotate: 'M3 10a9 9 0 1 1 2 8M3 4v6h6',
};
for (const icon of all('[data-icon]')) {
  const name = icon.dataset.icon;
  const style =
    name === 'github'
      ? 'fill="currentColor"'
      : 'fill="none" stroke="currentColor" stroke-width="1.85" stroke-linecap="round" stroke-linejoin="round"';
  icon.outerHTML =
    '<svg aria-hidden="true" viewBox="0 0 24 24" ' + style + '><path d="' + icons[name] + '"/></svg>';
}
const words = {
  guide: ['Guide', '指南'],
  title: ['ECG digitizer', '心電圖數位化'],
  subtitle: [
    'Convert a printed ECG strip into a digital waveform.',
    '將紙本心電圖轉換成可下載的數位波形。',
  ],
  open: ['Open image', '開啟圖片'],
  samples: ['Samples', '範例'],
  sample0: ['Lead II', '第二導程'],
  sample1: ['Baseline drift', '基線漂移'],
  sample2: ['Inverted trace', '反向波形'],
  png: ['Save sample PNG', '下載範例 PNG'],
  source: ['Source image', '原始圖片'],
  crop: ['Crop', '裁切'],
  overlay: ['Overlay', '疊圖'],
  original: ['Original', '原圖'],
  traced: ['Traced', '擷取線條'],
  compare: ['Drag to compare the image with the extracted signal', '拖曳比對原圖與擷取波形'],
  offline: ['Download offline app', '下載離線版'],
  result: ['Digitized signal', '數位波形'],
  out: ['Zoom out', '縮小'],
  in: ['Zoom in', '放大'],
  fit: ['Fit signal', '顯示整段'],
  expand: ['Toggle large chart', '切換大圖'],
  position: ['Window position', '時間視窗位置'],
  duration: ['Duration', '時間長度'],
  rate: ['Sample rate', '取樣率'],
  coverage: ['Coverage', '涵蓋率'],
  coverageHelp: [
    'Share of columns with detected ink, not a measure of accuracy',
    '偵測到波形的欄位比例，並非準確率',
  ],
  calibration: ['Calibration', '校正設定'],
  reset: ['Reset', '重設'],
  speed: ['Paper speed', '紙速'],
  gain: ['Gain', '增益'],
  pitch: ['Grid spacing', '格距'],
  auto: ['Auto', '自動'],
  manual: ['Use auto', '改回自動'],
  ruler: ['Measure a 5 mm grid square', '量測 5 mm 大格寬度'],
  zero: ['Baseline', '基線'],
  pick: ['Set on image', '從圖片指定'],
  sensitivity: ['Trace sensitivity', '線條靈敏度'],
  export: ['Export CSV', '匯出 CSV'],
  privacy: ['Processed locally. Images never leave your browser.', '圖片僅在瀏覽器內處理，不會上傳。'],
  warning: ['For research only. Not for clinical use.', '僅供研究，請勿用於臨床診斷。'],
  cancel: ['Cancel', '取消'],
  close: ['Close', '關閉'],
  apply: ['Apply crop', '套用裁切'],
  rotate: ['Rotate clockwise', '順時針旋轉'],
  full: ['Full image', '全圖'],
  editor: ['Crop a single lead', '裁切單一導程'],
  editHelp: [
    'Drag around one horizontal strip. Exclude labels and calibration marks.',
    '拖曳框選一條水平波形，避開文字和校正訊號。',
  ],
  how: ['Using PaperECG', '使用方式'],
  note: [
    'Experimental digitizer. Verify the trace, time scale and voltage against the original before using the data for research.',
    '本工具仍在實驗階段，研究使用前請核對原始波形、時間與電壓。',
  ],
  drop: ['Drop an ECG image here', '將心電圖拖曳至這裡'],
  step1: [
    'Open or drop a clear PNG, JPG or WebP (up to 20 MB). Use a flat, straight scan with dark ink on pale paper. Crop one horizontal lead without text or calibration pulses.',
    '開啟或拖入 20 MB 內的 PNG、JPG 或 WebP。請使用平整、背景色淺、波形深色的掃描圖。裁出單一水平導程並去除文字及校正方波。',
  ],
  step2: [
    'Match speed and gain to the printout. Auto estimates the small red grid spacing. Check it against the image. If needed, use the ruler to click two adjacent heavy vertical lines 5 mm apart.',
    '依照紙本設定紙速和增益。自動格距會估算紅色小格寬度，請核對數值。若有誤，使用尺規依序點選相距 5 mm 的兩條相鄰粗格線。',
  ],
  step3: [
    'Use Overlay to compare the trace with the ink. Change sensitivity for faint ink. The default zero is the median trace height. Set it manually on a flat segment if needed.',
    '開啟疊圖比對原始線條。若線條太淡，可提高靈敏度。基線預設為波形高度中位數，也可以點選平坦處手動設定。',
  ],
  step4: [
    'Inspect the signal with the cursor and zoom controls. Coverage counts columns with ink. CSV contains one sample per working image column. Missing values are blank. Sampling reflects pixel spacing, not the recording device.',
    '移動游標或放大檢視波形。涵蓋率是有偵測到線條的欄位比例。CSV 每個工作圖片像素欄輸出一筆，缺失值留空。取樣率來自圖片格距，與原始儀器取樣率無關。',
  ],
  step5: [
    'The two axes must have the same pixels per mm. Perspective, shadows, overlapping leads and dense black grids may give incorrect results. Large images are scaled down to 8 megapixels and 8192 px per side.',
    '水平、垂直每毫米的像素數須一致。透視變形、陰影、重疊導程和深色格線都可能導致錯誤。大圖會縮至 800 萬像素以內，單邊最多 8192 像素。',
  ],
  bad: [
    'Open a valid PNG, JPEG or WebP up to 20 MB, at least 32 × 12 pixels.',
    '請選擇 20 MB 內、至少 32 × 12 像素的 PNG、JPEG 或 WebP。',
  ],
  noTrace: [
    'Too little ink detected. Crop a single strip or adjust sensitivity.',
    '波形不足，請裁出單一導程或調整靈敏度。',
  ],
  noGrid: [
    'Check grid spacing. Enter pixels per mm or use the ruler to mark 5 mm.',
    '請確認格距，輸入每毫米像素數或用尺規標示 5 mm。',
  ],
  warn: [
    'Some columns have no trace. Check the overlay. Missing CSV voltages will be blank.',
    '有部分欄位缺少波形，請檢查疊圖。CSV 缺少的電壓值會留空。',
  ],
  first: ['Select the left edge of one large grid square (5 mm).', '點選一個大格（5 mm）的左邊線。'],
  second: ['Now select the right edge of the same 5 mm square.', '再選取同一個大格的右邊線。'],
  baseline: ['Select a point on the zero-voltage baseline.', '請點選零電壓基線位置。'],
  synthetic: ['Synthetic', '合成'],
  error: [
    'Could not load the Rust engine. Reload the page or use the offline version.',
    '無法載入 Rust 核心，請重新整理或使用離線版。',
  ],
  resized: ['Large image reduced to working size', '圖片已縮小至工作尺寸'],
};
let zh = /^zh/i.test(navigator.language);
const t = (key) => words[key][zh ? 1 : 0];
function language() {
  document.documentElement.lang = zh ? 'zh-Hant' : 'en';
  $('language').textContent = zh ? 'EN' : '繁中';
  all('[data-t]').forEach((el) => (el.textContent = t(el.dataset.t)));
  all('[data-label]').forEach((el) => {
    el.title = t(el.dataset.label);
    el.setAttribute('aria-label', el.title);
  });
  $('steps').replaceChildren(
    ...[1, 2, 3, 4, 5].map((n) => {
      const item = document.createElement('li');
      item.textContent = t('step' + n);
      return item;
    }),
  );
  $('crop').ariaLabel = t('crop');
}
function download(blob, name) {
  const link = document.createElement('a');
  link.href = URL.createObjectURL(blob);
  link.download = name;
  link.click();
  setTimeout(() => URL.revokeObjectURL(link.href), 5000);
}

// Each fixture is rasterized first, then analyzed by the same Wasm pipeline as a scan.
function canvas(w, h) {
  const el = document.createElement('canvas');
  el.width = w;
  el.height = h;
  return el;
}
function sample(index) {
  const w = 2500,
    h = 580,
    ppm = 20;
  const el = canvas(w, h),
    ctx = el.getContext('2d');
  ctx.fillStyle = '#fffaf7';
  ctx.fillRect(0, 0, w, h);
  for (let i = 0; i <= w; i += ppm) {
    const heavy = i % (ppm * 5) === 0;
    ctx.strokeStyle = heavy ? '#eeaaa7' : '#f6d2cc';
    ctx.lineWidth = heavy ? 2.4 : 1.35;
    ctx.beginPath();
    ctx.moveTo(i, 0);
    ctx.lineTo(i, h);
    if (i < h) {
      ctx.moveTo(0, i);
      ctx.lineTo(w, i);
    }
    ctx.stroke();
  }
  const peaks = [0.405, 1.218, 2.064, 2.892, 3.715, 4.564];
  const gauss = (z, s) => Math.exp(-0.5 * (z / s) ** 2);
  ctx.lineWidth = 4.7;
  ctx.strokeStyle = '#26242a';
  ctx.lineJoin = 'round';
  ctx.beginPath();
  for (let x = 0; x < w; x++) {
    const time = x / (ppm * 25);
    let v = 0.009 * Math.sin(17 * time) + 0.013 * Math.sin(6 * time);
    peaks.forEach((p, i) => {
      const d = time - p;
      if (Math.abs(d) > 0.48) return;
      v +=
        0.134 * gauss(d + 0.162, 0.032) -
        0.116 * gauss(d + 0.029, 0.011) +
        (1.03 + 0.046 * Math.sin(i * 5)) * gauss(d, 0.0105) -
        0.245 * gauss(d - 0.032, 0.013) +
        0.032 * gauss(d - 0.102, 0.049) +
        (0.299 + 0.015 * Math.cos(i)) * gauss(d - 0.244, 0.058);
    });
    v += 0.004 * Math.cos(190 * time) + 0.002 * Math.sin(608 * time);
    if (index === 1) v += 0.235 * Math.sin(3.5 * time);
    if (index === 2) v *= -1;
    ctx.lineTo(x, (index === 2 ? 202 : 364) - v * ppm * 10);
  }
  ctx.stroke();
  return el;
}

let source,
  rotation = 0,
  box,
  anchor;
function rotated(turns) {
  if (!turns) return source;
  const w = source.width,
    h = source.height;
  const el = turns % 2 ? canvas(h, w) : canvas(w, h);
  const ctx = el.getContext('2d');
  ctx.translate(el.width / 2, el.height / 2);
  ctx.rotate((turns * Math.PI) / 2);
  ctx.drawImage(source, -w / 2, -h / 2);
  return el;
}
async function loadFile(file) {
  if (!file || !wasm) return;
  try {
    if (file.size > 20_000_000 || !['image/jpeg', 'image/png', 'image/webp'].includes(file.type))
      throw Error();
    const bitmap = await createImageBitmap(file);
    const scale = Math.min(
      1,
      8192 / Math.max(bitmap.width, bitmap.height),
      Math.sqrt(8e6 / (bitmap.width * bitmap.height)),
    );
    const el = canvas(Math.floor(bitmap.width * scale), Math.floor(bitmap.height * scale));
    if (el.width < 32 || el.height < 12) {
      bitmap.close();
      throw Error();
    }
    const ctx = el.getContext('2d');
    ctx.fillStyle = 'white';
    ctx.fillRect(0, 0, el.width, el.height);
    ctx.drawImage(bitmap, 0, 0, el.width, el.height);
    bitmap.close();
    original(el, null, file.name, scale < 1);
    if (el.width / el.height < 2.2) editCrop();
  } catch {
    $('alert').hidden = false;
    $('alert').textContent = t('bad');
  }
}
let preview, editRotation;
function cropView() {
  const c = $('cropCanvas'),
    ctx = c.getContext('2d');
  c.width = preview.width;
  c.height = preview.height;
  ctx.drawImage(preview, 0, 0);
  const { x, y, w, h } = box;
  ctx.fillStyle = '#101e3999';
  ctx.beginPath();
  ctx.rect(0, 0, c.width, c.height);
  ctx.rect(x, y, w, h);
  ctx.fill('evenodd');
  ctx.strokeStyle = '#255ce5';
  ctx.lineWidth = Math.max(2, c.width / 450);
  ctx.strokeRect(x, y, w, h);
  $('apply').disabled = w < 32 || h < 12;
}
function fullSelection() {
  box = { x: 0, y: 0, w: preview.width, h: preview.height };
  cropView();
}
function editCrop() {
  cancelMode();
  editRotation = rotation;
  preview = rotated(rotation);
  box = { ...region };
  anchor = null;
  $('editor').showModal();
  cropView();
}
function xy(e) {
  const c = e.currentTarget,
    r = c.getBoundingClientRect();
  return [
    Math.min(1, Math.max(0, (e.clientX - r.left) / r.width)),
    Math.min(1, Math.max(0, (e.clientY - r.top) / r.height)),
  ];
}
function cropPoint(e) {
  const [x, y] = xy(e);
  return [Math.round(x * preview.width), Math.round(y * preview.height)];
}
$('cropCanvas').onpointerdown = (e) => {
  e.currentTarget.setPointerCapture(e.pointerId);
  anchor = cropPoint(e);
};
$('cropCanvas').onpointermove = (e) => {
  if (!anchor) return;
  const [x, y] = cropPoint(e);
  box = {
    x: Math.min(x, anchor[0]),
    y: Math.min(y, anchor[1]),
    w: Math.abs(x - anchor[0]),
    h: Math.abs(y - anchor[1]),
  };
  cropView();
};
$('cropCanvas').onpointerup = $('cropCanvas').onpointercancel = () => (anchor = null);
$('crop').onclick = editCrop;
$('rotate').onclick = () => {
  editRotation = (editRotation + 1) % 4;
  preview = rotated(editRotation);
  fullSelection();
};
$('full').onclick = fullSelection;
$('apply').onclick = () => {
  rotation = editRotation;
  region = { ...box };
  $('editor').close();
  setImage(preview);
};
$('open').onclick = () => $('file').click();
$('file').onchange = (e) => {
  loadFile(e.target.files[0]);
  e.target.value = '';
};
document.addEventListener('dragover', (e) => {
  e.preventDefault();
  if (!document.querySelector('dialog[open]')) $('drop').hidden = false;
});
document.addEventListener('dragleave', (e) => {
  if (!e.relatedTarget) $('drop').hidden = true;
});
document.addEventListener('drop', (e) => {
  e.preventDefault();
  $('drop').hidden = true;
  if (!document.querySelector('dialog[open]')) loadFile(e.dataTransfer.files[0]);
});

let zoom = 1,
  view,
  plot;
function zoomTo(level) {
  zoom = Math.max(1, Math.min(8, level));
  $('zoom').textContent = zoom + '×';
  $('minus').disabled = zoom === 1;
  $('plus').disabled = zoom === 8;
  $('scrollbar').hidden = zoom === 1;
  render();
}
function surface(id) {
  const c = $(id),
    w = c.clientWidth,
    h = c.clientHeight,
    ratio = Math.max(devicePixelRatio, 2);
  c.width = Math.round(w * ratio);
  c.height = Math.round(h * ratio);
  const ctx = c.getContext('2d');
  ctx.scale(c.width / w, c.height / h);
  return { ctx, w, h };
}
function polyline(ctx, point, color, width) {
  ctx.strokeStyle = color;
  ctx.lineWidth = width;
  ctx.lineJoin = 'round';
  ctx.beginPath();
  let previous = false;
  for (let i = view.start; i < view.end; i++) {
    if (!Number.isFinite(rows[i])) {
      previous = false;
      continue;
    }
    const [x, y] = point(i);
    if (previous) ctx.lineTo(x, y);
    else ctx.moveTo(x, y);
    previous = true;
  }
  ctx.stroke();
}
function paperPlot() {
  const { ctx, w, h } = surface('photo');
  const x = (i) => ((i - view.start + 0.5) * w) / view.size;
  const y = (i) => ((i + 0.5) * h) / image.height;
  ctx.drawImage(image, view.start, 0, view.size, image.height, 0, 0, w, h);
  if ($('overlay').checked) {
    const split = (Number($('split').value) * w) / 100;
    ctx.save();
    ctx.beginPath();
    ctx.rect(split, 0, w - split, h);
    ctx.clip();
    ctx.fillStyle = 'rgba(255,255,255,.50)';
    ctx.fillRect(0, 0, w, h);
    polyline(ctx, (i) => [x(i), y(rows[i])], '#1354ed', 2);
    ctx.restore();
    if (split > 0 && split < w) {
      ctx.fillStyle = '#255ce5';
      ctx.fillRect(split - 1, 0, 2, h);
    }
  }
  if (mode === 'zero' || manualZero !== null) {
    ctx.setLineDash([6, 4]);
    ctx.strokeStyle = '#00856c';
    ctx.beginPath();
    ctx.moveTo(0, y(baseline));
    ctx.lineTo(w, y(baseline));
    ctx.stroke();
  }
  if (marker !== null) {
    ctx.strokeStyle = '#174dd3';
    ctx.lineWidth = 2;
    ctx.beginPath();
    ctx.moveTo(x(marker), 0);
    ctx.lineTo(x(marker), h);
    ctx.stroke();
  }
}
function nice(n) {
  const power = 10 ** Math.floor(Math.log10(n));
  return ([1, 2, 2.5, 5, 10].find((v) => v >= n / power) || 10) * power;
}
function fmt(value) {
  return String(Number(value.toFixed(4)));
}
function signalPlot() {
  const { ctx, w, h } = surface('chart');
  plot = null;
  if (!samples || coverage < 0.3) return;
  const start = view.start / rate,
    end = view.end / rate;
  const left = 54,
    right = w - 15,
    top = 14,
    bottom = h - 26;
  let min = 0,
    max = 0;
  for (let i = 1; i < samples.length; i += 2) {
    if (Number.isFinite(samples[i])) {
      min = Math.min(min, samples[i]);
      max = Math.max(max, samples[i]);
    }
  }
  const step = nice(Math.max(0.04, (max - min) / 4));
  const low = Math.floor((min - 0.04 * step) / step) * step;
  const high = Math.ceil((max + 0.04 * step) / step) * step;
  const x = (t) => left + ((t - start) / (end - start)) * (right - left);
  const y = (v) => top + ((high - v) / (high - low)) * (bottom - top);
  plot = { left, right, x, y };
  ctx.strokeStyle = '#e3e9f2';
  ctx.fillStyle = '#68778f';
  ctx.font = '11px Inter, sans-serif';
  ctx.lineWidth = 1;
  const rule = (x1, y1, x2, y2) => {
    ctx.beginPath();
    ctx.moveTo(x1, y1);
    ctx.lineTo(x2, y2);
    ctx.stroke();
  };
  ctx.textAlign = 'right';
  for (let val = low; val <= high + step * 0.01; val += step) {
    const yy = y(val);
    ctx.strokeStyle = Math.abs(val) < step * 0.01 ? '#c5d1e4' : '#e5eaf2';
    rule(left, yy, right, yy);
    const num = step >= 0.1 && step !== 0.25 ? Number(val.toFixed(2)).toFixed(1) : fmt(val);
    ctx.fillText(num + (val > high - step * 0.1 ? ' mV' : ''), left - 8, yy + 3);
  }
  ctx.textAlign = 'center';
  ctx.strokeStyle = '#e5eaf2';
  const tick = nice((end - start) / Math.max(2, Math.floor((right - left) / 65)));
  for (let i = Math.ceil(start / tick - 1e-6); i * tick <= end + tick * 1e-5; i++) {
    const xx = x(i * tick);
    rule(xx, top, xx, bottom);
    const label = fmt(i * tick) + ' s';
    ctx.fillText(label, Math.min(w - ctx.measureText(label).width / 2 - 1, xx), bottom + 19);
  }
  ctx.save();
  ctx.beginPath();
  ctx.rect(left, top, right - left, bottom - top);
  ctx.clip();
  polyline(ctx, (i) => [x(samples[i * 2]), y(samples[i * 2 + 1])], '#205cf4', 1.95);
  ctx.restore();
}
function render() {
  if (!rows) return;
  clearHover();
  const size = Math.floor(rows.length / zoom);
  const start = Math.round(((rows.length - size) * Number($('position').value)) / 1000);
  view = { start, end: start + size, size };
  paperPlot();
  signalPlot();
}
function clearHover() {
  $('tip').hidden = true;
  all('.vline').forEach((v) => (v.hidden = true));
}
function hover(e) {
  if (!plot || !view) return;
  const chart = e.currentTarget.id === 'chart';
  const frac = chart
    ? (e.clientX - $('chart').getBoundingClientRect().left - plot.left) / (plot.right - plot.left)
    : xy(e)[0];
  if (frac < 0 || frac > 1) {
    clearHover();
    return;
  }
  const i = Math.min(view.end - 1, view.start + Math.floor(frac * view.size));
  const sx = plot.x(samples[i * 2]),
    v = samples[i * 2 + 1];
  const lines = all('.vline');
  lines[0].style.left = (100 * (i - view.start + 0.5)) / view.size + '%';
  lines[1].style.left = sx + 'px';
  lines.forEach((line) => (line.hidden = false));
  const tip = $('tip');
  tip.textContent =
    samples[i * 2].toFixed(3) + ' s   ·   ' + (Number.isFinite(v) ? v.toFixed(3) + ' mV' : '—');
  tip.hidden = false;
  tip.style.left =
    Math.max(0, sx + tip.offsetWidth + 14 > plot.right ? sx - tip.offsetWidth - 10 : sx + 10) + 'px';
}
for (const el of [$('photo'), $('chart')]) {
  el.onpointermove = hover;
  el.onpointerleave = clearHover;
}
$('minus').onclick = () => zoomTo(zoom / 2);
$('plus').onclick = () => zoomTo(zoom * 2);
$('zoom').onclick = () => zoomTo(1);
$('position').oninput = () => {
  $('position').style.setProperty('--pct', Number($('position').value) / 10 + '%');
  render();
};
$('expand').onclick = () => {
  const large = document.querySelector('.output').classList.toggle('large');
  $('expand').setAttribute('aria-pressed', String(large));
  clearHover();
  render();
};
$('overlay').onchange = () => {
  $('compare').hidden = !$('overlay').checked;
  render();
};
$('split').oninput = () => {
  $('split').style.setProperty('--pct', $('split').value + '%');
  paperPlot();
};
const observer = new ResizeObserver(render);
observer.observe($('graph'));
observer.observe($('scan'));
document.fonts.ready.then(render);

let wasm, rows, samples, image, region, sampleId, filename, reduced;
let mode = null,
  marker = null,
  autoPitch = 0,
  manualPitch = false,
  manualZero = null;
let median, baseline, coverage, rate;
function chooseSample(index) {
  if (!wasm) return;
  original(sample(index), index, '', false);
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
  image = canvas(w, h);
  const ctx = image.getContext('2d');
  ctx.drawImage(el, x, y, w, h, 0, 0, w, h);
  const addr = wasm.prepare(w, h);
  if (!addr) throw Error('Invalid size');
  new Uint8Array(wasm.memory.buffer, addr, w * h * 4).set(ctx.getImageData(0, 0, w, h).data);
  reset();
}
function reset() {
  mode = null;
  marker = null;
  manualPitch = false;
  manualZero = null;
  $('sensitivity').value = 50;
  document.querySelector('[name=speed][value="25"]').checked = true;
  document.querySelector('[name=gain][value="10"]').checked = true;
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
  $('filename').title = name + ' (' + image.width + ' × ' + image.height + ')';
  all('[data-sample]').forEach((btn) =>
    btn.setAttribute('aria-pressed', String(sampleId === Number(btn.dataset.sample))),
  );
  $('samplePng').hidden = sampleId === null;
  const pitch = Number($('pitch').value),
    speed = Number(document.querySelector('[name=speed]:checked').value);
  const gain = Number(document.querySelector('[name=gain]:checked').value);
  baseline = manualZero ?? median;
  rate = pitch * speed;
  const scaled = Number.isFinite(pitch) && pitch >= 0.5 && pitch <= 500;
  const ptr = scaled ? wasm.calibrate(pitch, speed, gain, baseline) : 0;
  samples = ptr ? new Float32Array(wasm.memory.buffer, ptr, image.width * 2).slice() : null;
  $('duration').textContent = samples ? (image.width / rate).toFixed(2) + ' s' : '—';
  $('rate').textContent = samples ? Number(rate.toFixed(2)) + ' Hz' : '—';
  $('coverage').textContent = Number((coverage * 100).toFixed(1)) + '%';
  const issue = coverage < 0.3 ? 'noTrace' : !samples ? 'noGrid' : null;
  $('empty').hidden = !issue;
  $('empty').textContent = issue ? t(issue) : '';
  $('save').disabled = !!issue;
  const warnings = [];
  if (!issue && coverage < 0.995) warnings.push(t('warn'));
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
  const col = view.start + x * view.size - 0.5;
  if (mode === 'zero') {
    manualZero = Math.max(0, Math.min(image.height - 1, y * image.height - 0.5));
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
  manualZero = null;
  cancelMode();
};
$('pitch').oninput = () => {
  manualPitch = true;
  cancelMode();
};
$('sensitivity').oninput = analyze;
all('input[type=radio]').forEach((el) => (el.onchange = update));
$('reset').onclick = reset;
$('save').onclick = () => {
  if (!samples || $('save').disabled) return;
  const lines = ['time_s,voltage_mV'];
  for (let i = 0; i < samples.length; i += 2) {
    const v = samples[i + 1];
    lines.push(samples[i].toFixed(7) + ',' + (Number.isFinite(v) ? v.toFixed(6) : ''));
  }
  download(new Blob([lines.join('\n') + '\n'], { type: 'text/csv' }), 'paperecg.csv');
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
const guarded = all('main button,main input');
guarded.forEach((el) => (el.disabled = true));
async function boot() {
  const embedded = $('embedded-wasm');
  $('offline').hidden = !!embedded;
  const binary = embedded
    ? Uint8Array.from(atob(embedded.textContent.trim()), (c) => c.charCodeAt(0))
    : await (await fetch('paperecg.wasm')).arrayBuffer();
  wasm = (await WebAssembly.instantiate(binary)).instance.exports;
  guarded.forEach((el) => (el.disabled = false));
  chooseSample(0);
}
boot().catch((err) => {
  console.error(err);
  $('alert').hidden = false;
  $('alert').textContent = t('error');
});

})();