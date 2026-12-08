export declare namespace json {
  function loads<T = unknown>(data: string | Buffer): T;
  function dumps(obj: unknown): string;
  function validate(data: string | Buffer): boolean;
}
