import { assertEquals, assertThrows } from "jsr:@std/assert";
import { lykn } from "lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";

const identity = "(func (identity A) :args (:A value) :returns :A :body value)";

Deno.test("ordinary returns compare only proved stored slot results", () => {
  const slot = "(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))";
  for (const compile of [lykn, compileLykn]) {
    assertThrows(() => compile(`${slot}
      (func answer :args () :returns :string :body (step 40))`), Error, "return");
    assertThrows(() => compile(`${slot}
      (console:log (? true 42 (step "tea")))`), Error, "incompatible");
    assertEquals((0, eval)(compile(`${slot}
      (func answer :args () :returns :number :body (let (n 40) (step n)))
      (answer)`)), 42);
    assertEquals((0, eval)(compile(`${slot}
      (func answer :args () :returns :string :body (? true "safe" (step 40)))
      (answer)`)), "safe");
  }
});

Deno.test("stored result flow respects aliases, reachability and erasure", () => {
  const slot = "(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))";
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(`
      (bind (:function (:any) :any) pass (fn (:any x) x))
      (func answer :args (:any item) :returns :string :body (pass item)) (answer "safe")`)), "safe");
    for (const body of [
      "(bind saved step) (bind (:function (:number) :number) again saved) (again 40)",
      "(let (saved step) (do (bind (:function (:number) :number) again saved) (again 40)))",
      "(let (n 40) 0 (step n))",
    ]) {
      assertEquals((0, eval)(compile(`${slot}
        (func answer :args () :returns :number :body ${body}) (answer)`)), 42);
    }
    for (const body of [
      '(bind :any saved step) (bind (:function (:number) :number) again saved) (again 40)',
      '(let (:function saved step) (do (bind (:function (:number) :number) again saved) (again 40)))',
    ]) {
      assertThrows(() => compile(`${slot} (func answer :args () :body ${body})`), Error);
    }
    for (const body of [
      '(if true (return "42")) (step 40)',
      '(if done (return "x") (return "42")) (step 40)',
      '(let (k 1) (return "42")) (step 40)',
      '(func inner :args () :returns :number :body (return (step 40)) 0) "42"',
    ]) {
      assertEquals((0, eval)(compile(`${slot}
        (func answer :args (:boolean done) :returns :string :body ${body}) (answer false)`)), "42");
    }
    assertThrows(() => compile(`${slot}
      (func answer :args (:boolean done) :returns :string :body (if done (return "x")) (step 40))`),
    Error, "return");
    assertThrows(() => compile(`${slot}
      (console:log (? true 42 (array (step "tea"))))`), Error, "incompatible");
  }
});

Deno.test("ordinary local exact callbacks retain their signatures", () => {
  const wrap = (body) => `(func answer :args () :body ${body}) (answer)`;
  for (const compile of [lykn, compileLykn]) {
    const binding = `(bind offset 2)
      (bind (:function (:number) :number) step (fn (:number n) (+ n offset)))
      (bind again step)`;
    assertEquals((0, eval)(compile(wrap(`${binding} (again 40)`))), 42);
    assertThrows(() => compile(wrap(`${binding} (again "tea")`)), Error, "callback");
    assertThrows(() => compile(wrap(`${binding} (again)`)), Error, "callback");
  }
});

Deno.test("local exact callbacks respect grouped and scoped evidence", () => {
  for (const compile of [lykn, compileLykn]) {
    const generic = `${identity} (func answer :args () :body
      (let ((:function (:number) :number) step identity) (step 42))) (answer)`;
    assertEquals((0, eval)(compile(generic)), 42);
    assertThrows(() => compile(`(func answer :args () :body
      (bind :any offset 2)
      (bind (:function (:number) :number) step (fn (:number n) (+ n offset)))
      (step 40)) (answer)`), Error, "callback result");
    assertThrows(() => compile(`(func answer :args () :body
      (bind (:function (:number) :number) step
        (fn (:number n) (do (bind :any offset 2) (+ n offset))))
      (step 40)) (answer)`), Error, "callback result");
    assertThrows(() => compile(`(func answer :args () :body
      (bind (:function (:number) :number) step (fn (:number n) (+ n 2)) again step)
      (again "tea")) (answer)`), Error, "callback");
  }
});

Deno.test("ordinary exact stored callbacks check their result evidence", () => {
  const accepted = `
    (bind by-two 2)
    (bind (:function (:number) :number) step
      (fn (:number n) (+ n by-two)))
    (bind again step)
    (bind (:function (:number) :string) describe
      (fn (:number n) (template n " g")))
    (array (step 40) (again 40) (describe (step 40)))`;
  const invalid = `
    (bind (:function (:number) :number) step
      (fn (:number n) (if true 42 "tea")))
    (step 40)`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(accepted)), [42, 42, "42 g"]);
    assertThrows(() => compile(invalid), Error, "callback result");
    assertThrows(() => compile(`
      (bind (:function (:number) :number) step (fn (:string text) 42))
    `), Error, "function");
    assertThrows(() => compile(`
      (bind (:function (:number) :number) step (fn (:number n) n))
      (step "wrong")
    `), Error, "incompatible type");
    assertThrows(() => compile(`
      (bind (:function (:number) :number) step (fn (:number n) n))
      (step 1 2)
    `), Error, "expects 1 argument");
    assertThrows(() => compile(`
      (bind (:function (:number) :number) step (Object:assign (obj :value 1)))
    `), Error, "typed function bind");
  }
});

Deno.test("finite callback capture follows local and grouped lexical bindings", () => {
  const accepted = [
    `(bind one 1 by 2)
     (bind (:function (:number) :number) step (fn (:number n) (+ n by)))
     (step 40)`,
    `(bind by 2)
     (bind (:function (:number) :number) step (fn (:number n) (do (bind k 2) (+ n k))))
     (step 40)`,
    `(bind by 2)
     (bind (:function (:number) :number) step (fn (:number n) (do (bind x "tea") (+ n by))))
     (step 40)`,
    `(bind by 2)
     (bind box (obj :value 1))
     (set! box:value 3)
     (bind (:function (:number) :number) step (fn (:number n) (+ n by)))
     (step 40)`,
  ];
  const rejected = [
    [`(bind by 2)
     (bind (:function (:number) :number) step (fn (:number n) (do (bind by "tea") (+ n by))))`, "callback result"],
    [`(bind by 2)
     (bind (:function (:number) :number) step (fn (:number n) (let (by "tea") (+ n by))))`, "callback result"],
    [`(bind by 2)
     (bind (:function (:number) :number) step (fn (:number n) (do (bind x 1 by "tea") (+ n by))))`, "callback result"],
    [`(bind by 2)
     (bind (:function (:number) :number) step (fn (:number n) (do (bind :string by "tea") (+ n by))))`, "callback result"],
    [`(bind by 2)
     (bind (:function (:number) :number) step (fn (:number n) (do (bind by n) (+ n by))))`, "callback result"],
    [`(bind by 2)
     (bind (:function (:number) :number) step (fn (:number n) (do (bind by Infinity) (+ n by))))`, "callback result"],
    [`(type (Box T) (Wrap :T value))
     (bind by 2)
     (bind (:function (:number) :number) step
       (fn (:number n) (match (Box:Wrap "tea") ((Box:Wrap by) (+ n by)))))`, "callback result"],
    [`(bind by 2)
     (bind (:function (:number) :number) step (fn (:number n) n))
     (bind by step)
     (bind (:function (:number) :number) other (fn (:number n) (+ n by)))`, "callback result"],
    [`(bind by 2)
     (bind (:function (:number) :number) step
       (fn (:number n) (? true (+ n by) (do (bind by "tea") (+ n by)))))`, "callback result"],
    [`(bind by Infinity)
     (bind (:function (:number) :number) step (fn (:number n) (+ n by)))`, "callback result"],
  ];
  for (const compile of [lykn, compileLykn]) {
    for (const source of accepted) assertEquals((0, eval)(compile(source)), 42);
    for (const [source, diagnostic] of rejected) assertThrows(() => compile(source), Error, diagnostic);
  }
});

Deno.test("stored function surface lesson runs on both compiler routes", async () => {
  const source = await Deno.readTextFile("examples/surface/stored-functions.lykn");
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(source)), [42, 42, "42 g"]);
  }
});

Deno.test("rank-one named functions check rigid definitions and instantiate each call", () => {
  const source = `${identity}
    (array (identity 42) (identity "hello"))`;
  for (const compile of [lykn, compileLykn]) {
    const output = compile(source);
    assertEquals((0, eval)(output), [42, "hello"]);
    assertEquals(output.match(/function identity/g)?.length, 1);
    assertThrows(() => compile("(func (identity A) :args (:A value) :returns :A :body 42)"), Error, "rigid result");
    assertThrows(() => compile("(func (identity A) :args (:A value) :returns :A :body (if true value 42))"), Error);
    assertThrows(() => compile("(func (same A) :args (:A x :A y) :returns :A :body x) (same 1 \"s\")"), Error, "conflicting evidence");
    assertThrows(() => compile(`${identity} (bind escape identity)`), Error, "exact function type");
  }
});

Deno.test("rank-one calls use immediate result context and exact function slots", () => {
  const source = `
    (type (Option A) (None) (Some :A value)
    )
    (func (empty-option A) :args () :returns (:Option :A) :body Option:None)
    ${identity}
    (bind (:Option :number) ready (empty-option))
    (bind (:function (:number) :number) copy-number identity)
    (array ready (copy-number 7))`;
  for (const compile of [lykn, compileLykn]) {
    const output = compile(source);
    assertEquals((0, eval)(output), [{ tag: "None" }, 7]);
    assertThrows(() => compile(source.replace("(copy-number 7)", '(copy-number "bad")')), Error);
    assertThrows(() => compile(source.replace("(bind (:Option :number) ready (empty-option))", "(empty-option)")), Error, "cannot infer");
    assertThrows(() => compile(source.replace("(:function (:number) :number)", "(:function (:number) :string)")), Error);
    assertThrows(() => compile(source.replace("(copy-number 7)", "(array copy-number)")), Error);
    const aliases = `${identity}
      (bind (:function (:number) :number) fixed identity)
      (bind other fixed) (bind again other) (again 42)`;
    assertEquals((0, eval)(compile(aliases)), 42);
    assertThrows(() => compile(aliases.replace("(again 42)", '(again "tea")')), Error, "incompatible type");
  }
});

Deno.test("rigid checks cover recursive calls, lexical values and all normal exits", () => {
  const source = `
    (func (recur A) :args (:A value :boolean again) :returns :A
      :body (if again (recur value false) value))
    (func (shadow A) :args (:A recur) :returns :A :body recur)
    (array (recur 9 true) (shadow "x"))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(source)), [9, "x"]);
    assertThrows(() => compile(source.replace("(recur value false)", "(recur 42 false)")), Error);
    assertThrows(() => compile("(func (double n) :args (:number n) :returns :number :body (* 2 n))"), Error);
    assertThrows(() => compile("(func (bad A) :args (:A x :boolean b) :returns :A :body (do (if b (return 1) x) x))"), Error);
    assertThrows(() => compile("(func (bad A) :args (:A x) :returns :A :body (do (foreign x) x))"), Error, "unsupported operation");
    assertEquals((0, eval)(compile("(func (ok A) :args (:A x :boolean b) :returns :A :body (if b x (throw 1))) (ok 3 true)")), 3);
  }
});

Deno.test("Book examples compile and execute on both Public routes", () => {
  const examples = [
    `${identity}
      (bind :number weight (identity 42))
      (bind :string label (identity "tea"))
      (array weight label)`,
    `${identity}
      (bind (:function (:number) :number) copy-weight identity)
      (copy-weight 42)`,
    `${identity}
      (bind :number grams (identity 42))
      (bind :string label (identity "tea"))
      (bind (:function (:number) :number) copy-weight identity)
      (array (copy-weight grams) label)`,
    `(type (Option T) (Some :T value) None)
      (func (empty-option A) :args () :returns (:Option :A) :body Option:None)
      (bind (:Option :number) weight (empty-option))
      (bind (:Option :string) label (empty-option))
      (= weight label)`,
  ];
  for (const compile of [lykn, compileLykn]) {
    const results = examples.map((source) => (0, eval)(compile(source)));
    assertEquals(results, [[42, "tea"], 42, [42, "tea"], true]);
    assertThrows(() => compile("(func (always-42 A) :args (:A value) :returns :A :body 42)"), Error);
  }
});

Deno.test("nested calls retain concrete evidence and reject escaped or foreign evidence", () => {
  const family = "(type (Option T) (Some :T value) None)";
  const source = `${family} ${identity}
    (bind (:Option :number) item (identity (Option:Some 42)))
    item:value`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(source)), 42);
    assertThrows(() => compile(source.replace("Some 42", 'Some "bad"')), Error);
    assertEquals((0, eval)(compile(identity + " (identity (identity 42))")), 42);
    assertThrows(() => compile(`${identity} (bind :number n (identity (JSON:parse "42")))`), Error);
    assertThrows(() => compile(`${identity} (func (lie B) :args (:A n) :returns :B :body n)`), Error);
    assertThrows(() => compile(`${identity} (bind leaked (array identity))`), Error);
    assertEquals((0, eval)(compile("(func (constant A) :args (:A n) :returns :number :body 42) (constant \"tea\")")), 42);
    assertThrows(() => compile(`${identity} (bind (:function (:number) :number) fixed identity) (func reader :args () :returns :number :body (fixed "wrong"))`), Error);
    assertEquals((0, eval)(compile(`${identity} (func reader :args (:number n) :returns :number :body (identity n)) (reader 42)`)), 42);
    assertEquals((0, eval)(compile(`${identity} (func reader :args (:number identity) :returns :number :body identity) (reader 42)`)), 42);
    assertThrows(() => compile(`${identity} (func (bad A) :args (:A identity) :returns :A :body (identity 42))`), Error, "shadowed operation");
    assertThrows(() => compile("(func (a T) :args (:T x) :returns :T :body (b x)) (func (b U) :args (:U x) :returns :U :body (a x))"), Error, "mutually recursive");
  }
});

Deno.test("let bindings shadow callable slots in sequential lexical scope", () => {
  const prefix = `${identity} (bind (:function (:number) :number) fixed identity)`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(`${prefix} (func use :args () :returns :string :body (let (fixed (fn (:string x) x)) (fixed "tea"))) (use)`)), "tea");
    assertEquals((0, eval)(compile(`${prefix} (let (local fixed) (local 42))`)), 42);
    assertThrows(() => compile(`${prefix} (let (local fixed) (local "tea"))`), Error);
    assertThrows(() => compile(`${prefix} (let (fixed (fixed "tea")) fixed)`), Error);
    assertEquals((0, eval)(compile(`${prefix} (let (fixed (fn (:string x) x) result (fixed "tea")) result)`)), "tea");
  }
});

Deno.test("dynamic bindings and mutated returned aliases cannot prove narrower facts", () => {
  for (const compile of [lykn, compileLykn]) {
    assertThrows(() => compile(`${identity} (bind :any dynamic 17) (bind :number wrong (identity dynamic))`), Error);
    assertThrows(() => compile(`
      (type (Option T) (Some :T value) None)
      ${identity}
      (bind (:Option :number) box (Option:Some 17))
      (bind (:Option :number) escaped (identity box))
      (set! box:value "bad")
      (bind :number wrong (match escaped ((Option:Some value) value) (Option:None 0)))`), Error);
    assertThrows(() => compile(`
      (type (Option T) (Some :T value) None)
      (func (keep A) :args ((:Option :A) box) :returns (:Option :A) :body box)
      (bind (:Option :number) box (Option:Some 17))
      (bind (:Option :number) escaped (keep box))
      (set! box:value "bad")
      (bind :number wrong (match escaped ((Option:Some value) value) (Option:None 0)))`), Error);
  }
});

Deno.test("conflicting call evidence identifies both types and their origins", () => {
  const cases = [
    [
      "(func (choose A) :args (:A x :A y) :returns :A :body x) (choose 17 \"tea\")",
      "parametric type application: conflicting evidence for 'A' in 'choose': argument 1 (:number) and argument 2 (:string)",
    ],
    [
      `${identity} (bind :string wrong (identity 17))`,
      "parametric type application: conflicting evidence for 'A' in 'identity': expected result (:string) and argument 1 (:number)",
    ],
  ];
  for (const compile of [lykn, compileLykn]) {
    for (const [source, message] of cases) {
      assertEquals(assertThrows(() => compile(source), Error).message, message);
    }
  }
});
