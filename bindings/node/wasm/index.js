import initWasm, {
  version as wasmVersion,
  json_loads,
  json_dumps,
  json_validate,
  json_loads_batch,
  json_dumps_batch,
  validation_validate_record,
  validation_validate_batch,
  transform_filter_eq,
  transform_project,
  transform_sort_by,
  transform_dedup_by,
  transform_group_by,
  transform_aggregate,
} from './pkg/rustlift_wasm.js';

let initialized = false;

export async function init(moduleOrPath) {
  if (initialized) return;
  if (!moduleOrPath && typeof process !== 'undefined' && process.versions?.node) {
    const fs = await import('node:fs/promises');
    const url = new URL('./pkg/rustlift_wasm_bg.wasm', import.meta.url);
    const bytes = await fs.readFile(url);
    await initWasm({ module_or_path: bytes });
  } else {
    await initWasm(moduleOrPath ? { module_or_path: moduleOrPath } : undefined);
  }
  initialized = true;
}

export function version() {
  return wasmVersion();
}

export const json = {
  loads: (data) => json_loads(data),
  dumps: (obj) => json_dumps(obj),
  validate: (data) => json_validate(data),
  loadsBatch: (items) => json_loads_batch(items),
  dumpsBatch: (items) => json_dumps_batch(items),
};

export const validation = {
  validateRecord: (record, schema) => validation_validate_record(record, schema),
  validateBatch: (records, schema, parallelThreshold) =>
    validation_validate_batch(records, schema, parallelThreshold),
};

export const transform = {
  filterEq: (records, field, expected) => transform_filter_eq(records, field, expected),
  project: (records, fields) => transform_project(records, fields),
  sortBy: (records, field, descending) => transform_sort_by(records, field, descending),
  dedupBy: (records, field) => transform_dedup_by(records, field),
  groupBy: (records, field) => transform_group_by(records, field),
  aggregate: (records, field) => transform_aggregate(records, field),
};

export default {
  init,
  version,
  json,
  validation,
  transform,
};
