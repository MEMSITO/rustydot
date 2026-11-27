#include "core/math/aabb.h"

#include "core/string/ustring.h"
#include "core/variant/variant.h"

Variant AABB::intersects_segment_bind(const Vector3 &p_from, const Vector3 &p_to) const {
	Vector3 inters;
	if (intersects_segment(p_from, p_to, &inters)) {
		return inters;
	}
	return Variant();
}

Variant AABB::intersects_ray_bind(const Vector3 &p_from, const Vector3 &p_dir) const {
	Vector3 inters;
	bool inside = false;

	if (find_intersects_ray(p_from, p_dir, inside, &inters)) {
		if (inside) {
			return p_from;
		}
		return inters;
	}
	return Variant();
}

AABB::operator String() const {
	return "[P: " + String(position) + ", S: " + String(size) + "]";
}