//! `SyntaxTree` / `SyntaxNode`: the v0 program-structure type.
//!
//! See `docs/DESIGN.ja.md` for the implementation boundary and edit contract.
//!
//! v0 note: a `SyntaxNode` is tree-sitter's raw CST node, 1:1 - there is no
//! rule-based normalization yet (that would be a future `AstNode` layer on
//! top). `span` lives directly on the node because v0 has no many-to-many
//! raw-origin mapping need; if normalization is added later, that is when a
//! `SyntaxGraph`-style indirection would come back.
//!
//! `replace` / `EditResult` / `unchanged_in` are the v1 edit primitive (see
//! ADR 0002). v1 is deliberately naive:
//! source bytes are spliced with a plain copy (no Piece Table yet), and
//! "did this node change" is answered via `tree_sitter::Tree::changed_ranges`
//! rather than any `NodeId` bookkeeping across trees - a `NodeId` from the
//! old tree and a `NodeId` from the new tree are indices into two different
//! arenas and are never comparable directly.

use crate::diagnostics::{Diagnostic, Severity};
use crate::Lang;

/// Index into a `SyntaxTree`'s arena. Cheap to copy, safe to hand across the
/// FFI boundary to bindings - unlike a
/// borrowed `&SyntaxNode`, it has no lifetime tied to the tree.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct NodeId(u32);

impl NodeId {
    /// Escape hatch for binding crates, which can only pass plain integers
    /// across FFI and need to round-trip
    /// them back into `NodeId` to call `SyntaxTree` methods.
    pub fn as_u32(self) -> u32 {
        self.0
    }

    /// Inverse of `as_u32`. A `NodeId` built this way is only meaningful for
    /// the `SyntaxTree` it came from; passing an out-of-range value makes
    /// `SyntaxTree` methods panic. See the node identity contract in `docs/DESIGN.ja.md`.
    pub fn from_u32(value: u32) -> Self {
        NodeId(value)
    }
}

/// A byte range into the source, half-open `[start_byte, end_byte)`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ByteSpan {
    pub start_byte: usize,
    pub end_byte: usize,
}

/// A 0-based `(line, column)` position into the source. `column` is a byte
/// column, not a Unicode code point or grapheme cluster column (the resolved
/// decision in `docs/DESIGN.ja.md`'s "ソースと座標"). Kept
/// separate from `ByteSpan` rather than folded into it: `ByteSpan` is `Copy`
/// and used on every hot path (`span_of`, `EditResult.changed_ranges`
/// overlap checks), while a `Point` is only computed on demand via
/// `SyntaxTree::point_at`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Point {
    pub line: usize,
    pub column: usize,
}

#[derive(Debug, Clone)]
struct SyntaxNode {
    // tree_sitter::Node::kind() is tied to the tree's lifetime, not actually
    // 'static, so this is owned rather than borrowed.
    kind: String,
    field_name: Option<String>,
    span: ByteSpan,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
}

/// Parse result's normalized structure: an arena of `SyntaxNode`, plus enough
/// of the original parse to support future incremental edits.
///
/// `Clone` (`tree_sitter::Tree` is itself `Clone`, structurally shared) is
/// needed by binding crates: `EditResult.tree` can only be read out once
/// through `&EditResult` without consuming it, since `changed_ranges` stays
/// private and binding wrappers must keep the whole `EditResult` alive to
/// answer `unchanged_in` later.
#[derive(Clone)]
pub struct SyntaxTree {
    nodes: Vec<SyntaxNode>,
    root: NodeId,
    source: Vec<u8>,
    // Kept so the edit primitive can do `raw.edit(...)` +
    // `parser.parse(..., Some(&raw))` (ADR 0002)
    // instead of an unrelated from-scratch re-parse. Never exposed publicly:
    // SyntaxNode itself holds no tree-sitter type, so this stays an
    // implementation detail of SyntaxTree alone.
    raw: tree_sitter::Tree,
    // Needed to build a parser for re-parsing after an edit - SyntaxTree
    // only remembers the language, not a ready `tree_sitter::Parser`.
    lang: Lang,
}

impl SyntaxTree {
    pub(crate) fn from_tree_sitter(lang: Lang, raw: tree_sitter::Tree, source: Vec<u8>) -> Self {
        let mut nodes = Vec::new();
        let root = Self::build_node(raw.root_node(), None, None, &mut nodes);
        Self {
            nodes,
            root,
            source,
            raw,
            lang,
        }
    }

    fn build_node(
        ts_node: tree_sitter::Node,
        parent: Option<NodeId>,
        field_name: Option<&str>,
        nodes: &mut Vec<SyntaxNode>,
    ) -> NodeId {
        let my_id = NodeId(nodes.len() as u32);
        nodes.push(SyntaxNode {
            kind: ts_node.kind().to_string(),
            field_name: field_name.map(str::to_string),
            span: ByteSpan {
                start_byte: ts_node.start_byte(),
                end_byte: ts_node.end_byte(),
            },
            parent,
            children: Vec::new(),
        });

        let mut children = Vec::new();
        let mut cursor = ts_node.walk();
        if cursor.goto_first_child() {
            loop {
                let child_field_name = cursor.field_name();
                let child_id =
                    Self::build_node(cursor.node(), Some(my_id), child_field_name, nodes);
                children.push(child_id);
                if !cursor.goto_next_sibling() {
                    break;
                }
            }
        }
        nodes[my_id.0 as usize].children = children;

        my_id
    }

    /// Preorder traversal of the whole tree, starting at the root.
    pub fn walk(&self) -> impl Iterator<Item = NodeId> + '_ {
        Preorder {
            tree: self,
            stack: vec![self.root],
        }
    }

    /// All nodes whose tree-sitter kind equals `kind`, in preorder.
    pub fn find(&self, kind: &str) -> Vec<NodeId> {
        self.walk()
            .filter(|id| self.node(*id).kind == kind)
            .collect()
    }

    /// The most specific node covering `offset`, or `None` if `offset` is at
    /// or past the end of the source (half-open spans: EOF is never "inside").
    pub fn node_at(&self, offset: usize) -> Option<NodeId> {
        if !self.span_contains(self.root, offset) {
            return None;
        }
        let mut current = self.root;
        loop {
            let next = self
                .node(current)
                .children
                .iter()
                .copied()
                .find(|&child| self.span_contains(child, offset));
            match next {
                Some(child) => current = child,
                None => return Some(current),
            }
        }
    }

    pub fn span_of(&self, id: NodeId) -> ByteSpan {
        self.node(id).span
    }

    /// Lossily decodes the node's source bytes (invalid UTF-8 becomes
    /// U+FFFD), rather than panicking - `source` can contain invalid UTF-8
    /// when the tree came from `parse_bytes` on non-UTF-8 input (see
    /// `docs/DESIGN.ja.md`'s "ソースと座標"). Byte
    /// offsets from `span_of` stay correct either way; only this rendered
    /// text is lossy.
    pub fn source_of(&self, id: NodeId) -> String {
        let span = self.span_of(id);
        String::from_utf8_lossy(&self.source[span.start_byte..span.end_byte]).into_owned()
    }

    /// Converts a byte offset into this tree's source into a 0-based
    /// `(line, column)` `Point` (`column` is a byte column; see
    /// `docs/DESIGN.ja.md`'s "ソースと座標"). Call it on both
    /// ends of a `ByteSpan` to get a span's start/end points - there is no
    /// combined helper for that yet, since nothing needs one in v0.
    pub fn point_at(&self, byte_offset: usize) -> Point {
        let (line, column) = line_col_at(&self.source, byte_offset);
        Point { line, column }
    }

    pub fn root(&self) -> NodeId {
        self.root
    }

    pub fn lang(&self) -> Lang {
        self.lang
    }

    pub fn kind_of(&self, id: NodeId) -> &str {
        &self.node(id).kind
    }

    pub fn field_name_of(&self, id: NodeId) -> Option<&str> {
        self.node(id).field_name.as_deref()
    }

    pub fn parent_of(&self, id: NodeId) -> Option<NodeId> {
        self.node(id).parent
    }

    pub fn children_of(&self, id: NodeId) -> &[NodeId] {
        &self.node(id).children
    }

    /// The child of `id` whose field name (from `id`'s perspective) is
    /// `field_name` - the inverse direction of `field_name_of`. tree-sitter
    /// grammars already name fields like `name`, `left`/`right`, `body`; this
    /// just exposes that existing vocabulary rather than giving "name" (or
    /// any other field) special treatment in `astars-core` (see
    /// ADR 0003 - finding
    /// a node by name is `find(kind)` + this + `source_of`, composed by the
    /// caller, not a dedicated API). Returns the first match, mirroring
    /// `tree_sitter::Node::child_by_field_name`; a field that legitimately
    /// repeats has no multi-value counterpart in v1.
    pub fn child_by_field_name(&self, id: NodeId, field_name: &str) -> Option<NodeId> {
        self.children_of(id)
            .iter()
            .copied()
            .find(|&child| self.field_name_of(child) == Some(field_name))
    }

    /// Replace `target`'s source span with `new_text`, producing a new tree.
    /// `self` is untouched (immutable edit) - see ADR 0002. insert/delete are
    /// expressed as `replace` with
    /// an empty `target` span or an empty `new_text`, respectively; v1 does
    /// not add separate methods for them.
    ///
    /// Follows the decided edit policy: splice the source (v1: plain copy,
    /// no Piece Table yet), tell tree-sitter what changed via
    /// `tree.edit(InputEdit)`, then re-parse with the edited old tree passed
    /// in so unaffected subtrees are reused and `changed_ranges` becomes
    /// available.
    pub fn replace(&self, target: NodeId, new_text: &str) -> EditResult {
        let span = self.span_of(target);

        let mut new_source = Vec::with_capacity(
            self.source.len() - (span.end_byte - span.start_byte) + new_text.len(),
        );
        new_source.extend_from_slice(&self.source[..span.start_byte]);
        new_source.extend_from_slice(new_text.as_bytes());
        new_source.extend_from_slice(&self.source[span.end_byte..]);

        let new_end_byte = span.start_byte + new_text.len();
        let start_position = point_at(&self.source, span.start_byte);
        let old_end_position = point_at(&self.source, span.end_byte);
        let new_end_position = end_position_after_insert(start_position, new_text.as_bytes());

        let mut edited_raw = self.raw.clone();
        edited_raw.edit(&tree_sitter::InputEdit {
            start_byte: span.start_byte,
            old_end_byte: span.end_byte,
            new_end_byte,
            start_position,
            old_end_position,
            new_end_position,
        });

        let mut parser = crate::parse::parser_for(self.lang);
        let new_raw = parser
            .parse(&new_source, Some(&edited_raw))
            .expect("astars-core: re-parse after edit failed");

        let changed_ranges = edited_raw
            .changed_ranges(&new_raw)
            .map(|r| ByteSpan {
                start_byte: r.start_byte,
                end_byte: r.end_byte,
            })
            .collect();

        EditResult {
            tree: SyntaxTree::from_tree_sitter(self.lang, new_raw, new_source),
            // The literal old span we told tree-sitter was replaced - see
            // `EditResult`'s doc comment for why this, and not
            // `changed_ranges`, is what `unchanged_in` compares against.
            old_changed_ranges: vec![span],
            changed_ranges,
        }
    }

    /// Compares `self`'s source against `new_source` - two independent
    /// sources *not* connected by a `tree.edit()` lineage of their own (e.g.
    /// two versions of the same file, like a git diff) - and returns an
    /// `EditResult` as if `new_source` had been reached by editing `self`.
    /// See ADR 0004.
    ///
    /// Unlike `replace`, the edit here is not known in advance: it is
    /// recovered by diffing `self.source` against `new_source` line by line
    /// (via the `similar` crate, operating on raw bytes rather than `&str`
    /// so non-UTF-8 sources are fine - same policy as `parse_bytes`), then
    /// replaying each changed hunk as a `tree.edit(InputEdit)` call before a
    /// single re-parse. tree-sitter requires edits to be reported from the
    /// end of the document towards the start when there is more than one,
    /// so that an earlier (not-yet-applied) hunk's byte offsets - still
    /// expressed in `self.source`'s original coordinates - stay valid: nothing
    /// a reverse pass has touched so far is ever to the left of the hunk
    /// about to be applied.
    ///
    /// `v1` does not match nodes between `self` and the result the way
    /// GumTree-style tree-edit-distance would (see "v1 のスコープ外"):
    /// `unchanged_in` (on `self`) and `EditResult::unchanged` (on the
    /// result) only answer "did this byte range change", not "did this
    /// node move/rename to become that one".
    pub fn diff_with(&self, new_source: &[u8]) -> EditResult {
        let old_starts = line_starts(&self.source);
        let old_lines = lines_from_starts(&self.source, &old_starts);
        let new_starts = line_starts(new_source);
        let new_lines = lines_from_starts(new_source, &new_starts);

        let ops = similar::capture_diff_slices(similar::Algorithm::Myers, &old_lines, &new_lines);
        let hunks: Vec<(usize, usize, usize, usize)> = ops
            .iter()
            .filter(|op| !matches!(op, similar::DiffOp::Equal { .. }))
            .map(|op| {
                let old_range = op.old_range();
                let new_range = op.new_range();
                (
                    old_starts[old_range.start],
                    old_starts[old_range.end],
                    new_starts[new_range.start],
                    new_starts[new_range.end],
                )
            })
            .collect();

        let old_changed_ranges = hunks
            .iter()
            .map(|&(old_start, old_end, _, _)| ByteSpan {
                start_byte: old_start,
                end_byte: old_end,
            })
            .collect();

        let mut edited_raw = self.raw.clone();
        for &(old_start, old_end, new_start, new_end) in hunks.iter().rev() {
            let new_content = &new_source[new_start..new_end];
            let new_end_byte = old_start + new_content.len();
            let start_position = point_at(&self.source, old_start);
            let old_end_position = point_at(&self.source, old_end);
            let new_end_position = end_position_after_insert(start_position, new_content);

            edited_raw.edit(&tree_sitter::InputEdit {
                start_byte: old_start,
                old_end_byte: old_end,
                new_end_byte,
                start_position,
                old_end_position,
                new_end_position,
            });
        }

        let mut parser = crate::parse::parser_for(self.lang);
        let new_raw = parser
            .parse(new_source, Some(&edited_raw))
            .expect("astars-core: re-parse after diff failed");

        let changed_ranges = edited_raw
            .changed_ranges(&new_raw)
            .map(|r| ByteSpan {
                start_byte: r.start_byte,
                end_byte: r.end_byte,
            })
            .collect();

        EditResult {
            tree: SyntaxTree::from_tree_sitter(self.lang, new_raw, new_source.to_vec()),
            old_changed_ranges,
            changed_ranges,
        }
    }

    /// Did `id` (a node in `self`, the tree *before* `edit`) survive into
    /// `edit.tree` unchanged? Answered via byte-range overlap against
    /// `edit`'s `old_changed_ranges` (not `edit.changed_ranges` - see
    /// `EditResult`'s doc comment for why those are two different
    /// coordinate systems), and not `NodeId` equality - a `NodeId` in
    /// `self` and a `NodeId` in `edit.tree` index two different arenas and
    /// are never comparable directly (see the module-level doc comment).
    pub fn unchanged_in(&self, id: NodeId, edit: &EditResult) -> bool {
        let span = self.span_of(id);
        !edit
            .old_changed_ranges
            .iter()
            .any(|changed| spans_overlap(span, *changed))
    }

    /// Parser-recovery diagnostics for this tree: tree-sitter's `ERROR` /
    /// `MISSING` nodes, in preorder. Reads `self.raw` directly rather than
    /// walking the `SyntaxNode` arena, since recovery nodes are a
    /// tree-sitter-specific concept that `SyntaxNode` does not record (see
    /// `docs/DESIGN.ja.md`'s "不完全な状態").
    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let root = self.raw.root_node();
        if !root.has_error() {
            return Vec::new();
        }

        let mut diagnostics = Vec::new();
        let mut stack = vec![root];
        while let Some(node) = stack.pop() {
            if node.is_error() {
                diagnostics.push(Diagnostic {
                    severity: Severity::Error,
                    message: "syntax error".to_string(),
                    span: ByteSpan {
                        start_byte: node.start_byte(),
                        end_byte: node.end_byte(),
                    },
                });
            } else if node.is_missing() {
                diagnostics.push(Diagnostic {
                    severity: Severity::Error,
                    message: format!("missing syntax node: {}", node.kind()),
                    span: ByteSpan {
                        start_byte: node.start_byte(),
                        end_byte: node.end_byte(),
                    },
                });
            }

            let mut children = Vec::new();
            let mut cursor = node.walk();
            if cursor.goto_first_child() {
                loop {
                    children.push(cursor.node());
                    if !cursor.goto_next_sibling() {
                        break;
                    }
                }
            }
            stack.extend(children.into_iter().rev());
        }
        diagnostics
    }

    fn node(&self, id: NodeId) -> &SyntaxNode {
        &self.nodes[id.0 as usize]
    }

    fn span_contains(&self, id: NodeId, offset: usize) -> bool {
        let span = self.node(id).span;
        span.start_byte <= offset && offset < span.end_byte
    }
}

/// The result of `SyntaxTree::replace` or `SyntaxTree::diff_with`: the new
/// tree, plus enough to answer `unchanged_in` (old-tree side) and
/// `unchanged` (new-tree side) queries against the tree the edit (or diff)
/// started from.
///
/// Two separate changed-range fields, not one, because `tree_sitter::Tree::
/// changed_ranges` reports ranges in the *new* tree's byte coordinates (this
/// is what `.edit()` is for: it reshuffles the old tree's own bookkeeping to
/// match where everything would land post-edit, so the old and new trees
/// can be walked and compared in one shared coordinate space). `self.tree`
/// (post-edit) uses those same coordinates, so `changed_ranges` is correct
/// for it as-is. But `SyntaxTree`'s arena (`self.nodes`, built once at
/// construction) never gets that treatment - a `SyntaxTree` you already
/// hold keeps its original spans forever, in the *old* document's byte
/// coordinates. Comparing those directly against `changed_ranges` would
/// silently misfire for any edit that changes length (the two coordinate
/// spaces only coincide before the first edit point) - `old_changed_ranges`
/// exists so `unchanged_in` has something in the matching coordinate space:
/// the literal old-document byte ranges each edit (`replace`'s `target`
/// span, or `diff_with`'s hunks) was told to replace.
pub struct EditResult {
    pub tree: SyntaxTree,
    old_changed_ranges: Vec<ByteSpan>,
    changed_ranges: Vec<ByteSpan>,
}

impl EditResult {
    /// Did `id` (a node in `self.tree`, the tree produced by the edit)
    /// already exist, unchanged, before the edit? The symmetric counterpart
    /// of `SyntaxTree::unchanged_in`, checked from the new tree's side
    /// instead of the old tree's side - see ADR 0004.
    pub fn unchanged(&self, id: NodeId) -> bool {
        let span = self.tree.span_of(id);
        !self
            .changed_ranges
            .iter()
            .any(|changed| spans_overlap(span, *changed))
    }
}

fn spans_overlap(a: ByteSpan, b: ByteSpan) -> bool {
    a.start_byte < b.end_byte && b.start_byte < a.end_byte
}

/// 0-based `(line, column)` for a byte offset into `source`, scanning
/// linearly - fine for an occasional lookup (a single edit call, or
/// rendering one diagnostic), not optimized for repeated/bulk use (see
/// ADR 0002: Piece Table work is deferred, not v1 scope). Shared by
/// `point_at` (the `tree_sitter::Point` used internally by `replace`) and
/// `SyntaxTree::point_at` (the public `Point`), so the scan logic lives in
/// exactly one place.
fn line_col_at(source: &[u8], byte_offset: usize) -> (usize, usize) {
    let mut line = 0;
    let mut line_start = 0;
    for (i, &b) in source[..byte_offset].iter().enumerate() {
        if b == b'\n' {
            line += 1;
            line_start = i + 1;
        }
    }
    (line, byte_offset - line_start)
}

/// `tree_sitter::Point` (row, column) for a byte offset into `source`.
fn point_at(source: &[u8], byte_offset: usize) -> tree_sitter::Point {
    let (row, column) = line_col_at(source, byte_offset);
    tree_sitter::Point { row, column }
}

/// The `Point` reached after inserting `bytes` starting at `start`. Takes
/// raw bytes (not `&str`) so it works for `diff_with`'s hunks too, which may
/// come from non-UTF-8 `new_source` (same `parse_bytes` policy as elsewhere
/// in this module).
fn end_position_after_insert(start: tree_sitter::Point, bytes: &[u8]) -> tree_sitter::Point {
    match bytes.iter().rposition(|&b| b == b'\n') {
        None => tree_sitter::Point {
            row: start.row,
            column: start.column + bytes.len(),
        },
        Some(last_newline) => tree_sitter::Point {
            row: start.row + bytes.iter().filter(|&&b| b == b'\n').count(),
            column: bytes.len() - (last_newline + 1),
        },
    }
}

/// Byte offset where each line of `source` begins, plus a final sentinel
/// equal to `source.len()` - so `starts[i]..starts[i+1]` is line `i`'s byte
/// range for `i` in `0..starts.len()-1`, and a line index equal to
/// `starts.len() - 1` (one past the last real line) safely means "end of
/// source". Lines keep their trailing `\n` (if any), matching Python's
/// `str.splitlines(keepends=True)`, so concatenating all lines reproduces
/// `source` exactly - the hunk byte math in `diff_with` depends on that.
fn line_starts(source: &[u8]) -> Vec<usize> {
    let mut starts = vec![0usize];
    for (i, &b) in source.iter().enumerate() {
        if b == b'\n' {
            starts.push(i + 1);
        }
    }
    if starts.last() != Some(&source.len()) {
        starts.push(source.len());
    }
    starts
}

/// `source` split into lines (trailing `\n` kept), using `starts` from
/// `line_starts(source)`.
fn lines_from_starts<'a>(source: &'a [u8], starts: &[usize]) -> Vec<&'a [u8]> {
    starts.windows(2).map(|w| &source[w[0]..w[1]]).collect()
}

impl std::fmt::Debug for SyntaxTree {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SyntaxTree")
            .field("root", &self.root)
            .field("node_count", &self.nodes.len())
            .finish()
    }
}

struct Preorder<'a> {
    tree: &'a SyntaxTree,
    stack: Vec<NodeId>,
}

impl Iterator for Preorder<'_> {
    type Item = NodeId;

    fn next(&mut self) -> Option<NodeId> {
        let id = self.stack.pop()?;
        for &child in self.tree.node(id).children.iter().rev() {
            self.stack.push(child);
        }
        Some(id)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{parse_str, Lang};

    #[test]
    fn walk_visits_every_node_in_preorder_and_root_first() {
        let tree = parse_str("x = 1\n", Lang::Python).tree;
        let ids: Vec<NodeId> = tree.walk().collect();
        assert_eq!(ids.first(), Some(&tree.root));
        assert_eq!(ids.len(), tree.nodes.len());
    }

    #[test]
    fn find_returns_nodes_matching_kind() {
        let tree = parse_str("def hello():\n    return 1\n", Lang::Python).tree;
        let defs = tree.find("function_definition");
        assert_eq!(defs.len(), 1);
    }

    #[test]
    fn node_at_returns_most_specific_node() {
        let tree = parse_str("x = 1\n", Lang::Python).tree;
        let id = tree
            .node_at(0)
            .expect("offset 0 should be inside the module");
        // the most specific node at offset 0 should not be the whole module
        assert_ne!(tree.span_of(id), tree.span_of(tree.root));
    }

    #[test]
    fn node_at_returns_none_at_eof() {
        let source = "x = 1\n";
        let tree = parse_str(source, Lang::Python).tree;
        assert_eq!(tree.node_at(source.len()), None);
    }

    #[test]
    fn span_of_and_source_of_round_trip() {
        let source = "def hello():\n    return 1\n";
        let tree = parse_str(source, Lang::Python).tree;
        let id = tree.find("function_definition")[0];
        let span = tree.span_of(id);
        assert_eq!(&source[span.start_byte..span.end_byte], tree.source_of(id));
    }

    #[test]
    fn point_at_is_zero_based_line_and_byte_column() {
        let source = "x = 1\ny = 2\n";
        let tree = parse_str(source, Lang::Python).tree;

        assert_eq!(tree.point_at(0), Point { line: 0, column: 0 });
        // "y" is the first byte of the second line
        let y_offset = source.find('y').unwrap();
        assert_eq!(tree.point_at(y_offset), Point { line: 1, column: 0 });
    }

    #[test]
    fn point_at_matches_second_assignment_span_start() {
        let source = "x = 1\ny = 2\n";
        let tree = parse_str(source, Lang::Python).tree;
        let second = tree.find("assignment")[1];
        let span = tree.span_of(second);
        assert_eq!(tree.point_at(span.start_byte), Point { line: 1, column: 0 });
    }

    #[test]
    fn child_by_field_name_finds_function_by_name() {
        let source = "def hello(name):\n    return name\n\ndef bye():\n    pass\n";
        let tree = parse_str(source, Lang::Python).tree;

        let hello = tree
            .find("function_definition")
            .into_iter()
            .find(|&id| {
                tree.child_by_field_name(id, "name")
                    .map(|n| tree.source_of(n) == "hello")
                    .unwrap_or(false)
            })
            .expect("should find the function named hello");

        assert_eq!(tree.source_of(hello), "def hello(name):\n    return name");
    }

    #[test]
    fn child_by_field_name_finds_assignment_left_and_right() {
        let tree = parse_str("x = 1\n", Lang::Python).tree;
        let assignment = tree.find("assignment")[0];

        let left = tree
            .child_by_field_name(assignment, "left")
            .expect("left field");
        let right = tree
            .child_by_field_name(assignment, "right")
            .expect("right field");
        assert_eq!(tree.source_of(left), "x");
        assert_eq!(tree.source_of(right), "1");
    }

    #[test]
    fn child_by_field_name_returns_none_for_missing_field() {
        let tree = parse_str("x = 1\n", Lang::Python).tree;
        let assignment = tree.find("assignment")[0];
        assert_eq!(tree.child_by_field_name(assignment, "no_such_field"), None);
    }

    #[test]
    fn diff_with_marks_changed_line_and_leaves_others_unchanged() {
        let old_source = "x = 1\ny = 2\nz = 3\n";
        let new_source = "x = 1\ny = 99\nz = 3\n";
        let old_tree = parse_str(old_source, Lang::Python).tree;
        let [x_old, y_old, z_old] = old_tree.find("assignment")[..] else {
            panic!("expected 3 assignments");
        };

        let diff = old_tree.diff_with(new_source.as_bytes());
        assert_eq!(diff.tree.source_of(diff.tree.root()), new_source);

        assert!(old_tree.unchanged_in(x_old, &diff));
        assert!(!old_tree.unchanged_in(y_old, &diff));
        assert!(old_tree.unchanged_in(z_old, &diff));

        let [x_new, y_new, z_new] = diff.tree.find("assignment")[..] else {
            panic!("expected 3 assignments in the new tree");
        };
        assert!(diff.unchanged(x_new));
        assert!(!diff.unchanged(y_new));
        assert!(diff.unchanged(z_new));
    }

    #[test]
    fn diff_with_handles_two_separate_hunks_in_reverse_order() {
        // Two independent single-line changes (first and last line) with
        // unchanged lines in between - regression test for the "apply
        // hunks from the end of the document towards the start" rule: if
        // hunks were applied in document order instead, the second hunk's
        // byte offsets (computed against the *original* old_source) would
        // be stale once the first hunk had already shifted everything
        // after it.
        let old_source = "a = 1\nb = 2\nc = 3\nd = 4\n";
        let new_source = "a = 999\nb = 2\nc = 3\nd = 888\n";
        let old_tree = parse_str(old_source, Lang::Python).tree;
        let [a_old, b_old, c_old, d_old] = old_tree.find("assignment")[..] else {
            panic!("expected 4 assignments");
        };

        let diff = old_tree.diff_with(new_source.as_bytes());
        assert_eq!(diff.tree.source_of(diff.tree.root()), new_source);

        assert!(!old_tree.unchanged_in(a_old, &diff));
        assert!(old_tree.unchanged_in(b_old, &diff));
        assert!(old_tree.unchanged_in(c_old, &diff));
        assert!(!old_tree.unchanged_in(d_old, &diff));

        let new_assignments = diff.tree.find("assignment");
        assert_eq!(new_assignments.len(), 4);
        assert_eq!(diff.tree.source_of(new_assignments[0]), "a = 999");
        assert_eq!(diff.tree.source_of(new_assignments[3]), "d = 888");
    }

    #[test]
    fn diff_with_identical_source_changes_nothing() {
        let source = "x = 1\ny = 2\n";
        let old_tree = parse_str(source, Lang::Python).tree;
        let diff = old_tree.diff_with(source.as_bytes());

        for id in old_tree.walk() {
            assert!(
                old_tree.unchanged_in(id, &diff),
                "{:?} should be unchanged",
                id
            );
        }
        for id in diff.tree.walk() {
            assert!(diff.unchanged(id), "{:?} should be unchanged", id);
        }
    }

    #[test]
    fn diff_with_marks_inserted_line_as_not_unchanged() {
        let old_source = "x = 1\n";
        let new_source = "x = 1\ny = 2\n";
        let old_tree = parse_str(old_source, Lang::Python).tree;
        let x_old = old_tree.find("assignment")[0];

        let diff = old_tree.diff_with(new_source.as_bytes());
        assert!(old_tree.unchanged_in(x_old, &diff));

        let new_assignments = diff.tree.find("assignment");
        assert_eq!(new_assignments.len(), 2);
        assert!(diff.unchanged(new_assignments[0]));
        assert!(!diff.unchanged(new_assignments[1]));
    }

    #[test]
    fn diff_with_marks_deleted_line_as_not_unchanged_in() {
        let old_source = "x = 1\ny = 2\n";
        let new_source = "x = 1\n";
        let old_tree = parse_str(old_source, Lang::Python).tree;
        let [x_old, y_old] = old_tree.find("assignment")[..] else {
            panic!("expected 2 assignments");
        };

        let diff = old_tree.diff_with(new_source.as_bytes());
        assert!(old_tree.unchanged_in(x_old, &diff));
        assert!(!old_tree.unchanged_in(y_old, &diff));
        assert_eq!(diff.tree.find("assignment").len(), 1);
    }

    #[test]
    fn replace_updates_source_and_reports_correct_changed_status() {
        let source = "x = 1\ny = 2\n";
        let tree = parse_str(source, Lang::Python).tree;
        let assignments = tree.find("assignment");
        assert_eq!(assignments.len(), 2);
        let (first, second) = (assignments[0], assignments[1]);

        let edit = tree.replace(first, "x = 99");

        let new_assignments = edit.tree.find("assignment");
        assert_eq!(new_assignments.len(), 2);
        assert_eq!(edit.tree.source_of(new_assignments[0]), "x = 99");
        assert_eq!(edit.tree.source_of(new_assignments[1]), "y = 2");

        // the untouched statement survives; the edited one does not
        assert!(tree.unchanged_in(second, &edit));
        assert!(!tree.unchanged_in(first, &edit));
    }

    #[test]
    fn unchanged_in_is_correct_for_a_large_length_change() {
        // Regression test: a +1 byte replace ("x = 1" -> "x = 99") doesn't
        // exercise the old-tree-vs-new-tree coordinate distinction, since
        // `changed_ranges` (new-tree coordinates) and the old span happen
        // to land on the same boundary either way. A much larger length
        // change does, and previously caused `unchanged_in` to misreport an
        // untouched later node as changed (comparing old-tree byte spans
        // directly against new-tree-coordinate `changed_ranges`).
        let source = "x = 1\ny = 2\nz = 3\n";
        let tree = parse_str(source, Lang::Python).tree;
        let assignments = tree.find("assignment");
        assert_eq!(assignments.len(), 3);
        let (first, second, third) = (assignments[0], assignments[1], assignments[2]);

        let edit = tree.replace(first, "x = 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1");

        assert!(!tree.unchanged_in(first, &edit));
        assert!(tree.unchanged_in(second, &edit));
        assert!(tree.unchanged_in(third, &edit));
    }

    #[test]
    fn replace_with_multiline_text_reparses_correctly() {
        // regression test for end_position_after_insert: inserted text with
        // embedded newlines must not corrupt what follows it
        let source = "x = 1\ny = 2\n";
        let tree = parse_str(source, Lang::Python).tree;
        let first = tree.find("assignment")[0];

        let edit = tree.replace(first, "x = (\n    1 + 1\n)");
        assert_eq!(
            edit.tree.source_of(edit.tree.root()),
            "x = (\n    1 + 1\n)\ny = 2\n"
        );
        assert_eq!(edit.tree.find("assignment").len(), 2);
    }

    #[test]
    fn replace_can_delete_by_using_empty_text() {
        let source = "x = 1\ny = 2\n";
        let tree = parse_str(source, Lang::Python).tree;
        let first = tree.find("assignment")[0];

        let edit = tree.replace(first, "");

        // Note: tree-sitter-python's `module` node excludes a leading blank
        // line from its span, so `source_of(root())` is "y = 2\n" here, not
        // the full "\ny = 2\n" buffer - `source_of(root)` is not guaranteed
        // to cover 100% of the source when there is leading/trailing trivia.
        let remaining = edit.tree.find("assignment");
        assert_eq!(remaining.len(), 1);
        assert_eq!(edit.tree.source_of(remaining[0]), "y = 2");
    }

    // Stage 2 検証タスク（docs/DEVELOPMENT.ja.md の「Stage 2 構造を指定した削除」）: 固定2ケースで
    // `replace(target, "")` の working bytes を、core の splice 処理を経由しない独立参照関数
    // `delete_span_bytes` の計算結果と照合する。

    const STAGE2_SOURCE: &str =
        "def process(x):\n    value = x + 1\n    print(value)\n    return value\n";

    /// 入力 bytes と半開区間 `[start, end)` から `B[..start] + B[end..]` を計算する。
    /// `SyntaxTree::replace` の splice 実装を呼ばない独立した参照関数。
    fn delete_span_bytes(source: &[u8], start: usize, end: usize) -> Vec<u8> {
        let mut expected = Vec::with_capacity(source.len() - (end - start));
        expected.extend_from_slice(&source[..start]);
        expected.extend_from_slice(&source[end..]);
        expected
    }

    #[test]
    fn stage2_delete_whole_statement_matches_independent_reference_bytes() {
        let tree = parse_str(STAGE2_SOURCE, Lang::Python).tree;

        // 対象は construct から解決する: `print(value)` を含む expression_statement。
        let calls = tree.find("call");
        assert_eq!(calls.len(), 1, "expected exactly one call node");
        let stmt = tree
            .parent_of(calls[0])
            .expect("call node has a parent statement");
        assert_eq!(tree.kind_of(stmt), "expression_statement");
        assert_eq!(tree.source_of(stmt), "print(value)");

        let span = tree.span_of(stmt);
        let expected = delete_span_bytes(tree.source.as_slice(), span.start_byte, span.end_byte);

        let edit = tree.replace(stmt, "");

        // 照合には core 内部の working bytes 全体を使う（公開 API の `source_of(root)` は
        // 前後の trivia を含む保証が無いため使わない）。
        assert_eq!(edit.tree.source, expected);
        // 入力 state は破壊されない。
        assert_eq!(tree.source, STAGE2_SOURCE.as_bytes());

        // 実測: 構文診断は無く、代入と return は残り、呼び出し文だけが消える。
        assert!(edit.tree.diagnostics().is_empty());
        assert!(edit.tree.find("call").is_empty());
        let assignments = edit.tree.find("assignment");
        assert_eq!(assignments.len(), 1);
        assert_eq!(edit.tree.source_of(assignments[0]), "value = x + 1");
        let returns = edit.tree.find("return_statement");
        assert_eq!(returns.len(), 1);
        assert_eq!(edit.tree.source_of(returns[0]), "return value");

        // 編集前の木は引き続き元の対象とソースを観測できる。
        assert_eq!(tree.source_of(stmt), "print(value)");
    }

    #[test]
    fn stage2_delete_assignment_right_field_matches_independent_reference_bytes() {
        let tree = parse_str(STAGE2_SOURCE, Lang::Python).tree;

        // 対象は construct から解決する: 代入の `right` field。
        let assignment = tree.find("assignment")[0];
        assert_eq!(tree.source_of(assignment), "value = x + 1");
        let right = tree
            .child_by_field_name(assignment, "right")
            .expect("assignment has a right field");
        assert_eq!(tree.source_of(right), "x + 1");

        let span = tree.span_of(right);
        let expected = delete_span_bytes(tree.source.as_slice(), span.start_byte, span.end_byte);

        let edit = tree.replace(right, "");

        assert_eq!(edit.tree.source, expected);
        assert_eq!(tree.source, STAGE2_SOURCE.as_bytes());

        // 実測（判断待ち、docs/DEVELOPMENT.ja.md の「実測と判定」参照）: tree-sitter-python の
        // grammar は、`value = ` の直後の改行を区切りとして扱わず、後続の `print(value)` を
        // 同じ assignment の right field として取り込む。診断は 0 件のまま、
        // `value = \n    print(value)` という、本来の CPython では SyntaxError になる入力が
        // 構文エラー無しの assignment として観測される。
        assert!(edit.tree.diagnostics().is_empty());
        let assignments = edit.tree.find("assignment");
        assert_eq!(assignments.len(), 1);
        assert_eq!(
            edit.tree.source_of(assignments[0]),
            "value = \n    print(value)"
        );
        let merged_right = edit
            .tree
            .child_by_field_name(assignments[0], "right")
            .expect("right field after edit");
        assert_eq!(edit.tree.kind_of(merged_right), "call");
        assert_eq!(edit.tree.source_of(merged_right), "print(value)");

        // 独立した expression_statement としての `print(value)` は残らない。
        assert!(edit.tree.find("call").len() == 1);
        let returns = edit.tree.find("return_statement");
        assert_eq!(returns.len(), 1);
        assert_eq!(edit.tree.source_of(returns[0]), "return value");

        assert_eq!(tree.source_of(right), "x + 1");
    }
}
