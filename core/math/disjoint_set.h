/**************************************************************************/
/*  disjoint_set.h                                                        */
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

#pragma once

#include "core/templates/hash_map.h"
#include "core/templates/vector.h"

// Only the key-to-index map and the original allocator remain in C++.
extern "C" {
struct RustDisjointSet;
RustDisjointSet *godot_disjoint_set_create();
void godot_disjoint_set_destroy(RustDisjointSet *p_state);
size_t godot_disjoint_set_insert(RustDisjointSet *p_state);
void godot_disjoint_set_union(RustDisjointSet *p_state, size_t p_a, size_t p_b);
size_t godot_disjoint_set_find(RustDisjointSet *p_state, size_t p_id);
bool godot_disjoint_set_is_root(const RustDisjointSet *p_state, size_t p_id);
}

/* This DisjointSet class uses Find with path compression and Union by rank */
template <typename T, typename H = HashMapHasherDefault, typename C = HashMapComparatorDefault<T>, typename AL = DefaultAllocator>
class DisjointSet {
	struct Element {
		T object;
		size_t index = 0;
	};

	typedef HashMap<T, Element *, H, C> MapT;

	MapT elements;

	RustDisjointSet *rust_state = nullptr;

	_FORCE_INLINE_ Element *insert_or_get(T p_object);

public:
	~DisjointSet();

	_FORCE_INLINE_ void insert(T p_object) { (void)insert_or_get(p_object); }

	void create_union(T p_left, T p_right);

	void get_representatives(Vector<T> &r_out_roots);

	void get_members(Vector<T> &r_out_members, T p_representative);
};

/* FUNCTIONS */

template <typename T, typename H, typename C, typename AL>
DisjointSet<T, H, C, AL>::~DisjointSet() {
	for (KeyValue<T, Element *> &E : elements) {
		memdelete_allocator<Element, AL>(E.value);
	}
	godot_disjoint_set_destroy(rust_state);
}

template <typename T, typename H, typename C, typename AL>
typename DisjointSet<T, H, C, AL>::Element *DisjointSet<T, H, C, AL>::insert_or_get(T p_object) {
	typename MapT::Iterator itr = elements.find(p_object);
	if (itr != nullptr) {
		return itr->value;
	}

	Element *new_element = memnew_allocator(Element, AL);
	new_element->object = p_object;
	if (!rust_state) {
		rust_state = godot_disjoint_set_create();
	}
	new_element->index = godot_disjoint_set_insert(rust_state);
	elements.insert(p_object, new_element);

	return new_element;
}

template <typename T, typename H, typename C, typename AL>
void DisjointSet<T, H, C, AL>::create_union(T p_left, T p_right) {
	Element *x = insert_or_get(p_left);
	Element *y = insert_or_get(p_right);
	godot_disjoint_set_union(rust_state, x->index, y->index);
}

template <typename T, typename H, typename C, typename AL>
void DisjointSet<T, H, C, AL>::get_representatives(Vector<T> &r_out_representatives) {
	for (KeyValue<T, Element *> &E : elements) {
		Element *element = E.value;
		if (godot_disjoint_set_is_root(rust_state, element->index)) {
			r_out_representatives.push_back(element->object);
		}
	}
}

template <typename T, typename H, typename C, typename AL>
void DisjointSet<T, H, C, AL>::get_members(Vector<T> &r_out_members, T p_representative) {
	typename MapT::Iterator rep_itr = elements.find(p_representative);
	ERR_FAIL_NULL(rep_itr);

	Element *rep_element = rep_itr->value;
	ERR_FAIL_COND(!godot_disjoint_set_is_root(rust_state, rep_element->index));

	for (KeyValue<T, Element *> &E : elements) {
		size_t parent = godot_disjoint_set_find(rust_state, E.value->index);
		if (parent == rep_element->index) {
			r_out_members.push_back(E.key);
		}
	}
}
