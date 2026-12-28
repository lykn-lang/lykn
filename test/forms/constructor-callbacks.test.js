import { assertEquals, assertThrows } from "jsr:@std/assert";
import { lykn } from "lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";
import { buildModules, compile as compileModule } from "../../packages/lang/modules.js";

const declarations = `
  (type (Result T E) :constructors ((Ok :T value) (Err :E error)))
  (type RetryError :constructors ((Negative :number value) (Excessive :number value :number maximum)))
  (type ConfigError :constructors ((Missing :string path) (InvalidRetries :RetryError reason)))
  (type Other :constructors ((Invalid :RetryError reason)))
  (type Flag :constructors (Empty))
  (func (map-error A E F)
    :args ((:Result :A :E) result (:function (:E) :F) convert)
    :returns (:Result :A :F)
    :body (match result
      ((Result:Ok value) (Result:Ok value))
      ((Result:Err problem) (Result:Err (convert problem)))))`;

Deno.test("fielded callbacks preserve cause and zero through generic map-error", async () => {
  for (const compile of [lykn, compileLykn]) {
    for (const stripAssertions of [false, true]) {
      for (const reference of ["ConfigError:InvalidRetries", "wrap"]) {
        for (const [input, expected] of [
          ["(Result:Ok 0)", "0\n"],
          ["(Result:Err cause)", "true\n"],
        ]) {
          const source = `${declarations}
            (bind (:function (:RetryError) :ConfigError) wrap ConfigError:InvalidRetries)
            (bind cause (RetryError:Negative -1))
            (bind (:Result :number :RetryError) input ${input})
            (bind (:Result :number :ConfigError) output (map-error input ${reference}))
            (console:log (match output
              ((Result:Ok value) value)
              ((Result:Err error) (and (= error:reason cause) true)))
              )`;
          const directory = await Deno.makeTempDir({ prefix: "lykn-callback-" });
          try {
            const file = `${directory}/probe.mjs`;
            await Deno.writeTextFile(file, compile(source, { strict: true, stripAssertions }));
            const result = await new Deno.Command(Deno.execPath(), {
              args: ["run", "--no-config", "--cached-only", file],
              stdout: "piped", stderr: "piped",
            }).output();
            if (result.code) throw new Error(new TextDecoder().decode(result.stderr));
            assertEquals(new TextDecoder().decode(result.stdout), expected);
          } finally {
            await Deno.remove(directory, { recursive: true });
          }
        }
      }
    }
  }
});

Deno.test("constructor callbacks reject mismatches and keep singletons as values", () => {
  for (const compile of [lykn, compileLykn]) {
    for (const body of [
      "(bind (:function (:string) :ConfigError) x ConfigError:InvalidRetries)",
      "(bind (:function (:RetryError) :Other) x ConfigError:InvalidRetries)",
      "(bind (:function (:number) :RetryError) x RetryError:Excessive)",
      "(bind (:function () :Flag) x Flag:Empty)",
      '(bind (:function (:RetryError) :ConfigError) x (obj :tag "InvalidRetries"))',
      "(bind (:function (:RetryError) :ConfigError) x ConfigError:Missing)",
      `(bind (:Result :number :RetryError) x (Result:Ok 0))
       (bind (:Result :number :ConfigError) y (map-error x ConfigError:Missing))`,
      "(bind :function ref ConfigError:InvalidRetries) (bind (:function (:RetryError) :ConfigError) x ref)",
      "(bind :any ref ConfigError:InvalidRetries) (bind (:function (:string) :ConfigError) x ref)",
    ]) {
      try {
        compile(declarations + body);
      } catch {
        continue;
      }
      throw new Error(`${compile.name} accepted invalid callback: ${body}`);
    }
  }
});

Deno.test("generic constructor references require a complete explicit application", async () => {
  const source = `(type (Pocket T) :constructors ((Packed :T value) Empty))
    (bind (:function (:number) (:Pocket :number)) make Pocket:Packed)
    (bind alias make)
    (bind (:Pocket :number) value (alias 7))
    (console:log value:value)`;
  for (const compile of [lykn, compileLykn]) {
    assertThrows(() => compile(`(type (Pocket T) :constructors ((Packed :T value) Empty))
      (bind make Pocket:Packed) (make 7)`));
    assertThrows(() => compile(source.replace("(:Pocket :number)) make", "(:Pocket :string)) make")));
    const directory = await Deno.makeTempDir();
    try {
      const file = `${directory}/probe.mjs`;
      await Deno.writeTextFile(file, compile(source));
      const run = await new Deno.Command(Deno.execPath(), {
        args: ["run", "--no-config", "--cached-only", file],
        stdout: "piped", stderr: "piped",
      }).output();
      if (run.code) throw new Error(new TextDecoder().decode(run.stderr));
      assertEquals(new TextDecoder().decode(run.stdout), "7\n");
    } finally {
      await Deno.remove(directory, { recursive: true });
    }
  }
});

Deno.test("singleton arguments do not preserve mutated saved bindings", () => {
  const source = `(type (Container T) :constructors ((Hold :T value :any metadata)))
    (func (keep A) :args (:A value :any ignored) :returns :A :body value)
    (func erase :args (:any input) :returns :any
      :body (Reflect:set input:metadata "n" "changed"))
    (bind (:Container :number) saved (Container:Hold 0 (obj :n 1)))
    (bind (:Container :number) result (keep saved (erase saved)))`;
  for (const compile of [lykn, compileLykn]) assertThrows(() => compile(source));
});

Deno.test("a declared singleton may be supplied to a specialized constructor", async () => {
  const source = `(type Marker :constructors ((Count :number value) Empty))
    (type (Packet A B) :constructors ((Stuff :B value :Marker code)))
    (bind (:function (:number :Marker) (:Packet :string :number)) place Packet:Stuff)
    (bind pkt (place 7 Marker:Empty))
    (console:log pkt:value pkt:code:tag)`;
  for (const compile of [lykn, compileLykn]) {
    const directory = await Deno.makeTempDir();
    try {
      const file = `${directory}/probe.mjs`;
      await Deno.writeTextFile(file, compile(source));
      const run = await new Deno.Command(Deno.execPath(), {
        args: ["run", "--no-config", "--cached-only", file], stdout: "piped", stderr: "piped",
      }).output();
      if (run.code) throw new Error(new TextDecoder().decode(run.stderr));
      assertEquals(new TextDecoder().decode(run.stdout), "7 Empty\n");
    } finally {
      await Deno.remove(directory, { recursive: true });
    }
  }
});

Deno.test("imported constructor callbacks retain installation identity", async () => {
  const provider = `(type Reason :constructors ((Bad :number value)))
    (type Config :constructors ((Invalid :Reason reason)))
    (exports (type Reason) (type Config))`;
  const units = ["a", "b"].map((moduleId) => ({
    moduleId, source: provider, imports: [], options: { moduleId },
  }));
  const products = buildModules({ currentModuleId: "a", units });
  const options = { moduleId: "consumer", modules: { units, products, imports: [
    { specifier: "./a.js", targetModuleId: "a" },
    { specifier: "./b.js", targetModuleId: "b" },
  ] } };
  const source = `(import "./a.js" ((alias Reason Cause) (alias Config Settings)))
    (import "./b.js" ((alias Config OtherSettings)))
    (bind (:function (:Cause) :Settings) wrap Settings:Invalid)
    (bind cause (Cause:Bad 12))
    (bind result (wrap cause))
    (exports result cause)`;
  const output = compileModule(source, options);
  assertThrows(() => compileModule(source.replace("wrap Settings:Invalid", "wrap OtherSettings:Invalid"), options));
  assertThrows(() => compileModule(source, { ...options, modules: { ...options.modules,
    products: products.map((product, index) => index ? product :
      { ...product, javascript: product.javascript + "\n" }),
  } }));
  const directory = await Deno.makeTempDir({ prefix: "lykn-callback-import-" });
  try {
    await Deno.writeTextFile(`${directory}/a.js`, products[0].javascript);
    await Deno.writeTextFile(`${directory}/b.js`, products[1].javascript);
    await Deno.writeTextFile(`${directory}/consumer.js`, output);
    const result = await import(`file://${directory}/consumer.js`);
    assertEquals(result.result.reason === result.cause, true);
  } finally {
    await Deno.remove(directory, { recursive: true });
  }
});
