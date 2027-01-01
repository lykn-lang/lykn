import { assertEquals, assertThrows } from "jsr:@std/assert";
import { lykn } from "lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";

const example = new URL("../../examples/surface/result-pipeline.lykn", import.meta.url);

Deno.test("local callbacks compose in the threaded and direct result pipeline", () => {
  const source = Deno.readTextFileSync(example).replace("(console:log label)", "label");
  const direct = `
    (bind :string label
      (fold-result
        (map-result
          (and-then-result
            (map-error reading (fn (:number code) (template "scale fault " code)))
            (fn (:number grams)
              (if (< grams 0) (Result:Err "negative weight") (Result:Ok grams))))
          (fn (:number grams) (template grams " g")))
        (fn (:string text) text)
        (fn (:string problem) (template "error: " problem))))
    label`;
  const prefix = source.slice(0, source.indexOf("(bind (:Result :number :number) reading"));
  const directSource = prefix + "(bind (:Result :number :number) reading (Result:Ok 42))" + direct;
  for (const compile of [lykn, compileLykn]) {
    for (const [reading, expected] of [
      ["(Result:Ok 42)", "42 g"],
      ["(Result:Ok -1)", "error: negative weight"],
      ["(Result:Err 7)", "error: scale fault 7"],
    ]) {
      for (const program of [source, directSource]) {
        const input = program.replace("reading (Result:Ok 42)", `reading ${reading}`);
        assertEquals((0, eval)(compile(input)), expected);
      }
    }
  }
});

Deno.test("local callback contracts check skipped handlers and generic bodies", () => {
  const source = Deno.readTextFileSync(example).replace("(console:log label)", "label");
  for (const compile of [lykn, compileLykn]) {
    for (const invalid of [
      source.replace("(fn (:number code)", "(fn (:string code)"),
      source.replace("(fn (:string problem)", "(fn (:number problem)"),
      source.replace('(template "error: " problem)', "42"),
      source.replace("(Result:Ok value) (Result:Ok (transform value))", "(Result:Ok value) (Result:Ok (transform 42))"),
      source.replace("(Result:Err problem) (Result:Err (convert problem))", "(Result:Err problem) (Result:Err (convert value))"),
      source.replace('(Result:Err "negative weight")', "(Result:Err 9)"),
    ]) {
      assertEquals(invalid === source, false);
      assertThrows(() => compile(invalid), Error, "parametric type");
    }
  }
});

Deno.test("named generic callbacks choose one fresh instance per call", () => {
  const source = Deno.readTextFileSync(example);
  const declarations = source.slice(0, source.indexOf(";; Try"));
  const identity = "(func (identity T) :args (:T x) :returns :T :body x)";
  const program = `${declarations} ${identity}
    (bind (:Result :number :string) n (map-result (Result:Ok 42) identity))
    (bind :number a (fold-result n (fn (:number x) x) (fn (:string e) 0)))
    (bind (:Result :string :number) s (map-result (Result:Ok "tea") identity))
    (array a
      (fold-result s (fn (:string x) x) (fn (:number e) "bad")))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(program)), [42, "tea"]);
    assertThrows(() => compile(program.replace("identity))", '(fn (:string x) x)))')), Error, "parametric type");
    assertThrows(() => compile(program.replace('(fn (:number e) "bad")', "(fn (:number e) 1)")), Error, "parametric type");
  }
});

Deno.test("callbacks run once on the selected arm and propagate exceptions", () => {
  const source = Deno.readTextFileSync(example);
  const declarations = source.slice(0, source.indexOf(";; Try"));
  const program = `${declarations}
    (bind (:Result :number :string) value (Result:Err "fault"))
    (fold-result value
      (fn (:number n) (throw "unexpected success"))
      (fn (:string e) (template "handled " e)))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(program)), "handled fault");
    assertThrows(() => (0, eval)(compile(program.replace('Result:Err "fault"', "Result:Ok 7"))));
    const effects = `${declarations}
      (bind (:Result :number :string) value (Result:Err "fault"))
      (fold-result value
        (fn (:number n) (do (console:log "ok") "success"))
        (fn (:string e) (do (console:log "err") "failure")))`;
    const events = [];
    const log = console.log;
    try {
      console.log = (event) => events.push(event);
      assertEquals((0, eval)(compile(effects)), "failure");
      assertEquals((0, eval)(compile(effects.replace('Result:Err "fault"', "Result:Ok 7"))), "success");
    } finally {
      console.log = log;
    }
    assertEquals(events, ["err", "ok"]);
  }
});

Deno.test("callback mutation cannot preserve an aliased payload fact", () => {
  const source = Deno.readTextFileSync(example);
  const declarations = source.slice(0, source.indexOf(";; Try"));
  const program = `${declarations}
    (type (Box T) :constructors ((Boxed :T value)))
    (bind (:Box :number) box (Box:Boxed 17))
    (bind (:Result :number :string) input (Result:Ok 1))
    (map-result input (fn (:number n) (do (set! box:value "bad") 42)))
    (bind :number wrong (match box ((Box:Boxed n) n)))
    wrong`;
  for (const compile of [lykn, compileLykn]) {
    assertThrows(() => compile(program), Error, "forbids direct writes");
  }
});

Deno.test("ordinary callbacks and keyword threading keep their surface behavior", () => {
  const prefix = "(func (identity T) :args (:T x) :returns :T :body x)";
  const program = `${prefix}
    (bind multi (fn (:number x) (+ x 1) (+ x 2)))
    (bind first (fn ((array :number x)) x))
    (array (multi 3) (first (array 7)) (-> (array 1 2) (:slice 1)))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(program)), [5, 7, [2]]);
    assertThrows(() => compile(`${prefix}
      (func String :args (:number n) :returns :number :body n)
      (func (bad T) :args (:T x) :returns :string :body (String 1))`), Error, "parametric type");
  }
});

Deno.test("nested callback types and stored monomorphic instances retain proof", () => {
  const source = Deno.readTextFileSync(example);
  const declarations = source.slice(0, source.indexOf(";; Try"));
  const program = `${declarations}
    (type (Parcel T) :constructors ((Wrap :T item)))
    (func (copy Q) :args (:Q item) :returns :Q :body item)
    (bind (:function (:number) :number) saved copy)
    (bind (:Result (:Parcel :number) :string) source (Result:Ok (Parcel:Wrap 8)))
    (bind (:Result :number :string) answer
      (map-result source (fn ((:Parcel :number) p) (match p ((Parcel:Wrap n) (saved n))))))
    (fold-result answer (fn (:number n) n) (fn (:string e) 0))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(program)), 8);
    assertThrows(() => compile(program.replace("(saved n)", '(saved "bad")')), Error, "parametric type");
  }
});

Deno.test("threaded calls enforce the same expected result as direct calls", () => {
  const prefix = `
    (func (apply-value A B) :args (:A start (:function (:A) :B) change) :returns :B :body (change start))
    (func (via A B) :args ((:function (:A) :B) change :A start) :returns :B :body (change start))`;
  for (const compile of [lykn, compileLykn]) {
    for (const call of [
      "(apply-value 4 (fn (:number v) (+ v 1)))",
      "(-> 4 (apply-value (fn (:number v) (+ v 1))))",
      "(via (fn (:number v) (+ v 1)) 4)",
      "(->> 4 (via (fn (:number v) (+ v 1))))",
    ]) {
      assertEquals((0, eval)(compile(`${prefix} (bind :number x ${call}) x`)), 5);
      assertThrows(() => compile(`${prefix} (bind :string x ${call}) x`), Error, "parametric type");
    }
  }
});

Deno.test("opaque callbacks invalidate held abstract facts along normal paths", () => {
  const prefix = "(type (Parcel T) :constructors ((Wrap :T value)))";
  const signature = "(func (tap A B) :args (:A held (:function (:B) :B) visit :B value) :returns :A :body ";
  for (const compile of [lykn, compileLykn]) {
    for (const body of [
      "(do (visit value) held)",
      "(do (visit value) (if true held held))",
      "(if true (do (visit value) held) held)",
      "(cond ((visit value) held) (:else held))",
    ]) {
      assertThrows(() => compile(`${prefix} ${signature} ${body})`), Error, "parametric type");
    }
    const scalar = "(func (tap B) :args (:number held (:function (:B) :B) visit :B value) :returns :number :body (do (visit value) held))";
    assertEquals((0, eval)(compile(`${prefix} ${scalar} (tap 4 (fn (:string x) x) "ok")`)), 4);
    assertEquals((0, eval)(compile(`${prefix} ${signature} held) (tap 4 (fn (:string x) x) "ok")`)), 4);
  }
});

Deno.test("named callbacks specialize nested input functions", () => {
  const input = `
    (func (invoke T) :args (:T x (:-> (:T) :T) op) :returns :T :body (op x))
    (func (via A) :args (:A x (:-> (:A) :A) op (:-> (:A (:-> (:A) :A)) :A) f)
      :returns :A :body (f x op))
    (bind (:-> (:number) :number) inc (fn (:number n) (+ n 1)))
    (via 41 inc invoke)`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(input)), 42);
  }
});

Deno.test("named callbacks specialize nested result functions", () => {
  const result = `
    (func (make-id T) :args (:number ignored) :returns (:-> (:T) :T)
      :body (fn (:T value) value))
    (func (via A) :args (:A item (:-> (:number) (:-> (:A) :A)) f)
      :returns (:-> (:A) :A) :body (f 0))
    (bind (:-> (:number) :number) number-id (via 42 make-id))
    (bind (:-> (:string) :string) string-id (via "tea" make-id))
    (array (number-id 42) (string-id "tea"))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(result)), [42, "tea"]);
  }
});

Deno.test("nested named callback matching rejects incompatible evidence", () => {
  const prefix = `
    (type (Parcel T) :constructors ((Wrap :T item)))
    (type (Other T) :constructors ((Wrap :T item)))
    (func (invoke T) :args (:T x (:-> (:T) :T) op) :returns :T :body (op x))
    (func (via A) :args (:A x (:-> (:A) :A) op (:-> (:A (:-> (:A) :A)) :A) f)
      :returns :A :body (f x op))
    (bind (:-> (:number) :number) inc (fn (:number n) (+ n 1)))`;
  const nominal = `
    (func (consume T) :args ((:Parcel :T) p) :returns :T :body (match p ((Parcel:Wrap x) x)))
    (func (use A) :args ((:Other :A) p (:-> ((:Other :A)) :A) f) :returns :A :body (f p))
    (use (Other:Wrap 42) consume)`;
  const missing = `
    (func (make-id T) :args (:number ignored) :returns (:-> (:T) :T) :body (fn (:T value) value))
    (func (use A B) :args (:A x (:-> (:number) :B) f) :returns :A :body x)
    (use 0 make-id)`;
  const returnedConflict = `
    (func (make-id T) :args (:number ignored) :returns (:-> (:T) :T) :body (fn (:T value) value))
    (func (via A B) :args (:A item (:-> (:number) (:-> (:A) :B)) f)
      :returns (:-> (:A) :B) :body (f 0))
    (bind (:-> (:number) :string) incompatible (via 42 make-id))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(`${prefix} (via 41 inc invoke)`)), 42);
    assertThrows(() => compile(`${prefix.replace(
      "(:-> (:T) :T) op) :returns :T :body (op x)",
      "(:-> (:T :T) :T) op) :returns :T :body (op x x)",
    )} (via 41 inc invoke)`), Error, "incompatible callback 'invoke'");
    assertThrows(() => compile(`${prefix.replace(
      "(:-> (:T) :T) op) :returns :T :body (op x)",
      "(:-> (:T) :string) op) :returns :string :body (op x)",
    )} (via 41 inc invoke)`), Error, "incompatible callback 'invoke'");
    assertThrows(() => compile(`${prefix.replace(
      "(:-> (:A) :A) op (:-> (:A (:-> (:A) :A)) :A) f",
      "(:-> (:string) :A) op (:-> (:A (:-> (:string) :A)) :A) f",
    )} (via 41 (fn (:string s) 42) invoke)`), Error, "conflicting callback instance for 'invoke'");
    assertThrows(() => compile(`${prefix} ${nominal}`), Error, "incompatible callback 'consume'");
    assertThrows(() => compile(`${prefix} ${missing}`), Error, "cannot infer callback instance for 'make-id'");
    assertThrows(() => compile(returnedConflict), Error, "conflicting callback instance for 'make-id'");
  }
});
