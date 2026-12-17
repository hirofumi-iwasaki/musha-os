# Musha-OS v0.4.0 · USB アプリ実行環境

**公開前の候補です。** 公開済みの最新版は [v0.3.0](https://github.com/hirofumi-iwasaki/musha-os/releases/tag/v0.3.0) です。[検証結果](release-validation-0.4.0.md) と [実機受入](hardware-acceptance-0.4.0.md) を確認してください。

## 使い方

1. [C SDK](sdk.md) で Hello をビルドします。FAT32 または exFAT の対象媒体のルートに `HELLO.ELF` をコピーします。
2. 一覧でファイルを選び Enter を押します。起動時に一度だけ自動実行する場合は `AUTORUN.ELF` を置きます。通常文書は従来どおり閲覧できます。
3. 終了コードや回復可能なユーザー例外を確認したら、再表示された一覧から次の ELF を選べます。機器を再初期化するため選択位置はリセットされます。

## v0.3.0 からの変更

- 起動時に `README.TXT` の長さと内容を検査します。変更や削除は避けてください。ライセンス類は `DOCS/` に移動しました。
- [更新手順](distribution-usage.md) に従い、適用前に差分を確認してください。旧版の管理ファイルを外部に退避します。新しい manifest は更新 ZIP 内だけに保持します。
- アプリの終了後にアドレス空間を戻し、使用領域を消去します。DMA 停止を確認できなければ再利用せず停止します。

## 制約

実験版 ABI r1。C アプリは同時に 1 本で、利用可能な操作は `query`、`log`、`exit` です。読込み上限 16 MiB、期限 5 秒。無限ループには再起動が必要です。Mac 内蔵キーボード、Rust ゲスト、実機 NIC は今回の対象外です。

## English

**Unpublished candidate.** Build Hello with the [C SDK](sdk.md) and place `HELLO.ELF` in the root of the selected FAT32 or exFAT medium. Press Enter to launch a selected ELF, or use `AUTORUN.ELF` for one automatic launch at boot. After exit or a recoverable user fault the viewer returns with the result. Device discovery restarts and selection resets.

Keep `README.TXT` unchanged for startup verification. License material lives under `DOCS/`. The [updater](distribution-usage.md) recognizes the published v0.3.0 files, backs up replaced files outside the volume and keeps the manifest in the ZIP. Review the dry run before applying.

The [experimental ABI](application-abi.md) supports one C application at a time with query, log and exit. Reads are limited to 16 MiB and five seconds. An infinite loop requires reboot. Hardware acceptance and final CI remain pending.
