use std::{collections::HashMap, fmt};

// Self-recursive through `Box`, with docstrings, methods and uniffi traits.
/// A binary tree.
#[derive(uniffi::Enum, Debug, Clone, PartialEq, Eq)]
#[uniffi::export(Display, Eq)]
pub enum Tree {
    /// A leaf holding a value.
    Leaf(i32),
    /// A node with two subtrees.
    Node {
        /// The left subtree.
        left: Box<Tree>,
        right: Box<Tree>,
    },
}

impl fmt::Display for Tree {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Tree::Leaf(value) => write!(f, "{value}"),
            Tree::Node { left, right } => write!(f, "({left} {right})"),
        }
    }
}

#[uniffi::export]
impl Tree {
    pub fn depth(&self) -> u32 {
        match self {
            Tree::Leaf(_) => 0,
            Tree::Node { left, right } => 1 + left.depth().max(right.depth()),
        }
    }

    pub fn mirrored(&self) -> Tree {
        match self {
            Tree::Leaf(value) => Tree::Leaf(*value),
            Tree::Node { left, right } => Tree::Node {
                left: Box::new(right.mirrored()),
                right: Box::new(left.mirrored()),
            },
        }
    }
}

#[uniffi::export]
pub fn sum_tree(tree: Tree) -> i32 {
    match tree {
        Tree::Leaf(value) => value,
        Tree::Node { left, right } => sum_tree(*left) + sum_tree(*right),
    }
}

#[uniffi::export]
pub fn make_tree(depth: u32) -> Tree {
    fn build(depth: u32, next: &mut i32) -> Tree {
        if depth == 0 {
            *next += 1;
            Tree::Leaf(*next)
        } else {
            Tree::Node {
                left: Box::new(build(depth - 1, next)),
                right: Box::new(build(depth - 1, next)),
            }
        }
    }
    build(depth, &mut 0)
}

#[uniffi::export]
pub fn sum_trees(trees: Vec<Tree>) -> i32 {
    trees.into_iter().map(sum_tree).sum()
}

#[uniffi::export]
pub fn maybe_tree(depth: Option<u32>) -> Option<Tree> {
    depth.map(make_tree)
}

#[uniffi::export]
pub fn tree_map_roundtrip(trees: HashMap<String, Tree>) -> HashMap<String, Tree> {
    trees
}

// A recursive enum held by types that aren't recursive.
#[derive(uniffi::Record)]
pub struct Forest {
    pub root: Tree,
    pub trees: Vec<Tree>,
}

#[derive(uniffi::Enum)]
pub enum Wrapper {
    One(Tree),
    Many(Vec<Tree>),
}

#[uniffi::export]
pub fn forest_sum(forest: Forest) -> i32 {
    sum_tree(forest.root) + sum_trees(forest.trees)
}

#[uniffi::export]
pub fn forest_roundtrip(forest: Forest) -> Forest {
    forest
}

#[uniffi::export]
pub fn wrapper_sum(wrapper: Wrapper) -> i32 {
    match wrapper {
        Wrapper::One(tree) => sum_tree(tree),
        Wrapper::Many(trees) => sum_trees(trees),
    }
}

#[uniffi::export]
pub fn wrapper_roundtrip(wrapper: Wrapper) -> Wrapper {
    wrapper
}

// Mutually recursive through `Box`.
#[derive(uniffi::Enum, Debug)]
pub enum Expr {
    Lit(i32),
    If {
        cond: Box<BoolExpr>,
        then_: Box<Expr>,
        else_: Box<Expr>,
    },
}

#[derive(uniffi::Enum, Debug)]
pub enum BoolExpr {
    True_,
    False_,
    Not(Box<BoolExpr>),
    IsZero(Box<Expr>),
}

#[uniffi::export]
pub fn eval_expr(expr: Expr) -> i32 {
    match expr {
        Expr::Lit(value) => value,
        Expr::If { cond, then_, else_ } => {
            if eval_bool(*cond) {
                eval_expr(*then_)
            } else {
                eval_expr(*else_)
            }
        }
    }
}

#[uniffi::export]
pub fn eval_bool(expr: BoolExpr) -> bool {
    match expr {
        BoolExpr::True_ => true,
        BoolExpr::False_ => false,
        BoolExpr::Not(inner) => !eval_bool(*inner),
        BoolExpr::IsZero(inner) => eval_expr(*inner) == 0,
    }
}

#[uniffi::export]
pub fn expr_roundtrip(expr: Expr) -> Expr {
    expr
}

// Recursive through `Option<Box<T>>`.
#[derive(uniffi::Enum)]
pub enum LinkedList {
    Nil,
    Cons {
        head: i32,
        tail: Option<Box<LinkedList>>,
    },
}

#[uniffi::export]
pub fn list_sum(list: LinkedList) -> i32 {
    match list {
        LinkedList::Nil => 0,
        LinkedList::Cons { head, tail } => head + tail.map(|tail| list_sum(*tail)).unwrap_or(0),
    }
}

#[uniffi::export]
pub fn list_roundtrip(list: LinkedList) -> LinkedList {
    list
}

// Recursive through a map value.
#[derive(uniffi::Enum)]
pub enum Trie {
    Leaf(i32),
    Branch {
        children: HashMap<String, Box<Trie>>,
    },
}

#[uniffi::export]
pub fn trie_sum(trie: Trie) -> i32 {
    match trie {
        Trie::Leaf(value) => value,
        Trie::Branch { children } => children.into_values().map(|child| trie_sum(*child)).sum(),
    }
}

#[uniffi::export]
pub fn trie_roundtrip(trie: Trie) -> Trie {
    trie
}

// Self-recursive through `Vec` and a map, without `Box`.
#[derive(uniffi::Enum)]
pub enum Json {
    Null,
    Number(i32),
    Array(Vec<Json>),
    Object(HashMap<String, Json>),
}

/// Counts the values, including this one.
#[uniffi::export]
pub fn json_count(json: Json) -> u32 {
    match json {
        Json::Null | Json::Number(_) => 1,
        Json::Array(items) => 1 + items.into_iter().map(json_count).sum::<u32>(),
        Json::Object(fields) => 1 + fields.into_values().map(json_count).sum::<u32>(),
    }
}

#[uniffi::export]
pub fn json_roundtrip(json: Json) -> Json {
    json
}

// Recursive through a record.
#[derive(uniffi::Enum)]
pub enum RoseTree {
    Leaf(i32),
    Branch(RoseData),
}

#[derive(uniffi::Record)]
pub struct RoseData {
    pub value: i32,
    pub children: Vec<RoseTree>,
}

#[uniffi::export]
pub fn sum_rose_tree(tree: RoseTree) -> i32 {
    match tree {
        RoseTree::Leaf(value) => value,
        RoseTree::Branch(data) => {
            data.value + data.children.into_iter().map(sum_rose_tree).sum::<i32>()
        }
    }
}

#[uniffi::export]
pub fn rose_tree_roundtrip(tree: RoseTree) -> RoseTree {
    tree
}

// Mutually recursive through `Vec`, without `Box`.
#[derive(uniffi::Enum)]
pub enum Ping {
    Stop,
    Pongs(Vec<Pong>),
}

#[derive(uniffi::Enum)]
pub enum Pong {
    Pings(Vec<Ping>),
}

/// Counts the `Ping`s, including this one.
#[uniffi::export]
pub fn count_pings(ping: Ping) -> u32 {
    match ping {
        Ping::Stop => 1,
        Ping::Pongs(pongs) => {
            1 + pongs
                .into_iter()
                .map(|Pong::Pings(pings)| pings.into_iter().map(count_pings).sum::<u32>())
                .sum::<u32>()
        }
    }
}

#[uniffi::export]
pub fn ping_roundtrip(ping: Ping) -> Ping {
    ping
}

// Recursive error, also holding a recursive enum.
#[derive(Debug, uniffi::Error, thiserror::Error)]
pub enum EvalError {
    #[error("overflow")]
    Overflow,
    #[error("nested error")]
    Nested { inner: Box<EvalError> },
    #[error("bad expression")]
    BadExpr { expr: Expr },
}

#[uniffi::export]
pub fn reject_expr(expr: Expr) -> Result<(), EvalError> {
    Err(EvalError::BadExpr { expr })
}

#[uniffi::export]
pub fn maybe_throw_error(should_throw: bool) -> Result<i32, EvalError> {
    if should_throw {
        Err(EvalError::Nested {
            inner: Box::new(EvalError::Overflow),
        })
    } else {
        Ok(42)
    }
}

pub enum UdlTree {
    Leaf { value: i32 },
    Branch { children: Vec<UdlTree> },
    Named { children: HashMap<String, UdlTree> },
}

fn udl_tree_sum(tree: UdlTree) -> i32 {
    match tree {
        UdlTree::Leaf { value } => value,
        UdlTree::Branch { children } => children.into_iter().map(udl_tree_sum).sum(),
        UdlTree::Named { children } => children.into_values().map(udl_tree_sum).sum(),
    }
}

fn udl_tree_roundtrip(tree: UdlTree) -> UdlTree {
    tree
}

uniffi::include_scaffolding!("recursive_types");
