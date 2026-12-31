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
    'Digitize 12-lead ECG sheets and rhythm strips in your browser.',
    '將 12 導程心電圖或單條節律帶轉成可下載的數位波形。',
  ],
  open: ['Open image', '開啟圖片'],
  samples: ['Samples', '範例'],
  sample3: ['12 leads · 3 × 4', '12 導程 · 3 × 4'],
  sample4: ['12 leads · 6 × 2', '12 導程 · 6 × 2'],
  sample5: ['12 leads · 12 × 1', '12 導程 · 12 × 1'],
  layout: ['Lead layout', '導程排列'],
  automatic: ['Auto-detect', '自動辨識'],
  single: ['Single strip', '單條波形'],
  focusLead: ['Isolate', '單列檢視'],
  overview: ['Full sheet', '查看全圖'],
  mapping: ['Check order', '核對順序'],
  metrics: ['PTB-XL test results', 'PTB-XL 測試結果'],
  standard: ['Standard order', '標準排列'],
  orderHelp: [
    'Names follow standard positions. PaperECG does not read printed text. Select a name to swap two labels. Each lead starts at its own local time zero.',
    '名稱依照標準位置推定，系統不會辨讀印刷文字。選擇其他名稱可交換兩個標籤。每個導程的時間從各自的起點算起。',
  ],
  confirmNames: ['Apply labels', '套用名稱'],
  exportLead: ['Download selected lead as CSV', '下載所選導程的 CSV'],
  exportAll: ['Export 12 leads · CSV', '匯出 12 導程 CSV'],
  check: ['Check the standard order against the printed labels.', '請核對預設順序與印刷標籤。'],
  dense: [
    'Closely spaced rows can mix signals. Check V2–V5 in Overlay.',
    '密集排列可能混入鄰近波形，請用疊圖檢查 V2 至 V5。',
  ],
  rhythm: ['Bottom rhythm strips included (R1–R3).', '已包含底部節律帶（R1–R3）。'],
  leveled: ['Page tilt corrected by', '頁面已自動轉正'],
  forced: ['Manual grid. Crop tightly to the 12 leads first.', '手動分格，請先緊貼 12 導程範圍裁切。'],
  failLayout: [
    'Layout uncertain. Crop a single strip or a tight 12-lead grid, then choose its layout.',
    '無法確認排列。請緊貼單條波形或 12 導程範圍裁切後，選擇排列方式。',
  ],
  low: ['Low coverage. Inspect these leads before exporting', '下列導程涵蓋率過低，請檢查後再匯出'],
  step0: [
    'Auto-detect supports standard 3 × 4, 6 × 2 and 12 × 1 sheets. Click a lead or bottom rhythm strip (R1–R3) to inspect it. Use Check order to correct primary lead names. The full CSV uses local seconds within each strip.',
    '自動辨識支援標準 3 × 4、6 × 2、12 × 1 格式。點選導程或底部節律帶（R1–R3）查看波形，使用「核對順序」修正主導程名稱。完整 CSV 各段時間獨立起算。',
  ],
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
  exportRate: ['Export rate', '匯出取樣率'],
  nativeRate: ['Original', '原始'],
  export: ['Export CSV', '匯出 CSV'],
  privacy: ['Processed locally. Images never leave your browser.', '圖片僅在瀏覽器內處理，不會上傳。'],
  warning: ['For research only. Not for clinical use.', '僅供研究，請勿用於臨床診斷。'],
  cancel: ['Cancel', '取消'],
  close: ['Close', '關閉'],
  apply: ['Apply crop', '套用裁切'],
  applyQuad: ['Flatten & apply', '拉平並套用'],
  rotate: ['Rotate clockwise', '順時針旋轉'],
  full: ['Full image', '全圖'],
  perspective: ['4-corner flatten', '四角拉平'],
  editor: ['Crop ECG image', '裁切心電圖'],
  editHelp: [
    'Drag around one strip or all 12 lead cells. Exclude headers and calibration pulses.',
    '拖曳框選單條波形或全部 12 導程，避開標頭和校正方波。',
  ],
  quadHelp: [
    'Drag the four corner handles onto the four corners of the ECG grid to flatten perspective.',
    '拖曳四個藍色角點對齊心電圖格紙的四個角落，即可拉平斜拍透視變形。',
  ],
  how: ['Using PaperECG', '使用方式'],
  note: [
    'Experimental digitizer. Verify the trace, time scale and voltage against the original before using the data for research.',
    '本工具仍在實驗階段，研究使用前請核對原始波形、時間與電壓。',
  ],
  drop: ['Drop an ECG image here', '將心電圖拖曳至這裡'],
  step1: [
    'Open or drop a clear PNG, JPG or WebP (up to 20 MB). Use a flat scan with dark ink on pale paper. A tilt of up to about 5° is corrected from the printed grid. Crop out headers and calibration pulses if necessary.',
    '開啟或拖入 20 MB 內的 PNG、JPG 或 WebP。請使用平整、背景色淺、波形深色的掃描圖。約 5° 以內的歪斜會依格線自動轉正。必要時裁掉標頭與校正方波。',
  ],
  step2: [
    'Match speed and gain to the printout. Auto measures the small grid squares (red, green, blue or grayscale) and stays blank if 1 mm and 5 mm lines cannot be told apart or horizontal and vertical scales disagree. Check it against the image. If needed, use the ruler to click two adjacent heavy vertical lines 5 mm apart.',
    '依照紙本設定紙速和增益。自動格距支援紅、綠、藍與黑白格線，無法分辨 1 mm 與 5 mm 格線或橫縱比例不一致時會留空。請核對數值。若有誤，使用尺規依序點選相距 5 mm 的兩條相鄰粗格線。',
  ],
  step3: [
    'Use Overlay to compare the trace with the ink. Change sensitivity for faint ink. The default zero is the median trace height. Set it manually on a flat segment if needed.',
    '開啟疊圖比對原始線條。若線條太淡，可提高靈敏度。基線預設為波形高度中位數，也可以點選平坦處手動設定。',
  ],
  step4: [
    'Inspect the signal with the cursor, zoom controls or keyboard shortcuts (Left/Right to switch leads, Space for overlay, +/- to zoom). Coverage counts columns with ink. Export keeps one sample per working image column by default, or resamples linearly to 250 or 500 Hz while leaving missing values blank.',
    '可用游標、縮放或鍵盤快捷鍵（左右鍵切換導程、空白鍵切換疊圖、+/- 縮放）檢視波形。涵蓋率是有偵測到線條的欄位比例。匯出預設每像素欄一筆，也可線性重採樣為 250 或 500 Hz，缺失值維持留空。',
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
    ...[1, 0, 2, 3, 4, 5].map((n) => {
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
