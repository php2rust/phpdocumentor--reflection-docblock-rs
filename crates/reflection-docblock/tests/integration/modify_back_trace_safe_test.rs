//! Upstream: phpdocumentor/reflection-docblock tests/integration/ModifyBackTraceSafeTest.php
//!
//! PHP checks that flattening the backtrace of an `InvalidTag`'s error
//! does not change the arguments of the calls on the stack. A Rust error
//! has no backtrace; the traversal is kept to show that creating a
//! docblock inside it leaves the nodes as they are.

use crate::common::doc_block_factory;

#[derive(Debug, Clone, Default, PartialEq)]
struct Node {
    children: Vec<Self>,
}

#[expect(
    clippy::unwrap_used,
    reason = "a test helper; it panics as a test does"
)]
fn callback(class: Node) -> Node {
    let docblock = " /**
  * @see sql.php
  */";
    doc_block_factory().create(docblock, None, None).unwrap();
    class
}

fn traverse_node(node: Node) -> Node {
    if !node.children.is_empty() {
        traverse_array(node.children.clone());
    }
    node
}

fn traverse_array(nodes: Vec<Node>) -> Vec<Node> {
    nodes
        .into_iter()
        .map(|node| traverse_node(callback(node)))
        .collect()
}

#[test]
fn testBackTraceModificationDoesNotImpactFunctionArguments() {
    let parent = Node {
        children: vec![Node::default(), Node::default()],
    };
    let nodes = vec![Node::default(), parent];
    assert_eq!(nodes.clone(), traverse_array(nodes));
}
