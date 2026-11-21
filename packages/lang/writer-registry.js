// Private writer inventory shared only by the compiler and dormant projections.
let handlers;

export function registerWriterHandlers(value) {
  handlers = value;
}

export function hasOwnWriterHead(name) {
  return Boolean(handlers && Object.hasOwn(handlers, name));
}

export function ownWriterHeads() {
  return handlers ? Object.keys(handlers) : [];
}
