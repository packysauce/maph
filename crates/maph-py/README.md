# maph-py

`maph` as a Python extension module, for Blender.

```python
import maph
maph.version()            # "maph 0.1.0"
maph.claims("unit")       # the crate's registry, inside Blender
maph.build(json, "Name")  # a graph becomes nodes
```

## why this exists

The JSON path carries a graph to another process; this carries it **into the same one**. When `nodes.new` refuses a
`bl_idname`, or a link names a socket that is not there, the failure comes back as an exception naming the node — not
as a file that opened wrong later.

## build

```sh
maturin build --release --out ../../blender/extension/maph/wheels     # one abi3 wheel per platform
```

Blender 5.x runs CPython 3.13 (`cpython-313-darwin` on macOS), and an abi3 wheel built for 3.13 imports there
unchanged. The wheel is bundled by `blender/extension/maph/blender_manifest.toml`.

## the trap worth remembering

Do **not** copy `target/debug/libmaph_py.dylib` into place by hand. Cargo's cdylib records an install name
pointing back into `target/`, so the copy loads a *second* copy of the Rust statics and macOS kills the process with
`Killed: 9` and no output. The wheel maturin builds has `@rpath/...` and links nothing but the system libraries.
