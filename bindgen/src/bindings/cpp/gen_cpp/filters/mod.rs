use heck::{ToShoutySnakeCase, ToSnakeCase, ToUpperCamelCase};
use uniffi_bindgen::{
    interface::{
        Argument, AsType, DefaultValue, Enum, FfiType, Field, Literal, Method, Object, Record,
        Type, UniffiTraitMethods, Variant,
    },
    ComponentInterface,
};

use crate::bindings::cpp::{
    gen_cpp::{
        callback_interface, compounds, custom, enum_, miscellany, object, primitives, record,
    },
    CodeType,
};

use super::EnumStyle;

type Result<T> = std::result::Result<T, askama::Error>;

// Keywords and other commonly used words that are in fact macros that
// expand to expressions (like `errno`).
const RESERVED_CPP_WORDS: [&str; 100] = [
    // Keywords
    "alignas",
    "alignof",
    "and",
    "and_eq",
    "asm",
    "atomic_cancel",
    "atomic_commit",
    "atomic_noexcept",
    "auto",
    "bitand",
    "bitor",
    "bool",
    "break",
    "case",
    "catch",
    "char",
    "char8_t",
    "char16_t",
    "char32_t",
    "class",
    "compl",
    "concept",
    "const",
    "consteval",
    "constexpr",
    "constinit",
    "const_cast",
    "continue",
    "contract_assert",
    "co_await",
    "co_return",
    "co_yield",
    "decltype",
    "default",
    "delete",
    "do",
    "double",
    "dynamic_cast",
    "else",
    "enum",
    "explicit",
    "export",
    "extern",
    "false",
    "float",
    "for",
    "friend",
    "goto",
    "if",
    "inline",
    "int",
    "long",
    "mutable",
    "namespace",
    "new",
    "noexcept",
    "not",
    "not_eq",
    "nullptr",
    "operator",
    "or",
    "or_eq",
    "private",
    "protected",
    "public",
    "reflexpr",
    "register",
    "reinterpret_cast",
    "requires",
    "return",
    "short",
    "signed",
    "sizeof",
    "static",
    "static_assert",
    "static_cast",
    "struct",
    "switch",
    "synchronized",
    "template",
    "this",
    "thread_local",
    "throw",
    "true",
    "try",
    "typedef",
    "typeid",
    "typename",
    "union",
    "unsigned",
    "using",
    "virtual",
    "void",
    "volatile",
    "wchar_t",
    "while",
    "xor",
    "xor_eq",
    // Macros
    "errno",
    "assert",
];

#[derive(Clone)]
pub(crate) struct CppCodeOracle;

impl CppCodeOracle {
    pub(crate) fn find(&self, typ: &Type) -> Box<dyn CodeType> {
        typ.clone().as_type().as_codetype()
    }

    pub(crate) fn class_name(&self, nm: &str) -> String {
        nm.to_string().to_upper_camel_case()
    }

    pub(crate) fn enum_variant_name(&self, nm: &str, style: &EnumStyle) -> String {
        match style {
            EnumStyle::Capitalized => nm.to_string().to_shouty_snake_case(),
            EnumStyle::Google => format!("k{}", nm.to_string().to_upper_camel_case()),
        }
    }

    pub(crate) fn fn_name(&self, nm: &str) -> String {
        nm.to_string().to_snake_case()
    }

    pub(crate) fn var_name(&self, nm: &str) -> String {
        let mut name = nm.to_string().to_snake_case();
        if RESERVED_CPP_WORDS.contains(&&*name) {
            name.push('_');
        }
        name
    }

    pub(crate) fn object_names(&self, obj: &Object) -> (String, String) {
        let class_name = self.class_name(obj.name());
        if obj.is_trait_interface() {
            let impl_name = format!("{class_name}Impl");
            (class_name, impl_name)
        } else {
            (format!("I{class_name}"), class_name)
        }
    }
}

pub(crate) fn object_bases(obj: &Object, ci: &ComponentInterface) -> Result<String> {
    let (interface_name, _) = CppCodeOracle.object_names(obj);
    let mut bases = Vec::new();

    if obj.is_trait_interface() {
        bases.push(format!("public {interface_name}"));
    }

    for trait_impl in obj.trait_impls() {
        if let Type::Object {
            module_path, name, ..
        } = &trait_impl.trait_ty
        {
            bases.push(format!(
                "public {}{}",
                external_namespace_prefix(ci, module_path),
                CppCodeOracle.class_name(name)
            ));
        }
    }

    if ci.is_name_used_as_error(obj.name()) {
        bases.push("public std::exception".to_string());
    }

    let result = if bases.is_empty() {
        String::new()
    } else {
        format!(" : {}", bases.join(", "))
    };

    Ok(result)
}

pub(crate) struct UniffiTraitMethodInfo<'a> {
    pub name: &'static str,
    pub doc: &'static str,
    pub return_type: Type,
    pub takes_other: bool,
    pub method: &'a Method,
}

pub(crate) fn uniffi_trait_list(
    traits: &UniffiTraitMethods,
) -> Result<Vec<UniffiTraitMethodInfo<'_>>> {
    let entries = [
        (
            &traits.display_fmt,
            "to_string",
            "Returns a string representation, internally calls Rust's `Display` trait.",
            Type::String,
            false,
        ),
        (
            &traits.debug_fmt,
            "to_debug_string",
            "Returns a debug representation, internally calls Rust's `Debug` trait.",
            Type::String,
            false,
        ),
        (
            &traits.eq_eq,
            "eq",
            "Equality check, internally calls Rust's `Eq` trait.",
            Type::Boolean,
            true,
        ),
        (
            &traits.eq_ne,
            "ne",
            "Inequality check, internally calls Rust's `Eq` trait.",
            Type::Boolean,
            true,
        ),
        (
            &traits.hash_hash,
            "hash",
            "Returns a hash of the value, internally calls Rust's `Hash` trait.",
            Type::UInt64,
            false,
        ),
        (
            &traits.ord_cmp,
            "cmp",
            "Comparison, internally calls Rust's `Ord` trait. Returns `Ordering` indicating \
             less (-1), equal (0) or greater (1).",
            Type::Int8,
            true,
        ),
    ];

    Ok(entries
        .into_iter()
        .filter_map(|(method, name, doc, return_type, takes_other)| {
            method.as_ref().map(|method| UniffiTraitMethodInfo {
                name,
                doc,
                return_type,
                takes_other,
                method,
            })
        })
        .collect())
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum EqHashSource {
    /// Not generated.
    None,
    /// Goes field by field.
    Fields,
    /// Calls the `Eq` or `Hash` trait that the Rust type exports.
    Rust,
}

pub(crate) fn equality(type_: &Type, ci: &ComponentInterface) -> Result<EqHashSource> {
    Ok(eq_hash_sources(type_, ci).0)
}

pub(crate) fn hashing(type_: &Type, ci: &ComponentInterface) -> Result<EqHashSource> {
    Ok(eq_hash_sources(type_, ci).1)
}

/// Records and enums with fields are compared and hashed field by field unless they hold an object.
/// A type holding an object gets both only if it exports both.
fn eq_hash_sources(type_: &Type, ci: &ComponentInterface) -> (EqHashSource, EqHashSource) {
    let traits = match type_ {
        Type::Record { name, .. } => ci
            .get_record_definition(name)
            .map(Record::uniffi_trait_methods),
        Type::Enum { name, .. } if !ci.is_name_used_as_error(name) => ci
            .get_enum_definition(name)
            .filter(|enum_| !enum_.is_flat())
            .map(Enum::uniffi_trait_methods),
        _ => None,
    };

    let Some(traits) = traits else {
        return (EqHashSource::None, EqHashSource::None);
    };

    let (rust_eq, rust_hash) = (traits.eq_eq.is_some(), traits.hash_hash.is_some());
    if ci.item_contains_object_references(type_) && !(rust_eq && rust_hash) {
        return (EqHashSource::None, EqHashSource::None);
    }

    let eq_source = match rust_eq {
        true => EqHashSource::Rust,
        false => EqHashSource::Fields,
    };
    let hash_source = match rust_hash {
        true => EqHashSource::Rust,
        false => EqHashSource::Fields,
    };

    (eq_source, hash_source)
}

pub(crate) trait AsCodeType {
    fn as_codetype(&self) -> Box<dyn CodeType>;
}

impl<T: AsType> AsCodeType for T {
    fn as_codetype(&self) -> Box<dyn CodeType> {
        match self.as_type() {
            Type::UInt8 => Box::new(primitives::UInt8CodeType),
            Type::Int8 => Box::new(primitives::Int8CodeType),
            Type::UInt16 => Box::new(primitives::UInt16CodeType),
            Type::Int16 => Box::new(primitives::Int16CodeType),
            Type::UInt32 => Box::new(primitives::UInt32CodeType),
            Type::Int32 => Box::new(primitives::Int32CodeType),
            Type::UInt64 => Box::new(primitives::UInt64CodeType),
            Type::Int64 => Box::new(primitives::Int64CodeType),
            Type::Float32 => Box::new(primitives::Float32CodeType),
            Type::Float64 => Box::new(primitives::Float64CodeType),
            Type::Boolean => Box::new(primitives::BooleanCodeType),
            Type::String => Box::new(primitives::StringCodeType),
            Type::Bytes => Box::new(primitives::BytesCodeType),
            Type::Timestamp => Box::new(miscellany::TimestampCodeType),
            Type::Duration => Box::new(miscellany::DurationCodeType),
            Type::Object {
                name,
                imp,
                module_path,
            } => Box::new(object::ObjectCodeType::new(name, imp, module_path)),
            Type::Record { name, module_path } => {
                Box::new(record::RecordCodeType::new(name, module_path))
            }
            Type::Enum { name, module_path } => {
                Box::new(enum_::EnumCodeType::new(name, module_path))
            }
            Type::CallbackInterface { name, module_path } => Box::new(
                callback_interface::CallbackInterfaceCodeType::new(name, module_path),
            ),
            Type::Optional { inner_type } => {
                Box::new(compounds::OptionalCodeType::new(*inner_type))
            }
            Type::Sequence { inner_type } => {
                Box::new(compounds::SequenceCodeType::new(*inner_type))
            }
            Type::Set { inner_type } => Box::new(compounds::SetCodeType::new(*inner_type)),
            Type::Map {
                key_type,
                value_type,
            } => Box::new(compounds::MapCodeType::new(*key_type, *value_type)),
            Type::Custom {
                name,
                module_path,
                builtin,
            } => Box::new(custom::CustomCodeType::new(name, module_path, *builtin)),
            Type::Box { inner_type } => inner_type.as_codetype(),
        }
    }
}

pub(crate) fn to_lower_snake_case(s: &str) -> Result<String> {
    Ok(s.to_string().to_snake_case())
}

pub(crate) fn type_name(as_ct: &impl AsCodeType, ci: &ComponentInterface) -> Result<String> {
    Ok(as_ct.as_codetype().type_label(ci))
}

pub(crate) fn external_namespace_prefix(ci: &ComponentInterface, module_path: &str) -> String {
    match ci.namespace_for_module_path(module_path) {
        Ok(namespace) if namespace != ci.namespace() => format!("{namespace}::"),
        Ok(_) => String::new(),
        Err(e) => std::panic!("could not resolve external namespace: {e}"),
    }
}

pub(crate) fn ffi_converter_name(as_ct: &impl AsCodeType) -> Result<String> {
    Ok(as_ct.as_codetype().ffi_converter_name())
}

pub(crate) fn ffi_error_converter_name(as_type: &impl AsType) -> Result<String> {
    let mut name = ffi_converter_name(as_type)?;

    if is_object_at_root(&as_type.as_type()) {
        name.push_str("__as_error");
    }

    Ok(name)
}

fn is_object_at_root(type_: &Type) -> bool {
    match type_ {
        Type::Object { .. } => true,
        Type::Custom { builtin, .. } => is_object_at_root(builtin),
        _ => false,
    }
}

pub(crate) fn ffi_struct_name(nm: &str) -> Result<String> {
    Ok(format!("Uniffi{}", nm))
}

pub(crate) fn callback_interface_name(nm: &str) -> Result<String> {
    Ok(format!("UniffiCallbackInterface{}", nm))
}

pub(crate) fn canonical_name(as_ct: &impl AsCodeType) -> Result<String> {
    Ok(as_ct.as_codetype().canonical_name())
}

pub(crate) fn fn_name(nm: &str) -> Result<String> {
    Ok(CppCodeOracle.fn_name(nm))
}

pub(crate) fn var_name(nm: &str) -> Result<String> {
    Ok(CppCodeOracle.var_name(nm))
}

pub(crate) fn object_names(obj: &Object) -> Result<(String, String)> {
    Ok(CppCodeOracle.object_names(obj))
}

pub(crate) fn default_cpp(
    default: &DefaultValue,
    as_type: &impl AsType,
    enum_style: &EnumStyle,
    ci: &ComponentInterface,
) -> Result<String> {
    match default {
        DefaultValue::Literal(Literal::Enum(name, _)) => Ok(format!(
            "{}::{}",
            as_type.as_codetype().type_label(ci),
            CppCodeOracle.enum_variant_name(name, enum_style),
        )),
        DefaultValue::Literal(Literal::Some { inner }) => match as_type.as_type() {
            Type::Optional { inner_type } => default_cpp(inner, &inner_type, enum_style, ci),
            _ => Ok(as_type.as_codetype().default(default, ci)),
        },
        _ => Ok(as_type.as_codetype().default(default, ci)),
    }
}

pub(crate) fn lift_fn(as_ct: &impl AsCodeType) -> Result<String> {
    Ok(format!(
        "{}::lift",
        as_ct.as_codetype().ffi_converter_name()
    ))
}

pub(crate) fn lower_fn(as_ct: &impl AsCodeType) -> Result<String> {
    Ok(format!(
        "{}::lower",
        as_ct.as_codetype().ffi_converter_name()
    ))
}

pub(crate) fn read_fn(as_ct: &impl AsCodeType) -> Result<String> {
    Ok(format!(
        "{}::read",
        as_ct.as_codetype().ffi_converter_name()
    ))
}

pub(crate) fn write_fn(as_ct: &impl AsCodeType) -> Result<String> {
    Ok(format!(
        "{}::write",
        as_ct.as_codetype().ffi_converter_name()
    ))
}

pub(crate) fn allocation_size_fn(as_ct: &impl AsCodeType) -> Result<String> {
    Ok(format!(
        "{}::allocation_size",
        as_ct.as_codetype().ffi_converter_name()
    ))
}

pub(crate) fn variant_name(v: &Variant, enum_style: &EnumStyle) -> Result<String> {
    Ok(CppCodeOracle.enum_variant_name(v.name(), enum_style))
}

pub(crate) fn variant_type(e: &Enum, enum_style: &EnumStyle) -> Result<String> {
    let variants = e
        .variants()
        .iter()
        .map(|v| CppCodeOracle.enum_variant_name(v.name(), enum_style))
        .collect::<Vec<_>>();
    Ok(format!("std::variant<{}>", variants.join(", ")))
}

pub(crate) fn spaces(count: &i32) -> Result<String> {
    Ok(" ".repeat(*count as usize))
}

pub(crate) fn ffi_type_name(ffi_type: &FfiType) -> Result<String> {
    Ok(match ffi_type {
        FfiType::UInt8 => "uint8_t".into(),
        FfiType::Int8 => "int8_t".into(),
        FfiType::UInt16 => "uint16_t".into(),
        FfiType::Int16 => "int16_t".into(),
        FfiType::UInt32 => "uint32_t".into(),
        FfiType::Int32 => "int32_t".into(),
        FfiType::UInt64 | FfiType::Handle => "uint64_t".into(),
        FfiType::Int64 => "int64_t".into(),
        FfiType::Float32 => "float".into(),
        FfiType::Float64 => "double".into(),
        FfiType::VoidPointer => "void *".into(),
        FfiType::RustBuffer(_) => "RustBuffer".into(),
        FfiType::ForeignBytes => "ForeignBytes".into(),
        FfiType::Callback(_) => "void *".into(),
        FfiType::Struct(name) => ffi_struct_name(name)?,
        FfiType::RustCallStatus => "RustCallStatus*".into(),
        FfiType::Reference(typ) => format!("const {} &", ffi_type_name(typ)?),
        FfiType::MutReference(typ) => format!("{} &", ffi_type_name(typ)?),
    })
}

pub(crate) fn class_name(nm: &str) -> Result<String> {
    Ok(CppCodeOracle.class_name(nm))
}

pub(crate) fn by_ref(ci: &ComponentInterface, arg: &Argument) -> bool {
    match arg.as_type() {
        Type::UInt8
        | Type::Int8
        | Type::UInt16
        | Type::Int16
        | Type::UInt32
        | Type::Int32
        | Type::UInt64
        | Type::Int64
        | Type::Float32
        | Type::Float64
        | Type::Boolean
        | Type::Optional { .. } => false,
        Type::Enum {
            module_path: _,
            name,
        } => match ci.get_enum_definition(&name) {
            Some(_enum) => _enum.is_flat(),
            None => false,
        },
        _ => true,
    }
}

pub(crate) fn parameter(arg: &Argument, ci: &ComponentInterface) -> Result<String> {
    let arg_name = CppCodeOracle.var_name(arg.name());

    Ok(match by_ref(ci, arg) {
        true => format!("const {} &{}", arg.as_codetype().type_label(ci), arg_name),
        false => format!("{} {}", arg.as_codetype().type_label(ci), arg_name),
    })
}

pub(crate) fn docstring(docstring: &str, spaces: &i32) -> Result<String> {
    let middle = textwrap::indent(&textwrap::dedent(docstring), " * ");
    let wrapped = format!("/**\n{middle}\n */");

    Ok(textwrap::indent(&wrapped, &" ".repeat(*spaces as usize)))
}

pub(crate) fn can_dereference_optional(type_: &Type, ci: &ComponentInterface) -> Result<bool> {
    let result = match type_ {
        Type::Optional { inner_type } => {
            compounds::OptionalCodeType::can_dereference(inner_type, ci)
        }
        _ => false,
    };
    Ok(result)
}

pub(crate) fn unboxed_type(ty: &Type) -> &Type {
    match ty {
        Type::Box { inner_type } => unboxed_type(inner_type),
        _ => ty,
    }
}

pub(crate) fn cpp_deref(type_: Type, ci: &ComponentInterface) -> Result<String> {
    if let Type::Enum { name, .. } = unboxed_type(&type_) {
        if ci.is_name_used_as_error(name) {
            return Ok("*".to_string());
        }
    }
    Ok("".to_string())
}

pub(crate) fn fields_default_constructible(
    variant: &Variant,
    ci: &ComponentInterface,
) -> Result<bool> {
    Ok(fields_are_default_constructible(
        variant.fields(),
        ci,
        &mut Vec::new(),
    ))
}

fn fields_are_default_constructible(
    fields: &[Field],
    ci: &ComponentInterface,
    visiting: &mut Vec<String>,
) -> bool {
    fields.iter().all(|field| {
        field.default_value().is_some() || is_default_constructible(&field.as_type(), ci, visiting)
    })
}

/// The interface of the crate that declares `type_`. For an external type, it is only found when generating from a library.
fn defining_interface<'a>(
    type_: &Type,
    ci: &'a ComponentInterface,
) -> Option<&'a ComponentInterface> {
    match type_.crate_name() {
        Some(crate_name) if crate_name != ci.crate_name() => {
            ci.find_component_interface(crate_name)
        }
        _ => Some(ci),
    }
}

/// External enums and records are assumed not to be when not generating from a library.
fn is_default_constructible(
    type_: &Type,
    ci: &ComponentInterface,
    visiting: &mut Vec<String>,
) -> bool {
    match type_ {
        Type::Enum { name, .. } => {
            ci.is_name_used_as_error(name)
                || defining_interface(type_, ci)
                    .and_then(|iface| iface.get_enum_definition(name))
                    .is_some_and(|e| e.is_flat())
        }
        Type::Record { module_path, name } => {
            let key = format!("{module_path}::{name}");
            if visiting.contains(&key) {
                return false;
            }
            let Some(record) =
                defining_interface(type_, ci).and_then(|iface| iface.get_record_definition(name))
            else {
                return false;
            };
            visiting.push(key);
            let result = fields_are_default_constructible(record.fields(), ci, visiting);
            visiting.pop();
            result
        }
        Type::Custom { builtin, .. } => is_default_constructible(builtin, ci, visiting),
        Type::Box { inner_type } => is_default_constructible(inner_type, ci, visiting),
        _ => true,
    }
}
