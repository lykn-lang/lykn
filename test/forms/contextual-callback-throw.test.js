import { assertEquals, assertThrows } from "jsr:@std/assert";
import { lykn } from "lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";

const declarations = `
  (type (Result A E) :constructors ((Ok :A value) (Err :E error)))
  (func (map-result A B E)
    :args ((:Result :A :E) result (:function (:A) :B) transform)
    :returns (:Result :B :E)
    :body (match result
      ((Result:Ok value) (Result:Ok (transform value)))
      ((Result:Err error) (Result:Err error))))
  (bind (:Result :number :string) source (Result:Ok 6))`;

Deno.test("typed binds provide callback result context inside a protected block", () => {
  const program = `${declarations}
    (try
      (do
        (bind (:Result :number :string) answer
          (map-result source (fn (:number n) (throw (new Error "callback failed")))))
        "must skip")
      (catch problem problem:message))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(program)), "callback failed");
    assertThrows(() => compile(program.replace("(bind (:Result :number :string) answer", "(bind answer")), Error, "cannot infer");
    assertThrows(() => compile(program.replace("(fn (:number n)", "(fn (:string n)")), Error, "parametric type");
  }
});

Deno.test("nested typed bindings remain local and retain their inferred instances", () => {
  const program = `${declarations}
    (func unwrap :args ((:Result :number :string) result) :returns :number
      :body (match result ((Result:Ok value) value) ((Result:Err error) 0)))
    (try
      (do
        (bind (:Result :number :string) answer (map-result source (fn (:number n) (+ n 1))))
        (unwrap answer))
      (catch problem 0))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(program)), 7);
  }
});

Deno.test("callback guards invalidate captured and parameter payloads before either arm", () => {
  const prefix = `
    (type (Parcel T) :constructors ((Wrap :T item)))
    (func (apply A B) :args (:A start (:function (:A) :B) callback) :returns :B :body (callback start))
    (bind (:Parcel :number) packet (Parcel:Wrap 8))`;
  for (const compile of [lykn, compileLykn]) {
    for (const body of [
      '(if (do (set! current:item "changed") true) (match current ((Parcel:Wrap n) n)) 0)',
      '(cond ((do (set! current:item "changed") true) (match current ((Parcel:Wrap n) n))) (:else 0))',
    ]) {
      assertThrows(() => compile(`${prefix} (bind :number stale (apply packet (fn ((:Parcel :number) current) ${body})))`),
        Error, "parametric type");
    }
    assertEquals((0, eval)(compile(`${prefix}
      (apply packet (fn ((:Parcel :number) current)
        (if true (match current ((Parcel:Wrap n) n)) 0)))`)), 8);
  }
});

Deno.test("callback conflicts retain the binder and both evidence origins", () => {
  const wrongInput = `${declarations}
    (bind (:Result :string :string) label (map-result source (fn (:string grams) grams)))`;
  const wrongResult = `${declarations}
    (func (fold A E R) :args ((:Result :A :E) result (:function (:A) :R) ok (:function (:E) :R) err)
      :returns :R :body (match result ((Result:Ok n) (ok n)) ((Result:Err e) (err e))))
    (bind :string label (fold source (fn (:number n) "ok") (fn (:string e) 42)))`;
  for (const compile of [lykn, compileLykn]) {
    const input = assertThrows(() => compile(wrongInput));
    const result = assertThrows(() => compile(wrongResult));
    assertEquals(input.message, "parametric type application: conflicting evidence for 'A' in 'map-result': argument 1 (:number) and argument 2 (:string)");
    assertEquals(result.message, "parametric type application: conflicting evidence for 'R' in 'fold': expected result (:string) and argument 3 (:number)");
    for (const error of [input, result]) {
      assertEquals(error.message.includes("conflicting evidence"), true);
      assertEquals(error.message.includes(":number"), true);
      assertEquals(error.message.includes(":string"), true);
      assertEquals(error.message.includes("argument"), true);
    }
  }
});

Deno.test("callback arithmetic proves bounded addition, subtraction and nonzero literal multiplication", () => {
  for (const compile of [lykn, compileLykn]) {
    for (const [expression, expected] of [["(+ n 1)", 7], ["(- n 1)", 5], ["(* n 1)", 6]]) {
      const program = `${declarations}
        (bind (:Result :number :string) answer (map-result source (fn (:number n) ${expression})))
        (bind :number value (match answer ((Result:Ok n) n) ((Result:Err e) 0)))
        value`;
      assertEquals((0, eval)(compile(program)), expected);
    }
    for (const expression of ["(/ 0 0)", "(* n 0)", "(+ n n)", '(if true n "bad")', '(cond (true n) (:else "bad"))']) {
      assertThrows(() => compile(`${declarations}
        (bind (:Result :number :string) answer (map-result source (fn (:number n) ${expression})))`), Error, "parametric type");
    }
  }
});
