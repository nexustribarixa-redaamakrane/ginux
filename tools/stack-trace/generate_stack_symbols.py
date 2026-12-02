#!/usr/bin/env python3
"""Generate the kernel's embedded address-to-source tables from PDB debug data.

The kernel ships without its PDB, but a panic must still name real functions and
source lines. This tool reads the linked image's CodeView/PDB information and
writes a Rust module containing fixed-size tables of link-time `.text` offsets.
`kernel/src/stack_trace.rs` rebases those offsets at runtime from a known anchor
symbol, so a stripped binary still resolves every frame.

Two modes:

  generate  Read --pdb/--efi and write --output.
  check     Compare --efi's `.text` hash with the one recorded in --table.

The table capacities are intentionally fixed. A placeholder build and a
generated build therefore have byte-identical `.text`, which is what lets the
generated addresses describe the final image.
"""

from __future__ import annotations

import argparse
import hashlib
import os
import re
import subprocess
import sys
import tempfile

TEXT_SECTION = ".text"
CODE_SECTION_INDEX = "0001"
ANCHOR_SYMBOL = "ginux_stack_anchor"

LINE_CAPACITY = 65536
FUNCTION_CAPACITY = 4096
FILE_CAPACITY = 256

PATH_LINE = re.compile(r"^(?:[A-Za-z]:[\\/]|/).* \(SHA-256:")
LINE_ENTRY = re.compile(r"(\d+)\s+([0-9A-Fa-f]+)\s+!")
PROC_ENTRY = re.compile(r"S_[GL]PROC32 \[size = \d+\] `([^`]*)`")
PROC_ADDR = re.compile(r"addr = ([0-9A-Fa-f]{4}):([0-9A-Fa-f]+), code size = (\d+)")
PUBLIC_ENTRY = re.compile(r"S_PUB32 \[size = \d+\] `([^`]*)`")
PUBLIC_ADDR = re.compile(r"addr = ([0-9A-Fa-f]{4}):([0-9A-Fa-f]+)")
HEX_CONST = re.compile(r'pub const STACK_TEXT_SHA256: &str\s*=\s*"([0-9a-f]{64})";')


def run(command: list[str]) -> str:
    result = subprocess.run(command, capture_output=True, text=True)
    if result.returncode != 0:
        sys.stderr.write("command failed: %s\n" % " ".join(command))
        sys.stderr.write(result.stderr)
        raise SystemExit(2)
    return result.stdout


def llvm(llvm_bin: str, name: str) -> str:
    return os.path.join(llvm_bin, name)


def rust_string(value: str) -> str:
    out = ['"']
    for character in value:
        code = ord(character)
        if character == '"':
            out.append('\\"')
        elif character == "\\":
            out.append("\\\\")
        elif character == "\n":
            out.append("\\n")
        elif character == "\r":
            out.append("\\r")
        elif character == "\t":
            out.append("\\t")
        elif 0x20 <= code < 0x7F:
            out.append(character)
        elif code <= 0xFF:
            out.append("\\x%02x" % code)
        else:
            out.append("\\u{%x}" % code)
    out.append('"')
    return "".join(out)


def normalize_path(path: str, repo_root: str) -> str:
    path = path.replace("\\", "/")
    root = repo_root.replace("\\", "/").rstrip("/")
    lowered = path.lower()
    if lowered.startswith(root.lower() + "/"):
        return path[len(root) + 1 :]
    marker = "/.cargo/registry/src/"
    if marker in path:
        tail = path.split(marker, 1)[1]
        parts = tail.split("/", 1)
        if len(parts) == 2:
            return "cargo/" + parts[1]
        return "cargo/" + tail
    marker = "/library/"
    if marker in path:
        return "rust/" + path.split(marker, 1)[1]
    if "/rustc/" in path:
        return "rust/" + path.rsplit("/", 1)[-1]
    return path.lstrip("/")


def image_layout(readobj: str, efi: str) -> tuple[int, int, int]:
    header = run([readobj, "--file-headers", efi])
    match = re.search(r"ImageBase:\s*0x([0-9A-Fa-f]+)", header)
    if not match:
        raise SystemExit("could not read the PE image base")
    image_base = int(match.group(1), 16)

    sections = run([readobj, "--sections", efi])
    text = re.search(
        r"Name: \.text \(.*?\)\s*VirtualSize: 0x([0-9A-Fa-f]+)\s*"
        r"VirtualAddress: 0x([0-9A-Fa-f]+)",
        sections,
        re.S,
    )
    if not text:
        raise SystemExit("could not locate the .text section")
    size = int(text.group(1), 16)
    virtual_address = int(text.group(2), 16)
    return image_base, virtual_address, size


def text_hash(objcopy: str, efi: str) -> str:
    with tempfile.TemporaryDirectory() as directory:
        dump = os.path.join(directory, "text.bin")
        run([objcopy, "--dump-section", "%s=%s" % (TEXT_SECTION, dump), efi])
        digest = hashlib.sha256()
        with open(dump, "rb") as handle:
            for block in iter(lambda: handle.read(1024 * 1024), b""):
                digest.update(block)
        return digest.hexdigest()


def parse_lines(dump: str, repo_root: str):
    files: list[str] = []
    file_index: dict[str, int] = {}
    current = None
    rows: dict[int, tuple[int, int]] = {}

    for line in dump.splitlines():
        if PATH_LINE.match(line):
            path = line.split(" (SHA-256:", 1)[0]
            path = normalize_path(path, repo_root)
            if path not in file_index:
                if len(files) >= FILE_CAPACITY:
                    raise SystemExit("more than %d source files; raise FILE_CAPACITY" % FILE_CAPACITY)
                file_index[path] = len(files)
                files.append(path)
            current = file_index[path]
            continue
        if " !" not in line or current is None:
            continue
        for line_number, offset in LINE_ENTRY.findall(line):
            number = int(line_number)
            if number == 0:
                continue
            rows[int(offset, 16)] = (number, current)

    ordered = sorted(rows.items())
    return files, ordered


def frame_record_offset(frame_size: int, callee_saved: int) -> int:
    """Return the byte offset from a function's RBP to its saved caller RBP.

    The UEFI target uses the Windows x64 ABI. With forced frame pointers LLVM
    still emits a frame base at ``RSP + min(local_size, 0x80)`` rounded down to
    16 bytes. Small functions may instead use the classic ``mov RBP, RSP``
    layout, while functions without a local frame have the record at ``RBP``.
    CodeView's S_FRAMEPROC records the local frame size and saved-register
    bytes, which is enough to reproduce that layout without disassembling.
    """
    if frame_size <= 8:
        return 0
    local_size = frame_size - 8
    frame_base = min(local_size, 0x80) & ~0xF
    if frame_base == 0:
        return 0
    return callee_saved + local_size - frame_base


def parse_functions(dump: str):
    functions = []
    pending_name = None
    pending_start = None
    pending_end = None
    frame_size = None
    callee_saved = None
    in_frame_proc = False

    def flush():
        nonlocal pending_name, pending_start, pending_end
        nonlocal frame_size, callee_saved, in_frame_proc
        if pending_start is not None:
            if frame_size is None or callee_saved is None:
                raise SystemExit("missing S_FRAMEPROC for %s" % pending_name)
            offset = frame_record_offset(frame_size, callee_saved)
            functions.append((pending_start, pending_end, offset, pending_name))
        pending_name = None
        pending_start = None
        pending_end = None
        frame_size = None
        callee_saved = None
        in_frame_proc = False

    for line in dump.splitlines():
        match = PROC_ENTRY.search(line)
        if match:
            flush()
            pending_name = match.group(1)
            continue
        if pending_name is None:
            continue
        if pending_start is None:
            match = PROC_ADDR.search(line)
            if match:
                # llvm-pdbutil prints proc/public section offsets in decimal
                # while line-table offsets are hexadecimal.
                section = match.group(1)
                start, size = int(match.group(2)), int(match.group(3))
                if section == CODE_SECTION_INDEX and size > 0:
                    pending_start, pending_end = start, start + size
                continue
        if "S_FRAMEPROC" in line:
            in_frame_proc = True
            continue
        if not in_frame_proc:
            continue
        match = re.search(r"size = (\d+), padding size = (\d+), offset to padding = (\d+)", line)
        if match:
            frame_size = int(match.group(1))
            continue
        match = re.search(r"bytes of callee saved registers = (\d+)", line)
        if match:
            callee_saved = int(match.group(1))
            in_frame_proc = False
    flush()
    functions.sort(key=lambda entry: (entry[0], entry[1]))
    for index in range(1, len(functions)):
        previous = functions[index - 1]
        current = functions[index]
        if current[0] < previous[0]:
            raise SystemExit("PDB function ranges are not ordered")
    return functions


def parse_pdb_identity(dump: str):
    """Return the GUID/Age recorded in the PDB summary, or None."""
    guid = re.search(r"GUID:\s*\{([0-9A-Fa-f-]+)\}", dump)
    age = re.search(r"^\s*Age:\s*(\d+)\s*$", dump, re.M)
    if not guid or not age:
        return None
    return guid.group(1).replace("-", "").lower(), int(age.group(1))


def parse_image_pdb_identity(dump: str):
    """Return the CodeView GUID/Age recorded in the EFI debug directory."""
    guid = re.search(r"PDBGUID:\s*\(([^)]*)\)", dump)
    age = re.search(r"PDBAge:\s*(\d+)", dump)
    if not guid or not age:
        return None
    raw = [int(part, 16) for part in guid.group(1).split()]
    if len(raw) != 16:
        return None
    # The first three fields are stored little-endian, the last eight as bytes.
    first = raw[0:4][::-1]
    second = raw[4:6][::-1]
    third = raw[6:8][::-1]
    rest = raw[8:16]
    value = "".join("%02x" % byte for byte in first + second + third + rest)
    return value, int(age.group(1))


def verify_pdb_identity(readobj: str, pdbutil: str, efi: str, pdb: str) -> None:
    """Reject a PDB that does not describe the linked EFI image.

    A release directory can contain a hashed PDB from an earlier link. Using the
    wrong file silently shifts every anchor and source line, so compare the
    CodeView GUID/Age in the image with the PDB summary before reading symbols.
    """
    image = parse_image_pdb_identity(run([readobj, "--coff-debug-directory", efi]))
    summary = parse_pdb_identity(run([pdbutil, "dump", "-summary", pdb]))
    if image is None or summary is None:
        raise SystemExit("could not verify that %s matches %s" % (pdb, efi))
    if image != summary:
        raise SystemExit(
            "PDB does not match image: %s has GUID/Age %s, %s has %s"
            % (pdb, summary, efi, image)
        )


def parse_publics(dump: str, text_size: int, functions):
    """Return code public symbols that have no S_GPROC32 function record.

    Global assembly entry points (for example ``ginux_kernel_stack_entry``)
    appear only in the PDB public stream. They have no frame metadata, so the
    walker treats their frame offset as unknown and stops there, but their real
    symbol name is still available for the trace.
    """
    items = []
    pending_name = None
    for line in dump.splitlines():
        match = PUBLIC_ENTRY.search(line)
        if match:
            pending_name = match.group(1)
            continue
        if pending_name is None:
            continue
        match = PUBLIC_ADDR.search(line)
        if not match:
            continue
        name = pending_name
        pending_name = None
        if match.group(1) != CODE_SECTION_INDEX:
            continue
        start = int(match.group(2))
        if start >= text_size:
            continue
        if any(low <= start < high for low, high, _, _ in functions):
            continue
        items.append((start, name))
    items.sort()
    return items


def merge_public_functions(functions, publics, text_size):
    """Append public-only symbols with ranges bounded by the next known start."""
    ordered = sorted(functions, key=lambda entry: (entry[0], entry[1]))
    starts = sorted({entry[0] for entry in ordered} | {start for start, _ in publics})
    merged = list(ordered)
    for start, name in publics:
        index = starts.index(start) + 1
        end = starts[index] if index < len(starts) else text_size
        if end <= start:
            continue
        merged.append((start, end, 0xFFFFFFFF, name))
    merged.sort(key=lambda entry: (entry[0], entry[1]))
    return merged


def parse_anchor(dump: str) -> int:
    pending = None
    for line in dump.splitlines():
        match = PUBLIC_ENTRY.search(line)
        if match:
            pending = match.group(1)
            continue
        if pending != ANCHOR_SYMBOL:
            continue
        match = PUBLIC_ADDR.search(line)
        if match:
            if match.group(1) != CODE_SECTION_INDEX:
                raise SystemExit("anchor symbol is not in the code section")
            return int(match.group(2))
    raise SystemExit("anchor symbol %s is missing from the PDB" % ANCHOR_SYMBOL)


def emit(output: str, header: str, text_link: int, text_size: int, anchor: int,
         digest: str, files: list[str], lines, functions) -> None:
    if len(lines) > LINE_CAPACITY:
        raise SystemExit("more than %d line entries; raise LINE_CAPACITY" % LINE_CAPACITY)
    if len(functions) > FUNCTION_CAPACITY:
        raise SystemExit("more than %d functions; raise FUNCTION_CAPACITY" % FUNCTION_CAPACITY)

    pieces = [
        "// Generated by tools/stack-trace/generate_stack_symbols.py. Do not edit.",
        "// %s" % header,
        "// Real link-time .text offsets extracted from the image's CodeView/PDB",
        "// debug information. Fixed capacities keep the generated and bootstrap",
        "// images byte-identical in .text.",
        "",
        "#[derive(Clone, Copy)]",
        "pub struct StackMeta {",
        "    pub text_link: u64,",
        "    pub text_size: u64,",
        "    pub anchor_link: u64,",
        "}",
        "",
        "#[derive(Clone, Copy)]",
        "pub struct StackLine {",
        "    pub offset: u32,",
        "    pub line: u32,",
        "    pub file: u16,",
        "}",
        "",
        "impl StackLine {",
        "    pub const EMPTY: StackLine = StackLine {",
        "        offset: u32::MAX,",
        "        line: 0,",
        "        file: 0,",
        "    };",
        "}",
        "",
        "#[derive(Clone, Copy)]",
        "pub struct StackFunction {",
        "    pub start: u32,",
        "    pub end: u32,",
        "    pub frame_offset: u32,",
        "    pub name: &'static str,",
        "}",
        "",
        "impl StackFunction {",
        "    pub const EMPTY: StackFunction = StackFunction {",
        "        start: u32::MAX,",
        "        end: u32::MAX,",
        "        frame_offset: 0,",
        "        name: \"\",",
        "    };",
        "}",
        "",
        "#[allow(dead_code)]",
        "pub const STACK_TEXT_SHA256: &str =",
        '    "%s";' % digest,
        "",
        "pub static STACK_META: StackMeta = StackMeta {",
        "    text_link: 0x%016x," % text_link,
        "    text_size: 0x%x," % text_size,
        "    anchor_link: 0x%016x," % anchor,
        "};",
        "",
        "const FILE_ROWS: &[&str] = &[",
    ]
    pieces.extend("    %s," % rust_string(name) for name in files)
    pieces.append("];")
    pieces.extend(
        [
            "",
            "pub static STACK_FILE_NAMES: [&str; crate::stack_trace::FILE_CAPACITY] = {",
            "    let mut table = [\"\"; crate::stack_trace::FILE_CAPACITY];",
            "    let mut index = 0;",
            "    while index < FILE_ROWS.len() {",
            "        table[index] = FILE_ROWS[index];",
            "        index += 1;",
            "    }",
            "    table",
            "};",
            "",
            "const LINE_ROWS: &[(u32, u32, u16)] = &[",
        ]
    )
    pieces.extend("    (0x%x, %d, %d)," % (offset, number, file) for offset, (number, file) in lines)
    pieces.append("];")
    pieces.extend(
        [
            "",
            "pub static STACK_LINES: [StackLine; crate::stack_trace::LINE_CAPACITY] = {",
            "    let mut table = [StackLine::EMPTY; crate::stack_trace::LINE_CAPACITY];",
            "    let mut index = 0;",
            "    while index < LINE_ROWS.len() {",
            "        table[index] = StackLine {",
            "            offset: LINE_ROWS[index].0,",
            "            line: LINE_ROWS[index].1,",
            "            file: LINE_ROWS[index].2,",
            "        };",
            "        index += 1;",
            "    }",
            "    table",
            "};",
            "",
            "const FUNCTION_ROWS: &[(u32, u32, u32, &str)] = &[",
        ]
    )
    pieces.extend(
        "    (0x%x, 0x%x, %s, %s),"
        % (
            start,
            end,
            "u32::MAX" if frame_offset == 0xFFFFFFFF else str(frame_offset),
            rust_string(name),
        )
        for start, end, frame_offset, name in functions
    )
    pieces.append("];")
    pieces.extend(
        [
            "",
            "pub static STACK_FUNCTIONS: [StackFunction; crate::stack_trace::FUNCTION_CAPACITY] = {",
            "    let mut table = [StackFunction::EMPTY; crate::stack_trace::FUNCTION_CAPACITY];",
            "    let mut index = 0;",
            "    while index < FUNCTION_ROWS.len() {",
            "        table[index] = StackFunction {",
            "            start: FUNCTION_ROWS[index].0,",
            "            end: FUNCTION_ROWS[index].1,",
            "            frame_offset: FUNCTION_ROWS[index].2,",
            "            name: FUNCTION_ROWS[index].3,",
            "        };",
            "        index += 1;",
            "    }",
            "    table",
            "};",
            "",
        ]
    )

    temporary = output + ".tmp"
    with open(temporary, "w", encoding="utf-8", newline="\n") as handle:
        handle.write("\n".join(pieces))
    os.replace(temporary, output)


def generate(args) -> None:
    pdbutil = llvm(args.llvm_bin, "llvm-pdbutil")
    readobj = llvm(args.llvm_bin, "llvm-readobj")
    objcopy = llvm(args.llvm_bin, "llvm-objcopy")

    image_base, text_virtual, text_size = image_layout(readobj, args.efi)
    text_link = image_base + text_virtual

    verify_pdb_identity(readobj, pdbutil, args.efi, args.pdb)

    line_dump = run([pdbutil, "dump", "-l", args.pdb])
    symbol_dump = run([pdbutil, "dump", "-symbols", args.pdb])
    public_dump = run([pdbutil, "dump", "-publics", args.pdb])

    files, lines = parse_lines(line_dump, args.repo_root)
    functions = parse_functions(symbol_dump)
    publics = parse_publics(public_dump, text_size, functions)
    functions = merge_public_functions(functions, publics, text_size)
    anchor_offset = parse_anchor(public_dump)
    if anchor_offset >= text_size:
        raise SystemExit("anchor offset is outside .text")

    digest = text_hash(objcopy, args.efi)
    header = "image=%s text=0x%x+0x%x anchor=0x%x lines=%d functions=%d files=%d" % (
        os.path.basename(args.efi),
        text_link,
        text_size,
        text_link + anchor_offset,
        len(lines),
        len(functions),
        len(files),
    )
    emit(args.output, header, text_link, text_size, text_link + anchor_offset, digest,
         files, lines, functions)
    print(header)
    print("wrote %s" % args.output)


def check(args) -> None:
    readobj = llvm(args.llvm_bin, "llvm-readobj")
    objcopy = llvm(args.llvm_bin, "llvm-objcopy")
    with open(args.table, "r", encoding="utf-8") as handle:
        recorded = HEX_CONST.search(handle.read())
    if not recorded:
        raise SystemExit("no STACK_TEXT_SHA256 in %s" % args.table)
    actual = text_hash(objcopy, args.efi)
    image_base, text_virtual, text_size = image_layout(readobj, args.efi)
    if actual != recorded.group(1):
        sys.stderr.write(
            "stack symbols are stale for %s\n  recorded .text sha256 %s\n  actual   .text sha256 %s\n"
            % (os.path.basename(args.efi), recorded.group(1), actual)
        )
        raise SystemExit(1)
    print(
        ".text matches embedded symbols: sha256=%s link=0x%x size=0x%x"
        % (actual, image_base + text_virtual, text_size)
    )


def main() -> None:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--llvm-bin", default=os.environ.get("LLVM_BIN", "/usr/lib/llvm-18/bin"))
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--verify-pdb", action="store_true")
    parser.add_argument("--pdb")
    parser.add_argument("--efi", required=True)
    parser.add_argument("--output")
    parser.add_argument("--table")
    parser.add_argument("--repo-root", default=os.getcwd())
    args = parser.parse_args()
    if args.check:
        if not args.table:
            parser.error("--check requires --table")
        check(args)
    elif args.verify_pdb:
        if not args.pdb:
            parser.error("--verify-pdb requires --pdb")
        verify_pdb_identity(
            llvm(args.llvm_bin, "llvm-readobj"),
            llvm(args.llvm_bin, "llvm-pdbutil"),
            args.efi,
            args.pdb,
        )
        print("PDB matches image: %s" % os.path.basename(args.pdb))
    else:
        if not args.pdb or not args.output:
            parser.error("generation requires --pdb and --output")
        generate(args)


if __name__ == "__main__":
    main()
