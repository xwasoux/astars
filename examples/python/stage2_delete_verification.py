"""Astars Rust core - Stage 2 verification (Python binding).

docs/DEVELOPMENT.ja.md の「Stage 2 構造を指定した削除」で定義した固定2ケースを、
公開 API で再現する。期待・実測・差分は docs/DEVELOPMENT.ja.md の「実測と判定」に記録する。

Prerequisites (one-time build step, from bindings/python/):
    python3 -m venv .venv && source .venv/bin/activate
    pip install maturin
    maturin develop

Then run this file with that same venv active:
    python3 examples/python/stage2_delete_verification.py
"""

import _astars

SOURCE = "def process(x):\n    value = x + 1\n    print(value)\n    return value\n"


def case_a_delete_whole_statement(tree):
    print("\n=== Case A: 文全体の削除 (print(value)) ===")
    calls = tree.find("call")
    assert len(calls) == 1, calls
    call_id = calls[0]
    stmt_id = tree.node_info(call_id).parent
    assert tree.node_info(stmt_id).kind == "expression_statement"
    assert tree.source_of(stmt_id) == "print(value)"
    span = tree.span_of(stmt_id)
    print(f"  target: expression_statement {span} {tree.source_of(stmt_id)!r}")

    edit = tree.replace(stmt_id, "")
    new_tree = edit.tree
    print(f"  new root source: {new_tree.source_of(new_tree.root_id())!r}")

    diagnostics = new_tree.diagnostics()
    print(f"  diagnostics: {len(diagnostics)}")
    assert diagnostics == []

    assert new_tree.find("call") == []
    assignments = new_tree.find("assignment")
    assert len(assignments) == 1
    assert new_tree.source_of(assignments[0]) == "value = x + 1"
    returns = new_tree.find("return_statement")
    assert len(returns) == 1
    assert new_tree.source_of(returns[0]) == "return value"
    print("  assignment と return_statement は残り、call は消えた")

    # 編集前の木は引き続き元の対象とソースを観測できる。
    assert tree.source_of(stmt_id) == "print(value)"


def case_b_delete_assignment_right_field(tree):
    print("\n=== Case B: 代入右辺 (x + 1) だけの削除 ===")
    assignment_id = tree.find("assignment")[0]
    right_id = tree.child_by_field_name(assignment_id, "right")
    assert tree.source_of(right_id) == "x + 1"
    span = tree.span_of(right_id)
    print(f"  target: assignment.right {span} {tree.source_of(right_id)!r}")

    edit = tree.replace(right_id, "")
    new_tree = edit.tree
    print(f"  new root source: {new_tree.source_of(new_tree.root_id())!r}")

    diagnostics = new_tree.diagnostics()
    print(f"  diagnostics: {len(diagnostics)}")
    # 実測（判断待ち）: tree-sitter-python の grammar は `value = ` 直後の改行を
    # 区切りとして扱わず、後続の `print(value)` を同じ assignment の right field
    # として取り込む。診断は 0 件のまま、CPython では SyntaxError になる入力が
    # 構文エラー無しの assignment として観測される。
    assert diagnostics == []

    assignments = new_tree.find("assignment")
    assert len(assignments) == 1
    assert new_tree.source_of(assignments[0]) == "value = \n    print(value)"
    merged_right = new_tree.child_by_field_name(assignments[0], "right")
    assert new_tree.node_info(merged_right).kind == "call"
    assert new_tree.source_of(merged_right) == "print(value)"
    print("  print(value) が独立した文ではなく assignment.right に取り込まれた")

    returns = new_tree.find("return_statement")
    assert len(returns) == 1
    assert new_tree.source_of(returns[0]) == "return value"

    assert tree.source_of(right_id) == "x + 1"


def main():
    print(f"input: {SOURCE!r}")
    tree = _astars.parse_str(SOURCE, _astars.PyLang.Python).tree
    case_a_delete_whole_statement(tree)
    case_b_delete_assignment_right_field(tree)
    print("\nOK: 両ケースとも期待通りに観測できた")


if __name__ == "__main__":
    main()
