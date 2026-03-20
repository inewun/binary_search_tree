use super::{BST, Link, Node};

impl<T: Ord> BST<T> {
    pub fn new() -> Self {
        Self { root: None }
    }

    pub fn insert(&mut self, value: T) {
        Self::insert_node(&mut self.root, value)
    }

    fn insert_node(link: &mut Link<T>, value: T) {
        match link {
            Some(node) => {
                if node.value >= value {
                    Self::insert_node(&mut node.left, value);
                } else {
                    Self::insert_node(&mut node.right, value);
                }

                Self::update_height(link);
                Self::balance(link);
            }
            None => {
                *link = Some(Box::new(Node {
                    height: 1,
                    value,
                    left: None,
                    right: None,
                }));
            }
        }
    }

    pub fn contains(&self, value: &T) -> bool {
        Self::contains_node(&self.root, &value)
    }

    fn contains_node(link: &Link<T>, value: &T) -> bool {
        match link {
            Some(node) => {
                if &node.value == value {
                    true
                } else if value < &node.value {
                    Self::contains_node(&node.left, value)
                } else {
                    Self::contains_node(&node.right, value)
                }
            }
            None => false,
        }
    }

    pub fn remove(&mut self, value: T) {
        Self::remove_node(&mut self.root, value);
    }

    fn remove_node(link: &mut Link<T>, value: T) {
        if let Some(node) = link {
            if value < node.value {
                Self::remove_node(&mut node.left, value);
            } else if value > node.value {
                Self::remove_node(&mut node.right, value);
            } else {
                if node.left.is_none() {
                    *link = node.right.take();
                } else if node.right.is_none() {
                    *link = node.left.take();
                } else {
                    node.value = Self::remove_max_node(&mut node.left);
                }
            }

            Self::update_height(link);
            Self::balance(link);
        }
    }

    pub fn get_max(&self) -> Option<&T> {
        Self::get_max_node(&self.root).map(|node| &node.value)
    }

    fn get_max_node(link: &Link<T>) -> Option<&Node<T>> {
        match link {
            Some(node) => {
                if node.right.is_none() {
                    Some(node)
                } else {
                    Self::get_max_node(&node.right)
                }
            }
            None => None,
        }
    }

    pub fn get_min(&self) -> Option<&T> {
        Self::get_min_node(&self.root).map(|node| &node.value)
    }

    fn get_min_node(link: &Link<T>) -> Option<&Node<T>> {
        match link {
            Some(node) => {
                if node.left.is_none() {
                    Some(node)
                } else {
                    Self::get_min_node(&node.left)
                }
            }
            None => None,
        }
    }

    fn remove_max_node(link: &mut Link<T>) -> T {
        let node = link.as_mut().unwrap();

        if node.right.is_some() {
            let value = Self::remove_max_node(&mut node.right);
            Self::update_height(link);
            Self::balance(link);
            return value;
        }

        let mut boxed_node = link.take().unwrap();
        *link = boxed_node.left.take();
        boxed_node.value
    }

    pub fn find<'a>(&'a self, value: &'a T) -> Option<&'a T> {
        Self::find_node(&self.root, value)
    }

    fn find_node<'a>(link: &'a Link<T>, value: &'a T) -> Option<&'a T> {
        match link {
            Some(node) => {
                if value == &node.value {
                    Some(&node.value)
                } else if value < &node.value {
                    Self::find_node(&node.left, value)
                } else {
                    Self::find_node(&node.right, value)
                }
            }
            None => None,
        }
    }

    pub fn clear(&mut self) {
        self.root = None;
    }

    pub fn is_empty(&self) -> bool {
        self.root.is_none()
    }

    pub fn len(&self) -> usize {
        Self::len_node(&self.root)
    }

    fn len_node(link: &Link<T>) -> usize {
        match link {
            Some(node) => 1 + Self::len_node(&node.left) + Self::len_node(&node.right),
            None => 0,
        }
    }
}
