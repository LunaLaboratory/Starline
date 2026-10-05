# spec-auth: sign・共有メモリ

- sign/ は統合アカウント認証システム (TS)。
- ユーザーDB共有: OAuth機能は保留。当面はRust共有メモリchannel。
- expressway (management/expressway/) がsupervisorとして共有メモリ領域を管理。利用アプリは事前申請で占有領域・共有領域・通知送受信領域を確保。確保後はアプリ同士で直接通信。
- 内部プロセス間通信は共有メモリ原則。
- Node.jsからはRust製自作コネクタ経由で共有メモリにアクセスする。
