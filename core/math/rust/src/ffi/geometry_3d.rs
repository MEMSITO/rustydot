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

//! C ABI adapter for the geometry_3d module.

use super::*;

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_get_closest_point_to_segment(p_point: *const Vector3, p_segment_a: *const Vector3, p_segment_b: *const Vector3, out: *mut Vector3) { out.write(get_closest_point_to_segment(*p_point,*p_segment_a,*p_segment_b)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_get_closest_point_to_segment_uncapped(p_point: *const Vector3, p_segment_a: *const Vector3, p_segment_b: *const Vector3, out: *mut Vector3) { out.write(get_closest_point_to_segment_uncapped(*p_point,*p_segment_a,*p_segment_b)); }

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_ray_intersects_triangle(p_from: *const Vector3, p_dir: *const Vector3, p_v0: *const Vector3, p_v1: *const Vector3, p_v2: *const Vector3, r_res: *mut Vector3) -> bool {
    let dir = *p_dir;
    if let Some(p) = triangle_intersection(*p_from, dir, *p_v0, *p_v1, *p_v2, false) {
        if !r_res.is_null() { r_res.write(p); } true
    } else { false }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_segment_intersects_triangle(p_from: *const Vector3, p_to: *const Vector3, p_v0: *const Vector3, p_v1: *const Vector3, p_v2: *const Vector3, r_res: *mut Vector3) -> bool {
    let dir = *p_to - *p_from;
    if let Some(p) = triangle_intersection(*p_from, dir, *p_v0, *p_v1, *p_v2, true) {
        if !r_res.is_null() { r_res.write(p); } true
    } else { false }
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_segment_intersects_sphere(p_from: *const Vector3, p_to: *const Vector3, p_sphere_pos: *const Vector3, p_sphere_radius: Real, r_res: *mut Vector3, r_norm: *mut Vector3) -> bool {
    let from=*p_from; let center=*p_sphere_pos; let radius=p_sphere_radius;
    let sphere=center-from; let rel=*p_to-from; let len=rel.length();
    if len<CMP_EPSILON { return false; } let normal=rel/len;
    let d=normal.dot(sphere); let dist=(sphere-normal*d).length();
    if dist>=radius { return false; } let d2=radius*radius-dist*dist;
    let mut hit=d; if d2>=CMP_EPSILON { hit-=d2.sqrt(); }
    if hit<0.0 || hit>len { return false; } let result=from+normal*hit;
    if !r_res.is_null() { r_res.write(result); } if !r_norm.is_null() { r_norm.write((result-center).normalized()); } true
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_point_in_projected_triangle(p_point: *const Vector3, p_v1: *const Vector3, p_v2: *const Vector3, p_v3: *const Vector3) -> bool {
    let p=*p_point; let a=*p_v1; let b=*p_v2; let c=*p_v3;
    let n=(a-c).cross(a-b);
    if n.dot((p-c).cross(p-b))<0.0 { return false; }
    if n.dot((a-c).cross(a-p))<0.0 { return false; }
    !(n.dot((a-p).cross(a-b))<0.0)
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_triangle_get_barycentric_coords(p_a: *const Vector3, p_b: *const Vector3, p_c: *const Vector3, p_pos: *const Vector3, out: *mut Vector3) {
    let v0=*p_b-*p_a; let v1=*p_c-*p_a; let v2=*p_pos-*p_a;
    let d00=v0.dot(v0); let d01=v0.dot(v1); let d11=v1.dot(v1); let d20=v2.dot(v0); let d21=v2.dot(v1);
    let denom=d00*d11-d01*d01;
    if denom==0.0 { out.write(Vector3::default()); return; }
    let v=(d11*d20-d01*d21)/denom; let w=(d00*d21-d01*d20)/denom;
    out.write(Vector3::new(1.0-v-w,v,w));
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_get_closest_points_between_segments(p_p0: *const Vector3, p_p1: *const Vector3, p_q0: *const Vector3, p_q1: *const Vector3, r_ps: *mut Vector3, r_qt: *mut Vector3) {
    let p=*p_p1-*p_p0; let q=*p_q1-*p_q0; let r=*p_p0-*p_q0;
    let a=p.dot(p); let b=p.dot(q); let c=q.dot(q); let d=p.dot(r); let e=q.dot(r);
    let det=a*c-b*b;
    let clamp_ratio = |x: Real| if x<=0.0 {0.0} else if x>=a {1.0} else {x/a};
    let (s,t) = if det>CMP_EPSILON {
        let bte=b*e; let ctd=c*d;
        if bte<=ctd {
            if e<=0.0 {(clamp_ratio(-d),0.0)} else if e<c {(0.0,e/c)} else {(clamp_ratio(b-d),1.0)}
        } else {
            let s=bte-ctd;
            if s>=det {
                if b+e<=0.0 {(clamp_ratio(-d),0.0)} else if b+e<c {(1.0,(b+e)/c)} else {(clamp_ratio(b-d),1.0)}
            } else {
                let ate=a*e; let btd=b*d;
                if ate<=btd {(clamp_ratio(-d),0.0)} else { let t=ate-btd; if t>=det {(clamp_ratio(b-d),1.0)} else {(s/det,t/det)} }
            }
        }
    } else if e<=0.0 {(clamp_ratio(-d),0.0)} else if e>=c {(clamp_ratio(b-d),1.0)} else {(0.0,e/c)};
    let ps=*p_p0*(1.0-s)+*p_p1*s; let qt=*p_q0*(1.0-t)+*p_q1*t;
    r_ps.write(ps); r_qt.write(qt);
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_segment_intersects_cylinder(p_from: *const Vector3, p_to: *const Vector3, p_height: Real, p_radius: Real, r_res: *mut Vector3, r_norm: *mut Vector3, p_cylinder_axis: i32) -> bool {
    let from=*p_from; let to=*p_to; let rel=to-from; let len=rel.length();
    if len<CMP_EPSILON || !(0..=2).contains(&p_cylinder_axis) { return false; }
    let ca=p_cylinder_axis as usize; let mut cylinder_axis=Vector3::default(); cylinder_axis.set(ca,1.0);
    let normal=rel/len; let crs=normal.cross(cylinder_axis); let crs_l=crs.length();
    let axis_dir=if crs_l<CMP_EPSILON { let mut a=Vector3::default(); a.set((ca+1)%3,1.0); a } else {crs/crs_l};
    let dist=axis_dir.dot(from); if dist>=p_radius {return false;} let w2=p_radius*p_radius-dist*dist;
    if w2<CMP_EPSILON {return false;} let size=[w2.sqrt(),p_height*0.5];
    let side_dir=axis_dir.cross(cylinder_axis).normalized();
    let f=[side_dir.dot(from),from.get(ca)]; let t=[side_dir.dot(to),to.get(ca)];
    let mut min=0.0; let mut max=1.0; let mut axis=-1;
    for i in 0..2 { let sf=f[i]; let st=t[i]; let lo=-size[i]; let hi=size[i]; let length=st-sf;
        let (cmin,cmax)=if sf<st { if sf>hi || st<lo {return false;} (if sf<lo {(lo-sf)/length} else {0.0}, if st>hi {(hi-sf)/length} else {1.0}) }
        else { if st>hi || sf<lo {return false;} (if sf>hi {(hi-sf)/length} else {0.0}, if st<lo {(lo-sf)/length} else {1.0}) };
        if cmin>min {min=cmin; axis=i as i32;} if cmax<max {max=cmax;} if max<min {return false;}
    }
    let result=from+rel*min; let mut n=result;
    if axis==0 {n.set(ca,0.0);} else {n.set((ca+1)%3,0.0);n.set((ca+2)%3,0.0);} n.normalize();
    if !r_res.is_null() {r_res.write(result);} if !r_norm.is_null() {r_norm.write(n);} true
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_segment_intersects_convex(p_from: *const Vector3, p_to: *const Vector3, p_planes: *const Plane, p_plane_count: i32, r_res: *mut Vector3, r_norm: *mut Vector3) -> bool {
    if p_plane_count<=0 || p_planes.is_null() {return false;}
    let planes=std::slice::from_raw_parts(p_planes,p_plane_count as usize);
    let from=*p_from; let rel=*p_to-from; let len=rel.length(); if len<CMP_EPSILON {return false;}
    let dir=rel/len; let mut min=-1e20; let mut max=1e20; let mut normal=None;
    for p in planes { let den=p.normal.dot(dir);
        if den.abs()<=CMP_EPSILON {if p.is_point_over(from) {return false;} continue;}
        let dist=-p.distance_to(from)/den;
        if den>0.0 {if dist<max {max=dist;}} else if dist>min {min=dist;normal=Some(p.normal);}
    }
    if max<=min || min<0.0 || min>len {return false;}
    if let Some(n)=normal {if !r_res.is_null() {r_res.write(from+dir*min);} if !r_norm.is_null() {r_norm.write(n);} true} else {false}
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_triangle_sphere_intersection_test(p_triangle_a: *const Vector3, p_triangle_b: *const Vector3, p_triangle_c: *const Vector3, p_normal: *const Vector3, p_sphere_pos: *const Vector3, p_sphere_radius: Real, r_triangle_contact: *mut Vector3, r_sphere_contact: *mut Vector3) -> bool {
    let a=*p_triangle_a; let b=*p_triangle_b; let c=*p_triangle_c; let n=*p_normal; let pos=*p_sphere_pos; let radius=p_sphere_radius;
    let d=n.dot(pos)-n.dot(a); if d>radius || d< -radius {return false;}
    let contact=pos-n*d;
    if godot_geometry_3d_point_in_projected_triangle(&contact,&a,&b,&c) {r_triangle_contact.write(contact);r_sphere_contact.write(pos-n*radius);return true;}
    let verts=[a,b,c,a];
    for i in 0..3 {let n1=verts[i]-verts[i+1]; let n2=pos-verts[i+1]; let mut axis=n1.cross(n2).cross(n1);axis.normalize();
        let ad=axis.dot(n2); if ad.abs()>radius {continue;}
        let at=n1.dot(n2); if at>=0.0 && at<n1.dot(n1) {r_triangle_contact.write(pos-axis*axis.dot(n2));r_sphere_contact.write(pos-axis*radius);return true;}
        let r2=radius*radius;
        if n2.length_squared()<r2 {let n=(pos-verts[i+1]).normalized();r_triangle_contact.write(verts[i+1]);r_sphere_contact.write(pos-n*radius);return true;}
        if (n2-n1).length_squared()<r2 {let n=(pos-verts[i]).normalized();r_triangle_contact.write(verts[i]);r_sphere_contact.write(pos-n*radius);return true;}
        break;
    } false
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_generate_edf(voxels:*const bool,len:usize,x:i32,y:i32,z:i32,negative:bool,out:*mut u32) {
    if x<=0 || y<=0 || z<=0 {return;}
    let (x,y,z)=(x as usize,y as usize,z as usize);let xy=match x.checked_mul(y){Some(v)=>v,None=>return};
    if xy.checked_mul(z)!=Some(len) {return;}
    let voxels=std::slice::from_raw_parts(voxels,len);
    let mut f:Vec<f32>=voxels.iter().map(|&v|if v!=negative {0.0}else{BIG_VAL}).collect();
    for i in 0..x {for j in 0..y {edt(&mut f,i+j*x,xy,z);}}
    for i in 0..x {for j in 0..z {edt(&mut f,i+j*xy,x,y);}}
    for i in 0..y {for j in 0..z {edt(&mut f,i*x+j*xy,1,x);}}
    for (i,&v) in f.iter().enumerate(){out.add(i).write(v.sqrt() as u32);}
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_generate_sdf8(positive:*const u32,negative:*const u32,len:usize,out:*mut i8) {
    for i in 0..len {let diff=(*positive.add(i) as i32).wrapping_sub(*negative.add(i) as i32);out.add(i).write(diff.clamp(-128,127) as i8);}
}

/// # Safety
/// The caller must provide valid, aligned pointers and buffers of the specified lengths,
/// except where null is explicitly accepted. Callbacks and handles must remain valid
/// for the call. Writable buffers must satisfy Rust aliasing requirements.
#[no_mangle]
pub unsafe extern "C" fn godot_geometry_3d_clip_polygon(points:*const Vector3,len:usize,plane:*const Plane,epsilon:Real,out:*mut Vector3,capacity:usize)->usize {
    if len==0{return 0;}let clipped=clip_polygon(std::slice::from_raw_parts(points,len),&*plane,epsilon);if clipped.len()>capacity{return 0;}
    if !clipped.is_empty(){std::ptr::copy_nonoverlapping(clipped.as_ptr(),out,clipped.len());}clipped.len()
}
