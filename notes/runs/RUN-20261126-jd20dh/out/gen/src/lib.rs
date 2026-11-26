#[unsafe(naked)]
pub unsafe extern "C" fn rob_1(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_2(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 2", "nop", ".endr", "ldr x1, [x1]",
        ".rept 2", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_3(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 3", "nop", ".endr", "ldr x1, [x1]",
        ".rept 3", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_4(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 4", "nop", ".endr", "ldr x1, [x1]",
        ".rept 4", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_5(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 5", "nop", ".endr", "ldr x1, [x1]",
        ".rept 5", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_6(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 6", "nop", ".endr", "ldr x1, [x1]",
        ".rept 6", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_7(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 7", "nop", ".endr", "ldr x1, [x1]",
        ".rept 7", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_8(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 8", "nop", ".endr", "ldr x1, [x1]",
        ".rept 8", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_9(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 9", "nop", ".endr", "ldr x1, [x1]",
        ".rept 9", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_10(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 10", "nop", ".endr", "ldr x1, [x1]",
        ".rept 10", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_11(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 11", "nop", ".endr", "ldr x1, [x1]",
        ".rept 11", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_12(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 12", "nop", ".endr", "ldr x1, [x1]",
        ".rept 12", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_13(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 13", "nop", ".endr", "ldr x1, [x1]",
        ".rept 13", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_14(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 14", "nop", ".endr", "ldr x1, [x1]",
        ".rept 14", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_15(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 15", "nop", ".endr", "ldr x1, [x1]",
        ".rept 15", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_16(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 16", "nop", ".endr", "ldr x1, [x1]",
        ".rept 16", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_17(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 17", "nop", ".endr", "ldr x1, [x1]",
        ".rept 17", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_18(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 18", "nop", ".endr", "ldr x1, [x1]",
        ".rept 18", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_19(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 19", "nop", ".endr", "ldr x1, [x1]",
        ".rept 19", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_20(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 20", "nop", ".endr", "ldr x1, [x1]",
        ".rept 20", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_21(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 21", "nop", ".endr", "ldr x1, [x1]",
        ".rept 21", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_22(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 22", "nop", ".endr", "ldr x1, [x1]",
        ".rept 22", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_23(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 23", "nop", ".endr", "ldr x1, [x1]",
        ".rept 23", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_24(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 24", "nop", ".endr", "ldr x1, [x1]",
        ".rept 24", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_25(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 25", "nop", ".endr", "ldr x1, [x1]",
        ".rept 25", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_26(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 26", "nop", ".endr", "ldr x1, [x1]",
        ".rept 26", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_27(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 27", "nop", ".endr", "ldr x1, [x1]",
        ".rept 27", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_28(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 28", "nop", ".endr", "ldr x1, [x1]",
        ".rept 28", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_29(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 29", "nop", ".endr", "ldr x1, [x1]",
        ".rept 29", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_30(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 30", "nop", ".endr", "ldr x1, [x1]",
        ".rept 30", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_31(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 31", "nop", ".endr", "ldr x1, [x1]",
        ".rept 31", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_32(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 32", "nop", ".endr", "ldr x1, [x1]",
        ".rept 32", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_33(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 33", "nop", ".endr", "ldr x1, [x1]",
        ".rept 33", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_34(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 34", "nop", ".endr", "ldr x1, [x1]",
        ".rept 34", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_35(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 35", "nop", ".endr", "ldr x1, [x1]",
        ".rept 35", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_36(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 36", "nop", ".endr", "ldr x1, [x1]",
        ".rept 36", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_37(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 37", "nop", ".endr", "ldr x1, [x1]",
        ".rept 37", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_38(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 38", "nop", ".endr", "ldr x1, [x1]",
        ".rept 38", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_39(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 39", "nop", ".endr", "ldr x1, [x1]",
        ".rept 39", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_40(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 40", "nop", ".endr", "ldr x1, [x1]",
        ".rept 40", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_41(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 41", "nop", ".endr", "ldr x1, [x1]",
        ".rept 41", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_42(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 42", "nop", ".endr", "ldr x1, [x1]",
        ".rept 42", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_43(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 43", "nop", ".endr", "ldr x1, [x1]",
        ".rept 43", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_44(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 44", "nop", ".endr", "ldr x1, [x1]",
        ".rept 44", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_45(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 45", "nop", ".endr", "ldr x1, [x1]",
        ".rept 45", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_46(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 46", "nop", ".endr", "ldr x1, [x1]",
        ".rept 46", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_47(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 47", "nop", ".endr", "ldr x1, [x1]",
        ".rept 47", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_48(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 48", "nop", ".endr", "ldr x1, [x1]",
        ".rept 48", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_49(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 49", "nop", ".endr", "ldr x1, [x1]",
        ".rept 49", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_50(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 50", "nop", ".endr", "ldr x1, [x1]",
        ".rept 50", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_51(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 51", "nop", ".endr", "ldr x1, [x1]",
        ".rept 51", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_52(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 52", "nop", ".endr", "ldr x1, [x1]",
        ".rept 52", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_53(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 53", "nop", ".endr", "ldr x1, [x1]",
        ".rept 53", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_54(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 54", "nop", ".endr", "ldr x1, [x1]",
        ".rept 54", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_55(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 55", "nop", ".endr", "ldr x1, [x1]",
        ".rept 55", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_56(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 56", "nop", ".endr", "ldr x1, [x1]",
        ".rept 56", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_57(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 57", "nop", ".endr", "ldr x1, [x1]",
        ".rept 57", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_58(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 58", "nop", ".endr", "ldr x1, [x1]",
        ".rept 58", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_59(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 59", "nop", ".endr", "ldr x1, [x1]",
        ".rept 59", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_60(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 60", "nop", ".endr", "ldr x1, [x1]",
        ".rept 60", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_61(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 61", "nop", ".endr", "ldr x1, [x1]",
        ".rept 61", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_62(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 62", "nop", ".endr", "ldr x1, [x1]",
        ".rept 62", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_63(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 63", "nop", ".endr", "ldr x1, [x1]",
        ".rept 63", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_64(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 64", "nop", ".endr", "ldr x1, [x1]",
        ".rept 64", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_65(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 65", "nop", ".endr", "ldr x1, [x1]",
        ".rept 65", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_66(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 66", "nop", ".endr", "ldr x1, [x1]",
        ".rept 66", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_67(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 67", "nop", ".endr", "ldr x1, [x1]",
        ".rept 67", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_68(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 68", "nop", ".endr", "ldr x1, [x1]",
        ".rept 68", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_69(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 69", "nop", ".endr", "ldr x1, [x1]",
        ".rept 69", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_70(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 70", "nop", ".endr", "ldr x1, [x1]",
        ".rept 70", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_71(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 71", "nop", ".endr", "ldr x1, [x1]",
        ".rept 71", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_72(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 72", "nop", ".endr", "ldr x1, [x1]",
        ".rept 72", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_73(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 73", "nop", ".endr", "ldr x1, [x1]",
        ".rept 73", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_74(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 74", "nop", ".endr", "ldr x1, [x1]",
        ".rept 74", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_75(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 75", "nop", ".endr", "ldr x1, [x1]",
        ".rept 75", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_76(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 76", "nop", ".endr", "ldr x1, [x1]",
        ".rept 76", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_77(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 77", "nop", ".endr", "ldr x1, [x1]",
        ".rept 77", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_78(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 78", "nop", ".endr", "ldr x1, [x1]",
        ".rept 78", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_79(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 79", "nop", ".endr", "ldr x1, [x1]",
        ".rept 79", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_80(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 80", "nop", ".endr", "ldr x1, [x1]",
        ".rept 80", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_81(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 81", "nop", ".endr", "ldr x1, [x1]",
        ".rept 81", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_82(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 82", "nop", ".endr", "ldr x1, [x1]",
        ".rept 82", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_83(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 83", "nop", ".endr", "ldr x1, [x1]",
        ".rept 83", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_84(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 84", "nop", ".endr", "ldr x1, [x1]",
        ".rept 84", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_85(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 85", "nop", ".endr", "ldr x1, [x1]",
        ".rept 85", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_86(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 86", "nop", ".endr", "ldr x1, [x1]",
        ".rept 86", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_87(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 87", "nop", ".endr", "ldr x1, [x1]",
        ".rept 87", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_88(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 88", "nop", ".endr", "ldr x1, [x1]",
        ".rept 88", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_89(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 89", "nop", ".endr", "ldr x1, [x1]",
        ".rept 89", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_90(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 90", "nop", ".endr", "ldr x1, [x1]",
        ".rept 90", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_91(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 91", "nop", ".endr", "ldr x1, [x1]",
        ".rept 91", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_92(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 92", "nop", ".endr", "ldr x1, [x1]",
        ".rept 92", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_93(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 93", "nop", ".endr", "ldr x1, [x1]",
        ".rept 93", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_94(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 94", "nop", ".endr", "ldr x1, [x1]",
        ".rept 94", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_95(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 95", "nop", ".endr", "ldr x1, [x1]",
        ".rept 95", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_96(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 96", "nop", ".endr", "ldr x1, [x1]",
        ".rept 96", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_97(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 97", "nop", ".endr", "ldr x1, [x1]",
        ".rept 97", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_98(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 98", "nop", ".endr", "ldr x1, [x1]",
        ".rept 98", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_99(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 99", "nop", ".endr", "ldr x1, [x1]",
        ".rept 99", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_100(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 100", "nop", ".endr", "ldr x1, [x1]",
        ".rept 100", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_101(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 101", "nop", ".endr", "ldr x1, [x1]",
        ".rept 101", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_102(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 102", "nop", ".endr", "ldr x1, [x1]",
        ".rept 102", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_103(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 103", "nop", ".endr", "ldr x1, [x1]",
        ".rept 103", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_104(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 104", "nop", ".endr", "ldr x1, [x1]",
        ".rept 104", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_105(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 105", "nop", ".endr", "ldr x1, [x1]",
        ".rept 105", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_106(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 106", "nop", ".endr", "ldr x1, [x1]",
        ".rept 106", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_107(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 107", "nop", ".endr", "ldr x1, [x1]",
        ".rept 107", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_108(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 108", "nop", ".endr", "ldr x1, [x1]",
        ".rept 108", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_109(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 109", "nop", ".endr", "ldr x1, [x1]",
        ".rept 109", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_110(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 110", "nop", ".endr", "ldr x1, [x1]",
        ".rept 110", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_111(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 111", "nop", ".endr", "ldr x1, [x1]",
        ".rept 111", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_112(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 112", "nop", ".endr", "ldr x1, [x1]",
        ".rept 112", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_113(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 113", "nop", ".endr", "ldr x1, [x1]",
        ".rept 113", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_114(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 114", "nop", ".endr", "ldr x1, [x1]",
        ".rept 114", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_115(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 115", "nop", ".endr", "ldr x1, [x1]",
        ".rept 115", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_116(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 116", "nop", ".endr", "ldr x1, [x1]",
        ".rept 116", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_117(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 117", "nop", ".endr", "ldr x1, [x1]",
        ".rept 117", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_118(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 118", "nop", ".endr", "ldr x1, [x1]",
        ".rept 118", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_119(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 119", "nop", ".endr", "ldr x1, [x1]",
        ".rept 119", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_120(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 120", "nop", ".endr", "ldr x1, [x1]",
        ".rept 120", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_121(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 121", "nop", ".endr", "ldr x1, [x1]",
        ".rept 121", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_122(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 122", "nop", ".endr", "ldr x1, [x1]",
        ".rept 122", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_123(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 123", "nop", ".endr", "ldr x1, [x1]",
        ".rept 123", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_124(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 124", "nop", ".endr", "ldr x1, [x1]",
        ".rept 124", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_125(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 125", "nop", ".endr", "ldr x1, [x1]",
        ".rept 125", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_126(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 126", "nop", ".endr", "ldr x1, [x1]",
        ".rept 126", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_127(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 127", "nop", ".endr", "ldr x1, [x1]",
        ".rept 127", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_128(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 128", "nop", ".endr", "ldr x1, [x1]",
        ".rept 128", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_129(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 129", "nop", ".endr", "ldr x1, [x1]",
        ".rept 129", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_130(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 130", "nop", ".endr", "ldr x1, [x1]",
        ".rept 130", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_131(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 131", "nop", ".endr", "ldr x1, [x1]",
        ".rept 131", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_132(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 132", "nop", ".endr", "ldr x1, [x1]",
        ".rept 132", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_133(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 133", "nop", ".endr", "ldr x1, [x1]",
        ".rept 133", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_134(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 134", "nop", ".endr", "ldr x1, [x1]",
        ".rept 134", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_135(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 135", "nop", ".endr", "ldr x1, [x1]",
        ".rept 135", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_136(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 136", "nop", ".endr", "ldr x1, [x1]",
        ".rept 136", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_137(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 137", "nop", ".endr", "ldr x1, [x1]",
        ".rept 137", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_138(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 138", "nop", ".endr", "ldr x1, [x1]",
        ".rept 138", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_139(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 139", "nop", ".endr", "ldr x1, [x1]",
        ".rept 139", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_140(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 140", "nop", ".endr", "ldr x1, [x1]",
        ".rept 140", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_141(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 141", "nop", ".endr", "ldr x1, [x1]",
        ".rept 141", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_142(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 142", "nop", ".endr", "ldr x1, [x1]",
        ".rept 142", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_143(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 143", "nop", ".endr", "ldr x1, [x1]",
        ".rept 143", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_144(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 144", "nop", ".endr", "ldr x1, [x1]",
        ".rept 144", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_145(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 145", "nop", ".endr", "ldr x1, [x1]",
        ".rept 145", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_146(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 146", "nop", ".endr", "ldr x1, [x1]",
        ".rept 146", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_147(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 147", "nop", ".endr", "ldr x1, [x1]",
        ".rept 147", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_148(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 148", "nop", ".endr", "ldr x1, [x1]",
        ".rept 148", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_149(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 149", "nop", ".endr", "ldr x1, [x1]",
        ".rept 149", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_150(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 150", "nop", ".endr", "ldr x1, [x1]",
        ".rept 150", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_151(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 151", "nop", ".endr", "ldr x1, [x1]",
        ".rept 151", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_152(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 152", "nop", ".endr", "ldr x1, [x1]",
        ".rept 152", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_153(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 153", "nop", ".endr", "ldr x1, [x1]",
        ".rept 153", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_154(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 154", "nop", ".endr", "ldr x1, [x1]",
        ".rept 154", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_155(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 155", "nop", ".endr", "ldr x1, [x1]",
        ".rept 155", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_156(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 156", "nop", ".endr", "ldr x1, [x1]",
        ".rept 156", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_157(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 157", "nop", ".endr", "ldr x1, [x1]",
        ".rept 157", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_158(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 158", "nop", ".endr", "ldr x1, [x1]",
        ".rept 158", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_159(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 159", "nop", ".endr", "ldr x1, [x1]",
        ".rept 159", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_160(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 160", "nop", ".endr", "ldr x1, [x1]",
        ".rept 160", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_161(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 161", "nop", ".endr", "ldr x1, [x1]",
        ".rept 161", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_162(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 162", "nop", ".endr", "ldr x1, [x1]",
        ".rept 162", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_163(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 163", "nop", ".endr", "ldr x1, [x1]",
        ".rept 163", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_164(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 164", "nop", ".endr", "ldr x1, [x1]",
        ".rept 164", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_165(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 165", "nop", ".endr", "ldr x1, [x1]",
        ".rept 165", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_166(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 166", "nop", ".endr", "ldr x1, [x1]",
        ".rept 166", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_167(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 167", "nop", ".endr", "ldr x1, [x1]",
        ".rept 167", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_168(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 168", "nop", ".endr", "ldr x1, [x1]",
        ".rept 168", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_169(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 169", "nop", ".endr", "ldr x1, [x1]",
        ".rept 169", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_170(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 170", "nop", ".endr", "ldr x1, [x1]",
        ".rept 170", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_171(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 171", "nop", ".endr", "ldr x1, [x1]",
        ".rept 171", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_172(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 172", "nop", ".endr", "ldr x1, [x1]",
        ".rept 172", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_173(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 173", "nop", ".endr", "ldr x1, [x1]",
        ".rept 173", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_174(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 174", "nop", ".endr", "ldr x1, [x1]",
        ".rept 174", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_175(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 175", "nop", ".endr", "ldr x1, [x1]",
        ".rept 175", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_176(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 176", "nop", ".endr", "ldr x1, [x1]",
        ".rept 176", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_177(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 177", "nop", ".endr", "ldr x1, [x1]",
        ".rept 177", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_178(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 178", "nop", ".endr", "ldr x1, [x1]",
        ".rept 178", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_179(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 179", "nop", ".endr", "ldr x1, [x1]",
        ".rept 179", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_180(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 180", "nop", ".endr", "ldr x1, [x1]",
        ".rept 180", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_181(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 181", "nop", ".endr", "ldr x1, [x1]",
        ".rept 181", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_182(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 182", "nop", ".endr", "ldr x1, [x1]",
        ".rept 182", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_183(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 183", "nop", ".endr", "ldr x1, [x1]",
        ".rept 183", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_184(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 184", "nop", ".endr", "ldr x1, [x1]",
        ".rept 184", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_185(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 185", "nop", ".endr", "ldr x1, [x1]",
        ".rept 185", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_186(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 186", "nop", ".endr", "ldr x1, [x1]",
        ".rept 186", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_187(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 187", "nop", ".endr", "ldr x1, [x1]",
        ".rept 187", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_188(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 188", "nop", ".endr", "ldr x1, [x1]",
        ".rept 188", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_189(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 189", "nop", ".endr", "ldr x1, [x1]",
        ".rept 189", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_190(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 190", "nop", ".endr", "ldr x1, [x1]",
        ".rept 190", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_191(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 191", "nop", ".endr", "ldr x1, [x1]",
        ".rept 191", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_192(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 192", "nop", ".endr", "ldr x1, [x1]",
        ".rept 192", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_193(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 193", "nop", ".endr", "ldr x1, [x1]",
        ".rept 193", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_194(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 194", "nop", ".endr", "ldr x1, [x1]",
        ".rept 194", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_195(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 195", "nop", ".endr", "ldr x1, [x1]",
        ".rept 195", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_196(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 196", "nop", ".endr", "ldr x1, [x1]",
        ".rept 196", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_197(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 197", "nop", ".endr", "ldr x1, [x1]",
        ".rept 197", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_198(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 198", "nop", ".endr", "ldr x1, [x1]",
        ".rept 198", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_199(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 199", "nop", ".endr", "ldr x1, [x1]",
        ".rept 199", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_200(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 200", "nop", ".endr", "ldr x1, [x1]",
        ".rept 200", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_201(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 201", "nop", ".endr", "ldr x1, [x1]",
        ".rept 201", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_202(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 202", "nop", ".endr", "ldr x1, [x1]",
        ".rept 202", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_203(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 203", "nop", ".endr", "ldr x1, [x1]",
        ".rept 203", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_204(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 204", "nop", ".endr", "ldr x1, [x1]",
        ".rept 204", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_205(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 205", "nop", ".endr", "ldr x1, [x1]",
        ".rept 205", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_206(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 206", "nop", ".endr", "ldr x1, [x1]",
        ".rept 206", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_207(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 207", "nop", ".endr", "ldr x1, [x1]",
        ".rept 207", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_208(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 208", "nop", ".endr", "ldr x1, [x1]",
        ".rept 208", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_209(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 209", "nop", ".endr", "ldr x1, [x1]",
        ".rept 209", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_210(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 210", "nop", ".endr", "ldr x1, [x1]",
        ".rept 210", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_211(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 211", "nop", ".endr", "ldr x1, [x1]",
        ".rept 211", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_212(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 212", "nop", ".endr", "ldr x1, [x1]",
        ".rept 212", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_213(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 213", "nop", ".endr", "ldr x1, [x1]",
        ".rept 213", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_214(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 214", "nop", ".endr", "ldr x1, [x1]",
        ".rept 214", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_215(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 215", "nop", ".endr", "ldr x1, [x1]",
        ".rept 215", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_216(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 216", "nop", ".endr", "ldr x1, [x1]",
        ".rept 216", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_217(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 217", "nop", ".endr", "ldr x1, [x1]",
        ".rept 217", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_218(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 218", "nop", ".endr", "ldr x1, [x1]",
        ".rept 218", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_219(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 219", "nop", ".endr", "ldr x1, [x1]",
        ".rept 219", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_220(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 220", "nop", ".endr", "ldr x1, [x1]",
        ".rept 220", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_221(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 221", "nop", ".endr", "ldr x1, [x1]",
        ".rept 221", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_222(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 222", "nop", ".endr", "ldr x1, [x1]",
        ".rept 222", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_223(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 223", "nop", ".endr", "ldr x1, [x1]",
        ".rept 223", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_224(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 224", "nop", ".endr", "ldr x1, [x1]",
        ".rept 224", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_225(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 225", "nop", ".endr", "ldr x1, [x1]",
        ".rept 225", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_226(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 226", "nop", ".endr", "ldr x1, [x1]",
        ".rept 226", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_227(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 227", "nop", ".endr", "ldr x1, [x1]",
        ".rept 227", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_228(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 228", "nop", ".endr", "ldr x1, [x1]",
        ".rept 228", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_229(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 229", "nop", ".endr", "ldr x1, [x1]",
        ".rept 229", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_230(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 230", "nop", ".endr", "ldr x1, [x1]",
        ".rept 230", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_231(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 231", "nop", ".endr", "ldr x1, [x1]",
        ".rept 231", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_232(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 232", "nop", ".endr", "ldr x1, [x1]",
        ".rept 232", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_233(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 233", "nop", ".endr", "ldr x1, [x1]",
        ".rept 233", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_234(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 234", "nop", ".endr", "ldr x1, [x1]",
        ".rept 234", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_235(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 235", "nop", ".endr", "ldr x1, [x1]",
        ".rept 235", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_236(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 236", "nop", ".endr", "ldr x1, [x1]",
        ".rept 236", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_237(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 237", "nop", ".endr", "ldr x1, [x1]",
        ".rept 237", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_238(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 238", "nop", ".endr", "ldr x1, [x1]",
        ".rept 238", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_239(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 239", "nop", ".endr", "ldr x1, [x1]",
        ".rept 239", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_240(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 240", "nop", ".endr", "ldr x1, [x1]",
        ".rept 240", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_241(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 241", "nop", ".endr", "ldr x1, [x1]",
        ".rept 241", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_242(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 242", "nop", ".endr", "ldr x1, [x1]",
        ".rept 242", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_243(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 243", "nop", ".endr", "ldr x1, [x1]",
        ".rept 243", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_244(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 244", "nop", ".endr", "ldr x1, [x1]",
        ".rept 244", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_245(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 245", "nop", ".endr", "ldr x1, [x1]",
        ".rept 245", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_246(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 246", "nop", ".endr", "ldr x1, [x1]",
        ".rept 246", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_247(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 247", "nop", ".endr", "ldr x1, [x1]",
        ".rept 247", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_248(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 248", "nop", ".endr", "ldr x1, [x1]",
        ".rept 248", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_249(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 249", "nop", ".endr", "ldr x1, [x1]",
        ".rept 249", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_250(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 250", "nop", ".endr", "ldr x1, [x1]",
        ".rept 250", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_251(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 251", "nop", ".endr", "ldr x1, [x1]",
        ".rept 251", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_252(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 252", "nop", ".endr", "ldr x1, [x1]",
        ".rept 252", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_253(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 253", "nop", ".endr", "ldr x1, [x1]",
        ".rept 253", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_254(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 254", "nop", ".endr", "ldr x1, [x1]",
        ".rept 254", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_255(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 255", "nop", ".endr", "ldr x1, [x1]",
        ".rept 255", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_256(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 256", "nop", ".endr", "ldr x1, [x1]",
        ".rept 256", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_257(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 257", "nop", ".endr", "ldr x1, [x1]",
        ".rept 257", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_258(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 258", "nop", ".endr", "ldr x1, [x1]",
        ".rept 258", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_259(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 259", "nop", ".endr", "ldr x1, [x1]",
        ".rept 259", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_260(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 260", "nop", ".endr", "ldr x1, [x1]",
        ".rept 260", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_261(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 261", "nop", ".endr", "ldr x1, [x1]",
        ".rept 261", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_262(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 262", "nop", ".endr", "ldr x1, [x1]",
        ".rept 262", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_263(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 263", "nop", ".endr", "ldr x1, [x1]",
        ".rept 263", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_264(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 264", "nop", ".endr", "ldr x1, [x1]",
        ".rept 264", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_265(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 265", "nop", ".endr", "ldr x1, [x1]",
        ".rept 265", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_266(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 266", "nop", ".endr", "ldr x1, [x1]",
        ".rept 266", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_267(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 267", "nop", ".endr", "ldr x1, [x1]",
        ".rept 267", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_268(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 268", "nop", ".endr", "ldr x1, [x1]",
        ".rept 268", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_269(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 269", "nop", ".endr", "ldr x1, [x1]",
        ".rept 269", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_270(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 270", "nop", ".endr", "ldr x1, [x1]",
        ".rept 270", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_271(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 271", "nop", ".endr", "ldr x1, [x1]",
        ".rept 271", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_272(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 272", "nop", ".endr", "ldr x1, [x1]",
        ".rept 272", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_273(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 273", "nop", ".endr", "ldr x1, [x1]",
        ".rept 273", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_274(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 274", "nop", ".endr", "ldr x1, [x1]",
        ".rept 274", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_275(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 275", "nop", ".endr", "ldr x1, [x1]",
        ".rept 275", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_276(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 276", "nop", ".endr", "ldr x1, [x1]",
        ".rept 276", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_277(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 277", "nop", ".endr", "ldr x1, [x1]",
        ".rept 277", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_278(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 278", "nop", ".endr", "ldr x1, [x1]",
        ".rept 278", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_279(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 279", "nop", ".endr", "ldr x1, [x1]",
        ".rept 279", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_280(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 280", "nop", ".endr", "ldr x1, [x1]",
        ".rept 280", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_281(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 281", "nop", ".endr", "ldr x1, [x1]",
        ".rept 281", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_282(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 282", "nop", ".endr", "ldr x1, [x1]",
        ".rept 282", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_283(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 283", "nop", ".endr", "ldr x1, [x1]",
        ".rept 283", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_284(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 284", "nop", ".endr", "ldr x1, [x1]",
        ".rept 284", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_285(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 285", "nop", ".endr", "ldr x1, [x1]",
        ".rept 285", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_286(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 286", "nop", ".endr", "ldr x1, [x1]",
        ".rept 286", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_287(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 287", "nop", ".endr", "ldr x1, [x1]",
        ".rept 287", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_288(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 288", "nop", ".endr", "ldr x1, [x1]",
        ".rept 288", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_289(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 289", "nop", ".endr", "ldr x1, [x1]",
        ".rept 289", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_290(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 290", "nop", ".endr", "ldr x1, [x1]",
        ".rept 290", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_291(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 291", "nop", ".endr", "ldr x1, [x1]",
        ".rept 291", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_292(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 292", "nop", ".endr", "ldr x1, [x1]",
        ".rept 292", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_293(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 293", "nop", ".endr", "ldr x1, [x1]",
        ".rept 293", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_294(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 294", "nop", ".endr", "ldr x1, [x1]",
        ".rept 294", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_295(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 295", "nop", ".endr", "ldr x1, [x1]",
        ".rept 295", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_296(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 296", "nop", ".endr", "ldr x1, [x1]",
        ".rept 296", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_297(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 297", "nop", ".endr", "ldr x1, [x1]",
        ".rept 297", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_298(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 298", "nop", ".endr", "ldr x1, [x1]",
        ".rept 298", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_299(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 299", "nop", ".endr", "ldr x1, [x1]",
        ".rept 299", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_300(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 300", "nop", ".endr", "ldr x1, [x1]",
        ".rept 300", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_301(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 301", "nop", ".endr", "ldr x1, [x1]",
        ".rept 301", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_302(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 302", "nop", ".endr", "ldr x1, [x1]",
        ".rept 302", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_303(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 303", "nop", ".endr", "ldr x1, [x1]",
        ".rept 303", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_304(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 304", "nop", ".endr", "ldr x1, [x1]",
        ".rept 304", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_305(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 305", "nop", ".endr", "ldr x1, [x1]",
        ".rept 305", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_306(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 306", "nop", ".endr", "ldr x1, [x1]",
        ".rept 306", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_307(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 307", "nop", ".endr", "ldr x1, [x1]",
        ".rept 307", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_308(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 308", "nop", ".endr", "ldr x1, [x1]",
        ".rept 308", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_309(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 309", "nop", ".endr", "ldr x1, [x1]",
        ".rept 309", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_310(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 310", "nop", ".endr", "ldr x1, [x1]",
        ".rept 310", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_311(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 311", "nop", ".endr", "ldr x1, [x1]",
        ".rept 311", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_312(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 312", "nop", ".endr", "ldr x1, [x1]",
        ".rept 312", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_313(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 313", "nop", ".endr", "ldr x1, [x1]",
        ".rept 313", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_314(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 314", "nop", ".endr", "ldr x1, [x1]",
        ".rept 314", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_315(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 315", "nop", ".endr", "ldr x1, [x1]",
        ".rept 315", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_316(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 316", "nop", ".endr", "ldr x1, [x1]",
        ".rept 316", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_317(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 317", "nop", ".endr", "ldr x1, [x1]",
        ".rept 317", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_318(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 318", "nop", ".endr", "ldr x1, [x1]",
        ".rept 318", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_319(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 319", "nop", ".endr", "ldr x1, [x1]",
        ".rept 319", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_320(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 320", "nop", ".endr", "ldr x1, [x1]",
        ".rept 320", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_321(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 321", "nop", ".endr", "ldr x1, [x1]",
        ".rept 321", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_322(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 322", "nop", ".endr", "ldr x1, [x1]",
        ".rept 322", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_323(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 323", "nop", ".endr", "ldr x1, [x1]",
        ".rept 323", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_324(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 324", "nop", ".endr", "ldr x1, [x1]",
        ".rept 324", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_325(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 325", "nop", ".endr", "ldr x1, [x1]",
        ".rept 325", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_326(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 326", "nop", ".endr", "ldr x1, [x1]",
        ".rept 326", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_327(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 327", "nop", ".endr", "ldr x1, [x1]",
        ".rept 327", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_328(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 328", "nop", ".endr", "ldr x1, [x1]",
        ".rept 328", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_329(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 329", "nop", ".endr", "ldr x1, [x1]",
        ".rept 329", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_330(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 330", "nop", ".endr", "ldr x1, [x1]",
        ".rept 330", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_331(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 331", "nop", ".endr", "ldr x1, [x1]",
        ".rept 331", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_332(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 332", "nop", ".endr", "ldr x1, [x1]",
        ".rept 332", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_333(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 333", "nop", ".endr", "ldr x1, [x1]",
        ".rept 333", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_334(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 334", "nop", ".endr", "ldr x1, [x1]",
        ".rept 334", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_335(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 335", "nop", ".endr", "ldr x1, [x1]",
        ".rept 335", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_336(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 336", "nop", ".endr", "ldr x1, [x1]",
        ".rept 336", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_337(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 337", "nop", ".endr", "ldr x1, [x1]",
        ".rept 337", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_338(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 338", "nop", ".endr", "ldr x1, [x1]",
        ".rept 338", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_339(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 339", "nop", ".endr", "ldr x1, [x1]",
        ".rept 339", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_340(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 340", "nop", ".endr", "ldr x1, [x1]",
        ".rept 340", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_341(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 341", "nop", ".endr", "ldr x1, [x1]",
        ".rept 341", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_342(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 342", "nop", ".endr", "ldr x1, [x1]",
        ".rept 342", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_343(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 343", "nop", ".endr", "ldr x1, [x1]",
        ".rept 343", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_344(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 344", "nop", ".endr", "ldr x1, [x1]",
        ".rept 344", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_345(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 345", "nop", ".endr", "ldr x1, [x1]",
        ".rept 345", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_346(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 346", "nop", ".endr", "ldr x1, [x1]",
        ".rept 346", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_347(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 347", "nop", ".endr", "ldr x1, [x1]",
        ".rept 347", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_348(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 348", "nop", ".endr", "ldr x1, [x1]",
        ".rept 348", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_349(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 349", "nop", ".endr", "ldr x1, [x1]",
        ".rept 349", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_350(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 350", "nop", ".endr", "ldr x1, [x1]",
        ".rept 350", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_351(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 351", "nop", ".endr", "ldr x1, [x1]",
        ".rept 351", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_352(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 352", "nop", ".endr", "ldr x1, [x1]",
        ".rept 352", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_353(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 353", "nop", ".endr", "ldr x1, [x1]",
        ".rept 353", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_354(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 354", "nop", ".endr", "ldr x1, [x1]",
        ".rept 354", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_355(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 355", "nop", ".endr", "ldr x1, [x1]",
        ".rept 355", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_356(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 356", "nop", ".endr", "ldr x1, [x1]",
        ".rept 356", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_357(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 357", "nop", ".endr", "ldr x1, [x1]",
        ".rept 357", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_358(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 358", "nop", ".endr", "ldr x1, [x1]",
        ".rept 358", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_359(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 359", "nop", ".endr", "ldr x1, [x1]",
        ".rept 359", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_360(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 360", "nop", ".endr", "ldr x1, [x1]",
        ".rept 360", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_361(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 361", "nop", ".endr", "ldr x1, [x1]",
        ".rept 361", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_362(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 362", "nop", ".endr", "ldr x1, [x1]",
        ".rept 362", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_363(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 363", "nop", ".endr", "ldr x1, [x1]",
        ".rept 363", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_364(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 364", "nop", ".endr", "ldr x1, [x1]",
        ".rept 364", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_365(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 365", "nop", ".endr", "ldr x1, [x1]",
        ".rept 365", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_366(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 366", "nop", ".endr", "ldr x1, [x1]",
        ".rept 366", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_367(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 367", "nop", ".endr", "ldr x1, [x1]",
        ".rept 367", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_368(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 368", "nop", ".endr", "ldr x1, [x1]",
        ".rept 368", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_369(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 369", "nop", ".endr", "ldr x1, [x1]",
        ".rept 369", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_370(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 370", "nop", ".endr", "ldr x1, [x1]",
        ".rept 370", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_371(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 371", "nop", ".endr", "ldr x1, [x1]",
        ".rept 371", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_372(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 372", "nop", ".endr", "ldr x1, [x1]",
        ".rept 372", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_373(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 373", "nop", ".endr", "ldr x1, [x1]",
        ".rept 373", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_374(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 374", "nop", ".endr", "ldr x1, [x1]",
        ".rept 374", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_375(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 375", "nop", ".endr", "ldr x1, [x1]",
        ".rept 375", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_376(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 376", "nop", ".endr", "ldr x1, [x1]",
        ".rept 376", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_377(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 377", "nop", ".endr", "ldr x1, [x1]",
        ".rept 377", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_378(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 378", "nop", ".endr", "ldr x1, [x1]",
        ".rept 378", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_379(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 379", "nop", ".endr", "ldr x1, [x1]",
        ".rept 379", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_380(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 380", "nop", ".endr", "ldr x1, [x1]",
        ".rept 380", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_381(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 381", "nop", ".endr", "ldr x1, [x1]",
        ".rept 381", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_382(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 382", "nop", ".endr", "ldr x1, [x1]",
        ".rept 382", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_383(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 383", "nop", ".endr", "ldr x1, [x1]",
        ".rept 383", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_384(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 384", "nop", ".endr", "ldr x1, [x1]",
        ".rept 384", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_385(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 385", "nop", ".endr", "ldr x1, [x1]",
        ".rept 385", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_386(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 386", "nop", ".endr", "ldr x1, [x1]",
        ".rept 386", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_387(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 387", "nop", ".endr", "ldr x1, [x1]",
        ".rept 387", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_388(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 388", "nop", ".endr", "ldr x1, [x1]",
        ".rept 388", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_389(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 389", "nop", ".endr", "ldr x1, [x1]",
        ".rept 389", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_390(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 390", "nop", ".endr", "ldr x1, [x1]",
        ".rept 390", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_391(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 391", "nop", ".endr", "ldr x1, [x1]",
        ".rept 391", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_392(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 392", "nop", ".endr", "ldr x1, [x1]",
        ".rept 392", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_393(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 393", "nop", ".endr", "ldr x1, [x1]",
        ".rept 393", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_394(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 394", "nop", ".endr", "ldr x1, [x1]",
        ".rept 394", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_395(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 395", "nop", ".endr", "ldr x1, [x1]",
        ".rept 395", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_396(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 396", "nop", ".endr", "ldr x1, [x1]",
        ".rept 396", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_397(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 397", "nop", ".endr", "ldr x1, [x1]",
        ".rept 397", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_398(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 398", "nop", ".endr", "ldr x1, [x1]",
        ".rept 398", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_399(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 399", "nop", ".endr", "ldr x1, [x1]",
        ".rept 399", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_400(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 400", "nop", ".endr", "ldr x1, [x1]",
        ".rept 400", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_401(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 401", "nop", ".endr", "ldr x1, [x1]",
        ".rept 401", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_402(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 402", "nop", ".endr", "ldr x1, [x1]",
        ".rept 402", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_403(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 403", "nop", ".endr", "ldr x1, [x1]",
        ".rept 403", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_404(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 404", "nop", ".endr", "ldr x1, [x1]",
        ".rept 404", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_405(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 405", "nop", ".endr", "ldr x1, [x1]",
        ".rept 405", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_406(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 406", "nop", ".endr", "ldr x1, [x1]",
        ".rept 406", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_407(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 407", "nop", ".endr", "ldr x1, [x1]",
        ".rept 407", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_408(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 408", "nop", ".endr", "ldr x1, [x1]",
        ".rept 408", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_409(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 409", "nop", ".endr", "ldr x1, [x1]",
        ".rept 409", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_410(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 410", "nop", ".endr", "ldr x1, [x1]",
        ".rept 410", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_411(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 411", "nop", ".endr", "ldr x1, [x1]",
        ".rept 411", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_412(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 412", "nop", ".endr", "ldr x1, [x1]",
        ".rept 412", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_413(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 413", "nop", ".endr", "ldr x1, [x1]",
        ".rept 413", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_414(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 414", "nop", ".endr", "ldr x1, [x1]",
        ".rept 414", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_415(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 415", "nop", ".endr", "ldr x1, [x1]",
        ".rept 415", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_416(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 416", "nop", ".endr", "ldr x1, [x1]",
        ".rept 416", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_417(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 417", "nop", ".endr", "ldr x1, [x1]",
        ".rept 417", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_418(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 418", "nop", ".endr", "ldr x1, [x1]",
        ".rept 418", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_419(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 419", "nop", ".endr", "ldr x1, [x1]",
        ".rept 419", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_420(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 420", "nop", ".endr", "ldr x1, [x1]",
        ".rept 420", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_421(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 421", "nop", ".endr", "ldr x1, [x1]",
        ".rept 421", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_422(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 422", "nop", ".endr", "ldr x1, [x1]",
        ".rept 422", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_423(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 423", "nop", ".endr", "ldr x1, [x1]",
        ".rept 423", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_424(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 424", "nop", ".endr", "ldr x1, [x1]",
        ".rept 424", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_425(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 425", "nop", ".endr", "ldr x1, [x1]",
        ".rept 425", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_426(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 426", "nop", ".endr", "ldr x1, [x1]",
        ".rept 426", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_427(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 427", "nop", ".endr", "ldr x1, [x1]",
        ".rept 427", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_428(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 428", "nop", ".endr", "ldr x1, [x1]",
        ".rept 428", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_429(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 429", "nop", ".endr", "ldr x1, [x1]",
        ".rept 429", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_430(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 430", "nop", ".endr", "ldr x1, [x1]",
        ".rept 430", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_431(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 431", "nop", ".endr", "ldr x1, [x1]",
        ".rept 431", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_432(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 432", "nop", ".endr", "ldr x1, [x1]",
        ".rept 432", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_433(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 433", "nop", ".endr", "ldr x1, [x1]",
        ".rept 433", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_434(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 434", "nop", ".endr", "ldr x1, [x1]",
        ".rept 434", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_435(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 435", "nop", ".endr", "ldr x1, [x1]",
        ".rept 435", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_436(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 436", "nop", ".endr", "ldr x1, [x1]",
        ".rept 436", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_437(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 437", "nop", ".endr", "ldr x1, [x1]",
        ".rept 437", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_438(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 438", "nop", ".endr", "ldr x1, [x1]",
        ".rept 438", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_439(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 439", "nop", ".endr", "ldr x1, [x1]",
        ".rept 439", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_440(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 440", "nop", ".endr", "ldr x1, [x1]",
        ".rept 440", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_441(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 441", "nop", ".endr", "ldr x1, [x1]",
        ".rept 441", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_442(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 442", "nop", ".endr", "ldr x1, [x1]",
        ".rept 442", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_443(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 443", "nop", ".endr", "ldr x1, [x1]",
        ".rept 443", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_444(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 444", "nop", ".endr", "ldr x1, [x1]",
        ".rept 444", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_445(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 445", "nop", ".endr", "ldr x1, [x1]",
        ".rept 445", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_446(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 446", "nop", ".endr", "ldr x1, [x1]",
        ".rept 446", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_447(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 447", "nop", ".endr", "ldr x1, [x1]",
        ".rept 447", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_448(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 448", "nop", ".endr", "ldr x1, [x1]",
        ".rept 448", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_449(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 449", "nop", ".endr", "ldr x1, [x1]",
        ".rept 449", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_450(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 450", "nop", ".endr", "ldr x1, [x1]",
        ".rept 450", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_451(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 451", "nop", ".endr", "ldr x1, [x1]",
        ".rept 451", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_452(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 452", "nop", ".endr", "ldr x1, [x1]",
        ".rept 452", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_453(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 453", "nop", ".endr", "ldr x1, [x1]",
        ".rept 453", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_454(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 454", "nop", ".endr", "ldr x1, [x1]",
        ".rept 454", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_455(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 455", "nop", ".endr", "ldr x1, [x1]",
        ".rept 455", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_456(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 456", "nop", ".endr", "ldr x1, [x1]",
        ".rept 456", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_457(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 457", "nop", ".endr", "ldr x1, [x1]",
        ".rept 457", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_458(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 458", "nop", ".endr", "ldr x1, [x1]",
        ".rept 458", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_459(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 459", "nop", ".endr", "ldr x1, [x1]",
        ".rept 459", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_460(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 460", "nop", ".endr", "ldr x1, [x1]",
        ".rept 460", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_461(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 461", "nop", ".endr", "ldr x1, [x1]",
        ".rept 461", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_462(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 462", "nop", ".endr", "ldr x1, [x1]",
        ".rept 462", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_463(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 463", "nop", ".endr", "ldr x1, [x1]",
        ".rept 463", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_464(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 464", "nop", ".endr", "ldr x1, [x1]",
        ".rept 464", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_465(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 465", "nop", ".endr", "ldr x1, [x1]",
        ".rept 465", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_466(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 466", "nop", ".endr", "ldr x1, [x1]",
        ".rept 466", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_467(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 467", "nop", ".endr", "ldr x1, [x1]",
        ".rept 467", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_468(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 468", "nop", ".endr", "ldr x1, [x1]",
        ".rept 468", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_469(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 469", "nop", ".endr", "ldr x1, [x1]",
        ".rept 469", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_470(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 470", "nop", ".endr", "ldr x1, [x1]",
        ".rept 470", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_471(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 471", "nop", ".endr", "ldr x1, [x1]",
        ".rept 471", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_472(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 472", "nop", ".endr", "ldr x1, [x1]",
        ".rept 472", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_473(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 473", "nop", ".endr", "ldr x1, [x1]",
        ".rept 473", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_474(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 474", "nop", ".endr", "ldr x1, [x1]",
        ".rept 474", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_475(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 475", "nop", ".endr", "ldr x1, [x1]",
        ".rept 475", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_476(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 476", "nop", ".endr", "ldr x1, [x1]",
        ".rept 476", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_477(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 477", "nop", ".endr", "ldr x1, [x1]",
        ".rept 477", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_478(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 478", "nop", ".endr", "ldr x1, [x1]",
        ".rept 478", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_479(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 479", "nop", ".endr", "ldr x1, [x1]",
        ".rept 479", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_480(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 480", "nop", ".endr", "ldr x1, [x1]",
        ".rept 480", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_481(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 481", "nop", ".endr", "ldr x1, [x1]",
        ".rept 481", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_482(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 482", "nop", ".endr", "ldr x1, [x1]",
        ".rept 482", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_483(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 483", "nop", ".endr", "ldr x1, [x1]",
        ".rept 483", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_484(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 484", "nop", ".endr", "ldr x1, [x1]",
        ".rept 484", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_485(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 485", "nop", ".endr", "ldr x1, [x1]",
        ".rept 485", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_486(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 486", "nop", ".endr", "ldr x1, [x1]",
        ".rept 486", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_487(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 487", "nop", ".endr", "ldr x1, [x1]",
        ".rept 487", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_488(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 488", "nop", ".endr", "ldr x1, [x1]",
        ".rept 488", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_489(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 489", "nop", ".endr", "ldr x1, [x1]",
        ".rept 489", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_490(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 490", "nop", ".endr", "ldr x1, [x1]",
        ".rept 490", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_491(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 491", "nop", ".endr", "ldr x1, [x1]",
        ".rept 491", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_492(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 492", "nop", ".endr", "ldr x1, [x1]",
        ".rept 492", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_493(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 493", "nop", ".endr", "ldr x1, [x1]",
        ".rept 493", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_494(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 494", "nop", ".endr", "ldr x1, [x1]",
        ".rept 494", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_495(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 495", "nop", ".endr", "ldr x1, [x1]",
        ".rept 495", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_496(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 496", "nop", ".endr", "ldr x1, [x1]",
        ".rept 496", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_497(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 497", "nop", ".endr", "ldr x1, [x1]",
        ".rept 497", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_498(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 498", "nop", ".endr", "ldr x1, [x1]",
        ".rept 498", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_499(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 499", "nop", ".endr", "ldr x1, [x1]",
        ".rept 499", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_500(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 500", "nop", ".endr", "ldr x1, [x1]",
        ".rept 500", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_501(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 501", "nop", ".endr", "ldr x1, [x1]",
        ".rept 501", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_502(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 502", "nop", ".endr", "ldr x1, [x1]",
        ".rept 502", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_503(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 503", "nop", ".endr", "ldr x1, [x1]",
        ".rept 503", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_504(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 504", "nop", ".endr", "ldr x1, [x1]",
        ".rept 504", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_505(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 505", "nop", ".endr", "ldr x1, [x1]",
        ".rept 505", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_506(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 506", "nop", ".endr", "ldr x1, [x1]",
        ".rept 506", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_507(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 507", "nop", ".endr", "ldr x1, [x1]",
        ".rept 507", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_508(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 508", "nop", ".endr", "ldr x1, [x1]",
        ".rept 508", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_509(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 509", "nop", ".endr", "ldr x1, [x1]",
        ".rept 509", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_510(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 510", "nop", ".endr", "ldr x1, [x1]",
        ".rept 510", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_511(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 511", "nop", ".endr", "ldr x1, [x1]",
        ".rept 511", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_512(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 512", "nop", ".endr", "ldr x1, [x1]",
        ".rept 512", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_513(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 513", "nop", ".endr", "ldr x1, [x1]",
        ".rept 513", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_514(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 514", "nop", ".endr", "ldr x1, [x1]",
        ".rept 514", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_515(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 515", "nop", ".endr", "ldr x1, [x1]",
        ".rept 515", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_516(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 516", "nop", ".endr", "ldr x1, [x1]",
        ".rept 516", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_517(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 517", "nop", ".endr", "ldr x1, [x1]",
        ".rept 517", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_518(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 518", "nop", ".endr", "ldr x1, [x1]",
        ".rept 518", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_519(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 519", "nop", ".endr", "ldr x1, [x1]",
        ".rept 519", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_520(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 520", "nop", ".endr", "ldr x1, [x1]",
        ".rept 520", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_521(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 521", "nop", ".endr", "ldr x1, [x1]",
        ".rept 521", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_522(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 522", "nop", ".endr", "ldr x1, [x1]",
        ".rept 522", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_523(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 523", "nop", ".endr", "ldr x1, [x1]",
        ".rept 523", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_524(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 524", "nop", ".endr", "ldr x1, [x1]",
        ".rept 524", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_525(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 525", "nop", ".endr", "ldr x1, [x1]",
        ".rept 525", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_526(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 526", "nop", ".endr", "ldr x1, [x1]",
        ".rept 526", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_527(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 527", "nop", ".endr", "ldr x1, [x1]",
        ".rept 527", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_528(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 528", "nop", ".endr", "ldr x1, [x1]",
        ".rept 528", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_529(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 529", "nop", ".endr", "ldr x1, [x1]",
        ".rept 529", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_530(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 530", "nop", ".endr", "ldr x1, [x1]",
        ".rept 530", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_531(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 531", "nop", ".endr", "ldr x1, [x1]",
        ".rept 531", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_532(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 532", "nop", ".endr", "ldr x1, [x1]",
        ".rept 532", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_533(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 533", "nop", ".endr", "ldr x1, [x1]",
        ".rept 533", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_534(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 534", "nop", ".endr", "ldr x1, [x1]",
        ".rept 534", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_535(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 535", "nop", ".endr", "ldr x1, [x1]",
        ".rept 535", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_536(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 536", "nop", ".endr", "ldr x1, [x1]",
        ".rept 536", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_537(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 537", "nop", ".endr", "ldr x1, [x1]",
        ".rept 537", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_538(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 538", "nop", ".endr", "ldr x1, [x1]",
        ".rept 538", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_539(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 539", "nop", ".endr", "ldr x1, [x1]",
        ".rept 539", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_540(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 540", "nop", ".endr", "ldr x1, [x1]",
        ".rept 540", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_541(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 541", "nop", ".endr", "ldr x1, [x1]",
        ".rept 541", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_542(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 542", "nop", ".endr", "ldr x1, [x1]",
        ".rept 542", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_543(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 543", "nop", ".endr", "ldr x1, [x1]",
        ".rept 543", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_544(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 544", "nop", ".endr", "ldr x1, [x1]",
        ".rept 544", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_545(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 545", "nop", ".endr", "ldr x1, [x1]",
        ".rept 545", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_546(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 546", "nop", ".endr", "ldr x1, [x1]",
        ".rept 546", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_547(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 547", "nop", ".endr", "ldr x1, [x1]",
        ".rept 547", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_548(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 548", "nop", ".endr", "ldr x1, [x1]",
        ".rept 548", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_549(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 549", "nop", ".endr", "ldr x1, [x1]",
        ".rept 549", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_550(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 550", "nop", ".endr", "ldr x1, [x1]",
        ".rept 550", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_551(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 551", "nop", ".endr", "ldr x1, [x1]",
        ".rept 551", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_552(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 552", "nop", ".endr", "ldr x1, [x1]",
        ".rept 552", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_553(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 553", "nop", ".endr", "ldr x1, [x1]",
        ".rept 553", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_554(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 554", "nop", ".endr", "ldr x1, [x1]",
        ".rept 554", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_555(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 555", "nop", ".endr", "ldr x1, [x1]",
        ".rept 555", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_556(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 556", "nop", ".endr", "ldr x1, [x1]",
        ".rept 556", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_557(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 557", "nop", ".endr", "ldr x1, [x1]",
        ".rept 557", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_558(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 558", "nop", ".endr", "ldr x1, [x1]",
        ".rept 558", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_559(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 559", "nop", ".endr", "ldr x1, [x1]",
        ".rept 559", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_560(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 560", "nop", ".endr", "ldr x1, [x1]",
        ".rept 560", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_561(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 561", "nop", ".endr", "ldr x1, [x1]",
        ".rept 561", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_562(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 562", "nop", ".endr", "ldr x1, [x1]",
        ".rept 562", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_563(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 563", "nop", ".endr", "ldr x1, [x1]",
        ".rept 563", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_564(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 564", "nop", ".endr", "ldr x1, [x1]",
        ".rept 564", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_565(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 565", "nop", ".endr", "ldr x1, [x1]",
        ".rept 565", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_566(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 566", "nop", ".endr", "ldr x1, [x1]",
        ".rept 566", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_567(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 567", "nop", ".endr", "ldr x1, [x1]",
        ".rept 567", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_568(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 568", "nop", ".endr", "ldr x1, [x1]",
        ".rept 568", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_569(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 569", "nop", ".endr", "ldr x1, [x1]",
        ".rept 569", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_570(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 570", "nop", ".endr", "ldr x1, [x1]",
        ".rept 570", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_571(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 571", "nop", ".endr", "ldr x1, [x1]",
        ".rept 571", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_572(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 572", "nop", ".endr", "ldr x1, [x1]",
        ".rept 572", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_573(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 573", "nop", ".endr", "ldr x1, [x1]",
        ".rept 573", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_574(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 574", "nop", ".endr", "ldr x1, [x1]",
        ".rept 574", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_575(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 575", "nop", ".endr", "ldr x1, [x1]",
        ".rept 575", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_576(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 576", "nop", ".endr", "ldr x1, [x1]",
        ".rept 576", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_577(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 577", "nop", ".endr", "ldr x1, [x1]",
        ".rept 577", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_578(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 578", "nop", ".endr", "ldr x1, [x1]",
        ".rept 578", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_579(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 579", "nop", ".endr", "ldr x1, [x1]",
        ".rept 579", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_580(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 580", "nop", ".endr", "ldr x1, [x1]",
        ".rept 580", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_581(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 581", "nop", ".endr", "ldr x1, [x1]",
        ".rept 581", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_582(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 582", "nop", ".endr", "ldr x1, [x1]",
        ".rept 582", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_583(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 583", "nop", ".endr", "ldr x1, [x1]",
        ".rept 583", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_584(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 584", "nop", ".endr", "ldr x1, [x1]",
        ".rept 584", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_585(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 585", "nop", ".endr", "ldr x1, [x1]",
        ".rept 585", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_586(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 586", "nop", ".endr", "ldr x1, [x1]",
        ".rept 586", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_587(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 587", "nop", ".endr", "ldr x1, [x1]",
        ".rept 587", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_588(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 588", "nop", ".endr", "ldr x1, [x1]",
        ".rept 588", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_589(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 589", "nop", ".endr", "ldr x1, [x1]",
        ".rept 589", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_590(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 590", "nop", ".endr", "ldr x1, [x1]",
        ".rept 590", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_591(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 591", "nop", ".endr", "ldr x1, [x1]",
        ".rept 591", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_592(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 592", "nop", ".endr", "ldr x1, [x1]",
        ".rept 592", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_593(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 593", "nop", ".endr", "ldr x1, [x1]",
        ".rept 593", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_594(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 594", "nop", ".endr", "ldr x1, [x1]",
        ".rept 594", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_595(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 595", "nop", ".endr", "ldr x1, [x1]",
        ".rept 595", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_596(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 596", "nop", ".endr", "ldr x1, [x1]",
        ".rept 596", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_597(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 597", "nop", ".endr", "ldr x1, [x1]",
        ".rept 597", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_598(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 598", "nop", ".endr", "ldr x1, [x1]",
        ".rept 598", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_599(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 599", "nop", ".endr", "ldr x1, [x1]",
        ".rept 599", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_600(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 600", "nop", ".endr", "ldr x1, [x1]",
        ".rept 600", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_601(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 601", "nop", ".endr", "ldr x1, [x1]",
        ".rept 601", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_602(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 602", "nop", ".endr", "ldr x1, [x1]",
        ".rept 602", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_603(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 603", "nop", ".endr", "ldr x1, [x1]",
        ".rept 603", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_604(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 604", "nop", ".endr", "ldr x1, [x1]",
        ".rept 604", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_605(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 605", "nop", ".endr", "ldr x1, [x1]",
        ".rept 605", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_606(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 606", "nop", ".endr", "ldr x1, [x1]",
        ".rept 606", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_607(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 607", "nop", ".endr", "ldr x1, [x1]",
        ".rept 607", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_608(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 608", "nop", ".endr", "ldr x1, [x1]",
        ".rept 608", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_609(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 609", "nop", ".endr", "ldr x1, [x1]",
        ".rept 609", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_610(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 610", "nop", ".endr", "ldr x1, [x1]",
        ".rept 610", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_611(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 611", "nop", ".endr", "ldr x1, [x1]",
        ".rept 611", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_612(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 612", "nop", ".endr", "ldr x1, [x1]",
        ".rept 612", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_613(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 613", "nop", ".endr", "ldr x1, [x1]",
        ".rept 613", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_614(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 614", "nop", ".endr", "ldr x1, [x1]",
        ".rept 614", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_615(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 615", "nop", ".endr", "ldr x1, [x1]",
        ".rept 615", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_616(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 616", "nop", ".endr", "ldr x1, [x1]",
        ".rept 616", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_617(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 617", "nop", ".endr", "ldr x1, [x1]",
        ".rept 617", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_618(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 618", "nop", ".endr", "ldr x1, [x1]",
        ".rept 618", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_619(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 619", "nop", ".endr", "ldr x1, [x1]",
        ".rept 619", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_620(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 620", "nop", ".endr", "ldr x1, [x1]",
        ".rept 620", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_621(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 621", "nop", ".endr", "ldr x1, [x1]",
        ".rept 621", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_622(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 622", "nop", ".endr", "ldr x1, [x1]",
        ".rept 622", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_623(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 623", "nop", ".endr", "ldr x1, [x1]",
        ".rept 623", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_624(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 624", "nop", ".endr", "ldr x1, [x1]",
        ".rept 624", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_625(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 625", "nop", ".endr", "ldr x1, [x1]",
        ".rept 625", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_626(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 626", "nop", ".endr", "ldr x1, [x1]",
        ".rept 626", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_627(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 627", "nop", ".endr", "ldr x1, [x1]",
        ".rept 627", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_628(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 628", "nop", ".endr", "ldr x1, [x1]",
        ".rept 628", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_629(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 629", "nop", ".endr", "ldr x1, [x1]",
        ".rept 629", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_630(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 630", "nop", ".endr", "ldr x1, [x1]",
        ".rept 630", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_631(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 631", "nop", ".endr", "ldr x1, [x1]",
        ".rept 631", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_632(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 632", "nop", ".endr", "ldr x1, [x1]",
        ".rept 632", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_633(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 633", "nop", ".endr", "ldr x1, [x1]",
        ".rept 633", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_634(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 634", "nop", ".endr", "ldr x1, [x1]",
        ".rept 634", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_635(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 635", "nop", ".endr", "ldr x1, [x1]",
        ".rept 635", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_636(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 636", "nop", ".endr", "ldr x1, [x1]",
        ".rept 636", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_637(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 637", "nop", ".endr", "ldr x1, [x1]",
        ".rept 637", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_638(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 638", "nop", ".endr", "ldr x1, [x1]",
        ".rept 638", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_639(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 639", "nop", ".endr", "ldr x1, [x1]",
        ".rept 639", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_640(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 640", "nop", ".endr", "ldr x1, [x1]",
        ".rept 640", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_641(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 641", "nop", ".endr", "ldr x1, [x1]",
        ".rept 641", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_642(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 642", "nop", ".endr", "ldr x1, [x1]",
        ".rept 642", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_643(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 643", "nop", ".endr", "ldr x1, [x1]",
        ".rept 643", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_644(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 644", "nop", ".endr", "ldr x1, [x1]",
        ".rept 644", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_645(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 645", "nop", ".endr", "ldr x1, [x1]",
        ".rept 645", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_646(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 646", "nop", ".endr", "ldr x1, [x1]",
        ".rept 646", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_647(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 647", "nop", ".endr", "ldr x1, [x1]",
        ".rept 647", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_648(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 648", "nop", ".endr", "ldr x1, [x1]",
        ".rept 648", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_649(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 649", "nop", ".endr", "ldr x1, [x1]",
        ".rept 649", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_650(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 650", "nop", ".endr", "ldr x1, [x1]",
        ".rept 650", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_651(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 651", "nop", ".endr", "ldr x1, [x1]",
        ".rept 651", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_652(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 652", "nop", ".endr", "ldr x1, [x1]",
        ".rept 652", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_653(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 653", "nop", ".endr", "ldr x1, [x1]",
        ".rept 653", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_654(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 654", "nop", ".endr", "ldr x1, [x1]",
        ".rept 654", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_655(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 655", "nop", ".endr", "ldr x1, [x1]",
        ".rept 655", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_656(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 656", "nop", ".endr", "ldr x1, [x1]",
        ".rept 656", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_657(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 657", "nop", ".endr", "ldr x1, [x1]",
        ".rept 657", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_658(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 658", "nop", ".endr", "ldr x1, [x1]",
        ".rept 658", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_659(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 659", "nop", ".endr", "ldr x1, [x1]",
        ".rept 659", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_660(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 660", "nop", ".endr", "ldr x1, [x1]",
        ".rept 660", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_661(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 661", "nop", ".endr", "ldr x1, [x1]",
        ".rept 661", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_662(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 662", "nop", ".endr", "ldr x1, [x1]",
        ".rept 662", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_663(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 663", "nop", ".endr", "ldr x1, [x1]",
        ".rept 663", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_664(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 664", "nop", ".endr", "ldr x1, [x1]",
        ".rept 664", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_665(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 665", "nop", ".endr", "ldr x1, [x1]",
        ".rept 665", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_666(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 666", "nop", ".endr", "ldr x1, [x1]",
        ".rept 666", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_667(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 667", "nop", ".endr", "ldr x1, [x1]",
        ".rept 667", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_668(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 668", "nop", ".endr", "ldr x1, [x1]",
        ".rept 668", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_669(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 669", "nop", ".endr", "ldr x1, [x1]",
        ".rept 669", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_670(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 670", "nop", ".endr", "ldr x1, [x1]",
        ".rept 670", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_671(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 671", "nop", ".endr", "ldr x1, [x1]",
        ".rept 671", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_672(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 672", "nop", ".endr", "ldr x1, [x1]",
        ".rept 672", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_673(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 673", "nop", ".endr", "ldr x1, [x1]",
        ".rept 673", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_674(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 674", "nop", ".endr", "ldr x1, [x1]",
        ".rept 674", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_675(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 675", "nop", ".endr", "ldr x1, [x1]",
        ".rept 675", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_676(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 676", "nop", ".endr", "ldr x1, [x1]",
        ".rept 676", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_677(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 677", "nop", ".endr", "ldr x1, [x1]",
        ".rept 677", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_678(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 678", "nop", ".endr", "ldr x1, [x1]",
        ".rept 678", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_679(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 679", "nop", ".endr", "ldr x1, [x1]",
        ".rept 679", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_680(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 680", "nop", ".endr", "ldr x1, [x1]",
        ".rept 680", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_681(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 681", "nop", ".endr", "ldr x1, [x1]",
        ".rept 681", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_682(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 682", "nop", ".endr", "ldr x1, [x1]",
        ".rept 682", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_683(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 683", "nop", ".endr", "ldr x1, [x1]",
        ".rept 683", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_684(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 684", "nop", ".endr", "ldr x1, [x1]",
        ".rept 684", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_685(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 685", "nop", ".endr", "ldr x1, [x1]",
        ".rept 685", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_686(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 686", "nop", ".endr", "ldr x1, [x1]",
        ".rept 686", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_687(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 687", "nop", ".endr", "ldr x1, [x1]",
        ".rept 687", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_688(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 688", "nop", ".endr", "ldr x1, [x1]",
        ".rept 688", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_689(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 689", "nop", ".endr", "ldr x1, [x1]",
        ".rept 689", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_690(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 690", "nop", ".endr", "ldr x1, [x1]",
        ".rept 690", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_691(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 691", "nop", ".endr", "ldr x1, [x1]",
        ".rept 691", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_692(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 692", "nop", ".endr", "ldr x1, [x1]",
        ".rept 692", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_693(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 693", "nop", ".endr", "ldr x1, [x1]",
        ".rept 693", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_694(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 694", "nop", ".endr", "ldr x1, [x1]",
        ".rept 694", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_695(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 695", "nop", ".endr", "ldr x1, [x1]",
        ".rept 695", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_696(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 696", "nop", ".endr", "ldr x1, [x1]",
        ".rept 696", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_697(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 697", "nop", ".endr", "ldr x1, [x1]",
        ".rept 697", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_698(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 698", "nop", ".endr", "ldr x1, [x1]",
        ".rept 698", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_699(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 699", "nop", ".endr", "ldr x1, [x1]",
        ".rept 699", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_700(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 700", "nop", ".endr", "ldr x1, [x1]",
        ".rept 700", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_701(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 701", "nop", ".endr", "ldr x1, [x1]",
        ".rept 701", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_702(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 702", "nop", ".endr", "ldr x1, [x1]",
        ".rept 702", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_703(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 703", "nop", ".endr", "ldr x1, [x1]",
        ".rept 703", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_704(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 704", "nop", ".endr", "ldr x1, [x1]",
        ".rept 704", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_705(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 705", "nop", ".endr", "ldr x1, [x1]",
        ".rept 705", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_706(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 706", "nop", ".endr", "ldr x1, [x1]",
        ".rept 706", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_707(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 707", "nop", ".endr", "ldr x1, [x1]",
        ".rept 707", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_708(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 708", "nop", ".endr", "ldr x1, [x1]",
        ".rept 708", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_709(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 709", "nop", ".endr", "ldr x1, [x1]",
        ".rept 709", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_710(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 710", "nop", ".endr", "ldr x1, [x1]",
        ".rept 710", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_711(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 711", "nop", ".endr", "ldr x1, [x1]",
        ".rept 711", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_712(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 712", "nop", ".endr", "ldr x1, [x1]",
        ".rept 712", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_713(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 713", "nop", ".endr", "ldr x1, [x1]",
        ".rept 713", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_714(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 714", "nop", ".endr", "ldr x1, [x1]",
        ".rept 714", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_715(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 715", "nop", ".endr", "ldr x1, [x1]",
        ".rept 715", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_716(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 716", "nop", ".endr", "ldr x1, [x1]",
        ".rept 716", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_717(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 717", "nop", ".endr", "ldr x1, [x1]",
        ".rept 717", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_718(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 718", "nop", ".endr", "ldr x1, [x1]",
        ".rept 718", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_719(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 719", "nop", ".endr", "ldr x1, [x1]",
        ".rept 719", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_720(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 720", "nop", ".endr", "ldr x1, [x1]",
        ".rept 720", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_721(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 721", "nop", ".endr", "ldr x1, [x1]",
        ".rept 721", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_722(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 722", "nop", ".endr", "ldr x1, [x1]",
        ".rept 722", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_723(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 723", "nop", ".endr", "ldr x1, [x1]",
        ".rept 723", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_724(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 724", "nop", ".endr", "ldr x1, [x1]",
        ".rept 724", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_725(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 725", "nop", ".endr", "ldr x1, [x1]",
        ".rept 725", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_726(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 726", "nop", ".endr", "ldr x1, [x1]",
        ".rept 726", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_727(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 727", "nop", ".endr", "ldr x1, [x1]",
        ".rept 727", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_728(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 728", "nop", ".endr", "ldr x1, [x1]",
        ".rept 728", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_729(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 729", "nop", ".endr", "ldr x1, [x1]",
        ".rept 729", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_730(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 730", "nop", ".endr", "ldr x1, [x1]",
        ".rept 730", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_731(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 731", "nop", ".endr", "ldr x1, [x1]",
        ".rept 731", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_732(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 732", "nop", ".endr", "ldr x1, [x1]",
        ".rept 732", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_733(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 733", "nop", ".endr", "ldr x1, [x1]",
        ".rept 733", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_734(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 734", "nop", ".endr", "ldr x1, [x1]",
        ".rept 734", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_735(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 735", "nop", ".endr", "ldr x1, [x1]",
        ".rept 735", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_736(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 736", "nop", ".endr", "ldr x1, [x1]",
        ".rept 736", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_737(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 737", "nop", ".endr", "ldr x1, [x1]",
        ".rept 737", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_738(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 738", "nop", ".endr", "ldr x1, [x1]",
        ".rept 738", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_739(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 739", "nop", ".endr", "ldr x1, [x1]",
        ".rept 739", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_740(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 740", "nop", ".endr", "ldr x1, [x1]",
        ".rept 740", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_741(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 741", "nop", ".endr", "ldr x1, [x1]",
        ".rept 741", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_742(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 742", "nop", ".endr", "ldr x1, [x1]",
        ".rept 742", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_743(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 743", "nop", ".endr", "ldr x1, [x1]",
        ".rept 743", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_744(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 744", "nop", ".endr", "ldr x1, [x1]",
        ".rept 744", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_745(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 745", "nop", ".endr", "ldr x1, [x1]",
        ".rept 745", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_746(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 746", "nop", ".endr", "ldr x1, [x1]",
        ".rept 746", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_747(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 747", "nop", ".endr", "ldr x1, [x1]",
        ".rept 747", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_748(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 748", "nop", ".endr", "ldr x1, [x1]",
        ".rept 748", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_749(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 749", "nop", ".endr", "ldr x1, [x1]",
        ".rept 749", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_750(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 750", "nop", ".endr", "ldr x1, [x1]",
        ".rept 750", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_751(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 751", "nop", ".endr", "ldr x1, [x1]",
        ".rept 751", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_752(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 752", "nop", ".endr", "ldr x1, [x1]",
        ".rept 752", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_753(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 753", "nop", ".endr", "ldr x1, [x1]",
        ".rept 753", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_754(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 754", "nop", ".endr", "ldr x1, [x1]",
        ".rept 754", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_755(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 755", "nop", ".endr", "ldr x1, [x1]",
        ".rept 755", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_756(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 756", "nop", ".endr", "ldr x1, [x1]",
        ".rept 756", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_757(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 757", "nop", ".endr", "ldr x1, [x1]",
        ".rept 757", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_758(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 758", "nop", ".endr", "ldr x1, [x1]",
        ".rept 758", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_759(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 759", "nop", ".endr", "ldr x1, [x1]",
        ".rept 759", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_760(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 760", "nop", ".endr", "ldr x1, [x1]",
        ".rept 760", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_761(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 761", "nop", ".endr", "ldr x1, [x1]",
        ".rept 761", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_762(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 762", "nop", ".endr", "ldr x1, [x1]",
        ".rept 762", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_763(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 763", "nop", ".endr", "ldr x1, [x1]",
        ".rept 763", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_764(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 764", "nop", ".endr", "ldr x1, [x1]",
        ".rept 764", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_765(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 765", "nop", ".endr", "ldr x1, [x1]",
        ".rept 765", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_766(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 766", "nop", ".endr", "ldr x1, [x1]",
        ".rept 766", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_767(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 767", "nop", ".endr", "ldr x1, [x1]",
        ".rept 767", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_768(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 768", "nop", ".endr", "ldr x1, [x1]",
        ".rept 768", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_769(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 769", "nop", ".endr", "ldr x1, [x1]",
        ".rept 769", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_770(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 770", "nop", ".endr", "ldr x1, [x1]",
        ".rept 770", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_771(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 771", "nop", ".endr", "ldr x1, [x1]",
        ".rept 771", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_772(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 772", "nop", ".endr", "ldr x1, [x1]",
        ".rept 772", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_773(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 773", "nop", ".endr", "ldr x1, [x1]",
        ".rept 773", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_774(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 774", "nop", ".endr", "ldr x1, [x1]",
        ".rept 774", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_775(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 775", "nop", ".endr", "ldr x1, [x1]",
        ".rept 775", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_776(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 776", "nop", ".endr", "ldr x1, [x1]",
        ".rept 776", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_777(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 777", "nop", ".endr", "ldr x1, [x1]",
        ".rept 777", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_778(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 778", "nop", ".endr", "ldr x1, [x1]",
        ".rept 778", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_779(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 779", "nop", ".endr", "ldr x1, [x1]",
        ".rept 779", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_780(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 780", "nop", ".endr", "ldr x1, [x1]",
        ".rept 780", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_781(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 781", "nop", ".endr", "ldr x1, [x1]",
        ".rept 781", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_782(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 782", "nop", ".endr", "ldr x1, [x1]",
        ".rept 782", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_783(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 783", "nop", ".endr", "ldr x1, [x1]",
        ".rept 783", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_784(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 784", "nop", ".endr", "ldr x1, [x1]",
        ".rept 784", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_785(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 785", "nop", ".endr", "ldr x1, [x1]",
        ".rept 785", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_786(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 786", "nop", ".endr", "ldr x1, [x1]",
        ".rept 786", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_787(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 787", "nop", ".endr", "ldr x1, [x1]",
        ".rept 787", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_788(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 788", "nop", ".endr", "ldr x1, [x1]",
        ".rept 788", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_789(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 789", "nop", ".endr", "ldr x1, [x1]",
        ".rept 789", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_790(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 790", "nop", ".endr", "ldr x1, [x1]",
        ".rept 790", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_791(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 791", "nop", ".endr", "ldr x1, [x1]",
        ".rept 791", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_792(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 792", "nop", ".endr", "ldr x1, [x1]",
        ".rept 792", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_793(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 793", "nop", ".endr", "ldr x1, [x1]",
        ".rept 793", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_794(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 794", "nop", ".endr", "ldr x1, [x1]",
        ".rept 794", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_795(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 795", "nop", ".endr", "ldr x1, [x1]",
        ".rept 795", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_796(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 796", "nop", ".endr", "ldr x1, [x1]",
        ".rept 796", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_797(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 797", "nop", ".endr", "ldr x1, [x1]",
        ".rept 797", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_798(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 798", "nop", ".endr", "ldr x1, [x1]",
        ".rept 798", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_799(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 799", "nop", ".endr", "ldr x1, [x1]",
        ".rept 799", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_800(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 800", "nop", ".endr", "ldr x1, [x1]",
        ".rept 800", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_801(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 801", "nop", ".endr", "ldr x1, [x1]",
        ".rept 801", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_802(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 802", "nop", ".endr", "ldr x1, [x1]",
        ".rept 802", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_803(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 803", "nop", ".endr", "ldr x1, [x1]",
        ".rept 803", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_804(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 804", "nop", ".endr", "ldr x1, [x1]",
        ".rept 804", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_805(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 805", "nop", ".endr", "ldr x1, [x1]",
        ".rept 805", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_806(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 806", "nop", ".endr", "ldr x1, [x1]",
        ".rept 806", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_807(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 807", "nop", ".endr", "ldr x1, [x1]",
        ".rept 807", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_808(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 808", "nop", ".endr", "ldr x1, [x1]",
        ".rept 808", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_809(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 809", "nop", ".endr", "ldr x1, [x1]",
        ".rept 809", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_810(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 810", "nop", ".endr", "ldr x1, [x1]",
        ".rept 810", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_811(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 811", "nop", ".endr", "ldr x1, [x1]",
        ".rept 811", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_812(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 812", "nop", ".endr", "ldr x1, [x1]",
        ".rept 812", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_813(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 813", "nop", ".endr", "ldr x1, [x1]",
        ".rept 813", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_814(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 814", "nop", ".endr", "ldr x1, [x1]",
        ".rept 814", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_815(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 815", "nop", ".endr", "ldr x1, [x1]",
        ".rept 815", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_816(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 816", "nop", ".endr", "ldr x1, [x1]",
        ".rept 816", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_817(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 817", "nop", ".endr", "ldr x1, [x1]",
        ".rept 817", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_818(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 818", "nop", ".endr", "ldr x1, [x1]",
        ".rept 818", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_819(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 819", "nop", ".endr", "ldr x1, [x1]",
        ".rept 819", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_820(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 820", "nop", ".endr", "ldr x1, [x1]",
        ".rept 820", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_821(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 821", "nop", ".endr", "ldr x1, [x1]",
        ".rept 821", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_822(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 822", "nop", ".endr", "ldr x1, [x1]",
        ".rept 822", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_823(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 823", "nop", ".endr", "ldr x1, [x1]",
        ".rept 823", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_824(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 824", "nop", ".endr", "ldr x1, [x1]",
        ".rept 824", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_825(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 825", "nop", ".endr", "ldr x1, [x1]",
        ".rept 825", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_826(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 826", "nop", ".endr", "ldr x1, [x1]",
        ".rept 826", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_827(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 827", "nop", ".endr", "ldr x1, [x1]",
        ".rept 827", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_828(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 828", "nop", ".endr", "ldr x1, [x1]",
        ".rept 828", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_829(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 829", "nop", ".endr", "ldr x1, [x1]",
        ".rept 829", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_830(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 830", "nop", ".endr", "ldr x1, [x1]",
        ".rept 830", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_831(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 831", "nop", ".endr", "ldr x1, [x1]",
        ".rept 831", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_832(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 832", "nop", ".endr", "ldr x1, [x1]",
        ".rept 832", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_833(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 833", "nop", ".endr", "ldr x1, [x1]",
        ".rept 833", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_834(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 834", "nop", ".endr", "ldr x1, [x1]",
        ".rept 834", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_835(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 835", "nop", ".endr", "ldr x1, [x1]",
        ".rept 835", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_836(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 836", "nop", ".endr", "ldr x1, [x1]",
        ".rept 836", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_837(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 837", "nop", ".endr", "ldr x1, [x1]",
        ".rept 837", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_838(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 838", "nop", ".endr", "ldr x1, [x1]",
        ".rept 838", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_839(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 839", "nop", ".endr", "ldr x1, [x1]",
        ".rept 839", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_840(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 840", "nop", ".endr", "ldr x1, [x1]",
        ".rept 840", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_841(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 841", "nop", ".endr", "ldr x1, [x1]",
        ".rept 841", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_842(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 842", "nop", ".endr", "ldr x1, [x1]",
        ".rept 842", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_843(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 843", "nop", ".endr", "ldr x1, [x1]",
        ".rept 843", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_844(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 844", "nop", ".endr", "ldr x1, [x1]",
        ".rept 844", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_845(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 845", "nop", ".endr", "ldr x1, [x1]",
        ".rept 845", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_846(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 846", "nop", ".endr", "ldr x1, [x1]",
        ".rept 846", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_847(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 847", "nop", ".endr", "ldr x1, [x1]",
        ".rept 847", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_848(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 848", "nop", ".endr", "ldr x1, [x1]",
        ".rept 848", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_849(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 849", "nop", ".endr", "ldr x1, [x1]",
        ".rept 849", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_850(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 850", "nop", ".endr", "ldr x1, [x1]",
        ".rept 850", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_851(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 851", "nop", ".endr", "ldr x1, [x1]",
        ".rept 851", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_852(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 852", "nop", ".endr", "ldr x1, [x1]",
        ".rept 852", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_853(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 853", "nop", ".endr", "ldr x1, [x1]",
        ".rept 853", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_854(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 854", "nop", ".endr", "ldr x1, [x1]",
        ".rept 854", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_855(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 855", "nop", ".endr", "ldr x1, [x1]",
        ".rept 855", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_856(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 856", "nop", ".endr", "ldr x1, [x1]",
        ".rept 856", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_857(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 857", "nop", ".endr", "ldr x1, [x1]",
        ".rept 857", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_858(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 858", "nop", ".endr", "ldr x1, [x1]",
        ".rept 858", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_859(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 859", "nop", ".endr", "ldr x1, [x1]",
        ".rept 859", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_860(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 860", "nop", ".endr", "ldr x1, [x1]",
        ".rept 860", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_861(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 861", "nop", ".endr", "ldr x1, [x1]",
        ".rept 861", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_862(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 862", "nop", ".endr", "ldr x1, [x1]",
        ".rept 862", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_863(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 863", "nop", ".endr", "ldr x1, [x1]",
        ".rept 863", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_864(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 864", "nop", ".endr", "ldr x1, [x1]",
        ".rept 864", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_865(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 865", "nop", ".endr", "ldr x1, [x1]",
        ".rept 865", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_866(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 866", "nop", ".endr", "ldr x1, [x1]",
        ".rept 866", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_867(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 867", "nop", ".endr", "ldr x1, [x1]",
        ".rept 867", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_868(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 868", "nop", ".endr", "ldr x1, [x1]",
        ".rept 868", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_869(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 869", "nop", ".endr", "ldr x1, [x1]",
        ".rept 869", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_870(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 870", "nop", ".endr", "ldr x1, [x1]",
        ".rept 870", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_871(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 871", "nop", ".endr", "ldr x1, [x1]",
        ".rept 871", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_872(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 872", "nop", ".endr", "ldr x1, [x1]",
        ".rept 872", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_873(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 873", "nop", ".endr", "ldr x1, [x1]",
        ".rept 873", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_874(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 874", "nop", ".endr", "ldr x1, [x1]",
        ".rept 874", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_875(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 875", "nop", ".endr", "ldr x1, [x1]",
        ".rept 875", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_876(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 876", "nop", ".endr", "ldr x1, [x1]",
        ".rept 876", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_877(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 877", "nop", ".endr", "ldr x1, [x1]",
        ".rept 877", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_878(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 878", "nop", ".endr", "ldr x1, [x1]",
        ".rept 878", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_879(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 879", "nop", ".endr", "ldr x1, [x1]",
        ".rept 879", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_880(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 880", "nop", ".endr", "ldr x1, [x1]",
        ".rept 880", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_881(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 881", "nop", ".endr", "ldr x1, [x1]",
        ".rept 881", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_882(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 882", "nop", ".endr", "ldr x1, [x1]",
        ".rept 882", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_883(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 883", "nop", ".endr", "ldr x1, [x1]",
        ".rept 883", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_884(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 884", "nop", ".endr", "ldr x1, [x1]",
        ".rept 884", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_885(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 885", "nop", ".endr", "ldr x1, [x1]",
        ".rept 885", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_886(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 886", "nop", ".endr", "ldr x1, [x1]",
        ".rept 886", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_887(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 887", "nop", ".endr", "ldr x1, [x1]",
        ".rept 887", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_888(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 888", "nop", ".endr", "ldr x1, [x1]",
        ".rept 888", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_889(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 889", "nop", ".endr", "ldr x1, [x1]",
        ".rept 889", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_890(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 890", "nop", ".endr", "ldr x1, [x1]",
        ".rept 890", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_891(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 891", "nop", ".endr", "ldr x1, [x1]",
        ".rept 891", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_892(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 892", "nop", ".endr", "ldr x1, [x1]",
        ".rept 892", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_893(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 893", "nop", ".endr", "ldr x1, [x1]",
        ".rept 893", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_894(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 894", "nop", ".endr", "ldr x1, [x1]",
        ".rept 894", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_895(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 895", "nop", ".endr", "ldr x1, [x1]",
        ".rept 895", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_896(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 896", "nop", ".endr", "ldr x1, [x1]",
        ".rept 896", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_897(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 897", "nop", ".endr", "ldr x1, [x1]",
        ".rept 897", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_898(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 898", "nop", ".endr", "ldr x1, [x1]",
        ".rept 898", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_899(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 899", "nop", ".endr", "ldr x1, [x1]",
        ".rept 899", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_900(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 900", "nop", ".endr", "ldr x1, [x1]",
        ".rept 900", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_901(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 901", "nop", ".endr", "ldr x1, [x1]",
        ".rept 901", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_902(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 902", "nop", ".endr", "ldr x1, [x1]",
        ".rept 902", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_903(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 903", "nop", ".endr", "ldr x1, [x1]",
        ".rept 903", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_904(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 904", "nop", ".endr", "ldr x1, [x1]",
        ".rept 904", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_905(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 905", "nop", ".endr", "ldr x1, [x1]",
        ".rept 905", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_906(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 906", "nop", ".endr", "ldr x1, [x1]",
        ".rept 906", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_907(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 907", "nop", ".endr", "ldr x1, [x1]",
        ".rept 907", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_908(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 908", "nop", ".endr", "ldr x1, [x1]",
        ".rept 908", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_909(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 909", "nop", ".endr", "ldr x1, [x1]",
        ".rept 909", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_910(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 910", "nop", ".endr", "ldr x1, [x1]",
        ".rept 910", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_911(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 911", "nop", ".endr", "ldr x1, [x1]",
        ".rept 911", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_912(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 912", "nop", ".endr", "ldr x1, [x1]",
        ".rept 912", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_913(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 913", "nop", ".endr", "ldr x1, [x1]",
        ".rept 913", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_914(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 914", "nop", ".endr", "ldr x1, [x1]",
        ".rept 914", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_915(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 915", "nop", ".endr", "ldr x1, [x1]",
        ".rept 915", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_916(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 916", "nop", ".endr", "ldr x1, [x1]",
        ".rept 916", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_917(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 917", "nop", ".endr", "ldr x1, [x1]",
        ".rept 917", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_918(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 918", "nop", ".endr", "ldr x1, [x1]",
        ".rept 918", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_919(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 919", "nop", ".endr", "ldr x1, [x1]",
        ".rept 919", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_920(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 920", "nop", ".endr", "ldr x1, [x1]",
        ".rept 920", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_921(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 921", "nop", ".endr", "ldr x1, [x1]",
        ".rept 921", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_922(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 922", "nop", ".endr", "ldr x1, [x1]",
        ".rept 922", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_923(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 923", "nop", ".endr", "ldr x1, [x1]",
        ".rept 923", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_924(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 924", "nop", ".endr", "ldr x1, [x1]",
        ".rept 924", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_925(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 925", "nop", ".endr", "ldr x1, [x1]",
        ".rept 925", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_926(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 926", "nop", ".endr", "ldr x1, [x1]",
        ".rept 926", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_927(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 927", "nop", ".endr", "ldr x1, [x1]",
        ".rept 927", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_928(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 928", "nop", ".endr", "ldr x1, [x1]",
        ".rept 928", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_929(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 929", "nop", ".endr", "ldr x1, [x1]",
        ".rept 929", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_930(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 930", "nop", ".endr", "ldr x1, [x1]",
        ".rept 930", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_931(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 931", "nop", ".endr", "ldr x1, [x1]",
        ".rept 931", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_932(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 932", "nop", ".endr", "ldr x1, [x1]",
        ".rept 932", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_933(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 933", "nop", ".endr", "ldr x1, [x1]",
        ".rept 933", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_934(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 934", "nop", ".endr", "ldr x1, [x1]",
        ".rept 934", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_935(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 935", "nop", ".endr", "ldr x1, [x1]",
        ".rept 935", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_936(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 936", "nop", ".endr", "ldr x1, [x1]",
        ".rept 936", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_937(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 937", "nop", ".endr", "ldr x1, [x1]",
        ".rept 937", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_938(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 938", "nop", ".endr", "ldr x1, [x1]",
        ".rept 938", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_939(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 939", "nop", ".endr", "ldr x1, [x1]",
        ".rept 939", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_940(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 940", "nop", ".endr", "ldr x1, [x1]",
        ".rept 940", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_941(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 941", "nop", ".endr", "ldr x1, [x1]",
        ".rept 941", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_942(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 942", "nop", ".endr", "ldr x1, [x1]",
        ".rept 942", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_943(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 943", "nop", ".endr", "ldr x1, [x1]",
        ".rept 943", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_944(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 944", "nop", ".endr", "ldr x1, [x1]",
        ".rept 944", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_945(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 945", "nop", ".endr", "ldr x1, [x1]",
        ".rept 945", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_946(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 946", "nop", ".endr", "ldr x1, [x1]",
        ".rept 946", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_947(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 947", "nop", ".endr", "ldr x1, [x1]",
        ".rept 947", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_948(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 948", "nop", ".endr", "ldr x1, [x1]",
        ".rept 948", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_949(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 949", "nop", ".endr", "ldr x1, [x1]",
        ".rept 949", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_950(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 950", "nop", ".endr", "ldr x1, [x1]",
        ".rept 950", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_951(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 951", "nop", ".endr", "ldr x1, [x1]",
        ".rept 951", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_952(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 952", "nop", ".endr", "ldr x1, [x1]",
        ".rept 952", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_953(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 953", "nop", ".endr", "ldr x1, [x1]",
        ".rept 953", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_954(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 954", "nop", ".endr", "ldr x1, [x1]",
        ".rept 954", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_955(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 955", "nop", ".endr", "ldr x1, [x1]",
        ".rept 955", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_956(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 956", "nop", ".endr", "ldr x1, [x1]",
        ".rept 956", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_957(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 957", "nop", ".endr", "ldr x1, [x1]",
        ".rept 957", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_958(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 958", "nop", ".endr", "ldr x1, [x1]",
        ".rept 958", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_959(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 959", "nop", ".endr", "ldr x1, [x1]",
        ".rept 959", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_960(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 960", "nop", ".endr", "ldr x1, [x1]",
        ".rept 960", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_961(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 961", "nop", ".endr", "ldr x1, [x1]",
        ".rept 961", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_962(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 962", "nop", ".endr", "ldr x1, [x1]",
        ".rept 962", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_963(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 963", "nop", ".endr", "ldr x1, [x1]",
        ".rept 963", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_964(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 964", "nop", ".endr", "ldr x1, [x1]",
        ".rept 964", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_965(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 965", "nop", ".endr", "ldr x1, [x1]",
        ".rept 965", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_966(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 966", "nop", ".endr", "ldr x1, [x1]",
        ".rept 966", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_967(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 967", "nop", ".endr", "ldr x1, [x1]",
        ".rept 967", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_968(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 968", "nop", ".endr", "ldr x1, [x1]",
        ".rept 968", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_969(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 969", "nop", ".endr", "ldr x1, [x1]",
        ".rept 969", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_970(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 970", "nop", ".endr", "ldr x1, [x1]",
        ".rept 970", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_971(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 971", "nop", ".endr", "ldr x1, [x1]",
        ".rept 971", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_972(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 972", "nop", ".endr", "ldr x1, [x1]",
        ".rept 972", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_973(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 973", "nop", ".endr", "ldr x1, [x1]",
        ".rept 973", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_974(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 974", "nop", ".endr", "ldr x1, [x1]",
        ".rept 974", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_975(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 975", "nop", ".endr", "ldr x1, [x1]",
        ".rept 975", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_976(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 976", "nop", ".endr", "ldr x1, [x1]",
        ".rept 976", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_977(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 977", "nop", ".endr", "ldr x1, [x1]",
        ".rept 977", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_978(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 978", "nop", ".endr", "ldr x1, [x1]",
        ".rept 978", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_979(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 979", "nop", ".endr", "ldr x1, [x1]",
        ".rept 979", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_980(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 980", "nop", ".endr", "ldr x1, [x1]",
        ".rept 980", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_981(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 981", "nop", ".endr", "ldr x1, [x1]",
        ".rept 981", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_982(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 982", "nop", ".endr", "ldr x1, [x1]",
        ".rept 982", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_983(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 983", "nop", ".endr", "ldr x1, [x1]",
        ".rept 983", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_984(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 984", "nop", ".endr", "ldr x1, [x1]",
        ".rept 984", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_985(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 985", "nop", ".endr", "ldr x1, [x1]",
        ".rept 985", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_986(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 986", "nop", ".endr", "ldr x1, [x1]",
        ".rept 986", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_987(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 987", "nop", ".endr", "ldr x1, [x1]",
        ".rept 987", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_988(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 988", "nop", ".endr", "ldr x1, [x1]",
        ".rept 988", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_989(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 989", "nop", ".endr", "ldr x1, [x1]",
        ".rept 989", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_990(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 990", "nop", ".endr", "ldr x1, [x1]",
        ".rept 990", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_991(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 991", "nop", ".endr", "ldr x1, [x1]",
        ".rept 991", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_992(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 992", "nop", ".endr", "ldr x1, [x1]",
        ".rept 992", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_993(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 993", "nop", ".endr", "ldr x1, [x1]",
        ".rept 993", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_994(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 994", "nop", ".endr", "ldr x1, [x1]",
        ".rept 994", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_995(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 995", "nop", ".endr", "ldr x1, [x1]",
        ".rept 995", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_996(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 996", "nop", ".endr", "ldr x1, [x1]",
        ".rept 996", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_997(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 997", "nop", ".endr", "ldr x1, [x1]",
        ".rept 997", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_998(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 998", "nop", ".endr", "ldr x1, [x1]",
        ".rept 998", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_999(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 999", "nop", ".endr", "ldr x1, [x1]",
        ".rept 999", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1000(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1000", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1000", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1001(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1001", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1001", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1002(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1002", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1002", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1003(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1003", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1003", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1004(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1004", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1004", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1005(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1005", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1005", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1006(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1006", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1006", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1007(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1007", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1007", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1008(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1008", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1008", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1009(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1009", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1009", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1010(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1010", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1010", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1011(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1011", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1011", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1012(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1012", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1012", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1013(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1013", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1013", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1014(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1014", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1014", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1015(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1015", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1015", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1016(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1016", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1016", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1017(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1017", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1017", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1018(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1018", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1018", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1019(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1019", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1019", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1020(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1020", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1020", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1021(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1021", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1021", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1022(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1022", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1022", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1023(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1023", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1023", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
#[unsafe(naked)]
pub unsafe extern "C" fn rob_1024(_a: *const usize, _b: *const usize, _i: u64) {
    core::arch::naked_asm!("2:", "ldr x0, [x0]", ".rept 1024", "nop", ".endr", "ldr x1, [x1]",
        ".rept 1024", "nop", ".endr", "subs x2, x2, #1", "b.ne 2b", "ret")
}
pub static ROB: [unsafe extern "C" fn(*const usize, *const usize, u64); 1024] = [rob_1, rob_2, rob_3, rob_4, rob_5, rob_6, rob_7, rob_8, rob_9, rob_10, rob_11, rob_12, rob_13, rob_14, rob_15, rob_16, rob_17, rob_18, rob_19, rob_20, rob_21, rob_22, rob_23, rob_24, rob_25, rob_26, rob_27, rob_28, rob_29, rob_30, rob_31, rob_32, rob_33, rob_34, rob_35, rob_36, rob_37, rob_38, rob_39, rob_40, rob_41, rob_42, rob_43, rob_44, rob_45, rob_46, rob_47, rob_48, rob_49, rob_50, rob_51, rob_52, rob_53, rob_54, rob_55, rob_56, rob_57, rob_58, rob_59, rob_60, rob_61, rob_62, rob_63, rob_64, rob_65, rob_66, rob_67, rob_68, rob_69, rob_70, rob_71, rob_72, rob_73, rob_74, rob_75, rob_76, rob_77, rob_78, rob_79, rob_80, rob_81, rob_82, rob_83, rob_84, rob_85, rob_86, rob_87, rob_88, rob_89, rob_90, rob_91, rob_92, rob_93, rob_94, rob_95, rob_96, rob_97, rob_98, rob_99, rob_100, rob_101, rob_102, rob_103, rob_104, rob_105, rob_106, rob_107, rob_108, rob_109, rob_110, rob_111, rob_112, rob_113, rob_114, rob_115, rob_116, rob_117, rob_118, rob_119, rob_120, rob_121, rob_122, rob_123, rob_124, rob_125, rob_126, rob_127, rob_128, rob_129, rob_130, rob_131, rob_132, rob_133, rob_134, rob_135, rob_136, rob_137, rob_138, rob_139, rob_140, rob_141, rob_142, rob_143, rob_144, rob_145, rob_146, rob_147, rob_148, rob_149, rob_150, rob_151, rob_152, rob_153, rob_154, rob_155, rob_156, rob_157, rob_158, rob_159, rob_160, rob_161, rob_162, rob_163, rob_164, rob_165, rob_166, rob_167, rob_168, rob_169, rob_170, rob_171, rob_172, rob_173, rob_174, rob_175, rob_176, rob_177, rob_178, rob_179, rob_180, rob_181, rob_182, rob_183, rob_184, rob_185, rob_186, rob_187, rob_188, rob_189, rob_190, rob_191, rob_192, rob_193, rob_194, rob_195, rob_196, rob_197, rob_198, rob_199, rob_200, rob_201, rob_202, rob_203, rob_204, rob_205, rob_206, rob_207, rob_208, rob_209, rob_210, rob_211, rob_212, rob_213, rob_214, rob_215, rob_216, rob_217, rob_218, rob_219, rob_220, rob_221, rob_222, rob_223, rob_224, rob_225, rob_226, rob_227, rob_228, rob_229, rob_230, rob_231, rob_232, rob_233, rob_234, rob_235, rob_236, rob_237, rob_238, rob_239, rob_240, rob_241, rob_242, rob_243, rob_244, rob_245, rob_246, rob_247, rob_248, rob_249, rob_250, rob_251, rob_252, rob_253, rob_254, rob_255, rob_256, rob_257, rob_258, rob_259, rob_260, rob_261, rob_262, rob_263, rob_264, rob_265, rob_266, rob_267, rob_268, rob_269, rob_270, rob_271, rob_272, rob_273, rob_274, rob_275, rob_276, rob_277, rob_278, rob_279, rob_280, rob_281, rob_282, rob_283, rob_284, rob_285, rob_286, rob_287, rob_288, rob_289, rob_290, rob_291, rob_292, rob_293, rob_294, rob_295, rob_296, rob_297, rob_298, rob_299, rob_300, rob_301, rob_302, rob_303, rob_304, rob_305, rob_306, rob_307, rob_308, rob_309, rob_310, rob_311, rob_312, rob_313, rob_314, rob_315, rob_316, rob_317, rob_318, rob_319, rob_320, rob_321, rob_322, rob_323, rob_324, rob_325, rob_326, rob_327, rob_328, rob_329, rob_330, rob_331, rob_332, rob_333, rob_334, rob_335, rob_336, rob_337, rob_338, rob_339, rob_340, rob_341, rob_342, rob_343, rob_344, rob_345, rob_346, rob_347, rob_348, rob_349, rob_350, rob_351, rob_352, rob_353, rob_354, rob_355, rob_356, rob_357, rob_358, rob_359, rob_360, rob_361, rob_362, rob_363, rob_364, rob_365, rob_366, rob_367, rob_368, rob_369, rob_370, rob_371, rob_372, rob_373, rob_374, rob_375, rob_376, rob_377, rob_378, rob_379, rob_380, rob_381, rob_382, rob_383, rob_384, rob_385, rob_386, rob_387, rob_388, rob_389, rob_390, rob_391, rob_392, rob_393, rob_394, rob_395, rob_396, rob_397, rob_398, rob_399, rob_400, rob_401, rob_402, rob_403, rob_404, rob_405, rob_406, rob_407, rob_408, rob_409, rob_410, rob_411, rob_412, rob_413, rob_414, rob_415, rob_416, rob_417, rob_418, rob_419, rob_420, rob_421, rob_422, rob_423, rob_424, rob_425, rob_426, rob_427, rob_428, rob_429, rob_430, rob_431, rob_432, rob_433, rob_434, rob_435, rob_436, rob_437, rob_438, rob_439, rob_440, rob_441, rob_442, rob_443, rob_444, rob_445, rob_446, rob_447, rob_448, rob_449, rob_450, rob_451, rob_452, rob_453, rob_454, rob_455, rob_456, rob_457, rob_458, rob_459, rob_460, rob_461, rob_462, rob_463, rob_464, rob_465, rob_466, rob_467, rob_468, rob_469, rob_470, rob_471, rob_472, rob_473, rob_474, rob_475, rob_476, rob_477, rob_478, rob_479, rob_480, rob_481, rob_482, rob_483, rob_484, rob_485, rob_486, rob_487, rob_488, rob_489, rob_490, rob_491, rob_492, rob_493, rob_494, rob_495, rob_496, rob_497, rob_498, rob_499, rob_500, rob_501, rob_502, rob_503, rob_504, rob_505, rob_506, rob_507, rob_508, rob_509, rob_510, rob_511, rob_512, rob_513, rob_514, rob_515, rob_516, rob_517, rob_518, rob_519, rob_520, rob_521, rob_522, rob_523, rob_524, rob_525, rob_526, rob_527, rob_528, rob_529, rob_530, rob_531, rob_532, rob_533, rob_534, rob_535, rob_536, rob_537, rob_538, rob_539, rob_540, rob_541, rob_542, rob_543, rob_544, rob_545, rob_546, rob_547, rob_548, rob_549, rob_550, rob_551, rob_552, rob_553, rob_554, rob_555, rob_556, rob_557, rob_558, rob_559, rob_560, rob_561, rob_562, rob_563, rob_564, rob_565, rob_566, rob_567, rob_568, rob_569, rob_570, rob_571, rob_572, rob_573, rob_574, rob_575, rob_576, rob_577, rob_578, rob_579, rob_580, rob_581, rob_582, rob_583, rob_584, rob_585, rob_586, rob_587, rob_588, rob_589, rob_590, rob_591, rob_592, rob_593, rob_594, rob_595, rob_596, rob_597, rob_598, rob_599, rob_600, rob_601, rob_602, rob_603, rob_604, rob_605, rob_606, rob_607, rob_608, rob_609, rob_610, rob_611, rob_612, rob_613, rob_614, rob_615, rob_616, rob_617, rob_618, rob_619, rob_620, rob_621, rob_622, rob_623, rob_624, rob_625, rob_626, rob_627, rob_628, rob_629, rob_630, rob_631, rob_632, rob_633, rob_634, rob_635, rob_636, rob_637, rob_638, rob_639, rob_640, rob_641, rob_642, rob_643, rob_644, rob_645, rob_646, rob_647, rob_648, rob_649, rob_650, rob_651, rob_652, rob_653, rob_654, rob_655, rob_656, rob_657, rob_658, rob_659, rob_660, rob_661, rob_662, rob_663, rob_664, rob_665, rob_666, rob_667, rob_668, rob_669, rob_670, rob_671, rob_672, rob_673, rob_674, rob_675, rob_676, rob_677, rob_678, rob_679, rob_680, rob_681, rob_682, rob_683, rob_684, rob_685, rob_686, rob_687, rob_688, rob_689, rob_690, rob_691, rob_692, rob_693, rob_694, rob_695, rob_696, rob_697, rob_698, rob_699, rob_700, rob_701, rob_702, rob_703, rob_704, rob_705, rob_706, rob_707, rob_708, rob_709, rob_710, rob_711, rob_712, rob_713, rob_714, rob_715, rob_716, rob_717, rob_718, rob_719, rob_720, rob_721, rob_722, rob_723, rob_724, rob_725, rob_726, rob_727, rob_728, rob_729, rob_730, rob_731, rob_732, rob_733, rob_734, rob_735, rob_736, rob_737, rob_738, rob_739, rob_740, rob_741, rob_742, rob_743, rob_744, rob_745, rob_746, rob_747, rob_748, rob_749, rob_750, rob_751, rob_752, rob_753, rob_754, rob_755, rob_756, rob_757, rob_758, rob_759, rob_760, rob_761, rob_762, rob_763, rob_764, rob_765, rob_766, rob_767, rob_768, rob_769, rob_770, rob_771, rob_772, rob_773, rob_774, rob_775, rob_776, rob_777, rob_778, rob_779, rob_780, rob_781, rob_782, rob_783, rob_784, rob_785, rob_786, rob_787, rob_788, rob_789, rob_790, rob_791, rob_792, rob_793, rob_794, rob_795, rob_796, rob_797, rob_798, rob_799, rob_800, rob_801, rob_802, rob_803, rob_804, rob_805, rob_806, rob_807, rob_808, rob_809, rob_810, rob_811, rob_812, rob_813, rob_814, rob_815, rob_816, rob_817, rob_818, rob_819, rob_820, rob_821, rob_822, rob_823, rob_824, rob_825, rob_826, rob_827, rob_828, rob_829, rob_830, rob_831, rob_832, rob_833, rob_834, rob_835, rob_836, rob_837, rob_838, rob_839, rob_840, rob_841, rob_842, rob_843, rob_844, rob_845, rob_846, rob_847, rob_848, rob_849, rob_850, rob_851, rob_852, rob_853, rob_854, rob_855, rob_856, rob_857, rob_858, rob_859, rob_860, rob_861, rob_862, rob_863, rob_864, rob_865, rob_866, rob_867, rob_868, rob_869, rob_870, rob_871, rob_872, rob_873, rob_874, rob_875, rob_876, rob_877, rob_878, rob_879, rob_880, rob_881, rob_882, rob_883, rob_884, rob_885, rob_886, rob_887, rob_888, rob_889, rob_890, rob_891, rob_892, rob_893, rob_894, rob_895, rob_896, rob_897, rob_898, rob_899, rob_900, rob_901, rob_902, rob_903, rob_904, rob_905, rob_906, rob_907, rob_908, rob_909, rob_910, rob_911, rob_912, rob_913, rob_914, rob_915, rob_916, rob_917, rob_918, rob_919, rob_920, rob_921, rob_922, rob_923, rob_924, rob_925, rob_926, rob_927, rob_928, rob_929, rob_930, rob_931, rob_932, rob_933, rob_934, rob_935, rob_936, rob_937, rob_938, rob_939, rob_940, rob_941, rob_942, rob_943, rob_944, rob_945, rob_946, rob_947, rob_948, rob_949, rob_950, rob_951, rob_952, rob_953, rob_954, rob_955, rob_956, rob_957, rob_958, rob_959, rob_960, rob_961, rob_962, rob_963, rob_964, rob_965, rob_966, rob_967, rob_968, rob_969, rob_970, rob_971, rob_972, rob_973, rob_974, rob_975, rob_976, rob_977, rob_978, rob_979, rob_980, rob_981, rob_982, rob_983, rob_984, rob_985, rob_986, rob_987, rob_988, rob_989, rob_990, rob_991, rob_992, rob_993, rob_994, rob_995, rob_996, rob_997, rob_998, rob_999, rob_1000, rob_1001, rob_1002, rob_1003, rob_1004, rob_1005, rob_1006, rob_1007, rob_1008, rob_1009, rob_1010, rob_1011, rob_1012, rob_1013, rob_1014, rob_1015, rob_1016, rob_1017, rob_1018, rob_1019, rob_1020, rob_1021, rob_1022, rob_1023, rob_1024];
