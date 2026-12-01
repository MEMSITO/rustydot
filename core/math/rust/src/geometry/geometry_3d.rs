//**************************************************************************
//  geometry_3d.rs
//**************************************************************************
//                         This file is part of:
//                             RUSTYDOT ENGINE
//                        https://godotengine.org
//**************************************************************************
// Copyright (c) 2026-present Rustydot Engine contributors
//                                          (see RUSTYDOT_AUTHORS.md)
// Copyright (c) 2014-present Godot Engine contributors (see AUTHORS.md).
// Copyright (c) 2007-2014 Juan Linietsky, Ariel Manzur.
//
// Permission is hereby granted, free of charge, to any person obtaining
// a copy of this software and associated documentation files (the
// "Software"), to deal in the Software without restriction, including
// without limitation the rights to use, copy, modify, merge, publish,
// distribute, sublicense, and/or sell copies of the Software, and to
// permit persons to whom the Software is furnished to do so, subject to
// the following conditions:
//
// The above copyright notice and this permission notice shall be
// included in all copies or substantial portions of the Software.
//
// THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND,
// EXPRESS OR IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF
// MERCHANTABILITY, FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT.
// IN NO EVENT SHALL THE AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY
// CLAIM, DAMAGES OR OTHER LIABILITY, WHETHER IN AN ACTION OF CONTRACT,
// TORT OR OTHERWISE, ARISING FROM, OUT OF OR IN CONNECTION WITH THE
// SOFTWARE OR THE USE OR OTHER DEALINGS IN THE SOFTWARE.
//**************************************************************************

use crate::math_defs::{Real, CMP_EPSILON};
use crate::vector3::Vector3;
use crate::plane::Plane;


pub fn triangle_intersection(from: Vector3, dir: Vector3, v0: Vector3, v1: Vector3, v2: Vector3, segment: bool) -> Option<Vector3> {
    let e1=v1-v0; let e2=v2-v0; let h=dir.cross(e2); let a=e1.dot(h);
    if a.abs()<CMP_EPSILON { return None; }
    let f=1.0/a; let s=from-v0; let u=f*s.dot(h);
    if u<0.0 || u>1.0 { return None; }
    let q=s.cross(e1); let v=f*dir.dot(q);
    if v<0.0 || u+v>1.0 { return None; }
    let t=f*e2.dot(q);
    let threshold = if segment { CMP_EPSILON } else { 0.00001_f32 as Real };
    if t > threshold {
        if !segment || t<=1.0 { return Some(from+dir*t); }
    } None
}


const BIG_VAL:f32=1e20;
fn edt(f:&mut [f32],start:usize,stride:usize,n:usize) {
    let mut d=vec![0.0_f32;n];let mut v=vec![0_usize;n];let mut z=vec![0.0_f32;n+1];
    let mut k=0;z[0]=-BIG_VAL;z[1]=BIG_VAL;
    let sq=|a:usize| (a as f32)*(a as f32);
    for q in 1..n {
        let intersection=|j:usize| ((f[start+q*stride]+sq(q))-(f[start+j*stride]+sq(j)))/(2.0*q as f32-2.0*j as f32);
        let mut s=intersection(v[k]);while k>0 && s<=z[k] {k-=1;s=intersection(v[k]);}
        k+=1;v[k]=q;z[k]=s;z[k+1]=BIG_VAL;
    }
    k=0;for q in 0..n {while z[k+1]<q as f32 {k+=1;}let dx=q as f32-v[k] as f32;d[q]=dx*dx+f[start+v[k]*stride];}
    for i in 0..n {f[start+i*stride]=d[i];}
}


pub fn clip_polygon(points:&[Vector3],plane:&Plane,epsilon:Real)->Vec<Vector3> {
    if points.is_empty(){return Vec::new();}
    let mut inside=0;let mut outside=0;
    let locations:Vec<i8>=points.iter().map(|&p|{let dist=plane.distance_to(p);if dist< -epsilon{inside+=1;1}else if dist>epsilon{outside+=1;-1}else{0}}).collect();
    if outside==0{return points.to_vec();}if inside==0{return Vec::new();}
    let intersect=|v1:Vector3,v2:Vector3|{let segment=v1-v2;let den=plane.normal.dot(segment);let dist=-(plane.distance_to(v1)/den);v1+segment*dist};
    let mut previous=points.len()-1;let mut clipped=Vec::new();
    for i in 0..points.len(){let loc=locations[i];if loc==-1 {if locations[previous]==1{clipped.push(intersect(points[previous],points[i]));}}
        else {if loc==1 && locations[previous]==-1{clipped.push(intersect(points[i],points[previous]));}clipped.push(points[i]);}previous=i;
    }clipped
}


#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn ray_and_segment_triangle() {
        let a=Vector3::new(0.0,0.0,0.0);let b=Vector3::new(2.0,0.0,0.0);let c=Vector3::new(0.0,2.0,0.0);
        let from=Vector3::new(0.5,0.5,2.0);let dir=Vector3::new(0.0,0.0,-1.0);
        assert_eq!(triangle_intersection(from,dir,a,b,c,false),Some(Vector3::new(0.5,0.5,0.0)));
        assert_eq!(triangle_intersection(from,dir,a,b,c,true),None);
        assert_eq!(triangle_intersection(from,-dir,a,b,c,false),None);
    }
    #[test]
    fn edf_and_sdf() {
        let voxels=[false,true,false];let mut d=[0_u32;3];
        unsafe {godot_geometry_3d_generate_edf(voxels.as_ptr(),3,3,1,1,false,d.as_mut_ptr());}
        assert_eq!(d,[1,0,1]);let mut sdf=[0_i8;3];let other=[0_u32,1,0];
        unsafe {godot_geometry_3d_generate_sdf8(d.as_ptr(),other.as_ptr(),3,sdf.as_mut_ptr());}
        assert_eq!(sdf,[1,-1,1]);
    }
    #[test]
    fn clip_polygon_halfspace() {
        let p=[Vector3::new(-1.0,0.0,0.0),Vector3::new(1.0,0.0,0.0),Vector3::new(-1.0,2.0,0.0)];
        let plane=Plane::from_normal_d(Vector3::new(1.0,0.0,0.0),0.0);
        let clipped=clip_polygon(&p,&plane,CMP_EPSILON);
        assert_eq!(clipped.len(),4);assert!(clipped.iter().all(|v| v.x<=CMP_EPSILON));
    }
}

pub fn get_closest_point_to_segment(point: Vector3, a: Vector3, b: Vector3) -> Vector3 {

    let p = point - a; let n = b - a; let l2 = n.length_squared();
    if l2 < 1e-20_f32 as Real { a } else {
        let d = n.dot(p) / l2;
        if d <= 0.0 { a } else if d >= 1.0 { b } else { a + n * d }
    }
}


pub fn get_closest_point_to_segment_uncapped(point: Vector3, a: Vector3, b: Vector3) -> Vector3 {

    let p = point - a; let n = b - a; let l2 = n.length_squared();
    if l2 < 1e-20_f32 as Real { a } else {
        let d = n.dot(p) / l2;
        a + n * d
    }
}


#[path = "../ffi/geometry_3d.rs"]
pub mod ffi;
pub use self::ffi::*;

// Convex meshes, primitive planes and voxel wrapping. Preserve the original
// face order, strict comparisons, and f32-suffixed tolerances.
use crate::aabb::Aabb;
use crate::face3::Face3;
use std::collections::HashMap;

#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MeshEdge {
    pub vertex_a: i32,
    pub vertex_b: i32,
    pub face_a: i32,
    pub face_b: i32,
}

#[derive(Clone, Debug)]
pub struct MeshFace {
    pub plane: Plane,
    pub indices: Vec<i32>,
}

#[derive(Default, Debug)]
pub struct MeshData {
    pub vertices: Vec<Vector3>,
    pub faces: Vec<MeshFace>,
    pub edges: Vec<MeshEdge>,
}

/// Construct clipped plane polygons in the same order as the C++ algorithm.
pub fn build_convex_mesh(planes: &[Plane]) -> MeshData {
    let mut mesh = MeshData::default();
    let size = 1024.0;
    for (i, &p) in planes.iter().enumerate() {
        let mut reference = Vector3::new(0.0, 1.0, 0.0);
        if p.normal.dot(reference).abs() > 0.95_f32 as Real { reference = Vector3::new(0.0, 0.0, 1.0); }
        let right = p.normal.cross(reference).normalized();
        let up = p.normal.cross(right).normalized();
        let center = p.get_center();
        let mut vertices = vec![center - up * size + right * size, center - up * size - right * size,
            center + up * size - right * size, center + up * size + right * size];
        for (j, clip) in planes.iter().enumerate() {
            if i == j || clip.normal.dot(p.normal) > 0.95_f32 as Real { continue; }
            if vertices.len() < 3 { break; }
            let mut next = Vec::new();
            for k in 0..vertices.len() {
                let a = vertices[k];
                let b = vertices[(k + 1) % vertices.len()];
                let d0 = clip.distance_to(a);
                let d1 = clip.distance_to(b);
                if d0 <= 0.0 { next.push(a); }
                if d0 * d1 < 0.0 {
                    let rel = b - a;
                    let den = clip.normal.dot(rel);
                    if den.abs() < CMP_EPSILON { continue; }
                    let dist = -(clip.normal.dot(a) - clip.d) / den;
                    next.push(a + rel * dist);
                }
            }
            vertices = next;
        }
        if vertices.len() < 3 { continue; }
        let mut indices = Vec::with_capacity(vertices.len());
        for vertex in vertices {
            let idx = match mesh.vertices.iter().position(|&v| (v - vertex).length() < 0.001_f32 as Real) {
                Some(idx) => idx,
                None => { let idx = mesh.vertices.len(); mesh.vertices.push(vertex); idx }
            };
            indices.push(idx as i32);
        }
        for j in 0..indices.len() {
            let (a, b) = (indices[j], indices[(j + 1) % indices.len()]);
            if let Some(edge) = mesh.edges.iter_mut().find(|e| (e.vertex_a == a && e.vertex_b == b) || (e.vertex_a == b && e.vertex_b == a)) {
                // The original uses the local edge index, not the plane index.
                // Do not change that observable behavior during migration.
                edge.face_b = j as i32;
            } else {
                mesh.edges.push(MeshEdge { vertex_a: a, vertex_b: b, face_a: j as i32, face_b: -1 });
            }
        }
        mesh.faces.push(MeshFace { plane: p, indices });
    }
    mesh
}

pub fn compute_convex_mesh_points(planes: &[Plane]) -> Vec<Vector3> {
    let mut points = Vec::new();
    for i in (0..planes.len()).rev() {
        for j in (0..i).rev() {
            for k in (0..j).rev() {
                let mut point = Vector3::ZERO;
                if planes[i].intersect_3(&planes[j], &planes[k], Some(&mut point)) &&
                    !planes.iter().enumerate().any(|(n, p)| n != i && n != j && n != k && p.distance_to(point) > CMP_EPSILON) {
                    points.push(point);
                }
            }
        }
    }
    points
}

pub fn build_box_planes(extents: Vector3) -> Vec<Plane> {
    vec![Plane::new(1.0, 0.0, 0.0, extents.x), Plane::new(-1.0, 0.0, 0.0, extents.x),
        Plane::new(0.0, 1.0, 0.0, extents.y), Plane::new(0.0, -1.0, 0.0, extents.y),
        Plane::new(0.0, 0.0, 1.0, extents.z), Plane::new(0.0, 0.0, -1.0, extents.z)]
}

fn axis_vector(axis: usize) -> Vector3 {
    let mut v = Vector3::ZERO;
    v.set(axis, 1.0);
    v
}
fn radial_normal(axis: usize, side: i32, step: f64) -> Vector3 {
    let mut n = Vector3::ZERO;
    n.set((axis + 1) % 3, (side as f64 * step).cos() as Real);
    n.set((axis + 2) % 3, (side as f64 * step).sin() as Real);
    n
}
fn component_mul(a: Vector3, b: Vector3) -> Vector3 { Vector3::new(a.x*b.x, a.y*b.y, a.z*b.z) }

pub fn build_cylinder_planes(radius: Real, height: Real, sides: i32, axis: usize) -> Vec<Plane> {
    if axis >= 3 { return Vec::new(); }
    let mut planes = Vec::new();
    let step = core::f64::consts::TAU / sides as f64;
    for i in 0..sides { planes.push(Plane::from_normal_d(radial_normal(axis, i, step), radius)); }
    let axis = axis_vector(axis);
    planes.push(Plane::from_normal_d(axis, height * 0.5));
    planes.push(Plane::from_normal_d(-axis, height * 0.5));
    planes
}

fn build_rounded_planes(radius: Real, height: Option<Real>, sides: i32, lats: i32, axis: usize) -> Vec<Plane> {
    if axis >= 3 { return Vec::new(); }
    let mut planes = Vec::new();
    let axial = axis_vector(axis);
    let mut neg = Vector3::new(1.0, 1.0, 1.0);
    neg.set(axis, -1.0);
    let step = core::f64::consts::TAU / sides as f64;
    for i in 0..sides {
        let normal = radial_normal(axis, i, step);
        planes.push(Plane::from_normal_d(normal, radius));
        for j in 1..=lats {
            let n = normal.lerp(axial, j as Real / lats as Real).normalized();
            let reflected = component_mul(n, neg);
            if let Some(h) = height {
                let position = axial * h * 0.5 + n * radius;
                planes.push(Plane::from_normal_point(n, position));
                planes.push(Plane::from_normal_point(reflected, component_mul(position, neg)));
            } else {
                planes.push(Plane::from_normal_d(n, radius));
                planes.push(Plane::from_normal_d(reflected, radius));
            }
        }
    }
    planes
}
pub fn build_sphere_planes(radius: Real, lats: i32, lons: i32, axis: usize) -> Vec<Plane> {
    build_rounded_planes(radius, None, lons, lats, axis)
}
pub fn build_capsule_planes(radius: Real, height: Real, sides: i32, lats: i32, axis: usize) -> Vec<Plane> {
    build_rounded_planes(radius, Some(height), sides, lats, axis)
}

/// First-encounter vertex remap. All face indices precede the edge indices,
/// matching MeshData::optimize_vertices. Validate before mutating anything.
pub fn remap_mesh_indices(indices: &mut [i32], edges: &mut [MeshEdge], vertex_count: usize) -> Option<Vec<i32>> {
    let valid = |v: i32| v >= 0 && (v as usize) < vertex_count;
    if indices.iter().any(|&v| !valid(v)) || edges.iter().any(|e| !valid(e.vertex_a) || !valid(e.vertex_b)) { return None; }
    let mut lookup = HashMap::new();
    let mut order = Vec::new();
    let mut remap = |v: &mut i32| {
        let old = *v;
        *v = *lookup.entry(old).or_insert_with(|| { let id = order.len() as i32; order.push(old); id });
    };
    for v in indices { remap(v); }
    for e in edges { remap(&mut e.vertex_a); remap(&mut e.vertex_b); }
    Some(order)
}

#[derive(Clone, Copy)]
struct Grid {
    dims: [usize; 3],
    voxel: Vector3,
}
impl Grid {
    fn index(self, p: [usize; 3]) -> usize { (p[0] * self.dims[1] + p[1]) * self.dims[2] + p[2] }
    fn coord(p: [usize; 3]) -> Vector3 { Vector3::new(p[0] as Real, p[1] as Real, p[2] as Real) }
    fn neighbor(self, mut p: [usize; 3], axis: usize, positive: bool) -> Option<[usize; 3]> {
        if positive {
            if p[axis] + 1 >= self.dims[axis] { return None; }
            p[axis] += 1;
        } else {
            if p[axis] == 0 { return None; }
            p[axis] -= 1;
        }
        Some(p)
    }
    fn plot(self, cells: &mut [u8], pos: [usize;3], size: [usize;3], face: Face3) {
        let aabb = Aabb::new(component_mul(Self::coord(pos), self.voxel), component_mul(Self::coord(size), self.voxel));
        if !face.intersects_aabb(&aabb) { return; }
        if size == [1,1,1] { cells[self.index(pos)] = 1; return; }
        let split = |i: usize, axis: usize| {
            if size[axis] == 1 { (pos[axis], 1) }
            else if i == 0 { (pos[axis], size[axis] / 2) }
            else { (pos[axis] + size[axis] / 2, size[axis] - size[axis] / 2) }
        };
        for i in 0..(if size[0] > 1 {2} else {1}) {
            let (x,sx) = split(i,0);
            for j in 0..(if size[1] > 1 {2} else {1}) {
                let (y,sy) = split(j,1);
                for k in 0..(if size[2] > 1 {2} else {1}) {
                    let (z,sz) = split(k,2);
                    self.plot(cells,[x,y,z],[sx,sy,sz],face);
                }
            }
        }
    }
}

/// Voxel wrapping: rasterize faces, flood-fill exterior and emit separating
/// faces. The original 20-cell limit and output traversal order are preserved.
pub fn wrap_geometry(faces: &[Face3]) -> (Vec<Face3>, Real) {
    let mut bounds = Aabb::default();
    for (i, &face) in faces.iter().enumerate() {
        if i == 0 { bounds = face.get_aabb(); } else { bounds.merge_with(&face.get_aabb()); }
    }
    bounds.grow_by(0.01_f32 as Real);
    if !bounds.size.is_finite() || !bounds.position.is_finite() { return (Vec::new(), 0.0); }
    let dims = [bounds.size.x, bounds.size.y, bounds.size.z].map(|s| if s < 20.0 { (s as usize + 1).clamp(1,20) } else {20});
    let voxel = Vector3::new(bounds.size.x / dims[0] as Real, bounds.size.y / dims[1] as Real, bounds.size.z / dims[2] as Real);
    let grid = Grid { dims, voxel };
    let mut cells = vec![0_u8; dims[0]*dims[1]*dims[2]];
    for &face in faces {
        let local = Face3 { vertex: face.vertex.map(|v| v - bounds.position) };
        grid.plot(&mut cells,[0,0,0],dims,local);
    }
    // The original stores a DFS back-pointer and step in each byte. A stack
    // produces the same exterior set, and only that set is read by face emission.
    let mut stack = Vec::new();
    for x in 0..dims[0] { for y in 0..dims[1] { for z in 0..dims[2] {
        let p = [x,y,z];
        if (0..3).any(|a| p[a] == 0 || p[a]+1 == dims[a]) && cells[grid.index(p)] == 0 {
            cells[grid.index(p)] = 2;
            stack.push(p);
        }
    } } }
    while let Some(p) = stack.pop() {
        for axis in 0..3 { for positive in [false,true] {
            if let Some(q) = grid.neighbor(p,axis,positive) {
                let id = grid.index(q);
                if cells[id] == 0 { cells[id] = 2; stack.push(q); }
            }
        } }
    }
    let indices = [[7,6,4,5],[7,3,2,6],[7,5,1,3],[0,2,3,1],[0,1,5,4],[0,4,6,2]];
    let mut out = Vec::new();
    for x in 0..dims[0] { for y in 0..dims[1] { for z in 0..dims[2] {
        let p = [x,y,z];
        if cells[grid.index(p)] == 2 { continue; }
        for (i, face) in indices.iter().enumerate() {
            let exterior = grid.neighbor(p,i%3,i<3).map_or(true, |q| cells[grid.index(q)] == 2);
            if !exterior { continue; }
            let v = face.map(|idx| {
                let offset = Vector3::new(((idx & 4)>>2) as Real, ((idx & 2)>>1) as Real, (idx & 1) as Real);
                component_mul(offset + Grid::coord(p), voxel) + bounds.position
            });
            out.push(Face3::new(v[0],v[1],v[2]));
            out.push(Face3::new(v[2],v[3],v[0]));
        }
    } } }
    (out, voxel.length())
}

#[cfg(test)]
mod migration_tests {
    use super::*;
    #[test]
    fn cube_mesh_and_intersections() {
        let planes = build_box_planes(Vector3::new(1.0,1.0,1.0));
        let mesh = build_convex_mesh(&planes);
        assert_eq!((mesh.vertices.len(),mesh.edges.len(),mesh.faces.len()),(8,12,6));
        assert!(mesh.faces.iter().all(|f| f.indices.len() == 4));
        assert_eq!(compute_convex_mesh_points(&planes).len(),8);
    }
    #[test]
    fn plane_counts_and_orientation() {
        let planes = build_cylinder_planes(2.0,4.0,4,1);
        assert_eq!(planes.len(),6);
        assert_eq!(planes[4],Plane::new(0.0,1.0,0.0,2.0));
        assert_eq!(build_sphere_planes(2.0,3,8,2).len(),56);
        assert_eq!(build_capsule_planes(2.0,4.0,8,3,2).len(),56);
    }
    #[test]
    fn remap_order() {
        let mut ids = [3,1,3,0];
        let mut edges = [MeshEdge{vertex_a:2,vertex_b:1,face_a:5,face_b:-1}];
        assert_eq!(remap_mesh_indices(&mut ids,&mut edges,4),Some(vec![3,1,0,2]));
        assert_eq!(ids,[0,1,0,2]);
        assert_eq!(edges[0].vertex_a,3);
        assert_eq!(edges[0].face_a,5);
    }
    #[test]
    fn wrap_empty_and_triangle() {
        assert!(wrap_geometry(&[]).0.is_empty());
        let tri=Face3::new(Vector3::ZERO,Vector3::new(1.0,0.0,0.0),Vector3::new(0.0,1.0,0.0));
        let (faces,error)=wrap_geometry(&[tri]);
        assert!(!faces.is_empty());
        assert!(error>0.0);
        assert!(faces.iter().flat_map(|f|f.vertex).all(|p|p.is_finite()));
    }
}
