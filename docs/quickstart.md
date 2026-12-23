# Quick Start

## Requirements

- Linux x86-64
- A working shell
- No external compiler toolchain is required for the normal bootstrap path (the repo includes `seed/svarac` and its digest in `seed/SHA256`)

## Build the compiler

```sh
git clone https://github.com/nasyuwaikrima/svara.git
cd svara
./seed/svarac tools/bootstrap.svr -o bootstrap
./bootstrap build
```

This produces:

- `build/native/svarac-gen2`
- `build/native/svarac-gen3` (must be byte-identical to gen2)

## Run tests

```sh
./bootstrap test
./bootstrap examples
```

`bootstrap test` covers the manifest-driven native corpus, golden stderr snapshots, `--check`, multifile cases, CLI/resource/output limits, and metadata/seed consistency.

## Hello world

Create `hello.svr`:

```svara
fn main() -> i64 {
    // Printing text passes a raw *u8; 0.13 requires an unsafe context.
    unsafe {
        print("Hello, Svara\n")
    }
    return 0
}
```

Compile and run:

```sh
./build/native/svarac-gen2 hello.svr -o hello
./hello
```

Check syntax/types without writing an ELF:

```sh
./build/native/svarac-gen2 hello.svr --check
```

Scalar `print` (integer/bool/enum), `close`, `exit`, and `arg_count` remain safe outside `unsafe`; text/raw-pointer output requires `unsafe` until safe slice wrappers arrive.

## Multi-file compile

Pass multiple `.svr` files; they are compiled as one unit (up to 256 files, 1 MiB each, 2 MiB total):

```sh
./build/native/svarac-gen2 a.svr b.svr main.svr -o app
```

## Format source

```sh
./build/native/svarac-gen2 tools/format.svr -o svara-fmt
./svara-fmt --check hello.svr
./svara-fmt hello.svr
```

## Install (optional)

```sh
./install.sh
# then:
svara run examples/hello.svr
```
