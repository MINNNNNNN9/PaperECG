# PaperECG

在瀏覽器裡把紙本心電圖轉成時間與電壓 CSV。Rust 核心編譯為 WebAssembly，負責格距估計、線條追蹤與單位換算。圖片在本機處理。

[**直接操作 Demo**](https://minnnnnnn9.github.io/PaperECG/) · [離線版](https://minnnnnnn9.github.io/PaperECG/PaperECG-offline.html) · [English](README.md)

[![PaperECG 合成心電圖與擷取波形疊圖比較](docs/workbench.png)](https://minnnnnnn9.github.io/PaperECG/)

## 第一次使用

1. 開啟 Demo，從右上角切換繁體中文。預設範例是一張合成的第二導程圖片，和自行開啟的圖片使用相同的擷取流程。
2. 開啟「疊圖」，拖曳滑桿比對黑色原圖與藍色擷取線條。放大後可左右移動檢視區間。
3. 把紙速從 25 改成 50 mm/s，觀察時間軸縮短一半。重設後按「匯出 CSV」取得資料。

如需離線操作，可從「指南 → 下載離線版」儲存單一 HTML，內含 WASM、介面和字型。線上版從 GitHub Pages 下載靜態檔案，沒有圖片上傳、分析追蹤或雲端推論服務。

## 處理自己的圖片

- **開圖與裁切**　支援 20 MB 以內的 PNG、JPEG、WebP，可直接拖入。超過 800 萬像素或單邊超過 8192 像素時會等比例縮小。可旋轉 90 度，請框選單一水平導程，避開文字、其他導程和校正方波。套用裁切會重設校正值。
- **時間與電壓**　依紙本選擇紙速 25 或 50 mm/s，以及增益 5、10 或 20 mm/mV。自動辨識使用紅色格線，請確認格距對應 **1 mm 小格**。若只辨識到粗線，可能造成五倍的換算誤差。可按尺規依序點選同一個 5 mm 大格的左右邊線，或輸入工作圖片每毫米的像素數。
- **基線與波形**　自動基線取波形高度中位數，也可點選已知的等電位位置。若線條太淡，可調整靈敏度。請用疊圖核對尖峰、低谷與斷線處。
- **匯出資料**　每個工作圖片像素欄輸出一筆。橫軸從裁切範圍左側開始，以秒表示。垂直方向以基線為零，向上為正，單位為 mV。未偵測到波形的電壓欄留空。格距無效或涵蓋率低於 30% 時會停用匯出。

CSV 欄位為 `time_s` 和 `voltage_mV`。取樣率由格距乘以紙速得到，無法據此推知原始設備的取樣率。涵蓋率代表找到線條的欄位比例，即使達到 100% 也可能誤抓其他線條。

## 已知限制

本工具僅供研究，未經臨床驗證。適合深色線條、淺色背景的平整掃描圖，假設水平與垂直方向的像素比例相同。第一版不會自動分離 12 導程、校正透視或判讀疾病。陰影、變形、色筆、深色格線、粗線與重疊波形都可能影響擷取，請逐段對照原始記錄。

## 本機建置

準備 Rust 1.88 以上版本、rustup 和 Python 3.9 以上版本。

```sh
git clone https://github.com/MINNNNNNN9/PaperECG.git
cd PaperECG
rustup target add wasm32-unknown-unknown
cargo test --locked
python3 scripts/build.py
python3 -m http.server 4321 --bind 127.0.0.1 --directory dist
```

開啟 [localhost:4321](http://127.0.0.1:4321/)。建置時會一併產生 `dist/PaperECG-offline.html`。演算法、瀏覽器測試與部署說明見 [英文文件](README.md#how-it-works)。

歡迎提供合成測試案例。請勿將病患影像、個資或含識別資料的截圖貼到公開 Issue 或 PR。

程式碼採用 [MIT 授權](LICENSE)，Inter 字型採用 [SIL Open Font License](web/Inter-LICENSE.txt)。
