# Astars Architecture Decision Records

　このディレクトリは、Astars の設計上の選択と、その理由・代替案・影響を記録する。

　ADR は target model の代わりではない。現在有効な意味論と不変条件は `docs/design/*_MODEL.ja.md` に記載し、ADR には「なぜその選択を採用したか」を残す。

　ファイル名の形式・本文の節構成は `design-docs-authoring` skill（`.claude/skills/design-docs-authoring/`）が定める。

## Decision Index

- [0001: State-local Node Identity and Controlled Errors](0001-state-local-node-identity-and-controlled-errors.ja.md)
- [0002: Stage 2 Source Splice and Incremental Re-parse](0002-stage-2-source-splice-and-incremental-reparse.ja.md)
- [0003: Analysis-neutral Field Navigation](0003-analysis-neutral-field-navigation.ja.md)
- [0004: Independent Source Diff Is Inferred Correspondence](0004-independent-source-diff-is-inferred.ja.md)
- [0005: Stage 3 Minimum Operation Set: Delete and Relative Insertion](0005-stage-3-minimum-operation-set.ja.md)

今後の ADR 候補:

- `Point.column` に byte column を採用する理由
- `source_of` を lossy UTF-8 view とする理由
- parser recovery diagnostics を tree-sitter の `ERROR` / `MISSING` から得る理由
