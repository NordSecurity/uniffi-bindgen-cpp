use std::{collections::HashMap, sync::Arc};

use uniffi_ext_types_export::{Coordinates, Counter, Direction, Greeter, Handle, Shape, Vehicle};

pub fn roundtrip_coord(coord: Coordinates) -> Coordinates {
    coord
}

pub fn roundtrip_coords(coords: Vec<Coordinates>) -> Vec<Coordinates> {
    coords
}

pub fn roundtrip_direction(dir: Direction) -> Direction {
    dir
}

pub fn roundtrip_handle(h: Handle) -> Handle {
    h
}

pub fn roundtrip_counter(c: Arc<Counter>) -> Arc<Counter> {
    c
}

pub struct Counters {
    pub counter: Arc<Counter>,
    pub label: u32,
}

pub fn roundtrip_counters(c: Counters) -> Counters {
    c
}

pub fn call_greeter(g: Arc<dyn Greeter>) -> String {
    g.greet()
}

pub fn roundtrip_opt_coord(c: Option<Coordinates>) -> Option<Coordinates> {
    c
}

pub fn roundtrip_opt_counter(c: Option<Arc<Counter>>) -> Option<Arc<Counter>> {
    c
}

pub fn roundtrip_shape(s: Shape) -> Shape {
    s
}

pub enum InnerShape {
    Empty,
    Hold { shape: Shape },
}

pub fn roundtrip_inner(i: InnerShape) -> InnerShape {
    i
}

pub fn roundtrip_coord_map(
    locations: HashMap<String, Coordinates>,
) -> HashMap<String, Coordinates> {
    locations
}

// A map keyed by a record from another crate, the hash of which is defined in its bindings
pub fn roundtrip_coord_names(names: HashMap<Coordinates, String>) -> HashMap<Coordinates, String> {
    names
}

pub fn roundtrip_counter_list(cs: Vec<Arc<Counter>>) -> Vec<Arc<Counter>> {
    cs
}

pub fn vehicle_year(v: Arc<dyn Vehicle>) -> i32 {
    v.year()
}

#[derive(uniffi::Object)]
pub struct LocalGreeter;

#[uniffi::export]
impl LocalGreeter {
    #[uniffi::constructor]
    pub fn new() -> Self {
        LocalGreeter
    }
}

#[uniffi::export]
impl Greeter for LocalGreeter {
    fn greet(&self) -> String {
        "local".to_string()
    }
}

// An error whose variants hold types from another crate
pub enum ExternalFieldsError {
    BadCoord { coord: Coordinates },
    BadDirection { direction: Direction },
    BadShape { shape: Shape },
}

impl std::fmt::Debug for ExternalFieldsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(match self {
            ExternalFieldsError::BadCoord { .. } => "BadCoord",
            ExternalFieldsError::BadDirection { .. } => "BadDirection",
            ExternalFieldsError::BadShape { .. } => "BadShape",
        })
    }
}

impl std::fmt::Display for ExternalFieldsError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl std::error::Error for ExternalFieldsError {}

pub fn oops_external(i: u16) -> Result<(), ExternalFieldsError> {
    match i {
        0 => Err(ExternalFieldsError::BadCoord {
            coord: Coordinates { x: 1, y: 2 },
        }),
        1 => Err(ExternalFieldsError::BadDirection {
            direction: Direction::South,
        }),
        2 => Err(ExternalFieldsError::BadShape {
            shape: Shape::Circle { radius: 1.5 },
        }),
        _ => panic!("unknown variant {i}"),
    }
}

pub fn roundtrip_external_error(e: ExternalFieldsError) -> ExternalFieldsError {
    e
}

uniffi::include_scaffolding!("ext_types_import");
