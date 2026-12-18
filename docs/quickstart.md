# Quick Start

## Requirements

- Linux x86-64
- A working shell
- No external compiler toolchain is required for the normal bootstrap path (the repo includes `seed/svarac`)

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

## Hello world

Create `hello.svr`:

```svara
fn main() -> i64 {
    print("Hello, Svara\n")
    return 0
}
```

Compile and run:

```sh
./build/native/svarac-gen2 hello.svr -o hello
./hello
```

## Multi-file compile

Pass multiple `.svr` files; they are compiled as one unit:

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
