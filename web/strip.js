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
    if (uncertain) editCrop();
  } catch {
    $('alert').hidden = false;
    $('alert').textContent = t('bad');
  }
}
let preview,
  editRotation,
  quad = null,
  dragCorner = -1;
function quadValid(q) {
  if (!q) return false;
  for (let i = 0; i < 4; i++) {
    const a = q[i],
      b = q[(i + 1) % 4],
      c = q[(i + 2) % 4];
    if ((b[0] - a[0]) * (c[1] - b[1]) - (b[1] - a[1]) * (c[0] - b[0]) <= 1) return false;
  }
  const dist = (a, b) => Math.hypot(b[0] - a[0], b[1] - a[1]);
  return (
    Math.max(dist(q[0], q[1]), dist(q[3], q[2])) >= 32 &&
    Math.max(dist(q[0], q[3]), dist(q[1], q[2])) >= 12
  );
}
function cropView() {
  const c = $('cropCanvas'),
    ctx = c.getContext('2d');
  c.width = preview.width;
  c.height = preview.height;
  ctx.drawImage(preview, 0, 0);
  const stroke = Math.max(2, c.width / 450);
  $('perspective').setAttribute('aria-pressed', String(!!quad));
  $('editHelp').textContent = t(quad ? 'quadHelp' : 'editHelp');
  $('apply').textContent = t(quad ? 'applyQuad' : 'apply');
  if (quad) {
    ctx.fillStyle = '#101e3999';
    ctx.beginPath();
    ctx.rect(0, 0, c.width, c.height);
    ctx.moveTo(quad[0][0], quad[0][1]);
    for (let i = 1; i < 4; i++) ctx.lineTo(quad[i][0], quad[i][1]);
    ctx.closePath();
    ctx.fill('evenodd');
    const ok = quadValid(quad);
    ctx.strokeStyle = ok ? '#255ce5' : '#d93025';
    ctx.lineWidth = stroke;
    ctx.beginPath();
    ctx.moveTo(quad[0][0], quad[0][1]);
    for (let i = 1; i < 4; i++) ctx.lineTo(quad[i][0], quad[i][1]);
    ctx.closePath();
    ctx.stroke();
    const r = Math.max(8, c.width / 85);
    for (const [hx, hy] of quad) {
      ctx.fillStyle = '#fff';
      ctx.beginPath();
      ctx.arc(hx, hy, r, 0, Math.PI * 2);
      ctx.fill();
      ctx.stroke();
    }
    $('apply').disabled = !ok;
    return;
  }
  const { x, y, w, h } = box;
  ctx.fillStyle = '#101e3999';
  ctx.beginPath();
  ctx.rect(0, 0, c.width, c.height);
  ctx.rect(x, y, w, h);
  ctx.fill('evenodd');
  ctx.strokeStyle = '#255ce5';
  ctx.lineWidth = stroke;
  ctx.strokeRect(x, y, w, h);
  $('apply').disabled = w < 32 || h < 12;
}
function fullSelection() {
  box = { x: 0, y: 0, w: preview.width, h: preview.height };
  if (quad) {
    quad = [
      [0, 0],
      [preview.width, 0],
      [preview.width, preview.height],
      [0, preview.height],
    ];
  }
  cropView();
}
function editCrop() {
  cancelMode();
  editRotation = rotation;
  preview = rotated(rotation);
  box = { ...region };
  quad = null;
  dragCorner = -1;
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
  const pt = cropPoint(e);
  if (quad) {
    let best = 0,
      bestDist = Infinity;
    quad.forEach((c, i) => {
      const d = Math.hypot(c[0] - pt[0], c[1] - pt[1]);
      if (d < bestDist) {
        bestDist = d;
        best = i;
      }
    });
    dragCorner = best;
    quad[dragCorner] = pt;
    cropView();
    return;
  }
  anchor = pt;
};
$('cropCanvas').onpointermove = (e) => {
  if (quad) {
    if (dragCorner < 0) return;
    quad[dragCorner] = cropPoint(e);
    cropView();
    return;
  }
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
$('cropCanvas').onpointerup = $('cropCanvas').onpointercancel = () => {
  anchor = null;
  dragCorner = -1;
};
$('crop').onclick = editCrop;
$('rotate').onclick = () => {
  editRotation = (editRotation + 1) % 4;
  preview = rotated(editRotation);
  fullSelection();
};
$('full').onclick = fullSelection;
$('perspective').onclick = () => {
  if (quad) {
    quad = null;
  } else {
    const { x, y, w, h } = box;
    quad = [
      [x, y],
      [x + w, y],
      [x + w, y + h],
      [x, y + h],
    ];
  }
  cropView();
};
$('apply').onclick = () => {
  if (quad) {
    const { width: w, height: h } = preview;
    const addr = wasm.prepare(w, h);
    if (!addr) return;
    const data = preview.getContext('2d').getImageData(0, 0, w, h).data;
    new Uint8Array(wasm.memory.buffer, addr, w * h * 4).set(data);
    const out = warpPerspective(wasm, quad);
    if (!out) return;
    const warped = canvas(out.w, out.h);
    const pixels = new Uint8ClampedArray(wasm.memory.buffer, wasm.pixels(), out.w * out.h * 4);
    warped.getContext('2d').putImageData(new ImageData(pixels.slice(), out.w, out.h), 0, 0);
    source = warped;
    rotation = 0;
    region = { x: 0, y: 0, w: warped.width, h: warped.height };
    quad = null;
    $('editor').close();
    setImage(warped);
    return;
  }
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
