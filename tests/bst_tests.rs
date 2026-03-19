use bynary_search_tree::bst::BST;

#[test]
fn test_new_tree_is_empty() {
    let tree: BST<i32> = BST::new();

    assert!(tree.is_empty());
    assert_eq!(tree.len(), 0);
    assert_eq!(tree.get_min(), None);
    assert_eq!(tree.get_max(), None);
    assert_eq!(tree.height(), 0);
    assert_eq!(tree.find(&10), None);
    assert!(!tree.contains(&10));
    assert_eq!(tree.inorder_vec(), Vec::<&i32>::new());
}

#[test]
fn test_insert_and_contains() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(15);

    assert!(tree.contains(&10));
    assert!(tree.contains(&5));
    assert!(tree.contains(&15));
    assert!(!tree.contains(&100));
}

#[test]
fn test_len_after_insert() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(15);
    tree.insert(3);
    tree.insert(7);

    assert_eq!(tree.len(), 5);
}

#[test]
fn test_is_empty_after_insert() {
    let mut tree = BST::new();

    assert!(tree.is_empty());

    tree.insert(10);

    assert!(!tree.is_empty());
}

#[test]
fn test_get_min() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(15);
    tree.insert(2);
    tree.insert(7);

    assert_eq!(tree.get_min(), Some(&2));
}

#[test]
fn test_get_max() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(15);
    tree.insert(20);
    tree.insert(7);

    assert_eq!(tree.get_max(), Some(&20));
}

#[test]
fn test_find_existing_value() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(15);

    assert_eq!(tree.find(&5), Some(&5));
    assert_eq!(tree.find(&10), Some(&10));
    assert_eq!(tree.find(&15), Some(&15));
}

#[test]
fn test_find_missing_value() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(15);

    assert_eq!(tree.find(&100), None);
}

#[test]
fn test_height_empty_tree() {
    let tree: BST<i32> = BST::new();

    assert_eq!(tree.height(), 0);
}

#[test]
fn test_height_single_node() {
    let mut tree = BST::new();
    tree.insert(10);

    assert_eq!(tree.height(), 1);
}

#[test]
fn test_height_complex_tree() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(15);
    tree.insert(3);
    tree.insert(7);
    tree.insert(1);

    assert_eq!(tree.height(), 4);
}

#[test]
fn test_inorder_vec_sorted() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(15);
    tree.insert(3);
    tree.insert(7);
    tree.insert(12);
    tree.insert(20);

    let result = tree.inorder_vec();

    assert_eq!(result, vec![&3, &5, &7, &10, &12, &15, &20]);
}

#[test]
fn test_clear() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(15);

    tree.clear();

    assert!(tree.is_empty());
    assert_eq!(tree.len(), 0);
    assert_eq!(tree.get_min(), None);
    assert_eq!(tree.get_max(), None);
    assert_eq!(tree.height(), 0);
    assert_eq!(tree.inorder_vec(), Vec::<&i32>::new());
}

#[test]
fn test_remove_leaf() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(15);

    tree.remove(5);

    assert!(!tree.contains(&5));
    assert!(tree.contains(&10));
    assert!(tree.contains(&15));
    assert_eq!(tree.len(), 2);
    assert_eq!(tree.inorder_vec(), vec![&10, &15]);
}

#[test]
fn test_remove_node_with_only_left_child() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(3);

    tree.remove(5);

    assert!(!tree.contains(&5));
    assert!(tree.contains(&3));
    assert!(tree.contains(&10));
    assert_eq!(tree.len(), 2);
    assert_eq!(tree.inorder_vec(), vec![&3, &10]);
}

#[test]
fn test_remove_node_with_only_right_child() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(7);

    tree.remove(5);

    assert!(!tree.contains(&5));
    assert!(tree.contains(&7));
    assert!(tree.contains(&10));
    assert_eq!(tree.len(), 2);
    assert_eq!(tree.inorder_vec(), vec![&7, &10]);
}

#[test]
fn test_remove_root_when_single_node() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.remove(10);

    assert!(tree.is_empty());
    assert_eq!(tree.len(), 0);
    assert!(!tree.contains(&10));
}

#[test]
fn test_remove_root_with_one_child() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);

    tree.remove(10);

    assert!(!tree.contains(&10));
    assert!(tree.contains(&5));
    assert_eq!(tree.len(), 1);
    assert_eq!(tree.get_min(), Some(&5));
    assert_eq!(tree.get_max(), Some(&5));
}

#[test]
fn test_remove_non_existing_value() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(15);

    tree.remove(100);

    assert_eq!(tree.len(), 3);
    assert!(tree.contains(&10));
    assert!(tree.contains(&5));
    assert!(tree.contains(&15));
    assert_eq!(tree.inorder_vec(), vec![&5, &10, &15]);
}

#[test]
fn test_duplicates_go_to_left_and_are_kept() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(10);
    tree.insert(10);

    assert_eq!(tree.len(), 3);
    assert!(tree.contains(&10));
    assert_eq!(tree.inorder_vec(), vec![&10, &10, &10]);
}

#[test]
fn test_remove_one_duplicate_value() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(10);
    tree.insert(10);

    tree.remove(10);

    assert!(tree.contains(&10));
    assert_eq!(tree.len(), 2);
    assert_eq!(tree.inorder_vec(), vec![&10, &10]);
}

#[test]
fn test_string_values() {
    let mut tree = BST::new();

    tree.insert(String::from("mango"));
    tree.insert(String::from("apple"));
    tree.insert(String::from("pear"));

    assert!(tree.contains(&String::from("mango")));
    assert!(tree.contains(&String::from("apple")));
    assert!(tree.contains(&String::from("pear")));
    assert!(!tree.contains(&String::from("banana")));

    assert_eq!(tree.get_min(), Some(&String::from("apple")));
    assert_eq!(tree.get_max(), Some(&String::from("pear")));
}

#[test]
fn test_inorder_after_many_insertions() {
    let mut tree = BST::new();

    let values = vec![8, 3, 10, 1, 6, 14, 4, 7, 13];
    for v in values {
        tree.insert(v);
    }

    assert_eq!(
        tree.inorder_vec(),
        vec![&1, &3, &4, &6, &7, &8, &10, &13, &14]
    );
}

#[test]
fn test_len_after_remove() {
    let mut tree = BST::new();

    tree.insert(10);
    tree.insert(5);
    tree.insert(15);
    tree.insert(3);

    assert_eq!(tree.len(), 4);

    tree.remove(3);
    assert_eq!(tree.len(), 3);

    tree.remove(5);
    assert_eq!(tree.len(), 2);
}
