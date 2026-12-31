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

if (typeof module !== 'undefined') module.exports = { leadNames, readSheet, calibrated, straighten };
