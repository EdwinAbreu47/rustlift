# rustlift

**Universal High-Performance Engine for TypeScript, Node.js, and WebAssembly — Powered by Rust.**

RustLift delegates CPU-intensive JSON parsing/serialization, schema validation, collection transforms, and direct SQL-to-JSON queries to a native Rust core.

## Installation

```bash
npm install rustlift
```

## Quick Start (Node.js / TypeScript Native)

```ts
import { json, validation, transform } from 'rustlift';

// High-speed JSON parsing & serialization
const data = json.loads<{ service: string; active: boolean }>('{"service":"rustlift","active":true}');
const serialized = json.dumps(data);
const isValid = json.validate('{"ok":true}');

// Compiled schema validation (parallelized via Rayon for large batches)
const errors = validation.validateBatch(
  [{ name: 'Alice', age: 30 }, { name: 'Bob', age: -5 }],
  {
    name: { type: 'string', minLen: 2 },
    age: { type: 'int', min: 0 },
  },
);

// Collection transforms
const adults = transform.filterEq([{ name: 'Alice', role: 'admin' }], 'role', 'admin');
const stats = transform.aggregate([{ price: 10 }, { price: 20 }], 'price');
```

## WebAssembly (`rustlift/wasm`) — Browsers & Edge

```ts
import { init, json, validation, transform } from 'rustlift/wasm';

await init();

const parsed = json.loads<{ hello: string }>('{"hello":"wasm"}');
const valid = json.validate('{"hello":"wasm"}');
```

## Platform Support & Numeric Notes

- **Native N-API (`rustlift`)**: CI builds precompiled `.node` binaries for `win32-x64-msvc`, `linux-x64-gnu`, `linux-arm64-gnu`, `darwin-x64`, and `darwin-arm64`.
- **WebAssembly (`rustlift/wasm`)**: Universal `.wasm` binary for browsers, Edge workers, and Node.js (`json`, `validation`, `transform`; `sql` is native-only).
- **Numeric Precision**: JavaScript `number` is IEEE-754 64-bit float (`Number.MAX_SAFE_INTEGER` = `9007199254740991`). In `validation`, `int` requires an exact integer (e.g. `30` passes, `30.5` fails), while `float` accepts any finite number.

## License

Apache-2.0
