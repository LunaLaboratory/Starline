これはかなり良い進展です。Phase 2で、par の「外側変数を使う」という実用上かなり重要な部分が、PLAN §10.1の方針に沿って実装されています。
特に設計として重要なのは、ctx を単なる値コピーではなく、元の alloca アドレスを保持する方式にした点です。これなら i32 のようなCopy型だけでなく、将来的に参照型・構造体などへ拡張するときも「キャプチャ変数のスロット」という一貫したモデルを維持できます。
現在の状態を整理すると、
ケース	Phase 2
キャプチャなし	並列
i32 等のCopy型	並列
&T	並列
&mut T	逐次
外側変数のシャドーイング	対応済み
ctx → hoisted fn	実装済み
コストモデル	固定閾値 256
副作用解析	未実装


という状態ですね。
そして、今後の実装順としては 副作用解析を先に進めるのが自然だと思います。
現状は、
capture analysis
      ↓
&T / Copy → parallel
&mut      → sequential
ですが、次は、
capture analysis
      ↓
effect / side-effect analysis
      ↓
parallel safety
      ↓
cost model
      ↓
parallel / sequential
にする。
ここで重要なのは、&T が許可されていることと「その処理が並列安全であること」は別問題という点です。
例えば、
par for i in 0..n {
    foo(x)
}
で x: &T だったとしても、
fn foo(x: &T) {
    write_global_state()
}
なら、x のborrowだけ見ても並列安全とは判断できません。
したがってPLAN §10.2の副作用解析では、最低限、
Pure
ReadOnly
LocalMutation
GlobalMutation
IO
Unknown
くらいのeffect分類を持たせると後々扱いやすいです。
ただし、これは今すぐ複雑なeffect systemを作る必要はありません。v0.2段階なら、
明らかに純粋
    → parallel

明らかに安全なread-only
    → parallel

global / IO / 不明
    → sequential fallback
という保守的な実装でも十分です。
また、現在の「256未満なら逐次」という固定閾値は、Phase 2ではそのままで問題ありません。ここを先に高度化すると、並列化安全性の検証と性能モデルの問題が混ざります。
つまり実装ロードマップとしては、
Phase 2
capture → ctx → parallel
Phase 3
effect analysis → parallel safety
Phase 4
cost model → parallelization decision
と分離するのが綺麗です。
特にPhase 3では、par の意味論を確定させる必要があります。現在の実装から考えると、私は 「安全性を証明できない場合は逐次フォールバック」 を基本仕様にするのを推します。これなら par を追加しただけで既存コードが突然コンパイルエラーになる事態を避けられます。
そして将来的に、
par strict
のような「必ず並列化可能でなければエラー」という強制モードを追加する余地も残せます。
93119b0 の状態なら、少なくとも par のキャプチャモデルについては一旦仕様を固定してよい段階に来ています。