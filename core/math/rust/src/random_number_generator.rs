//**************************************************************************
//  random_number_generator.rs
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

use crate::random_pcg::RandomPcg;
/// Original weighted selection (including fallbacks and one randf call even for all-zero weights).
pub fn choose_weighted(weights:&[f32],sample:f32)->i64{
    let mut sum=0.0f32;for &w in weights{sum+=w;}
    let mut remaining=sample*sum;
    for (i,&w) in weights.iter().enumerate(){remaining-=w;if remaining<0.0{return i as i64;}}
    weights.iter().rposition(|&w|w>0.0).map_or(-1,|i|i as i64)
}
#[no_mangle] pub unsafe extern "C" fn godot_random_number_generator_weighted(rng:*mut RandomPcg,weights:*const f32,count:usize)->i64{
    if rng.is_null() || weights.is_null() || count==0 || count>isize::MAX as usize/core::mem::size_of::<f32>(){return -1;}
    let weights=core::slice::from_raw_parts(weights,count);if weights.iter().any(|&w|w<0.0){return -1;}
    let sample=(*rng).randf();choose_weighted(weights,sample)
}
#[cfg(test)] mod tests{use super::*;#[test] fn selection(){assert_eq!(choose_weighted(&[0.0,2.0,0.0,1.0],0.0),1);assert_eq!(choose_weighted(&[0.0,2.0,0.0,1.0],1.0),3);assert_eq!(choose_weighted(&[0.0,0.0],0.5),-1);}}
