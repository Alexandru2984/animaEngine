#!/usr/bin/env python3
"""A 64-bit Windows .exe's base relocations, checked and applied.

Windows loads an executable built with ASLR (`--dynamicbase`, the
default) at an address of its own choosing, and patches every absolute
address in the image by the difference from the preferred base, as the
base relocation table lists them. Wine loads it at its preferred base,
so nothing is patched there and a wrong entry in that table goes
unseen.

Rust 1.101 moved x86_64-pc-windows-gnu to the PE's own thread-local
storage, which reaches each variable by a 32-bit offset from the start
of the thread's block (an IMAGE_REL_AMD64_SECREL relocation). GNU ld
before 2.44 also lists those offsets as 32-bit absolute addresses to
patch (IMAGE_REL_BASED_HIGHLOW), so Windows shifts every one of them by
the load delta and the first thread-local read in `main`, before any of
our code, faults (0xc0000005). 1.7.0 shipped that way: built on Ubuntu
24.04 (binutils 2.42) it did not start on Windows at all, while Wine
ran it.

    scripts/pe-relocs.py check EXE...
        Fails on a HIGHLOW entry: a 64-bit image has no 32-bit absolute
        address the loader could patch, so every one is a linker error.
    scripts/pe-relocs.py rebase EXE OUT [DELTA]
        Writes OUT, the image as Windows would map it DELTA bytes above
        its preferred base (default 0x10000000), with that as its new
        preferred base: under Wine it then runs with exactly the bytes
        it would have on Windows.

Stdlib only.
"""
import struct
import sys

IMAGE_REL_BASED_ABSOLUTE = 0
IMAGE_REL_BASED_HIGHLOW = 3
IMAGE_REL_BASED_DIR64 = 10
PE32_PLUS = 0x20B
BASERELOC_DIRECTORY = 5


class Image:
    def __init__(self, data):
        self.data = bytearray(data)
        if self.data[:2] != b"MZ":
            raise ValueError("not an MZ executable")
        self.pe = struct.unpack_from("<I", self.data, 0x3C)[0]
        if self.data[self.pe:self.pe + 4] != b"PE\0\0":
            raise ValueError("no PE signature")
        nsections = struct.unpack_from("<H", self.data, self.pe + 6)[0]
        optsize = struct.unpack_from("<H", self.data, self.pe + 20)[0]
        self.opt = self.pe + 24
        self.magic = struct.unpack_from("<H", self.data, self.opt)[0]
        if self.magic != PE32_PLUS:
            raise ValueError(f"not a 64-bit (PE32+) image: magic {self.magic:#x}")
        self.image_base = struct.unpack_from("<Q", self.data, self.opt + 24)[0]
        ndirs = struct.unpack_from("<I", self.data, self.opt + 108)[0]
        self.dirs = [struct.unpack_from("<II", self.data, self.opt + 112 + 8 * i) for i in range(ndirs)]
        self.sections = []
        first = self.opt + optsize
        for i in range(nsections):
            o = first + 40 * i
            name = bytes(self.data[o:o + 8]).rstrip(b"\0").decode("ascii", "replace")
            vsize, va, rawsize, rawptr = struct.unpack_from("<IIII", self.data, o + 8)
            self.sections.append((name, va, vsize, rawptr, rawsize))

    def offset(self, rva):
        for _, va, _, rawptr, rawsize in self.sections:
            if va <= rva < va + rawsize:
                return rawptr + rva - va
        raise ValueError(f"RVA {rva:#x} is in no section's file data")

    def section_of(self, rva):
        for name, va, vsize, _, rawsize in self.sections:
            if va <= rva < va + max(vsize, rawsize):
                return name
        return "?"

    def relocations(self):
        """(kind, RVA) of every base relocation, padding left out."""
        if len(self.dirs) <= BASERELOC_DIRECTORY:
            return []
        rva, size = self.dirs[BASERELOC_DIRECTORY]
        out = []
        if not size:
            return out
        pos = self.offset(rva)
        end = pos + size
        while pos + 8 <= end:
            page, block = struct.unpack_from("<II", self.data, pos)
            if block < 8:
                raise ValueError(f"bad relocation block size {block} at {pos:#x}")
            for i in range((block - 8) // 2):
                entry = struct.unpack_from("<H", self.data, pos + 8 + 2 * i)[0]
                kind, off = entry >> 12, entry & 0xFFF
                if kind != IMAGE_REL_BASED_ABSOLUTE:
                    out.append((kind, page + off))
            pos += block
        return out

    def rebase(self, delta):
        """Patches the image as the loader does for a load `delta` bytes
        above its preferred base, and makes that the preferred base."""
        for kind, rva in self.relocations():
            o = self.offset(rva)
            if kind == IMAGE_REL_BASED_DIR64:
                v = struct.unpack_from("<Q", self.data, o)[0]
                struct.pack_into("<Q", self.data, o, (v + delta) & 0xFFFFFFFFFFFFFFFF)
            elif kind == IMAGE_REL_BASED_HIGHLOW:
                v = struct.unpack_from("<I", self.data, o)[0]
                struct.pack_into("<I", self.data, o, (v + delta) & 0xFFFFFFFF)
            else:
                raise ValueError(f"relocation type {kind} at RVA {rva:#x} is not handled")
        self.image_base += delta
        struct.pack_into("<Q", self.data, self.opt + 24, self.image_base)


def check(paths):
    status = 0
    for path in paths:
        with open(path, "rb") as f:
            image = Image(f.read())
        relocs = image.relocations()
        bad = [rva for kind, rva in relocs if kind == IMAGE_REL_BASED_HIGHLOW]
        if bad:
            status = 1
            where = ", ".join(f"{image.image_base + rva:#x} ({image.section_of(rva)})" for rva in bad[:5])
            print(f"{path}: {len(bad)} 32-bit absolute (HIGHLOW) base relocations in a 64-bit image, "
                  f"which Windows patches wrongly when ASLR moves it: {where}"
                  f"{' …' if len(bad) > 5 else ''}. Link with GNU ld 2.44 or newer.", file=sys.stderr)
        else:
            print(f"{path}: {len(relocs)} base relocations, none HIGHLOW")
    return status


def main(argv):
    if len(argv) >= 2 and argv[0] == "check":
        return check(argv[1:])
    if len(argv) in (3, 4) and argv[0] == "rebase":
        delta = int(argv[3], 0) if len(argv) == 4 else 0x10000000
        if delta % 0x10000:
            print("pe-relocs.py: the delta must be a multiple of 64 KiB, as a load address is",
                  file=sys.stderr)
            return 2
        with open(argv[1], "rb") as f:
            image = Image(f.read())
        image.rebase(delta)
        with open(argv[2], "wb") as f:
            f.write(image.data)
        return 0
    print("usage: pe-relocs.py check EXE...\n"
          "       pe-relocs.py rebase EXE OUT [DELTA]", file=sys.stderr)
    return 2


if __name__ == "__main__":
    try:
        sys.exit(main(sys.argv[1:]))
    except (ValueError, struct.error) as e:
        print(f"pe-relocs.py: not a 64-bit PE image this can read: {e}", file=sys.stderr)
        sys.exit(2)
