# v0.4.0 · Running a C application / C アプリの起動

## English

Build Hello with the [SDK](sdk.md). Copy it as `HELLO.ELF` to the root of the selected FAT32 or exFAT medium. Select it with the USB keyboard and press Enter. To run once on startup, name it `AUTORUN.ELF`. Without that name the viewer opens directly. An external keyboard is needed for manual selection.

Both paths use the same reader and experimental [ABI](application-abi.md). Each file must be 64 bytes to 16 MiB. Reads use requests of up to 4096 bytes with a five-second deadline. Large files can time out within the size limit. The kernel verifies device shutdown, ELF segments and the MUSHA NOTE before execution. Partial images never execute.

Only one application runs at a time. The kernel prints log output and shows the signed exit status or a fault description briefly. After exit, a recoverable user fault (vectors 0, 6, 13 or 14) or a rejected file, it reopens the viewer and reports the result. The viewer rereads the directory. The previous selection is discarded. Use Enter to run another program. If the medium is unavailable, check the connection and restart. Kernel errors or unconfirmed DMA shutdown halt execution. Infinite loops require a reboot.

## 日本語

[SDK](sdk.md) で Hello を作り、対象の FAT32 または exFAT のルートに `HELLO.ELF` として置きます。外付け USB キーボードで選択し Enter を押します。`AUTORUN.ELF` は起動時に一度だけ自動実行します。自動起動ファイルがなければ直接一覧を開きます。

両経路は同じ読込み処理と実験版 [ABI](application-abi.md) を使用します。64 バイト以上 16 MiB 以下、1 回最大 4096 バイト、読込み期限は 5 秒です。サイズ内でも時間切れになる場合があります。機器停止、ELF セグメント、MUSHA NOTE を検査し、不完全なデータは実行しません。

同時に実行するアプリは 1 本です。ログと終了コードまたは例外の詳細を短時間表示します。終了、回復可能なユーザー例外（ベクター 0、6、13、14）、ファイル拒否の後は一覧を再取得して結果を表示します。前の選択は破棄します。別のアプリを選んで Enter で実行できます。媒体が使えない場合は接続を確認して再起動してください。カーネル障害や DMA 停止未確認時は安全のため停止します。無限ループからの復帰には再起動が必要です。
