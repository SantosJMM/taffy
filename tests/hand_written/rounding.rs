use taffy::prelude::*;
use taffy_test_helpers::new_test_tree;

#[test]
fn rounding_doesnt_leave_gaps() {
    // First create an instance of TaffyTree
    let mut taffy = new_test_tree();

    let w_square = Size { width: length(100.3), height: length(100.3) };
    let child_a = taffy.new_leaf(Style { size: w_square, ..Default::default() }).unwrap();
    let child_b = taffy.new_leaf(Style { size: w_square, ..Default::default() }).unwrap();

    let root_node = taffy
        .new_with_children(
            Style {
                size: Size { width: length(963.3333), height: length(1000.) },
                justify_content: JustifyContent::CENTER,
                ..Default::default()
            },
            &[child_a, child_b],
        )
        .unwrap();

    taffy.compute_layout(root_node, Size::MAX_CONTENT).unwrap();
    taffy.print_tree(root_node);

    let layout_a = taffy.layout(child_a).unwrap();
    let layout_b = taffy.layout(child_b).unwrap();
    assert_eq!(layout_a.location.x + layout_a.size.width, layout_b.location.x);
}

#[test]
fn fractional_flex_offsets_do_not_drift_across_pixel_boundaries() {
    let mut tree = new_test_tree();
    let children: Vec<_> = (0..73)
        .map(|_| tree.new_leaf(Style { flex_grow: 1.0, ..Default::default() }).unwrap())
        .collect();
    let root = tree
        .new_with_children(
            Style {
                display: Display::Flex,
                size: Size { width: length(8824.0), height: length(10.0) },
                ..Default::default()
            },
            &children,
        )
        .unwrap();
    tree.compute_layout(root, Size::MAX_CONTENT).unwrap();

    // The exact start of child 69 is 69 * 8824 / 73, just below 8340.5.
    for (i, child) in children.iter().enumerate() {
        let edge = |n: usize| ((n * 8824 + 36) / 73) as f32;
        let layout = tree.layout(*child).unwrap();
        assert_eq!(layout.location.x, edge(i), "child {i}");
        assert_eq!(layout.size.width, edge(i + 1) - edge(i), "child {i}");
    }
}
