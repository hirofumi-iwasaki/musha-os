# v0.4.0 統合計画 / Integration plan

Base commit [8da2e76](https://github.com/hirofumi-iwasaki/musha-os/commit/8da2e7685acfe49eaa709ad738521d8ea095095e) retains the [approved scope](release-scope-0.4.0.md). [PR #5](https://github.com/hirofumi-iwasaki/musha-os/pull/5) stays on hold. The six checks below apply to the integrated candidate. Physical acceptance and release remain pending.

既存の17目標と[工程順](work-plan-0.4.0.md)を維持し、PR #5 の6工程を以下の受入項目に対応させる。両系統の一括マージは行わない。PR #5 の配布物・試験結果は引き継がない。

| 受入項目 | 統合方針と確認方法 |
|---|---|
| 1. USB構成と起動 | 既存の DOCS、README.TXT、SETTINGS を維持。新規イメージと ZIP の管理対象を比較し、smoke-startup-marker.py で改変・切詰め・欠落の拒否を確認する。 |
| 2. USB更新 | 同じ schema 3 / layout 2 でも PR #5 の previous と既存の previous_hashes は非互換。既存の empty_directories と復旧処理を維持。test-distribution.py と macOS の test-partition-roundtrip.py で更新前後の利用者ファイルと復旧を確認する。 |
| 3. アプリ復帰 | 既存の Reader::viewer と再マウントを利用。api/tests/bootfile.rs で古いIDの拒否と未完了読出しの破棄を確認。下記の2ケースをCIに追加する。 |
| 4. 回帰試験 | Rust、配布ツール、SDK、QEMU を再実行する。LANは有効、UDP echo は明示指定時のみ。既存のBluetooth保留、T2やRealtekの対応範囲を維持し、実機対応済みとは扱わない。 |
| 5. 実機受入 | [実機記録](hardware-acceptance-0.4.0.md)に候補のコミット・EFIハッシュ・機種・媒体・起動ログを追記。新規起動、更新後の設定保持、連続起動、障害後の操作と周辺機器を確認し、未確認項目を残す。 |
| 6. 公開判定 | クリーンな同一コミットから通常版を2回生成し compare-candidates.py --mode same-source で比較。CIと実機受入の記録を確認してから main 統合と公開を判断する。 |

## Mixed ELF recovery / 異なるELFの連続起動

Run from the repository root with QEMU and firmware configured. Use a new output directory on each run.

```sh
cargo build --locked --release --target x86_64-unknown-uefi -p musha-boot --features external-elf-probe
python3 tools/smoke-external-elf.py --case mixed-return \
  --efi target/x86_64-unknown-uefi/release/musha-boot.efi \
  --firmware-dir "$MUSHA_FIRMWARE_DIR" --output out/qemu-mixed-return
```

- **aba** — AUTORUN.ELF → SECOND.ELF → AUTORUN.ELF の終了値が 0 → 42 → 0 になる。
- **fault-next** — AUTORUN.ELF がページフォルト（ベクタ14）で終了し、SECOND.ELF が42で正常終了する。

各ケースは同一VM内で行う。アプリ名、DMA停止、ファイル識別子解放、アリーナ消去、再マウント、一覧再表示、媒体のハッシュ不変を確認する。出力先の各サブディレクトリに report.json と debug.log を保存する。診断用EFIによる試験であり、通常版の実機受入は別途行う。
