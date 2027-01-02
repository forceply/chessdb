#!/usr/bin/env python3
"""Retain targeted actual symbol sizes and assembly; no executable artifacts."""
import pathlib, subprocess, sys
binary, output = map(pathlib.Path, sys.argv[1:])
raw = subprocess.check_output(["nm", "-S", "--defined-only", str(binary)], text=True)
lines = [line.split(maxsplit=3) for line in raw.splitlines()]
symbols = [line for line in lines if len(line) == 4 and line[2] in ("T", "t", "W", "w")]
names = "\n".join(line[3] for line in symbols) + "\n"
demangled = subprocess.check_output(["c++filt", "-s", "rust"], input=names, text=True).splitlines()
assert len(demangled) == len(symbols)
need = ("FragmentExistence", "MainlineKernelState", "CompiledBoard", "observe_id_board",
        "observe_witness_impl", "pressure_finite_guard::support::run", "pressure_finite_guard::main")
selected = [(line, name) for line, name in zip(symbols, demangled) if any(x in name for x in need)]
with output.open("w") as f:
    f.write(subprocess.check_output(["size", str(binary)], text=True))
    for line, name in selected:
        f.write(" ".join(line) + "\t" + name + "\n")
    f.write("\nNo separate symbol may mean inlining; this is not proof of absent execution.\n")
    for line, name in selected:
        size = int(line[1], 16)
        if size > 65536:
            f.write(f"\nAssembly omitted for large symbol {name} ({size} bytes)\n")
            continue
        f.write("\n" + name + "\n")
        f.write(subprocess.check_output(["objdump", "-d", "--disassemble=" + line[3], str(binary)], text=True))
