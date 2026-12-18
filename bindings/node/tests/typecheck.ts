import { json, validation, transform, sql, version } from 'rustlift';
import {
  init,
  json as wasmJson,
  validation as wasmVal,
  transform as wasmTransform,
} from 'rustlift/wasm';

interface User {
  id: number;
  name: string;
  role: string;
  age: number;
}

const v: string = version();
const parsed: User = json.loads<User>('{"id":1,"name":"Alice","role":"admin","age":30}');
const batch: User[] = json.loadsBatch<User>(['{"id":1,"name":"Alice","role":"admin","age":30}']);
const dumped: string = json.dumps(parsed);
const valid: boolean = json.validate(dumped);

const singleErrs: string[] = validation.validateRecord(parsed, {
  name: { type: 'string', minLen: 2 },
  age: { type: 'int', min: 0 },
});
const errs: string[][] = validation.validateBatch(batch, {
  name: { type: 'string', minLen: 2 },
  age: { type: 'int', min: 0 },
});

const filtered: User[] = transform.filterEq(batch, 'role', 'admin');
const projected: Array<Partial<User>> = transform.project(filtered, ['id', 'name']);
const sorted: User[] = transform.sortBy(filtered, 'age', true);
const agg = transform.aggregate(sorted, 'age');

async function checkWasm() {
  await init();
  const w: User = wasmJson.loads<User>('{"id":1,"name":"Alice","role":"admin","age":30}');
  const we: string[] = wasmVal.validateRecord(w, { name: { type: 'string' } });
  const wf: User[] = wasmTransform.filterEq([w], 'role', 'admin');
  const wa = wasmTransform.aggregate(wf, 'age');
  return { v, valid, singleErrs, errs, projected, agg, we, wa, sql };
}

void checkWasm;
