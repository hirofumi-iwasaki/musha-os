# Musha-OS

## English

**v0.4.0 developer preview — Launch multiple applications in one session**

[v0.4.0 downloads](https://github.com/hirofumi-iwasaki/musha-os/releases/tag/v0.4.0) · [Release notes](docs/release-notes-0.4.0.md) · [Release scope](docs/release-scope-0.4.0.md) · [C SDK](docs/sdk.md)

Build a C program with the SDK, copy it to the USB as `AUTORUN.ELF`, and Musha-OS runs it at Ring 3 and shows its output. The ABI is experimental and may change. Hardware acceptance passed on NUC5, Ryzen 7 and MacBook Pro 2018. USB read and Hello succeeded on the accepted Mac configuration; older Mac storage failures remain unexplained, and its internal keyboard is unsupported. See [known issues](docs/open-issues-0.3.0.md).

Physical acceptance is incomplete. Start with QEMU and only use trusted ELF files.

Musha-OS is a thin bare-metal execution environment based on x86-64 / UEFI.
It aims to make use of older PCs and provide applications with a display, input,
USB storage, wired networking, and a RAM region they can use freely.

The oldest hardware reference is the Intel NUC5i5RYH / RYK; the comparison machine
is the NUC8 (NUC8i5BEH). The goal is to boot the same USB image in QEMU and on both machines.

The implementation primarily uses Rust (`no_std`), with C for lwIP and assembly
for operations such as switching CPU execution state.

### What starts after boot

Musha-OS initializes its runtime, then automatically runs built-in checks and one application.

1. **OS startup:** boot from UEFI, select the largest GOP mode, and initialize memory, CPU state, timers, and the runtime.
2. **Checks:** test RAM and discover USB controllers and connected devices. These checks progress cooperatively with application execution.
3. The kernel validates and launches a root `AUTORUN.ELF` once if present. On normal exit or a recoverable fault, it clears application memory and restarts the read-only viewer. Select another ELF with the arrow keys and press Enter. If safe device shutdown cannot be confirmed, restart the computer.

The boot log uses the repository VERSION. `Hello Musha-OS!` is sample program output.
Connect an external USB keyboard to operate the viewer. Q ends the application session; restart to use it again.
See the [application guide](docs/external-app.md), [SDK](docs/sdk.md), [viewer guide](docs/file-viewer.md) and [diagnostic screen guide](docs/hardware-diagnostics.md).

### Downloads and USB updates

Use the v0.4.0 x64 ZIP for drive files. The compressed disk image is for QEMU only. C and Rust SDKs are available separately. See the [release notes](docs/release-notes-0.4.0.md) for checksums and limitations.

[GitHub Releases](https://github.com/hirofumi-iwasaki/musha-os/releases) provides OS binaries. GitHub's **Source code** archives contain source only.
The [v0.4.1 development branch](docs/validation-0.4.1.md) enables file updates from the original v0.3.0 and v0.4.0 packages. The published v0.4.0 ZIP lacks the previous file hashes. Keep a separate backup and check the [update instructions](docs/distribution-usage.md) before changing any media. Physical migration remains unverified.

See [macOS](docs/usb-install-macos.md), [Windows](docs/usb-install-windows.md), [Linux](docs/usb-install-linux.md), and [recovery and limitations](docs/distribution-usage.md).
Windows/Linux device adapters remain unimplemented. Unsigned EFI requires appropriate Secure Boot settings. Internal Mac keyboard support remains optional and unavailable.

### Files on this drive

| Path | Purpose |
|---|---|
| `EFI/BOOT/BOOTX64.EFI` | Musha-OS itself; do not rename |
| `AUTORUN.ELF` | Your optional program, added by you |
| `README.TXT` | Startup marker and quick start. Keep the original bytes. |
| `DOCS/` | Guides, licenses and notices |
| `SETTINGS/` | User configuration and OS-owned records |

Boot with x64 UEFI, GOP, xHCI, an external USB keyboard and Secure Boot off. The OS can write managed records under SETTINGS. The updater reads metadata from the original ZIP comment.

### Historical v0.3.0 validation

The external application path, kernel console, shared display grid, GOP mode selection and Basic Data partition type are part of the v0.3.0 normal build. The [C1](docs/ring3-prototype.md), [C2](docs/ring3-elf.md) and [C3](docs/ring3-lifecycle.md) probes remain opt-in; returning to the OS after application exit is not a normal-build feature. The [ABI](docs/application-abi.md) is experimental candidate r1. Rust guest execution, practical application I/O (input, files, display commands, network) and physical NIC networking remain pending. See [policy](docs/boot-readiness-policy.md), [validation](docs/boot-api-validation.md) and [open issues](docs/open-issues-0.3.0.md).

Hardware acceptance: NUC5 three normal cold boots plus one existing diagnostic D8=0 observation under the owner-approved criterion; Ryzen three cold boots and one hot reboot; MacBook Pro 2018 three cold boots. Repetition counts are owner-reported, with individual runs recorded on video. Cold boots used at least 10 seconds powered off (NUC5 AC unplugged; Ryzen/Mac AC connected). Final CI and runtime equivalence passed on `04a470a`. See [hardware acceptance](docs/hardware-acceptance-0.3.0.md) and [release notes](docs/release-notes-0.3.0.md).

### Policy and hardware documentation

#### Current policies and specifications

- [v0.3.0 release scope](docs/release-scope-0.3.0.md)
- [v0.3.0 hardware acceptance](docs/hardware-acceptance-0.3.0.md)
- [Release writing and publication rules](docs/release-editorial-policy.md)
- [Device support matrix (development draft)](docs/device-support.md)
- [SETTINGS ownership and record format](docs/settings.md)
- [v0.4.0 LAN integration plan](docs/lan-plan-0.4.0.md)
- [I218-V Rust port plan](docs/i218-rust-port-plan.md)
- [Experimental I218 PHY probe](docs/i218-phy-probe.md)
- [Multi-controller and hub implementation plan](docs/usb-multi-controller-hub-plan.md)
- [Multi-controller USB diagnosis](docs/usb-controller-diagnosis.md)
- [Hardware diagnostics](docs/hardware-diagnostics.md)
- [Hardware test record template](docs/hardware-test-record-template.md)
- [Memory attribute policy](docs/memory-attribute-policy.md)
- [ACPI firmware-table read policy](docs/acpi-read-policy.md)
- [Latest physical hardware verification status](docs/hardware-verification-status.md)
- [Distribution policy](docs/release-distribution-policy.md)
- [Boot readiness policy](docs/boot-readiness-policy.md)
- [External application ABI](docs/application-abi.md)
- [C SDK](docs/sdk.md)
- [External applications](docs/external-app.md)
- [v0.3.0 open issues](docs/open-issues-0.3.0.md)
- [Development and build instructions](docs/development.md)
- [Test USB build](docs/test-usb-build.md)

#### Historical records

- [v0.3.0 release notes](docs/release-notes-0.3.0.md)
- [v0.2.0 release notes](docs/release-notes-0.2.0.md)
- [MI68 release preparation](docs/mi68-release-preparation.md)
- [Preparation results](docs/mi68-preparation-results.md)
- [v0.1.0 release notes](docs/release-notes-0.1.0.md)
- [Work plan before hardware arrival](docs/pre-hardware-work-plan.md)
- [Musha-OS baseline policy 0.1.0](docs/policy-v0.1.md)
- [0.1.0 architecture design](docs/design-0.1.0.md)
- [Future architecture: Ring 3 application isolation](docs/future-design.md)
- [0.1.0 implementation plan and design completion criteria](docs/implementation-plan-0.1.0.md)
- [H3 hardware USB diagnostics plan](docs/usb-h3-diagnostics-plan.md)
- [Mac early memory diagnostics](docs/mac-memory-diagnostics.md)
- [Ryzen H4 hardware results](docs/ryzen-h4-hardware-results.md)
- [ACPI timer diagnosis plan](docs/acpi-timer-diagnostics-plan.md)

### Repository layout

```text
boot/         UEFI boot, runtime and driver integration (musha-boot)
platform/     Boot state and diagnostic records
memory/       Page tables, arena and ELF validation
xhci/         xHCI, USB and BOT
fs/           FAT32, exFAT and GPT
api/          Internal application API, stream files and bootfile
viewer/       Read-only file viewer
framebuffer/  GOP rendering and console
input/        Input source selection
net/          lwIP and I218 port (only QEMU 82574 implemented)
bce/          T2 BCE model (not connected)
sdk/          C SDK: ABI schema, crt0, libmusha and samples
tools/        Image creation, deployment, QEMU tests and release preparation
docs/         Policies, specifications, release and hardware records
```

### Development and publication

The default branch is `main`. Releases use a pull request from `release/<version>` to `main`.
GitHub: https://github.com/hirofumi-iwasaki/musha-os

### License

Musha-OS original code, documentation, and configuration files are provided under
[Apache License 2.0](LICENSE) (SPDX: `Apache-2.0`), except where different terms
are explicitly stated for individual files.

Copyright 2026 Hirofumi Iwasaki

Third-party code retains its original licenses and copyright notices.
Before incorporating it, we check distribution terms and compatibility,
and record its source, version, and changes.

---

## 日本語

**v0.4.0 開発者プレビュー — 再起動せずに複数のアプリを順に実行**

[v0.4.0 ダウンロード](https://github.com/hirofumi-iwasaki/musha-os/releases/tag/v0.4.0) · [リリースノート](docs/release-notes-0.4.0.md) · [公開範囲](docs/release-scope-0.4.0.md) · [C SDK](docs/sdk.md)

SDK で C プログラムを作り、`AUTORUN.ELF` として USB へコピーすると、Musha-OS が Ring 3 で実行して出力を表示します。ABI は実験版で変更の可能性があります。NUC5・Ryzen 7・MacBook Pro 2018で実機受入が合格しました。受入時のMac構成ではUSB読込みとHelloが成功しましたが、過去のストレージ失敗原因は未特定で、内蔵キーボードは未対応です。[既知の問題](docs/open-issues-0.3.0.md)を参照。

実機受入は未完了です。まずQEMUで試し、信頼できるELFのみを使用してください。

Musha-OSは、x86-64 / UEFIベースの薄いベアメタル実行環境です。
古いPCを活用し、アプリケーションに必要な画面、入力、USBストレージ、
有線ネットワークと自由に使えるRAM領域を提供することを目指します。

最古リファレンスはIntel NUC5i5RYH / RYK、比較機はNUC8（NUC8i5BEH）です。
QEMUと両実機で同一のUSBイメージを起動する構成を目標とします。

実装はRust（`no_std`）を主体とし、lwIPはC、CPU切替などはアセンブリを使用します。

### 起動後に動くもの

Musha-OS は、OS の実行環境を初期化した後、組込みのチェック処理と1つのアプリケーションを自動実行します。

1. **OS 起動**：UEFI から起動し、最大の GOP モードを選び、メモリー・CPU・タイマー・ランタイムを初期化します。
2. **チェック処理**：RAM の検査と USB コントローラー・接続機器の探索を行います。これらはアプリの実行と協調して進みます。
3. ルートに `AUTORUN.ELF` があれば検査後に一度だけ自動起動します。正常終了または復帰可能な例外の後はアプリ用メモリーを消去して読取り専用ビューアーに戻ります。矢印キーで次のELFを選んでEnterで起動できます。デバイスの安全な停止を確認できない場合は再起動してください。

起動ログの版番号はVERSIONから取得します。`Hello Musha-OS!` はサンプルの出力です。
ビューアーの操作には外付け USB キーボードが必要です。Q でセッションを終了し、再度使う場合は再起動します。
[アプリの利用方法](docs/external-app.md)、[SDK](docs/sdk.md)、[ファイルビューアー](docs/file-viewer.md)、[実機診断表示](docs/hardware-diagnostics.md)を参照してください。

### ダウンロードとUSB更新

v0.4.0のドライブ用ファイルはx64 ZIPです。圧縮ディスクイメージはQEMU専用です。C・Rust SDKは個別に配布します。ハッシュ照合と制限は[リリースノート](docs/release-notes-0.4.0.md)を参照してください。

[GitHub Releases](https://github.com/hirofumi-iwasaki/musha-os/releases)からOSバイナリーを取得できます。GitHubの **Source code** アーカイブはソースコードのみです。
[v0.4.1開発版](docs/validation-0.4.1.md)ではv0.3.0とv0.4.0の正規配布物からの差分更新に対応します。公開済みv0.4.0 ZIPには旧版ハッシュがありません。別媒体へのバックアップを取り、[更新手順](docs/distribution-usage.md)を確認してください。実USB上の移行は未検証です。

[macOS](docs/usb-install-macos.md)、[Windows](docs/usb-install-windows.md)、[Linux](docs/usb-install-linux.md)、[復旧と制限](docs/distribution-usage.md)を参照してください。
Windows/Linuxの実デバイス用アダプターは未実装です。未署名EFIに適したSecure Boot設定が必要です。Mac内蔵キーボード対応はオプショナルで、現状は未対応です。

### USB内のファイル

| パス | 用途 |
|---|---|
| `EFI/BOOT/BOOTX64.EFI` | Musha-OS本体。改名しないでください |
| `AUTORUN.ELF` | 利用者が任意で追加するプログラム |
| `README.TXT` | 起動確認と利用案内。内容を変更しないでください |
| `DOCS/` | ガイド、ライセンス、帰属表示 |
| `SETTINGS/` | 利用者設定とOS管理データ |

x64 UEFI、GOP、xHCI、外付けUSBキーボードを使用し、Secure Bootを無効にして起動します。OSはSETTINGS内の管理データに書き込む場合があります。更新ツールは元のZIPコメントから管理情報を取得します。

### v0.3.0当時の検証記録

外部アプリの実行経路、カーネルコンソール、共通文字グリッド、GOP モード選択、Basic Data 種別は v0.3.0 の通常版に含まれます。[C1](docs/ring3-prototype.md)・[C2](docs/ring3-elf.md)・[C3](docs/ring3-lifecycle.md) は任意試験構成のままで、アプリ終了後の OS 復帰は通常版の機能ではありません。[ABI](docs/application-abi.md) は実験候補 r1 です。Rust guest、アプリ向け実用 I/O（入力・ファイル・描画命令・通信）、実機 NIC 通信は残件です。[方針](docs/boot-readiness-policy.md)・[検証](docs/boot-api-validation.md)・[残件](docs/open-issues-0.3.0.md)を参照してください。

実機受入：NUC5は所有者承認条件の通常版冷間3回＋既存診断D8=0証拠1回、Ryzenは冷間3回＋ホット1回、MacBook Pro 2018は冷間3回が合格。反復回数は所有者報告で、動画は個別runの証拠です。冷間は電源断10秒以上（NUC5はACを抜き、Ryzen・MacはAC接続）。`04a470a`で最終CIと実行用ファイルの同等性確認も合格。[実機受入](docs/hardware-acceptance-0.3.0.md)・[リリースノート](docs/release-notes-0.3.0.md)を参照してください。

### 方針・実機文書

#### 現行の方針・仕様

- [v0.3.0 公開範囲](docs/release-scope-0.3.0.md)
- [v0.3.0 実機受入](docs/hardware-acceptance-0.3.0.md)
- [リリース文書・公開手順の規約](docs/release-editorial-policy.md)
- [I218-V Rust移植方針](docs/i218-rust-port-plan.md)
- [実験用I218 PHY診断](docs/i218-phy-probe.md)
- [複数コントローラー・ハブ対応設計](docs/usb-multi-controller-hub-plan.md)
- [複数USBコントローラーの診断](docs/usb-controller-diagnosis.md)
- [実機診断](docs/hardware-diagnostics.md)
- [実機試験記録様式](docs/hardware-test-record-template.md)
- [メモリー属性判定方針](docs/memory-attribute-policy.md)
- [ACPI表の読取方針](docs/acpi-read-policy.md)
- [配布資料用の最新実機確認状況](docs/hardware-verification-status.md)
- [配布方針](docs/release-distribution-policy.md)
- [起動とAPIの統合方針](docs/boot-readiness-policy.md)
- [外部アプリABI](docs/application-abi.md)
- [C SDK](docs/sdk.md)
- [外部アプリ](docs/external-app.md)
- [v0.3.0の残件](docs/open-issues-0.3.0.md)
- [開発・ビルド手順](docs/development.md)
- [一括USBビルド](docs/test-usb-build.md)

#### 過去の記録

- [v0.3.0 リリースノート](docs/release-notes-0.3.0.md)
- [v0.2.0リリースノート](docs/release-notes-0.2.0.md)
- [MI68公開準備](docs/mi68-release-preparation.md)
- [MI68準備結果](docs/mi68-preparation-results.md)
- [v0.1.0リリースノート](docs/release-notes-0.1.0.md)
- [実機到着前の作業方針](docs/pre-hardware-work-plan.md)
- [Musha-OS 基本方針 0.1.0](docs/policy-v0.1.md)
- [0.1.0 アーキテクチャ設計](docs/design-0.1.0.md)
- [将来設計：Ring 3によるアプリ分離](docs/future-design.md)
- [0.1.0 実装計画と設計完了条件](docs/implementation-plan-0.1.0.md)
- [H3実機USB診断方針](docs/usb-h3-diagnostics-plan.md)
- [Mac早期メモリ診断](docs/mac-memory-diagnostics.md)
- [Ryzen H4実機結果](docs/ryzen-h4-hardware-results.md)
- [ACPIタイマー診断計画](docs/acpi-timer-diagnostics-plan.md)

### リポジトリ構成

```text
boot/         UEFI 起動・ランタイム・ドライバー統合（musha-boot）
platform/     起動状態・診断記録
memory/       ページテーブル・arena・ELF 検査
xhci/         xHCI・USB・BOT
fs/           FAT32・exFAT・GPT
api/          内部アプリ API・stream file・bootfile
viewer/       読出し専用ファイルビューアー
framebuffer/  GOP 描画・コンソール
input/        入力源の選択
net/          lwIP・I218 移植（QEMU 82574 のみ実装）
bce/          T2 BCE モデル（未接続）
sdk/          C SDK（ABI スキーマ・crt0・libmusha・サンプル）
tools/        イメージ生成・配備・QEMU 試験・リリース準備
docs/         方針・仕様・公開記録・実機記録
```

### 開発と公開

既定ブランチは `main` です。リリースは `release/<version>` から `main` へのプルリクエストで取り込みます。
GitHub: https://github.com/hirofumi-iwasaki/musha-os

### ライセンス

Musha-OSの独自コード、文書、設定ファイルは、個別に別の条件を明記したものを除き、
[Apache License 2.0](LICENSE)（SPDX: `Apache-2.0`）で提供します。

Copyright 2026 Hirofumi Iwasaki

第三者コードは各コードの元のライセンスと著作権表示を保持します。
取り込み前に配布条件と互換性を確認し、採用元・版・変更内容を記録します。
