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
  const full = !!overview();
  $('scan').classList.toggle('sheet', full);
  $('focusLead').textContent = t(full ? 'focusLead' : 'overview');
  if (full) {
    $('scan').style.setProperty('--aspect', String(pageImage.width / pageImage.height));
    sheetPlot();
    return;
  }
  const { ctx, w, h } = surface('photo');
  const x = (i) => ((i - view.start + 0.5) * w) / view.size;
  const offset = sheet ? sheet.leads[selected].viewTop : 0;
  const height = sheet ? sheet.leads[selected].viewHeight : image.height;
  const y = (i) => ((i + 0.5 - offset) * h) / height;
  ctx.drawImage(image, view.start, offset, view.size, height, 0, 0, w, h);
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
  if (!plot || !view || (overview() && e.currentTarget.id === 'photo')) return;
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
  lines[0].style.top = '';
  lines[0].style.bottom = '';
  if (overview()) {
    const lead = sheet.leads[selected];
    lines[0].style.left = (100 * (lead.x + i + 0.5)) / pageImage.width + '%';
    lines[0].style.top = (100 * lead.top) / pageImage.height + '%';
    lines[0].style.bottom = 100 * (1 - lead.bottom / pageImage.height) + '%';
  }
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
