import { assertEquals, assertMatch, assertThrows } from "jsr:@std/assert";
import { lykn } from "lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";

const identity = "(func (identity A) :args (:A value) :returns :A :body value)";

const forwardingRelay = `(func (relay A B) :args (:A x (:function (:A) :B) f) :returns :B :body (f x))`;
const forwardingSequence = `(func (seq X A B)
    :args ((:function (:X) :A) start (:function (:A) :B) finish)
    :returns (:function (:X) :B)
    :body (fn (:X x) (relay (start x) finish)))`;
const forwardingOption = `(type (Option T) :constructors ((Some :T value) None))
    (func (>>= A B) :args ((:Option :A) option (:function (:A) (:Option :B)) next)
      :returns (:Option :B) :body (match option
        ((Option:Some value) (next value)) (Option:None Option:None)))
    (func (>=> X A B) :args ((:function (:X) (:Option :A)) first
      (:function (:A) (:Option :B)) next) :returns (:function (:X) (:Option :B))
      :body (fn (:X x) (>>= (first x) next)))`;
Deno.test("nested calls preserve stable lexical callback evidence", () => {
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(`${forwardingRelay} ${forwardingSequence}
      (bind (:function (:number) :number) plus (fn (:number n) (+ n 1)))
      (bind finish (cell 0)) (reset! finish 1)
      (bind saved (seq plus plus)) (saved 4)`)), 6);
    assertEquals((0, eval)(compile(`${forwardingOption}
      (bind (:function (:number) (:Option :number)) f (fn (:number n) (Option:Some n)))
      (bind (:function (:number) (:Option :string)) g (fn (:number n) (Option:Some (String n))))
      (bind saved (>=> f g))
      (array (match (saved 0) ((Option:Some value) value) (Option:None "none")))`)), ["0"]);
    const error = assertThrows(() => compile(`${forwardingRelay} ${forwardingSequence}
      (bind (:function (:number) :number) plus (fn (:number n) (+ n 1)))
      (seq plus (fn (:string s) s))`), Error, "parametric type");
    assertMatch(error.message, /conflict|incompatible/);
  }
});

Deno.test("forwarded callbacks retain source call order", () => {
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(`${forwardingRelay} ${forwardingSequence}
      (bind events #a())
      (bind (:function (:number) :number) first (fn (:number n) (do (events:push "first") (+ n 1))))
      (bind (:function (:number) :number) second (fn (:number n) (do (events:push "second") (+ n 1))))
      (bind saved (seq first second))
      (bind a (saved 4)) (bind b (saved 1))
      (array a b (events:join ","))`)), [6, 3, "first,second,first,second"]);
  }
});

Deno.test("forwarded callbacks do not retain abstract values across effects", () => {
  for (const compile of [lykn, compileLykn]) {
    // A compatible callback can still mutate an alias of the held value.
    const unsafe = assertThrows(() => compile(`
      (func (unsafe A B) :args (:A held (:function (:B) :B) change :B input)
        :returns :A :body (do (change input) held))
      (bind packet (obj :n 1))
      (unsafe packet (fn (:number n) (+ n 1)) 4)`), Error, "parametric type");
    assertMatch(unsafe.message, /rigid result|opaque|mutable|checked type/);
  }
});

Deno.test("forwarded callbacks reject writes", () => {
  for (const compile of [lykn, compileLykn]) {
    const write = assertThrows(() => compile(`
      (func (rewrite A) :args ((:function (:A) :A) first (:function (:A) :A) next)
        :returns (:function (:A) :A)
        :body (fn (:A x) (do (set! next first) (next x))))`), Error, "parametric type");
    assertMatch(write.message, /unsupported operation|mutable|shadowed operation/);
  }
});

Deno.test("forwarded callbacks respect lexical shadows", () => {
  for (const compile of [lykn, compileLykn]) {
    // The local shadow supplies its own signature, never the outer one.
    const shadow = assertThrows(() => compile(`${forwardingRelay} ${forwardingSequence}
      (bind (:function (:number) :number) plus (fn (:number n) (+ n 1)))
      (let (plus "bad") (seq plus plus))`), Error, "parametric type");
    assertMatch(shadow.message, /conflict|incompatible|proved type/);
  }
});

Deno.test("exact text callbacks require proved scalar parts", () => {
  const check = "(bind (:function (:number) :number) check (fn (:number n) n))";
  for (const compile of [lykn, compileLykn]) {
    for (const wrapper of ["String", "template"]) {
      for (const part of ["n", '"tea"', "false", "(check n)", "(+ n 1)"]) {
        assertEquals((0, eval)(compile(`${check}
          (bind (:function (:number) :string) show (fn (:number n) (${wrapper} ${part})))
          (show 3)`)), part === "n" || part === "(check n)" ? "3" :
          part === '"tea"' ? "tea" : part === "false" ? "false" : "4");
      }
      for (const part of ["null", "#a(3)", '(js:eval "3")', "((fn (:number x) x) n)",
        '((fn (:number x) x) "bad")', '(check "bad")', '(+ n "bad")',
        '(? true 3 (check "bad"))']) {
        assertThrows(() => compile(`${check}
          (bind (:function (:number) :string) show (fn (:number n) (${wrapper} ${part})))`),
        Error, "parametric type", `${wrapper} ${part}`);
      }
      assertThrows(() => compile(`(bind (:function (:any) :string) show
        (fn (:any n) (${wrapper} n)))`), Error, "parametric type");
      compile(`(bind (:function (:bigint) :string) show (fn (:bigint n) (${wrapper} n)))`);
    }
  }
});

Deno.test("exact scalar callbacks prove bounded literal products and equality", () => {
  for (const compile of [lykn, compileLykn]) {
    for (const body of [
      "(func (scale A) :args (:A tag :number n) :returns :number :body (* n 2))",
      "(func (equal A) :args (:A tag :number n) :returns :boolean :body (= n 2))",
    ]) {
      const error = assertThrows(() => compile(body), Error, "parametric type");
      assertMatch(error.message, /does not prove its rigid result/);
    }
    assertEquals((0, eval)(compile(`
      (func (scaled A) :args (:A tag) :returns (:function (:number) :number)
        :body (fn (:number n) (* n 2)))
      (bind twice (scaled true)) (twice 21)`)), 42);
    for (const expression of ["(* n 2)", "(* 2 n)", "(* n -2)", "(* 0.5 n)", "(* n 0.00000001)"]) {
      assertEquals((0, eval)(compile(`(bind (:function (:number) :number) scale
        (fn (:number n) ${expression})) (scale 3)`)),
      expression === "(* n -2)" ? -6 : expression === "(* 0.5 n)" ? 1.5 :
        expression === "(* n 0.00000001)" ? 3 * 0.00000001 : 6);
    }
    for (const expression of ["(* n 0)", "(* -0 n)", "(* n Infinity)", "(* n 9007199254740992)",
      "(* n (+ 1 1))", "(* n 2 3)", "(+ n n)", '(* n "2")',
      '(let (* (fn (:number a :number b) "bad")) (* n 2))',
      `(* n 0.${"0".repeat(400)}1)`]) {
      assertThrows(() => compile(`(bind (:function (:number) :number) scale
        (fn (:number n) ${expression}))`), Error, "parametric type", expression);
    }
    for (const [type, expression] of [[":number", "(= n 42)"], [":string", '(= "42" n)'],
      [":boolean", "(= n false)"]]) {
      assertEquals((0, eval)(compile(`(bind (:function (${type}) :boolean) same
        (fn (${type} n) ${expression})) true`)), true);
    }
    for (const expression of ["(!= n 42)", "(= n)", "(= n 42 3)", '(= n "42")',
      '(= n (js:eval "42"))',
      '(let (= (fn (:number a :number b) "bad")) (= n 42))']) {
      assertThrows(() => compile(`(bind (:function (:number) :boolean) same
        (fn (:number n) ${expression}))`), Error, "parametric type", expression);
    }
  }
});

Deno.test("returned closures retain one proved instance", () => {
  const factory = `(func make-step :args () :returns (:function (:number) :number) :body
    (bind by 2) (fn (:number n) (+ n by)))`;
  const generic = `(func (capture A) :args (:A value) :returns (:function () :A) :body (fn () value))
    (func (keep A) :args (:A fallback) :returns (:function (:A) :A) :body (fn (:A item) fallback))`;
  for (const compile of [lykn, compileLykn]) {
    for (const neighbor of ["", identity]) {
      assertEquals((0, eval)(compile(`${neighbor} ${factory}
        (bind step (make-step)) (bind saved step) (array (step 40) (saved 3))`)), [42, 5]);
      assertEquals((0, eval)(compile(`${neighbor} ${generic}
        (bind num (capture 42)) (bind text (capture "tea")) (bind once (keep 42))
        (array (num) (text) (once 3))`)), [42, "tea", 42]);
      for (const use of ['(step "bad")', '(step)', '((make-step) "bad")',
        '(? true 42 (step "bad"))']) {
        assertThrows(() => compile(`${neighbor} ${factory} (bind step (make-step)) ${use}`), Error);
      }
      assertThrows(() => compile(`${neighbor} ${generic} (bind once (keep 42)) (once "bad")`), Error);
    }
  }
});

Deno.test("returned closure proof covers branches, local slots and effects", () => {
  const factory = `(func make-step :args () :returns (:function (:number) :number) :body
    (bind by 2) (bind (:function (:number) :number) add (fn (:number n) (+ n by))) add)`;
  for (const compile of [lykn, compileLykn]) {
    for (const neighbor of ["", identity]) {
      const prefix = `${neighbor} ${factory} (bind step (make-step))`;
      assertEquals((0, eval)(compile(`${prefix}
        (func read :args () :returns :number :body (bind local step) (local 40)) (read)`)), 42);
      assertEquals((0, eval)(compile(`${prefix} (bind box (obj :n 0))
        (bind answer (? true (step (do (set! box:n (+ box:n 1)) 40))
          (step (do (set! box:n 99) 0)))) (array answer box:n)`)), [42, 1]);
      for (const use of ['(? true 42 (step "bad"))', '(? false (step) 42)',
        '(func wrong :args () :returns :string :body (step 40))',
        '(bind (:function (:number) :string) wrong step)']) {
        const error = assertThrows(() => compile(`${prefix} ${use}`), Error, "parametric type");
        assertMatch(error.message, /incompatible input|wrong arity|does not match|no matching signature/);
      }
      for (const condition of ["true", "false"]) {
        assertThrows(() => compile(`${neighbor}
          (func bad :args () :returns (:function (:number) :number) :body
            (? ${condition} (fn (:number n) (+ n 2)) (fn (:number n) "tea")))`), Error, "parametric type");
      }
      assertEquals((0, eval)(compile(`${neighbor}
        (func choose :args () :returns (:function (:number) :number) :body
          (bind by 2) (? true (fn (:number n) (+ n by)) (fn (:number n) (+ n 1))))
        ((choose) 40)`)), 42);
    }
  }
});

Deno.test("factory arguments execute once before returned calls", () => {
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(`
      (bind calls (obj :n 0))
      (func make-step :args (:number ignored) :returns (:function (:number) :number) :body
        (bind by 2) (fn (:number n) (+ n by)))
      (bind step (make-step (do (set! calls:n (+ 1 calls:n)) 0)))
      (bind saved step) (array (step 40) (saved 3) calls:n)`)), [42, 5, 1]);
  }
});

Deno.test("returned rigid captures require stable scalar instances", () => {
  const capture = "(func (capture A) :args (:A value) :returns (:function () :A) :body (fn () value))";
  const parcel = "(type (Parcel T) :constructors ((Wrap :T value))) (bind (:Parcel :number) packet (Parcel:Wrap 8)) (bind alias packet)";
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(`${capture} (bind first (capture 42))
      (console:log "between") (bind second (capture "tea")) (bind flag (capture true))
      (bind zero (capture 0)) (bind no (capture false))
      (array (first) (second) (flag) (zero) (no))`)), [42, "tea", true, 0, false]);
    assertThrows(() => compile(`${capture} ${parcel} (bind bad (capture alias)) (bad)`), Error, "parametric type");
    for (const bad of [
      "(func (bad A) :args (:A value) :returns (:function () :A) :body (fn () 42))",
      "(func (bad A B) :args (:A value :B other) :returns (:function () :A) :body (fn () other))",
      "(func (bad A) :args (:A value) :returns (:function () :A) :body (fn () (let (value 1) value)))",
    ]) {
      const error = assertThrows(() => compile(bad), Error, "parametric type");
      assertMatch(error.message, /does not match|no matching type|conflicting|does not prove/);
    }
  }
});

Deno.test("returned greeter checks its captured argument", () => {
  const factory = `(func make-greeter :args (:string prefix) :returns (:function (:string) :string) :body
    (fn (:string name) (template prefix name)))`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(`${factory} (bind greet (make-greeter "Hi ")) (greet "Duncan")`)), "Hi Duncan");
    const error = assertThrows(() => compile(`${factory} (make-greeter 42)`), Error, "parametric type");
    assertMatch(error.message, /argument 1.*expects|incompatible type/);
  }
});

Deno.test("stored call admission includes unselected initializer paths", () => {
  const slot = "(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))";
  for (const compile of [lykn, compileLykn]) {
    for (const initializer of [
      '(? true 42 (step "tea"))',
      '(? false 42 (step "tea"))',
      '(? true 42 (do (step)))',
    ]) {
      for (const annotation of ["", ":number "]) {
        assertThrows(() => compile(`${slot} (bind ${annotation}answer ${initializer}) answer`),
          Error, initializer.includes("(step)") ? "expects 1 argument" : "incompatible",
          `${annotation}${initializer}`);
      }
    }
    assertEquals((0, eval)(compile(`${slot}
      (bind answer (? true 42 (let (step (fn (:string x) x)) (step "tea"))))
      answer`)), 42);
  }
});

Deno.test("stored call admission follows lexical scope and selected effects", () => {
  const slot = "(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))";
  for (const compile of [lykn, compileLykn]) {
    for (const neighbor of ["", identity]) {
      const prefix = `${neighbor} ${slot}`;
      for (const body of [
        '(bind again step) (bind answer (? true 42 (again "tea"))) answer',
        '(bind x "tea") (? true 42 (step x))',
        '(? true (let (step (fn (:string x) x)) (step "tea")) (step "tea"))',
        '(bind pick (= 1 1)) (bind answer (? pick (step 40) (step "tea"))) answer',
      ]) {
        assertThrows(() => compile(`${prefix} ${body}`), Error, "incompatible");
      }
      for (const body of [
        '(bind again step) (again 40)',
        '(let (step (fn (:string x) x)) (step "tea")) (step 40)',
        '(do (bind step (fn (:string x) x)) (step "tea")) (step 40)',
        '(bind answer (? true 42 (let (step (fn (:string x) x)) (step "tea")))) answer',
        '(bind answer (? true 42 (quote (step "tea")))) answer',
      ]) {
        assertEquals((0, eval)(compile(`${prefix} ${body}`)), 42);
      }
      assertEquals((0, eval)(compile(`${prefix}
        (bind box (obj :n 0))
        (bind answer (? true (step 40) (do (set! box:n 1) (step 0))))
        (array answer box:n)`)), [42, 0]);
      assertEquals((0, eval)(compile(`${prefix}
        (bind box (obj :n 0))
        (bind answer (? false (step 40) (do (set! box:n (+ 1 box:n)) (step 0))))
        (array answer box:n)`)), [2, 1]);
      for (const pick of ["0", "1"]) {
        assertEquals((0, eval)(compile(`${prefix}
          (bind box (obj :n 0))
          (bind answer (? (= box:n ${pick})
            (do (set! box:n 7) (step 40)) (do (set! box:n 8) (step 0))))
          (array answer box:n)`)), pick === "0" ? [42, 7] : [2, 8]);
      }
    }
  }
});

Deno.test("stored use checks leave unrelated admission and skipped state unchanged", () => {
  const slot = "(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))";
  for (const compile of [lykn, compileLykn]) {
    for (const prefix of ["", slot]) {
      for (const declaration of [identity, "(type (Box T) :constructors ((Pack :T value)))"]) {
        const value = declaration === identity ? "id" : "Box";
        const source = declaration === identity
          ? declaration.replace("identity", "id") : declaration;
        assertEquals((0, eval)(compile(`${source} ${prefix}
          (bind n (? true 42 ${value})) n`)), 42);
      }
    }
    assertEquals((0, eval)(compile(`${slot} (bind x 40)
      (bind box (obj :n 0))
      (bind answer (? true 42 (do (set! box:n 1) (step x))))
      (array answer (step x) box:n)`)), [42, 42, 0]);
    assertThrows(() => compile(`${slot} (console:log (? false (step "tea") (step)))`),
      Error, "incompatible");
    assertEquals((0, eval)(compile(`${slot} (bind n (? true 42 (quote (step "tea")))) n`)), 42);
    compile(`${slot} (quote (step "tea")) (console:log 42)`);
  }
});

Deno.test("exact arguments retain normal inference and parameter shadows", () => {
  const generic = "(func (id T) :args (:T x) :returns :T :body x)";
  const slot = "(bind (:function (:number) :number) step (fn (:number n) (+ n 2)))";
  for (const compile of [lykn, compileLykn]) {
    for (const condition of ["true", "false"]) {
      const choose = (value) => condition === "true"
        ? `(? true ${value} 42)` : `(? false 42 ${value})`;
      for (const argument of ["(id 40)", "(? true 40 1)", "(let (x 40) x)"]) {
        assertEquals((0, eval)(compile(`${generic} ${slot} ${choose(`(step ${argument})`)}`)), 42);
      }
      assertEquals((0, eval)(compile(`${generic} ${slot}
        (bind answer (? ${condition} 42 (do
          (bind echo (fn (:function step) (step "tea"))) 42))) answer`)), 42);
      const invalid = (value) => condition === "true"
        ? `(? true ${value} 42)` : `(? false 42 ${value})`;
      assertThrows(() => compile(`${generic} ${slot}
        ${invalid("(step (+ 39 1))")}`), Error, "has no proved type");
      assertThrows(() => compile(`${generic} ${slot}
        ${invalid('(step (id "tea"))')}`), Error, "conflicting evidence");
    }
  }
});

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
    [`(type (Box T) :constructors ((Wrap :T value)))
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

Deno.test("saved composition lesson preserves timing, partials and receivers", async () => {
  const source = await Deno.readTextFile("examples/surface/saved-composition.lykn");
  for (const compile of [lykn, compileLykn]) {
    const calls = [];
    const consl = { log: (...args) => calls.push(args) };
    const output = compile(source);
    const executable = output.replace(/^import consl from "@lykn\/consl";\n/m, "");
    assertEquals(executable === output, false);
    eval(executable);
    assertEquals(calls, [
      ["saved:", 10, 20], ["reversed:", 8, 18], ["explicit:", 10, 20], ["now:", 10],
      ["matches:", true, false], ["nested:", "10", "20"], ["constructed:", "A,B"],
      ["called:", 10, 20, "A,B,f,g,f,g"], ["same error:", true],
      ["after success:", 6, "A,B,f,g,f,g,after"],
      ["items:0:false", "items:0:false", "items:0:false"],
      ["fixed and fresh:", 11, 21, 12, 23, 3], ["live, snapshot, comparison:", 8, 5, 100],
      ["extracted method lost its receiver"], ["wrapped:", "HELLO"], ["mapped:", [10, 20]],
      ["discard:", 0], ["clauses:", "number:3", "text:tea"], ["missing argument is rejected"],
      ["same parse error:", true], ["retry results:", "Ok:0", "Err:at most 10 retries"],
      ["retry calls:", "parse,parse,validate,parse,validate"],
      ["retry labels:", "retries:0:false", "retries:3:true"],
    ]);
  }
});

Deno.test("threading lesson runs on both JavaScript entries", async () => {
  const source = await Deno.readTextFile("examples/surface/threading.lykn");
  for (const compile of [lykn, compileLykn]) {
    const calls = [];
    const consl = {
      log: (...args) => calls.push(args),
      logLines: (lines) => calls.push(...lines.map((line) => [line])),
    };
    const output = compile(source);
    const executable = output.replace(/^import consl from "@lykn\/consl";\n/m, "");
    assertEquals(executable === output, false);
    eval(executable);
    assertEquals(calls, [
      ["thread-first:", "HELLO"], ["5 + 3 then * 2:", 16], ["sum of evens*10:", 300],
      ["city: TULSA"], ["missing: undefined"], ["some->> result:", 40],
      ["found:", "Duncan", "age:", 42], ["not found"], ["got name:", "Duncan"],
      ["no name"], ["value present: 42"], ["doubled: 84"],
    ]);
  }
});

Deno.test("threading places values and stops only for nil", () => {
  const source = `
    (bind seen #a())
    (func mark :args (:any value) :returns :any :body (seen:push value) value)
    (func prefix-text :args (:string prefix :string value) :returns :string
      :body (template prefix value))
    (func scale-items :args (:number factor :array items) :returns :array
      :body (items:map (fn (:number n) (* n factor))))
    (array (-> "x" (:to-upper-case)) (->> #a(2 3) (scale-items 4))
      (some-> null (mark)) (some->> undefined (mark))
      (some-> false (mark)) (some->> 0 (mark))
      (some->> "x" (prefix-text "A") (prefix-text "B")) seen)`;
  for (const compile of [lykn, compileLykn]) {
    assertEquals((0, eval)(compile(source)), ["X", [8, 12], null, undefined, false, 0, "BAx", [false, 0]]);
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
    (type (Option A) :constructors ((None) (Some :A value)))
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
    `(type (Option T) :constructors ((Some :T value) None))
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
  const family = "(type (Option T) :constructors ((Some :T value) None))";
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
      (type (Option T) :constructors ((Some :T value) None))
      ${identity}
      (bind (:Option :number) box (Option:Some 17))
      (bind (:Option :number) escaped (identity box))
      (set! box:value "bad")
      (bind :number wrong (match escaped ((Option:Some value) value) (Option:None 0)))`), Error);
    assertThrows(() => compile(`
      (type (Option T) :constructors ((Some :T value) None))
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

Deno.test("stored calls use match payloads and clause-local shadows", () => {
  const prefix = `
    (type (Parcel T) :constructors ((Wrap :T item)))
    (bind (:Parcel :string) packet (Parcel:Wrap "tea"))
    (bind :number offset 2)
    (bind (:function (:number) :number) step (fn (:number n) (+ n 2)))`;
  for (const compile of [lykn, compileLykn]) {
    for (const condition of ["true", "false"]) {
      for (const arm of [
        "((Parcel:Wrap offset) (step offset))",
        "((Parcel:Wrap offset) :when (= (step offset) 2) 42) (_ 42)",
        "((Parcel:Wrap offset) :when (not (= (step offset) 2)) 42) (_ 42)",
        "((Parcel:Wrap offset) :when (do (= (step offset) 2)) 42) (_ 42)",
        "((Parcel:Wrap offset) :when (? true (= (step offset) 2) false) 42) (_ 42)",
        "((Parcel:Wrap offset) (let (saved step) (saved offset)))",
      ]) {
        const source = `${prefix} (bind answer (? ${condition} 42 (match packet ${arm}))) answer`;
        assertThrows(() => compile(source), Error, "incompatible type");
      }
      for (const [arm, wanted] of [
        ['((Parcel:Wrap step) (? true 42 (step "tea")))', 42],
        ["((Parcel:Wrap offset) (let (offset 40) (step offset)))", 42],
        ["((Parcel:Wrap other) (step offset))", condition === "true" ? 42 : 4],
        ["((Parcel:Wrap offset) :when false 42) (_ (step offset))", condition === "true" ? 42 : 4],
        ["((Parcel:Wrap other) :when (not (= (step offset) 2)) 42) (_ 42)", 42],
      ]) {
        const source = `${prefix} (bind answer (? ${condition} 42 (match packet ${arm}))) answer`;
        assertEquals((0, eval)(compile(source)), wanted);
      }
      const numeric = `
        (type (Parcel T) :constructors ((Wrap :T item)))
        (bind (:Parcel :number) packet (Parcel:Wrap 40))
        (bind (:function (:number) :number) step (fn (:number n) (+ n 2)))
        (bind answer (? ${condition} 42 (match packet ((Parcel:Wrap value) (step value)))))
        answer`;
      assertEquals((0, eval)(compile(numeric)), 42);
    }
  }
});

Deno.test("match payload cannot supply finite numeric capture proof", () => {
  const closure = "(bind (:function (:number) :number) plus (fn (:number n) (+ n offset)))";
  for (const compile of [lykn, compileLykn]) {
    for (const [type, value] of [[":number", "40"], [":string", '"tea"']]) {
      const source = `
        (type (Parcel T) :constructors ((Wrap :T item))) (bind offset 2)
        (bind (:Parcel ${type}) packet (Parcel:Wrap ${value}))
        (match packet ((Parcel:Wrap offset) (do ${closure} (plus 40))))`;
      assertThrows(() => compile(source), Error);
    }
    for (const arm of [
      `((Parcel:Wrap other) (do ${closure} (plus 40)))`,
      `((Parcel:Wrap offset) (do (bind offset 2) ${closure} (plus 40)))`,
    ]) {
      const source = `
        (type (Parcel T) :constructors ((Wrap :T item))) (bind offset 2)
        (bind (:Parcel :number) packet (Parcel:Wrap 40))
        (bind result (match packet ${arm})) result`;
      assertEquals((0, eval)(compile(source)), 42);
    }
  }
});

Deno.test("inline match subjects retain checked payload evidence", () => {
  const prefix = `(type (Parcel T) :constructors ((Wrap :T item)))
    (bind (:function (:number) :number) step (fn (:number n) (+ n 2)))`;
  for (const compile of [lykn, compileLykn]) {
    for (const prelude of ["", "(bind (:Parcel :number) packet (Parcel:Wrap 40)) (bind :number offset 2)"]) {
      for (const condition of ["true", "false"]) {
        const source = `${prefix} ${prelude}
          (bind answer (? ${condition} 42 (match (Parcel:Wrap 40) ((Parcel:Wrap value) (step value)))))
          answer`;
        assertEquals((0, eval)(compile(source)), 42);
        const wrong = source.replace("(Parcel:Wrap 40) ((Parcel:Wrap value)", '(Parcel:Wrap "tea") ((Parcel:Wrap value)');
        assertThrows(() => compile(wrong), Error);
      }
    }
  }
});
