mod balancing;
mod core;
mod print;
mod traverse;

type Link<T> = Option<Box<Node<T>>>;

pub struct BST<T> {
    pub(crate) root: Link<T>,
}

pub(crate) struct Node<T> {
    pub(crate) height: usize,
    pub(crate) value: T,
    pub(crate) left: Link<T>,
    pub(crate) right: Link<T>,
}
