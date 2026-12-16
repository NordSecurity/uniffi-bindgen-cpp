#pragma once

#include <functional>
#include <string>

struct CustomString {
    std::string string;

    CustomString(const std::string &string): string(string) { }

    std::string to_string() const {
        return this->string;
    }

    bool operator==(const CustomString &) const = default;
};

// The records and enums holding a custom type are compared and hashed by their fields, so the
// C++ type that it is mapped to has to support both.
template <> struct std::hash<CustomString> {
    std::size_t operator()(const CustomString &value) const {
        return std::hash<std::string>()(value.string);
    }
};
