import test from 'node:test';
import assert from 'node:assert/strict';
import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const nativeCjs = require('../index.js');
const nativeEsm = await import('../index.mjs');
const wasm = await import('../wasm/index.js');

await wasm.init();

test('native: ESM and CJS entrypoints both expose identical API', () => {
  assert.equal(nativeCjs.version(), nativeEsm.version());
  assert.equal(typeof nativeEsm.json.loads, 'function');
  assert.equal(typeof nativeEsm.validation.validateRecord, 'function');
  assert.equal(typeof nativeEsm.transform.aggregate, 'function');
  assert.equal(typeof nativeEsm.sql.queryJson, 'function');
});

test('native: json loads, dumps, validate, and batches', () => {
  const raw = '{"service":"rustlift","active":true,"items":[1,2,3]}';
  const parsed = nativeEsm.json.loads(raw);
  assert.equal(parsed.service, 'rustlift');
  assert.equal(parsed.active, true);
  assert.deepEqual(parsed.items, [1, 2, 3]);

  const dumped = nativeEsm.json.dumps(parsed);
  assert.deepEqual(nativeEsm.json.loads(dumped), parsed);
  assert.equal(nativeEsm.json.validate(raw), true);
  assert.equal(nativeEsm.json.validate('{bad'), false);

  const bufParsed = nativeEsm.json.loads(Buffer.from('{"buf":42}', 'utf8'));
  assert.equal(bufParsed.buf, 42);

  const batch = nativeEsm.json.loadsBatch(['{"a":1}', Buffer.from('{"b":2}')]);
  assert.deepEqual(batch, [{ a: 1 }, { b: 2 }]);
  assert.deepEqual(nativeEsm.json.dumpsBatch(batch), ['{"a":1}', '{"b":2}']);
});

test('native & wasm: numeric precision, int vs float, null vs undefined, empty aggregate', () => {
  const maxSafe = Number.MAX_SAFE_INTEGER;
  assert.equal(nativeEsm.json.loads(`{"n":${maxSafe}}`).n, maxSafe);
  assert.equal(wasm.json.loads(`{"n":${maxSafe}}`).n, maxSafe);

  const schema = {
    count: { type: 'int' },
    ratio: { type: 'float', min: 0, max: 1 },
    note: { type: 'string', required: false, nullable: true },
  };

  for (const engine of [nativeEsm, wasm]) {
    assert.deepEqual(engine.validation.validateRecord({ count: 30, ratio: 0.5 }, schema), []);
    assert.deepEqual(engine.validation.validateRecord({ count: 30, ratio: 0.5, note: null }, schema), []);

    // Float passed to 'int' rule must fail
    const intErrs = engine.validation.validateRecord({ count: 30.5, ratio: 0.5 }, schema);
    assert.equal(intErrs.length, 1);

    // Empty aggregate
    const emptyAgg = engine.transform.aggregate([], 'score');
    assert.equal(emptyAgg.count, 0);
    assert.equal(emptyAgg.sum, 0);
    assert.equal(emptyAgg.avg, 0);
    assert.equal(emptyAgg.min ?? null, null);
    assert.equal(emptyAgg.max ?? null, null);

    // Sort with MAX_SAFE_INTEGER and floats
    const sorted = engine.transform.sortBy(
      [{ v: maxSafe }, { v: 1.5 }, { v: 10 }],
      'v',
      false,
    );
    assert.deepEqual(
      sorted.map((x) => x.v),
      [1.5, 10, maxSafe],
    );
  }
});

test('native: validation and transform', () => {
  const schema = {
    name: { type: 'string', minLen: 2 },
    age: { type: 'int', min: 0 },
  };
  const errs = nativeEsm.validation.validateBatch(
    [
      { name: 'Alice', age: 30 },
      { name: 'A', age: -1 },
    ],
    schema,
    10,
  );
  assert.deepEqual(errs[0], []);
  assert.equal(errs[1].length, 2);

  const rows = [
    { id: 1, role: 'admin', score: 10 },
    { id: 2, role: 'user', score: 20 },
    { id: 3, role: 'admin', score: 30 },
  ];
  assert.equal(nativeEsm.transform.filterEq(rows, 'role', 'admin').length, 2);
  assert.deepEqual(nativeEsm.transform.project(rows, ['id']), [{ id: 1 }, { id: 2 }, { id: 3 }]);
  assert.equal(nativeEsm.transform.dedupBy(rows, 'role').length, 2);
  const agg = nativeEsm.transform.aggregate(rows, 'score');
  assert.equal(agg.count, 3);
  assert.equal(agg.sum, 60);
  assert.equal(agg.avg, 20);
  assert.equal(agg.min, 10);
  assert.equal(agg.max, 30);
});

test('wasm: json, validation, and transform', () => {
  const raw = '{"service":"rustlift-wasm","ok":true}';
  const parsed = wasm.json.loads(raw);
  assert.equal(parsed.service, 'rustlift-wasm');
  assert.equal(wasm.json.validate(raw), true);
  assert.equal(wasm.json.validate('{bad'), false);
  assert.equal(wasm.json.loads(new TextEncoder().encode('{"u8":7}')).u8, 7);

  const errs = wasm.validation.validateRecord(
    { name: 'Bob', age: 25 },
    { name: { type: 'string' }, age: { type: 'int', min: 18 } },
  );
  assert.deepEqual(errs, []);

  const agg = wasm.transform.aggregate([{ v: 5 }, { v: 15 }], 'v');
  assert.equal(agg.count, 2);
  assert.equal(agg.sum, 20);
  assert.equal(agg.avg, 10);
});
