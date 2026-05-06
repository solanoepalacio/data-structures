import { describe, it, beforeEach } from 'node:test';
import assert from 'node:assert/strict';

import { BinarySearchTree } from './binary-search-tree.ts';

describe('BinarySearchTree', () => {
  let tree: BinarySearchTree<number>;

  beforeEach(() => {
    tree = new BinarySearchTree<number>();
  });

  describe.only('empty tree', () => {
    it('has size 0', () => {
      assert.equal(tree.size(), 0);
    });

    it('has() returns false for any value', () => {
      assert.equal(tree.has(1), false);
      assert.equal(tree.has(0), false);
      assert.equal(tree.has(-1), false);
    });

    it('min() and max() return undefined', () => {
      assert.equal(tree.min(), undefined);
      assert.equal(tree.max(), undefined);
    });

    it('inOrder() returns an empty array', () => {
      assert.deepEqual(tree.inOrder(), []);
    });

    it('remove() returns false', () => {
      assert.equal(tree.remove(42), false);
    });
  });

  describe('insert', () => {
    it('inserts a single value', () => {
      tree.insert(10);
      assert.equal(tree.size(), 1);
      assert.equal(tree.has(10), true);
      assert.deepEqual(tree.inOrder(), [10]);
    });

    it('inserts multiple values and keeps in-order traversal sorted', () => {
      [5, 2, 8, 1, 3, 7, 9].forEach((v) => tree.insert(v));
      assert.equal(tree.size(), 7);
      assert.deepEqual(tree.inOrder(), [1, 2, 3, 5, 7, 8, 9]);
    });

    it('handles ascending insertion order', () => {
      [1, 2, 3, 4, 5].forEach((v) => tree.insert(v));
      assert.deepEqual(tree.inOrder(), [1, 2, 3, 4, 5]);
      assert.equal(tree.size(), 5);
    });

    it('handles descending insertion order', () => {
      [5, 4, 3, 2, 1].forEach((v) => tree.insert(v));
      assert.deepEqual(tree.inOrder(), [1, 2, 3, 4, 5]);
      assert.equal(tree.size(), 5);
    });

    it('ignores duplicate values (size and traversal unchanged)', () => {
      [5, 3, 7, 5, 3].forEach((v) => tree.insert(v));
      assert.equal(tree.size(), 3);
      assert.deepEqual(tree.inOrder(), [3, 5, 7]);
    });
  });

  describe('has', () => {
    beforeEach(() => {
      [50, 30, 70, 20, 40, 60, 80].forEach((v) => tree.insert(v));
    });

    it('returns true for inserted values', () => {
      for (const v of [50, 30, 70, 20, 40, 60, 80]) {
        assert.equal(tree.has(v), true, `expected has(${v}) to be true`);
      }
    });

    it('returns false for values that were never inserted', () => {
      for (const v of [0, 25, 35, 45, 100, -1]) {
        assert.equal(tree.has(v), false, `expected has(${v}) to be false`);
      }
    });
  });

  describe('min / max', () => {
    it('returns the minimum and maximum values', () => {
      [50, 30, 70, 20, 40, 60, 80].forEach((v) => tree.insert(v));
      assert.equal(tree.min(), 20);
      assert.equal(tree.max(), 80);
    });

    it('handles a single-element tree', () => {
      tree.insert(42);
      assert.equal(tree.min(), 42);
      assert.equal(tree.max(), 42);
    });

    it('updates min/max as new extremes are inserted', () => {
      tree.insert(10);
      tree.insert(20);
      assert.equal(tree.min(), 10);
      assert.equal(tree.max(), 20);

      tree.insert(5);
      tree.insert(30);
      assert.equal(tree.min(), 5);
      assert.equal(tree.max(), 30);
    });
  });

  describe('remove', () => {
    beforeEach(() => {
      // Tree shape:
      //          50
      //         /  \
      //       30    70
      //      /  \  /  \
      //     20 40 60  80
      //              \
      //              90
      [50, 30, 70, 20, 40, 60, 80, 90].forEach((v) => tree.insert(v));
    });

    it('returns false when removing a value that is not present', () => {
      const before = tree.size();
      assert.equal(tree.remove(999), false);
      assert.equal(tree.size(), before);
    });

    it('removes a leaf node', () => {
      assert.equal(tree.remove(20), true);
      assert.equal(tree.has(20), false);
      assert.equal(tree.size(), 7);
      assert.deepEqual(tree.inOrder(), [30, 40, 50, 60, 70, 80, 90]);
    });

    it('removes a node with one child', () => {
      // 80 has only a right child (90)
      assert.equal(tree.remove(80), true);
      assert.equal(tree.has(80), false);
      assert.equal(tree.has(90), true);
      assert.equal(tree.size(), 7);
      assert.deepEqual(tree.inOrder(), [20, 30, 40, 50, 60, 70, 90]);
    });

    it('removes a node with two children', () => {
      // 30 has children 20 and 40
      assert.equal(tree.remove(30), true);
      assert.equal(tree.has(30), false);
      assert.equal(tree.has(20), true);
      assert.equal(tree.has(40), true);
      assert.equal(tree.size(), 7);
      assert.deepEqual(tree.inOrder(), [20, 40, 50, 60, 70, 80, 90]);
    });

//     it('removes the root', () => {
//       assert.equal(tree.remove(50), true);
//       assert.equal(tree.has(50), false);
//       assert.equal(tree.size(), 7);
//       assert.deepEqual(tree.inOrder(), [20, 30, 40, 60, 70, 80, 90]);
//       // remaining values still reachable
//       for (const v of [20, 30, 40, 60, 70, 80, 90]) {
//         assert.equal(tree.has(v), true, `expected has(${v}) to be true after root removal`);
//       }
//     });

//     it('can remove every node down to empty', () => {
//       const values = [50, 30, 70, 20, 40, 60, 80, 90];
//       for (const v of values) {
//         assert.equal(tree.remove(v), true, `expected remove(${v}) to succeed`);
//       }
//       assert.equal(tree.size(), 0);
//       assert.deepEqual(tree.inOrder(), []);
//       assert.equal(tree.min(), undefined);
//       assert.equal(tree.max(), undefined);
//     });

//     it('removing the only node empties the tree', () => {
//       const t = new BinarySearchTree<number>();
//       t.insert(7);
//       assert.equal(t.remove(7), true);
//       assert.equal(t.size(), 0);
//       assert.equal(t.has(7), false);
//       assert.deepEqual(t.inOrder(), []);
//     });
  });

//   describe('mixed operations', () => {
//     it('keeps invariants across interleaved inserts and removes', () => {
//       tree.insert(10);
//       tree.insert(5);
//       tree.insert(15);
//       assert.deepEqual(tree.inOrder(), [5, 10, 15]);

//       tree.remove(10);
//       assert.deepEqual(tree.inOrder(), [5, 15]);
//       assert.equal(tree.has(10), false);

//       tree.insert(12);
//       tree.insert(3);
//       assert.deepEqual(tree.inOrder(), [3, 5, 12, 15]);
//       assert.equal(tree.size(), 4);
//       assert.equal(tree.min(), 3);
//       assert.equal(tree.max(), 15);
//     });
//   });
});
