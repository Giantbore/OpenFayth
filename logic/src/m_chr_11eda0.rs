//! Empty stub and countdown loops that decrement a counter to zero.
use crate::prelude::*;

pub fn func_0011eda0(c: &mut Ctx) {
}

pub fn func_0011eda8(c: &mut Ctx, unused0: i32, arg1: i32, unused: u32) {
    let mut remaining = arg1;
    if remaining > 0 {
        loop {
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
}

pub fn func_0011edd8(c: &mut Ctx, a: i32, n: i32) {
    let mut remaining = n;
    if remaining > 0 {
        loop {
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
}

pub fn func_0011ee08(c: &mut Ctx, a: i32, n: i32) {
    func_0011edd8(c, a, n);
}

pub fn func_0011ee10(c: &mut Ctx, unused0: i32, arg1: i32) {
    let mut remaining = arg1;
    if remaining > 0 {
        loop {
            remaining = remaining.wrapping_sub(1);
            if remaining == 0 {
                break;
            }
        }
    }
}

game! {
    F_func_0011EDA0 => func_0011eda0();
    F_func_0011EDA8 => func_0011eda8(i32, i32, u32);
    F_func_0011EDD8 => func_0011edd8(i32, i32);
    F_func_0011EE08 => func_0011ee08(i32, i32);
    F_func_0011EE10 => func_0011ee10(i32, i32);
}
