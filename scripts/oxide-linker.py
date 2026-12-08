#!/usr/bin/env python3
"""Cargo linker wrapper for Oxide's RV64 kernel."""
import os
import pathlib
import re
import subprocess
import sys
import tempfile

SECTIONS = ('info', 'abbrev', 'line', 'str', 'line_str', 'addr',
            'ranges', 'rnglists', 'str_offsets', 'aranges', 'loc', 'loclists')

def run(*args):
    subprocess.run(args, check=True)

def capture(*args):
    return subprocess.check_output(args, text=True)

def real_linker():
    if os.environ.get('OXIDE_REAL_LINKER'):
        return os.environ['OXIDE_REAL_LINKER']
    rustc = os.environ.get('RUSTC', 'rustc')
    sysroot = pathlib.Path(capture(rustc, '--print', 'sysroot').strip())
    host = next(line.split(': ', 1)[1] for line in capture(rustc, '-vV').splitlines()
                if line.startswith('host: '))
    return str(sysroot / 'lib' / 'rustlib' / host / 'bin' / 'rust-lld')

def sections(elf):
    return set(re.findall(r'^\s*\[\s*\d+\]\s+(\S+)',
                          capture('llvm-readelf', '-SW', str(elf)), re.M))

def text_symbols(elf):
    return sorted(line.strip() for line in capture('llvm-nm', '-n', str(elf)).splitlines()
                  if re.match(r'^\s*[0-9a-fA-F]+\s+[Tt]\s+', line))

def main():
    args = sys.argv[1:]
    linker = real_linker()
    prefix = [linker] if '-flavor' in args else [linker, '-flavor', 'gnu']
    # Rustc normally supplies -o as a separate argument. Fail explicitly
    # rather than silently mishandle a response file containing the output.
    if '-o' not in args:
        if any(a.startswith('@') for a in args):
            raise RuntimeError('output path hidden in response file; wrapper needs adaptation')
        run(*prefix, *args)
        return
    i = args.index('-o') + 1
    output = pathlib.Path(args[i]).absolute()
    with tempfile.TemporaryDirectory(prefix='.oxide-link-', dir=output.parent) as tmp:
        tmp = pathlib.Path(tmp)
        first = tmp / 'first.elf'
        first_args = args.copy()
        first_args[i] = str(first)
        run(*prefix, *first_args)
        names = sections(first)
        # Do not modify unrelated target binaries or stripped release kernels.
        if '.kernel_debug' not in names or '.debug_info' not in names or os.environ.get('OXIDE_EMBED_DEBUG') == '0':
            os.replace(first, output)
            return
        asm = tmp / 'debug.s'
        lines = []
        dump_args = []
        for name in SECTIONS:
            if '.debug_' + name not in names:
                continue
            blob = tmp / (name + '.bin')
            dump_args.extend(['--dump-section', '.debug_' + name + '=' + str(blob)])
            lines.extend([f'.section .kernel_debug.{name}, "a", @progbits',
                          f'.incbin "{blob.name}"'])
        run('llvm-objcopy', *dump_args, str(first), str(tmp / 'copy.elf'))
        asm.write_text('\n'.join(lines) + '\n')
        obj = tmp / 'debug.o'
        subprocess.run([os.environ.get('OXIDE_CLANG', 'clang'), '--target=riscv64-unknown-none-elf',
                        '-march=rv64gc', '-mabi=lp64d', '-c', asm.name, '-o', obj.name],
                       cwd=tmp, check=True)
        final = tmp / 'final.elf'
        final_args = args.copy()
        final_args[i] = str(final)
        run(*prefix, *final_args, str(obj))
        if text_symbols(first) != text_symbols(final):
            raise RuntimeError('text symbols changed between links; refusing stale DWARF')
        # Verify that the embedded section exists, is nonempty and allocatable.
        table = capture('llvm-readelf', '-SW', str(final))
        match = re.search(r'^\s*\[\s*\d+\]\s+\.kernel_debug\s+PROGBITS\s+\S+\s+\S+\s+([0-9a-fA-F]+)\s+\S+\s+(\S+)', table, re.M)
        if not match or not int(match[1], 16) or 'A' not in match[2]:
            raise RuntimeError('embedded DWARF section missing, empty or non-allocatable')
        os.replace(final, output)
        print(f'Oxide: embedded {int(match[1], 16):,} bytes of DWARF', file=sys.stderr)

if __name__ == '__main__':
    try:
        main()
    except (OSError, RuntimeError, subprocess.CalledProcessError) as exc:
        print(f'oxide-linker: {exc}', file=sys.stderr)
        sys.exit(1)

