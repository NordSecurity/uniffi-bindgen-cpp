#include "test_common.hpp"

#include <chrono>
#include <concepts>
#include <optional>
#include <string>
#include <unordered_map>
#include <unordered_set>

#include <hashable_types.hpp>

using namespace hashable_types;

template <typename T>
concept Hashable = requires(const T &value) {
    { std::hash<T>()(value) } -> std::convertible_to<std::size_t>;
};

template <typename T> std::size_t hash_of(const T &value) {
    return std::hash<T>()(value);
}

static_assert(std::equality_comparable<Ticket> && Hashable<Ticket>);

// A record holding an object is neither compared nor hashed, unless Rust side specifies so
static_assert(!std::equality_comparable<Session> && !Hashable<Session>);
// Exporting only one of the two is not enough
static_assert(!std::equality_comparable<Pass> && !Hashable<Pass>);
// Neither is holding the object through another type
static_assert(!std::equality_comparable<Lobby> && !Hashable<Lobby>);

Key make_key(const std::string &name) {
    return Key {
        .name = name,
        .origin = Point { .x = 1, .y = 2 },
        .shape = Shape(Shape::kCircle { .center = Point { .x = 0, .y = 0 }, .radius = 5 }),
        .color = Color::kGreen,
        .alias = std::nullopt,
        .nearest = Point { .x = 3, .y = 4 },
        .path = { Point { .x = 1, .y = 1 }, Point { .x = 2, .y = 2 } },
        .digest = { 0xde, 0xad, 0xbe, 0xef },
        .created = std::chrono::time_point<std::chrono::system_clock, std::chrono::nanoseconds>(
            std::chrono::seconds(1700000000)),
        .ttl = std::chrono::seconds(30),
    };
}

void test_enums() {
    auto dot = Shape(Shape::kDot {});
    auto circle = Shape(Shape::kCircle { .center = Point { .x = 1, .y = 2 }, .radius = 3 });
    auto same_circle = Shape(Shape::kCircle { .center = Point { .x = 1, .y = 2 }, .radius = 3 });
    auto wider_circle = Shape(Shape::kCircle { .center = Point { .x = 1, .y = 2 }, .radius = 4 });
    auto polygon = Shape(Shape::kPolygon { .v1 = { Point { .x = 0, .y = 0 }, Point { .x = 1, .y = 1 } } });
    auto tagged = Shape(Shape::kTagged { .v1 = "tag", .v2 = Color::kBlue });

    ASSERT_TRUE(circle == same_circle);
    ASSERT_TRUE(circle != wider_circle);
    ASSERT_TRUE(circle != dot);
    ASSERT_TRUE(polygon != tagged);
    ASSERT_TRUE(tagged != Shape(Shape::kTagged { .v1 = "tag", .v2 = Color::kRed }));
    ASSERT_EQ(hash_of(circle), hash_of(same_circle));
    ASSERT_NE(hash_of(circle), hash_of(wider_circle));
    ASSERT_NE(hash_of(dot), hash_of(tagged));

    auto shapes = std::unordered_set<Shape> { dot, circle, same_circle, wider_circle, polygon, tagged };
    ASSERT_EQ(5u, shapes.size());
    ASSERT_EQ(shapes, roundtrip_shapes(shapes));

    auto counts = count_shapes({ dot, circle, polygon, same_circle, dot, dot });
    ASSERT_EQ(3u, counts.size());
    ASSERT_EQ(3u, counts.at(dot));
    ASSERT_EQ(2u, counts.at(circle));
    ASSERT_EQ(1u, counts.at(polygon));
    ASSERT_FALSE(counts.contains(tagged));
}

void test_nested_keys() {
    auto key = make_key("key");
    ASSERT_TRUE(key == make_key("key"));
    ASSERT_EQ(hash_of(key), hash_of(make_key("key")));
    ASSERT_TRUE(key != make_key("other"));

    // Every kind of field takes part in both
    auto with_alias = make_key("key");
    with_alias.alias = "alias";
    auto without_nearest = make_key("key");
    without_nearest.nearest = std::nullopt;
    auto longer_path = make_key("key");
    longer_path.path.push_back(Point { .x = 3, .y = 3 });
    auto other_digest = make_key("key");
    other_digest.digest[0] = 0;
    auto later = make_key("key");
    later.created += std::chrono::seconds(1);
    auto longer_ttl = make_key("key");
    longer_ttl.ttl += std::chrono::nanoseconds(1);
    auto other_shape = make_key("key");
    other_shape.shape = Shape(Shape::kDot {});
    auto other_color = make_key("key");
    other_color.color = Color::kRed;

    for (const auto &other : { with_alias, without_nearest, longer_path, other_digest, later, longer_ttl,
                               other_shape, other_color }) {
        ASSERT_TRUE(key != other);
        ASSERT_NE(hash_of(key), hash_of(other));
    }

    auto keys = std::unordered_map<Key, std::string> {
        { key, "key" },
        { with_alias, "with alias" },
        { later, "later" },
    };
    ASSERT_EQ(3u, keys.size());
    ASSERT_EQ("key", keys.at(make_key("key")));

    auto returned = roundtrip_keys(keys);
    ASSERT_EQ(keys, returned);
    ASSERT_EQ("with alias", returned.at(with_alias));
    ASSERT_EQ("later", returned.at(later));
}

void test_containers_of_keys() {
    auto a = Point { .x = 1, .y = 2 };
    auto b = Point { .x = 3, .y = 4 };
    auto dot = Shape(Shape::kDot {});
    auto tagged = Shape(Shape::kTagged { .v1 = "tag", .v2 = Color::kRed });
    auto first = make_key("first");
    auto second = make_key("second");

    auto bag = Bag {
        .points = { a, b },
        .shapes = { dot, tagged },
        .by_key = { { first, a }, { second, b } },
        .by_shape = { { dot, { first, second } }, { tagged, {} } },
    };
    // The order of insertion does not matter, but the order within a sequence does
    auto same_bag = Bag {
        .points = { b, a },
        .shapes = { tagged, dot },
        .by_key = { { second, b }, { first, a } },
        .by_shape = { { tagged, {} }, { dot, { first, second } } },
    };
    auto other_bag = same_bag;
    other_bag.by_shape.at(dot) = { second, first };

    ASSERT_TRUE(bag == same_bag);
    ASSERT_EQ(hash_of(bag), hash_of(same_bag));
    ASSERT_TRUE(bag != other_bag);
    ASSERT_NE(hash_of(bag), hash_of(other_bag));

    auto returned = roundtrip_bag(bag);
    ASSERT_TRUE(bag == returned);
    ASSERT_EQ(hash_of(bag), hash_of(returned));
    ASSERT_EQ(b, returned.by_key.at(second));
    ASSERT_EQ(2u, returned.by_shape.at(dot).size());
}

// C++ has no hash of its own for these keys, so their sets and maps name the one to use
using Bytes = std::vector<uint8_t>;
using Path = std::vector<Point>;
using Timestamp = std::chrono::time_point<std::chrono::system_clock, std::chrono::nanoseconds>;
using Duration = std::chrono::duration<int64_t, std::nano>;
using Names = std::optional<std::vector<std::string>>;

// The sets and maps of the other keys are left as they were
static_assert(std::same_as<decltype(Bag::points), std::unordered_set<Point>>);
static_assert(std::same_as<decltype(Bag::by_key), std::unordered_map<Key, Point>>);

void test_builtin_keys() {
    auto digests = std::unordered_set<Bytes, ::uniffi::Hasher<Bytes>> { { 1, 2, 3 }, { 1, 2, 3 }, { 3, 2, 1 }, {} };
    ASSERT_EQ(3u, digests.size());
    ASSERT_TRUE(digests.contains(Bytes { 3, 2, 1 }));
    ASSERT_FALSE(digests.contains(Bytes { 1, 2 }));
    ASSERT_EQ(digests, roundtrip_digests(digests));

    auto paths = std::unordered_map<Path, std::string, ::uniffi::Hasher<Path>> {
        { { Point { .x = 0, .y = 0 }, Point { .x = 1, .y = 1 } }, "diagonal" },
        { { Point { .x = 1, .y = 1 }, Point { .x = 0, .y = 0 } }, "back" },
        { {}, "nowhere" },
    };
    ASSERT_EQ(3u, paths.size());
    auto returned_paths = roundtrip_paths(paths);
    ASSERT_EQ(paths, returned_paths);
    ASSERT_EQ("back", returned_paths.at(Path { Point { .x = 1, .y = 1 }, Point { .x = 0, .y = 0 } }));

    auto epoch = Timestamp(std::chrono::seconds(1700000000));
    auto times = std::unordered_set<Timestamp, ::uniffi::Hasher<Timestamp>> {
        epoch,
        epoch,
        epoch + std::chrono::seconds(1),
    };
    ASSERT_EQ(2u, times.size());
    ASSERT_EQ(times, roundtrip_times(times));

    auto timeouts = std::unordered_map<Duration, uint32_t, ::uniffi::Hasher<Duration>> {
        { std::chrono::seconds(1), 1 },
        { std::chrono::milliseconds(1000), 2 },
        { std::chrono::seconds(30), 30 },
    };
    ASSERT_EQ(2u, timeouts.size());
    auto returned_timeouts = roundtrip_timeouts(timeouts);
    ASSERT_EQ(timeouts, returned_timeouts);
    ASSERT_EQ(30u, returned_timeouts.at(std::chrono::seconds(30)));

    auto names = std::unordered_set<Names, ::uniffi::Hasher<Names>> {
        std::nullopt,
        std::vector<std::string> {},
        std::vector<std::string> { "a", "b" },
        std::vector<std::string> { "a", "b" },
    };
    ASSERT_EQ(3u, names.size());
    ASSERT_EQ(names, roundtrip_optional_names(names));

    auto index = Index { .digests = digests, .by_path = paths, .seen = times, .timeouts = timeouts };
    auto other_index = index;
    other_index.digests.insert(Bytes { 9 });
    ASSERT_TRUE(index != other_index);
    ASSERT_NE(hash_of(index), hash_of(other_index));

    auto returned_index = roundtrip_index(index);
    ASSERT_TRUE(index == returned_index);
    ASSERT_EQ(hash_of(index), hash_of(returned_index));
}

void test_other_keys() {
    // A flat enum and an optional record have a hash of their own
    auto colors = std::unordered_map<Color, uint32_t> { { Color::kRed, 1 }, { Color::kBlue, 3 } };
    ASSERT_EQ(colors, roundtrip_colors(colors));

    auto points = std::unordered_set<std::optional<Point>> {
        std::nullopt,
        Point { .x = 1, .y = 2 },
        Point { .x = 1, .y = 2 },
    };
    ASSERT_EQ(2u, points.size());
    ASSERT_EQ(points, roundtrip_optional_points(points));

    auto digests = std::unordered_set<Digest, ::uniffi::Hasher<Digest>> { { 1, 2 }, { 1, 2 }, { 2, 1 } };
    ASSERT_EQ(2u, digests.size());
    ASSERT_EQ(digests, roundtrip_custom_digests(digests));
}

void test_recursive_enums() {
    auto leaf = Tree(Tree::kLeaf { .v1 = 1 });
    auto other_leaf = Tree(Tree::kLeaf { .v1 = 2 });
    auto node = Tree(Tree::kNode { .left = leaf, .right = other_leaf });
    auto same_node = Tree(Tree::kNode { .left = Tree(Tree::kLeaf { .v1 = 1 }), .right = Tree(Tree::kLeaf { .v1 = 2 }) });
    auto mirrored_node = Tree(Tree::kNode { .left = other_leaf, .right = leaf });
    auto many = Tree(Tree::kMany { .v1 = { node, leaf } });
    auto deeper = Tree(Tree::kMany { .v1 = { many, mirrored_node } });

    ASSERT_TRUE(leaf != other_leaf);
    ASSERT_TRUE(node == same_node);
    ASSERT_TRUE(node != mirrored_node);
    ASSERT_TRUE(node != leaf);
    ASSERT_TRUE(many != deeper);
    ASSERT_EQ(hash_of(node), hash_of(same_node));
    ASSERT_NE(hash_of(node), hash_of(mirrored_node));

    auto trees = std::unordered_set<Tree> { leaf, other_leaf, node, same_node, mirrored_node, many, deeper };
    ASSERT_EQ(6u, trees.size());
    ASSERT_EQ(trees, roundtrip_trees(trees));
}

void test_one_exported_trait() {
    // Only `Eq` is exported, which ignores the case. The hash goes by the fields, so two equal
    // labels can hash differently
    auto lower = Label { .text = "rust" };
    auto upper = Label { .text = "RUST" };
    ASSERT_TRUE(lower == upper);
    ASSERT_NE(hash_of(lower), hash_of(upper));

    // Only `Hash` is exported, which ignores the note. The comparison goes by the fields
    auto badge = Badge { .id = 1, .note = "a" };
    auto other_note = Badge { .id = 1, .note = "b" };
    ASSERT_TRUE(badge != other_note);
    ASSERT_EQ(hash_of(badge), hash_of(other_note));
}

void test_records_holding_objects() {
    auto ticket = Ticket { .token = Token::init(1), .seat = 12 };
    auto same_seat = Ticket { .token = Token::init(2), .seat = 12 };
    auto other_seat = Ticket { .token = ticket.token, .seat = 13 };

    // Rust side compares the seats, and not the tokens
    ASSERT_TRUE(ticket == same_seat);
    ASSERT_EQ(hash_of(ticket), hash_of(same_seat));
    ASSERT_TRUE(ticket != other_seat);
}

int main() {
    test_enums();
    test_nested_keys();
    test_containers_of_keys();
    test_builtin_keys();
    test_other_keys();
    test_recursive_enums();
    test_one_exported_trait();
    test_records_holding_objects();

    return 0;
}
