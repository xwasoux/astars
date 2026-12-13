# Astars の戦略

　Astars は、プログラムを構造として選択・変形し、その過程と結果を元のソースや構造との関係を保ったまま観測できるようにする。研究上の原点は、テキストの挿入・削除を文字列だけで扱うと失われる情報を、構文木やグラフ上の操作として分析することにある。

　この文書は利用要求、優先順位、Stage の順序と完了条件の正本とする。振る舞いの契約は [設計](DESIGN.ja.md)、現在地と検証の進め方は [開発](DEVELOPMENT.ja.md) を参照する。

## 対象と責務

　最初の利用者は program reduction、mutation、類似度分析、code model 評価などで variant を生成する研究者とする。次に、構造を指定して編集と再検査を行う LLM coding agent の開発者を通じて、同じ操作モデルを別の用途でも使えるか検証する。

　core は構造の表現・検索、ソースとの対応、編集操作、派生関係を提供する。pruning や migration の選択、類似度やモデルの評価、review 判定、可視化と配布用サービスは downstream が担う。構文上の診断から、意味的正しさやコンパイル成功までは保証しない。

　ソースとの対応と parser 型の隔離を保ち、構造を観測し、編集し、結果を再び調べる一連の流れを優先する。構文不完全な結果も観測対象とする。既知の操作で生じた欠落はその操作から説明し、単独で与えられた不正ソースでは parser が観測した構造と診断を返す。由来の分からない編集意図は仮定しない。

　まず Python の研究 workflow で実証し、Node binding では agent 統合を検証する。Rust core を共有し、ランタイムによる API の外形差は各 binding が吸収する。CLI、selector DSL、追加パッケージは具体的な利用要求が出た時点で判断する。第2言語の追加は operation と lineage の一般性を検証する節目とし、Stage 3 の実証後に候補を検討する。着手に必要な lineage の範囲と時期は未決定とする。

## ユースケース

### 研究用 variant

- **A — Sequential Pruning**。直前の variant に削除を重ね、各結果の親と操作列を辿る。
- **B — Independent Subtree Variants**。共通の origin から異なる部分木を削除し、互いに独立した variant として比較する。
- **C — Incomplete Intermediate State**。例えば `value = x + 1` の右辺を削除したとき、結果のソースと診断を観測し、最終的には欠落と元の右辺・削除操作との関係も辿る。
- **D — Edit Dataset Generation**。入力、結果、対象、操作列、診断、派生関係を再現可能な形で出力し、downstream が評価値やデータ分割を関連づける。

　全体の実証では、一つの Python 入力から A と B を生成し、C を含めて保持する。元の状態、親の操作、対象を問い合わせ、D の実験で再現できることを確認する。利用者の workflow は公開 API で成立させる。

### LLM による構造指定の編集

- **E — Structure-Addressed Replacement**。関数 `process` の body を識別して置換し、結果と診断を確認する。
- **F — Relative Insertion**。`return` の直前へ `validate(value)` を追加する。位置をノードとの関係で指定し、改行・字下げ・区切り文字をどこが扱うかは実例を基に決める。
- **G — Operation Plan**。構造で対象を指定した操作列を受け取り、適用結果を各操作に対応づける。対象が存在しない、または一意でない場合は明示し、不完全な結果も診断付きで観測できるようにする。

　利用者が周囲のソースを転記せずに済むことと、同じ操作モデルが研究用 variant 生成でも使えることを確認する。

### 将来の検証候補

　独立した木の structural diff、repository mining、refactoring、review、test impact、可視化は、core の再利用性を検証する用途の候補とする。

## 段階と完了条件

　各 Stage の完了には、公開 API を通じて利用シナリオが成立する証拠と、関連する設計契約・不変条件を満たす証拠の両方が必要となる。ここには Stage ごとの到達条件を置く。検証の進め方は [開発プロセス](DEVELOPMENT.ja.md#開発の進め方)、各 Stage の具体例と実測は [検証記録](DEVELOPMENT.ja.md#stage-別の検証記録) を参照する。

### Stage 1 — Parse and Source Mapping

　Python の文字列・bytes・ファイルを parse し、公開 API で木を辿り、kind・field・ソース位置でノードを取得できる。ノードと対象 revision 上のソース範囲を対応づけ、構文エラーは診断として観測できる。binding の公開 API に parser 固有型が漏れないことを確認する。

### Stage 2 — Structure-Addressed Source Edit

　文・式・部分木を選んで一回の削除または置換を適用し、構文が成立する結果と構文不完全な結果を、ソースと診断つきで取り出せる。reference workflow では byte offset を手入力せずに対象を解決し、編集対象外のソースが保たれることを確認する。Python / Node の少なくとも一方の実ランタイムでこの流れを自動テストし、不正な ID・offset、深い木、FFI 境界の失敗を制御できることを検証する。

　削除の最初の実証では、同じ入力から、文全体を削除して構文が保たれる結果と、必須の代入右辺を削除して構文が不完全になる結果をそれぞれ得る。どちらも編集後の木とソースを観測でき、後者では構文診断を取得できることを確認する。元の状態と対象範囲外の bytes の保持は [削除の契約](DESIGN.ja.md#ソース削除の契約) に従う。

### Stage 3 — First-Class Structural Edit Operations

　編集の意図・対象・前提・payload を操作値として表現する。Stage 2 の variant 生成を操作列として保存し、同じ origin で合意した同一性の基準を満たす結果を再生できる。対象の欠落・曖昧性・別 state への誤適用を検出し、操作と結果 state・診断を関連づけ、研究と agent の両 workflow で同じモデルを使えることを確認する。最小の操作集合は実証を踏まえて決める。

### Stage 4 — Variant and Lineage Model

　A・B を実証し、累積編集と同じ origin からの独立分岐を共通モデルで区別する。各 variant から origin と操作列を辿り、元ノードの対応や削除後の由来を問い合わせられる。派生関係を出力し、各 state に外部の評価値を関連づけられることを確認する。

### Stage 5 — Graph-Native Transformation and Incomplete States

　プログラムグラフに対し、細粒度の要素から部分木まで構造の挿入・削除・移動・移植を行う。source が不完全、または投影できない場合も、欠落・由来・操作を保持する。操作列の合成・再生、source の投影、variant dataset の出力を検証し、研究 workflow と agent の operation plan が同じグラフモデル上で成立することを確認する。

### 段階を通じた品質

　入力検証、深い木と FFI の堅牢性、座標系の一貫性、実ランタイムでのテスト、操作と state の観測・出力、配布物と文書の整合性を継続的に確認する。性能は実際の研究 workflow の規模で測る。構造を正規化する方法、欠落の表現、投影時の整形などの選択は、段階ごとに得た証拠を基に決める。
