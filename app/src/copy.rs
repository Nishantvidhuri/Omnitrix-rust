//! memcpy and memmove in 100 bytes: the compiler's own take 2 KB. Four words at a time, as most copies are long.
core::arch::global_asm!(
    ".syntax unified", ".section .text.small_copy,\"ax\",%progbits", ".balign 4", ".thumb",
    ".global memmove, __aeabi_memmove, __aeabi_memmove4, __aeabi_memmove8",
    ".type memmove, %function", ".type __aeabi_memmove, %function", ".type __aeabi_memmove4, %function", ".type __aeabi_memmove8, %function",
    ".thumb_func", "memmove:", ".thumb_func", "__aeabi_memmove:", ".thumb_func", "__aeabi_memmove4:", ".thumb_func", "__aeabi_memmove8:",
    "subs r3, r0, r1", "cmp r3, r2", "bhs memcpy",
    // from the end down, as the start of the target lies in the source
    "add r3, r0, r2", "add r1, r1, r2",
    "2: subs r2, #4", "blo 3f", "ldr r12, [r1, #-4]!", "str r12, [r3, #-4]!", "b 2b",
    "3: adds r2, #4",
    "4: subs r2, #1", "blo 5f", "ldrb r12, [r1, #-1]!", "strb r12, [r3, #-1]!", "b 4b",
    "5: bx lr",
    ".global memcpy, __aeabi_memcpy, __aeabi_memcpy4, __aeabi_memcpy8",
    ".type memcpy, %function", ".type __aeabi_memcpy, %function", ".type __aeabi_memcpy4, %function", ".type __aeabi_memcpy8, %function",
    ".thumb_func", "memcpy:", ".thumb_func", "__aeabi_memcpy:", ".thumb_func", "__aeabi_memcpy4:", ".thumb_func", "__aeabi_memcpy8:",
    "mov r3, r0",
    "6: subs r2, #16", "blo 7f",
    "ldr r12, [r1], #4", "str r12, [r3], #4", "ldr r12, [r1], #4", "str r12, [r3], #4",
    "ldr r12, [r1], #4", "str r12, [r3], #4", "ldr r12, [r1], #4", "str r12, [r3], #4", "b 6b",
    "7: adds r2, #16",
    "8: subs r2, #1", "blo 9f", "ldrb r12, [r1], #1", "strb r12, [r3], #1", "b 8b",
    "9: bx lr",
);
