//! Records and enums as the elements of sets and as the keys of maps.

use std::{
    collections::{HashMap, HashSet},
    hash::{Hash, Hasher},
    sync::Arc,
    time::{Duration, SystemTime},
};

#[derive(uniffi::Enum, Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Color {
    Red,
    Green,
    Blue,
}

#[derive(uniffi::Record, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Point {
    pub x: i32,
    pub y: i32,
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Shape {
    Dot,
    Circle { center: Point, radius: u32 },
    Polygon(Vec<Point>),
    Tagged(String, Color),
}

/// A key made of the other types and of the builtin ones that C++ has no hash for.
#[derive(uniffi::Record, Clone, Debug, PartialEq, Eq, Hash)]
pub struct Key {
    pub name: String,
    pub origin: Point,
    pub shape: Shape,
    pub color: Color,
    pub alias: Option<String>,
    pub nearest: Option<Point>,
    pub path: Vec<Point>,
    pub digest: Vec<u8>,
    pub created: SystemTime,
    pub ttl: Duration,
}

/// Holds sets and maps of the other types, which have to be hashable where it is defined.
#[derive(uniffi::Record, Clone, Debug, PartialEq, Eq)]
pub struct Bag {
    pub points: HashSet<Point>,
    pub shapes: HashSet<Shape>,
    pub by_key: HashMap<Key, Point>,
    pub by_shape: HashMap<Shape, Vec<Key>>,
}

/// Holds sets and maps with keys that C++ has no hash of its own for.
#[derive(uniffi::Record, Clone, Debug, PartialEq, Eq)]
pub struct Index {
    pub digests: HashSet<Vec<u8>>,
    pub by_path: HashMap<Vec<Point>, String>,
    pub seen: HashSet<SystemTime>,
    pub timeouts: HashMap<Duration, u32>,
}

#[derive(uniffi::Enum, Clone, Debug, PartialEq, Eq, Hash)]
pub enum Tree {
    Leaf(i32),
    Node { left: Box<Tree>, right: Box<Tree> },
    Many(Vec<Tree>),
}

/// Only exports `Eq`, which ignores the case. It is hashed by its fields.
#[derive(uniffi::Record, Clone, Debug)]
#[uniffi::export(Eq)]
pub struct Label {
    pub text: String,
}

impl PartialEq for Label {
    fn eq(&self, other: &Self) -> bool {
        self.text.eq_ignore_ascii_case(&other.text)
    }
}

impl Eq for Label {}

/// Only exports `Hash`, which ignores the note. It is compared by its fields.
#[derive(uniffi::Record, Clone, Debug, PartialEq, Eq)]
#[uniffi::export(Hash)]
pub struct Badge {
    pub id: u32,
    pub note: String,
}

impl Hash for Badge {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.id.hash(state);
    }
}

#[derive(uniffi::Object, Debug)]
pub struct Token {
    id: u32,
}

#[uniffi::export]
impl Token {
    #[uniffi::constructor]
    pub fn new(id: u32) -> Arc<Self> {
        Arc::new(Self { id })
    }

    pub fn id(&self) -> u32 {
        self.id
    }
}

/// Holds an object, so it is neither compared nor hashed.
#[derive(uniffi::Record, Clone, Debug)]
pub struct Session {
    pub token: Arc<Token>,
    pub user: String,
}

/// Holds an object as well, but Rust compares and hashes it, by the seat only.
#[derive(uniffi::Record, Clone, Debug)]
#[uniffi::export(Eq, Hash)]
pub struct Ticket {
    pub token: Arc<Token>,
    pub seat: u32,
}

impl PartialEq for Ticket {
    fn eq(&self, other: &Self) -> bool {
        self.seat == other.seat
    }
}

impl Eq for Ticket {}

impl Hash for Ticket {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.seat.hash(state);
    }
}

/// Holds an object and only exports `Eq`, so it is neither compared nor hashed.
#[derive(uniffi::Record, Clone, Debug)]
#[uniffi::export(Eq)]
pub struct Pass {
    pub token: Arc<Token>,
    pub gate: u32,
}

impl PartialEq for Pass {
    fn eq(&self, other: &Self) -> bool {
        self.gate == other.gate
    }
}

impl Eq for Pass {}

/// Holds objects through other types, so it is neither compared nor hashed.
#[derive(uniffi::Record, Clone, Debug)]
pub struct Lobby {
    pub host: Session,
    pub guests: Vec<Session>,
    pub spare: Option<Arc<Token>>,
}

#[uniffi::export]
pub fn roundtrip_shapes(shapes: HashSet<Shape>) -> HashSet<Shape> {
    shapes
}

#[uniffi::export]
pub fn roundtrip_trees(trees: HashSet<Tree>) -> HashSet<Tree> {
    trees
}

#[uniffi::export]
pub fn roundtrip_keys(keys: HashMap<Key, String>) -> HashMap<Key, String> {
    keys
}

#[uniffi::export]
pub fn roundtrip_bag(bag: Bag) -> Bag {
    bag
}

#[uniffi::export]
pub fn roundtrip_digests(digests: HashSet<Vec<u8>>) -> HashSet<Vec<u8>> {
    digests
}

#[uniffi::export]
pub fn roundtrip_paths(paths: HashMap<Vec<Point>, String>) -> HashMap<Vec<Point>, String> {
    paths
}

#[uniffi::export]
pub fn roundtrip_times(times: HashSet<SystemTime>) -> HashSet<SystemTime> {
    times
}

#[uniffi::export]
pub fn roundtrip_timeouts(timeouts: HashMap<Duration, u32>) -> HashMap<Duration, u32> {
    timeouts
}

#[uniffi::export]
pub fn roundtrip_optional_names(
    names: HashSet<Option<Vec<String>>>,
) -> HashSet<Option<Vec<String>>> {
    names
}

#[uniffi::export]
pub fn roundtrip_index(index: Index) -> Index {
    index
}

/// A custom type over bytes, which C++ has no hash of its own for both.
#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct Digest(pub Vec<u8>);

uniffi::custom_newtype!(Digest, Vec<u8>);

#[uniffi::export]
pub fn roundtrip_custom_digests(digests: HashSet<Digest>) -> HashSet<Digest> {
    digests
}

#[uniffi::export]
pub fn roundtrip_colors(colors: HashMap<Color, u32>) -> HashMap<Color, u32> {
    colors
}

#[uniffi::export]
pub fn roundtrip_optional_points(points: HashSet<Option<Point>>) -> HashSet<Option<Point>> {
    points
}

/// How many times each shape occurs, as a map that Rust builds.
#[uniffi::export]
pub fn count_shapes(shapes: Vec<Shape>) -> HashMap<Shape, u32> {
    let mut counts = HashMap::new();
    for shape in shapes {
        *counts.entry(shape).or_insert(0) += 1;
    }
    counts
}

uniffi::setup_scaffolding!("hashable_types");
