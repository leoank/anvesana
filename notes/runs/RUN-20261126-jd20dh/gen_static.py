"""Writes a crate with the reorder-window test as `count` built-in functions (N = 1..count),
the build-time alternative EXP-20261126-j57a97 weighs against run-time generation."""
import pathlib, sys

root, count = pathlib.Path(sys.argv[1]), int(sys.argv[2])
(root / "src").mkdir(parents=True, exist_ok=True)
(root / "Cargo.toml").write_text(
    '[package]\nname = "robgen"\nversion = "0.0.0"\nedition = "2024"\n[lib]\npath = "src/lib.rs"\n[workspace]\n')
fns = []
for n in range(1, count + 1):
    fns.append(f'''#[unsafe(naked)]
pub unsafe extern "C" fn rob_{n}(_a: *const usize, _b: *const usize, _i: u64) {{
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept {n}", "nop", ".endr", "ldr x1, [x1]",
        ".rept {n}", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}}''')
table = ", ".join(f"rob_{n}" for n in range(1, count + 1))
fns.append(f"pub static ROB: [unsafe extern \"C\" fn(*const usize, *const usize, u64); {count}] = [{table}];")
(root / "src/lib.rs").write_text("\n".join(fns) + "\n")
