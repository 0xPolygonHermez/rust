//@ needs-llvm-components: riscv
//! ZISK zkVM: `riscv64ima-zisk-zkvm-elf` has no A extension and is single-threaded,
//! so LLVM lowers atomics to plain loads and stores instead of `__atomic_*` libcalls
//! (`src/llvm-patches/0002-riscv-zisk-single-thread-lower-atomics.patch`), while
//! `-C target-feature=+a` keeps the AMO instructions. The lowering is decided per
//! function: under fat LTO a crate built with `+a` keeps its AMOs, and a dependency
//! built without A, merged into the same module, is still lowered.

use run_make_support::{llvm_objdump, rustc};

const TARGET: &str = "riscv64ima-zisk-zkvm-elf";

/// The disassembly of `name` in `dis`, up to the next blank line.
fn function<'a>(dis: &'a str, name: &str) -> &'a str {
    let start = dis.find(&format!("<{name}>:")).unwrap_or_else(|| panic!("no {name} in:\n{dis}"));
    let body = &dis[start..];
    &body[..body.find("\n\n").unwrap_or(body.len())]
}

fn assert_lowered(dis: &str, name: &str) {
    let body = function(dis, name);
    for insn in ["amo", "lr.", "sc.", "fence"] {
        assert!(!body.contains(insn), "{name} must not use `{insn}`:\n{body}");
    }
    assert!(body.contains("ld\t") && body.contains("sd\t"), "{name} must load and store:\n{body}");
}

fn assert_amo(dis: &str, name: &str) {
    let body = function(dis, name);
    assert!(body.contains("amoadd.d"), "{name} must use amoadd.d:\n{body}");
}

fn build_top(flags: &[&str], output: &str) -> String {
    let mut cmd = rustc();
    cmd.input("top.rs").target(TARGET).opt_level("3").extern_("dep", "libdep.rlib");
    for flag in flags {
        cmd.arg(flag);
    }
    cmd.output(output).run();
    let dis = llvm_objdump().disassemble().arg("--mattr=+a").input(output).run().stdout_utf8();
    assert!(!dis.contains("__atomic") && !dis.contains("__sync"), "no atomic libcalls:\n{dis}");
    dis
}

fn main() {
    rustc().input("dep.rs").target(TARGET).opt_level("3").arg("-Cembed-bitcode=yes").run();

    // Default: no A, every atomic is lowered.
    let dis = build_top(&[], "libtop_default.a");
    assert_lowered(&dis, "top_fetch_add");
    assert_lowered(&dis, "dep_fetch_add");

    // +a: the crate built with A keeps its AMO; the dependency built without it does not.
    let dis = build_top(&["-Ctarget-feature=+a"], "libtop_a.a");
    assert_amo(&dis, "top_fetch_add");
    assert_lowered(&dis, "dep_fetch_add");

    // +a under fat LTO: both functions end up in one module built with +a, and the
    // dependency's function, compiled without A, is still lowered.
    let dis = build_top(&["-Ctarget-feature=+a", "-Clto=fat"], "libtop_lto.a");
    assert_amo(&dis, "top_fetch_add");
    assert_lowered(&dis, "dep_fetch_add");
}
