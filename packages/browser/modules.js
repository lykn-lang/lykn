/**
 * Synchronous compile-only entry. The host supplies resolved dependencies.
 * Keep DOM script discovery and execution exclusive to the ordinary entry.
 */
export { buildModules, compile } from "lang/modules.js";
