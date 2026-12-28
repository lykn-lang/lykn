import { buildModules, compile } from "../../packages/lang/modules.js";
import { lykn } from "../../packages/lang/mod.js";

const option = `(type (Option T) :constructors ((Some :T value) None) :implements ((>>= and-then)))
(func (and-then A B)
  :args ((:Option :A) option (:function (:A) (:Option :B)) next)
  :returns (:Option :B)
  :body (match option ((Option:Some value) (next value)) (Option:None Option:None)))
(exports (type Option) and-then)`;
const result = `(type (Result T E) :constructors ((Ok :T value) (Err :E error)) :implements ((>>= and-then)))
(func (and-then A B E)
  :args ((:Result :A :E) result (:function (:A) (:Result :B :E)) next)
  :returns (:Result :B :E)
  :body (match result ((Result:Ok value) (next value)) ((Result:Err problem) (Result:Err problem))))
(exports (type Result) and-then)`;
const writer = `(type (Writer T) :constructors ((Note :T value :string notes)) :implements ((>>= and-then)))
(func (prepend B) :args (:string prefix (:Writer :B) written) :returns (:Writer :B)
  :body (match written ((Writer:Note out suffix) (Writer:Note out (template prefix suffix)))))
(func (and-then A B) :args ((:Writer :A) writer (:function (:A) (:Writer :B)) next)
  :returns (:Writer :B)
  :body (match writer ((Writer:Note value left) (prepend left (next value)))))
(exports (type Writer) and-then)`;
const verdict = `(type (Verdict E T) :constructors ((Ok :T value) (Err :E error)) :implements ((>>= and-then)))
(func (and-then A B E) :args ((:Verdict :E :A) result (:function (:A) (:Verdict :E :B)) next)
  :returns (:Verdict :E :B)
  :body (match result ((Verdict:Ok value) (next value)) ((Verdict:Err problem) (Verdict:Err problem))))
(exports (type Verdict) and-then)`;
const steps = `(import "./option.js" (Option))
(func (wrap T) :args (:T value) :returns (:Option :T) :body (Option:Some value))
(exports wrap)`;
const barrel = `(import "./option.js" ((alias Option Maybe) (alias and-then chain)))
(import "./steps.js" ((alias wrap present)))
(exports Maybe chain present)`;
const edge = (specifier, targetModuleId) => ({ specifier, targetModuleId });
const unit = (moduleId, source, imports = [], profile = "lykn.adt.v1") => ({
  moduleId, source, imports, options: { moduleId, profile },
});
function fixture(roots = ["option", "result", "writer", "verdict", "twin", "steps", "barrel"]) {
  const all = [unit("option", option), unit("result", result), unit("writer", writer),
    unit("verdict", verdict), unit("twin", option), unit("steps", steps, [edge("./option.js", "option")]),
    unit("barrel", barrel, [edge("./option.js", "option"), edge("./steps.js", "steps")])];
  const reached = new Set();
  function visit(id) {
    if (reached.has(id)) return;
    reached.add(id);
    for (const e of all.find((u) => u.moduleId === id).imports) visit(e.targetModuleId);
  }
  roots.forEach(visit);
  const units = all.filter((u) => reached.has(u.moduleId));
  const products = buildModules({ currentModuleId: roots[0], units });
  const imports = roots.map((id) => edge("./" + id + ".js", id));
  return { moduleId: "app", modules: { units, products, imports } };
}
function rejects(action, fragment) {
  try { action(); } catch (error) {
    if (!String(error).includes(fragment)) throw error;
    return;
  }
  throw new Error("expected rejection containing " + fragment);
}
const direct = `(import "@lykn/fp" (>>= >=>))
(import "./option.js" (Option and-then))
(import "./result.js" (Result and-then))
`;

Deno.test("imported concrete owners survive composition through a re-export", () => {
  const fault = `(type Fault :constructors ((Missing :string path)))
    (exports (type Fault))`;
  const units = [
    unit("result", result), unit("fault", fault), unit("twin-fault", fault),
    unit("fault-barrel", `(import "./fault.js" ((alias Fault Problem)))
      (exports Problem)`, [edge("./fault.js", "fault")]),
  ];
  const products = buildModules({ currentModuleId: "fault-barrel", units });
  const options = { moduleId: "app", modules: { units, products, imports: [
    edge("./result.js", "result"), edge("./fault-barrel.js", "fault-barrel"),
    edge("./twin-fault.js", "twin-fault"),
  ] } };
  const source = `(import "@lykn/fp" (>>= >=> >>>))
    (import "./result.js" (Result and-then))
    (import "./fault-barrel.js" ((alias Problem ErrorAlias)))
    (import "./twin-fault.js" ((alias Fault Peer)))
    (bind (:-> (:string) (:Result :number :ErrorAlias)) lookup
      (fn (:string key) (Result:Ok 0)))
    (bind (:-> (:number) (:Result :string :ErrorAlias)) step
      (fn (:number n) (Result:Ok (String n))))
    (bind (:-> (:number) (:Result :string :Peer)) peer
      (fn (:number n) (Result:Ok (String n))))
    (bind saved (>=> lookup step))
    (bind (:-> ((:Result :number :ErrorAlias)) (:Result :number :ErrorAlias)) identity
      (fn ((:Result :number :ErrorAlias) r) r))
    (bind ordinary (>>> lookup identity))
    (bind direct (>>= (lookup "x") step))`;
  const js = compile(source, options);
  if (js.includes("@lykn/fp") || !js.includes("andThen")) throw new Error(js);
  rejects(() => compile(source.replace("(>=> lookup step)", "(>=> lookup peer)"), options),
    "fixed slots");
  rejects(() => compile(source.replace("(>>= (lookup \"x\") step)", "(>>= (lookup \"x\") peer)"), options),
    "conflicting evidence");
});

Deno.test("checked mixed producers retain ordinary generic callable exports", () => {
  const options = fixture();
  const { products } = options.modules;
  for (const [index, name] of ["Option", "Result", "Writer", "Verdict"].entries()) {
    const mod = products[index].typeInterfaces.modules.find((m) => m.moduleId === options.modules.units[index].moduleId);
    const mapping = mod.callables.find((c) => c.name === "and-then");
    if (!mod.exports.some((e) => e.name === name && e.ownerRef) ||
        !mod.exports.some((e) => e.name === "and-then" && e.callableRef) ||
        mapping?.signature.parameters[1]?.kind !== "function" || !products[index].javascript.includes("andThen")) {
      throw new Error("missing checked export for " + name);
    }
  }
  rejects(() => buildModules({ currentModuleId: "option", units: [unit("option",
    option.replace("(next value)", '(foreign value)'))] }), "unsupported operation");
  rejects(() => buildModules({ currentModuleId: "option", units: [unit("option",
    option.replace("(next value)", "Option:None").replace(":returns (:Option :B)", ":returns (:Option :A)"))] }), "implements");
});

Deno.test("imported mapping selection requires both exact owner and callable", () => {
  const options = fixture(["option"]);
  const source = `(import "@lykn/fp" ((alias >>= join)))
    (import "./option.js" (Option and-then))
    (bind (:Option :number) start (Option:Some 3))
    (bind (:function (:number) (:Option :string)) show (fn (:number n) (Option:Some (template "n=" n))))
    (bind (:Option :string) answer (join start show))`;
  const js = compile(source, options);
  if (js.includes("@lykn/fp") || !js.includes("andThen")) throw new Error(js);
  rejects(() => compile(source.replace("(Option and-then)", "(Option)"), options), "requires a proved");
  rejects(() => compile(source.replace("(Option and-then)", "(Option)")
    .replace('(import "@lykn/fp"', '(import "./twin.js" (and-then))\n(import "@lykn/fp"'),
  fixture(["option", "twin"])), "requires a proved");
  rejects(() => compile(source.replace("(join start show)", "(join start start)"), options), "incompatible");
  rejects(() => compile(source.replace(":Option :string) answer", ":Option :number) answer"), options), "conflicting evidence");
  rejects(() => compile(source.replace("(alias >>= join)", "(alias unknown join)"), options), "unique named composition");
  rejects(() => compile(source.replace("(join start show)", "(do (bind op join) (op start show))"), options), "top-level immutable");
});

Deno.test("reexports, aliases, scoped generic stages and fixed slots", () => {
  const options = fixture(["barrel"]);
  const source = `(import "@lykn/fp" (>>= >=>))
    (import "./barrel.js" ((alias Maybe Box) (alias chain attach) present))
    (bind (:function (:number) (:Box :string)) show (fn (:number n) (Box:Some (template n))))
    (bind (:function (:number) (:Box :string)) step (>=> present show))
    (bind (:Box :string) answer (step 5))
    (bind (:Box :string) direct (>>= (present 6) show))`;
  const js = compile(source, options);
  if (js.includes("@lykn/fp") || !js.includes("attach")) throw new Error(js);
  const fixed = `(import "@lykn/fp" (>>=))
    (import "./verdict.js" (Verdict and-then))
    (bind (:Verdict :string :number) start (Verdict:Ok 1))
    (bind (:function (:number) (:Verdict :string :boolean)) next
      (fn (:number n) (Verdict:Ok true)))
    (bind (:Verdict :string :boolean) answer (>>= start next))`;
  const fixedOptions = fixture(["verdict"]);
  compile(fixed, fixedOptions);
  rejects(() => compile(fixed.replaceAll(":string :boolean", ":number :boolean"), fixedOptions), "conflicting evidence");
  rejects(() => compile(fixed.replace("(Verdict:Ok true)", "(Verdict:Err 42)"), fixedOptions), "parametric type");
});

Deno.test("source-backed composition rejects stale, copied and cross-issuer products", () => {
  const options = fixture(["barrel"]);
  const { units, products } = options.modules;
  for (const id of ["option", "steps", "barrel"]) {
    const changed = units.map((u) => u.moduleId === id ? { ...u, source: u.source + "\n" } : u);
    rejects(() => compile("(import \"./barrel.js\" (Maybe))", { ...options,
      modules: { ...options.modules, units: changed } }), "stale or foreign");
  }
  const copy = structuredClone(products);
  copy[0].javascript += "\n";
  rejects(() => compile('(import "./barrel.js" (Maybe))', { ...options, modules: { ...options.modules, products: copy } }), "stale or foreign");
  const a = compile('(import "./barrel.js" (Maybe))', options);
  lykn("(bind unrelated (match 1 (1 2) (_ 3)))");
  if (compile('(import "./barrel.js" (Maybe))', options) !== a) throw new Error("ambient state leaked");
});

Deno.test("generic stages retain forward and contextual inference", () => {
  const wrap = "(func (wrap T) :args (:T value) :returns (:Option :T) :body (Option:Some value))";
  const describe = '(func (describe T) :args (:T value) :returns (:Option :string) :body (Option:Some "constant"))';
  const body = `(bind (:function (:number) (:Option :string)) joint (>=> wrap describe))
    (bind (:function (:number) (:Option :number)) combined (>=> wrap wrap))
    (bind (:Option :number) start (wrap 7))
    (bind (:Option :number) nested (>>= (>>= start wrap) wrap))`;
  const local = '(import "@lykn/fp" (>>= >=>))\n' + option.replace("(exports (type Option) and-then)", "") +
    "\n" + wrap + "\n" + describe + "\n" + body;
  compile(local, { strict: true });
  const units = [unit("option", option), unit("steps", steps, [edge("./option.js", "option")]),
    unit("erase", `(import "./option.js" (Option)) ${describe} (exports describe)`, [edge("./option.js", "option")])];
  const products = buildModules({ currentModuleId: "steps", units });
  const imported = `(import "@lykn/fp" (>>= >=>))
    (import "./option.js" (Option and-then))
    (import "./steps.js" (wrap))
    (import "./erase.js" (describe))\n` + body;
  const js = compile(imported, { moduleId: "app", modules: { units, products,
    imports: [edge("./option.js", "option"), edge("./steps.js", "steps"), edge("./erase.js", "erase")] } });
  if (js.includes("@lykn/fp") || !js.includes("describe")) throw new Error(js);
});

Deno.test("unannotated saved composition infers an imported generic first stage", () => {
  const options = fixture(["barrel"]);
  const source = `(import "@lykn/fp" ((alias >=> chain)))
    (import "./barrel.js" ((alias Maybe Box) (alias chain attach) (alias present pack)))
    (bind (:function (:number) (:Box :string)) show (fn (:number n) (Box:Some (template "n=" n))))
    (bind composed (chain pack show))
    (bind (:Box :string) other (composed 6))`;
  const js = compile(source, options);
  if (js.includes("@lykn/fp") || !js.includes("present")) throw new Error(js);
});

Deno.test("unannotated forward composition infers a generic first stage", () => {
  const options = fixture(["barrel"]);
  const source = `(import "@lykn/fp" (>>>))
    (import "./barrel.js" ((alias Maybe Box) (alias chain attach) (alias present pack)))
    (bind (:function ((:Box :number)) :number) unpack
      (fn ((:Box :number) item) (match item ((Box:Some value) value) (Box:None 0))))
    (bind composed (>>> pack unpack))
    (bind :number answer (composed 6))`;
  compile(source, options);
});

Deno.test("canonical aliases agree while unmapped and foreign owners cannot select a bind", () => {
  const units = [unit("option", option, [], "lykn.adt.v2"),
    unit("barrel", '(import "./option.js" ((alias Option Maybe) (alias and-then chain))) (exports Maybe chain)',
      [edge("./option.js", "option")])];
  units[0].options.owner = "Option";
  const products = buildModules({ currentModuleId: "barrel", units });
  const options = { moduleId: "app", modules: { units, products,
    imports: [edge("./option.js", "option"), edge("./barrel.js", "barrel")] } };
  const source = `(import "@lykn/fp" (>>=))
    (import "./option.js" ((alias Option Direct) (alias and-then direct-bind)))
    (import "./barrel.js" ((alias Maybe Box) (alias chain attach)))
    (bind (:Box :number) start (Direct:Some 3))
    (bind (:function (:number) (:Box :string)) show (fn (:number n) (Box:Some (template "n=" n))))
    (bind (:Box :string) answer (>>= start show))`;
  compile(source, options);
  const unmapped = option.replace(" :implements ((>>= and-then))", "");
  const plainUnits = [unit("option", unmapped)];
  const plain = { moduleId: "app", modules: { units: plainUnits,
    products: buildModules({ currentModuleId: "option", units: plainUnits }),
    imports: [edge("./option.js", "option")] } };
  const direct = `(import "@lykn/fp" (>>=))
    (import "./option.js" (Option and-then))
    (bind (:Option :number) start (Option:Some 3))
    (bind (:function (:number) (:Option :string)) show (fn (:number n) (Option:Some (template "n=" n))))
    (bind (:Option :string) answer (>>= start show))`;
  rejects(() => compile(direct, plain), "requires a proved");
});

Deno.test("runtime imported stages preserve order, skipped branches, errors and writer notes", async () => {
  const options = fixture(["option", "writer", "result"]);
  const source = `(import "@lykn/fp" (>>= >=>))
    (import "./option.js" (Option and-then))
    (import "./writer.js" (Writer))
    (import "./writer.js" ((alias and-then writer-bind)))
    (import "./result.js" (Result))
    (import "./result.js" ((alias and-then result-bind)))
    (bind trace #a())
    (bind (:function (:number) (:Option :number)) first
      (fn (:number n) (do (trace:push "f") (? (< n 0) Option:None (Option:Some n)))))
    (bind (:function (:number) (:Option :string)) next
      (fn (:number n) (do (trace:push "g") (Option:Some (template n)))))
    (bind (:function (:number) (:Option :string)) step
      (>=> (do (trace:push "A") first) (do (trace:push "B") next)))
    (bind (:Option :string) skipped (step -1))
    (bind (:Option :string) success (step 4))
    (bind (:Writer :number) written (Writer:Note 4 "left"))
    (bind (:function (:number) (:Writer :string)) write
      (fn (:number n) (Writer:Note (template n) "right")))
    (bind (:Writer :string) notes (writer-bind written write))
    (bind (:Result :number :string) failed (Result:Err "bad"))
    (bind (:function (:number) (:Result :boolean :string)) convert
      (fn (:number n) (Result:Ok (= n 0))))
    (bind (:Result :boolean :string) error (result-bind failed convert))
    (bind events (trace:join ""))
    (exports skipped success notes error events)`;
  const path = await Deno.makeTempDir();
  const directory = new URL("file://" + path + "/");
  try {
    for (const product of options.modules.products) {
      await Deno.writeTextFile(new URL(product.moduleId + ".js", directory), product.javascript);
    }
    await Deno.writeTextFile(new URL("app.js", directory), compile(source, options));
    const app = await import(new URL("app.js", directory).href);
    if (app.events !== "ABffg" || app.skipped.tag !== "None" || app.success.value !== "4" ||
        app.notes.value !== "4" || app.notes.notes !== "leftright" || app.error.error !== "bad") {
      throw new Error(JSON.stringify(app));
    }
  } finally {
    await Deno.remove(path, { recursive: true });
  }
});
