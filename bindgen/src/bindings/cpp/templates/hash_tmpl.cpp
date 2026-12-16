{%- for typ in ci.iter_local_types() %}
{%- let type_name = typ|type_name(ci) %}
{%- let hashing = typ|hashing(ci) %}
{%- if hashing != EqHashSource::None %}

std::size_t std::hash<::{{ namespace }}::{{ type_name }}>::operator()(const ::{{ namespace }}::{{ type_name }} &value) const {
    {%- if hashing == EqHashSource::Rust %}
    return static_cast<std::size_t>(value.hash());
    {%- else %}
    {%- match typ %}
    {%- when Type::Record { module_path, name } %}
    {%- let rec = ci.get_record_definition(name).unwrap() %}
    std::size_t seed = 0;
    {%- for field in rec.fields() %}
    seed = ::uniffi::hash_combine(seed, ::uniffi::hash_of(value.{{ field.name()|var_name }}));
    {%- endfor %}
    return seed;
    {%- when Type::Enum { module_path, name } %}
    {%- let e = ci.get_enum_definition(name).unwrap() %}
    return std::visit([&](auto &&arg) {
        using T = std::decay_t<decltype(arg)>;
        std::size_t seed = value.get_variant().index();
        {%- for variant in e.variants() %}
        {% if !loop.first %}else {% endif %}if constexpr (std::is_same_v<T, ::{{ namespace }}::{{ type_name }}::{{ variant|variant_name(config.enum_style) }}>) {
            {%- for field in variant.fields() %}
            seed = ::uniffi::hash_combine(seed, ::uniffi::hash_of(arg.{% call macros::field_name(field, loop.index) %}));
            {%- endfor %}
        }
        {%- endfor %}
        {%- if e.variants().len() != 0 %}
        else {
            static_assert(::{{ namespace }}::uniffi::always_false_v<T>, "non-exhaustive {{ type_name }} visitor");
        }
        {%- endif %}
        return seed;
    }, value.get_variant());
    {%- else %}
    {%- endmatch %}
    {%- endif %}
}
{%- endif %}
{%- endfor %}
