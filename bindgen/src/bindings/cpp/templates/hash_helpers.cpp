inline std::size_t hash_combine(std::size_t seed, std::size_t hash) {
    return seed * 31 + hash;
}

// Hashes the keys of the sets and maps, and the fields of the records and enums. `std::hash`
// does it, except for the standard types.
template <typename T> struct Hasher {
    std::size_t operator()(const T &value) const {
        return std::hash<T>()(value);
    }
};

template <typename T> std::size_t hash_of(const T &value) {
    return Hasher<T>()(value);
}

// 0 when empty, otherwise the value's hash mixed with 1
template <typename T> struct Hasher<std::optional<T>> {
    std::size_t operator()(const std::optional<T> &value) const {
        return value ? hash_combine(1, Hasher<T>()(*value)) : 0;
    }
};

// Starts with the size, and then combines each element in order
template <typename T> struct Hasher<std::vector<T>> {
    std::size_t operator()(const std::vector<T> &value) const {
        std::size_t seed = value.size();
        for (const auto &element : value) {
            seed = hash_combine(seed, Hasher<T>()(element));
        }
        return seed;
    }
};

// The elements of an unordered container come in no particular order, so their hashes are summed.
template <typename T, typename H> struct Hasher<std::unordered_set<T, H>> {
    std::size_t operator()(const std::unordered_set<T, H> &value) const {
        std::size_t sum = 0;
        for (const auto &element : value) {
            sum += Hasher<T>()(element);
        }
        return hash_combine(value.size(), sum);
    }
};

// Sums a combined key-value hash per entry, and then mixes with the size
template <typename K, typename V, typename H> struct Hasher<std::unordered_map<K, V, H>> {
    std::size_t operator()(const std::unordered_map<K, V, H> &value) const {
        std::size_t sum = 0;
        for (const auto &[key, mapped] : value) {
            sum += hash_combine(Hasher<K>()(key), Hasher<V>()(mapped));
        }
        return hash_combine(value.size(), sum);
    }
};

template <typename R, typename P> struct Hasher<std::chrono::duration<R, P>> {
    std::size_t operator()(const std::chrono::duration<R, P> &value) const {
        return Hasher<R>()(value.count());
    }
};

template <typename C, typename D> struct Hasher<std::chrono::time_point<C, D>> {
    std::size_t operator()(const std::chrono::time_point<C, D> &value) const {
        return Hasher<D>()(value.time_since_epoch());
    }
};
