use crate::bindings::cpp::{gen_cpp::filters::unboxed_type, CodeType};
use uniffi_bindgen::{
    interface::{Literal, Type},
    ComponentInterface,
};

use crate::bindings::cpp::gen_cpp::filters::CppCodeOracle;

#[derive(Debug)]
pub(crate) struct OptionalCodeType {
    inner: Type,
}

impl OptionalCodeType {
    pub(crate) fn new(inner: Type) -> Self {
        Self { inner }
    }

    pub(crate) fn can_dereference(inner_type: &Type, ci: &ComponentInterface) -> bool {
        match unboxed_type(inner_type) {
            Type::Object { .. } | Type::CallbackInterface { .. } => true,
            Type::Enum { name, .. } => ci.is_name_used_as_error(name),
            _ => false,
        }
    }
}

impl CodeType for OptionalCodeType {
    fn type_label(&self, ci: &ComponentInterface) -> String {
        if OptionalCodeType::can_dereference(&self.inner, ci) {
            CppCodeOracle.find(&self.inner).type_label(ci)
        } else {
            format!(
                "std::optional<{}>",
                CppCodeOracle.find(&self.inner).type_label(ci)
            )
        }
    }

    fn canonical_name(&self) -> String {
        format!(
            "Optional{}",
            CppCodeOracle.find(&self.inner).canonical_name(),
        )
    }

    fn literal(&self, literal: &Literal, ci: &ComponentInterface) -> String {
        match literal {
            Literal::None => {
                if OptionalCodeType::can_dereference(&self.inner, ci) {
                    "nullptr".into()
                } else {
                    "std::nullopt".into()
                }
            }
            _ => CppCodeOracle.find(&self.inner).literal(literal, ci),
        }
    }

    fn default_is_value_init(&self) -> bool {
        true // nullopt, empty vector, empty map
    }
}

#[derive(Debug)]
pub(crate) struct SequenceCodeType {
    inner: Type,
}

impl SequenceCodeType {
    pub(crate) fn new(inner: Type) -> Self {
        Self { inner }
    }
}

impl CodeType for SequenceCodeType {
    fn type_label(&self, ci: &ComponentInterface) -> String {
        format!(
            "std::vector<{}>",
            CppCodeOracle.find(&self.inner).type_label(ci)
        )
    }

    fn canonical_name(&self) -> String {
        format!(
            "Sequence{}",
            CppCodeOracle.find(&self.inner).canonical_name(),
        )
    }

    fn literal(&self, literal: &Literal, ci: &ComponentInterface) -> String {
        match literal {
            Literal::EmptySequence => "{}".into(),
            _ => CppCodeOracle.find(&self.inner).literal(literal, ci),
        }
    }

    fn default_is_value_init(&self) -> bool {
        true // nullopt, empty vector, empty map
    }
}

/// Whether a set or a map has to name a hasher for its keys, as C++ has no `std::hash` for
/// them. `uniffi::Hasher` works for any key, but the others keep the plain container type.
fn needs_hasher(key: &Type) -> bool {
    match key {
        Type::Bytes
        | Type::Sequence { .. }
        | Type::Timestamp
        | Type::Duration
        | Type::Set { .. }
        | Type::Map { .. } => true,
        Type::Optional { inner_type } | Type::Box { inner_type } => needs_hasher(inner_type),
        Type::Custom { builtin, .. } => needs_hasher(builtin),
        _ => false,
    }
}

fn hasher_argument(key: &Type, ci: &ComponentInterface) -> String {
    if needs_hasher(key) {
        format!(
            ", ::uniffi::Hasher<{}>",
            CppCodeOracle.find(key).type_label(ci)
        )
    } else {
        String::new()
    }
}

#[derive(Debug)]
pub(crate) struct SetCodeType {
    inner: Type,
}

impl SetCodeType {
    pub(crate) fn new(inner: Type) -> Self {
        Self { inner }
    }
}

impl CodeType for SetCodeType {
    fn type_label(&self, ci: &ComponentInterface) -> String {
        format!(
            "std::unordered_set<{}{}>",
            CppCodeOracle.find(&self.inner).type_label(ci),
            hasher_argument(&self.inner, ci),
        )
    }

    fn canonical_name(&self) -> String {
        format!(
            "HashSet{}",
            CppCodeOracle.find(&self.inner).canonical_name()
        )
    }

    fn literal(&self, literal: &Literal, ci: &ComponentInterface) -> String {
        // As of v0.32.2, #[uniffi(default = [])] on a set field is encoded as EmptySequence,
        // so it would fall through to the element type's literal() and abort generation.
        match literal {
            Literal::EmptySet | Literal::EmptySequence => "{}".into(),
            _ => CppCodeOracle.find(&self.inner).literal(literal, ci),
        }
    }

    fn default_is_value_init(&self) -> bool {
        true // nullopt, empty vector, empty map
    }
}

#[derive(Debug)]
pub(crate) struct MapCodeType {
    key: Type,
    value: Type,
}

impl MapCodeType {
    pub(crate) fn new(key: Type, value: Type) -> Self {
        Self { key, value }
    }

    fn key(&self) -> &Type {
        &self.key
    }

    fn value(&self) -> &Type {
        &self.value
    }
}

impl CodeType for MapCodeType {
    fn type_label(&self, ci: &ComponentInterface) -> String {
        format!(
            "std::unordered_map<{}, {}{}>",
            CppCodeOracle.find(self.key()).type_label(ci),
            CppCodeOracle.find(self.value()).type_label(ci),
            hasher_argument(self.key(), ci),
        )
    }

    fn canonical_name(&self) -> String {
        format!(
            "Map{}{}",
            CppCodeOracle.find(self.key()).canonical_name(),
            CppCodeOracle.find(self.value()).canonical_name(),
        )
    }

    fn literal(&self, literal: &Literal, ci: &ComponentInterface) -> String {
        match literal {
            Literal::EmptyMap => "{}".into(),
            _ => CppCodeOracle.find(&self.value).literal(literal, ci),
        }
    }

    fn default_is_value_init(&self) -> bool {
        true // nullopt, empty vector, empty map
    }
}
