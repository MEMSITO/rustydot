/**************************************************************************/
/*  stream_peer_socket_bindings.cpp                                       */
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

#include "core/io/io_rust.h"
#include "core/io/stream_peer_socket.h"
#include "core/object/class_db.h"
#include "core/os/os.h"

// Compatibility bindings.
#include "core/io/stream_peer_socket.compat.inc"

Error StreamPeerSocket::poll() {
	if (status == STATUS_CONNECTED) {
		Error err;
		err = _sock->poll(NetSocket::POLL_TYPE_IN, 0);
		if (err == OK) {
			// FIN received
			if (_sock->get_available_bytes() == 0) {
				disconnect_from_host();
				return OK;
			}
		}
		// Also poll write
		err = _sock->poll(NetSocket::POLL_TYPE_IN_OUT, 0);
		if (err != OK && err != ERR_BUSY) {
			// Got an error
			disconnect_from_host();
			status = STATUS_ERROR;
			return err;
		}
		return OK;
	} else if (status != STATUS_CONNECTING) {
		return OK;
	}

	Error err = _sock->connect_to_host(peer_address);

	if (err == OK) {
		status = STATUS_CONNECTED;
		return OK;
	} else if (err == ERR_BUSY) {
		// Check for connect timeout
		if (OS::get_singleton()->get_ticks_msec() > timeout) {
			disconnect_from_host();
			status = STATUS_ERROR;
			return ERR_CONNECTION_ERROR;
		}
		// Still trying to connect
		return OK;
	}

	disconnect_from_host();
	status = STATUS_ERROR;
	return ERR_CONNECTION_ERROR;
}

static Error transfer_socket(NetSocket *p_socket, const uint8_t *p_src, uint8_t *p_dst, int p_length, int &r_count, bool p_block) {
	ERR_FAIL_COND_V(p_length < 0, ERR_INVALID_PARAMETER);
	struct Transfer {
		NetSocket *socket;
		const uint8_t *src;
		uint8_t *dst;
	} context{ p_socket, p_src, p_dst };

	auto transfer = [](void *p_ctx, int32_t p_offset, int32_t p_left) -> int32_t {
		Transfer &io = *static_cast<Transfer *>(p_ctx);
		int count = 0;
		const Error err = io.dst ? io.socket->recv(io.dst + p_offset, p_left, count) : io.socket->send(io.src + p_offset, p_left, count);
		return err == OK ? count : (err == ERR_BUSY ? -1 : -2);
	};
	auto wait_socket = [](void *p_ctx) {
		Transfer &io = *static_cast<Transfer *>(p_ctx);
		return io.socket->poll(io.dst ? NetSocket::POLL_TYPE_IN : NetSocket::POLL_TYPE_OUT, -1) == OK;
	};
	const int status = rd_io_transfer(&context, p_length, p_block, p_dst != nullptr, transfer, wait_socket, &r_count);
	return status == 0 ? OK : (status == 1 ? ERR_FILE_EOF : FAILED);
}

Error StreamPeerSocket::write(const uint8_t *p_data, int p_bytes, int &r_sent, bool p_block) {
	ERR_FAIL_COND_V(_sock.is_null(), ERR_UNAVAILABLE);
	ERR_FAIL_COND_V(p_bytes > 0 && !p_data, ERR_INVALID_PARAMETER);
	if (status != STATUS_CONNECTED) {
		return FAILED;
	}
	const Error err = transfer_socket(_sock.ptr(), p_data, nullptr, p_bytes, r_sent, p_block);
	if (err == FAILED) {
		disconnect_from_host();
	}
	return err;
}

Error StreamPeerSocket::read(uint8_t *p_buffer, int p_bytes, int &r_received, bool p_block) {
	ERR_FAIL_COND_V(p_bytes > 0 && !p_buffer, ERR_INVALID_PARAMETER);
	if (status != STATUS_CONNECTED) {
		return FAILED;
	}
	const Error err = transfer_socket(_sock.ptr(), nullptr, p_buffer, p_bytes, r_received, p_block);
	if (err == FAILED || err == ERR_FILE_EOF) {
		disconnect_from_host();
	}
	return err;
}

StreamPeerSocket::Status StreamPeerSocket::get_status() const {
	return status;
}

void StreamPeerSocket::disconnect_from_host() {
	if (_sock.is_valid() && _sock->is_open()) {
		_sock->close();
	}

	timeout = 0;
	status = STATUS_NONE;
	peer_address = NetSocket::Address();
}

Error StreamPeerSocket::wait(NetSocket::PollType p_type, int p_timeout) {
	ERR_FAIL_COND_V(_sock.is_null() || !_sock->is_open(), ERR_UNAVAILABLE);
	return _sock->poll(p_type, p_timeout);
}

Error StreamPeerSocket::put_data(const uint8_t *p_data, int p_bytes) {
	int total;
	return write(p_data, p_bytes, total, true);
}

Error StreamPeerSocket::put_partial_data(const uint8_t *p_data, int p_bytes, int &r_sent) {
	return write(p_data, p_bytes, r_sent, false);
}

Error StreamPeerSocket::get_data(uint8_t *p_buffer, int p_bytes) {
	int total;
	return read(p_buffer, p_bytes, total, true);
}

Error StreamPeerSocket::get_partial_data(uint8_t *p_buffer, int p_bytes, int &r_received) {
	return read(p_buffer, p_bytes, r_received, false);
}

int StreamPeerSocket::get_available_bytes() const {
	ERR_FAIL_COND_V(_sock.is_null(), -1);
	return _sock->get_available_bytes();
}

void StreamPeerSocket::_bind_methods() {
	ClassDB::bind_method(D_METHOD("poll"), &StreamPeerSocket::poll);
	ClassDB::bind_method(D_METHOD("get_status"), &StreamPeerSocket::get_status);
	ClassDB::bind_method(D_METHOD("disconnect_from_host"), &StreamPeerSocket::disconnect_from_host);

	BIND_ENUM_CONSTANT(STATUS_NONE);
	BIND_ENUM_CONSTANT(STATUS_CONNECTING);
	BIND_ENUM_CONSTANT(STATUS_CONNECTED);
	BIND_ENUM_CONSTANT(STATUS_ERROR);
}

StreamPeerSocket::StreamPeerSocket() :
		_sock(NetSocket::create()) {
}

StreamPeerSocket::~StreamPeerSocket() {
	disconnect_from_host();
}
