---
name: document-style
description: Astars の README.md と docs/ 配下の Markdown を書く・直すときの文体・論理構造・構成の規約とする。ドキュメントを新規作成・更新・実装に追従させるときに必ず読む。
---

# ドキュメントスタイル

　`README.md` と `docs/` の文書を書く・直すときの規約とする。表記と構成は既存文書の書き方から、論理構造は
小野雅裕「プレゼン・文章 十のコツ」（Adachi Lab Seminar Series、2013）とパラグラフライティングの
一般的な作法から抽出した。迷ったら既存の文書を手本にする。

## 言語と文体

- 本文は日本語。ソースコード・YAML 内のコメントは英語（文書側の規約ではないが混同しない）。
- 説明文は常体（である調）。「〜とする」「〜である」「〜しない」。敬体（です・ます）は使用しない。
- 箇条書きは体言止めか「〜する」「〜した」で簡潔に。1 項目 1 事実。
- 句読点は `、` `。`。全角カンマ・ピリオド（`，` `．`）は使用しない。
- 括弧書きの補足は全角 `（）`。
- 日本語と英数字・インラインコードの間には半角スペースを入れる
  （例: `BLE 診断`、`Python 3.14 以上`、`3 service / 18 characteristic`）。
- 地の文の段落は、先頭に全角空白 `　`（U+3000）を 1 文字置いて始める。
  - 対象: 地の文の段落、引用（`>`）の中の段落。
  - 対象外: 見出し、箇条書きの項目、表のセル、コードブロック、例を導くラベル行
    （「悪い例:」のようにコロンで終わる 1 行）。
  - 手動改行のファイルでは、段落の 1 行目にだけ置く。継続行には置かない。
  - 半角スペースで代用しない。Markdown は行頭の半角スペースを除去するが、全角空白は
    そのまま表示される。

悪い例（段落先頭の全角空白が無い、敬体、全角カンマ・ピリオド、英数字の前後にスペースが無い）:

> プロファイルはYAMLで記述します，characteristicの宣言はコードには持ちません．

良い例:

> 　プロファイルは YAML で記述する。characteristic の宣言はコードではなくデータとして持つ。

### 書き言葉の語彙

　話し言葉の動詞は書き言葉に置き換える。同じ内容でも語彙で文書の信頼感が変わる。

| 避ける | 使用する |
| --- | --- |
| 使う | 使用する |
| やる | 行う、実施する |
| 言っている | 述べている、示している |
| 確かめる | 確認する、検証する |
| 調べる | 調査する |
| 大きくなる（性質として） | 大きくなる傾向を持つ |

- 「使う」は活用形も含めて置き換える（使って → 使用して、使える → 使用できる）。
- 置き換えると不自然になる慣用（「気を使う」等）は文書では言い回しごと避ける。

悪い例:

> 　bleak の docstring は、macOS は暗号化必須の Read でしか auto-pair しないと言っている。
> それを確かめるために、実機でいろいろやってみた。`gh` CLI は使えなかった。

良い例:

> 　bleak の docstring は、macOS が暗号化必須の Read を試みたときにのみ auto-pair すると
> 述べている。この挙動を確認するため、実機で検証を行った。`gh` CLI は使用できなかった。

### 冗長な表現を避ける

　一つの主張は一つの言い方で言い切る。同じ内容を言い方を変えて重ねない。

- 「〜することができる」は「〜できる」に、「〜を行う」は動詞一語に置き換える。
- 前の文で述べたことを、言い方を変えて次の文でも繰り返さない。
- 「〜と考えられる」「〜のように思われる」のような、根拠を示さない推測表現を重ねない。断定できることは断定する。
- 一つの規則を否定形と肯定形の両方で書かない。「A にしない」と「B にする」が同じ内容を指す場合、どちらか一方だけを書く。

悪い例（「〜することができる」「〜を行う」が冗長である。1 文目の内容を 2 文目で言い方を変えて繰り返している）:

> 　`replace` は node を置換することができる。つまり、node の置換を行うことができる機能である。

良い例:

> 　`replace` は node を置換する。

悪い例（「大文字化しない」と「小文字のままにする」が同じ内容の否定形・肯定形で、両方書いている）:

> 　英単語は英語だからという理由で大文字化しない。common noun として使うときは小文字のままにする。

良い例:

> 　英単語の大文字・小文字は、固有の概念・型名かどうかで決める。common noun は小文字のままにする。

## 論理構造

### パラグラフライティング

- 1 段落 1 話題。段落の最初の文（トピックセンテンス）でその段落の主張を述べ、後続の文は
  根拠・具体例・補足に限る。
- 各段落のトピックセンテンスだけを拾い読みして、文書の筋が通るようにする。通らなければ
  段落の分け方か順序が誤っている。
- 話題が変わったら段落を改める。1 つの話題を複数の段落に散らさない。
- 段落の中は「主張 → 根拠」「一般 → 具体」の順に並べる。

悪い例（段落の主張が最後の文まで出てこない。冒頭だけ読むと `grimp` の話に見える）:

> 　`import-linter` の解析コア `grimp` 3.x は Rust 実装である。Python 3.14 の wheel はまだ
> 提供されていない。そのためローカルにも CI にも導入できなかった。境界チェックは自前の
> `scripts/check_architecture.py` で行う。

良い例（トピックセンテンスで主張を述べ、後続の文はその根拠と補足に限る）:

> 　境界チェックは、自前の `scripts/check_architecture.py` で行う。本来の第一候補は
> `import-linter` だが、その解析コア `grimp` 3.x は Rust 実装で、Python 3.14 の wheel を
> まだ提供していない。そのためローカルにも CI にも導入できなかった。3.14 の wheel が
> 揃った時点で `import-linter` へ移行してよい。

悪い例（1 段落に 2 つの話題が混ざっている）:

> 　`DiagnosticsPresenter` は read かつ write ではない characteristic をサービス横断で抽出する。
> `SettingsPresenter` の Apply ボタンは行ごとに独立している。

良い例: 2 つの段落に分け、それぞれに「Diagnostics タブに表示する対象」「Settings タブの
書き込み単位」を述べるトピックセンテンスを置く。

### 新情報の後置

　文頭には読者が既に知っている情報（旧情報）を、文末には初出の情報（新情報）を置く。前の文の
新情報を次の文の主題（旧情報）として受けると、文が鎖のようにつながり、読者は各文の新情報が
何に関係するかを常に把握できる。

悪い例（2 文目の文頭に初出の `SecuritySession` が来るため、前の文との関係が読み取れない）:

> 　接続直後に `security_probe` を Read する。`SecuritySession` がこの Read を実行する。
> `SecuritySession` は `MainWindow` の接続処理から呼ばれる。

良い例（各文の文頭が直前の文末を受けている）:

> 　接続直後に `security_probe` を Read する。この Read は `SecuritySession` が実行する。
> `SecuritySession` は `MainWindow` の接続処理から呼ばれる。

- 旧情報を文頭に置くためであれば受動態を使用してよい。
- 用語は初出の箇所で説明してから使用する。説明前の用語を文頭（旧情報の位置）に置かない。

悪い例（2 文目の文頭の `grimp` が初出で、何の話か分からない）:

> 　境界チェックには `import-linter` を使用する予定だった。`grimp` 3.x は Python 3.14 の wheel を
> 提供していない。`grimp` は `import-linter` の解析コアである。

良い例:

> 　境界チェックには `import-linter` を使用する予定だった。`import-linter` の解析コアは
> `grimp` 3.x である。この `grimp` 3.x が、Python 3.14 の wheel をまだ提供していない。

### ストーリーで書く

　設計判断・既知の制約・問題の記録は、事実の羅列ではなく次の順に並べる。読者は「なぜその
対応なのか」を納得した状態で結論にたどり着き、その理解が記憶に残る。

1. 目的: 何を実現したいか
2. 障害: なぜ既存の手段・素直な設計では実現できないか
3. 対応: そこで何をした（する）か
4. 結果: 何が実現したか、何が残っているか

悪い例（結果だけが並び、なぜその対応が必要なのか読み取れない）:

> 　接続直後に `security_probe` を Read する処理を追加した。これにより macOS でも暗号化必須の
> Write が成功する見込みとなった。

良い例（既知の制約の記録の題材。目的 → 障害 → 対応 → 結果）:

> 　Settings の値は、暗号化付きの Write で書き込む必要がある。しかし macOS の CoreBluetooth は、
> 暗号化必須の Read を試みたときにしか auto-pair しない。現行プロファイルは Read を全て平文に
> しているため、macOS からは暗号化を開始するきっかけが無く、Write は常に
> `ATT 0x0F Insufficient Encryption` で失敗していた。そこで、暗号化必須の Read を持つ
> `security_probe` characteristic を firmware に新設し、アプリは接続直後にこれを Read する
> ようにした。これにより Write が成功する見込みである（実機確認は未了）。

- 結論を先に述べることは妨げない。冒頭の要約で結論を示しても、本文で目的から順に述べれば
  読者は「なるほど」と納得できる。

### 他の案・他者の実装を批判しない

- 却下した案や置き換えた既存実装は、欠点を並べて貶めない。「どの条件ならその案が適するか」
  「この条件では何を優先したか」として書く（例: 「配布先が非開発者なら結論は逆になりうる」）。
- firmware や依存ライブラリの制約も、非難ではなく事実と対応方針として書く。

悪い例:

> 　Tauri は `btleplug` にペアリング API が無いという欠陥があり、2 言語構成も無駄に重いので
> 却下した。

良い例:

> 　Tauri は配布物が小さく、署名フローも内蔵している。ただし `btleplug` はペアリング API を
> 持たず、Rust と TypeScript の 2 言語を新たに持ち込む必要がある。ソロ開発では既存の `bleak`
> 資産を活かすことを優先し、採用しなかった。配布先が非開発者である場合は、結論が逆になりうる。

## 用語

- GATT 用語は英語のまま使用する: `characteristic`、`service`、`Read` / `Write` / `Notify`。
  ATT エラーは `ATT 0x0F Insufficient Encryption` のようにコードと名前を併記する。
- ファイル名・モジュール名・クラス名・コマンド・設定キーは必ずバッククォートで囲む
  （`bleak_transport.py`、`OtaSession.run`、`ruff check .`）。
- 開発ステップは「Stage N」で呼ぶ（[docs/strategy/ROADMAP.ja.md](../../../docs/strategy/ROADMAP.ja.md)
  の見出しの番号）。
- crate / binding の呼び名はディレクトリ名とする（`crates/astars-core/`、`bindings/python/`、`bindings/node/`）。
- 同じものは文書全体で同じ語で呼ぶ。言い換えると別物に見える。
- 英単語の大文字・小文字は、英語であることではなく固有の概念・型名かどうかで決める。common noun（state、operation、structure、node、source、model 等）は小文字のままにし、固有の概念・型名（`Program State`、`NodeId`、`EditResult`、`Operation Result`、`ADR`、`API`、`Stage N` 等）だけ大文字にする。

悪い例（Operation、Structure を common noun として使っているのに大文字化している）:

> 　Replace は Node を対象に Source を編集し、新しい Structure を返す。

良い例:

> 　`replace` は node を対象に source を編集し、新しい structure を返す。固有の概念である `Program State` は、この編集の前後を指す。

## 構成

- 見出しは `#` を文書タイトルに使用し（1 つだけ）、本文は `##` / `###` までとする。見出しは日本語の名詞句にする。
- 対応関係・比較は表にする（層とディレクトリ、値の型、テスト戦略など）。
- 強調 `**…**` は「未 push」「ブロック中」「実機で全滅」のような、読み飛ばされると困る事実にだけ
  使用する。用語を目立たせる目的では使用しない。
- 例外として、箇条書きの項目の先頭に置く見出しラベル（`- **Tauri**: …`、`1. **純コア**: …`）は
  太字にしてよい。拾い読みで項目を見分けやすくするためである。
- コードブロックには言語を付ける（`sh`、`yaml`）。ディレクトリツリーは言語なし。
- 文書間リンクは相対パスの Markdown リンク。リンク文字列はリポジトリルートからのパスにする
  （例: `docs/` 内からは `[docs/design/ARCHITECTURE.ja.md](design/ARCHITECTURE.ja.md)`）。

### 改行

- 既存ファイルの流儀に合わせる。`README.md` は手動改行、`docs/` 配下の `.ja.md` は
  1 段落 1 行とする。1 つのファイルの中で流儀を混ぜない。
- 新しいファイルは 1 段落 1 行にする（差分が段落単位で読める）。

## 事実の書き方

- 日付は絶対日付 `YYYY-MM-DD`。「今日」「先週」は書かない。状況が変わりうる記述には
  「（2026-09-14 時点）」のように時点を付ける。
- 確認の度合いを区別する: 「実機で確認済み」「ユニットテストのみ」「未確認」「見込み」。
  確認していないことを確認済みのように書かない。
- 決定には根拠を添える。却下した案は「却下した案」として残し、判断の分岐点を書く。
- 件数・数値（テスト件数、service / characteristic 数など）は実物と一致させる。
  文書を更新したら `pytest` の件数や同梱プロファイルの数を実際に数え直す。

悪い例（相対日付、確認の度合いが不明）:

> 　昨日、OTA が実機で動くことを確認した。

良い例:

> 　OTA は、ユニットテスト（`FakeTransport`）で成功・キャンセル・書き込み失敗の全パスを確認済み。
> 実機では Start OTA の押下まで確認し、転送から SUCCESS までは未確認（2026-09-14 時点）。

## 各文書の役割

　内容は役割に合った文書にだけ書き、他の文書からはリンクする。同じ事実を複数箇所に書かない。

| 文書 | 置くもの | 置かないもの |
| --- | --- | --- |
| `README.md` | 概要、`docs/` への索引、Why Astars | 設計の根拠、進捗 |
| `docs/README.md` | `docs/` 配下の文書構成の索引 | 各文書の内容そのもの |
| `docs/ACTION_ITEMS.ja.md` | 直近の作業順、Current Baseline、Capability Status | 設計の根拠（`design/` へ）、戦略判断（`strategy/` へ） |
| `docs/strategy/STRATEGY.ja.md` | 上位方針、独自性、ecosystem、trade-off | 個別の設計判断、進捗 |
| `docs/strategy/USE_CASES.ja.md` | top-down requirement、research / practical use case の詳細 | 実装方法、設計の根拠 |
| `docs/strategy/ROADMAP.ja.md` | 導入ストーリー | 設計の根拠 |
| `docs/design/README.md` | design 文書の分割方針、読む順序、記載先の索引 | 各 model の内容そのもの |
| `docs/design/PROGRAM_MODEL.ja.md` | Program State、structure layer、node identity、incomplete state | source 座標、operation の意味論 |
| `docs/design/SOURCE_MODEL.ja.md` | source representation、座標、structure との mapping、projection | operation の意味論 |
| `docs/design/OPERATION_MODEL.ja.md` | structural operation の意味論、適用、replay、composition | lineage |
| `docs/design/PROVENANCE_MODEL.ja.md` | state / operation / node の lineage | operation の意味論そのもの |
| `docs/design/ARCHITECTURE.ja.md` | 各 model の layer / crate / binding への配置、current / target gap | 経緯、進捗 |
| `docs/design/decisions/NNNN-*.ja.md` | 確定した判断と根拠、却下した案（ADR 1 件 1 ファイル） | 進捗、次の作業 |
| `docs/release/RELEASE_POLICY.ja.md` | release unit、versioning、compatibility、tag の規約 | 次 release の scope |
| `docs/release/RELEASE_PROCESS.ja.md` | build、検証、tag、publish の反復手順 | release 対象の scope 判断 |
| `docs/release/NEXT_RELEASE.ja.md` | 次の 1 release の scope、non-goal、evidence gate | release 手順そのもの |

- `docs/ACTION_ITEMS.ja.md` は「直近の作業順」→「Current Baseline」→「Capability Status」の順とする。更新したら冒頭の日付を見直し、完了した項目を消す。
- `docs/design/decisions/` は ADR 1 件を 1 ファイルにし、`README.md` に採番済みの索引を置く。番号は再利用しない。

### 図

- 図は Mermaid で書き、文書の中に ` ```mermaid ` のコードブロックとして置く。GitHub と VSCode で
  そのまま図として表示され、差分も文字として読める。
- 形式的に表現できるものは図にする。状態の遷移は `stateDiagram-v2`、手順と分岐は `flowchart`、
  やり取りの順序は `sequenceDiagram` を使用する。図の後に、要点を地の文か表で補う。
- 遷移先が 1 つの状態に集まって矢印が重なるときは、複合状態（`state "…" as X { … }`）で
  まとめ、外向きの遷移を 1 本にする。
- 図を書いたら、描画して確認する。Mermaid は構文が通っても、ラベルの重なりで読めないことがある。

## 実装に追従させるとき

1. 変更したコードに対応する文書を上の表から特定する（layer / crate 構成なら ARCHITECTURE、
   operation の意味論なら OPERATION_MODEL、進捗なら ACTION_ITEMS）。
2. 件数・ファイル名・関数名を実物で確認してから書く。
3. `ACTION_ITEMS.ja.md` の冒頭の日付を更新し、完了した項目を消す。
4. 文書だけの変更は `docs: 概要` のコミットにする（既存の履歴に合わせる）。

## 書き終えたら

- 各段落のトピックセンテンスだけを読み、筋が通るか確認する。
- 各文の文頭が直前までに出た情報で始まっているか確認する（新情報の後置）。
- 「使う」「やる」などの話し言葉が残っていないか検索する。
- 「〜することができる」「〜を行う」などの冗長な言い回しや、言い方を変えただけの重複が残っていないか確認する。
- 地の文の段落が全角空白で始まっているか確認する。
- 文章の良し悪しは書いた本人には見えにくい。ユーザーにレビューを依頼し、指摘を規約に反映する。
