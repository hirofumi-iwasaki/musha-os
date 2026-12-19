# Musha-OS v0.4.1

## English

Developer preview · 2026-12-19 · [Source](https://github.com/hirofumi-iwasaki/musha-os/tree/v0.4.1) · [PR #8](https://github.com/hirofumi-iwasaki/musha-os/pull/8)

**Use the v0.4.1 drive ZIP to upgrade from either v0.3.0 or v0.4.0.** The original v0.4.0 ZIP lacked previous file hashes and could reject an unmodified v0.3.0 EFI. This release includes both sets of hashes. Modified or unknown managed files still stop the update.

### Upgrading

1. Back up your drive separately. Verify the downloaded files against `SHA256SUMS`. Keep the original ZIP intact because the updater reads its comment.
2. Follow the [distribution guide](https://github.com/hirofumi-iwasaki/musha-os/blob/v0.4.1/docs/distribution-usage.md) and review the dry run before applying changes. After an interruption, retain the backup and retry with a fresh backup path.
3. Use only trusted applications. The OS can launch a root `AUTORUN.ELF` automatically and write managed records under `SETTINGS/`. Use the arrow keys and Enter to open a file or launch an ELF in the viewer. Esc returns from text view. Q ends the session.

### Downloads

- `musha-os-0.4.1-x64.zip` contains the drive files for setup and updates.
- `musha-os-0.4.1-x64-qemu.img.gz` is a compressed virtual disk for QEMU only. **Do not flash it to physical media.**
- `musha-os-0.4.1-c-sdk.zip` and `musha-os-0.4.1-rust-sdk.zip` contain experimental development kits and samples. GitHub source archives contain source only.
- `build-manifest.json` records the source commit, toolchain and EFI digest.

### Verification and limits

[Tag CI](https://github.com/hirofumi-iwasaki/musha-os/actions/runs/50445384203) and the [distribution workflow](https://github.com/hirofumi-iwasaki/musha-os/actions/runs/50445382903) cover migration from both published ZIPs in temporary directories, interruption and retry, user data preservation, macOS virtual FAT32 updates on Basic Data and ESP, and QEMU application recovery including 20 alternating launches. The patch also improves BLE event diagnostics and tests I218 PHY retry.

**Physical hardware acceptance remains incomplete.** Actual USB upgrades, recovery, settings persistence and device compatibility still need verification. Bluetooth reconnection is under investigation. Start with QEMU. See the [test plan](https://github.com/hirofumi-iwasaki/musha-os/blob/v0.4.1/docs/validation-0.4.1.md).

## 日本語

開発者プレビュー · 2026年12月19日 · [ソース](https://github.com/hirofumi-iwasaki/musha-os/tree/v0.4.1) · [PR #8](https://github.com/hirofumi-iwasaki/musha-os/pull/8)

**v0.3.0とv0.4.0のどちらから更新する場合も、v0.4.1のドライブ用ZIPを使ってください。** 公開済みのv0.4.0 ZIPには旧版ハッシュがなく、正規のv0.3.0 EFIが拒否される問題がありました。今回は両版のハッシュを収録しました。改変された管理ファイルや未知の管理ファイルがあれば、引き続き更新を停止します。

### 更新手順

1. 別媒体にバックアップを取り、取得したファイルを `SHA256SUMS` と照合してください。更新ツールはZIPコメントを読むため、元のZIPをそのまま保持してください。
2. [配布手順](https://github.com/hirofumi-iwasaki/musha-os/blob/v0.4.1/docs/distribution-usage.md)に従い、事前確認の結果を見てから適用します。中断した場合はバックアップを保持し、再試行時は別の保存先を指定します。
3. 信頼できるアプリだけを使ってください。OSはルートの `AUTORUN.ELF` を自動起動し、`SETTINGS/` に管理データを書き込む場合があります。ビューアーでは矢印キーとEnterでファイル閲覧・ELF起動、Escでテキスト表示から一覧に戻り、Qで終了します。

### 配布物

- `musha-os-0.4.1-x64.zip` は初期配置・更新用のファイル一式です。
- `musha-os-0.4.1-x64-qemu.img.gz` はQEMU専用の圧縮仮想ディスクです。**実際のUSB媒体には書き込まないでください。**
- `musha-os-0.4.1-c-sdk.zip` と `musha-os-0.4.1-rust-sdk.zip` は実験版の開発キットとサンプルです。GitHubのソースアーカイブにはソースのみが含まれます。
- `build-manifest.json` にソースコミット、ツールチェーン、EFIハッシュを記録しています。

### 検証と制限

[タグのCI](https://github.com/hirofumi-iwasaki/musha-os/actions/runs/50445384203)と[配布ワークフロー](https://github.com/hirofumi-iwasaki/musha-os/actions/runs/50445382903)では、両旧版ZIPからの一時ディレクトリ上の移行、中断・再試行、利用者データ保持、macOS仮想ディスクのBasic Data・ESP上のFAT32更新、QEMUでの20回交互起動とアプリ復帰を検証しました。BLEのイベント診断を強化し、I218 PHYの再試行試験も追加しました。

**実機受入は未完了です。** 実USBの更新・復旧、設定の永続化、各デバイスの互換性は実機確認が必要です。Bluetoothの再接続は引き続き調査中です。まずQEMUでお試しください。[試験計画](https://github.com/hirofumi-iwasaki/musha-os/blob/v0.4.1/docs/validation-0.4.1.md)
