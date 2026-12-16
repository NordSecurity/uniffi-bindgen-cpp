{%- let ffi_converter_name = typ|ffi_converter_name %}
{%- let ffi_converter_name = ffi_converter_name|class_name %}
{%- if e.is_flat() %}
{% call macros::docstring(e, 0) %}
enum class {{ type_name }}: int32_t {
    {%- for variant in e.variants() %}
    {%- call macros::docstring(variant, 4) %}
    {{ variant|variant_name(config.enum_style) }} = {{ loop.index }}
    {%- if !loop.last %},
    {%- endif %}
    {%- endfor %}
};
{%- call macros::method_free_decls(e.methods(), type_name) %}
{%- call macros::uniffi_trait_free_decls(e.uniffi_trait_methods(), type_name) %}
{%- else if ci.is_recursive(e.name()) && variant_definitions %}
{%- let equality = typ|equality(ci) %}
{%- for variant in e.variants() %}
{% call macros::docstring(variant, 0) %}
struct {{ type_name }}::{{ variant|variant_name(config.enum_style) }} {
    {%- call macros::variant_fields(variant, 4) %}
    {%- if equality == EqHashSource::Fields %}

    bool operator==(const {{ variant|variant_name(config.enum_style) }} &) const = default;
    {%- endif %}
};
{%- endfor %}
{%- else %}
{%- let recursive = ci.is_recursive(e.name()) %}
{%- let equality = typ|equality(ci) %}
{%- let variant_type_name = e|variant_type(config.enum_style) %}
namespace uniffi {
struct {{ ffi_converter_name }};
} // namespace uniffi

{%~ call macros::docstring(e, 0) %}
struct {{ type_name }} {
    friend uniffi::{{ ffi_converter_name }};

    {%- for variant in e.variants() %}
    {%- if recursive %}
    struct {{ variant|variant_name(config.enum_style) }};
    {%- else %}
    {%- call macros::docstring(variant, 4) %}
    struct {{ variant|variant_name(config.enum_style) }} {
        {%- call macros::variant_fields(variant, 8) %}
        {%- if equality == EqHashSource::Fields %}

        bool operator==(const {{ variant|variant_name(config.enum_style) }} &) const = default;
        {%- endif %}
    };
    {%- endif %}
    {%- endfor %}

    {%- for variant in e.variants() %}
    {{ type_name }}({{ variant|variant_name(config.enum_style) }} variant){% if recursive %};{% else %}: variant(variant) {}{% endif %}
    {%- endfor %}

    {%- if recursive %}

    {{ type_name }}(const {{ type_name }} &other);
    {{ type_name }}({{ type_name }} &&other) noexcept;
    {{ type_name }} &operator=(const {{ type_name }} &other);
    {{ type_name }} &operator=({{ type_name }} &&other) noexcept;
    ~{{ type_name }}();
    {%- else %}

    {{ type_name }}(const {{ type_name }} &other): variant(other.variant) {}
    {{ type_name }}({{ type_name }} &&other): variant(std::move(other.variant)) {}

    {{ type_name }} &operator=(const {{ type_name }} &other) {
        variant = other.variant;
        return *this;
    }

    {{ type_name }} &operator=({{ type_name }} &&other) {
        variant = std::move(other.variant);
        return *this;
    }
    {%- endif %}

    /**
     * Returns the variant of this enum
     */
    const {{ variant_type_name }} &get_variant() const
    {%- if recursive %};
    {%- else %} {
        return variant;
    }
    {%- endif %}
    {%- call macros::method_decls(e.methods(), "", " const") %}
    {%- call macros::uniffi_trait_decls(e.uniffi_trait_methods(), type_name) %}
    {%- match equality %}
    {%- when EqHashSource::Fields %}

    bool operator==(const {{ type_name }} &other) const{% if recursive %};{% else %} = default;{% endif %}
    {%- when EqHashSource::Rust %}

    bool operator==(const {{ type_name }} &other) const { return eq(other); }
    {%- when EqHashSource::None %}
    {%- endmatch %}

private:
    {% if recursive %}std::unique_ptr<{{ variant_type_name }}>{% else %}{{ variant_type_name }}{% endif %} variant;

    {{ type_name }}();
};
{%- endif %}
