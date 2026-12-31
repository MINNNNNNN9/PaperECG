// Shared by the browser and the PTB-XL benchmark. Copy views before Wasm
// grows its memory. Boxes use working image coordinates, rows use local y.
const leadNames = ['I', 'II', 'III', 'aVR', 'aVL', 'aVF', 'V1', 'V2', 'V3', 'V4', 'V5', 'V6'];

// Undo a small scanner tilt in place. The page grows to keep its corners.
function straighten(engine) {
  const ptr = engine.straighten();
  if (!ptr) throw Error('Invalid page');
  const [angle, w, h] = new Float32Array(engine.memory.buffer, ptr, 3);
  return { angle, w, h };
}

// Rectify a perspective-distorted quad [TL, TR, BR, BL] in place.
function warpPerspective(engine, corners) {
  const ptr = engine.perspective(
    corners[0][0],
    corners[0][1],
    corners[1][0],
    corners[1][1],
    corners[2][0],
    corners[2][1],
    corners[3][0],
    corners[3][1],
  );
  if (!ptr) return null;
  const [w, h] = new Float32Array(engine.memory.buffer, ptr, 2);
  return { w, h };
}

function readSheet(engine, sensitivity, forced = 0) {
  const ptr = engine.analyze_sheet(sensitivity, forced);
  if (!ptr) return null;
  const [count, rhythm, pitch, len] = new Float32Array(engine.memory.buffer, ptr, 4);
  const data = new Float32Array(engine.memory.buffer, ptr, len);
  let offset = 4;
  const readLead = (name) => {
    const [x, y, w, h, median, coverage, top, bottom] = data.subarray(offset, offset + 8);
    offset += 8;
    const rows = data.slice(offset, offset + w);
    offset += w;
    return { name, x, y, w, h, median, coverage, top, bottom, rows, zero: null };
  };
  const leads = leadNames.map(readLead);
  const rhythms = [];
  for (let i = 0; i < rhythm && offset < len; i++) {
    rhythms.push(readLead('R' + (i + 1)));
  }
  return { count, rhythm, pitch, leads, rhythms };
}

function calibrated(engine, index, size, pitch, speed, gain, zero) {
  const ptr = engine.calibrate(pitch, speed, gain, zero, index);
  return ptr ? new Float32Array(engine.memory.buffer, ptr, size * 2).slice() : null;
}

// Linearly resample an interleaved (time_s, voltage_mV) trace to a fixed Hz
// without extrapolating or bridging missing (NaN) gaps.
function resampleSignal(signal, targetRate) {
  if (!targetRate || !signal || signal.length < 4) return signal;
  const n = signal.length / 2;
  const dt = signal[2] - signal[0];
  const endTime = signal[signal.length - 2];
  if (!(dt > 0) || !(endTime > 0)) return signal;
  const count = Math.floor(endTime * targetRate + 1e-9) + 1;
  const out = new Float32Array(count * 2);
  for (let k = 0; k < count; k++) {
    const t = k / targetRate;
    const pos = t / dt;
    const i = Math.floor(pos);
    const frac = pos - i;
    let v;
    if (i >= n - 1) {
      v = signal[(n - 1) * 2 + 1];
    } else if (frac <= 1e-7) {
      v = signal[i * 2 + 1];
    } else if (frac >= 1 - 1e-7) {
      v = signal[(i + 1) * 2 + 1];
    } else {
      const v0 = signal[i * 2 + 1];
      const v1 = signal[(i + 1) * 2 + 1];
      v = Number.isFinite(v0) && Number.isFinite(v1) ? v0 + (v1 - v0) * frac : NaN;
    }
    out[k * 2] = t;
    out[k * 2 + 1] = v;
  }
  return out;
}

if (typeof module !== 'undefined')
  module.exports = {
    leadNames,
    readSheet,
    calibrated,
    resampleSignal,
    straighten,
    warpPerspective,
  };
