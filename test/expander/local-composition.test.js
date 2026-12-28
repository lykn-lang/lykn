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
