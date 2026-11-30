//**************************************************************************
//  basis.rs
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

// FFI contract: non-null, aligned, initialized input pointers to the declared
// C-compatible types. Output pointers must be valid for writes; rotate_sh
// requires nine initialized Real coefficients. Inputs are copied before outputs
// are written, and no pointer is retained by Rust. The C++ wrappers enforce
// engine diagnostics; the native Rust methods perform the arithmetic.

use crate::aabb::{Real,CMP_EPSILON,is_equal_approx_real as eq};
use crate::vector3::Vector3;
use crate::quaternion::{Quaternion,acos};
use crate::math_funcs::lerp;
#[repr(C)]
#[derive(Debug,Clone,Copy,PartialEq)]
pub struct Basis {pub rows:[Vector3;3]}
// Row-major storage, unlike Transform2D's columns.
const _: () = assert!(std::mem::offset_of!(Basis, rows) == 0);
const _: () = assert!(std::mem::size_of::<Vector3>() == 3 * std::mem::size_of::<Real>());
const _: ()=assert!(std::mem::size_of::<Basis>()==9*std::mem::size_of::<Real>());
const _: ()=assert!(std::mem::align_of::<Basis>()==std::mem::align_of::<Real>());
fn v(x:Real,y:Real,z:Real)->Vector3{Vector3::new(x,y,z)}
fn zero(x:Real)->bool{x.abs()<CMP_EPSILON}
fn sign(x:Real)->Real{if x==0.0{0.0}else if x<0.0{-1.0}else{1.0}}
fn comp(a:Vector3,b:Vector3)->Vector3{v(a.x*b.x,a.y*b.y,a.z*b.z)}
fn arr(v:Vector3)->[Real;3]{[v.x,v.y,v.z]}
impl Default for Basis{fn default()->Self{Self::from_scale(v(1.0,1.0,1.0))}}
impl Basis {
    pub fn new(m:[[Real;3];3])->Self{Self{rows:m.map(|r|v(r[0],r[1],r[2]))}}
    pub fn matrix(self)->[[Real;3];3]{self.rows.map(arr)}
    pub fn from_columns(x:Vector3,y:Vector3,z:Vector3)->Self {
        Self {
            rows:[v(x.x,y.x,z.x),v(x.y,y.y,z.y),v(x.z,y.z,z.z)]
        }
    }
    pub fn column(self,i:usize)->Vector3{let m=self.matrix();v(m[0][i],m[1][i],m[2][i])}
    pub fn transposed(self)->Self{Self::from_columns(self.rows[0],self.rows[1],self.rows[2])}
    pub fn xform(self,p:Vector3)->Vector3{v(self.rows[0].dot(p),self.rows[1].dot(p),self.rows[2].dot(p))}
    pub fn mul(self,b:Self)->Self {
        Self::from_columns(self.xform(b.column(0)),self.xform(b.column(1)),self.xform(b.column(2)))
    }
    pub fn determinant(self)->Real {
        let m=self.matrix();
        m[0][0]*(m[1][1]*m[2][2]-m[2][1]*m[1][2])-m[1][0]*(m[0][1]*m[2][2]-m[2][1]*m[0][2])+m[2][0]*(m[0][1]*m[1][2]-m[1][1]*m[0][2])
    }
    pub fn inverse(self)->Self {
        let m=self.matrix();
        let c=|i:usize,j:usize,k:usize,l:usize|m[i][j]*m[k][l]-m[i][l]*m[k][j];
        let co=[c(1,1,2,2),c(1,2,2,0),c(1,0,2,1)];
        let s=1.0/(m[0][0]*co[0]+m[0][1]*co[1]+m[0][2]*co[2]);
        Self::new([[co[0]*s,c(0,2,2,1)*s,c(0,1,1,2)*s],[co[1]*s,c(0,0,2,2)*s,c(0,2,1,0)*s],[co[2]*s,c(0,1,2,0)*s,c(0,0,1,1)*s]])
    }
    // Gram-Schmidt on the columns, in the same order as Basis::orthonormalize.
    pub fn orthonormalized(self)->Self {
        let x=self.column(0).normalized();
        let y=self.column(1);
        let y=(y-x*x.dot(y)).normalized();
        let z=self.column(2);
        let z=(z-x*x.dot(z)-y*y.dot(z)).normalized();
        Self::from_columns(x,y,z)
    }
    pub fn orthogonalized(self)->Self{self.orthonormalized().scaled_local(self.get_scale())}
    pub fn is_orthogonal(self)->bool {
        let x=self.column(0);
        let y=self.column(1);
        let z=self.column(2);
        zero(x.dot(y))&&zero(x.dot(z))&&zero(y.dot(z))
    }
    pub fn is_orthonormal(self)->bool {
        (0..3).all(|i|eq(self.column(i).length_squared(),1.0))&&self.is_orthogonal()
    }
    pub fn is_conformal(self)->bool {
        let x=self.column(0).length_squared();
        eq(x,self.column(1).length_squared())&&eq(x,self.column(2).length_squared())&&self.is_orthogonal()
    }
    pub fn is_diagonal(self)->bool{let m=self.matrix();(0..3).all(|i|(0..3).all(|j|i==j||zero(m[i][j])))}
    pub fn is_symmetric(self)->bool {
        let m=self.matrix();
        eq(m[0][1],m[1][0])&&eq(m[0][2],m[2][0])&&eq(m[1][2],m[2][1])
    }
    pub fn is_rotation(self,tol:Real)->bool{self.is_conformal()&&(self.determinant()-1.0).abs()<tol}
    pub fn from_scale(s:Vector3)->Self{Self::new([[s.x,0.0,0.0],[0.0,s.y,0.0],[0.0,0.0,s.z]])}
    pub fn scaled(self,s:Vector3)->Self{Self{rows:[self.rows[0]*s.x,self.rows[1]*s.y,self.rows[2]*s.z]}}
    pub fn scaled_local(self,s:Vector3)->Self{Self{rows:self.rows.map(|r|comp(r,s))}}
    pub fn scaled_orthogonal(self,s:Vector3)->Self {
        let s=v(-1.0,-1.0,-1.0)+s;
        let sign=(s.x+s.y+s.z).is_sign_negative();
        let b=self.orthonormalized();
        let s=arr(b.transposed().xform(s));
        let mut dots=[0.0;3];
        for i in 0..3 {
            for j in 0..3 {
                dots[j]+=s[i]*self.column(i).normalized().dot(b.column(j)).abs();
            }
        }
        let mut d=v(dots[0],dots[1],dots[2]);
        if sign!=(d.x+d.y+d.z).is_sign_negative() {
            d=-d;
        }
        self.scaled_local(v(1.0,1.0,1.0)+d)
    }
    pub fn get_uniform_scale(self)->Real {
        (self.rows[0].length()+self.rows[1].length()+self.rows[2].length())/3.0
    }
    pub fn get_scale_abs(self)->Vector3 {
        v(self.column(0).length(),self.column(1).length(),self.column(2).length())
    }
    pub fn get_scale(self)->Vector3{self.get_scale_abs()*sign(self.determinant())}
    pub fn get_scale_global(self)->Vector3 {
        v(self.rows[0].length(),self.rows[1].length(),self.rows[2].length())*sign(self.determinant())
    }
    pub fn is_equal_approx(self,b:Self)->bool{(0..3).all(|i|self.rows[i].is_equal_approx(b.rows[i]))}
    pub fn is_same(self,b:Self)->bool{(0..3).all(|i|self.rows[i].is_same(b.rows[i]))}
    pub fn is_finite(self)->bool{self.rows.iter().all(|r|r.is_finite())}
    pub fn from_quaternion(q:Quaternion)->Self {
        let s=2.0/q.length_squared();
        let (xs,ys,zs)=(q.x*s,q.y*s,q.z*s);
        let (wx,wy,wz)=(q.w*xs,q.w*ys,q.w*zs);
        let (xx,xy,xz)=(q.x*xs,q.x*ys,q.x*zs);
        let (yy,yz,zz)=(q.y*ys,q.y*zs,q.z*zs);
        Self::new([[1.0-(yy+zz),xy-wz,xz+wy],[xy+wz,1.0-(xx+zz),yz-wx],[xz-wy,yz+wx,1.0-(xx+yy)]])
    }
    pub fn get_quaternion(self)->Quaternion {
        let m=self.matrix();
        let trace=m[0][0]+m[1][1]+m[2][2];
        let mut t=[0.0;4];
        if trace>0.0 {
            let s=(trace+1.0).sqrt();
            t[3]=s*0.5;
            let s=0.5/s;
            t[0]=(m[2][1]-m[1][2])*s;
            t[1]=(m[0][2]-m[2][0])*s;
            t[2]=(m[1][0]-m[0][1])*s;
        } else {
            let i=if m[0][0]<m[1][1] {
                if m[1][1]<m[2][2] {
                    2
                } else {
                    1
                }
            } else if m[0][0]<m[2][2] {
                2
            } else {
                0
            };
            let j=(i+1)%3;
            let k=(i+2)%3;
            let s=(m[i][i]-m[j][j]-m[k][k]+1.0).sqrt();
            t[i]=s*0.5;
            let s=0.5/s;
            t[3]=(m[k][j]-m[j][k])*s;
            t[j]=(m[j][i]+m[i][j])*s;
            t[k]=(m[k][i]+m[i][k])*s;
        } Quaternion::new(t[0],t[1],t[2],t[3])
    }
    pub fn rotation_part(self)->Self {
        let m=self.orthonormalized();
        if m.determinant()<0.0 {
            m.scaled(v(-1.0,-1.0,-1.0))
        } else {
            m
        }
    }
    pub fn get_rotation_quaternion(self)->Quaternion{self.rotation_part().get_quaternion()}
    pub fn from_axis_angle(a:Vector3,angle:Real)->Self {
        let sq=comp(a,a);
        let c=angle.cos();
        let s=angle.sin();
        let t=1.0-c;
        let xy=a.x*a.y*t;
        let xz=a.x*a.z*t;
        let yz=a.y*a.z*t;
        Self::new([[sq.x+c*(1.0-sq.x),xy-a.z*s,xz+a.y*s],[xy+a.z*s,sq.y+c*(1.0-sq.y),yz-a.x*s],[xz-a.y*s,yz+a.x*s,sq.z+c*(1.0-sq.z)]])
    }
    pub fn from_euler(e:Vector3,order:i32)->Self {
        let (c,s)=(e.x.cos(),e.x.sin());
        let x=Self::new([[1.0,0.0,0.0],[0.0,c,-s],[0.0,s,c]]);
        let (c,s)=(e.y.cos(),e.y.sin());
        let y=Self::new([[c,0.0,s],[0.0,1.0,0.0],[-s,0.0,c]]);
        let (c,s)=(e.z.cos(),e.z.sin());
        let z=Self::new([[c,-s,0.0],[s,c,0.0],[0.0,0.0,1.0]]);
        match order {
            0=>x.mul(y.mul(z)),1=>x.mul(z).mul(y),2=>y.mul(x).mul(z),3=>y.mul(z).mul(x),4=>z.mul(x).mul(y),5=>z.mul(y).mul(x),_=>Self::default()
        }
    }
    // Match the six EulerOrder values and their original singularity branches.
    pub fn get_euler(self,order:i32)->Vector3 {
        let m=self.matrix();
        let h=(std::f64::consts::PI/2.0) as Real;
        let e=1.0-0.00000025;
        let a=|x:Real,y:Real|x.atan2(y);
        match order {
    0=> {
        let s=m[0][2];
        if s<e {
            if s> -e {
                if m[1][0]==0.0&&m[0][1]==0.0&&m[1][2]==0.0&&m[2][1]==0.0&&m[1][1]==1.0 {
                    v(0.0,a(s,m[0][0]),0.0)
                } else {
                    v(a(-m[1][2],m[2][2]),s.asin(),a(-m[0][1],m[0][0]))
                }
            } else {
                v(a(m[2][1],m[1][1]),-h,0.0)
            }
        } else {
            v(a(m[2][1],m[1][1]),h,0.0)
        }
    },
    1=> {
        let s=m[0][1];
        if s<e {
            if s> -e {
                v(a(m[2][1],m[1][1]),a(m[0][2],m[0][0]),(-s).asin())
            } else {
                v(-a(m[1][2],m[2][2]),0.0,h)
            }
        } else {
            v(-a(m[1][2],m[2][2]),0.0,-h)
        }
    },
    2=> {
        let s=m[1][2];
        if s<e {
            if s> -e {
                if m[1][0]==0.0&&m[0][1]==0.0&&m[0][2]==0.0&&m[2][0]==0.0&&m[0][0]==1.0 {
                    v(a(-s,m[1][1]),0.0,0.0)
                } else {
                    v((-s).asin(),a(m[0][2],m[2][2]),a(m[1][0],m[1][1]))
                }
            } else {
                v(h,a(m[0][1],m[0][0]),0.0)
            }
        } else {
            v(-h,-a(m[0][1],m[0][0]),0.0)
        }
    },
    3=> {
        let s=m[1][0];
        if s<e {
            if s> -e {
                v(a(-m[1][2],m[1][1]),a(-m[2][0],m[0][0]),s.asin())
            } else {
                v(a(m[2][1],m[2][2]),0.0,-h)
            }
        } else {
            v(a(m[2][1],m[2][2]),0.0,h)
        }
    },
    4=> {
        let s=m[2][1];
        if s<e {
            if s> -e {
                v(s.asin(),a(-m[2][0],m[2][2]),a(-m[0][1],m[1][1]))
            } else {
                v(-h,a(m[0][2],m[0][0]),0.0)
            }
        } else {
            v(h,a(m[0][2],m[0][0]),0.0)
        }
    },
    5=> {
        let s=m[2][0];
        if s<e {
            if s> -e {
                v(a(m[2][1],m[2][2]),(-s).asin(),a(m[1][0],m[0][0]))
            } else {
                v(0.0,h,-a(m[0][1],m[1][1]))
            }
        } else {
            v(0.0,-h,-a(m[0][1],m[1][1]))
        }
    },
    _=>Vector3::ZERO
}
}
    pub fn lerp(self,b:Self,t:Real)->Self {
        let a=self.matrix();
        let b=b.matrix();
        Self::new(std::array::from_fn(|i|std::array::from_fn(|j|lerp(a[i][j],b[i][j],t))))
    }
    pub fn slerp(self,b:Self,t:Real)->Self {
        let q=self.get_quaternion().slerp(b.get_quaternion(),t);
        Self::from_quaternion(q).scaled(v(lerp(self.rows[0].length(),b.rows[0].length(),t),lerp(self.rows[1].length(),b.rows[1].length(),t),lerp(self.rows[2].length(),b.rows[2].length(),t)))
    }
    // Jacobi iterations: choose the largest off-diagonal pivot and accumulate rotations.
    pub fn diagonalize(&mut self)->Self {
        let mut m=self.matrix();
        let mut norm=m[0][1]*m[0][1]+m[0][2]*m[0][2]+m[1][2]*m[1][2];
        let mut acc=Self::default();
        for _ in 0..1024 {
            if !(norm>0.0000000001) {
                break
            }
            let a=m[0][1]*m[0][1];
            let b=m[0][2]*m[0][2];
            let c=m[1][2]*m[1][2];
            let (i,j)=if a>b {
                if c>a {
                    (1,2)
                } else {
                    (0,1)
                }
            } else if c>b {
                (1,2)
            } else {
                (0,2)
            };
            let angle=if eq(m[j][j],m[i][i]) {
                (std::f64::consts::PI/4.0) as Real
            } else {
                0.5*(2.0*m[i][j]/(m[j][j]-m[i][i])).atan()
            };
            let mut r=Self::default().matrix();
            r[i][i]=angle.cos();
            r[j][j]=r[i][i];
            r[j][i]=angle.sin();
            r[i][j]=-r[j][i];
            let r=Self::new(r);
            norm-=m[i][j]*m[i][j];
            *self=r.mul(*self).mul(r.transposed());
            m=self.matrix();
            acc=r.mul(acc);
        } acc
    }
}

#[allow(non_upper_case_globals,unused_mut)]
impl Basis { pub fn rotate_sh(self,p_values:&mut [Real;9]) {
let m=self.matrix();
	// code by John Hable
	// http://filmicworlds.com/blog/simple-and-fast-spherical-harmonic-rotation/
	// this code is Public Domain

	const s_c3: Real = 0.94617469575; // (3*sqrt(5))/(4*sqrt(pi))
	const s_c4: Real = -0.31539156525; // (-sqrt(5))/(4*sqrt(pi))
	const s_c5: Real = 0.54627421529; // (sqrt(15))/(4*sqrt(pi))

	const s_c_scale: Real = (1.0_f64 / 0.91529123286551084_f64) as Real;
	const s_c_scale_inv: Real = 0.91529123286551084;

	const s_rc2: Real = (1.5853309190550713_f64 * s_c_scale as f64) as Real;
	const s_c4_div_c3: Real = s_c4 / s_c3;
	const s_c4_div_c3_x2: Real = ((s_c4 / s_c3) as f64 * 2.0_f64) as Real;

	const s_scale_dst2: Real = s_c3 * s_c_scale_inv;
	const s_scale_dst4: Real = s_c5 * s_c_scale_inv;

	let src = *p_values;

	let mut m00 = m[0][0];
	let mut m01 = m[0][1];
	let mut m02 = m[0][2];
	let mut m10 = m[1][0];
	let mut m11 = m[1][1];
	let mut m12 = m[1][2];
	let mut m20 = m[2][0];
	let mut m21 = m[2][1];
	let mut m22 = m[2][2];

	p_values[0] = src[0];
	p_values[1] = m11 * src[1] - m12 * src[2] + m10 * src[3];
	p_values[2] = -m21 * src[1] + m22 * src[2] - m20 * src[3];
	p_values[3] = m01 * src[1] - m02 * src[2] + m00 * src[3];

	let mut sh0 = src[7] + src[8] + src[8] - src[5];
	let mut sh1 = src[4] + s_rc2 * src[6] + src[7] + src[8];
	let mut sh2 = src[4];
	let mut sh3 = -src[7];
	let mut sh4 = -src[5];

	// Rotations.  R0 and R1 just use the raw matrix columns
	let mut r2x = m00 + m01;
	let mut r2y = m10 + m11;
	let mut r2z = m20 + m21;

	let mut r3x = m00 + m02;
	let mut r3y = m10 + m12;
	let mut r3z = m20 + m22;

	let mut r4x = m01 + m02;
	let mut r4y = m11 + m12;
	let mut r4z = m21 + m22;

	// dense matrix multiplication one column at a time

	// column 0
	let mut sh0_x = sh0 * m00;
	let mut sh0_y = sh0 * m10;
	let mut d0 = sh0_x * m10;
	let mut d1 = sh0_y * m20;
	let mut d2 = sh0 * (m20 * m20 + s_c4_div_c3);
	let mut d3 = sh0_x * m20;
	let mut d4 = sh0_x * m00 - sh0_y * m10;

	// column 1
	let mut sh1_x = sh1 * m02;
	let mut sh1_y = sh1 * m12;
	d0 += sh1_x * m12;
	d1 += sh1_y * m22;
	d2 += sh1 * (m22 * m22 + s_c4_div_c3);
	d3 += sh1_x * m22;
	d4 += sh1_x * m02 - sh1_y * m12;

	// column 2
	let mut sh2_x = sh2 * r2x;
	let mut sh2_y = sh2 * r2y;
	d0 += sh2_x * r2y;
	d1 += sh2_y * r2z;
	d2 += sh2 * (r2z * r2z + s_c4_div_c3_x2);
	d3 += sh2_x * r2z;
	d4 += sh2_x * r2x - sh2_y * r2y;

	// column 3
	let mut sh3_x = sh3 * r3x;
	let mut sh3_y = sh3 * r3y;
	d0 += sh3_x * r3y;
	d1 += sh3_y * r3z;
	d2 += sh3 * (r3z * r3z + s_c4_div_c3_x2);
	d3 += sh3_x * r3z;
	d4 += sh3_x * r3x - sh3_y * r3y;

	// column 4
	let mut sh4_x = sh4 * r4x;
	let mut sh4_y = sh4 * r4y;
	d0 += sh4_x * r4y;
	d1 += sh4_y * r4z;
	d2 += sh4 * (r4z * r4z + s_c4_div_c3_x2);
	d3 += sh4_x * r4z;
	d4 += sh4_x * r4x - sh4_y * r4y;

	// extra multipliers
	p_values[4] = d0;
	p_values[5] = -d1;
	p_values[6] = d2 * s_scale_dst2;
	p_values[7] = -d3;
	p_values[8] = d4 * s_scale_dst4;
}}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_orthonormalized(a: *const Basis, out: *mut Basis) {
    let a = unsafe { a.read() };
    let value = a.orthonormalized(); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_orthogonalized(a: *const Basis, out: *mut Basis) {
    let a = unsafe { a.read() };
    let value = a.orthogonalized(); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_orthogonal(a: *const Basis) -> bool {
    let a = unsafe { a.read() };
    a.is_orthogonal()
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_orthonormal(a: *const Basis) -> bool {
    let a = unsafe { a.read() };
    a.is_orthonormal()
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_conformal(a: *const Basis) -> bool {
    let a = unsafe { a.read() };
    a.is_conformal()
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_diagonal(a: *const Basis) -> bool {
    let a = unsafe { a.read() };
    a.is_diagonal()
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_symmetric(a: *const Basis) -> bool {
    let a = unsafe { a.read() };
    a.is_symmetric()
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_rotation(a: *const Basis, tol: Real) -> bool {
    let a = unsafe { a.read() };
    a.is_rotation(tol)
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_transposed(a: *const Basis, out: *mut Basis) {
    let a = unsafe { a.read() };
    let value = a.transposed(); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_uniform_scale(a: *const Basis) -> Real {
    let a = unsafe { a.read() };
    a.get_uniform_scale()
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_scale(a: *const Basis, out: *mut Vector3) {
    let a = unsafe { a.read() };
    let value = a.get_scale(); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_scale_abs(a: *const Basis, out: *mut Vector3) {
    let a = unsafe { a.read() };
    let value = a.get_scale_abs(); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_scale_global(a: *const Basis, out: *mut Vector3) {
    let a = unsafe { a.read() };
    let value = a.get_scale_global(); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_finite(a: *const Basis) -> bool {
    let a = unsafe { a.read() };
    a.is_finite()
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_orthonormalize(a: *mut Basis) {
    unsafe { a.write(a.read().orthonormalized()) };
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_orthogonalize(a: *mut Basis) {
    unsafe { a.write(a.read().orthogonalized()) };
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_transpose(a: *mut Basis) {
    unsafe { a.write(a.read().transposed()) };
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_invert(a: *mut Basis) {
    unsafe { a.write(a.read().inverse()) };
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_scaled(a: *const Basis, s: *const Vector3, out: *mut Basis) {
    let a = unsafe { a.read() };
    let s = unsafe { s.read() };
    let value = a.scaled(s); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_scaled_local(a: *const Basis, s: *const Vector3, out: *mut Basis) {
    let a = unsafe { a.read() };
    let s = unsafe { s.read() };
    let value = a.scaled_local(s); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_scaled_orthogonal(a: *const Basis, s: *const Vector3, out: *mut Basis) {
    let a = unsafe { a.read() };
    let s = unsafe { s.read() };
    let value = a.scaled_orthogonal(s); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_scale(a: *mut Basis, s: *const Vector3) {
    let s = unsafe { s.read() };
    unsafe { a.write(a.read().scaled(s)) };
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_scale_local(a: *mut Basis, s: *const Vector3) {
    let s = unsafe { s.read() };
    unsafe { a.write(a.read().scaled_local(s)) };
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_scale_orthogonal(a: *mut Basis, s: *const Vector3) {
    let s = unsafe { s.read() };
    unsafe { a.write(a.read().scaled_orthogonal(s)) };
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_same(a: *const Basis, b: *const Basis) -> bool {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    a.is_same(b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_is_equal_approx(a: *const Basis, b: *const Basis) -> bool {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    a.is_equal_approx(b)
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_from_scale(s: *const Vector3, out: *mut Basis) {
    let s = unsafe { s.read() };
    let value = Basis::from_scale(s); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_quaternion(a: *const Basis, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let value = a.get_quaternion(); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_set_quaternion(a: *mut Basis, q: *const Quaternion) {
    let q = unsafe { q.read() };
    unsafe { a.write(Basis::from_quaternion(q)) };
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_set_axis_angle(a: *mut Basis, axis: *const Vector3, angle: Real) {
    let axis = unsafe { axis.read() };
    unsafe { a.write(Basis::from_axis_angle(axis,angle)) };
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_euler(a: *const Basis, order: i32, out: *mut Vector3) {
    let a = unsafe { a.read() };
    let value = a.get_euler(order); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_set_euler(a: *mut Basis, e: *const Vector3, order: i32) {
    let e = unsafe { e.read() };
    unsafe { a.write(Basis::from_euler(e,order)) };
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_lerp(a: *const Basis, b: *const Basis, t: Real, out: *mut Basis) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let value = a.lerp(b,t); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_diagonalize(a: *mut Basis, out: *mut Basis) {
    let value = {
        let mut m=unsafe {
            a.read()
        };
        let r=m.diagonalize();
        unsafe {
            a.write(m)
        };
        r
    };
    unsafe {
        out.write(value);
    }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_rotate_sh(a: *const Basis, values: *mut Real) {
    let a = unsafe { a.read() };
    {
        let mut v=unsafe {
            (values as *const [Real;9]).read()
        };
        a.rotate_sh(&mut v);
        unsafe {
            (values as *mut [Real;9]).write(v)
        };
    };
}

impl Basis {
    pub fn get_axis_angle(self)->(Vector3,Real) {
        let m=self.matrix();
        let pi=std::f64::consts::PI as Real;
        let d=v(m[2][1]-m[1][2],m[0][2]-m[2][0],m[1][0]-m[0][1]);
        if d.is_zero_approx() {
            if self.is_diagonal()&&((m[0][0]+m[1][1]+m[2][2]-3.0).abs() as f64)<3.0*0.00001 {
                return(v(0.0,1.0,0.0),0.0)
            }
            let (xx,yy,zz)=((m[0][0]+1.0)/2.0,(m[1][1]+1.0)/2.0,(m[2][2]+1.0)/2.0);
            let (xy,xz,yz)=((m[0][1]+m[1][0])/4.0,(m[0][2]+m[2][0])/4.0,(m[1][2]+m[2][1])/4.0);
            let h=std::f64::consts::FRAC_1_SQRT_2 as Real;
            let axis=if xx>yy&&xx>zz {
                if (xx as f64)<0.00001 {
                    v(0.0,h,h)
                } else {
                    let x=xx.sqrt();
                    v(x,xy/x,xz/x)
                }
            } else if yy>zz {
                if (yy as f64)<0.00001 {
                    v(h,0.0,h)
                } else {
                    let y=yy.sqrt();
                    v(xy/y,y,yz/y)
                }
            } else if (zz as f64)<0.00001 {
                v(h,h,0.0)
            } else {
                let z=zz.sqrt();
                v(xz/z,yz/z,z)
            };
            return(axis,pi)
        }
        let mut s=d.length() as f64;
        if s.abs()<0.00001 {
            s=1.0;
        }
        let axis=v((d.x as f64/s) as Real,(d.y as f64/s) as Real,(d.z as f64/s) as Real);
        (axis,acos((m[0][0]+m[1][1]+m[2][2]-1.0)/2.0))
    }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_axis_angle(a: *const Basis, axis: *mut Vector3, angle: *mut Real) {
    let a = unsafe { a.read() };
    {let (v,t)=a.get_axis_angle();unsafe {axis.write(v);angle.write(t);} };
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_slerp(a: *const Basis, b: *const Basis, t: Real, out: *mut Basis) {
    let a = unsafe { a.read() };
    let b = unsafe { b.read() };
    let value = a.slerp(b,t); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_inverse(a: *const Basis, out: *mut Basis) {
    let a = unsafe { a.read() };
    let value = a.inverse(); unsafe { out.write(value); }
}

#[no_mangle]
pub unsafe extern "C" fn godot_basis_get_rotation_quaternion(a: *const Basis, out: *mut Quaternion) {
    let a = unsafe { a.read() };
    let value = a.get_rotation_quaternion(); unsafe { out.write(value); }
}

impl Basis {
    pub fn looking_at(target:Vector3,up:Vector3,model_front:bool)->(Self,bool){
        let z=target.normalized();
        let z=if model_front {
            z
        } else {
            -z
        };
        let mut x=up.cross(z);
        let colinear=x.is_zero_approx();
        if colinear {
            x=if up.is_zero_approx() {
                Vector3::ZERO
            } else {
                up.cross(if up.x.abs()<=up.y.abs()&&up.x.abs()<=up.z.abs(){v(1.0,0.0,0.0)}else{v(0.0,1.0,0.0)}).normalized()
            };
        }
        x.normalize();let y=z.cross(x);(Self::from_columns(x,y,z),colinear)
    }
}
#[no_mangle]
pub unsafe extern "C" fn godot_basis_looking_at(target:*const Vector3,up:*const Vector3,front:bool,out:*mut Basis)->bool{
    let target=unsafe {
        target.read()
    };
    let up=unsafe {
        up.read()
    };
    let (b,colinear)=Basis::looking_at(target,up,front);
    unsafe {
        out.write(b)
    };
    colinear
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn inverse_general_matrix() {
        let a = Basis::new([[2.0, 1.0, 0.0], [0.0, 3.0, 2.0], [1.0, 0.0, 4.0]]);
        assert!(a.mul(a.inverse()).is_equal_approx(Basis::default()));
        assert!(a.inverse().mul(a).is_equal_approx(Basis::default()));
    }
    #[test]
    fn all_euler_orders() {
        for order in 0..6 {
            let a = Basis::from_euler(v(0.2, -0.4, 0.7), order);
            assert!(Basis::from_euler(a.get_euler(order), order).is_equal_approx(a));
        }
    }
    #[test]
    fn all_euler_singularities() {
        let pi2 = (std::f64::consts::PI / 2.0) as Real;
        for order in 0..6 {
            for sign in [-1.0, 1.0] {
                let mut e = [0.3, -0.5, 0.7];
                e[[1,2,0,2,0,1][order as usize]] = sign * pi2;
                let a = Basis::from_euler(v(e[0], e[1], e[2]), order);
                assert!(Basis::from_euler(a.get_euler(order), order).is_equal_approx(a));
            }
        }
    }
    #[test]
    fn quaternion_roundtrip_and_axis_angle() {
        let a = Basis::from_axis_angle(v(0.0, 1.0, 0.0), 2.5);
        assert!(Basis::from_quaternion(a.get_quaternion()).is_equal_approx(a));
        let (axis, angle) = a.get_axis_angle();
        assert!(Basis::from_axis_angle(axis, angle).is_equal_approx(a));
        assert_eq!(Basis::default().get_axis_angle(), (v(0.0, 1.0, 0.0), 0.0));
    }
    #[test]
    fn signed_scale_and_rotation() {
        let a = Basis::from_euler(v(0.2, 0.4, 0.6), 2).scaled_local(v(-2.0, 3.0, 4.0));
        assert!(a.get_scale().is_equal_approx(v(-2.0,-3.0,-4.0)));
        let r = Basis::from_quaternion(a.get_rotation_quaternion());
        assert!(r.is_rotation(0.00001));
        assert!(r.scaled_local(a.get_scale()).is_equal_approx(a));
    }
    #[test]
    fn jacobi_diagonalization() {
        let original = Basis::new([[4.0, 1.0, 0.5], [1.0, 2.0, -0.4], [0.5, -0.4, 3.0]]);
        let mut a = original;
        let r = a.diagonalize();
        assert!(a.is_diagonal());
        assert!(r.mul(original).mul(r.transposed()).is_equal_approx(a));
    }
    #[test]
    fn spherical_harmonics_identity() {
        let src = [0.5, 0.2, -0.4, 0.3, 0.1, 0.7, -0.6, 0.8, 0.9];
        let mut out = src;
        Basis::default().rotate_sh(&mut out);
        for i in 0..9 { assert!((src[i] - out[i]).abs() < 0.00001); }
    }
    #[test]
    fn looking_at_model_front() {
        let (a, colinear) = Basis::looking_at(v(0.0, 0.0, 1.0), v(0.0,1.0,0.0), true);
        assert!(!colinear);
        assert!(a.is_equal_approx(Basis::default()));
    }
}
