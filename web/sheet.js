// Render a sheet independently of inference. The detector only receives pixels.
function sampleSheet(n) {
  const ppm = 8,
    band = ppm * (n === 12 ? 21 : n === 6 ? 28 : 34),
    w = 250 * ppm,
    h = band * n;
  const el = canvas(w, h),
    ctx = el.getContext('2d');
  ctx.fillStyle = '#fffaf7';
  ctx.fillRect(0, 0, w, h);
  for (let i = 0; i < Math.max(w, h); i += ppm) {
    const major = i % (5 * ppm) === 0;
    ctx.strokeStyle = major ? '#ed9f9c' : '#f5cbc5';
    ctx.lineWidth = major ? 1.45 : 0.85;
    ctx.beginPath();
    ctx.moveTo(i, 0);
    ctx.lineTo(i, h);
    ctx.moveTo(0, i);
    ctx.lineTo(w, i);
    ctx.stroke();
  }
  // Illustrative morphology only. These are not clinical or patient records.
  const shapes = [
    [0.62, -0.1, 0.22],
    [0.98, -0.14, 0.3],
    [0.36, -0.06, 0.1],
    [-0.8, 0.12, -0.25],
    [0.17, -0.04, 0.06],
    [0.65, -0.14, 0.2],
    [0.16, -0.65, -0.11],
    [0.38, -0.84, 0.27],
    [0.77, -0.56, 0.37],
    [1.14, -0.3, 0.39],
    [0.99, -0.18, 0.31],
    [0.78, -0.1, 0.22],
  ];
  const gauss = (x, s) => Math.exp(-0.5 * (x / s) ** 2);
  leadNames.forEach((name, i) => {
    const [r, s, t] = shapes[i];
    const x0 = Math.round((Math.floor(i / n) * w * n) / 12),
      x1 = Math.round(((Math.floor(i / n) + 1) * w * n) / 12);
    const y0 = (i % n) * band;
    ctx.fillStyle = '#313744';
    ctx.font = '600 28px Inter, sans-serif';
    ctx.fillText(name, x0 + 13, y0 + 35);
    ctx.lineWidth = 2.6;
    ctx.lineJoin = 'round';
    ctx.strokeStyle = '#25252c';
    ctx.beginPath();
    for (let x = x0; x < x1; x++) {
      const sec = x / (ppm * 25);
      const d = ((sec + 0.08 + 0.008 * Math.sin(sec * 5)) % 0.838) - 0.32;
      const v =
        0.15 * r * gauss(d + 0.16, 0.031) -
        0.09 * r * gauss(d + 0.027, 0.009) +
        r * gauss(d, 0.011) +
        s * gauss(d - 0.033, 0.014) +
        t * gauss(d - 0.245, 0.06) +
        0.012 * Math.sin(sec * 9 + i) +
        0.005 * Math.sin(x * 1.25);
      ctx.lineTo(x + 0.5, y0 + band * 0.54 - v * 10 * ppm);
    }
    ctx.stroke();
  });
  return el;
}

let pageImage,
  sheet = null,
  selected = 1,
  isolated = false,
  uncertain = false;
const overview = () => sheet && !isolated && zoom === 1 && !mode;
const sheetStrips = () => (sheet ? [...sheet.leads, ...sheet.rhythms] : []);
const currentLead = () => sheetStrips()[selected] || null;
const leadButtons = leadNames.map((name, index) => {
  const b = document.createElement('button');
  b.textContent = name;
  b.onclick = () => selectLead(index);
  $('leadbuttons').append(b);
  return b;
});
let rhythmButtons = [];

function syncRhythmButtons() {
  const count = sheet ? sheet.rhythms.length : 0;
  while (rhythmButtons.length > count) rhythmButtons.pop().remove();
  while (rhythmButtons.length < count) {
    const index = leadNames.length + rhythmButtons.length;
    const b = document.createElement('button');
    b.onclick = () => selectLead(index);
    $('leadbuttons').append(b);
    rhythmButtons.push(b);
  }
}

function selectLead(index) {
  const strips = sheetStrips();
  selected = Math.max(0, Math.min(strips.length - 1, index));
  const lead = strips[selected];
  const { x, y, w, h } = lead;
  image = canvas(w, h);
  image.getContext('2d').drawImage(pageImage, x, y, w, h, 0, 0, w, h);
  rows = lead.rows;
  // Keep the wider analysis band for calibration. Show only this cell plus
  // any recovered excursions into the neighboring band when inspecting it.
  let start = lead.top - y;
  let end = lead.bottom - y;
  for (const v of rows) {
    if (!Number.isFinite(v)) continue;
    start = Math.min(start, Math.floor(v) - 3);
    end = Math.max(end, Math.ceil(v) + 4);
  }
  lead.viewTop = Math.max(0, start);
  lead.viewHeight = Math.min(end, h) - lead.viewTop;
  median = lead.median;
  coverage = lead.coverage;
  manualZero = lead.zero;
  mode = null;
  marker = null;
  update();
}

function analyzePage(sensitivity) {
  const layout = Number($('layout').value);
  const previous = sheet;
  sheet = layout === 1 ? null : readSheet(wasm, sensitivity, layout);
  // Stacked traces are not a single strip. Do not export one of them as such.
  uncertain =
    !sheet &&
    (layout > 1 ||
      (layout === 0 && (pageImage.width / pageImage.height < 2.2 || wasm.count_rows(sensitivity) > 1)));
  if (!sheet) {
    if (previous) manualZero = null;
    image = pageImage;
    isolated = false;
    return false;
  }
  if (previous?.count === sheet.count) {
    sheet.leads.forEach((lead, i) => {
      const old = previous.leads[i];
      lead.name = old.name;
      if (old.zero !== null) lead.zero = Math.max(0, Math.min(lead.h - 1, old.zero + old.y - lead.y));
    });
    sheet.rhythms.forEach((lead, i) => {
      const old = previous.rhythms?.[i];
      if (old && old.zero !== null)
        lead.zero = Math.max(0, Math.min(lead.h - 1, old.zero + old.y - lead.y));
    });
  }
  autoPitch = sheet.pitch;
  if (!manualPitch) $('pitch').value = autoPitch ? Number(autoPitch.toFixed(3)) : '';
  selectLead(selected);
  return true;
}

function sheetControls(issue, warnings) {
  const multi = !!sheet;
  for (const id of ['leadbar', 'activeLead', 'focusLead', 'saveOne']) $(id).hidden = !multi;
  $('layoutInfo').hidden = !multi;
  $('detected').textContent = multi
    ? sheet.count + ' × ' + 12 / sheet.count
    : uncertain
      ? '—'
      : t('single');
  $('save').querySelector('span').textContent = t(multi ? 'exportAll' : 'export');
  $('saveOne').disabled = !!issue;
  syncRhythmButtons();
  if (!multi) return;
  const strips = sheetStrips();
  const low = strips.filter((l) => l.coverage < 0.3);
  if (low.length) {
    $('save').disabled = true;
    warnings.push(t('low') + ' · ' + low.map((l) => l.name).join(', '));
  }
  $('layoutInfo').textContent = [
    Number($('layout').value) > 1 ? t('forced') : t('check'),
    sheet.rhythms.length ? t('rhythm') : '',
    sheet.count === 12 ? t('dense') : '',
  ].join(' ');
  $('activeLead').textContent = strips[selected].name;
  const buttons = [...leadButtons, ...rhythmButtons];
  strips.forEach((l, i) => {
    buttons[i].textContent = l.name;
    buttons[i].setAttribute('aria-pressed', String(selected === i));
    buttons[i].classList.toggle('weak', l.coverage < 0.3);
    buttons[i].title = t('coverage') + ' ' + (l.coverage * 100).toFixed(1) + '%';
  });
}

function sheetPlot() {
  const { ctx, w, h } = surface('photo');
  const sx = w / pageImage.width,
    sy = h / pageImage.height;
  ctx.drawImage(pageImage, 0, 0, w, h);
  const lead = currentLead();
  ctx.fillStyle = 'rgba(28,90,238,.065)';
  ctx.strokeStyle = '#2760e8';
  ctx.lineWidth = 2;
  const box = [lead.x * sx + 1, lead.top * sy + 1, lead.w * sx - 2, (lead.bottom - lead.top) * sy - 2];
  ctx.fillRect(...box);
  ctx.strokeRect(...box);
  if (!$('overlay').checked) return;
  const cut = (Number($('split').value) * w) / 100;
  ctx.save();
  ctx.beginPath();
  ctx.rect(cut, 0, w - cut, h);
  ctx.clip();
  ctx.fillStyle = 'rgba(255,255,255,.38)';
  ctx.fillRect(0, 0, w, h);
  ctx.lineWidth = 1.5;
  for (const l of sheetStrips()) {
    ctx.beginPath();
    let last = false;
    l.rows.forEach((v, i) => {
      if (!Number.isFinite(v)) {
        last = false;
        return;
      }
      const x = (l.x + i + 0.5) * sx,
        y = (l.y + v + 0.5) * sy;
      if (last) ctx.lineTo(x, y);
      else ctx.moveTo(x, y);
      last = true;
    });
    ctx.stroke();
  }
  ctx.restore();
  if (cut > 0 && cut < w) {
    ctx.fillStyle = '#255ce5';
    ctx.fillRect(cut - 1, 0, 2, h);
  }
}

function chooseCell(x, y) {
  x *= pageImage.width;
  y *= pageImage.height;
  const i = sheetStrips().findIndex((l) => x >= l.x && x < l.x + l.w && y >= l.top && y < l.bottom);
  if (i >= 0) selectLead(i);
}
$('focusLead').onclick = () => {
  isolated = !!overview();
  mode = null;
  marker = null;
  zoomTo(1);
  update();
};
$('layout').onchange = () => {
  mode = null;
  marker = null;
  isolated = false;
  manualZero = null;
  sheet = null;
  analyze();
  zoomTo(1);
};

let pending;
function orderEditor() {
  const container = $('names');
  container.replaceChildren();
  container.style.gridTemplateColumns = 'repeat(' + 12 / sheet.count + ',1fr)';
  for (let i = 0; i < 12; i++) {
    const index = i % sheet.count;
    const col = Math.floor(i / sheet.count);
    const input = document.createElement('select');
    input.style.gridRow = String(index + 1);
    input.style.gridColumn = String(col + 1);
    input.setAttribute('aria-label', index + 1 + ' × ' + (col + 1));
    input.append(...leadNames.map((name) => new Option(name, name)));
    input.value = pending[i];
    input.onchange = () => {
      const other = pending.indexOf(input.value);
      [pending[i], pending[other]] = [pending[other], pending[i]];
      orderEditor();
    };
    container.append(input);
  }
}
$('mapping').onclick = () => {
  pending = sheet.leads.map((l) => l.name);
  const el = $('mapPreview');
  el.width = pageImage.width;
  el.height = pageImage.height;
  el.getContext('2d').drawImage(pageImage, 0, 0);
  orderEditor();
  $('order').showModal();
};
$('standard').onclick = () => {
  pending = [...leadNames];
  orderEditor();
};
$('confirmNames').onclick = () => {
  sheet.leads.forEach((lead, i) => (lead.name = pending[i]));
  $('order').close();
  update();
};

function exportSignal(allLeads) {
  if (!samples || uncertain || coverage < 0.3) return;
  const targetRate = Number(document.querySelector('[name=exportRate]:checked')?.value || 0);
  const lines = [(allLeads ? 'lead,' : '') + 'time_s,voltage_mV'];
  const add = (signal, prefix) => {
    const out = resampleSignal(signal, targetRate);
    for (let i = 0; i < out.length; i += 2) {
      const v = out[i + 1];
      lines.push(prefix + out[i].toFixed(7) + ',' + (Number.isFinite(v) ? v.toFixed(6) : ''));
    }
  };
  if (allLeads) {
    const speed = Number(document.querySelector('[name=speed]:checked').value);
    const gain = Number(document.querySelector('[name=gain]:checked').value);
    const pitch = manualPitch ? Number($('pitch').value) : autoPitch;
    sheetStrips().forEach((l, i) =>
      add(calibrated(wasm, i, l.w, pitch, speed, gain, l.zero ?? l.median), l.name + ','),
    );
  } else add(samples, '');
  const suffix = allLeads ? '-12-lead' : sheet ? '-' + currentLead().name : '';
  download(new Blob([lines.join('\n') + '\n'], { type: 'text/csv' }), 'paperecg' + suffix + '.csv');
}
$('saveOne').onclick = () => exportSignal(false);
