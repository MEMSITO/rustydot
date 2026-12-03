/**************************************************************************/
/*  os.cpp                                                                */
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

#include "core/os/os.h"

#include "core/config/project_settings.h"
#include "core/io/dir_access.h"
#include "core/io/file_access.h"
#include "core/io/json.h"
#include "core/io/marshalls.h"
#include "core/os/midi_driver.h"
#include "core/os/os_rust.h"
#include "core/version_generated.gen.h"

#include <cstdarg>
#include <cstdio>

#ifdef MINGW_ENABLED
#define MINGW_STDTHREAD_REDUNDANCY_WARNING
#include <thirdparty/mingw-std-threads/mingw.thread.h>
#define THREADING_NAMESPACE mingw_stdthread
#else
#include <thread>
#define THREADING_NAMESPACE std
#endif

OS *OS::singleton = nullptr;
uint64_t OS::target_ticks = 0;

OS *OS::get_singleton() {
	return singleton;
}

bool OS::prefer_meta_over_ctrl() {
#if defined(MACOS_ENABLED) || defined(APPLE_EMBEDDED_ENABLED)
	return true;
#elif defined(WEB_ENABLED)
	return singleton->has_feature("web_macos") || singleton->has_feature("web_ios");
#else
	return false;
#endif
}

uint64_t OS::get_ticks_msec() const {
	return get_ticks_usec() / 1000ULL;
}

double OS::get_unix_time() const {
	return 0;
}

void OS::_set_logger(CompositeLogger *p_logger) {
	memdelete(_logger);
	_logger = p_logger;
}

void OS::add_logger(Logger *p_logger) {
	if (!_logger) {
		Vector<Logger *> loggers;
		loggers.push_back(p_logger);
		_logger = memnew(CompositeLogger(loggers));
	} else {
		_logger->add_logger(p_logger);
	}
}

String OS::get_identifier() const {
	return get_name().to_lower();
}

void OS::print_error(const char *p_function, const char *p_file, int p_line, const char *p_code, const char *p_rationale, bool p_editor_notify, Logger::ErrorType p_type, const Vector<Ref<ScriptBacktrace>> &p_script_backtraces) {
	if (!_stderr_enabled) {
		return;
	}

	if (_logger) {
		_logger->log_error(p_function, p_file, p_line, p_code, p_rationale, p_editor_notify, p_type, p_script_backtraces);
	}
}

void OS::print(const char *p_format, ...) {
	if (!_stdout_enabled) {
		return;
	}

	va_list argp;
	va_start(argp, p_format);

	if (_logger) {
		_logger->logv(p_format, argp, false);
	}

	va_end(argp);
}

void OS::print_rich(const char *p_format, ...) {
	if (!_stdout_enabled) {
		return;
	}

	va_list argp;
	va_start(argp, p_format);

	if (_logger) {
		_logger->logv(p_format, argp, false);
	}

	va_end(argp);
}

void OS::printerr(const char *p_format, ...) {
	if (!_stderr_enabled) {
		return;
	}

	va_list argp;
	va_start(argp, p_format);

	if (_logger) {
		_logger->logv(p_format, argp, true);
	}

	va_end(argp);
}

void OS::alert(const String &p_alert, const String &p_title) {
	fprintf(stderr, "%s: %s\n", p_title.utf8().get_data(), p_alert.utf8().get_data());
}

void OS::set_low_processor_usage_mode(bool p_enabled) {
	low_processor_usage_mode = p_enabled;
}

bool OS::is_in_low_processor_usage_mode() const {
	return low_processor_usage_mode;
}

void OS::set_low_processor_usage_mode_sleep_usec(int p_usec) {
	low_processor_usage_mode_sleep_usec = p_usec;
}

int OS::get_low_processor_usage_mode_sleep_usec() const {
	return low_processor_usage_mode_sleep_usec;
}

void OS::set_delta_smoothing(bool p_enabled) {
	_delta_smoothing_enabled = p_enabled;
}

bool OS::is_delta_smoothing_enabled() const {
	return _delta_smoothing_enabled;
}

String OS::get_executable_path() const {
	return _execpath;
}

int OS::get_process_id() const {
	return -1;
}

bool OS::is_stdout_verbose() const {
	return _verbose_stdout;
}

bool OS::is_stdout_debug_enabled() const {
	return _debug_stdout;
}

bool OS::is_stdout_enabled() const {
	return _stdout_enabled;
}

bool OS::is_stderr_enabled() const {
	return _stderr_enabled;
}

void OS::set_stdout_enabled(bool p_enabled) {
	_stdout_enabled = p_enabled;
}

void OS::set_stderr_enabled(bool p_enabled) {
	_stderr_enabled = p_enabled;
}

String OS::multibyte_to_string(const String &p_encoding, const PackedByteArray &p_array) const {
	return String();
}

PackedByteArray OS::string_to_multibyte(const String &p_encoding, const String &p_string) const {
	return PackedByteArray();
}

int OS::get_exit_code() const {
	return _exit_code;
}

void OS::set_exit_code(int p_code) {
	_exit_code = p_code;
}

String OS::get_locale() const {
	return "en";
}

// Non-virtual helper to extract the 2 or 3-letter language code from
// `get_locale()` in a way that's consistent for all platforms.
String OS::get_locale_language() const {
	return get_locale().left(3).remove_char('_');
}

// Embedded PCK offset.
uint64_t OS::get_embedded_pck_offset() const {
	return 0;
}

// Default boot screen rect scale mode is "Keep Aspect Centered"
Rect2 OS::calculate_boot_screen_rect(const Size2 &p_window_size, const Size2 &p_imgrect_size) const {
	Rect2 rect;
	godot_os_boot_rect(p_window_size.x, p_window_size.y, p_imgrect_size.x, p_imgrect_size.y, &rect);
	return rect;
}

String OS::get_safe_dir_name(const String &p_dir_name, bool p_allow_paths) const {
	String result;
	// The longest expansion is ".." to "twodots".
	ERR_FAIL_COND_V(result.resize_uninitialized(int64_t(MAX(7, p_dir_name.length())) + 1) != OK, String());
	const size_t len = godot_os_safe_dir_name(p_dir_name.get_data(), p_dir_name.length(), p_allow_paths, result.ptrw());
	if (!len) {
		return String();
	}
	result.ptrw()[len] = 0;
	result.resize_uninitialized(len + 1);
	return result;
}

// Path to data, config, cache, etc. OS-specific folders

// Get properly capitalized engine name for system paths
String OS::get_godot_dir_name() const {
	// Default to lowercase, so only override when different case is needed
	return String(GODOT_VERSION_SHORT_NAME).to_lower();
}

// OS equivalent of XDG_DATA_HOME
String OS::get_data_path() const {
	return ".";
}

// OS equivalent of XDG_CONFIG_HOME
String OS::get_config_path() const {
	return ".";
}

// OS equivalent of XDG_CACHE_HOME
String OS::get_cache_path() const {
	return ".";
}

String OS::get_temp_path() const {
	return ".";
}

// Path to macOS .app bundle resources
String OS::get_bundle_resource_dir() const {
	return ".";
}

// Path to macOS .app bundle embedded icon (.icns file).
String OS::get_bundle_icon_path() const {
	return String();
}

// Name of macOS .app bundle embedded icon (Liquid Glass asset name).
String OS::get_bundle_icon_name() const {
	return String();
}

// OS specific path for user://
String OS::get_user_data_dir(const String &p_user_dir) const {
	return ".";
}

String OS::get_user_data_dir() const {
	String appname = get_safe_dir_name(GLOBAL_GET("application/config/name"));
	if (!appname.is_empty()) {
		bool use_custom_dir = GLOBAL_GET("application/config/use_custom_user_dir");
		if (use_custom_dir) {
			String custom_dir = get_safe_dir_name(GLOBAL_GET("application/config/custom_user_dir_name"), true);
			if (custom_dir.is_empty()) {
				custom_dir = appname;
			}
			return get_user_data_dir(custom_dir);
		} else {
			return get_user_data_dir(get_godot_dir_name().path_join("app_userdata").path_join(appname));
		}
	} else {
		return get_user_data_dir(get_godot_dir_name().path_join("app_userdata").path_join("[unnamed project]"));
	}
}

// Absolute path to res://
String OS::get_resource_dir() const {
	return ProjectSettings::get_singleton()->get_resource_path();
}

// Access system-specific dirs like Documents, Downloads, etc.
String OS::get_system_dir(SystemDir p_dir, bool p_shared_storage) const {
	return ".";
}

String OS::expand_path(const String &p_path) const {
	return p_path;
}

void OS::create_lock_file() {
	if (Engine::get_singleton()->is_recovery_mode_hint()) {
		return;
	}

	String lock_file_path = get_user_data_dir().path_join(".recovery_mode_lock");
	Ref<FileAccess> lock_file = FileAccess::open(lock_file_path, FileAccess::WRITE);
	if (lock_file.is_valid()) {
		lock_file->close();
	}
}

void OS::remove_lock_file() {
	String lock_file_path = get_user_data_dir().path_join(".recovery_mode_lock");
	DirAccess::remove_absolute(lock_file_path);
}

Error OS::shell_open(const String &p_uri) {
	return ERR_UNAVAILABLE;
}

Error OS::shell_show_in_file_manager(String p_path, bool p_open_folder) {
	p_path = p_path.trim_prefix("file://");

	if (!DirAccess::dir_exists_absolute(p_path)) {
		p_path = p_path.get_base_dir();
	}

	p_path = String("file://") + p_path;

	return shell_open(p_path);
}
// implement these with the canvas?

uint64_t OS::get_static_memory_usage() const {
	return Memory::get_mem_usage();
}

uint64_t OS::get_static_memory_peak_usage() const {
	return Memory::get_mem_max_usage();
}

Error OS::set_cwd(const String &p_cwd) {
	return ERR_CANT_OPEN;
}

String OS::get_cwd() const {
	return ".";
}

Dictionary OS::get_memory_info() const {
	Dictionary meminfo;

	meminfo["physical"] = -1;
	meminfo["free"] = -1;
	meminfo["available"] = -1;
	meminfo["stack"] = -1;

	return meminfo;
}

void OS::yield() {
}

void OS::ensure_user_data_dir() {
	String dd = get_user_data_dir();
	if (DirAccess::exists(dd)) {
		return;
	}

	Ref<DirAccess> da = DirAccess::create(DirAccess::ACCESS_FILESYSTEM);
	Error err = da->make_dir_recursive(dd);
	ERR_FAIL_COND_MSG(err != OK, vformat("Error attempting to create data dir: %s.", dd));
}

String OS::get_model_name() const {
	return "GenericDevice";
}

void OS::set_cmdline(const char *p_execpath, const List<String> &p_args, const List<String> &p_user_args) {
	_execpath = String::utf8(p_execpath);
	_cmdline = p_args;
	_user_args = p_user_args;
}

String OS::get_unique_id() const {
	return "";
}

int OS::get_processor_count() const {
	return THREADING_NAMESPACE::thread::hardware_concurrency();
}

String OS::get_processor_name() const {
	return "";
}

void OS::set_has_server_feature_callback(HasServerFeatureCallback p_callback) {
	has_server_feature_callback = p_callback;
}

bool OS::has_feature(const String &p_feature) {
	// Feature tags are always lowercase for consistency.
	if (p_feature == get_identifier()) {
		return true;
	}

	RustOsFeatures features{};
#ifdef DEBUG_ENABLED
	features.debug = true;
#endif
#ifdef TOOLS_ENABLED
	features.tools = true;
#endif
#ifdef THREADS_ENABLED
	features.threads = true;
#endif
#if defined(IOS_SIMULATOR) || defined(VISIONOS_SIMULATOR)
	features.simulator = true;
#endif
#ifdef __ARM_ARCH_7A__
	features.armv7a = true;
#endif
#ifdef __ARM_ARCH_7S__
	features.armv7s = true;
#endif
	features.movie = _writing_movie;
	features.editor_hint = _in_editor;
	features.embedded = _embedded_in_editor;
	const int32_t result = godot_os_feature(p_feature.get_data(), p_feature.length(), &features);
	if (result >= 0) {
		return result != 0;
	}

	if (_check_internal_feature_support(p_feature)) {
		return true;
	}

	if (has_server_feature_callback && has_server_feature_callback(p_feature)) {
		return true;
	}

	if (ProjectSettings::get_singleton()->has_custom_feature(p_feature)) {
		return true;
	}

	return false;
}

bool OS::is_sandboxed() const {
	return false;
}

void OS::set_restart_on_exit(bool p_restart, const List<String> &p_restart_arguments) {
	restart_on_exit = p_restart;
	restart_commandline = p_restart_arguments;
}

bool OS::is_restart_on_exit_set() const {
	return restart_on_exit;
}

List<String> OS::get_restart_on_exit_arguments() const {
	return List<String>(restart_commandline);
}

PackedStringArray OS::get_connected_midi_inputs() {
	if (MIDIDriver::get_singleton()) {
		return MIDIDriver::get_singleton()->get_connected_inputs();
	}

	PackedStringArray list;
	ERR_FAIL_V_MSG(list, vformat("MIDI input isn't supported on %s.", OS::get_singleton()->get_name()));
}

void OS::open_midi_inputs() {
	if (MIDIDriver::get_singleton()) {
		MIDIDriver::get_singleton()->open();
	} else {
		ERR_PRINT(vformat("MIDI input isn't supported on %s.", OS::get_singleton()->get_name()));
	}
}

void OS::close_midi_inputs() {
	if (MIDIDriver::get_singleton()) {
		MIDIDriver::get_singleton()->close();
	} else {
		ERR_PRINT(vformat("MIDI input isn't supported on %s.", OS::get_singleton()->get_name()));
	}
}

static uint64_t get_dynamic_frame_delay(const OS *p_os, bool p_can_draw) {
	const int idle_usec = (p_os->is_in_low_processor_usage_mode() || !p_can_draw) ? p_os->get_low_processor_usage_mode_sleep_usec() : 0;
	const Engine *engine = Engine::get_singleton();
	return godot_os_dynamic_delay(idle_usec, engine->is_editor_hint() ? 0 : engine->get_max_fps());
}

uint64_t OS::get_frame_delay(bool p_can_draw) const {
	const uint32_t frame_delay = Engine::get_singleton()->get_frame_delay();

	const uint64_t dynamic_delay = get_dynamic_frame_delay(this, p_can_draw);

	return frame_delay + dynamic_delay;
}

void OS::add_frame_delay(bool p_can_draw, bool p_wake_for_events) {
	const uint32_t frame_delay = Engine::get_singleton()->get_frame_delay();
	if (frame_delay) {
		// Add fixed frame delay to decrease CPU/GPU usage. This doesn't take
		// the actual frame time into account.
		// Due to the high fluctuation of the actual sleep duration, it's not recommended
		// to use this as a FPS limiter.
		delay_usec(frame_delay * 1000);
	}

	const uint64_t dynamic_delay = get_dynamic_frame_delay(this, p_can_draw);

	if (dynamic_delay > 0) {
		target_ticks += dynamic_delay;
		uint64_t current_ticks = get_ticks_usec();

		if (current_ticks < target_ticks) {
			delay_usec(target_ticks - current_ticks);
		}

		current_ticks = get_ticks_usec();
		target_ticks = godot_os_adjust_frame_target(target_ticks, current_ticks, dynamic_delay);
	}
}

Error OS::setup_remote_filesystem(const String &p_server_host, int p_port, const String &p_password, String &r_project_path) {
	return default_rfs.synchronize_with_server(p_server_host, p_port, p_password, r_project_path);
}

OS::PreferredTextureFormat OS::get_preferred_texture_format() const {
#if defined(__arm__) || defined(__aarch64__) || defined(_M_ARM) || defined(_M_ARM64)
	return PREFERRED_TEXTURE_FORMAT_ETC2_ASTC; // By rule, ARM hardware uses ETC texture compression.
#elif defined(__x86_64__) || defined(_M_X64) || defined(i386) || defined(__i386__) || defined(__i386) || defined(_M_IX86)
	return PREFERRED_TEXTURE_FORMAT_S3TC_BPTC; // By rule, X86 hardware prefers S3TC and derivatives.
#else
	return PREFERRED_TEXTURE_FORMAT_S3TC_BPTC; // Override in platform if needed.
#endif
}

void OS::set_use_benchmark(bool p_use_benchmark) {
	use_benchmark = p_use_benchmark;
}

bool OS::is_use_benchmark_set() {
	return use_benchmark;
}

void OS::set_benchmark_file(const String &p_benchmark_file) {
	benchmark_file = p_benchmark_file;
}

String OS::get_benchmark_file() {
	return benchmark_file;
}

void OS::benchmark_begin_measure(const String &p_context, const String &p_what) {
#ifdef TOOLS_ENABLED
	const bool added = godot_os_benchmark_mark(benchmark_marks, p_context.get_data(), p_context.length(), p_what.get_data(), p_what.length(), get_ticks_usec(), true);
	ERR_FAIL_COND_MSG(!added, vformat("Benchmark key '%s:%s' already exists.", p_context, p_what));
#endif
}
void OS::benchmark_end_measure(const String &p_context, const String &p_what) {
#ifdef TOOLS_ENABLED
	const bool found = godot_os_benchmark_mark(benchmark_marks, p_context.get_data(), p_context.length(), p_what.get_data(), p_what.length(), get_ticks_usec(), false);
	ERR_FAIL_COND_MSG(!found, vformat("Benchmark key '%s:%s' doesn't exist.", p_context, p_what));
#endif
}

void OS::benchmark_dump() {
#ifdef TOOLS_ENABLED
	if (!use_benchmark) {
		return;
	}

	if (!benchmark_file.is_empty()) {
		Ref<FileAccess> f = FileAccess::open(benchmark_file, FileAccess::WRITE);
		if (f.is_valid()) {
			Dictionary values;
			godot_os_benchmark_results(benchmark_marks, &values, [](void *p_ctx, const char32_t *p_context, size_t p_context_len, const char32_t *p_name, size_t p_name_len, double p_elapsed) {
				const String key = vformat("[%s] %s", String::utf32_unchecked(Span(p_context, p_context_len)), String::utf32_unchecked(Span(p_name, p_name_len)));
				(*static_cast<Dictionary *>(p_ctx))[key] = p_elapsed;
			});

			Ref<JSON> json;
			json.instantiate();
			f->store_string(json->stringify(values, "\t", false, true));
		}
	} else {
		HashMap<String, String> results;
		godot_os_benchmark_results(benchmark_marks, &results, [](void *p_ctx, const char32_t *p_context, size_t p_context_len, const char32_t *p_name, size_t p_name_len, double p_elapsed) {
			HashMap<String, String> &groups = *static_cast<HashMap<String, String> *>(p_ctx);
			const String context = String::utf32_unchecked(Span(p_context, p_context_len));
			if (context == "Startup" && !groups.has(context)) {
				groups.insert(context, "", true); // Show startup timings first.
			}
			groups[context] += vformat("\t\t- %s: %.3f msec.\n", String::utf32_unchecked(Span(p_name, p_name_len)), p_elapsed * 1000);
		});

		print_line("BENCHMARK:");
		for (const KeyValue<String, String> &E : results) {
			print_line(vformat("\t[%s]\n%s", E.key, E.value));
		}
	}
#endif
}

Vector<String> OS::get_debug_build_id(const String &p_path) const {
	Ref<FileAccess> file = FileAccess::open(p_path, FileAccess::READ);
	ERR_FAIL_COND_V(file.is_null(), Vector<String>());

	struct Context {
		FileAccess *file;
		Vector<String> ids;
	} context{ file.ptr(), {} };

	auto read = [](void *p_ctx, uint64_t p_pos, uint8_t *r_dst, size_t p_len) -> bool {
		FileAccess *f = static_cast<Context *>(p_ctx)->file;
		f->seek(p_pos);
		return f->get_buffer(r_dst, p_len) == p_len;
	};
	auto emit = [](void *p_ctx, uint64_t p_pos, uint32_t p_size, RustOsIdFormat p_format) {
		Context *ctx = static_cast<Context *>(p_ctx);
		ERR_FAIL_COND(p_size > (INT32_MAX - 1) / 2); // String stores two hex digits per byte.
		ctx->file->seek(p_pos);
		const PackedByteArray id = ctx->file->get_buffer(p_size);
		ERR_FAIL_COND(id.size() != p_size);
		const uint8_t *data = id.ptr();
		if (p_format == RustOsIdFormat::CODE_VIEW) {
			ctx->ids.push_back(vformat("%08x-%04x-%04x-%04x-%s-%x", decode_uint32(data), decode_uint16(data + 4), decode_uint16(data + 6), decode_uint16(data + 8), String::hex_encode_buffer(data + 10, 6), decode_uint32(data + 16)));
		} else if (p_format == RustOsIdFormat::MACH_UUID) {
			ctx->ids.push_back(vformat("%s-%s-%s-%s-%s", String::hex_encode_buffer(data, 4), String::hex_encode_buffer(data + 4, 2), String::hex_encode_buffer(data + 6, 2), String::hex_encode_buffer(data + 8, 2), String::hex_encode_buffer(data + 10, 6)));
		} else {
			ctx->ids.push_back(String::hex_encode_buffer(data, p_size));
		}
	};
	ERR_FAIL_COND_V_MSG(!godot_os_debug_ids(&context, file->get_length(), read, emit), Vector<String>(), "Unsupported executable format.");
	return context.ids;
}

OS::OS() {
#ifdef TOOLS_ENABLED
	benchmark_marks = godot_os_benchmarks_new();
#endif
	singleton = this;

	Vector<Logger *> loggers;
	loggers.push_back(memnew(StdLogger));
	_set_logger(memnew(CompositeLogger(loggers)));
}

OS::~OS() {
#ifdef TOOLS_ENABLED
	godot_os_benchmarks_free(benchmark_marks);
#endif
	memdelete(_logger);
	_logger = nullptr;
	OS::target_ticks = 0;
	singleton = nullptr;
}
