---
name: git-workflow
description: Astars の branch・merge・tag の規約とする。branch を作成・merge・tag 付けするときに必ず読む。release unit・versioning・compatibility の規約は release-policy（docs/release/RELEASE_POLICY.ja.md）が定める。
---

# Git Workflow

　branch・merge・tag の規約とする。release unit・versioning・compatibility は [docs/release/RELEASE_POLICY.ja.md](../../../docs/release/RELEASE_POLICY.ja.md) が定め、release 作業の具体的な手順は [docs/release/RELEASE_PROCESS.ja.md](../../../docs/release/RELEASE_PROCESS.ja.md) が定める。

## Commit

- commit は、ユーザーからの明示的な指示があるまで作成しない。ファイルの編集自体は指示を待たずに進めてよい。
- push・他 branch への merge も同様に、ユーザーからの明示的な指示があるまで行わない。

## Branch

```mermaid
flowchart LR
  Main["main<br/>integration / releasable"]
  Feature["feature/*"]
  Release["release/&lt;version&gt;<br/>when needed"]
  Hotfix["hotfix/*"]
  Tag["vX.Y.Z"]

  Main --> Feature --> Main
  Main --> Release --> Main
  Main --> Hotfix --> Main
  Main --> Tag
```

- `main` は統合 branch とし、常に build / test 可能な状態を保つ。HEAD が常に最新 release tag と一致する必要はない。
- `feature/<name>` は一つの明確な scope を持ち、merge 後に閉じる。
- `release/<version>` は、release 準備を複数 commit で行う場合にだけ使用する。
- `hotfix/<name>` も通常の review / verification を通して `main` へ戻す。
- publish 対象 commit は `main` に存在する状態にし、その commit へ tag を付ける。

## Merge

- feature branch を統合 branch へ merge するときは `--no-ff` を使用し、fast-forward merge は行わない。各作業単位の履歴を merge commit として残すためである。
- 複数の作業単位が 1 つの作業で混在した場合は、branch を作業単位ごとに分け、それぞれを個別に merge する。

## Tag

- tag は `vMAJOR.MINOR.PATCH` 形式の annotated tag とする。
- tag が指す commit と publish artifact の source を一致させる。
- tag の移動や、publish 済み tag の上書きをしない。
