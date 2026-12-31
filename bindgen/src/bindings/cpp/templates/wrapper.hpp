#pragma once

#include <algorithm>
#include <bit>
#include <chrono>
#include <cstddef>
#include <cstdint>
#include <exception>
#include <functional>
#include <iostream>
#include <map>
#include <memory>
#include <mutex>
#include <optional>
#include <stdexcept>
#include <streambuf>
#include <string>
#include <type_traits>
#include <variant>
#include <unordered_map>
#include <unordered_set>
#include <vector>

{%- for include in self.includes() %}
#include <{{ include }}>
{%- endfor %}


{%~ let namespace = ci.namespace() %}
#include "{{ namespace }}_scaffolding.hpp"

{%- for namespace in self.external_namespaces() %}
#include "{{ namespace }}.hpp"
{%- endfor %}

#ifndef UNIFFI_CPP_RUST_STREAM
#define UNIFFI_CPP_RUST_STREAM
namespace uniffi {
{% include "rust_buf_stream.cpp" %}
}
#endif

#ifndef UNIFFI_CPP_HASH
#define UNIFFI_CPP_HASH
namespace uniffi {
{% include "hash_helpers.cpp" %}
}
#endif

{%- import "macros.cpp" as macros %}
{% call macros::docstring_value(ci.namespace_docstring(), 0) %}
namespace {{ namespace }} {
{%- for typ in ci.iter_local_types() %}
{%- let type_name = typ|type_name(ci) %}
{%- match typ %}
{%- when Type::Enum { module_path, name } %}
{%- let e = ci.get_enum_definition(name).unwrap() %}
{%- if ci.is_name_used_as_error(name) || !e.is_flat() %}
struct {{ name|class_name }};
{%- else %}
enum class {{ name|class_name }};
{%- endif %}
{%- when Type::Record { module_path, name } %}
struct {{ name|class_name }};
{%- when Type::Object { module_path, name, imp } %}
struct {{ name }};
{%- when Type::CallbackInterface { module_path, name } %}
struct {{ name }};
{%- when Type::Custom { module_path, name, builtin } %}
{%- let custom_docstring = ci.get_custom_type_definition(name.as_str()).and_then(CustomType::docstring) %}
{%- match config.custom_types.get(name.as_str()) %}
{%- when None %}
{%- call macros::docstring_value(custom_docstring, 0) %}
typedef {{ builtin|type_name(ci) }} {{ name }};
{%- when Some with (type_config) %}
{%- match type_config.type_name %}
{%- when Some with (type_name) %}
{%- call macros::docstring_value(custom_docstring, 0) %}
typedef {{ type_name }} {{ name }};
{%- else %}
{%- endmatch %}
{%- endmatch %}
{%- else %}
{%- endmatch %}
{%- endfor %}
} // namespace {{ namespace }}

{%- for typ in ci.iter_local_types() %}
{%- if typ|hashing(ci) != EqHashSource::None %}
template <> struct std::hash<::{{ namespace }}::{{ typ|type_name(ci) }}> {
    std::size_t operator()(const ::{{ namespace }}::{{ typ|type_name(ci) }} &value) const;
};
{%- endif %}
{%- endfor %}

namespace {{ namespace }} {

{%- for typ in ci.iter_local_types() %}
{%- let type_name = typ|type_name(ci) %}
{%- match typ %}
{%- when Type::Enum { module_path, name } %}
{%- let e = ci.get_enum_definition(name).unwrap() %}
{%- if ci.is_recursive(name) && !ci.is_name_used_as_error(name) %}
{%- let variant_definitions = false %}
{% include "enum.hpp" %}
{%- endif %}
{%- else %}
{%- endmatch %}
{%- endfor %}

{%- for typ in self.sorted_types(ci.iter_local_types()) %}
{%- let type_name = typ|type_name(ci) %}
{%- match typ %}
{%- when Type::Enum { module_path, name } %}
{%- let e = ci.get_enum_definition(name).unwrap() %}
{%- if ci.is_name_used_as_error(name) %}
{% include "err.hpp" %}
{%- else %}
{%- let variant_definitions = true %}
{% include "enum.hpp" %}
{%- endif %}
{%- when Type::Record { module_path, name } %}
{% include "rec.hpp" %}
{%- when Type::CallbackInterface { module_path, name } %}
{%- let cbi = ci.get_callback_interface_definition(name).unwrap() %}
{%- let ffi_init_callback = cbi.ffi_init_callback() %}
{%- let interface_name = name %}
{%- let methods = cbi.methods() %}
{%- let vtable = cbi.vtable() %}
{%- let vtable_methods = cbi.vtable_methods() %}
{%- let interface_docstring = cbi.docstring() %}
{% include "callback.hpp" %}
{%- when Type::Object { module_path, name, imp } %}
{% include "obj.hpp" %}
{%- else %}
{%- endmatch %}
{%- endfor %}

namespace uniffi {
using ::uniffi::RustStream;
using ::uniffi::RustStreamBuffer;
{%- for converter in self.external_ffi_converters() %}
using {{ converter }};
{%- endfor %}

RustBuffer rustbuffer_alloc(uint64_t);
RustBuffer rustbuffer_from_bytes(const ForeignBytes &);
void rustbuffer_free(RustBuffer);

{%- include "handle_map.cpp" %}

{%- for typ in ci.iter_local_types() %}
{%- let type_name = typ|type_name(ci) %}
{%- match typ %}
{%- when Type::Boolean %}
{% include "bool_conv.hpp" %}
{%- when Type::UInt8 %}
{% include "arith_conv.hpp" %}
{%- when Type::Int8 %}
{% include "arith_conv.hpp" %}
{%- when Type::UInt16 %}
{% include "arith_conv.hpp" %}
{%- when Type::Int16 %}
{% include "arith_conv.hpp" %}
{%- when Type::UInt32 %}
{% include "arith_conv.hpp" %}
{%- when Type::Int32 %}
{% include "arith_conv.hpp" %}
{%- when Type::UInt64 %}
{% include "arith_conv.hpp" %}
{%- when Type::Int64 %}
{% include "arith_conv.hpp" %}
{%- when Type::Float32 %}
{% include "arith_conv.hpp" %}
{%- when Type::Float64 %}
{% include "arith_conv.hpp" %}
{%- when Type::Bytes %}
{% include "bytes_conv.hpp" %}
{%- when Type::String %}
{% include "str_conv.hpp" %}
{%- when Type::Timestamp %}
{% include "timestamp_conv.hpp" %}
{%- when Type::Duration %}
{% include "duration_conv.hpp" %}
{%- when Type::Enum { module_path, name } %}
{%- let e = ci.get_enum_definition(name).unwrap() %}
{%- if ci.is_name_used_as_error(name) %}
{% include "err_conv.hpp" %}
{%- else %}
{% include "enum_conv.hpp" %}
{%- endif %}
{%- when Type::Object { module_path, name, imp } %}
{% include "obj_conv.hpp" %}
{%- when Type::Record { module_path, name } %}
{% include "rec_conv.hpp" %}
{%- when Type::Optional { inner_type } %}
{% include "opt_conv.hpp" %}
{%- when Type::Sequence { inner_type } %}
{% include "seq_conv.hpp" %}
{%- when Type::Set { inner_type } %}
{% include "set_conv.hpp" %}
{%- when Type::Map { key_type, value_type } %}
{% include "map_conv.hpp" %}
{%- when Type::CallbackInterface { module_path, name } %}
{% include "callback_conv.hpp" %}
{%- when Type::Custom { module_path, name, builtin } %}
{% include "custom.hpp" %}
{%- else %}
{%- endmatch %}
{%- endfor %}
} // namespace uniffi

{%~ for func in ci.function_definitions() %}
{%- call macros::docstring(func, 0) %}
{%- match func.return_type() %}
{%- when Some with (return_type) %}
{{ return_type|type_name(ci) }} {{ func.name()|fn_name }}({% call macros::param_list(func) %});
{%- when None %}
void {{ func.name()|fn_name }}({% call macros::param_list(func) %});
{%- endmatch %}
{%- endfor %}
} // namespace {{ namespace }}
