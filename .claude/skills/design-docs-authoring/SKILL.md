---
name: design-docs-authoring
description: Astars の docs/design/ 配下（model文書、ARCHITECTURE、ADR）に新しい内容をどこへ書くか、どの節構成にするかの規約とする。design文書を新規作成・更新するときに必ず読む。文章の文体・論理構造は document-style skill に従う。
---

# Design Docs Authoring

　`docs/design/` 配下の内容をどこへ書くか、どの節構成にするかの規約とする。文体・論理構造は `document-style` skill に従い、ここでは記載先と構成だけを扱う。

## 文書の分割方針

　design 文書は、実装時に発生した作業単位ではなく、Astars が所有する design model ごとに分割する。

```text
Strategy
  -> Program Model
      -> Source Model
      -> Operation Model
      -> Provenance Model
  -> Architecture
      -> crates / modules / bindings
```

- model 文書は、実装方式が変わっても維持すべき概念、意味論、不変条件を扱う
- architecture 文書は、各 model を crate / module / binding へどう配置するかを扱う
- ADR は、ある選択を採用した理由、代替案、結果を扱う
- action item や release 文書は、現在の進捗や作業順を扱う

## 記載先の判断基準

| 内容 | 記載先 |
| --- | --- |
| なぜ Astars を作るか | `docs/strategy/STRATEGY.ja.md` |
| 誰のどの workflow を改善するか | `docs/strategy/USE_CASES.ja.md` |
| どの順序で実装・実証するか | `docs/strategy/ROADMAP.ja.md` |
| program state / node / incomplete state の意味 | `docs/design/PROGRAM_MODEL.ja.md` |
| source / span / encoding / projection の意味 | `docs/design/SOURCE_MODEL.ja.md` |
| operation の意味と適用規約 | `docs/design/OPERATION_MODEL.ja.md` |
| state / node / operation の派生関係 | `docs/design/PROVENANCE_MODEL.ja.md` |
| model をどの module が所有するか | `docs/design/ARCHITECTURE.ja.md` |
| 特定の設計選択とその理由 | `docs/design/decisions/` |
| 現在の実装状況、次の短期作業 | `docs/ACTION_ITEMS.ja.md` |
| version / publish 単位の計画 | `docs/release/` |

　同じ事実を複数の文書に書かない。関連する内容は本文に書かず、該当する文書へリンクする。

## Model 文書の節構成

　model 文書（`PROGRAM_MODEL.ja.md` 等）では、最終的に必要な model と、現在実装済みの範囲を混同しない。各 model 文書は、必要に応じて次の節を持つ。

1. **Target Model**: 最終的に満たす意味論と不変条件
2. **Current Stage**: 現行実装が満たす範囲
3. **Known Gaps**: target との差
4. **Open Questions**: 未決定事項

　未実装であることは Target Model から削除する理由にはしない。一方、将来必要かもしれないというだけの機能を target として確定しない。

　Open Question が ADR で決定したら、該当項目を取り消し線にして ADR へのリンクを添え、Open Questions の節には残す（決定の経緯を追えるようにする）。

## 用語の規約

- **source**: bytes / text としての source code 表現
- **syntax structure**: parser が source から生成した構文構造
- **program structure**: Astars が所有し、操作・分析に利用する構造の総称
- **Program State**: source、structure、diagnostics、provenance を含む概念上の状態
- **operation**: Program State または program structure に適用する編集操作
- **variant**: origin state から operation によって派生した Program State
- **incomplete state**: 構造的編集等により構文・コンパイル上不完全になった Program State
- **lineage**: state / operation / node の派生関係

　`AST` は文脈によって raw parser tree、normalized tree、編集可能 graph を指し得るため、model が確定するまでは単独で曖昧に使わない。必要に応じて `tree-sitter CST`、`normalized AST`、`program graph` のように対象を明示する。

## ADR の書き方

　ADR（Architecture Decision Record）は、`docs/design/decisions/` へ 1 件 1 ファイルで置く。ファイル名は次の形式とする。

```text
NNNN-short-decision-title.ja.md
```

- `NNNN` は 4 桁の連番とする
- 一度割り当てた番号は再利用しない
- superseded になった ADR も削除しない

　本文は次の節構成に従う。

```markdown
# Decision title

Status: Proposed | Accepted | Superseded

## Context

この判断が必要になった背景と制約。

## Decision

採用する選択。

## Consequences

得られる性質、受け入れる制約、migration への影響。

## Alternatives

検討した代替案と採用しなかった理由。

## Related Documents

関連する model、implementation、test、置き換え先 ADR。
```

　ADR は target model の代わりではない。現在有効な意味論と不変条件は `docs/design/*_MODEL.ja.md` に記載し、ADR には「なぜその選択を採用したか」を残す。ADR を追加したら [docs/design/decisions/README.md](../../../docs/design/decisions/README.md) の Decision Index へ 1 行追加する。

## 実装に追従させるとき

1. 変更したコードに対応する model / ARCHITECTURE 文書を「記載先の判断基準」から特定する。
2. Target Model を変更する場合は、Current Stage / Known Gaps とのずれが無いか確認する。
3. 設計判断を新たに下した場合は、model 文書を直接書き換えず ADR を追加する。
4. 用語は「用語の規約」に揃え、文書内で言い換えない。
