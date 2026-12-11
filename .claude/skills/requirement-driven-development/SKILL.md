---
name: requirement-driven-development
description: Astars で新しい capability や設計変更を進めるときの開発プロセス・開発スタイルの規約とする。requirement をどう導出し、model でどう検証し、ADR と implementation と test へどう落とすかを定義する。機能追加の検討、API を増やすかどうかの判断、stage や capability の完了判定のときに必ず読む。
---

# Requirement-Driven Development

　Astars で新しい capability や設計変更を進めるときの、開発プロセスと開発スタイルの規約とする。どこに書くかは `design-docs-authoring` skill、文章の文体は `document-style` skill に従い、ここでは進め方そのものを扱う。

## 開発スタイルの基本原則

- **Small, Composable, Reliable**: 機能数ではなく、少数の primitive を組み合わせて end-to-end workflow が成立することを優先する。新しい API は、具体的な workflow を止めていることが確認されてから追加する。
- **Staged Evolution**: 最終像（graph-native transformation と variant lineage）を固定し、そこへ一度に飛ばない。各 stage を独立して利用・検証可能にし、次段階の設計は実例から導く。
- **現在の実装を土台にする**: 現在の structure-addressed text edit を捨てて最終像を作り直すのではなく、parse、source mapping、node addressing、re-parse、diagnostics を後続 stage の execution substrate として育てる。

## Top-Down と Bottom-Up の両面から進める

　requirement は一方向からだけ導出しない。

- **top-down requirement**: 研究者や LLM tool 作者が何を達成し、どの結果を観測できる必要があるかを、具体的な scenario と利用者から見える outcome として定義する。根拠は `docs/strategy/USE_CASES.ja.md` が持つ。
- **bottom-up requirement**: program state、structure、source mapping、operation、provenance 等が満たすべき性質を、局所的に検証可能な capability、constraint、invariant として定義する。根拠は `docs/design/` の各 model 文書が持つ。

　top-down requirement は、内部型や実装方式を先に固定するために使わない。bottom-up requirement は、現在の実装上の都合をそのまま戦略上の要求へ昇格させるために使わない。

　ある capability は、internal invariant を満たしただけでも、demo が一度動いただけでも完了にしない。具体的 workflow が成立した証拠と、それを支える model / implementation の性質が検証された証拠の両方が揃って初めて完了とする。両者が衝突したら、どちらかを暗黙に優先せず、前提、trade-off、採用判断を明示する。

## Model を介して要求・実装・test を接続する

　requirement から implementation までを、自然言語上の対応だけに頼らず、model を介して接続する。

```text
top-down / bottom-up requirement
  -> abstract model と検証すべき性質
  -> 反例探索・形式的検査・実行可能な model による検証
  -> design decision / ADR
  -> implementation
  -> model-based test / property-based test / conformance test
  -> reference workflow による要求の検証
```

- 重要な state、relation、operation、invariant、failure、state transition は、実装へ直接埋め込む前に必要な粒度で model 化する
- model を作ること自体を成果にしない。model から design decision と test obligation を導き、実装が model へ適合することと reference workflow が requirement を満たすことの両方を確認する
- 形式手法は、Astars が責任を持つ program state、structure mapping、operation、provenance、incomplete state 等へ段階的に適用する。tree-sitter 自体、対象言語仕様全体、LLM の判断、downstream の評価関数まで Astars が証明することは目標にしない。外部 component は契約を持つ environment として扱い、Astars との境界で適合性を検証する
- 最初から最終 model 全体を形式化しない。各 stage で設計上の不確実性や破壊時の影響が大きい最小範囲を選び、有限 model checking、property-based testing、reference implementation との比較等を使い分ける
- 形式検証、有限範囲での反例不在、test 成功はそれぞれ保証の強さが異なるため、得られた evidence の範囲を過大に主張しない
- public semantics を変更する場合は、該当する model、invariant、test、reference workflow を同じ変更単位で見直す

## Capability より Workflow を完了条件にする

- 「API を実装した」だけで完了としない
- primary use case の一連の流れで使え、次の設計判断に必要な観測が得られたことを完了条件とする

## Consumer のない interface を増やさない

- CLI、selector DSL、service interface、追加 binding、追加言語は、primary / secondary workflow が実際に要求した時点で検討する
- 「汎用 engine ならいつか使う」という理由だけで primitive や interface を追加しない

## 設計判断の記録

- 要求が衝突したときの前提、trade-off、採用した設計判断は ADR として `docs/design/decisions/` へ記録する（形式は `design-docs-authoring` skill に従う）
- 長期的な判断は戦略・design model へ、具体的な設計判断は ADR へ記録する

## 適用例

　ADR 0005（Stage 3 の最小 operation 集合）はこの流れをそのまま辿った。`USE_CASES.ja.md` の Scenario A/B（pruning）と Scenario F（relative insertion）という top-down requirement と、`OPERATION_MODEL.ja.md` の Open Questions にあった「Stage 3 の最小 operation 集合」という bottom-up requirement を両方確認したうえで、両方の根拠がある `delete` と `insert_before` / `insert_after` だけを追加した。`move` はどちらの requirement にも根拠がなかったため追加せず、ADR にその判断を明記した。
