import { assertThrows, assertStringIncludes } from "jsr:@std/assert";
import { lykn } from "lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";

const option = "(type (Option T) (Some :T value) None)";
const result = "(type (Result T E) (Ok :T value) (Err :E error))";

function assertCallableError(source, expected) {
  assertThrows(() => lykn(source), Error, expected);
  assertThrows(() => compileLykn(source), Error, expected);
}

Deno.test("applied local return signatures check each constructor body", () => {
  const source = `${option}
    ${result}
    (func some :args () :returns (:Option :number) :body (Option:Some 42))
    (func none :args () :returns (:Option :number) :body Option:None)
    (func ok :args () :returns (:Result :number :string) :body (Result:Ok 42))
    (func err :args () :returns (:Result :number :string) :body (Result:Err "missing"))
    (console:log (some) (none) (ok) (err))`;
  for (const compile of [lykn, compileLykn]) {
    const output = compile(source);
    assertStringIncludes(output, "function some");
    assertStringIncludes(output, "function err");
  }
});

Deno.test("applied local formals context direct constructor arguments", () => {
  const source = `${option}
    ${result}
    (func takes-some :args ((:Option :number) value) :body value)
    (func takes-none :args ((:Option :number) value) :body value)
    (func takes-ok :args ((:Result :number :string) value) :body value)
    (func takes-err :args ((:Result :number :string) value) :body value)
    (console:log (takes-some (Option:Some 42)) (takes-none Option:None)
      (takes-ok (Result:Ok 42)) (takes-err (Result:Err "missing")))`;
  for (const compile of [lykn, compileLykn]) compile(source);
});

Deno.test("local callable signatures reject uncalled body and direct argument mismatches", () => {
  assertCallableError(`${option}
    (func wrong :args () :returns (:Option :number) :body (Option:Some "wrong"))`, "expects 'number', found 'string'");
  assertCallableError(`${option}
    (func takes :args ((:Option :number) value) :body value)
    (takes (Option:Some "wrong"))`, "expects 'number', found 'string'");
  assertCallableError(`${option}
    (func takes :args ((:Option :number) value) :body value)
    (bind alias takes)`, "cannot be aliased");
  assertCallableError(`${option}
    (func takes :args ((:Option :number) value) :body value)
    (exports takes)`, "applied callables cannot be exported");
  assertCallableError(`${option}
    (func takes :args ((:Option :number) value) :body value)
    (bind takes 0)
    (takes Option:None)`, "cannot infer 'Option.T'");
  assertCallableError(`${option}
    (func make :args () :returns (:Option :number) :body Option:None)
    (bind (:Option :number) result (make))`, "requires a direct constructor call or a proven local value");
  assertCallableError(`${option}
    (func forward :args ((:Option :number) value) :returns (:Option :number) :body value)
    (func mutate :args ((:Option :number) value) :returns (:Option :number) :body
      (do (set! value Option:None) value))`, "crosses a mutable operation");
  assertCallableError(`${option}
    (func takes :args ((:Option :void) value) :body value)`, ":void is return-only");
  assertCallableError(`${option}
    (func returns :args () :returns (:Option :void) :body Option:None)`, ":void is return-only");
  assertCallableError(`${option}
    (func bad :args () :returns (:number :string) :body 42)`, "unknown generic owner 'number'");
  assertCallableError(`${option}
    (func takes :args ((:number :string) value) :body value)`, "unknown generic owner 'number'");
});
