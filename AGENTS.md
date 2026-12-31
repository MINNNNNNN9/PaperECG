# PaperECG 工作規則

- 這是使用者與 Claude 的共同作品，commit 與 PR **可以署名 Claude**（`Co-Authored-By: Claude <noreply@anthropic.com>`）。這是全域「不加 AI 署名」規則在本 repo 的例外。
- repo 是公開的。commit 一律用 `MINNNNNNN9` 的 GitHub noreply 信箱（先看 `git config user.email`），不放病人圖片、個資或原始波形。
- 版本用 SemVer。改了程式就在 `CHANGELOG.md` 記一筆，並同步 `Cargo.toml`、`Cargo.lock`、`web/index.html` 的版本號；發布時打同名 tag。
- 使用者看得到的文字中英都要改：`web/interface.js`、`README.md`、`README.zh-TW.md`。
- 演算法只用 PTB-XL 第 9 折調整。定案後才跑第 10 折，並把 `bench/results/` 與兩份 README 的數字一起更新。看過第 10 折結果後不再回頭調參數。
- 寧可拒絕也不要無聲出錯：格距或排列不確定時回傳 `None` 並擋下匯出，不要猜。
- 改完要跑：`cargo test --locked`、`cargo clippy --all-targets -- -D warnings`、`python3 scripts/build.py`、`python tests/browser.py`。
- 線上版在 `gh-pages` 分支，內容是 `dist/` 的複本。使用者明說才發布。
