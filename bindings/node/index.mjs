import { createRequire } from 'node:module';

const require = createRequire(import.meta.url);
const native = require('./native.js');

export const { version, json, validation, transform, sql } = native;
export default native;
