# v0.4.0 ローカル検証記録

**実装コミット** `5ae290f`。Linux x86-64、Rust 1.99.0、Debian Clang 19.1.7、UEFI x64。公開用ソースの SHA は各候補の `build-manifest.json` で確認する。証拠パスは開発環境内の保存先。実機・GitHub Actions の最終結果とは分けて扱う。

| 工程 | 確認した結果 | 手順・証拠 |
|---|---|---|
| 1 | 初回 FAT32 イメージの全12ファイルが期待値と一致。README は 1345 バイト、FNV-1a 64 は `F9B51F66C85CB6CB`。欠落、切詰め、同長改変の3例で読出し成功を出さずエラーを検出 | `tools/test-readme-qemu.py`、`out/readme-{missing,short,modified}/debug.log`、mtools 4.0.48 による抽出 |
| 2 | 公開 v0.3.0 ZIP を一時ディレクトリへ展開し、旧ツールの receipt と利用者ファイル3件を追加。差分確認で変化なし、適用後の管理ファイルと初回イメージの内容が一致、退避内容一致、再適用の差分なし。未知の変更、容量不足、中断・再試行は自動試験で確認 | `tools/test-distribution.py`、旧 ZIP SHA-256 `5850012731f1934e9fd0ef13c07732024318c5c7b27e1dd037a3944919b513b8` |
| 3 | 終了 0、42、ユーザーページフォルト後に一覧へ復帰。カーネル側の DMA 停止、ページ表復元、arena 消去の確認を経て再列挙。キーボードなしで自動起動から復帰処理へ移行。壊れた ELF は実行せず拒否 | `out/final4-*/report.json`、各ケースの `debug.log` |
| 4 | FAT32 は Hello → 別 ELF → Hello の終了値 0 → 42 → 0、例外後に別 ELF で 42。exFAT は Hello を自動・手動で連続実行。通常 EFI で Hello 画面を確認 | `out/final4-hello-fat32/`、`out/final4-hello-exfat/`、`out/reg4/normal-hello/` |
| 5 | Rust 276 件、Python 52 件、fmt、UEFI ライブラリ検査、依存ソース照合、SDK 検査、HID 2 シード各 100,000 件。通常 EFI の一覧 → 文書 → 一覧の画素が FAT32 と exFAT で一致。QEMU で ARP、ICMP、UDP 97 回と協調処理時 257 回を確認 | [候補版ワークフロー](../.github/workflows/release-candidate.yml)、`out/reg4/normal-fat32/result.json`、`out/reg4/norm-exfat/result.json` |

## 再検証

[作業計画](work-plan-0.4.0.md) の基本確認に続き、リポジトリ直下で実行する。出力先には未使用のディレクトリ名を指定する。

```bash
set -eu
cargo build --release --locked --target x86_64-unknown-uefi -p musha-boot --features external-elf-probe
for scenario in hello-fat32 hello-exfat exit-42 fault-pf malformed-bad-magic hello-no-keyboard
do
  python3 tools/smoke-external-elf.py --resume --case "$scenario" \
    --firmware-dir "$MUSHA_FIRMWARE_DIR" --output "out/verify-$scenario" \
    --efi target/x86_64-unknown-uefi/release/musha-boot.efi
done
python3 tools/test-readme-qemu.py --firmware-dir "$MUSHA_FIRMWARE_DIR" --usb-image out/check-040/debug.img
```

## 修正後の回帰確認

- 最初の復帰試験で一覧が使えず lwIP の再初期化も失敗した。機器停止後に旧カタログの予約を解放し、UDP とネットワークインターフェイスを終了して再登録した。連続起動で再試験した。
- 旧マーカー向けの 7 バイト分割読込みが長い README で試験用の遅延上限に達した。先頭セクターを 7 + 505 バイトに分割し、残りは 512 バイトずつ読んで要求数、全内容、EOF を照合した。FAT32、exFAT、別コントローラー、取消、切断、再オープン、タイムアウトで再試験した。
- 通常版確認の初回は USB 側の診断用 EFI が起動した。両方のドライブを通常版に揃え、画素一致、出力ログ 0 バイト、イメージ不変を確認した。

## 公開判定

[実機受入](hardware-acceptance-0.4.0.md)、macOS の仮想ディスク更新、最終候補の GitHub Actions が未確認。タグ、公開、公開後のダウンロード照合は保留。公開前に同一ソースの独立した2回のビルドを比較し、実機受入済み EFI と照合する。
