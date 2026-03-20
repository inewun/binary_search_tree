use super::{BST, Link};

impl<T> BST<T> {
    pub fn height(&self) -> usize {
        Self::height_node(&self.root)
    }

    fn height_node(link: &Link<T>) -> usize {
        match link {
            Some(node) => node.height,
            None => 0,
        }
    }

    fn get_balance(link: &Link<T>) -> isize {
        match link {
            Some(node) => {
                Self::height_node(&node.right) as isize - Self::height_node(&node.left) as isize
            }
            None => 0,
        }
    }

    pub(super) fn update_height(link: &mut Link<T>) {
        if let Some(node) = link {
            node.height = 1 + Self::height_node(&node.left).max(Self::height_node(&node.right));
        }
    }

    fn right_rotate(link: &mut Link<T>) {
        let mut root = link.take().unwrap();
        let mut left_child = root.left.take().unwrap();
        let middle_subtree = left_child.right.take();

        root.left = middle_subtree;
        left_child.right = Some(root);

        *link = Some(left_child);

        if let Some(node) = link {
            Self::update_height(&mut node.right);
        }
        Self::update_height(link);
    }

    fn left_rotate(link: &mut Link<T>) {
        let mut root = link.take().unwrap();
        let mut right_child = root.right.take().unwrap();
        let middle_subtree = right_child.left.take();

        root.right = middle_subtree;
        right_child.left = Some(root);

        *link = Some(right_child);

        if let Some(node) = link {
            Self::update_height(&mut node.left);
        }
        Self::update_height(link);
    }

    pub(super) fn balance(link: &mut Link<T>) {
        let balance = Self::get_balance(link);

        if balance < -1 {
            let left_balance = if let Some(node) = link {
                Self::get_balance(&node.left)
            } else {
                0
            };

            if left_balance > 0 {
                if let Some(node) = link {
                    Self::left_rotate(&mut node.left);
                }
            }

            Self::right_rotate(link);
        } else if balance > 1 {
            let right_balance = if let Some(node) = link {
                Self::get_balance(&node.right)
            } else {
                0
            };

            if right_balance < 0 {
                if let Some(node) = link {
                    Self::right_rotate(&mut node.right);
                }
            }

            Self::left_rotate(link);
        }
    }
}
