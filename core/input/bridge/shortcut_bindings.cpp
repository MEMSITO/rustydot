/**************************************************************************/
/*  shortcut_bindings.cpp                                                 */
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

#include "core/input/input_rust.h"
#include "core/input/shortcut.h"
#include "core/object/class_db.h"

void Shortcut::set_events(const Array &p_events) {
	const int nested = godot_shortcut_find(&p_events, p_events.size(), [](const void *p_array, int32_t p_index) {
		Ref<InputEventShortcut> event = (*static_cast<const Array *>(p_array))[p_index];
		return event.is_valid();
	});
	ERR_FAIL_COND_MSG(nested >= 0, "Cannot set a shortcut event to an instance of InputEventShortcut.");

	events = p_events;
	emit_changed();
}

void Shortcut::set_events_list(const List<Ref<InputEvent>> *p_events) {
	events.clear();

	for (const Ref<InputEvent> &ie : *p_events) {
		events.push_back(ie);
	}
}

Array Shortcut::get_events() const {
	return events;
}

bool Shortcut::matches_event(const Ref<InputEvent> &p_event) const {
	Ref<InputEventShortcut> ies = p_event;
	if (ies.is_valid()) {
		if (ies->get_shortcut().ptr() == this) {
			return true;
		}
	}

	struct Search {
		const Array &events;
		const Ref<InputEvent> &event;
	} search{ events, p_event };
	return godot_shortcut_find(&search, events.size(), [](const void *p_context, int32_t p_index) {
		const Search &context = *static_cast<const Search *>(p_context);
		Ref<InputEvent> binding = context.events[p_index];
		return binding.is_valid() && binding->is_match(context.event);
	}) >= 0;
}

static int first_shortcut_event(const Array &p_events) {
	return godot_shortcut_find(&p_events, p_events.size(), [](const void *p_array, int32_t p_index) {
		Ref<InputEvent> event = (*static_cast<const Array *>(p_array))[p_index];
		return event.is_valid();
	});
}

String Shortcut::get_as_text() const {
	const int index = first_shortcut_event(events);
	if (index >= 0) {
		Ref<InputEvent> event = events[index];
		return event->as_text();
	}
	return "None";
}

Ref<Shortcut> Shortcut::make_from_action(const StringName &p_action) {
	Ref<InputEventAction> event;
	event.instantiate();
	event->set_action(p_action);

	Ref<Shortcut> shortcut;
	shortcut.instantiate();
	shortcut->set_events({ event });
	return shortcut;
}

bool Shortcut::has_valid_event() const {
	return first_shortcut_event(events) >= 0;
}

void Shortcut::_bind_methods() {
	ClassDB::bind_method(D_METHOD("set_events", "events"), &Shortcut::set_events);
	ClassDB::bind_method(D_METHOD("get_events"), &Shortcut::get_events);

	ClassDB::bind_method(D_METHOD("has_valid_event"), &Shortcut::has_valid_event);

	ClassDB::bind_method(D_METHOD("matches_event", "event"), &Shortcut::matches_event);
	ClassDB::bind_method(D_METHOD("get_as_text"), &Shortcut::get_as_text);

	ADD_PROPERTY(PropertyInfo(Variant::ARRAY, "events", PROPERTY_HINT_ARRAY_TYPE, MAKE_RESOURCE_TYPE_HINT("InputEvent,-InputEventShortcut")), "set_events", "get_events");
}

bool Shortcut::is_event_array_equal(const Array &p_event_array1, const Array &p_event_array2) {
	return godot_shortcut_equal(&p_event_array1, p_event_array1.size(), &p_event_array2, p_event_array2.size(), [](const void *p_left, const void *p_right, int32_t p_index) {
		Ref<InputEvent> left = (*static_cast<const Array *>(p_left))[p_index];
		Ref<InputEvent> right = (*static_cast<const Array *>(p_right))[p_index];
		return left.is_valid() && left->is_match(right);
	});
}
