use crate::spec::{
    Arch, Cc, CodeModel, LinkerFlavor, Lld, LlvmAbi, Os, PanicStrategy, RelocModel, SanitizerSet, Target, TargetMetadata,
    TargetOptions,
};

pub(crate) fn target() -> Target {
    Target {
        data_layout: "e-m:e-p:64:64-i64:64-i128:128-n32:64-S128".into(),
        llvm_target: "riscv64".into(),
        metadata: TargetMetadata {
            description: None,
            tier: None,
            host_tools: None,
            std: None,
        },
        pointer_width: 64,
        arch: Arch::RiscV64,

        options: TargetOptions {
            os: Os::Zkvm,
            vendor: "zisk".into(),
            linker_flavor: LinkerFlavor::Gnu(Cc::No, Lld::Yes),
            linker: Some("rust-lld".into()),
            cpu: "generic-rv64".into(),
            // No `+a`: the guest is single-threaded (`singlethread` below), so
            // LLVM lowers every atomic to a plain load/op/store and drops fences
            // (src/llvm-patches/0002-riscv-zisk-single-thread-lower-atomics.patch).
            // `-C target-feature=+a` brings back the AMO / LR/SC instructions.
            max_atomic_width: Some(64),
            features: "+m,+zba,+zbb,+zbs,+zbkb,+zisk-dma".into(),
            llvm_abiname: LlvmAbi::Lp64,
            panic_strategy: PanicStrategy::Abort,
            relocation_model: RelocModel::Static,
            code_model: Some(CodeModel::Medium),
            emit_debug_gdb_scripts: false,
            eh_frame_header: false,
            supported_sanitizers: SanitizerSet::KERNELADDRESS,
            singlethread: true,
            ..Default::default()
        },
    }
}
