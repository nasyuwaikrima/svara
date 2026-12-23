# Examples

The `examples/` directory contains small programs that compile with the current compiler.

## Run an example

```sh
./build/native/svarac-gen2 examples/hello.svr -o /tmp/hello
/tmp/hello
```

Or with the wrapper after install:

```sh
svara run examples/hello.svr
```

Check an example without writing an output binary:

```sh
./build/native/svarac-gen2 examples/hello.svr --check
```

## Included examples

- `hello.svr` — minimal hello world using scalar/string `print` and `main`; text output wraps the raw-pointer `print("...")` call in `unsafe`
- `fibonacci.svr` — loop-based Fibonacci sequence
- `struct_pointer.svr` — structs, pointers, `&mut`, field access, and `unsafe fn`
- `features_090.svr` — exercise of enums, consts, casts, unsafe pointer ops, layout, and zero-init

All examples are compiled by both `gen2` and `gen3`, compared for identical output binaries, and must exit with code 0 in `./bootstrap examples`.

Examples should reflect implemented behavior. If an example and the docs disagree, treat it as a bug to fix (either the example/docs or the compiler).
