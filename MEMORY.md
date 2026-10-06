# MEMORY.md

## ユーザー

- 開発: Windows 11 (OneDrive同期は停止中)
- 実機: Raspberry Pi 4 4GB / Ubuntu Server 24.04 ARM / hostname alice-server / 192.168.0.14
- 実機ユーザー: tester (sudo可。パスワード必須。2026-10-04にsudoグループ追加済み)
- 方針: ゆっくり進める。先走らない。環境構築と確認を優先

## 記憶

- 2026-10-04: 環境再確認。Win11/Python3.14.7/Docker29.8.1、WSL Ubuntu24.04 x86_64、実機RPi4/alice-server/aarch64/eth0のみroutable/wlan0 DOWN/netplan系/tester sudo不可(当時。後にsudo付与済み)。定型ツール agents/tools/rpi-exec.py 作成
- 技術スタック決定: 低レイヤーIO・高速応答=C++、並列処理=Go、サーバー内部高性能部=Rust、メイン管理系=TS(Node.js)
- NW要件: RPI4単一無線でSTA+AP同時、AP分離・上流へNAT(上流からは1台に見える)、EthernetはAP/STA不使用の直結分離、AP内DNS強制・内部ドメイン優先・未登録は1.1.1.1直問・人気ドメイン永続cache+定期更新(※内部ドメインは後に内外同名に確定)
- プロキシ: nginx系ではなく秘匿用独自暗号channel(RPI→開発PC)。保留
- Web: React TSX+Next.js+Tailwind+Node.js、静的系はAstro+React、sign=統合認証、desktop保留、管理UI=/management、/storage=API型クラウドドライブ
- 追補: STA+AP制約許容、Ethernet=管理SSH専用、DNSはDoT/DoH含め全面仲介、内部ドメイン=nekomakura.space(外部確保済)+Cloudflare Tunnel組込、DNS含め基本全自作(言語は適材選択)、DB共有はRust共有メモリchannel(management/expressway、内部はshm原則、OAuth保留)
- 追補2: 外部バイナリ許可制(cloudflared許可・Tunnel公開なし)、内外同名ドメイン・表示内容差異、expressway=supervisor型shm(占有/共有/通知領域、割当後は直接通信)、外部システム利用可に緩和、DNS=Rust確定、/storageは直結/storage/storage/v1/closed/[username]/・quota 5GB+月5GB
- 追補3: DoH多層対策(53 DNAT・853 DROP・既知DoH IP/SNI・SVCB除去・検出)、DHCP自作・一般192.168.0.10～192.168.255.255、Node用Rust shmコネクタ、ログ監視仕様化はDoH後
- 追補4: 内部DNS=10.10.10.10確定、canary検証済み(手動DoH層は別対応)、UX影響は手動設定層のみ
- 追補5: AP→DNSは10.10.10.10のみ例外到達、IPv6一律ブロック、DNSSEC自前検証
- 追補6: PTR内部拒否(権限付きは保留)、cache L0/L1/L2+メッシュ保管(計画)、1.1.1.1不達時は他DNS優先順+内部エラー頁
- 追補7: 監視=DNSログはユーザー情報最大化、L1保存3か月・4GB警告・L2へ移行、緊急度10段階アラート(通知先保留・別DB)、閲覧UI=/management/webui
- spec-decisions.md (決定済集約・最優先) と spec-open.md (未決定清单) を作成。集約はspec決策の唯一の参照先
- research-notes.md 作成: napi-rsaddon推奨 (expressway→Node)、ap0仮想インターフェース方式 (STA+AP)。要ユーザー確定
- 2026-10-05: 独自言語lang構築開始。`dev/lang/` は空であることを確認。`dev/lang/PLAN.md` 草案v0.1作成、用途A/B/C候補を提示しユーザー確認待ち。[suzune]
- 2026-10-05: lang方針確定。用途=C-likeシステム言語(汎用・高速・低レイヤー)、実装=Rustコンパイラ→セルフホスト、型=静的型、最初=print例。PLAN.mdに反映。[suzune]
- 2026-10-05: 言語名Citrus・構文5項目確定をSYNTAX草案v0.2に記録。[suzune]
- 2026-10-05: 根幹9項目確定 (所有権Rust型・LLVM+Citrus IR・par意味論・Result正式・手書きparser・推論規則・ターゲット順序等)。[suzune]
- 2026-10-05: Citrus実装開始。`dev/lang/citrusc` (Rust bin crate) 作成、lexer完成・test8件通過。LLVMはWin/WSLとも未導入のためbackendは後段。[suzune]
- 2026-10-05: 言語名をCitrusからLangに改名。`dev/lang/citrusc`→`dev/lang/langc`、拡張子`.ctr`→`.lang`、IR名もLang IRに統一。[suzune]
- 2026-10-05: Lang IR・実行器完成。`langc --run` でhello等4例が実行できる。[suzune]
- 2026-10-05: codegen完成。LLVM IRテキストを出し、toolchainなしで検証可能にした。ネイティブ化は後段。[suzune]
- 2026-10-05: runtime・--build連携完成。clang導入は重量級のため確認待ち。[suzune]
- 2026-10-05: ネイティブE2E達成。llvmlite+WSL gccで4例の出力がinterpと一致。[suzune]
- 2026-10-05: fmt完成。コメント保持は将来対応。[suzune]
- 2026-10-05: law静的検査完成 (真は消去・偽はコンパイルエラー・違反時は条件表示)。[suzune]
- 2026-10-05: SPEC初版作成。fib例追加。5例がネイティブ実行まで一致。[suzune]
- 2026-10-05: 耐性テスト・ARM64 object検証 (AArch64 ELF) 完成。[suzune]
- 2026-10-05: print拡張 (構造体・Result)。6例でinterp/ネイティブ一致。[suzune]
- 2026-10-06: LangテストをWSL内に標準化。WSLへrustup 1.99.0・llvmlite 0.50.0・pip導入 (ユーザー空間)。`lang-wsl-e2e.sh` でフルE2E (52 test・6例一致)。[suzune]
- 2026-10-06: WSL llvmliteはpip版0.50を使用 (distro版0.42+LLVM14はopaque pointer非対応のため不可)。[suzune]
- 2026-10-05: [natsune](v4) 新規開始。Rust+GoでJS・TSランタイムを `dev/runtime/` に構築予定。要件確認後にPLAN草案を作成する。[natsune]
- 2026-10-05: 要件確定: language.md準拠 (Rust=Engine/Go=Host・Host ABI・Handle渡し・初期同一プロセス+FFI)、JS先行・TS後続、ES2022→最新ES追従、初期目標=JS基礎構文動作。`dev/runtime/PLAN.md` v0.1作成、確認事項8件を提示。[natsune]
- 2026-10-05: 確認事項8件の回答受領。名称=Bang!/cli=bang、C ABI接続、最初からVM、GC=Mark-Sweep、既存crate+Bang内部AST、TS独自実装、Test262必須(段階導入)、WSL/Ubuntu最優先。PLAN v0.2・ES2022.md・SPEC.md 草案を作成。[natsune]
- 2026-10-06: Phase 1着手。WSLにRust1.99.0+Go1.27.0をuser-local導入 (sudo不使用)。`crates/bang-engine` scaffold・oxc解析→Bang内部AST変換層を実装、cargo test 3/3通過。[natsune]
- 2026-10-06: target/誤コミットをmisslog報告、復旧 (gitignore追加+rm --cached) 完了。[natsune]
- 2026-10-06: Phase 2最小実装 (gc.rs Mark-Sweep / compiler.rs / vm.rs 値スタック+Hostトレイト)。cargo test 6/6通過。`let x = 1 + 2; console.log(x);` がVMで動作。[natsune]
- 2026-10-06: Phase 3最小実装。Rust capi.rs(C ABI bang_run) + [lib]crate-type静的lib、Go bang-host(cgo)。`bang run examples/hello.js` → `3`。cargo test 6/6維持。[natsune]
- 2026-10-06: Phase 4着手。if/else・while・break/continue・関数/再帰・代入・論理短絡・レキシカルスコープ(Rc<RefCell>スコープ連鎖)を実装。fib.js 相当の再帰が動作。cargo test 24/24、Rust/Go両経路のE2E一致を確認。検証は `dev/runtime/scripts/test.sh` / `e2e.sh`。[natsune]
- 注意: Go(cgo)のビルドキャッシュは Rust静的libの更新を検知しない。`bang` を作り直す際は `go clean -cache` が必須。[natsune]
- 2026-10-06: Phase 4続。for/for-in/switch・配列/オブジェクト/テンプレートリテラル・`===`/typeof/単項演算・Array(length,push,pop,join)/String(length,toUpperCase,toLowerCase)を実装。cargo test 45/45、両経路E2E一致。[natsune]
- 2026-10-06: Phase 4続2。throw/try-catch (フレーム内ハンドラ列で伝播)・関数式/アロー・Math/Array/String拡張。検証は scripts/spec.sh (ローカル回帰) と scripts/test262.sh (Test262土台、test262 clone は未実施=大容量なので要確認)。[natsune]
- 2026-10-06: ユーザー承認のうえ test262 を `~/test262` にclone (274MB・repo外)。Phase 5着手: TS独自実装 (型消去: 型注釈/interface/type alias/as/非NULL/ジェネリク)、for-of、三項演算子。`bang run x.ts` でTS実行。cargo test 65/65、test262 baseline 12 pass/1708 fail。[natsune]
- 2026-10-06: par意味論確定 (安全側固定)。キャプチャ=&T許可/&mut共有変更禁止、副作用は証明不能時順次フォールバック、4段階判定 (安全性→可能性→コスト→要否)、runtimeはスレッドプール。v0.2はpar並列から着手、列挙型/matchもv0.2入り。[suzune]
- 2026-10-06: [tsukuyomi](v1) 新規開始。`internet/` 実装担当。引き継ぎは agents/docs/handoff-wifi.md。[tsukuyomi]
- 2026-10-06: internet/ 方針確定。NW管理=**NetworkManager** (実測でactive。systemd-networkd は inactive/disabled で旧AGENTS/MEMORYの記載と不一致)、DNS+DoH対策=**1つのRustコンポーネント** (DomainNetworkService)、AP網=**192.168.0.0/24** (DHCP .10～.255.255)、DNS=**10.10.10.10 別IP**、フェイルオーバー=**wlan0が全機能を自動カバー+管理UIで手動切替**。eth0=デバイス一般用途+管理+SSH専用、wlan0=サービス用。[tsukuyomi]
- 2026-10-06: RPI実機調査 (internet担当)。kernel 6.8.0-1065-raspi aarch64 / brcmfmac BCM4345,6 FWID 01-996384e2 / regdom=JP / wlan0 DOWN・eth0 192.168.0.14/24 routable / hostapd無し・dnsmasq-base 2.91のみ・iw無し・wpasupplicant 2.10あり / NetworkManager active (netplan-eth0) / iptables v1.8.10 nf_tables + nft / ip_forward=0・disable_ipv6=0 / 上流SSID 6件 (ch2/4/5/11/11/104) / mem 3784MB・disk 18G。[tsukuyomi]
- 2026-10-06: 許可バイナリ台帳に wpa_supplicant・hostapd・iw・rfkill を追記 (internet/実装で必要・ユーザー承認済)。[tsukuyomi]
- 2026/10/06: [hirune] 決定: GPIO系C++配置先=ports/gpio、napi-rs例外許可、AP隔離=最強レベル、cache自動更新=週2回+DNSログ統計から自動登録/解除、LAN系=hostapd/wpa_supplicant/iw例外許可+自作バランス。Goは保留(必要性再評価)。sign=保留。
  - [hirune] Go判断理由: Rust(tokio等)で高並列は十分。4言語混在はビルド/CI/保守コスト増。負荷特性確定後に必要性再評価。[hirune]
  - [hirune] AP隔離=最強レベル: AP内端末同士遮断、AP→10.10.10.10のみ例外許可。[hirune]
- 2026-10-07: internet/ PLAN v0.3。AP網サブネット=**10.10.10.0/24** に確定 (上流192.168.0.0/24と同一番号ではkernelが区別できず分離不可能なため。10/06の「AP網=192.168.0.0/24」は破棄)。RPI AP I/F=10.10.10.1 / DNS=10.10.10.10副アドレス / DHCP=10.10.10.100～.254。[tsukuyomi]
- 2026-10-07: internet/ IoT方針確定。ESP32系(S3/C6)がメインのため **firmware変更で全端末をL7対応** (選択的L7・MAC振り分けは不採用)。既定esp_crt_bundleでは自有CA追加不可のため自有CAロード/独自バンドル差し替えが必要。[tsukuyomi]
- 2026-10-07: ミス報告。前ターン受領のWiFi passphraseをPLAN.md §6.2に平文記載 (未commit)。misslog記録後に§6.2から削除。以降の資格情報は値をファイルに書き写さない。[tsukuyomi]
- 2026-10-07: sudo許可範囲の再確認。AP関連の操作のみ。それ以外は事前申請。[tsukuyomi]
- 2026-10-07: internet/ Phase 1基盤導入。hostapd 2:2.10-21ubuntu0.4 を実機にapt導入 (serviceはmasked/inactive)。iw 6.7/rfkill/nftables 1.0.9/wpasupplicantは導入済みを確認。brcmfmac43455 firmwareはRPi4用が存在しロード済みのためドライバ導入不要。副次作用としてneedrestartがxrdp.serviceをrestart (事後確認でactive)。[tsukuyomi]
- 2026-10-07: RPIのBT/BLE/eth0ドライバを確認 (read-only)。BTはhci_uart系ロード済み・bluetooth.service active・hci0 UART正常 (HCI/LMP 5.0・LE support有り→Classic+BLE可)。eth0はbcmgenet組込み (1000M Full・link yes)。ドライバ追加導入は不要。[tsukuyomi]
- 2026/10/07: [hirune] Web系(sign等)は再保留。ユーザーOS(VMコンテナ・1人1割当・軽量高速互換)を計画化。spec-os.md作成(計画段階)。[hirune]
- 2026/10/07: [hirune] AP網=10.10.10.0/24をspec反映。DHCP pool=10.10.10.100～.254・AP I/F=10.10.10.1をinternet/PLANから同期。[hirune]
