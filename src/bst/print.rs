use super::{BST, Link};
use std::fmt::{Display, Formatter, Result};

impl<T: Display> Display for BST<T> {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result {
        Self::fmt_nodes(f, &self.root, 0, "Root: ")
    }
}

impl<T: Display> BST<T> {
    fn fmt_nodes(f: &mut Formatter<'_>, link: &Link<T>, level: usize, prefix: &str) -> Result {
        if let Some(node) = link {
            Self::fmt_nodes(f, &node.right, level + 1, "R---")?;

            for _ in 0..level {
                write!(f, "    ")?;
            }

            writeln!(f, "{}{}", prefix, node.value)?;

            Self::fmt_nodes(f, &node.left, level + 1, "L--- ")?;
        }

        Ok(())
    }
}
