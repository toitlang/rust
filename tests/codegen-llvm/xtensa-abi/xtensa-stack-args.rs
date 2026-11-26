//@ add-minicore
//@ compile-flags: -Copt-level=3 -C no-prepopulate-passes --target xtensa-esp32-none-elf
//@ needs-llvm-components: xtensa

// Integers narrower than 32 bits that do not fit in a2-a7 are passed on the
// stack as direct, extended arguments, so that the whole stack word holds the
// extended value (esp-rs/rust#278). Wider scalars and aggregates stay byval.

#![feature(no_core, lang_items)]
#![crate_type = "lib"]
#![no_std]
#![no_core]

extern crate minicore;
use minicore::*;

// CHECK: define {{.*}}void @narrow_on_stack(i32 noundef %a, i32 noundef %b, i32 noundef %c, i32 noundef %d, i32 noundef %e, i32 noundef %f, i16 noundef zeroext %g, i8 noundef signext %h, i1 noundef zeroext %i, ptr {{.*}}byval([4 x i8]) align 4 {{.*}}%j, ptr {{.*}}byval([8 x i8]) align 8 {{.*}}%k)
#[no_mangle]
pub extern "C" fn narrow_on_stack(
    a: u32,
    b: u32,
    c: u32,
    d: u32,
    e: u32,
    f: u32,
    g: u16,
    h: i8,
    i: bool,
    j: u32,
    k: u64,
) {
}

// CHECK: define {{.*}}void @narrow_in_regs(i16 noundef zeroext %a, i8 noundef signext %b)
#[no_mangle]
pub extern "C" fn narrow_in_regs(a: u16, b: i8) {}

#[repr(C)]
pub struct Three {
    a: u8,
    b: u8,
    c: u8,
}

// CHECK: define {{.*}}void @aggregate_on_stack(i32 noundef %a, i32 noundef %b, i32 noundef %c, i32 noundef %d, i32 noundef %e, i32 noundef %f, ptr {{.*}}byval([3 x i8]) align 1 {{.*}}%g)
#[no_mangle]
pub extern "C" fn aggregate_on_stack(a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: Three) {}
