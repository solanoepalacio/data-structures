#![allow(dead_code)]

use std::cmp::Ordering;

struct TreeNode<T> {
    value: T,
    left: Option<Box<TreeNode<T>>>,
    right: Option<Box<TreeNode<T>>>,
}

impl <T> TreeNode<T> {
    fn new(value: T) -> Self {
        TreeNode {
            value,
            left: None,
            right: None,
        }
    }

    fn value(&self) -> &T {
        &self.value
    }
}

impl <T: Ord> TreeNode<T> {
    pub fn insert(&mut self, value: T) -> bool {
        match value.cmp(self.value()) {
            Ordering::Equal => {
                // we ignore existing values.
                false
            },
            Ordering::Greater => match self.right.as_mut() {
                Some(r) => r.insert(value),
                None => {
                    self.right = Some(Box::new(TreeNode::new(value)));
                    true
                }
            },
            Ordering::Less => match self.left.as_mut() {
                Some(l) => l.insert(value),
                None => {
                    self.left = Some(Box::new(TreeNode::new(value)));
                    true
                }
            }
        }
    }

    pub fn find(&self, value: &T) -> bool {
        match value.cmp(self.value()) {
            Ordering::Equal => true,
            Ordering::Greater => {
                match &self.right {
                    None => false,
                    Some(r) => r.find(value),
                }
            },
            Ordering::Less => {
                match &self.left {
                    None => false,
                    Some(l) => l.find(value),
                }
            },
        }
    }

    pub fn remove(mut self: Box<Self>, value: &T) -> (bool, Option<Box<TreeNode<T>>>) {
        match value.cmp(self.value()) {
            Ordering::Equal => {
                // this is the node to remove.
                match (self.left.take(), self.right.take()) {
                    (None, None) => (true, None),
                    (Some(l), None) => (true, Some(l)),
                    (None, Some(r)) => (true, Some(r)),
                    (Some(l), Some(r)) => {
                        // has both childs.
                        // get the node with the smallest value in the right subtree

                        let (min, new_right) = r.remove_min();
                        self.left = Some(l);
                        self.value = min;
                        self.right = new_right;

                        (true, Some(self))
                    }
                }

            },
            Ordering::Greater => {
                if let Some(r) = self.right.take() {
                    let (found, new_right) = r.remove(value);
                    self.right = new_right;
                    (found, Some(self))
                }  else {
                    (false, Some(self))
                }
            },
            Ordering::Less => {
                if let Some(l) = self.left.take() {
                    let (found, new_left) = l.remove(value);
                    self.left = new_left;
                    (found, Some(self))
                } else {
                    (false, Some(self))
                }
            },
        }
    }

    fn remove_min(mut self: Box<Self>) -> (T, Option<Box<TreeNode<T>>>) {
        match self.left.take() {
            None => (self.value, self.right),
            Some(l) => {
                let (min, new_left) = l.remove_min();
                self.left = new_left;

                (min, Some(self))
            }
        }
    }

    pub fn min(&self) -> &TreeNode<T> {
        match &self.left {
            None => self,
            Some(l) => l.min(),
        }
    }

    pub fn max(&self) -> &TreeNode<T> {
        match &self.right {
            None => self,
            Some(r) => r.max(),
        }
    }
}

impl <T: Ord + Clone> TreeNode<T> {
    pub fn in_order(&self) -> Vec<T> {
        let mut in_order: Vec<T> = Vec::new();
        if let Some(l) = &self.left {
            in_order.extend(l.in_order());
        }
        
        in_order.push(self.value.clone());

        if let Some(r) = &self.right {
            in_order.extend(r.in_order());
        }

        in_order
    }
}

struct BinarySearchTree<T> {
    root: Option<Box<TreeNode<T>>>,
    size: usize,
}

impl <T> BinarySearchTree<T> {
    fn new() -> Self {
        BinarySearchTree {
            root: None,
            size: 0,
        }
    }
}

impl <T:Ord + Clone> BinarySearchTree<T> {
    pub fn size(&self) -> usize {
        self.size
    }

    pub fn has(&self, value: &T) -> bool {
        match &self.root {
            None => false,
            Some(r) => r.find(&value),
        }
    }

    pub fn min(&self) -> Option<&T> {
        match &self.root {
            None => None,
            Some(r) => Some(r.min().value()),
        }
    }

    pub fn max(&self) -> Option<&T> {
        match &self.root {
            None => None,
            Some(l) => Some(l.max().value()),
        }
    }

    pub fn in_order(&self) -> Vec<T> {
        if let Some(r) = &self.root {
            r.in_order()
        }
        else {
            vec![]
        }
        
    }

    pub fn insert(&mut self, value: T) -> bool {
        match self.root.as_mut() {
            None => {
                self.root = Some(Box::new(TreeNode::new(value)));
                self.size  += 1;
                true
            },
            Some(node) => {
                let inserted = node.insert(value);

                if inserted {
                    self.size += 1;
                    true
                } else {
                    false
                }
            }
        }
    }

    pub fn remove(&mut self, value: &T) -> bool {
        match self.root.take() {
            None => false,
            Some(r) => {
                let (found, new_root) = r.remove(value);
                if found {
                    self.root = new_root;
                    self.size -= 1;
                    true
                } else {
                    false
                }
            }
        }
    }

}

#[cfg(test)]
mod tests {
    use super::BinarySearchTree;

    fn make_tree() -> BinarySearchTree<i32> {
        BinarySearchTree::new()
    }

    mod empty_tree {
        use super::*;

        #[test]
        fn has_size_zero() {
            let tree = make_tree();
            assert_eq!(tree.size(), 0);
        }

        #[test]
        fn has_returns_false_for_any_value() {
            let tree = make_tree();
            assert!(!tree.has(&1));
            assert!(!tree.has(&0));
            assert!(!tree.has(&-1));
        }

        #[test]
        fn min_and_max_return_none() {
            let tree = make_tree();
            assert_eq!(tree.min(), None);
            assert_eq!(tree.max(), None);
        }

        #[test]
        fn in_order_returns_empty() {
            let tree = make_tree();
            assert_eq!(tree.in_order(), Vec::<i32>::new());
        }

        #[test]
        fn remove_returns_false() {
            let mut tree = make_tree();
            assert!(!tree.remove(&42));
        }
    }

    mod insert {
        use super::*;

        #[test]
        fn inserts_a_single_value() {
            let mut tree = make_tree();
            tree.insert(10);
            assert_eq!(tree.size(), 1);
            assert!(tree.has(&10));
            assert_eq!(tree.in_order(), vec![10]);
        }

        #[test]
        fn inserts_multiple_values_and_keeps_in_order_sorted() {
            let mut tree = make_tree();
            for v in [5, 2, 8, 1, 3, 7, 9] {
                tree.insert(v);
            }
            assert_eq!(tree.size(), 7);
            assert_eq!(tree.in_order(), vec![1, 2, 3, 5, 7, 8, 9]);
        }

        #[test]
        fn handles_ascending_insertion_order() {
            let mut tree = make_tree();
            for v in [1, 2, 3, 4, 5] {
                tree.insert(v);
            }
            assert_eq!(tree.in_order(), vec![1, 2, 3, 4, 5]);
            assert_eq!(tree.size(), 5);
        }

        #[test]
        fn handles_descending_insertion_order() {
            let mut tree = make_tree();
            for v in [5, 4, 3, 2, 1] {
                tree.insert(v);
            }
            assert_eq!(tree.in_order(), vec![1, 2, 3, 4, 5]);
            assert_eq!(tree.size(), 5);
        }

        #[test]
        fn ignores_duplicate_values() {
            let mut tree = make_tree();
            for v in [5, 3, 7, 5, 3] {
                tree.insert(v);
            }
            assert_eq!(tree.size(), 3);
            assert_eq!(tree.in_order(), vec![3, 5, 7]);
        }
    }

    mod has {
        use super::*;

        fn populated() -> BinarySearchTree<i32> {
            let mut tree = make_tree();
            for v in [50, 30, 70, 20, 40, 60, 80] {
                tree.insert(v);
            }
            tree
        }

        #[test]
        fn returns_true_for_inserted_values() {
            let tree = populated();
            for v in [50, 30, 70, 20, 40, 60, 80] {
                assert!(tree.has(&v), "expected has({v}) to be true");
            }
        }

        #[test]
        fn returns_false_for_values_never_inserted() {
            let tree = populated();
            for v in [0, 25, 35, 45, 100, -1] {
                assert!(!tree.has(&v), "expected has({v}) to be false");
            }
        }
    }

    mod min_max {
        use super::*;

        #[test]
        fn returns_minimum_and_maximum() {
            let mut tree = make_tree();
            for v in [50, 30, 70, 20, 40, 60, 80] {
                tree.insert(v);
            }
            assert_eq!(tree.min(), Some(&20));
            assert_eq!(tree.max(), Some(&80));
        }

        #[test]
        fn handles_single_element_tree() {
            let mut tree = make_tree();
            tree.insert(42);
            assert_eq!(tree.min(), Some(&42));
            assert_eq!(tree.max(), Some(&42));
        }

        #[test]
        fn updates_min_max_as_new_extremes_are_inserted() {
            let mut tree = make_tree();
            tree.insert(10);
            tree.insert(20);
            assert_eq!(tree.min(), Some(&10));
            assert_eq!(tree.max(), Some(&20));

            tree.insert(5);
            tree.insert(30);
            assert_eq!(tree.min(), Some(&5));
            assert_eq!(tree.max(), Some(&30));
        }
    }

    mod remove {
        use super::*;

    //     // Tree shape:
    //     //          50
    //     //         /  \
    //     //       30    70
    //     //      /  \  /  \
    //     //     20 40 60  80
    //     //                \
    //     //                90
        fn populated() -> BinarySearchTree<i32> {
            let mut tree = make_tree();
            for v in [50, 30, 70, 20, 40, 60, 80, 90] {
                tree.insert(v);
            }
            tree
        }

        #[test]
        fn returns_false_when_value_not_present() {
            let mut tree = populated();
            let before = tree.size();
            assert!(!tree.remove(&999));
            assert_eq!(tree.size(), before);
        }

        #[test]
        fn removes_a_leaf_node() {
            let mut tree = populated();
            assert!(tree.remove(&20));
            assert!(!tree.has(&20));
            assert_eq!(tree.size(), 7);
            assert_eq!(tree.in_order(), vec![30, 40, 50, 60, 70, 80, 90]);
        }

        #[test]
        fn removes_a_node_with_one_child() {
            // 80 has only a right child (90)
            let mut tree = populated();
            assert!(tree.remove(&80));
            assert!(!tree.has(&80));
            assert!(tree.has(&90));
            assert_eq!(tree.size(), 7);
            assert_eq!(tree.in_order(), vec![20, 30, 40, 50, 60, 70, 90]);
        }

        #[test]
        fn removes_a_node_with_two_children() {
            // 30 has children 20 and 40
            let mut tree = populated();
            assert!(tree.remove(&30));
            assert!(!tree.has(&30));
            assert!(tree.has(&20));
            assert!(tree.has(&40));
            assert_eq!(tree.size(), 7);
            assert_eq!(tree.in_order(), vec![20, 40, 50, 60, 70, 80, 90]);
        }

        #[test]
        fn removes_the_root() {
            let mut tree = populated();
            assert!(tree.remove(&50));
            assert!(!tree.has(&50));
            assert_eq!(tree.size(), 7);
            assert_eq!(tree.in_order(), vec![20, 30, 40, 60, 70, 80, 90]);
            for v in [20, 30, 40, 60, 70, 80, 90] {
                assert!(tree.has(&v), "expected has({v}) to be true after root removal");
            }
        }

        #[test]
        fn can_remove_every_node_down_to_empty() {
            let mut tree = populated();
            for v in [50, 30, 70, 20, 40, 60, 80, 90] {
                assert!(tree.remove(&v), "expected remove({v}) to succeed");
            }
            assert_eq!(tree.size(), 0);
            assert_eq!(tree.in_order(), Vec::<i32>::new());
            assert_eq!(tree.min(), None);
            assert_eq!(tree.max(), None);
        }

        #[test]
        fn removing_the_only_node_empties_the_tree() {
            let mut tree = make_tree();
            tree.insert(7);
            assert!(tree.remove(&7));
            assert_eq!(tree.size(), 0);
            assert!(!tree.has(&7));
            assert_eq!(tree.in_order(), Vec::<i32>::new());
        }
    }

    mod mixed_operations {
        use super::*;

        #[test]
        fn keeps_invariants_across_interleaved_inserts_and_removes() {
            let mut tree = make_tree();
            tree.insert(10);
            tree.insert(5);
            tree.insert(15);
            assert_eq!(tree.in_order(), vec![5, 10, 15]);

            tree.remove(&10);
            assert_eq!(tree.in_order(), vec![5, 15]);
            assert!(!tree.has(&10));

            tree.insert(12);
            tree.insert(3);
            assert_eq!(tree.in_order(), vec![3, 5, 12, 15]);
            assert_eq!(tree.size(), 4);
            assert_eq!(tree.min(), Some(&3));
            assert_eq!(tree.max(), Some(&15));
        }
    }
}
