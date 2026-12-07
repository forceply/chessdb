# Illustrative compiler probe

Rust 1.88.0, optimized x86-64 Linux, direct slice summation vs a generic borrowed trait method. This is only a feasibility demonstration, not an actual engine performance test.

Compiler merged the symbols: True.

```asm
	.section	.text.direct,"ax",@progbits
	.globl	direct
	.type	direct,@function
direct:
	.size	direct, .Lfunc_end0-direct
	.globl	shared
	.type	shared,@function
.set shared, direct
```
