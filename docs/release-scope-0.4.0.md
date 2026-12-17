# Musha-OS v0.4.0 — USB application environment / USB アプリ実行環境

## 日本語

**実装済み・実機受入待ち。** 基準は v0.3.0 公開後の `bce6bfd`。公開中の版は v0.3.0。実装順、試験、完了判定は [作業計画](work-plan-0.4.0.md) に従う。

### 利用者ができること

起動時に USB の `AUTORUN.ELF` を一度実行する。ファイルがなければ一覧を開く。アプリが終了するか回復可能なユーザー例外が起きたら、結果を確認して一覧から次のアプリを選べる。USB を更新しても利用者のプログラムとデータが残る。

### 確定した工程

| 順序 | 成果 |
|---|---|
| 1 | USB の配布構成を整理し、起動時の読出し確認を README に統合 |
| 2 | USB に管理情報を残さず、v0.3.0 から安全に更新 |
| 3 | 通常版でアプリ終了後に機器を再初期化し、一覧へ復帰 |
| 4 | 一覧から ELF を選択して実行し、再起動なしで次のアプリを起動 |
| 5 | QEMU 回帰試験と同一候補の実機受入 |
| 6 | 配布物の再現性確認、公開、ダウンロード照合 |

### USB の構成と互換性

```text
/
├── EFI/BOOT/BOOTX64.EFI
├── DOCS/
│   ├── LICENSE
│   ├── NOTICE
│   └── third_party/
├── README.TXT
└── AUTORUN.ELF             利用者が任意で追加
```

上図は配布側が管理する構成と自動起動ファイルを示す。利用者は他の ELF やデータも置ける。EFI 本体以外は製品名を避け、役割で命名する。旧名 `MUSHA.ELF` の自動起動は復活させない。配布 ZIP 内の manifest は維持する。

実行は同時に 1 本。C SDK と実験的 ABI を継続し、syscall は `query`、`log`、`exit` に限定する。終了しないアプリの強制終了は保証しない。

### 後続課題と対象外

- [既知の課題](open-issues-0.3.0.md) のうち Mac の過去のストレージ障害は、同一接続での v0.2.0 との比較と 7D00 復旧ログ採取を後続に残す。現行の受入構成で再発した場合は工程 5 で扱う。
- PM epoch による起動時間の常設表示、文書索引・履歴の全面再編、複数キーボード対応、例外ベクター 8 の追加調査は別途計画する。
- Rust ゲスト・Rust SDK、アプリ向け入力・ファイル・描画・通信 API、プリエンプション、CPU 時間制限、並行実行、ABI 固定、実機 NIC 通信、Mac 内蔵キーボードは対象外。

## English

**Implemented. Hardware acceptance pending.** The published baseline is v0.3.0. Follow the [six-step work plan in Japanese](work-plan-0.4.0.md) in order.

1. Move license material into `DOCS/` and use the generated `README.TXT` for startup verification.
2. Migrate v0.3.0 media using a package-only manifest. Preserve user files.
3. Return to the viewer after exit or a recoverable user fault. Attempt optional `AUTORUN.ELF` only once per boot.
4. Launch a selected ELF with Enter using the same checks. Run one application at a time.
5. Verify the candidate in QEMU and on hardware.
6. Reproduce the distribution, publish it and verify all downloads.

The experimental C ABI retains only `query`, `log` and `exit`. Rust guests, new application I/O, scheduling, time limits, ABI stabilization, physical NIC support and the Mac internal keyboard remain outside this release. Historical Mac storage investigation, permanent timing displays and a documentation overhaul are deferred. Regressions on accepted hardware still block release.
