import { assertEquals, assertThrows, assertStringIncludes } from "jsr:@std/assert";
import { lykn } from "lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";

const resultType = "(type (Result T E) (Ok :T value) (Err :E error))";
const optionType = "(type (Option T) (Some :T value) None)";

function assertConstructionError(source, message) {
  assertThrows(() => lykn(source), Error, message);
  assertThrows(() => compileLykn(source), Error, message);
}

Deno.test("qualified generic construction accepts literals and typed bind context", () => {
  const source = `${resultType}
    (bind (:Result :number :string) success (Result:Ok 42))
    (bind (:Result :number :string) failure (Result:Err "bad"))
    (bind (:Option :number) inferred (Option:Some 7))
    (bind (:Option :any) dynamic (Option:Some "dynamic"))
    (console:log success:value success:tag)`;
  for (const compile of [lykn, compileLykn]) {
    const output = compile(`${optionType}\n${source}`);
    assertStringIncludes(output, "Result.Ok(42)");
    assertStringIncludes(output, "Result.Err(\"bad\")");
    assertStringIncludes(output, "Option.Some(7)");
  }
});

Deno.test("one local owner serves multiple erased instances and its singleton", () => {
  const source = `${optionType}
    (bind (:Option :number) number-value (Option:Some 1))
    (bind (:Option :string) string-value (Option:Some "one"))
    (bind (:Option :number) number-empty Option:None)
    (bind (:Option :string) string-empty Option:None)
    (console:log (= number-empty string-empty))`;
  for (const compile of [lykn, compileLykn]) {
    const output = compile(source);
    assertStringIncludes(output, "Option.Some(1)");
    assertStringIncludes(output, "Option.Some(\"one\")");
    assertEquals(output.match(/Option\.None/g)?.length, 2);
  }
});

Deno.test("constructor evidence rejects missing slots, unsafe values, and mismatches", () => {
  assertConstructionError(`${resultType} (bind value (Result:Ok 42))`, "cannot infer 'Result.E'");
  assertConstructionError(`${optionType} (bind empty Option:None)`, "cannot infer 'Option.T'");
  assertConstructionError(`${resultType} (bind (:Result :number :string) value (Result:Ok "wrong"))`, "expects 'number', found 'string'");
  assertConstructionError(`${optionType} (bind (:Option :number) value (obj :tag "Some"))`, "requires a direct constructor call");
  assertConstructionError(`${optionType} (bind (:Option :number) value (get Option "Some"))`, "requires a direct constructor call");
  assertConstructionError(`${optionType} (bind (:Option :number) value (Option:Some foreign))`, "no admitted field fact");
  assertConstructionError(`${optionType} (bind (:Option :void) value Option:None)`, ":void is return-only");
  assertConstructionError(`${optionType} ${resultType} (bind (:Option (:Result :number :void)) value Option:None)`, ":void is return-only");
  assertConstructionError(`${optionType} (bind (:Option :any) value (Option:Some Option))`, "bare generic owner 'Option'");
  assertConstructionError(`${optionType} (bind (:Option :any) value (Option:Some (get Option "Some")))`, "bare generic owner 'Option'");
  assertConstructionError(`${optionType}
    (bind (:Option :any) a (Option:Some Option))
    (bind owner a:value)
    (console:log ((get owner "Some") 42))`, "bare generic owner 'Option'");
  assertConstructionError(`${optionType} (bind constructor Option:Some)`, "bare constructor 'Option:Some'");
  assertConstructionError(`${optionType} (bind (:Option :number) value Option)`, "requires a direct constructor call");
  assertConstructionError(`${optionType} (bind owner Option)`, "bare generic owner 'Option'");
  assertConstructionError(`${optionType} (bind make (get Option "Some"))`, "bare generic owner 'Option'");
  assertConstructionError(`${optionType} (exports Option)`, "cannot be exported");
  assertConstructionError(`${optionType} (exports (type Option))`, "cannot be exported");
});

Deno.test("nested substitution, direct bindings, and exact normal joins retain instances", () => {
  const source = `${resultType}
    ${optionType}
    (type (List T) (Nil) (Cons :T head (:List :T) tail))
    (bind (:Option (:Result :number :string)) nested (Option:Some (Result:Ok 42)))
    (bind (:Option :number) first (Option:Some 1))
    (bind copied first)
    (bind (:Option :number) checked copied)
    (bind (:Result :number :string) joined
      (if true (Result:Ok 2) (Result:Err "bad")))
    (bind joined-inferred
      (if (Boolean 1) (Result:Ok 4) (Result:Err "still bad")))
    (bind option-inferred
      (if (Boolean 1) (Option:Some 5) Option:None))
    (bind dead-branch (if true (Option:Some 6) (Option:Some "unreachable")))
    (bind cond-dead-branch
      (cond (true (Option:Some 7)) (:else (Option:Some "unreachable"))))
    (bind ordinary-branch (if true 42 "text"))
    (bind (:List :number) recursive (List:Cons 3 List:Nil))`;
  for (const compile of [lykn, compileLykn]) {
    const output = compile(source);
    assertStringIncludes(output, "Option.Some(Result.Ok(42))");
    assertStringIncludes(output, "List.Cons(3, List.Nil)");
  }
});

Deno.test("conflicting binding and branch facts are rejected", () => {
  assertConstructionError(`${optionType}
    (bind value (Option:Some 1))
    (bind (:Option :string) checked value)`, "does not match the typed bind instance");
  assertConstructionError(`${optionType}
    (bind joined (if flag (Option:Some 1) (Option:Some "wrong")))`, "normal branches have conflicting constructor instances");
  assertConstructionError(`${optionType}
    (bind (:Option :number) joined (if flag (Option:Some 1) (Option:Some "wrong")))`, "expects 'number', found 'string'");
  assertConstructionError(`${optionType}
    (bind current (Option:Some 1))
    (set! current (Option:Some "changed"))
    (bind (:Option :number) checked current)`, "requires a direct constructor call or a proven local value");
  assertConstructionError(`${optionType}
    (bind current (Option:Some 1))
    (Object:assign current (obj :value "changed"))
    (bind (:Option :number) checked current)`, "requires a direct constructor call or a proven local value");
  assertConstructionError(`${optionType}
    (bind current (Option:Some 1))
    (bind ignored (Object:assign current (obj :value "changed")))
    (bind (:Option :number) checked current)`, "requires a direct constructor call or a proven local value");
  assertConstructionError(`${optionType}
    ${resultType}
    (bind incomplete (if true (Result:Ok 42) (Result:Err "dead")))`, "cannot infer 'Result.E'");
  assertConstructionError(`${resultType}
    (bind incomplete (cond (false (Result:Err "dead")) (:else (Result:Ok 42))))`, "cannot infer 'Result.E'");
});
