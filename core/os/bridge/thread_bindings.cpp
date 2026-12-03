/**************************************************************************/
/*  thread.cpp                                                            */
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

#include "platform_config.h" // IWYU pragma: keep. Can override the implementation.

#ifndef PLATFORM_THREAD_OVERRIDE // See details in thread.h.

#include "core/os/thread.h"

#ifdef THREADS_ENABLED
#include "core/object/script_language.h"

#ifdef UNIX_ENABLED
#include <pthread.h>
#endif

struct RustThreadHooks {
	void (*priority)(Thread::Priority);
	void (*init)();
	void (*enter)();
	void (*wrapper)(Thread::Callback, void *);
	void (*exit)();
	void (*term)();
};

extern "C" {
uint64_t godot_thread_next_id();
bool godot_thread_make_main();
bool godot_thread_release_main();
RustThreadHandle *godot_thread_start(uint64_t p_id, Thread::Priority p_priority, Thread::Callback p_callback, void *p_data, const RustThreadHooks *p_hooks, size_t p_stack_size);
void godot_thread_finish(RustThreadHandle *p_thread, bool p_join);
}

// Match the stack reservation used by the platform's default native threads.
static size_t native_stack_size() {
	size_t size = 0;
#ifdef UNIX_ENABLED
	pthread_attr_t attr;
	if (pthread_attr_init(&attr) == 0) {
		pthread_attr_getstacksize(&attr, &size);
		pthread_attr_destroy(&attr);
	}
#endif
	return size;
}

#endif

Thread::PlatformFunctions Thread::platform_functions;

void Thread::_set_platform_functions(const PlatformFunctions &p_functions) {
	platform_functions = p_functions;
}

#ifdef THREADS_ENABLED
Thread::ID Thread::start(Thread::Callback p_callback, void *p_user, const Settings &p_settings) {
	ERR_FAIL_COND_V_MSG(id != UNASSIGNED_ID, UNASSIGNED_ID, "A Thread object has been re-started without wait_to_finish() having been called on it.");
	id = godot_thread_next_id();
	const RustThreadHooks hooks{ platform_functions.set_priority, platform_functions.init, ScriptServer::thread_enter, platform_functions.wrapper, ScriptServer::thread_exit, platform_functions.term };
	thread = godot_thread_start(id, p_settings.priority, p_callback, p_user, &hooks, native_stack_size());
	if (!thread) {
		id = UNASSIGNED_ID;
		ERR_FAIL_V_MSG(UNASSIGNED_ID, "Could not start the worker thread.");
	}
	return id;
}

bool Thread::is_started() const {
	return id != UNASSIGNED_ID;
}

void Thread::wait_to_finish() {
	ERR_FAIL_COND_MSG(id == UNASSIGNED_ID, "Attempt of waiting to finish on a thread that was never started.");
	ERR_FAIL_COND_MSG(id == get_caller_id(), "Threads can't wait to finish on themselves, another thread must wait.");
	godot_thread_finish(thread, true);
	thread = nullptr;
	id = UNASSIGNED_ID;
}

void Thread::make_main_thread() {
	CRASH_COND_MSG(!godot_thread_make_main(), "A second thread attempted to become the main thread.");
}

void Thread::release_main_thread() {
	CRASH_COND_MSG(!godot_thread_release_main(), "Trying to release a thread that is not the assigned main thread.");
}

Error Thread::set_name(const String &p_name) {
	if (platform_functions.set_name) {
		return platform_functions.set_name(p_name);
	}

	return ERR_UNAVAILABLE;
}

Thread::~Thread() {
	if (id != UNASSIGNED_ID) {
#ifdef DEBUG_ENABLED
		WARN_PRINT(
				"A Thread object is being destroyed without its completion having been realized.\n"
				"Please call wait_to_finish() on it to ensure correct cleanup.");
#endif
		godot_thread_finish(thread, false);
	}
}

#endif // THREADS_ENABLED

#endif // PLATFORM_THREAD_OVERRIDE
