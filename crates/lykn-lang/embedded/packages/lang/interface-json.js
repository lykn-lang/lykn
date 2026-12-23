/** Parse interface JSON without losing duplicate keys or integer spellings. */
export function parseInterfaceJson(text) {
  const fail = (message) => { throw new TypeError("typeInterfaces: " + message); };
  if (typeof text !== "string") fail("JSON input must be a string");
  let pos = 0;
  const space = () => { while (/[ \t\r\n]/.test(text[pos] ?? "")) pos++; };
  function quoted() {
    const start = pos++;
    while (pos < text.length) {
      const c = text[pos++];
      if (c === "\\") { pos++; continue; }
      if (c === '"') {
        try { return JSON.parse(text.slice(start, pos)); }
        catch { fail("invalid JSON string"); }
      }
    }
    fail("unterminated JSON string");
  }
  function value() {
    space();
    const c = text[pos];
    if (c === '"') return quoted();
    if (c === "{") {
      pos++;
      const out = Object.create(null);
      space();
      if (text[pos] === "}") { pos++; return out; }
      while (pos < text.length) {
        space();
        if (text[pos] !== '"') fail("expected JSON object key");
        const name = quoted();
        if (Object.hasOwn(out, name)) fail("duplicate JSON key " + name);
        space();
        if (text[pos++] !== ":") fail("expected JSON colon");
        out[name] = value();
        space();
        const separator = text[pos++];
        if (separator === "}") return out;
        if (separator !== ",") fail("expected JSON object separator");
      }
      fail("unterminated JSON object");
    }
    if (c === "[") {
      pos++;
      const out = [];
      space();
      if (text[pos] === "]") { pos++; return out; }
      while (pos < text.length) {
        out.push(value());
        space();
        const separator = text[pos++];
        if (separator === "]") return out;
        if (separator !== ",") fail("expected JSON array separator");
      }
      fail("unterminated JSON array");
    }
    for (const [literal, result] of [["true", true], ["false", false], ["null", null]]) {
      if (text.startsWith(literal, pos)) { pos += literal.length; return result; }
    }
    const number = /^-?(?:0|[1-9][0-9]*)(?:\.[0-9]+)?(?:[eE][+-]?[0-9]+)?/.exec(text.slice(pos));
    if (number) {
      pos += number[0].length;
      if (!/^(?:0|[1-9][0-9]*)$/.test(number[0]) || !Number.isSafeInteger(Number(number[0]))) {
        fail("JSON numbers must be nonnegative safe integer lexemes");
      }
      return Number(number[0]);
    }
    fail("invalid JSON value");
  }
  const result = value();
  space();
  if (pos !== text.length) fail("trailing JSON input");
  return result;
}
