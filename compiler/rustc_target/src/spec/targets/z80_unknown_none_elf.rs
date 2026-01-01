// Z80 bare-metal target specification
//
// The Z80 is an 8-bit processor with 16-bit addressing, little-endian,
// no atomic instructions, and no hardware floating point.

use crate::spec::{Arch, Cc, LinkerFlavor, Lld, PanicStrategy, RelocModel, Target, TargetOptions};

pub(crate) fn target() -> Target {
    Target {
        arch: Arch::Z80,
        metadata: crate::spec::TargetMetadata {
            description: Some("Bare-metal Z80".into()),
            tier: Some(3),
            host_tools: Some(false),
            std: Some(false),
        },
        data_layout: "e-m:e-p:16:8-i16:8-i32:8-i64:8-n8:16".into(),
        llvm_target: "z80-unknown-unknown".into(),
        pointer_width: 16,
        options: TargetOptions {
            c_int_width: 16,
            exe_suffix: ".bin".into(),
            linker: Some("z80-unknown-elf-gcc".into()),
            linker_flavor: LinkerFlavor::Gnu(Cc::Yes, Lld::No),
            panic_strategy: PanicStrategy::Abort,
            max_atomic_width: Some(0),
            atomic_cas: false,
            relocation_model: RelocModel::Static,
            emit_debug_gdb_scripts: false,
            singlethread: true,
            eh_frame_header: false,
            no_builtins: true,  // Disable C compiler-builtins (no Z80 C compiler available)
            ..TargetOptions::default()
        },
    }
}
