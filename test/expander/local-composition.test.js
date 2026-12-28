import { assertEquals, assertThrows } from "https://deno.land/std/assert/mod.ts";
import { lykn } from "lang/mod.js";
import { compile, read } from "lang/mod.js";
import { expand as browserExpand } from "lang/expander-browser.js";
import { compileLykn } from "browser/compiler.js";

const routes = [lykn, compileLykn, (source) => compile(browserExpand(read(source)))];
const declaration = `
(type (Option T) :constructors ((Some :T value) None) :implements ((>>= join-option)))
(func (join-option A B)
  :args ((:Option :A) option (:function (:A) (:Option :B)) next)
  :returns (:Option :B)
  :body (match option ((Option:Some value) (next value)) (Option:None Option:None)))
`;

Deno.test("named and typed closure bodies select composition at definition", async () => {
  const stages = `
(bind (:function (:string) (:Option :number)) lookup
  (fn (:string key) (if (= key "zero") (Option:Some 0) Option:None)))
(bind (:function (:number) (:Option :string)) describe
  (fn (:number n) (Option:Some (String n))))
`;
  const reader = `
(func read :args (:string key) :returns (:Option :string)
  :body (>>= (lookup key) describe))
`;
  const prefix = `(import "@lykn/fp" (>>=)) ${declaration}`;
  for (const route of routes) {
    for (const body of [
      reader,
      reader.replace("(:Option :string)", ":object"),
      "(bind read (fn (:string key) (>>= (lookup key) describe)))",
    ]) {
      route(`${prefix} ${stages} ${body}`);
    }
    const source = `${prefix} ${stages} ${reader}
      (exports answer)
      (bind answer #a((read "zero") (read "missing")))`;
    const module = await import(`data:text/javascript,${encodeURIComponent(route(source))}`);
    assertEquals(module.answer, [{ tag: "Some", value: "0" }, { tag: "None" }]);
    for (const body of [
      `${reader} ${stages}`,
      `${stages} ${reader.replace(":string key", ":number key")}`,
      `${stages} ${reader.replace("(:Option :string)", "(:Option :number)")}`,
      `${stages} ${reader.replace("(:Option :string)", ":number")}`,
      `${stages} ${reader.replace("(lookup key)", "(let (lookup 1) (lookup key))")}`,
      `${stages} ${reader.replace(":string key", ":any key")}`,
    ]) assertThrows(() => route(`${prefix} ${body}`), Error, "parametric type");
  }
});

Deno.test("unchecked ordinary callers cannot supply composition input evidence", () => {
  const prefix = `(import "@lykn/fp" (>>=)) ${declaration}
    (bind (:function (:string) (:Option :number)) lookup
      (fn (:string key) (if (= key "fast") (Option:Some 0) Option:None)))
    (bind (:function (:number) (:Option :string)) describe
      (fn (:number n) (Option:Some (String n))))`;
  for (const route of routes) {
    for (const [reader, diagnostic, correct, wrong] of [
      ["(func read :args ((:Option :number) input) :returns (:Option :string) :body (>>= input describe))",
        "bound value does not match the typed bind instance", "(invoke (Option:Some 2))", '(invoke (obj :tag "Some" :value "bad"))'],
      ["(func read :args (:string key) :returns (:Option :string) :body (>>= (lookup key) describe))",
        "bound value does not match the typed bind instance", '(invoke "fast")', "(invoke 7)"],
    ]) {
      route(`${prefix} ${reader}`);
      const invoke = "(func invoke :args (:any raw) :returns :object :body (read raw))";
      for (const call of ["", correct, wrong]) {
        assertThrows(() => route(`${prefix} ${reader} ${invoke} ${call}`), Error, diagnostic);
      }
    }
  }
});

Deno.test("local composition selects a checked owner and emits no provider import", () => {
  const source = `
(import "@lykn/fp" ((alias >>= flat-map) >=>))
${declaration}
(bind (:function (:number) (:Option :string)) step
  (fn (:number x) (Option:Some (template x))))
(bind (:Option :number) input (Option:Some 3))
(bind (:Option :string) output (flat-map input step))
(bind (:function (:number) (:Option :string)) saved
  (>=> (fn (:number x) (Option:Some x)) step))
`;
  for (const route of routes) {
    const js = route(source);
    assertEquals(js.includes("@lykn/fp"), false);
    assertEquals(js.includes("joinOption"), true);
  }
});

Deno.test("local composition rejects unproved signatures and malformed mappings", () => {
  for (const route of routes) {
    for (const [source, diagnostic] of [
      [declaration.replace("join-option)))", "missing)))"), "parametric type implements"],
      [declaration.replace("((>>= join-option))", "#a((>>= join-option))"), ":implements"],
      [declaration.replace("((>>= join-option))", "((unknown join-option))"), ":implements"],
      [declaration.replace("((>>= join-option))", "((>>= join-option) (>>= join-option))"), ":implements"],
      [declaration.replace("((>>= join-option))", "'((>>= join-option))"), ":implements"],
      [declaration.replace("((>>= join-option))", "((>>= join-option)) :implements ((>>= join-option))"), ":implements"],
      [declaration.replace(":returns (:Option :B)", ":returns (:Option :number)"), "parametric type implements"],
      [declaration + declaration.slice(declaration.indexOf("(func")), "invalid callable head"],
      ['(import "@lykn/fp" provider)', "@lykn/fp requires named"],
      ['(kernel:import "@lykn/fp" (>>=))', "@lykn/fp requires named"],
      ['(import "@lykn/fp" (unknown))', "@lykn/fp requires unique"],
      [`(import "@lykn/fp" (>>=)) ${declaration} (>>= 1 2)`, "proved local owner"],
    ]) assertThrows(() => route(source), Error, diagnostic);
  }
});

Deno.test("local composition preserves stage order, absence and implementation identity", async () => {
  const source = `
(import "@lykn/fp" ((alias >=> chain) >>=))
${declaration}
(bind trace #a())
(bind (:function (:number) (:Option :number)) first
  (fn (:number n) (trace:push "f") (if (< n 0) Option:None (Option:Some n))))
(bind (:function (:number) (:Option :string)) next
  (fn (:number n) (trace:push "g") (Option:Some (template n))))
(bind (:function (:number) (:Option :string)) saved
  (chain (do (trace:push "A") first) (do (trace:push "B") next)))
(bind (:Option :string) out (let (join-option 123) (saved 4)))
(bind (:Option :string) absent (saved -1))
(bind out-text (match out ((Option:Some s) s) (Option:None "none")))
(bind absent-text (match absent ((Option:Some s) s) (Option:None "none")))
(exports list-result)
(bind list-result #a((trace:join "") out-text absent-text))
`;
  for (const route of routes) {
    const js = route(source);
    const mod = await import(`data:text/javascript,${encodeURIComponent(js)}`);
    assertEquals(mod.listResult, ["ABfgf", "4", "none"]);
  }
});

Deno.test("local composition follows sequential imports, aliases and shadowing", async () => {
  const source = `
(bind before (>>> 8 1))
(import "@lykn/fp" ((alias >>= flat-map) (alias >>= /) (alias >>> >=>)))
${declaration}
(bind saved flat-map)
(bind (:function (:number) (:Option :string)) step
  (fn (:number x) (Option:Some (template x))))
(bind (:Option :number) input (Option:Some 7))
(bind (:Option :string) result (let (join-option 123) (/ input step)))
(bind (:Option :string) other (saved input step))
(bind text (match result ((Option:Some s) s) (Option:None "none")))
(bind text2 (match other ((Option:Some s) s) (Option:None "none")))
(bind ordinary (let (flat-map (fn (:number a :number b) (- a b))) (flat-map 8 1)))
(exports answer)
(bind answer #a(before text text2 ordinary))
`;
  for (const route of routes) {
    const mod = await import(`data:text/javascript,${encodeURIComponent(route(source))}`);
    assertEquals(mod.answer, [4, "7", "7", 7]);
    assertThrows(() => route('(import "@lykn/fp" ((alias >>= go-fast) (alias >=> goFast)))'),
      Error, "@lykn/fp requires unique");
    assertThrows(() => route('(import "@lykn/fp" (>>=)) (bind escaped #a(>>=))'),
      Error, "cannot escape");
    for (const body of ["(let (local >>=) 1)", "(do (bind local >>=) 1)"]) {
      assertThrows(() => route(`(import "@lykn/fp" (>>=)) (bind x ${body})`),
        Error, "top-level immutable bind");
    }
  }
});

Deno.test("local composition proves the changing slot and preserves fixed errors", () => {
  const source = `
(type (Decision Reason Value)
  :constructors ((Approve :Value value) (Decline :Reason reason))
  :implements ((>>= and-then)))
(func (and-then E A B)
  :args ((:Decision :E :A) decision (:function (:A) (:Decision :E :B)) next)
  :returns (:Decision :E :B)
  :body (match decision ((Decision:Approve value) (next value))
    ((Decision:Decline reason) (Decision:Decline reason))))
`;
  for (const route of routes) {
    route(source);
    assertThrows(() => route(source.replace(":returns (:Decision :E :B)", ":returns (:Decision :B :A)")),
      Error, "one changing slot");
    assertThrows(() => route(`(import "@lykn/fp" (>>=)) ${source}
      (bind (:Decision :number :number) start (Decision:Approve 1))
      (bind (:function (:number) (:Decision :string :boolean)) bad
        (fn (:number n) (Decision:Approve true)))
      (bind result (>>= start bad))`), Error, "conflicting evidence");
  }
});

Deno.test("local composition refuses dynamic evidence recursively", () => {
  for (const route of routes) {
    assertThrows(() => route(`(import "@lykn/fp" (>>=)) ${declaration}
      (bind (:Option :any) input (Option:Some 3))
      (bind (:function (:any) (:Option :number)) step
        (fn (:any value) (Option:Some 4)))
      (bind output (>>= input step))`), Error, "proved local owner");
    assertThrows(() => route(`(import "@lykn/fp" (>>>))
      (bind (:function (:any) :number) first (fn (:any x) 1))
      (bind (:function (:number) :number) second (fn (:number x) x))
      (bind result (>>> first second))`), Error, "proved unary first stage");
  }
});

Deno.test("a selected bind retains a scalar result across an effectful second call", async () => {
  const source = `
(import "@lykn/fp" (>>=))
${declaration}
(bind events #a())
(bind (:function (:number) (:Option :string)) next
  (fn (:number n) (events:push "next") (Option:Some (template "n=" n))))
(bind (:Option :number) present (Option:Some 3))
(bind (:Option :string) one (>>= present next))
(bind (:Option :number) absent Option:None)
(bind (:Option :string) two (>>= absent next))
(bind text (match one ((Option:Some s) s) (Option:None "empty")))
(exports answer)
(bind answer #a(text (events:join ",")))
`;
  for (const route of routes) {
    const module = await import(`data:text/javascript,${encodeURIComponent(route(source))}`);
    assertEquals(module.answer, ["n=3", "next"]);
  }
});
const option = `
(import "@lykn/fp" (>>= >=> >>>))
(type (Option T) :constructors ((Some :T value) None) :implements ((>>= join-option)))
(func (join-option A B)
  :args ((:Option :A) option (:function (:A) (:Option :B)) next)
  :returns (:Option :B)
  :body (match option ((Option:Some value) (next value)) (Option:None Option:None)))
(bind trace #a())
(bind (:function (:string) (:Option :number)) lookup
  (fn (:string key) (trace:push "L") (if (= key "zero") (Option:Some 0) Option:None)))
(bind (:function (:number) (:Option :string)) describe
  (fn (:number n) (trace:push "D") (Option:Some (String n))))
`;

Deno.test("independent scalar owner survives construction and invocation", async () => {
  const source = `${option}
    (bind (:Option :number) input (lookup "zero"))
    (bind reference (match input ((Option:Some n) (describe n)) (Option:None Option:None)))
    (bind saved (>=> lookup describe))
    (bind ordinary (>>> lookup (fn ((:Option :number) x) x)))
    (bind fast (saved "zero"))
    (bind missing (saved "missing"))
    (bind direct (>>= input describe))
    (exports answer)
    (bind answer #a(reference fast missing direct (ordinary "zero") (trace:join "")))`;
  const some = { tag: "Some", value: "0" };
  for (const [route, compile] of [lykn, compileLykn].entries()) {
    const js = compile(source);
    const module = await import(`data:text/javascript,${encodeURIComponent(js)}#${route}`);
    assertEquals(module.answer, [some, some, { tag: "None" }, some, { tag: "Some", value: 0 }, "LDLDLDL"]);
  }
});

Deno.test("checked scalar producers retain only their own written result", async () => {
  const prefix = `${option}
    (func stamp :args (:number n) :returns (:Option :number) :body (Option:Some n))`;
  for (const [route, compile] of [lykn, compileLykn].entries()) {
    for (const neighbour of ["", "(func (identity A) :args (:A a) :returns :A :body a)"]) {
      const js = compile(`${prefix} ${neighbour}
        (exports answer) (bind answer (>>= (stamp 0) describe))`);
      const module = await import(`data:text/javascript,${encodeURIComponent(js)}#${route}`);
      assertEquals(module.answer, { tag: "Some", value: "0" });
    }
    for (const body of [
      '(func stamp :args (:number n) :returns (:Option :number) :body (Option:Some "bad"))',
      '(func stamp :args () :returns (:Option :number) :body (Option:Some "bad"))',
      '(type (Other T) :constructors ((Some :T value))) (func stamp :args () :returns (:Option :number) :body (Other:Some 0))',
      '(func stamp :args (:number n) :returns (:Option :number) :body (Option:Some n)) (stamp "bad")',
      '(func stamp :args (:number n) :returns (:Option :number) :body (Option:Some n)) (stamp)',
    ]) assertThrows(() => compile(`${option} ${body}`), Error, "parametric type");
  }
});

Deno.test("escaped scalar owners and mutable descendants lose evidence", () => {
  const prefix = `${option}
    (func consume :args (:any x) :returns :void :body (Reflect:set x "value" "wrong"))
    (bind (:Option :number) input (Option:Some 0))`;
  for (const compile of [lykn, compileLykn]) {
    for (const effect of ["(consume input)", "(bind ignored (consume input))",
      "(bind alias input) (consume alias)"]) {
      assertThrows(() => compile(`${prefix} ${effect} (bind direct (>>= input describe))`), Error, "proved local owner");
    }
    compile(`${prefix} (consume 1) (bind direct (>>= input describe))`);
    const nested = `${option}
      (type (Box T) :constructors ((Wrap :T item :any metadata)))
      (bind metadata (obj :value 0))
      (bind (:Box :number) box (Box:Wrap 1 metadata))`;
    compile(nested);
    assertThrows(() => compile(`${nested}
      (consume box) (bind (:Box :number) later box)`), Error, "proven local value");
  }
});

Deno.test("applied producers require a unique emitted binding", async () => {
  const producer = "(func wrap :args (:number n) :returns (:Option :number) :body (Option:Some n))";
  for (const [route, compile] of [lykn, compileLykn].entries()) {
    for (const collision of [
      "(bind wrap 2)",
      "(bind other 2 wrap 3)",
      "(bind (array wrap spare) #a(2 3))",
      '(import "./unresolved.js" ((alias mystery wrap)))',
      "(func (wrap A) :args (:A a) :returns :A :body a)",
    ]) {
      assertThrows(() => compile(`${option} ${producer} ${collision}`), Error,
        "conflicts with a runtime declaration");
    }
    const distinct = compile(`${option}
      (func wrapIt :args () :returns (:Option :number) :body (Option:Some 0))
      (bind wrap-it 2)
      (exports answer) (bind answer #a((wrapIt) wrap-it))`);
    const distinctModule = await import(`data:text/javascript,${encodeURIComponent(distinct)}#distinct-${route}`);
    assertEquals(distinctModule.answer, [{ tag: "Some", value: 0 }, 2]);
    const js = compile(`${option}
      (bind (array first spare) #a(2 3))
      (bind other 4 last 5)
      (exports answer) (bind answer #a(first spare other last))`);
    const module = await import(`data:text/javascript,${encodeURIComponent(js)}#unique-${route}`);
    assertEquals(module.answer, [2, 3, 4, 5]);
  }
});

Deno.test("separate own-data writes preserve an earlier scalar owner", async () => {
  for (const [route, compile] of [lykn, compileLykn].entries()) {
    for (const target of ["other", "alias"]) {
      for (const write of [`(Reflect:set ${target} "value" 2)`,
        `(Object:assign ${target} (obj :value 2))`]) {
        for (const effect of [write, `(bind ignored ${write})`]) {
          const js = compile(`${option}
            (bind (:Option :number) input (lookup "zero"))
            (bind other (obj :value 1)) (bind alias other)
            ${effect}
            (bind direct (>>= input describe))
            (exports answer)
            (bind answer #a(other:value direct (trace:join "")))`);
          const module = await import(`data:text/javascript,${encodeURIComponent(js)}#${route}-${target}-${encodeURIComponent(effect)}`);
          assertEquals(module.answer, [2, { tag: "Some", value: "0" }, "LD"]);
        }
      }
    }
    for (const effect of [
      '(Reflect:set other "newKey" 2)',
      '(Object:assign other (obj :newKey 2))',
      '(Reflect:set other "value" (do (trace:push "X") 2))',
      '(trace:push "X") (Reflect:set other "value" 2)',
      '(bind ignored (Reflect:set other "newKey" 2))',
    ]) {
      assertThrows(() => compile(`${option}
        (bind (:Option :number) input (lookup "zero"))
        (bind other (obj :value 1)) ${effect}
        (bind direct (>>= input describe))`), Error, "proved local owner");
    }
    for (const definition of [
      '(func change :args () :returns :void :body (Reflect:set other "value" 3))',
      '(bind change (fn () (Reflect:set other "value" 3)))',
    ]) {
      const js = compile(`${option}
        (bind (:Option :number) input (lookup "zero"))
        (bind other (obj :value 1)) ${definition}
        (Reflect:set other "value" 2) (bind direct (>>= input describe))
        (exports answer) (bind answer #a(other:value direct))`);
      const module = await import(`data:text/javascript,${encodeURIComponent(js)}#definition-${route}-${encodeURIComponent(definition)}`);
      assertEquals(module.answer, [2, { tag: "Some", value: "0" }]);
    }
    for (const effect of [
      '(do (Reflect:set input "value" "wrong"))',
      '(bind ignored (do (Reflect:set input "value" "wrong")))',
      '(bind alias input) (Reflect:set alias "value" "wrong")',
    ]) {
      assertThrows(() => compile(`${option}
        (bind (:Option :number) input (lookup "zero")) ${effect}
        (bind direct (>>= input describe))`), Error, "proved local owner");
    }
  }
});
