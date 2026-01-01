// Z80 calling convention
// Based on MSP430 conventions adapted for Z80's 8-bit registers
//
// The Z80 has limited registers: A, B, C, D, E, H, L (8-bit each)
// with BC, DE, HL as 16-bit register pairs.
//
// Arguments larger than 16 bits are passed by reference on the stack.

use rustc_abi::TyAbiInterface;

use crate::callconv::{ArgAbi, FnAbi};

// Z80 returns values in HL (16-bit) or A (8-bit)
// Larger values are returned by reference
fn classify_ret<Ty>(ret: &mut ArgAbi<'_, Ty>) {
    if ret.layout.is_aggregate() && ret.layout.size.bits() > 16 {
        ret.make_indirect();
    } else {
        ret.extend_integer_width_to(16);
    }
}

fn classify_arg<'a, Ty, C>(cx: &C, arg: &mut ArgAbi<'a, Ty>)
where
    Ty: TyAbiInterface<'a, C> + Copy,
{
    if arg.layout.pass_indirectly_in_non_rustic_abis(cx) {
        arg.make_indirect();
        return;
    }
    if arg.layout.is_aggregate() && arg.layout.size.bits() > 16 {
        arg.make_indirect();
    } else {
        arg.extend_integer_width_to(16);
    }
}

pub(crate) fn compute_abi_info<'a, Ty, C>(cx: &C, fn_abi: &mut FnAbi<'a, Ty>)
where
    Ty: TyAbiInterface<'a, C> + Copy,
{
    if !fn_abi.ret.is_ignore() {
        classify_ret(&mut fn_abi.ret);
    }

    for arg in fn_abi.args.iter_mut() {
        if arg.is_ignore() {
            continue;
        }
        classify_arg(cx, arg);
    }
}
