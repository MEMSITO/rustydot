/**************************************************************************/
/*  geometry_2d.h                                                         */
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

#include "core/math/delaunay_2d.h"
#include "core/math/math_funcs.h"
#include "core/math/triangulate.h"
#include "core/math/vector2.h"
#include "core/math/vector2i.h"
#include "core/math/vector3.h"
#include "core/math/vector3i.h"
#include "core/templates/vector.h"

#include <cstddef>
#include <cstdint>

// C ABI implemented by godot_math. Required inputs are borrowed; outputs stay caller-owned.
extern "C" {
bool godot_geometry_2d_make_atlas(const Vector2i *sizes, size_t len, Vector2i *positions, Vector2i *size);
size_t godot_geometry_2d_convex_hull(const Vector2 *points, size_t len, Vector2 *out, size_t capacity);
bool godot_geometry_2d_is_polygon_clockwise(const Vector2 *points, size_t len);
bool godot_geometry_2d_is_point_in_polygon(const Vector2 *point, const Vector2 *points, size_t len);
bool godot_geometry_2d_is_segment_intersecting_polygon(const Vector2 *from, const Vector2 *to, const Vector2 *points, size_t len);
void godot_geometry_2d_bresenham_line(const Vector2i *from, const Vector2i *to, Vector2i *out, size_t len);
void godot_geometry_2d_get_closest_point_to_segment(const Vector2 *p_point, const Vector2 *p_segment_a, const Vector2 *p_segment_b, Vector2 *out);
void godot_geometry_2d_get_closest_point_to_segment_uncapped(const Vector2 *p_point, const Vector2 *p_segment_a, const Vector2 *p_segment_b, Vector2 *out);
bool godot_geometry_2d_is_point_in_triangle(const Vector2 *p_point, const Vector2 *p_a, const Vector2 *p_b, const Vector2 *p_c);
bool godot_geometry_2d_line_intersects_line(const Vector2 *p_from_a, const Vector2 *p_dir_a, const Vector2 *p_from_b, const Vector2 *p_dir_b, Vector2 *r_result);
bool godot_geometry_2d_segment_intersects_segment(const Vector2 *p_from_a, const Vector2 *p_to_a, const Vector2 *p_from_b, const Vector2 *p_to_b, Vector2 *r_result);
real_t godot_geometry_2d_segment_intersects_circle(const Vector2 *p_from, const Vector2 *p_to, const Vector2 *p_circle_pos, real_t p_circle_radius);
real_t godot_geometry_2d_get_closest_points_between_segments(const Vector2 *p_p1, const Vector2 *p_q1, const Vector2 *p_p2, const Vector2 *p_q2, Vector2 *p_c1, Vector2 *p_c2);
}

class Geometry2D {
public:
	static real_t get_closest_points_between_segments(const Vector2 &p_p1, const Vector2 &p_q1, const Vector2 &p_p2, const Vector2 &p_q2, Vector2 &p_c1, Vector2 &p_c2) {
		return godot_geometry_2d_get_closest_points_between_segments(&p_p1, &p_q1, &p_p2, &p_q2, &p_c1, &p_c2);
	}

#ifndef DISABLE_DEPRECATED
	static Vector2 get_closest_point_to_segment(const Vector2 &p_point, const Vector2 *p_segment) {
		return get_closest_point_to_segment(p_point, p_segment[0], p_segment[1]);
	}
#endif // DISABLE_DEPRECATED

	static Vector2 get_closest_point_to_segment(const Vector2 &p_point, const Vector2 &p_segment_a, const Vector2 &p_segment_b) {
		Vector2 out;
		godot_geometry_2d_get_closest_point_to_segment(&p_point, &p_segment_a, &p_segment_b, &out);
		return out;
	}

#ifndef DISABLE_DEPRECATED
	static real_t get_distance_to_segment(const Vector2 &p_point, const Vector2 *p_segment) {
		return get_distance_to_segment(p_point, p_segment[0], p_segment[1]);
	}
#endif // DISABLE_DEPRECATED

	static real_t get_distance_to_segment(const Vector2 &p_point, const Vector2 &p_segment_a, const Vector2 &p_segment_b) {
		return p_point.distance_to(get_closest_point_to_segment(p_point, p_segment_a, p_segment_b));
	}

	static bool is_point_in_triangle(const Vector2 &p_point, const Vector2 &p_a, const Vector2 &p_b, const Vector2 &p_c) {
		return godot_geometry_2d_is_point_in_triangle(&p_point, &p_a, &p_b, &p_c);
	}

#ifndef DISABLE_DEPRECATED
	static Vector2 get_closest_point_to_segment_uncapped(const Vector2 &p_point, const Vector2 *p_segment) {
		return get_closest_point_to_segment_uncapped(p_point, p_segment[0], p_segment[1]);
	}
#endif // DISABLE_DEPRECATED

	static Vector2 get_closest_point_to_segment_uncapped(const Vector2 &p_point, const Vector2 &p_segment_a, const Vector2 &p_segment_b) {
		Vector2 out;
		godot_geometry_2d_get_closest_point_to_segment_uncapped(&p_point, &p_segment_a, &p_segment_b, &out);
		return out;
	}

	GODOT_MSVC_WARNING_PUSH_AND_IGNORE(4723) // Potential divide by 0. False positive (see: GH-44274).

	static bool line_intersects_line(const Vector2 &p_from_a, const Vector2 &p_dir_a, const Vector2 &p_from_b, const Vector2 &p_dir_b, Vector2 &r_result) {
		return godot_geometry_2d_line_intersects_line(&p_from_a, &p_dir_a, &p_from_b, &p_dir_b, &r_result);
	}

	GODOT_MSVC_WARNING_POP

	static bool segment_intersects_segment(const Vector2 &p_from_a, const Vector2 &p_to_a, const Vector2 &p_from_b, const Vector2 &p_to_b, Vector2 *r_result) {
		return godot_geometry_2d_segment_intersects_segment(&p_from_a, &p_to_a, &p_from_b, &p_to_b, r_result);
	}

	static inline bool is_point_in_circle(const Vector2 &p_point, const Vector2 &p_circle_pos, real_t p_circle_radius) {
		return p_point.distance_squared_to(p_circle_pos) <= p_circle_radius * p_circle_radius;
	}

	static real_t segment_intersects_circle(const Vector2 &p_from, const Vector2 &p_to, const Vector2 &p_circle_pos, real_t p_circle_radius) {
		return godot_geometry_2d_segment_intersects_circle(&p_from, &p_to, &p_circle_pos, p_circle_radius);
	}

	static bool segment_intersects_rect(const Vector2 &p_from, const Vector2 &p_to, const Rect2 &p_rect) {
		if (p_rect.has_point(p_from) || p_rect.has_point(p_to)) {
			return true;
		}

		const Vector2 rect_points[4] = {
			p_rect.position,
			p_rect.position + Vector2(p_rect.size.x, 0),
			p_rect.position + p_rect.size,
			p_rect.position + Vector2(0, p_rect.size.y)
		};

		// Check if any of the rect's edges intersect the segment.
		for (int i = 0; i < 4; i++) {
			if (segment_intersects_segment(p_from, p_to, rect_points[i], rect_points[(i + 1) % 4], nullptr)) {
				return true;
			}
		}

		return false;
	}

	enum PolyBooleanOperation {
		OPERATION_UNION,
		OPERATION_DIFFERENCE,
		OPERATION_INTERSECTION,
		OPERATION_XOR
	};
	enum PolyJoinType {
		JOIN_SQUARE,
		JOIN_ROUND,
		JOIN_MITER
	};
	enum PolyEndType {
		END_POLYGON,
		END_JOINED,
		END_BUTT,
		END_SQUARE,
		END_ROUND
	};

	static Vector<Vector<Point2>> merge_polygons(const Vector<Point2> &p_polygon_a, const Vector<Point2> &p_polygon_b) {
		return _polypaths_do_operation(OPERATION_UNION, p_polygon_a, p_polygon_b);
	}

	static Vector<Vector<Point2>> clip_polygons(const Vector<Point2> &p_polygon_a, const Vector<Point2> &p_polygon_b) {
		return _polypaths_do_operation(OPERATION_DIFFERENCE, p_polygon_a, p_polygon_b);
	}

	static Vector<Vector<Point2>> intersect_polygons(const Vector<Point2> &p_polygon_a, const Vector<Point2> &p_polygon_b) {
		return _polypaths_do_operation(OPERATION_INTERSECTION, p_polygon_a, p_polygon_b);
	}

	static Vector<Vector<Point2>> exclude_polygons(const Vector<Point2> &p_polygon_a, const Vector<Point2> &p_polygon_b) {
		return _polypaths_do_operation(OPERATION_XOR, p_polygon_a, p_polygon_b);
	}

	static Vector<Vector<Point2>> clip_polyline_with_polygon(const Vector<Vector2> &p_polyline, const Vector<Vector2> &p_polygon) {
		return _polypaths_do_operation(OPERATION_DIFFERENCE, p_polyline, p_polygon, true);
	}

	static Vector<Vector<Point2>> intersect_polyline_with_polygon(const Vector<Vector2> &p_polyline, const Vector<Vector2> &p_polygon) {
		return _polypaths_do_operation(OPERATION_INTERSECTION, p_polyline, p_polygon, true);
	}

	static Vector<Vector<Point2>> offset_polygon(const Vector<Vector2> &p_polygon, real_t p_delta, PolyJoinType p_join_type) {
		return _polypath_offset(p_polygon, p_delta, p_join_type, END_POLYGON);
	}

	static Vector<Vector<Point2>> offset_polyline(const Vector<Vector2> &p_polygon, real_t p_delta, PolyJoinType p_join_type, PolyEndType p_end_type) {
		ERR_FAIL_COND_V_MSG(p_end_type == END_POLYGON, Vector<Vector<Point2>>(), "Attempt to offset a polyline like a polygon (use offset_polygon instead).");

		return _polypath_offset(p_polygon, p_delta, p_join_type, p_end_type);
	}

	static Vector<int> triangulate_delaunay(const Vector<Vector2> &p_points) {
		Vector<Delaunay2D::Triangle> tr = Delaunay2D::triangulate(p_points);
		Vector<int> triangles;

		triangles.resize(3 * tr.size());
		int *ptr = triangles.ptrw();
		for (int i = 0; i < tr.size(); i++) {
			*ptr++ = tr[i].points[0];
			*ptr++ = tr[i].points[1];
			*ptr++ = tr[i].points[2];
		}
		return triangles;
	}

	static Vector<int> triangulate_polygon(const Vector<Vector2> &p_polygon) {
		Vector<int> triangles;
		if (!Triangulate::triangulate(p_polygon, triangles)) {
			return Vector<int>(); //fail
		}
		return triangles;
	}

	// Assumes cartesian coordinate system with +x to the right, +y up.
	// If using screen coordinates (+x to the right, +y down) the result will need to be flipped.
	static bool is_polygon_clockwise(const Vector<Vector2> &p_polygon) {
		return godot_geometry_2d_is_polygon_clockwise(p_polygon.ptr(), p_polygon.size());
	}

	// Alternate implementation that should be faster.
	static bool is_point_in_polygon(const Vector2 &p_point, const Vector<Vector2> &p_polygon) {
		return godot_geometry_2d_is_point_in_polygon(&p_point, p_polygon.ptr(), p_polygon.size());
	}

	static bool is_segment_intersecting_polygon(const Vector2 &p_from, const Vector2 &p_to, const Vector<Vector2> &p_polygon) {
		return godot_geometry_2d_is_segment_intersecting_polygon(&p_from, &p_to, p_polygon.ptr(), p_polygon.size());
	}

	static real_t vec2_cross(const Point2 &p_o, const Point2 &p_a, const Point2 &p_b) {
		return (real_t)(p_a.x - p_o.x) * (p_b.y - p_o.y) - (real_t)(p_a.y - p_o.y) * (p_b.x - p_o.x);
	}

	// Returns a list of points on the convex hull in counter-clockwise order.
	// Note: the last point in the returned list is the same as the first one.
	static Vector<Point2> convex_hull(Vector<Point2> p_points) {
		const int64_t n = p_points.size();
		Vector<Point2> hull;
		if (n == 0) {
			return hull;
		}
		ERR_FAIL_COND_V(n > INT32_MAX / 2, hull);
		p_points.sort(); // Keep Godot's lexicographic ordering.
		if (hull.resize(2 * n) != OK) {
			return Vector<Point2>();
		}
		const size_t count = godot_geometry_2d_convex_hull(p_points.ptr(), n, hull.ptrw(), 2 * n);
		hull.resize(count);
		return hull;
	}

	static Vector<Point2i> bresenham_line(const Point2i &p_from, const Point2i &p_to) {
		const int64_t dx = int64_t(p_to.x) - p_from.x;
		const int64_t dy = int64_t(p_to.y) - p_from.y;
		const int64_t count = MAX(dx < 0 ? -dx : dx, dy < 0 ? -dy : dy) + 1;
		Vector<Point2i> points;
		ERR_FAIL_COND_V(count > INT32_MAX, points);
		if (points.resize(count) != OK) {
			return Vector<Point2i>();
		}
		godot_geometry_2d_bresenham_line(&p_from, &p_to, points.ptrw(), count);
		return points;
	}

	static void merge_many_polygons(const Vector<Vector<Point2>> &p_polygons, Vector<Vector<Vector2>> &r_out_polygons, Vector<Vector<Vector2>> &r_out_holes);
	static Vector<Vector<Vector2>> decompose_many_polygons_in_convex(const Vector<Vector<Point2>> &p_polygons, const Vector<Vector<Point2>> &p_holes);

	static Vector<Vector<Vector2>> decompose_polygon_in_convex(const Vector<Point2> &p_polygon);

	static void make_atlas(const Vector<Size2i> &p_rects, Vector<Point2i> &r_result, Size2i &r_size);
	static Vector<Vector3i> partial_pack_rects(const Vector<Vector2i> &p_sizes, const Size2i &p_atlas_size);

private:
	static Vector<Vector<Point2>> _polypaths_do_operation(PolyBooleanOperation p_op, const Vector<Point2> &p_polypath_a, const Vector<Point2> &p_polypath_b, bool p_is_a_open = false);
	static Vector<Vector<Point2>> _polypath_offset(const Vector<Point2> &p_polypath, real_t p_delta, PolyJoinType p_join_type, PolyEndType p_end_type);
};
