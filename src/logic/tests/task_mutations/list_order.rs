use super::helpers::list_meta;
use crate::logic::task_mutations::{ListDropPosition, reorder_lists, restore_list_order};
use crate::logic::workspace_data::{ListIconKey, ListMeta};

fn lists() -> Vec<ListMeta> {
    vec![
        list_meta("a", "清单 A", ListIconKey::Book),
        list_meta("b", "清单 B", ListIconKey::Coffee),
        list_meta("c", "清单 C", ListIconKey::Heart),
        list_meta("d", "清单 D", ListIconKey::Bulb),
    ]
}

fn list_ids(items: &[ListMeta]) -> Vec<&str> {
    items.iter().map(|list| list.id.as_str()).collect()
}

// describe("清单排序")
// web test: "reorderLists 支持移动到目标之前 / 之后"
#[test]
fn reorder_lists_moves_before_and_after_target() {
    let input = lists();
    let after = reorder_lists(&input, "a", "c", ListDropPosition::After).expect("after");
    assert_eq!(list_ids(&after), vec!["b", "c", "a", "d"]);
    let before = reorder_lists(&input, "d", "b", ListDropPosition::Before).expect("before");
    assert_eq!(list_ids(&before), vec!["a", "d", "b", "c"]);
    let before_c = reorder_lists(&input, "a", "c", ListDropPosition::Before).expect("before c");
    assert_eq!(list_ids(&before_c), vec!["b", "a", "c", "d"]);
    assert_eq!(list_ids(&input), vec!["a", "b", "c", "d"]);
}

// web test: "reorderLists 对无效输入返回 null"
#[test]
fn reorder_lists_returns_none_for_invalid_input() {
    let input = lists();
    assert_eq!(
        reorder_lists(&input, "a", "a", ListDropPosition::After),
        None
    );
    assert_eq!(
        reorder_lists(&input, "missing", "c", ListDropPosition::After),
        None
    );
    assert_eq!(
        reorder_lists(&input, "a", "missing", ListDropPosition::After),
        None
    );
}

// web test: "restoreListOrder 按给定顺序恢复，忽略未知 id 并补全缺失项"
#[test]
fn restore_list_order_applies_order_and_appends_missing() {
    let input = lists();
    assert_eq!(
        list_ids(&restore_list_order(&input, &["c", "a"])),
        vec!["c", "a", "b", "d"]
    );
    assert_eq!(
        list_ids(&restore_list_order(&input, &["x", "b"])),
        vec!["b", "a", "c", "d"]
    );
    let empty: [&str; 0] = [];
    assert_eq!(
        list_ids(&restore_list_order(&input, &empty)),
        vec!["a", "b", "c", "d"]
    );
    assert_eq!(
        list_ids(&restore_list_order(&input, &["a", "a", "c"])),
        vec!["a", "c", "b", "d"]
    );
}

// web test: "侧栏拖拽取消后可以还原到拖拽前的顺序"
#[test]
fn cancelling_sidebar_drag_restores_previous_order() {
    let input = lists();
    let initial_order: Vec<String> = input.iter().map(|list| list.id.clone()).collect();
    let reordered = reorder_lists(&input, "a", "d", ListDropPosition::After).expect("reordered");
    assert_eq!(list_ids(&reordered), vec!["b", "c", "d", "a"]);
    let restored = restore_list_order(&reordered, &initial_order);
    assert_eq!(list_ids(&restored), vec!["a", "b", "c", "d"]);
    assert_eq!(list_ids(&input), vec!["a", "b", "c", "d"]);
}
