import { assertEquals, assertThrows } from "https://deno.land/std/assert/mod.ts";
import { lykn } from "lang/mod.js";
import { compileLykn } from "browser/compiler.js";
import { compile, read } from "lang/mod.js";
import { expand as browserExpand } from "lang/expander-browser.js";

const routes = [lykn, compileLykn, (source) => compile(browserExpand(read(source)))];
const declarations = `
(import "@lykn/fp" (>>= >=> >>>))
(type (Result T E)
  :constructors ((Ok :T value) (Err :E error))
  :implements ((>>= and-then)))
(func (and-then A B E)
  :args ((:Result :A :E) r (:-> (:A) (:Result :B :E)) next)
  :returns (:Result :B :E)
  :body (match r ((Result:Ok a) (next a)) ((Result:Err e) (Result:Err e))))
(func (map-error A E F)
  :args ((:Result :A :E) r (:-> (:E) :F) convert)
  :returns (:Result :A :F)
  :body (match r ((Result:Ok a) (Result:Ok a)) ((Result:Err e) (Result:Err (convert e)))))
(type RetryError :constructors ((Negative :number value) (TooMany :number value :number limit)))
(type ConfigError :constructors ((Missing :string path) (InvalidRetries :RetryError reason)))
(type OtherError :constructors ((OtherMissing :string path) (OtherInvalid :RetryError reason)))
(bind trace #a())
(bind (:-> (:string) (:Result :number :ConfigError)) lookup
  (fn (:string key)
    (trace:push "L")
    (cond ((= key "zero") (Result:Ok 0))
          ((= key "negative") (Result:Ok -1))
          ((= key "high") (Result:Ok 12))
          (:else (Result:Err (ConfigError:Missing "retries"))))))
(bind (:-> (:number) (:Result :number :RetryError)) validate
  (fn (:number n)
    (trace:push "V")
    (? (< n 0) (Result:Err (RetryError:Negative n))
      (? (> n 10) (Result:Err (RetryError:TooMany n 10)) (Result:Ok n)))))
(bind (:-> (:number) (:Result :number :ConfigError)) check-count
  (fn (:number n) (map-error (validate n) ConfigError:InvalidRetries)))
`;

Deno.test("concrete owner slots compose and retain values and stage order", async () => {
  const source = `${declarations}
    (bind saved (>=> lookup check-count))
    (bind (:-> ((:Result :number :ConfigError)) (:Result :number :ConfigError)) lifted
      (fn ((:Result :number :ConfigError) r)
        (match r ((Result:Ok n) (check-count n)) ((Result:Err e) (Result:Err e)))))
    (bind ordinary (>>> lookup lifted))
    (func named :args (:string key) :returns (:Result :number :ConfigError)
      :body (>>= (lookup key) check-count))
    (bind results #a((saved "zero") (named "zero")
      (saved "negative") (named "negative") (saved "high") (named "high")
      (saved "missing") (named "missing")))
    (bind main-trace (trace:join ""))
    (bind ordinary-results #a((ordinary "zero") (ordinary "missing")))
    (exports answer) (bind answer (obj :results results :ordinary ordinary-results
      :trace main-trace :all-trace (trace:join "")))`;
  const expected = [
    { tag: "Ok", value: 0 }, { tag: "Err", error: { tag: "InvalidRetries", reason: { tag: "Negative", value: -1 } } },
    { tag: "Err", error: { tag: "InvalidRetries", reason: { tag: "TooMany", value: 12, limit: 10 } } },
    { tag: "Err", error: { tag: "Missing", path: "retries" } },
  ];
  for (const [index, route] of routes.entries()) {
    const js = route(source);
    const module = await import(`data:text/javascript,${encodeURIComponent(js)}#nominal-${index}`);
    assertEquals(module.answer.results, expected.flatMap((value) => [value, value]));
    assertEquals(module.answer.ordinary, [expected[0], expected[3]]);
    assertEquals(module.answer.trace, "LVLVLVLVLVLVLL");
    assertEquals(module.answer.allTrace, "LVLVLVLVLVLVLLLVL");
  }
});

Deno.test("concrete owner slots reject distinct peers and broad evidence", () => {
  for (const route of routes) {
    for (const body of [
      `(bind (:-> (:number) (:Result :number :OtherError)) peer
          (fn (:number n) (Result:Err (OtherError:OtherMissing "x"))))
        (bind input (lookup "zero")) (bind result (>>= input peer))`,
      `(bind (:-> (:number) (:Result :number :OtherError)) peer
          (fn (:number n) (Result:Err (OtherError:OtherMissing "x"))))
        (bind saved (>=> lookup peer))`,
      `(bind (:-> (:number) (:Result :number :any)) broad
          (fn (:number n) (Result:Ok n)))
        (bind saved (>=> lookup broad))`,
      `(bind (:-> (:number) (:Result :number :ConfigError)) step check-count)
        (bind lookup 1) (bind saved (>=> lookup step))`,
    ]) assertThrows(() => route(`${declarations} ${body}`), Error, "parametric type");
  }
});
