/**************************************************************************/
/*  dynamic_bvh_binds.cpp                                                 */
/**************************************************************************/
/*                         This file is part of:                          */
/*                             RUSTYDOT ENGINE                            */
/*                        https://godotengine.org                         */
/**************************************************************************/
/* Copyright (c) 2026-present Rustydot Engine contributors                */
/*                                          (see RUSTYDOT_AUTHORS.md)     */
/* Copyright (c) 2014-present Godot Engine contributors (see AUTHORS.md). */
/* Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur.                  */
/*                                                                        */
/* Permission is hereby granted, free of charge, to any person obtaining  */
/* a copy of this software and associated documentation files (the        */
/* "Software"), to deal in the Software without restriction, including    */
/* without limitation the rights to use, copy, modify, merge, publish,    */
/* distribute, sublicense, and/or sell copies of the Software, and to     */
/* permit persons to whom the Software is furnished to do so, subject to  */
/* the following conditions:                                              */
/*                                                                        */
/* The above copyright notice and this permission notice shall be         */
/* included in all copies or substantial portions of the Software.        */
/*                                                                        */
/* THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,        */
/* EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF     */
/* MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. */
/* IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY   */
/* CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,   */
/* TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE      */
/* SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.                 */
/**************************************************************************/

#include "core/math/dynamic_bvh.h"

#include <cstddef>

void DynamicBVH::_delete_node(Node *p_node) {
	node_allocator.free(p_node);
}

void DynamicBVH::_recurse_delete_node(Node *p_node) {
	if (!p_node->is_leaf()) {
		_recurse_delete_node(p_node->children[0]);
		_recurse_delete_node(p_node->children[1]);
	}
	if (p_node == bvh_root) {
		bvh_root = nullptr;
	}
	_delete_node(p_node);
}

DynamicBVH::Node *DynamicBVH::_create_node(Node *p_parent, void *p_data) {
	Node *node = node_allocator.alloc();
	node->parent = p_parent;
	node->data = p_data;
	return (node);
}

DynamicBVH::Node *DynamicBVH::_create_node_with_volume(Node *p_parent, const Volume &p_volume, void *p_data) {
	Node *node = _create_node(p_parent, p_data);
	node->volume = p_volume;
	return node;
}

extern "C" {
using RustBVHAllocate = void *(*)(void *, void *, const Vector3 *, const Vector3 *);
using RustBVHFree = void (*)(void *, void *);
void *godot_dynamic_bvh_insert(void *context, void *root, void *start, void *leaf, uint32_t *tie, RustBVHAllocate alloc);
void *godot_dynamic_bvh_remove(void *context, void **root, void *leaf, RustBVHFree free_node);
void *godot_dynamic_bvh_rebuild(void *context, void *leaves, size_t count, size_t threshold, RustBVHAllocate alloc);
void *godot_dynamic_bvh_rotate(void *node, void **root);
}

void *DynamicBVH::_rust_allocate_node(void *p_context, void *p_parent, const Vector3 *p_min, const Vector3 *p_max) {
	static_assert(sizeof(Volume) == 2 * sizeof(Vector3));
	static_assert(offsetof(Volume, min) == 0);
	static_assert(offsetof(Volume, max) == sizeof(Vector3));
	static_assert(offsetof(Node, volume) == 0);
	static_assert(offsetof(Node, parent) == sizeof(Volume));
	static_assert(offsetof(Node, children) == sizeof(Volume) + sizeof(void *));
	static_assert(sizeof(Node) == (sizeof(Volume) + 3 * sizeof(void *) + alignof(Node) - 1) / alignof(Node) * alignof(Node));
	return static_cast<DynamicBVH *>(p_context)->_create_node_with_volume(static_cast<Node *>(p_parent), Volume{ *p_min, *p_max }, nullptr);
}

void DynamicBVH::_rust_free_node(void *p_context, void *p_node) {
	static_cast<DynamicBVH *>(p_context)->_delete_node(static_cast<Node *>(p_node));
}

void DynamicBVH::_insert_leaf(Node *p_root, Node *p_leaf) {
	bvh_root = static_cast<Node *>(godot_dynamic_bvh_insert(this, bvh_root, p_root, p_leaf, &tiebreaker, _rust_allocate_node));
}

DynamicBVH::Node *DynamicBVH::_remove_leaf(Node *r_leaf) {
	void *root = bvh_root;
	Node *base = static_cast<Node *>(godot_dynamic_bvh_remove(this, &root, r_leaf, _rust_free_node));
	bvh_root = static_cast<Node *>(root);
	return base;
}

void DynamicBVH::_fetch_leaves(Node *p_root, LocalVector<Node *> &r_leaves, int p_depth) {
	if (p_root->is_internal() && p_depth) {
		_fetch_leaves(p_root->children[0], r_leaves, p_depth - 1);
		_fetch_leaves(p_root->children[1], r_leaves, p_depth - 1);
		_delete_node(p_root);
	} else {
		r_leaves.push_back(p_root);
	}
}

void DynamicBVH::_bottom_up(Node **r_leaves, int p_count) {
	ERR_FAIL_COND(p_count <= 0);
	r_leaves[0] = static_cast<Node *>(godot_dynamic_bvh_rebuild(this, r_leaves, size_t(p_count), 0, _rust_allocate_node));
}

DynamicBVH::Node *DynamicBVH::_top_down(Node **r_leaves, int p_count, int p_bu_threshold) {
	ERR_FAIL_COND_V(p_bu_threshold <= 1 || p_count <= 0, nullptr);
	return static_cast<Node *>(godot_dynamic_bvh_rebuild(this, r_leaves, size_t(p_count), size_t(p_bu_threshold), _rust_allocate_node));
}

DynamicBVH::Node *DynamicBVH::_node_sort(Node *r_node, Node *&r_root) {
	ERR_FAIL_COND_V(!r_node->is_internal(), nullptr);
	void *root = r_root;
	Node *result = static_cast<Node *>(godot_dynamic_bvh_rotate(r_node, &root));
	r_root = static_cast<Node *>(root);
	return result;
}

void DynamicBVH::clear() {
	if (bvh_root) {
		_recurse_delete_node(bvh_root);
	}
	lkhd = -1;
	opath = 0;
}

void DynamicBVH::optimize_bottom_up() {
	if (bvh_root) {
		LocalVector<Node *> leaves;
		_fetch_leaves(bvh_root, leaves);
		_bottom_up(&leaves[0], leaves.size());
		bvh_root = leaves[0];
	}
}

void DynamicBVH::optimize_top_down(int p_bu_threshold) {
	ERR_FAIL_COND(p_bu_threshold <= 1);
	if (bvh_root) {
		LocalVector<Node *> leaves;
		_fetch_leaves(bvh_root, leaves);
		bvh_root = _top_down(&leaves[0], leaves.size(), p_bu_threshold);
	}
}

void DynamicBVH::optimize_incremental(int p_passes) {
	if (p_passes < 0) {
		p_passes = total_leaves;
	}
	if (p_passes > 0) {
		do {
			if (!bvh_root) {
				break;
			}
			Node *node = bvh_root;
			unsigned bit = 0;
			while (node->is_internal()) {
				node = _node_sort(node, bvh_root)->children[(opath >> bit) & 1];
				bit = (bit + 1) & (sizeof(unsigned) * 8 - 1);
			}
			_update(node);
			++opath;
		} while (--p_passes);
	}
}

DynamicBVH::ID DynamicBVH::insert(const AABB &p_box, void *p_userdata) {
	Volume volume;
	volume.min = p_box.position;
	volume.max = p_box.position + p_box.size;

	Node *leaf = _create_node_with_volume(nullptr, volume, p_userdata);
	_insert_leaf(bvh_root, leaf);
	++total_leaves;

	ID id;
	id.node = leaf;

	return id;
}

void DynamicBVH::_update(Node *r_leaf, int p_lookahead) {
	Node *root = _remove_leaf(r_leaf);
	if (root) {
		if (p_lookahead >= 0) {
			for (int i = 0; (i < p_lookahead) && root->parent; ++i) {
				root = root->parent;
			}
		} else {
			root = bvh_root;
		}
	}
	_insert_leaf(root, r_leaf);
}

bool DynamicBVH::update(const ID &p_id, const AABB &p_box) {
	ERR_FAIL_COND_V(!p_id.is_valid(), false);
	Node *leaf = p_id.node;

	Volume volume;
	volume.min = p_box.position;
	volume.max = p_box.position + p_box.size;

	if (leaf->volume.min.is_equal_approx(volume.min) && leaf->volume.max.is_equal_approx(volume.max)) {
		// noop
		return false;
	}

	Node *base = _remove_leaf(leaf);
	if (base) {
		if (lkhd >= 0) {
			for (int i = 0; (i < lkhd) && base->parent; ++i) {
				base = base->parent;
			}
		} else {
			base = bvh_root;
		}
	}
	leaf->volume = volume;
	_insert_leaf(base, leaf);
	return true;
}

void DynamicBVH::remove(const ID &p_id) {
	ERR_FAIL_COND(!p_id.is_valid());
	Node *leaf = p_id.node;
	_remove_leaf(leaf);
	_delete_node(leaf);
	--total_leaves;
}

void DynamicBVH::_extract_leaves(Node *p_node, List<ID> *r_elements) {
	if (p_node->is_internal()) {
		_extract_leaves(p_node->children[0], r_elements);
		_extract_leaves(p_node->children[1], r_elements);
	} else {
		ID id;
		id.node = p_node;
		r_elements->push_back(id);
	}
}

void DynamicBVH::set_index(uint32_t p_index) {
	ERR_FAIL_COND(bvh_root != nullptr);
	index = p_index;
}

uint32_t DynamicBVH::get_index() const {
	return index;
}

void DynamicBVH::get_elements(List<ID> *r_elements) {
	if (bvh_root) {
		_extract_leaves(bvh_root, r_elements);
	}
}

int DynamicBVH::get_leaf_count() const {
	return total_leaves;
}
int DynamicBVH::get_max_depth() const {
	if (bvh_root) {
		int depth = 1;
		int max_depth = 0;
		bvh_root->get_max_depth(depth, max_depth);
		return max_depth;
	} else {
		return 0;
	}
}

DynamicBVH::~DynamicBVH() {
	clear();
}
