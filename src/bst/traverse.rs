use super::{BST, Link};

impl<T> BST<T> {
    pub fn inorder_vec(&self) -> Vec<&T> {
        let mut result = Vec::new();
        Self::collect_inorder(&self.root, &mut result);
        result
    }

    fn collect_inorder<'a>(link: &'a Link<T>, result: &mut Vec<&'a T>) {
        if let Some(node) = link {
            Self::collect_inorder(&node.left, result);
            result.push(&node.value);
            Self::collect_inorder(&node.right, result);
        }
    }
}
