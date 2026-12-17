# Musha-OS v0.4.0

## English

Developer preview · 2026-12-17 · [Source](https://github.com/hirofumi-iwasaki/musha-os/tree/v0.4.0) · [Downloads](https://github.com/hirofumi-iwasaki/musha-os/releases/tag/v0.4.0)

**Physical hardware acceptance is incomplete.** Start with QEMU. Back up USB data before experimenting. Booting can execute a user-supplied `AUTORUN.ELF` and write OS-owned records under `SETTINGS/`. Use trusted applications only.

### What changed

- Launch another ELF from the viewer after an exit or a recovered application fault. Startup configuration and boot logs help diagnose device selection.
- Try the experimental C and Rust SDKs. ABI r2 adds time, wait and input services. Compatibility may change.
- Wired networking defaults to enabled on supported hardware. UDP echo requires explicit opt-in. Bluetooth pairing and reconnect, Realtek networking and Apple T2 support remain experimental or incomplete.

### Downloads and controls

- `musha-os-0.4.0-x64-qemu.img.gz` contains a 64 MiB virtual disk. Decompress for QEMU only. Never flash this image to physical media.
- `musha-os-0.4.0-x64.zip` contains the drive files for initial setup and updates. Keep the original ZIP for the optional updater. Physical installation, recovery and in-place upgrades from v0.3.0 are unverified. See [distribution instructions](distribution-usage.md).
- `musha-os-0.4.0-c-sdk.zip` and `musha-os-0.4.0-rust-sdk.zip` provide development kits and samples. GitHub source archives contain source only.
- Verify downloads with `SHA256SUMS`. See `build-manifest.json` for the exact source commit, build environment and EFI digest.

Use an x64 UEFI system with GOP, xHCI and a USB keyboard. Select a root file with the arrow keys. Enter opens a file or launches an ELF. Esc returns from text view. Q ends the viewer session.

### Validation

[Integration CI](https://github.com/hirofumi-iwasaki/musha-os/actions/runs/50160410093) passed host, SDK and QEMU tests including FAT32/exFAT, invalid startup markers, exit codes 0 → 42 → 0 and page fault → 42. Physical boot, settings persistence, USB updates, networking and peripherals still need [hardware verification](hardware-acceptance-0.4.0.md). [Development record](development-record-0.4.0.md)

## 日本語

開発者プレビュー · 2026年12月17日 · [ソース](https://github.com/hirofumi-iwasaki/musha-os/tree/v0.4.0) · [ダウンロード](https://github.com/hirofumi-iwasaki/musha-os/releases/tag/v0.4.0)

**実機受入は未完了です。** まずQEMUでお試しください。USBを使う前にデータをバックアップしてください。起動時に利用者が配置した `AUTORUN.ELF` が実行され、OSが `SETTINGS/` に管理データを書き込む場合があります。信頼できるアプリだけを使用してください。

### 主な変更

- アプリの終了後や障害からの復帰後に、ビューアーから別のELFを起動できます。起動設定とログでデバイスの選択状況を確認できます。
- C・Rust SDKを試せます。実験版ABI r2に時刻・待機・入力機能を追加しました。互換性は今後変わる可能性があります。
- 対応機器では有線LANが既定で有効です。UDPエコーは明示的に設定した場合のみ有効です。Bluetoothのペアリングと再接続、Realtek LAN、Apple T2への対応は実験段階または未完成です。

### 配布物と操作方法

- `musha-os-0.4.0-x64-qemu.img.gz` は64 MiBの仮想ディスクです。展開してQEMUでのみ使用し、実機の媒体には書き込まないでください。
- `musha-os-0.4.0-x64.zip` は初期配置・更新用のファイル一式です。更新ツールには元のZIPを使用します。実機への導入・復旧とv0.3.0からの上書き更新は未検証です。[配布物の利用手順](distribution-usage.md)を参照してください。
- `musha-os-0.4.0-c-sdk.zip` と `musha-os-0.4.0-rust-sdk.zip` は開発キットとサンプルです。GitHubのソースアーカイブにはソースのみが含まれます。
- `SHA256SUMS` でダウンロードを照合してください。ソースコミット、ビルド環境、EFIハッシュは `build-manifest.json` に記載しています。

x64 UEFI、GOP、xHCI、USBキーボードが必要です。矢印キーでルートのファイルを選び、Enterで閲覧またはELF起動、Escでテキスト表示から一覧に戻り、Qでビューアーを終了します。

### 検証状況

[統合CI](https://github.com/hirofumi-iwasaki/musha-os/actions/runs/50160410093)でホスト、SDK、QEMUの試験に合格しました。FAT32・exFAT、起動確認ファイルの異常、終了値0 → 42 → 0、ページフォルト → 42を確認しています。起動、設定の永続化、USB更新、ネットワーク、周辺機器の[実機確認](hardware-acceptance-0.4.0.md)は未完了です。[開発時の記録](development-record-0.4.0.md)
