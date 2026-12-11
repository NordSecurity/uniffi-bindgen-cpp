#include "test_common.hpp"

#include <recursive_types.hpp>

using namespace recursive_types;

int32_t leftmost_leaf(const Tree &tree) {
    const Tree *node = &tree;
    while (auto inner = std::get_if<Tree::kNode>(&node->get_variant())) {
        node = &inner->left;
    }
    return std::get<Tree::kLeaf>(node->get_variant()).v1;
}

int main() {
    Tree tree = Tree::kNode{Tree::kLeaf{1}, Tree::kNode{Tree::kLeaf{2}, Tree::kLeaf{3}}};
    ASSERT_EQ(6, sum_tree(tree));

    auto made = make_tree(3);
    ASSERT_EQ(1, leftmost_leaf(made));
    ASSERT_EQ(36, sum_tree(made));

    // Copies are deep, so they outlive the original
    std::optional<Tree> copy;
    {
        auto original = make_tree(2);
        copy = original;
    }
    ASSERT_EQ(10, sum_tree(*copy));

    Tree assigned = Tree::kLeaf{0};
    assigned = *copy;
    copy.reset();
    ASSERT_EQ(10, sum_tree(assigned));

    const Tree &alias = assigned;
    assigned = alias;
    ASSERT_EQ(10, sum_tree(assigned));

    // Moves must not throw, or a growing vector copies its elements
    static_assert(std::is_nothrow_move_constructible_v<Tree>);
    static_assert(std::is_nothrow_move_assignable_v<Tree>);

    Tree moved = std::move(assigned);
    ASSERT_EQ(10, sum_tree(moved));

    // A moved value holds no variant, but can still be copied, assigned to and destroyed
    Tree copy_of_moved_from = assigned;
    copy_of_moved_from = assigned;
    assigned = moved;
    ASSERT_EQ(10, sum_tree(assigned));

    ASSERT_EQ(2u, tree.depth());
    auto mirrored = tree.mirrored();
    ASSERT_EQ(3, leftmost_leaf(mirrored));
    ASSERT_EQ("(1 (2 3))", tree.to_string());
    ASSERT_TRUE(tree.eq(Tree::kNode{Tree::kLeaf{1}, Tree::kNode{Tree::kLeaf{2}, Tree::kLeaf{3}}}));
    ASSERT_FALSE(tree.eq(mirrored));

    ASSERT_EQ(6 + 36, sum_trees({tree, made}));
    ASSERT_FALSE(maybe_tree(std::nullopt).has_value());
    ASSERT_EQ(36, sum_tree(*maybe_tree(3)));
    auto tree_map = tree_map_roundtrip({{"small", tree}, {"big", made}});
    ASSERT_EQ(36, sum_tree(tree_map.at("big")));

    auto forest = forest_roundtrip(Forest{tree, {Tree::kLeaf{4}, made}});
    ASSERT_EQ(2u, forest.trees.size());
    ASSERT_EQ(6 + 4 + 36, forest_sum(forest));
    ASSERT_EQ(6, wrapper_sum(Wrapper::kOne{tree}));
    auto wrapper = wrapper_roundtrip(Wrapper::kMany{{tree, made}});
    ASSERT_EQ(2u, std::get<Wrapper::kMany>(wrapper.get_variant()).v1.size());
    ASSERT_EQ(6 + 36, wrapper_sum(wrapper));

    auto if_zero = Expr::kIf{BoolExpr::kIsZero{Expr::kLit{0}}, Expr::kLit{1}, Expr::kLit{2}};
    ASSERT_EQ(1, eval_expr(if_zero));
    auto if_not_zero = Expr::kIf{BoolExpr::kNot{BoolExpr::kIsZero{Expr::kLit{0}}}, Expr::kLit{1}, Expr::kLit{2}};
    ASSERT_EQ(2, eval_expr(if_not_zero));
    ASSERT_TRUE(eval_bool(BoolExpr::kTrue{}));
    auto expr_back = expr_roundtrip(if_not_zero);
    ASSERT_TRUE(std::holds_alternative<BoolExpr::kNot>(std::get<Expr::kIf>(expr_back.get_variant()).cond.get_variant()));
    ASSERT_EQ(2, eval_expr(expr_back));

    auto list = list_roundtrip(LinkedList::kCons{1, LinkedList::kCons{2, LinkedList::kCons{3, std::nullopt}}});
    ASSERT_EQ(6, list_sum(list));
    std::vector<int32_t> heads;
    const LinkedList *node = &list;
    while (auto cons = std::get_if<LinkedList::kCons>(&node->get_variant())) {
        heads.push_back(cons->head);
        if (!cons->tail) {
            break;
        }
        node = &*cons->tail;
    }
    ASSERT_EQ((std::vector<int32_t>{1, 2, 3}), heads);
    ASSERT_EQ(0, list_sum(LinkedList::kNil{}));

    auto trie = Trie::kBranch{{
        {"a", Trie(Trie::kLeaf{1})},
        {"b", Trie(Trie::kBranch{{{"c", Trie(Trie::kLeaf{2})}}})},
    }};
    ASSERT_EQ(3, trie_sum(trie));
    auto trie_back = trie_roundtrip(trie);
    ASSERT_EQ(2u, std::get<Trie::kBranch>(trie_back.get_variant()).children.size());
    ASSERT_EQ(3, trie_sum(trie_back));

    auto json = Json::kArray{{
        Json::kNumber{1},
        Json::kNull{},
        Json::kObject{{{"key", Json(Json::kArray{{Json::kNumber{2}}})}}},
    }};
    ASSERT_EQ(6u, json_count(json));
    auto json_back = json_roundtrip(json);
    ASSERT_EQ(3u, std::get<Json::kArray>(json_back.get_variant()).v1.size());
    ASSERT_EQ(6u, json_count(json_back));

    auto rose = RoseTree::kBranch{RoseData{1, {
        RoseTree::kLeaf{2},
        RoseTree::kBranch{RoseData{3, {RoseTree::kLeaf{4}}}},
    }}};
    ASSERT_EQ(10, sum_rose_tree(rose));
    auto rose_back = rose_tree_roundtrip(rose);
    ASSERT_EQ(2u, std::get<RoseTree::kBranch>(rose_back.get_variant()).v1.children.size());
    ASSERT_EQ(10, sum_rose_tree(rose_back));

    auto ping = Ping::kPongs{{Pong::kPings{{Ping::kStop{}, Ping::kStop{}}}}};
    ASSERT_EQ(3u, count_pings(ping));
    auto ping_back = ping_roundtrip(ping);
    ASSERT_EQ(1u, std::get<Ping::kPongs>(ping_back.get_variant()).v1.size());
    ASSERT_EQ(3u, count_pings(ping_back));

    ASSERT_EQ(42, maybe_throw_error(false));
    try {
        maybe_throw_error(true);
        ASSERT_TRUE(false);
    } catch (const eval_error::Nested &e) {
        ASSERT_NE(nullptr, std::dynamic_pointer_cast<eval_error::Overflow>(e.inner));
    }
    try {
        reject_expr(if_zero);
        ASSERT_TRUE(false);
    } catch (const eval_error::BadExpr &e) {
        ASSERT_EQ(1, eval_expr(e.expr));
    }

    auto udl_tree = udl_tree_roundtrip(UdlTree::kBranch{{
        UdlTree::kLeaf{1},
        UdlTree::kNamed{{{"two", UdlTree(UdlTree::kLeaf{2})}, {"three", UdlTree(UdlTree::kLeaf{3})}}},
    }});
    auto &udl_children = std::get<UdlTree::kBranch>(udl_tree.get_variant()).children;
    ASSERT_EQ(2u, udl_children.size());
    auto &udl_named = std::get<UdlTree::kNamed>(udl_children[1].get_variant()).children;
    ASSERT_EQ(3, std::get<UdlTree::kLeaf>(udl_named.at("three").get_variant()).value);
    ASSERT_EQ(6, udl_tree_sum(udl_tree));

    return 0;
}
