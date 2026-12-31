// Stream raw RGBA pages through the actual release WebAssembly binary.
const fs = require('node:fs');
const path = require('node:path');
const { readSheet, calibrated, straighten } = require('../web/engine.js');
// An older engine can be given as the first argument for comparisons.
const binary = fs.readFileSync(process.argv[2] || path.join(__dirname, '..', 'dist', 'paperecg.wasm'));
const wasm = new WebAssembly.Instance(new WebAssembly.Module(binary)).exports;

function read(bytes) {
  const buffer = Buffer.allocUnsafe(bytes);
  for (let i = 0; i < bytes; ) {
    const n = fs.readSync(0, buffer, i, bytes - i);
    if (!n) process.exit(i ? 1 : 0);
    i += n;
  }
  return buffer;
}

while (true) {
  const header = read(8);
  const w = header.readUInt32LE(0),
    h = header.readUInt32LE(4);
  const ptr = wasm.prepare(w, h);
  if (!ptr) throw Error('Invalid dimensions');
  new Uint8Array(wasm.memory.buffer, ptr, w * h * 4).set(read(w * h * 4));
  const page = wasm.straighten ? straighten(wasm) : { angle: 0, w, h };
  const sheet = readSheet(wasm, 50);
  if (sheet) {
    sheet.page = page;
    sheet.leads.forEach((lead, index) => {
      delete lead.rows;
      const samples = calibrated(wasm, index, lead.w, sheet.pitch, 25, 10, lead.median);
      if (samples) lead.signal = Array.from(samples);
    });
  }
  fs.writeSync(1, JSON.stringify(sheet) + '\n');
}
