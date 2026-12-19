# Musha-OS v0.4.1

## English

[v0.4.1](https://github.com/hirofumi-iwasaki/musha-os/releases/tag/v0.4.1) was published on 2026-12-19 from `13088d7`. All six downloads matched the tagged build. The disk image is for QEMU only.

### Updating

The published v0.4.0 ZIP has no previous hashes. The optional updater therefore rejects an original v0.3.0 EFI. The v0.4.1 packager includes [the catalog](../tools/previous-hashes.json) by default, including when reusing a verified EFI. Additional trusted packages extend it. The normal installer still rejects modified managed files. Use a separate host backup, keep the original ZIP comment and start with a dry run. See [distribution usage](distribution-usage.md).

Put the original musha-os-v0.3.0-x64-files.zip and musha-os-0.4.0-x64.zip in out/041/history. From the repository root run the following test against the built candidate.

```sh
python3 tools/test-upgrade-history.py out/041/history dist/041-a/musha-os-0.4.1-x64.zip
```

The test checks both pinned SHA-256 values before reading either ZIP, reconstructs the catalog and compares it with the candidate. It exercises temporary directories only. It checks refusal of modified EFI files, interruption after one replacement, backups, retry, unchanged application/configuration/pairing data and a second update with no changes. When supporting another release, review the new ZIP digest and regenerate the catalog with distribution.previous_catalog using all verified inputs.

### Software checks and remaining work

- The host suite covers short FAT32 and exFAT media, truncated ELF headers and ABI notes, invalid tails in a 4 KiB config, I218 PHY retry and late BLE events after a timeout.
- The original r1 contract remains in place. Experimental r2 enables time, wait and input with permissions. Build both r2 samples from the repository root with the commands below. From an extracted archive use the commands in its README.
- QEMU coverage includes 20 alternating ELF launches, recovery after a page fault, C and Rust r2 keyboard samples, protected settings and partial metadata write recovery on 4096-byte sectors. The QEMU NIC tests exercise e1000e. Real I218, Realtek, T2 and BLE hardware still need independent checks.
- During a BLE encryption wait, `events-after-accept` counts complete HCI frames after command acceptance. Zero means no later frame was observed. A nonzero count alone cannot confirm encryption. Collect the wait and terminal lines together on the next physical retry.
- The [unsafe inventory](unsafe-inventory-0.5.0.md) is historical. It recorded 426 of 472 blocks in musha-boot. This patch adds no unsafe code. Review device DMA ownership and application memory lifetimes first in a future audit. One duplicate divergent exit call was removed. The remaining unused-code warnings concern optional paths and helpers.
- [macOS CI](https://github.com/hirofumi-iwasaki/musha-os/actions/runs/50445382903) passed the [virtual disk test](../tools/test-partition-roundtrip.py) on Basic Data and ESP. Physical boot, USB updates, backup restoration, persistence, input and networking still require hardware verification.

```sh
python3 tools/check-sdk.py --c-only --abi-revision 2 --source sdk/tests/io-c.c --output out/ci/sdk-c-r2
python3 sdk/tools/build-rust.py --r2 --output out/ci/sdk-rust-r2
```

## 日本語

[v0.4.1](https://github.com/hirofumi-iwasaki/musha-os/releases/tag/v0.4.1) は2026年12月19日に `13088d7` から公開しました。全6ファイルを再取得してタグ版との一致を確認しました。ディスクイメージはQEMU専用です。

### 更新方法

公開済みv0.4.0 ZIPには旧版ハッシュがなく、差分更新ツールが正規のv0.3.0 EFIを拒否します。v0.4.1では検証済みEFIの再利用時も含め[ハッシュ一覧](../tools/previous-hashes.json)を自動で収録します。追加の信頼済みZIPを指定しても既存履歴を保持します。管理ファイルが改変されていれば停止します。ZIPコメントを残し、別媒体にバックアップを確保して事前確認から始めます。[配布手順](distribution-usage.md)を参照してください。

正規のmusha-os-v0.3.0-x64-files.zipとmusha-os-0.4.0-x64.zipをout/041/historyに置き、リポジトリのルートから実行します。

```sh
python3 tools/test-upgrade-history.py out/041/history dist/041-a/musha-os-0.4.1-x64.zip
```

両ZIPのSHA-256を固定値と照合してから一覧を再生成し、候補の収録内容と比較します。一時ディレクトリでEFI改変拒否、1ファイル置換後の中断、バックアップ、再試行、アプリ・設定・ペアリング情報の保持、再適用時の変更ゼロを確認します。次回の更新対象追加時は新しいZIPのハッシュを確認し、検証済みの全入力からdistribution.previous_catalogで一覧を再生成します。

### 自動試験と残作業

- ホスト試験はFAT32・exFATの容量不足、ELFヘッダーとABI NOTEの切詰め、4 KiB設定末尾の異常、I218 PHY再試行、タイムアウト後のBLE遅延イベントを検証します。
- r1の仕様を維持します。実験版r2では権限に応じて時刻・待機・入力を使えます。リポジトリからのビルドは下記、配布SDKの展開後は同梱READMEを使います。
- QEMUでは2本のELFの交互起動20回、ページフォルト復帰、C・Rustのr2キー入力、設定の書込み保護、4096バイトセクターでの管理情報の部分書込みからの復旧を検証します。仮想NICはe1000eです。I218、Realtek、T2、BLEの実機試験は別途必要です。
- BLE暗号化待ちの `events-after-accept` はコマンド受理後に観測した完全なHCIイベント数です。0なら後続イベント未観測です。値が正でも暗号化成功とは判断できません。次の実機試験では待機中と終了時のログを一緒に記録します。
- [過去のunsafe棚卸し](unsafe-inventory-0.5.0.md)では472ブロック中426がmusha-bootに集中していました。今回unsafeの追加はありません。次の監査はDMA所有権とアプリ用メモリーの寿命を優先します。終了処理の重複呼出しを除去しました。オプション機能や補助処理に未使用警告が残ります。
- [macOS CI](https://github.com/hirofumi-iwasaki/musha-os/actions/runs/50445382903)でBasic Data・ESP両方の[仮想ディスク試験](../tools/test-partition-roundtrip.py)に合格しました。実機起動、USB更新、バックアップ復元、設定保持、入力、通信は実機確認が必要です。

```sh
python3 tools/check-sdk.py --c-only --abi-revision 2 --source sdk/tests/io-c.c --output out/ci/sdk-c-r2
python3 sdk/tools/build-rust.py --r2 --output out/ci/sdk-rust-r2
```
