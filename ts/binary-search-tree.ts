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

type Comparator<T> = (a: T, b: T) => -1 | 0 | 1;
const defaultComparator = (a: number, b: number) => a === b ? 0 : a > b ? 1 : -1;

export class BinarySearchTree<T> {
    private _size: number;
    private _root: TreeNode<T> |  null;
    private _compare: Comparator<T>;
    constructor(comparator: Comparator<T> = defaultComparator as Comparator<T>) {
        this._size = 0;
        this._root = null;
        this._compare = comparator;
    }

    size() {
        return this._size;
    }

    has(value: T): boolean {
        return this.search(this._root, value) !== null;
    }

    private search(node: TreeNode<T> | null, value: T): TreeNode<T> | null {
            if (node === null) return null;

        switch (this._compare(value, node.value)) {
            case -1: 
                return this.search(node.left, value);
            case 0:
                return node;
            case 1:
                return this.search(node.right, value);
            default:
                throw new Error("shouldn't happen");
        }
    }

    private leftMostIn(node: TreeNode<T>): TreeNode<T> {
        while (node.left !== null) {
            node = node.left;
        }
        return node;
    }

    min() : T | undefined {
        if (this._root === null) return undefined;
        const smallestNode = this.leftMostIn(this._root);
        if (smallestNode === null) return undefined;
        return smallestNode.value;
    }

    max() : T | undefined {
        if (this._root === null) return undefined;
        let node = this._root;
        while (node.right !== null) {
            node = node.right;
        }
        return node.value;
    }

    inOrder(): T[] {
        const accumulator: T[] = [];
        this.treeNodesInOrder(this._root, accumulator);
        return accumulator;
    }

    private treeNodesInOrder(node: TreeNode<T> | null, acc: T[]): T[] {
        if (node === null) return acc;
        this.treeNodesInOrder(node.left, acc);
        acc.push(node.value);
        this.treeNodesInOrder(node.right, acc);
        return acc;
    }
    
    insert(value: T) {
        let inserted = false;
        if (this._root === null) {
            this._root = new TreeNode(value);
            inserted = true;
        }
        else {
            inserted = this.insertNode(this._root, value)
        }

        if (inserted) this._size++;
    }

    private insertNode(node: TreeNode<T>, value: T): boolean {
        switch(this._compare(value, node.value)) {
            case -1:
                if (node.left === null) {
                    node.left = new TreeNode(value);
                    return true;
                }

                else return this.insertNode(node.left, value);
            
            case 0:
                return false;
            case 1:
                if (node.right === null) {
                    node.right = new TreeNode(value);
                    return true;
                }

                else return this.insertNode(node.right, value);
            default:
                throw new Error("shouldn't happen");
        }
    }

    remove (value: T): boolean {
        const exists = this.has(value);
        if (exists) {
            this._root = this.removeFromSubtree(this._root, value);
            this._size--;
        }
        return exists;
    }

    removeFromSubtree(node: TreeNode<T> | null, value: T): TreeNode<T> | null {
        if (node === null) return null;
        if (value < node.value) {
            node.left = this.removeFromSubtree(node.left, value);
            return node;
        }

        if (value > node.value) {
            node.right = this.removeFromSubtree(node.right, value);
            return node;
        }

        if (node.left === null) return node.right;
        if (node.right === null) return node.left;

        const successor = this.leftMostIn(node.right);
        node.value = successor.value;
        node.right = this.removeFromSubtree(node.right, successor.value);
        return node;
    }
}