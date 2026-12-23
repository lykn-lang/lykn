// lykn - s-expression syntax for JavaScript
// https://github.com/lykn

export { read } from './reader.js';
export { expand, expandExpr } from './expander.js';
export { compile, compileExpr } from './compiler.js';

import { read } from './reader.js';
import { expand } from './expander.js';
import { compile } from './compiler.js';
import { normalizeCompileOptions } from './compile-options.js';

/**
 * Compile lykn source code to JavaScript.
 *
 * DD-58 strict mode is default-on: bare kernel-only declaration forms
 * (`const`/`let`/`var`/`function`/`function*`) at the top level throw;
 * reach them via the `(kernel:<form> …)` escape. Pass `{ strict: false }`
 * for the coherence harness / kernel-form testing only.
 * @param {string} source - lykn source text
 * @param {{ strict?: boolean, moduleId?: string, typeInterfaces?: object, adtProducerProfile?: string, adtProducerOwner?: string }} [options]
 * @returns {string} - JavaScript source text
 */
export function lykn(source, options = {}) {
  const context = normalizeCompileOptions(options);
  return compile(expand(read(source), context));
}
