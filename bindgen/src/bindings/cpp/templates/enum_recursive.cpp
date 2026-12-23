{#- The members of a recursive enum (see `enum.hpp`), defined here where its variants are complete. #}
{%- let variant_type_name = e|variant_type(config.enum_style) %}
{%- for variant in e.variants() %}
{{ type_name }}::{{ type_name }}({{ variant|variant_name(config.enum_style) }} variant): variant(std::make_unique<{{ variant_type_name }}>(std::move(variant))) {}
{%- endfor %}

{{ type_name }}::{{ type_name }}(const {{ type_name }} &other): variant(other.variant ? std::make_unique<{{ variant_type_name }}>(*other.variant) : nullptr) {}
{{ type_name }}::{{ type_name }}({{ type_name }} &&other) noexcept = default;

{{ type_name }} &{{ type_name }}::operator=(const {{ type_name }} &other) {
    variant = other.variant ? std::make_unique<{{ variant_type_name }}>(*other.variant) : nullptr;
    return *this;
}

{{ type_name }} &{{ type_name }}::operator=({{ type_name }} &&other) noexcept = default;
{{ type_name }}::~{{ type_name }}() = default;

auto {{ type_name }}::get_variant() const -> const {{ variant_type_name }} & {
    return *variant;
}
{%- if typ|equality(ci) == EqHashSource::Fields %}

bool {{ type_name }}::operator==(const {{ type_name }} &other) const {
    return *variant == *other.variant;
}
{%- endif %}
