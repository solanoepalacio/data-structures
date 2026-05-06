class TreeNode<T> {
    value: T;
    left: TreeNode<T> | null;
    right: TreeNode<T> | null;
    constructor(value: T) {
        this.value = value;
        this.left = null;
        this.right = null;
    }
}

export class BinarySearchTree<T> {
    private _size: number;
    private root: TreeNode<T> |  null;
    constructor() {
        this._size = 0;
        this.root = null;
    }

    size() {
        return this._size;
    }

    has(value: T) {
        return this.search(this.root, value)
    }

    private search(node: TreeNode<T> | null, value: T): boolean {
        if (node === null) return false;
        if (node.value === value) return true;
        if (value < node.value) return this.search(node.left, value);
        else return this.search(node.right, value);
    }

    min() : T | undefined {
        if (this.root === null) return undefined;
        let node = this.root;
        while (node.left !== null) {
            node = node.left;
        }
        return node.value;
    }

    max() : T | undefined {
        if (this.root === null) return undefined;
        let node = this.root;
        while (node.right !== null) {
            node = node.right;
        }
        return node.value;
    }

    inOrder(): T[] {
        const accumulator: T[] = [];
        this.treeElementsInOrder(this.root, accumulator);
        return accumulator;
    }

    private treeElementsInOrder(node: TreeNode<T> | null, acc: T[]): T[] {
        if (node === null) return acc;
        this.treeElementsInOrder(node.left, acc);
        acc.push(node.value);
        this.treeElementsInOrder(node.right, acc);
        return acc;
    }
    
    insert(value: T) {
        let inserted = false;
        if (this.root === null) {
            this.root = new TreeNode(value);
            inserted = true;
        }
        else {
            inserted = this.insertNode(this.root, value)
        }

        if (inserted) this._size++;

    }

    private insertNode(node: TreeNode<T>, value: T): boolean {
        if (value < node.value) {
            if (node.left === null) {
                node.left = new TreeNode(value);
                return true;
            }
            else {
                return this.insertNode(node.left, value);
            }
        }

        else if (value > node.value) {
            if (node.right === null) {
                node.right = new TreeNode(value);
                return true;
            }
            else {
                return this.insertNode(node.right, value);
            }
        }

        else {
            // value === node.value. Ignore.
            return false;
        }
    }

    remove (value: T) {

    }

    private removeFrom (node: TreeNode<T> | null, value: T): TreeNode<T> | null {

    }
}