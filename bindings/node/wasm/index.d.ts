export interface FieldRuleSpec {
  type:
    | 'string'
    | 'int'
    | 'float'
    | 'bool'
    | 'object'
    | 'array'
    | 'str'
    | 'integer'
    | 'number'
    | 'boolean'
    | 'dict'
    | 'list';
  required?: boolean;
  nullable?: boolean;
  min?: number;
  max?: number;
  minLen?: number;
  maxLen?: number;
  pattern?: string;
}

export interface NumericAggregateResult {
  count: number;
  sum: number;
  avg: number;
  min?: number;
  max?: number;
}

export function init(
  moduleOrPath?: RequestInfo | URL | Response | BufferSource | WebAssembly.Module,
): Promise<void>;

export function version(): string;

export declare namespace json {
  export function loads<T = unknown>(data: string | Uint8Array): T;
  export function dumps(obj: unknown): string;
  export function validate(data: string | Uint8Array): boolean;
  export function loadsBatch<T = unknown>(items: Array<string | Uint8Array>): T[];
  export function dumpsBatch(items: unknown[]): string[];
}

export declare namespace validation {
  export function validateRecord<T extends object = Record<string, unknown>>(
    record: T,
    schema: Record<string, FieldRuleSpec>,
  ): string[];
  export function validateBatch<T extends object = Record<string, unknown>>(
    records: T[],
    schema: Record<string, FieldRuleSpec>,
    parallelThreshold?: number | null,
  ): string[][];
}

export declare namespace transform {
  export function filterEq<T extends object = Record<string, unknown>>(
    records: T[],
    field: string,
    expected: unknown,
  ): T[];
  export function project<T extends object = Record<string, unknown>, K extends keyof T = keyof T>(
    records: T[],
    fields: Array<K | (string & {})>,
  ): Array<Partial<T>>;
  export function sortBy<T extends object = Record<string, unknown>>(
    records: T[],
    field: string,
    descending?: boolean | null,
  ): T[];
  export function dedupBy<T extends object = Record<string, unknown>>(records: T[], field: string): T[];
  export function groupBy<T extends object = Record<string, unknown>>(
    records: T[],
    field: string,
  ): Record<string, T[]>;
  export function aggregate(records: object[], field: string): NumericAggregateResult;
}
