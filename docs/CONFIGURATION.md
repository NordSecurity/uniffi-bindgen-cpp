# Configuration options

It's possible to configure some settings in the `uniffi.toml` file in the root of each crate. All
configuration keys are defined in `bindings.cpp` section.

## Global configuration

Several crates can be configured in one place, by passing UniFFI's
[global configuration file](https://mozilla.github.io/uniffi-rs/latest/configuration.html#global-configuration)
to the generator with the `--config` argument. It is used the same way when generating with a
single UDL file or a library file.

```bash
uniffi-bindgen-cpp path/to/definitions.udl --config path/to/global.toml
uniffi-bindgen-cpp your_rust_library.so --out-dir output_directory --config path/to/global.toml
```

The file has three optional sections:

- `[crate-roots]` - maps crate names to their root directories, where their `uniffi.toml` and
    UDL files are looked for. Paths are relative to the directory of the global configuration
    file.
- `[defaults]` - configuration applied to every crate, in the same format as `uniffi.toml`.
- `[crates.<name>]` - configuration applied to a single crate, in the same format as
    `uniffi.toml`.

The `uniffi.toml` of a crate overrides `[defaults]`, and `[crates.<name>]` overrides both.

```toml
# Every crate uses this enum style, unless its `uniffi.toml` sets another one.
[defaults.bindings.cpp]
enum_style = "Capitalized"

# Added to the renames in the `uniffi.toml` of `my_crate`.
[crates.my_crate.bindings.cpp.rename]
RustRecord = "CppRecord"

[crate-roots]
my_crate = "./components/my_crate"
```

A file with none of these sections, such as a `uniffi.toml`, is ignored with a warning.

## Options

- `custom_types` - properties for custom type defined in UDL with `[Custom] typedef string Url;`.

    ```toml
    # Represent MyString as a C++ native `CustomString` class. The underlying type of MyString is a string.
    [bindings.cpp.custom_types.MyString]
    imports = ["CustomString.hpp"]
    type_name = "CustomString"
    into_custom = "CustomString({})"
    from_custom = "{}.to_string()"
    ```

  - `imports` (optional) - any imports required to satisfy this type.

  - `type_name` (optional) - the name to represent the type in generated bindings. Default is the
        type alias name from UDL, e.g. `Url`. Records and enums are compared and hashed field by field,
        so if the custom type is a field of one, the C++ type must provide `operator==` and a
        `std::hash` specialization.

  - `into_custom` (required) - an expression to convert from the underlying type into custom type. `{}` will
        will be expanded into variable containing the underlying value. The expression is used in a
        return statement, i.e. `return <expression(value)>;`.

  - `from_custom` (required) - an expression to convert from the custom type into underlying type. `{}` will
        will be expanded into variable containing the custom value. The expression is used in a
        return statement, i.e. `return <expression(value);>`.

- `rename` - C++ names for items that keep a different name in Rust. Nested items are addressed
    with dot notation.

    ```toml
    [bindings.cpp.rename]
    # Types
    RustRecord = "CppRecord"

    # Fields, variants, methods and their arguments
    "RustRecord.rust_field" = "cpp_field"
    "RustEnum.RustVariant" = "CppVariant"
    "RustObject.rust_method" = "cpp_method"
    "RustObject.rust_method.rust_arg" = "cpp_arg"

    # Free functions and their arguments
    rust_function = "cpp_function"
    "rust_function.rust_arg" = "cpp_arg"
    ```

    Renames are applied before the usual naming conventions, so a renamed enum variant still
    picks up `enum_style`, and a rename into a C++ keyword still gets `_` appended.

    A crate can only rename its own items, not types it imports from another crate. To rename an
    item for every language rather than just C++, rename it in the Rust source instead, with
    `#[uniffi(name = "...")]` on types, fields and variants, or `#[uniffi::export(name = "...")]`
    on functions and methods.

- `enum_style` - style for enum variant naming, possible options are:
  - `"Capitalized"` - producing enum variants named `ENUM_VARIANT`
  - `"Google"` - producing enum variants name `kEnumVariant` (default)

NOTE: the `enum_style` option is separate for bindings and scaffolding generators, to apply this to the scaffolding generator, use the section `[scaffolding.cpp]` instead.
