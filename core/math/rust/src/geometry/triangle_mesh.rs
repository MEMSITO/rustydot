//**************************************************************************
//  triangle_mesh.rs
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

// Ported computational kernels for Rustydot. FFI pointers are borrowed for the
// duration of each synchronous call; C++ retains ownership of engine objects.

use crate::math_defs::Real;
use crate::vector3::Vector3;
use core::ffi::c_void;

#[derive(Clone,Copy,Debug)]
pub enum Visit {Skip, Branch(i32,i32), Hit(i32,Vector3), Fail}

/// Depth-first preorder, left before right, exactly as the original stack machine.
fn walk(root:i32,count:i32,mut visit:impl FnMut(i32)->Visit,mut accept:impl FnMut(i32,Vector3))->bool{
    if root<0 || root>=count {return false;}
    let mut stack=vec![root];
    while let Some(node)=stack.pop(){
        if node<0 || node>=count {return false;}
        match visit(node){Visit::Skip=>{},Visit::Fail=>return false,Visit::Hit(face,point)=>accept(face,point),Visit::Branch(left,right)=>{stack.push(right);stack.push(left);}}
    }
    true
}
pub fn trace(root:i32,count:i32,direction:Vector3,mut limit:Real,visit:impl FnMut(i32)->Visit,mut accept:impl FnMut(i32,Vector3))->bool{
    let mut hit=false;
    let ok=walk(root,count,visit,|face,point|{let d=direction.dot(point);if d<limit{limit=d;hit=true;accept(face,point);}});
    ok && hit
}
type VisitFn=unsafe extern "C" fn(*mut c_void,i32,*mut i32,*mut i32,*mut Vector3,*mut i32)->i32;
type AcceptFn=unsafe extern "C" fn(*mut c_void,i32,*const Vector3);


#[cfg(test)] mod tests {use super::*;#[test] fn nearest_left_tie(){let mut hits=Vec::new();let ok=trace(2,3,Vector3::new(1.0,0.0,0.0),1e20,|i|if i==2{Visit::Branch(0,1)}else{Visit::Hit(i,Vector3::new(1.0,0.0,0.0))},|i,_|hits.push(i));assert!(ok);assert_eq!(hits,vec![0]);}#[test] fn fail(){assert!(!walk(0,1,|_|Visit::Fail,|_,_|{}));}}

#[path = "../ffi/triangle_mesh.rs"]
pub mod ffi;
pub use self::ffi::*;


use crate::aabb::Aabb;
use crate::face3::Face3;
use crate::plane::{Plane, ClockDirection};
use crate::transform_3d::Transform3D;

#[repr(C)]
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MeshNode {
    pub aabb: Aabb,
    pub center: Vector3,
    pub left: i32,
    pub right: i32,
    pub face_index: i32,
}
#[repr(C)]
#[derive(Clone, Copy, Debug)]
pub struct MeshTriangle {
    pub normal: Vector3,
    pub indices: [i32; 3],
    pub surface_index: i32,
}

// Port of SortArray::nth_element (including its heap fallback). Using Rust's
// select_nth_unstable would change the ordering of equal-center triangles,
// and hence change which face wins an equal-distance hit.
fn adjust_heap<T: Copy>(values: &mut [T], mut hole: usize, len: usize, value: T, less: &impl Fn(T,T)->bool) {
    let top = hole;
    let mut child = 2*hole+2;
    while child < len {
        if less(values[child],values[child-1]) {child-=1;}
        values[hole]=values[child]; hole=child; child=2*(hole+1);
    }
    if child==len {values[hole]=values[child-1]; hole=child-1;}
    while hole>top {
        let parent=(hole-1)/2;
        if !less(values[parent],value) {break;}
        values[hole]=values[parent]; hole=parent;
    }
    values[hole]=value;
}
fn partial_select<T: Copy>(values: &mut [T], middle: usize, less: &impl Fn(T,T)->bool) {
    if middle>=2 {
        for parent in (0..=(middle-2)/2).rev() {
            let value=values[parent]; adjust_heap(values,parent,middle,value,less);
        }
    }
    for i in middle..values.len() {
        if less(values[i],values[0]) {
            let value=values[i]; values[i]=values[0]; adjust_heap(values,0,middle,value,less);
        }
    }
}
fn nth_element<T: Copy>(values: &mut [T], nth: usize, less: impl Fn(T,T)->bool) {
    if values.is_empty() || nth==values.len() {return;}
    let (mut first,mut last)=(0,values.len());
    let mut depth=2*(usize::BITS-1-values.len().leading_zeros());
    while last-first>3 {
        if depth==0 {partial_select(&mut values[first..last],nth-first+1,&less);values.swap(first,nth);return;}
        depth-=1;
        let (a,b,c)=(first,first+(last-first)/2,last-1);
        let pivot=if less(values[a],values[b]) {
            if less(values[b],values[c]) {b} else if less(values[a],values[c]) {c} else {a}
        } else if less(values[a],values[c]) {a} else if less(values[b],values[c]) {c} else {b};
        let pivot_value=values[pivot];
        let (mut lo,mut hi)=(first,last);
        loop {
            while lo<last-1 && lo!=pivot && less(values[lo],pivot_value) {lo+=1;}
            hi-=1;
            while hi>first && hi!=pivot && less(pivot_value,values[hi]) {hi-=1;}
            if lo>=hi {break;}
            values.swap(lo,hi);lo+=1;
        }
        if lo<=nth {first=lo;} else {last=lo;}
    }
    for i in first+1..last {
        let value=values[i]; let mut j=i;
        while j>first && less(value,values[j-1]) {values[j]=values[j-1];j-=1;}
        values[j]=value;
    }
}

pub fn build_bvh(leaves: &[MeshNode]) -> Option<(Vec<MeshNode>, i32)> {
    if leaves.is_empty() {return None;}
    let count=leaves.len().checked_mul(2)?.checked_sub(1)?;
    if count>i32::MAX as usize {return None;}
    let mut nodes=Vec::with_capacity(count);
    nodes.extend_from_slice(leaves);
    let mut order:Vec<usize>=(0..leaves.len()).collect();
    let mut max_depth=0;
    fn build(nodes:&mut Vec<MeshNode>, order:&mut [usize], depth:i32, max_depth:&mut i32)->usize {
        *max_depth=(*max_depth).max(depth);
        if order.len()==1 {return order[0];}
        let mut aabb=nodes[order[0]].aabb;
        for &i in &order[1..] {aabb.merge_with(&nodes[i].aabb);}
        let axis=aabb.get_longest_axis_index() as usize;
        let middle=order.len()/2;
        nth_element(order,middle,|a,b|nodes[a].center.get(axis)<nodes[b].center.get(axis));
        let (a,b)=order.split_at_mut(middle);
        let left=build(nodes,a,depth+1,max_depth);
        let right=build(nodes,b,depth+1,max_depth);
        let index=nodes.len();
        nodes.push(MeshNode {aabb,center:aabb.position+aabb.size*0.5,left:left as i32,right:right as i32,face_index:-1});
        index
    }
    build(&mut nodes,&mut order,1,&mut max_depth);
    Some((nodes,max_depth))
}

fn face_at(triangles:&[MeshTriangle],vertices:&[Vector3],face:i32)->Option<Face3> {
    let tri=triangles.get(face as usize)?;
    Some(Face3::new(*vertices.get(tri.indices[0] as usize)?,*vertices.get(tri.indices[1] as usize)?,*vertices.get(tri.indices[2] as usize)?))
}

pub struct MeshHit {pub point:Vector3,pub normal:Vector3,pub face:i32,pub surface:i32}

/// The C++ vectors remain available through the public getters, but Rust
/// traverses their borrowed buffers without callbacks for individual nodes.
pub fn trace_mesh(nodes:&[MeshNode],triangles:&[MeshTriangle],vertices:&[Vector3],from:Vector3,other:Vector3,segment:bool)->Option<MeshHit> {
    if nodes.is_empty() || nodes.len()>i32::MAX as usize {return None;}
    let direction=if segment {(other-from).normalized()}else{other};
    let mut hit=None;
    let ok=trace(nodes.len() as i32-1,nodes.len() as i32,direction,if segment {1e10}else{1e20},|index| {
        let node=&nodes[index as usize];
        let intersects=if segment {node.aabb.intersects_segment(from,other,None,None)} else {
            let mut inside=false;node.aabb.find_intersects_ray(from,other,&mut inside,None,None)
        };
        if !intersects {return Visit::Skip;}
        if node.face_index<0 {return Visit::Branch(node.left,node.right);}
        let Some(face)=face_at(triangles,vertices,node.face_index) else {return Visit::Fail;};
        let p=if segment {face.intersects_segment(from,other)}else{face.intersects_ray(from,other)};
        match p {Some(p)=>Visit::Hit(node.face_index,p),None=>Visit::Skip}
    },|index,point| {
        let face=face_at(triangles,vertices,index).unwrap();
        let mut normal=face.get_plane(ClockDirection::Clockwise).normal;
        if direction.dot(normal)>0.0 {normal=-normal;}
        hit=Some(MeshHit{point,normal,face:index,surface:triangles[index as usize].surface_index});
    });
    if ok {hit}else{None}
}

pub fn mesh_inside_convex(nodes:&[MeshNode],triangles:&[MeshTriangle],vertices:&[Vector3],planes:&[Plane],points:&[Vector3],scale:Transform3D)->bool {
    if nodes.is_empty() || nodes.len()>i32::MAX as usize {return false;}
    walk(nodes.len() as i32-1,nodes.len() as i32,|index| {
        let node=&nodes[index as usize];let box_scaled=scale.xform_aabb(node.aabb);
        if !box_scaled.intersects_convex_shape(planes,points) {return Visit::Fail;}
        if box_scaled.inside_convex_shape(planes) {return Visit::Skip;}
        if node.face_index<0 {return Visit::Branch(node.left,node.right);}
        let Some(face)=face_at(triangles,vertices,node.face_index) else {return Visit::Fail;};
        for p in face.vertex {
            let p=scale.xform(p);
            if planes.iter().any(|plane|plane.is_point_over(p)) {return Visit::Fail;}
        }
        Visit::Skip
    },|_,_|{})
}

#[cfg(test)]
mod construction_tests {
    use super::*;
    fn fixture()->(Vec<MeshNode>,Vec<MeshTriangle>,Vec<Vector3>) {
        let vertices=vec![Vector3::ZERO,Vector3::new(2.0,0.0,0.0),Vector3::new(0.0,2.0,0.0)];
        let aabb=Face3::new(vertices[0],vertices[1],vertices[2]).get_aabb();
        let leaves=(0..5).map(|i|MeshNode{aabb,center:aabb.position+aabb.size*0.5,left:-1,right:-1,face_index:i}).collect();
        let triangles=(0..5).map(|i|MeshTriangle{normal:Vector3::ZERO,indices:[0,1,2],surface_index:i+10}).collect();
        (leaves,triangles,vertices)
    }
    #[test]
    fn build_keeps_leaves_and_root_last() {
        let (leaves,_,_)=fixture();let (nodes,depth)=build_bvh(&leaves).unwrap();
        assert_eq!(&nodes[..5],&leaves);assert_eq!(nodes.len(),9);assert_eq!(depth,4);
        for (i,node) in nodes.iter().enumerate().skip(5) {assert!(node.left>=0 && node.right>=0 && (node.left as usize)<i && (node.right as usize)<i);}
        assert!(build_bvh(&[]).is_none());
    }
    #[test]
    fn ray_segment_and_equal_center_tie() {
        let (leaves,triangles,vertices)=fixture();let (nodes,_)=build_bvh(&leaves).unwrap();
        let from=Vector3::new(0.5,0.5,2.0);let direction=Vector3::new(0.0,0.0,-1.0);
        let hit=trace_mesh(&nodes,&triangles,&vertices,from,direction,false).unwrap();
        assert_eq!(hit.point,Vector3::new(0.5,0.5,0.0));assert!(hit.normal.dot(direction)<=0.0);
        assert_eq!(hit.surface,hit.face+10);
        let second=trace_mesh(&nodes,&triangles,&vertices,from,Vector3::new(0.5,0.5,-1.0),true).unwrap();
        assert_eq!(hit.face,second.face);
    }
    #[test]
    fn selection_matches_order_in_small_range() {
        let mut data=[4,2,1];nth_element(&mut data,1,|a,b|a<b);assert_eq!(data,[1,2,4]);
        let mut data=[7,4,9,2,1,5,8,3,6,0];nth_element(&mut data,5,|a,b|a<b);assert_eq!(data[5],5);
        assert!(data[..5].iter().all(|&x|x<=5));assert!(data[6..].iter().all(|&x|x>=5));
    }
}
