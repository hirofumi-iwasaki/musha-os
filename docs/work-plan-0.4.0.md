# v0.4.0 作業計画・受入チェックリスト

[確定方針](release-scope-0.4.0.md) ｜ [前版の公開記録](release-notes-0.3.0.md) ｜ [前版の実機記録](hardware-acceptance-0.3.0.md)

工程 1〜4 の実装とローカル試験を実施。工程 5 の実機受入と最終 CI は未完了。工程 6 は公開前の候補作成まで進行中。[検証記録](release-validation-0.4.0.md) と [実機判定表](hardware-acceptance-0.4.0.md) を参照。番号順に進め、各工程の判定欄にコミット、実行コマンド、結果、証拠の保存先を追記してからチェックする。前版の試験結果は引き継がない。工程 1 と 2 は同じ配布形式を扱い、両方が完了するまで移行用 ZIP を配布しない。

## 1. USB 構成と起動確認の統合

**対象**　`tools/distribution.py`、`tools/build-usb.py`、`tools/make-usb-image.py`、`tools/prepare-release.py`、`tools/deploy-image.py`、`boot/build.rs`、`boot/src/xhci/usb/`、`boot/src/app.rs`、`api/src/`。

1. 配布パスの定義を共有し、ライセンス一式を階層ごと DOCS に移す。新規イメージと更新 ZIP の展開後の管理対象を一致させる。利用者の ELF は同梱しない。
2. `usb_readme(version)` を生成元にする。ASCII、CRLF、1〜4095 バイトを検査し、同じバイト列からビルド時に長さと既存方式のハッシュを算出する。版やテンプレート変更時に再生成する。ビルド後の EFI ハッシュを本文に含めない。
3. 起動確認をルートの README に切り替える。旧 16 バイト固定の前提を除き、セクター境界をまたぐ読出しを検証する。欠落、切詰め、同長の改変を成功扱いしない。
4. `tools/make-exfat-fixture.py`、FS テスト、QEMU の期待値、配布手順を更新する。旧名は移行試験と履歴に残す。固定ハッシュの変更時は内容差分も確認する。

- [x] **ローカル確認済み**　新規イメージと ZIP のパス・内容が一致。FAT32 と exFAT の正常・異常試験が通り、QEMU で両形式の正常読出しを確認。実機確認は工程 5 に記録。

## 2. USB 更新ツールの改修

**対象**　`tools/update-usb.py` の `update`、`tools/distribution.py` の `make_zip` と `read_zip`、`tools/test-distribution.py`、`tools/test-release-package.py`、[利用手順](distribution-usage.md)。

1. ZIP 内だけに現行管理ファイルのパス・SHA-256、公開済み v0.3.0 の既知ハッシュ、廃止パスと旧ハッシュを保持する。旧版の値は検証済み配布物から取る。旧ルートのライセンス類は個別に列挙し、ディレクトリを一括削除しない。
2. 書込み前に ZIP 全体と対象ボリュームを検証する。重複、大小文字の衝突、パス逸脱、シンボリックリンクを拒否する。旧 USB の manifest を更新許可の根拠にしない。

| USB の状態 | 処理 |
|---|---|
| 現行と一致 | スキップ |
| 新しい配置先が空 | 追加 |
| 既知の旧版と一致 | 外部に退避して更新。廃止対象は新配置の検証後に撤去 |
| 旧 `update-manifest.json`、`DIAGNOSE.TXT` | 既知の旧版のみ退避・撤去。再生成しない |
| 管理パスに未知の内容・種類の衝突 | 変更前に中止し、該当パスを表示 |
| 管理外のファイル・利用者の ELF | 保持。バックアップ復元時にも上書きしない |

3. 既定の差分表示では書き込まない。適用時は媒体外の退避先に変更履歴を残し、書込み後に再読出しする。途中失敗時は完了済み操作と復元方法を表示する。
4. 一時ディレクトリと仮想 USB イメージで旧版移行、再適用、利用者改変、容量不足、途中失敗からの復元を試す。利用者ファイルの前後のハッシュを比較する。

- [x] **ローカル確認済み**　移行後の管理内容が新規作成と一致。再適用時の変更は 0 件。USB に管理用状態ファイルが残らず、未知の内容を上書きしない。

## 3. アプリ終了後のビューアー復帰

**対象**　`boot/src/runtime.rs`、`external.rs`、`ring3.rs`、`ring3/lifecycle.rs`、`memory.rs`、`appconsole.rs`（いずれも boot/src 配下）。

1. C3 の固定試験と実 ELF の実行経路を照合する。通常版で呼出し元に終了コードまたは回復可能なユーザー例外を返す。カーネル例外は既存の停止経路に残す。
2. 自動起動の試行済み状態を機器の再初期化を越えて保持する。終了結果をアプリ領域外へ保存し、復帰後に表示する。自動起動の再試行ループを防ぐ。
3. 未完了 I/O を整理し、DMA 停止を確認するまで対象メモリを再利用しない。CPU 状態とページ表を復元し、アプリ用 arena を消去する。復元や停止の確認に失敗したら診断を表示して停止する。
4. USB・入力・ストレージ等を再初期化し、古いハンドルを捨てて再列挙する。媒体が抜かれた場合は利用不可を表示する。キーボードなしでも終了結果を確認できるようにする。

- [x] **ローカル確認済み**　QEMU で終了 0、非 0、回復可能な例外の各ケースが一覧へ戻る。停止失敗時の再利用禁止、領域消去、自動実行が各起動 1 回であることをログで確認。

## 4. ビューアーからの ELF 起動

**対象**　`viewer/src/lib.rs`、`boot/src/app.rs`、`boot/src/runtime.rs`、`boot/src/external.rs`、`boot/src/ring3/elf.rs`、`tools/smoke-viewer.py`、`tools/smoke-ring3-elf.py`。

1. 一覧で通常ファイルの拡張子を大小文字を区別せず判定する。Enter で ELF は起動要求を返し、通常文書は従来どおり閲覧する。読込み中の二重起動を防ぐ。
2. 起動元だけを区別し、サイズ上限、ELF 形式、ABI、セグメントと実行権限の検査は自動起動と共有する。選択後の媒体交換や読出し失敗では実行せず、理由を表示する。
3. 工程 3 の復帰処理を共有する。復帰後の手動再実行を許可し、前のファイル位置や入力イベントを次のアプリへ渡さない。

- [x] **ローカル確認済み**　自動起動あり・なし、キーボードなしの自動起動、手動 A → B → A、例外後の正常起動、破損 ELF の拒否、文書閲覧を確認。FAT32 と exFAT の双方で選択起動を試す。

## 5. 回帰試験と実機受入

**対象**　[候補版 CI](../.github/workflows/release-candidate.yml)、`tools/smoke-*.py`、[実機記録テンプレート](hardware-test-record-template.md)。試験前に候補の版表示を v0.4.0 に揃え、ソースと通常版 EFI を固定する。結果は工程実施時に `docs/release-validation-0.4.0.md` と `docs/hardware-acceptance-0.4.0.md` に記録する。

Rust と UEFI ターゲットは `rust-toolchain.toml` に合わせる。以下はローカルでの基本確認。QEMU とファームウェアを用意し、`MUSHA_FIRMWARE_DIR` を設定する。通常版とログ出力版の混同を避けるため、イメージ生成時に EFI を明示する。

```bash
set -eu
cargo fmt --all -- --check
cargo test --locked --workspace --exclude musha-boot
cargo check --locked --target x86_64-unknown-uefi --lib -p musha-bce -p musha-input -p musha-fs
for suite in smoke-qemu-checks exfat-fixture usb-image usb-build release-package distribution
do
  python3 "tools/test-$suite.py"
done
python3 tools/check-sdk.py
mkdir -p out/check-040
cargo build --locked --release --target x86_64-unknown-uefi -p musha-boot --target-dir out/check-040/normal
cargo build --locked --release --target x86_64-unknown-uefi -p musha-boot --features qemu-debug --target-dir out/check-040/debug
python3 tools/make-usb-image.py out/check-040/debug.img --efi out/check-040/debug/x86_64-unknown-uefi/release/musha-boot.efi
python3 tools/smoke-qemu.py --firmware-dir "$MUSHA_FIRMWARE_DIR" --usb-image out/check-040/debug.img
python3 tools/smoke-network.py --firmware-dir "$MUSHA_FIRMWARE_DIR" --usb-image out/check-040/debug.img
```

| 試験先 | 合格条件 |
|---|---|
| 候補版 CI | 既存の USB・ハブ・入力・通信・ファイル・例外・SDK 試験に工程 1〜4 の新規ケースを追加し、全件合格 |
| Ryzen 7、NUC5 | 通常版で各冷間起動 3 回、再起動 1 回。README 読出し、Hello 終了、一覧復帰、連続起動を記録 |
| MacBook Pro 2018 | 前版の Basic Data 構成と外付けキーボードで起動、USB 読出し、Hello、一覧復帰と再実行を確認 |
| 媒体 | 実機で FAT32 と exFAT の読出しを確認。新規 USB と旧版からの更新 USB を比較し、利用者 ELF の保持を確認 |

- [ ] **完了条件**　試験ごとにソース SHA、通常版・診断版の区別、EFI の SHA-256、機種、接続構成、ログまたは写真、結果を記録。未実施は合格に数えない。回帰があれば該当工程に戻し、修正候補で再検証する。

## 6. リリース準備・公開

**対象**　`VERSION`、`README.md`、[SDK](sdk.md)、[配布方針](release-distribution-policy.md)、`tools/prepare-release.py`、`tools/draft-release.py`、候補版 CI。

1. 工程 5 の候補と版表示を照合する。リリースノート、既知の制約、USB 更新・復元手順、C SDK の起動例を日英で更新する。
2. 工程 5 合格後、同じソース・ツールチェーン・設定で独立した空の出力先に 2 回ビルドする。通常版 EFI、初回イメージ、更新 ZIP、SDK、配布対象全件のハッシュを比較する。診断用 feature の混入を検査する。
3. 実機受入済み EFI と公開候補をバイト比較する。差があれば公開を止め、実行物が変わった場合は工程 5 を再実施する。文書のみの変更でも最終 CI と配布物差分を記録する。
4. 最終 CI 成功と配布物一致を確認してから、検証したコミットに v0.4.0 タグを付ける。検証済みファイルをそのまま公開し、旧リリースは保持する。
5. 公開した全ファイルを再ダウンロードして SHA-256 と件数を照合する。タグ、コミット、CI URL、検証結果をリリースノートへ追記する。

- [ ] **完了条件**　タグとビルド元が一致し、全配布物が検証済み候補と一致。利用手順から新規作成・移行・連続起動まで追える。
