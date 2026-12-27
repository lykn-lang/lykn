import { lykn } from "lang/mod.js";
import { compileLykn as browserCompileLykn } from "browser/compiler.js";

const MESSAGE = ":returns expects a type keyword, got a list";

function assertRejected(compile, source, message = MESSAGE) {
  try {
    compile(source);
  } catch (error) {
    if (error instanceof Error && error.message.endsWith(message)) return;
    throw error;
  }
  throw new Error(`expected rejection: ${source}`);
}

Deno.test("list-shaped return annotations fail across Public compiler routes", () => {
  const invalid = [
    "(func bad :args () :returns (:number) :body 42)",
    "(func bad :args () :returns () :body 42)",
    "(func outer :args () :body (func bad :args () :returns (:Reading :number) :body 17) 42)",
    "(export (async (func bad :args () :returns (:Reading :number) :body 17)))",
    `(func bad
      (:args (:number value) :returns :number :body value)
      (:args (:string value) :returns (:string) :body value))`,
    "(genfunc bad :args () :returns (:number) :yields :number :body (yield 42))",
  ];

  for (const source of invalid) {
    for (const compile of [lykn, browserCompileLykn]) {
      assertRejected(compile, source);
    }
  }
});

Deno.test("a declaration needs a name even when nested or exported", () => {
  const invalid = [
    "(func outer :args () :body (func (f A) :args () :body 1) 42)",
    "(export (genfunc (values A) :args () :yields :number :body (yield 1)))",
  ];
  for (const compile of [lykn, browserCompileLykn]) {
    assertRejected(compile, "(func (f A) :args () :returns :number :body 1)", "unobservable callable binder 'A'");
    for (const source of invalid) {
      assertRejected(compile, source, "first argument must be a function name");
    }
  }
});

Deno.test("keyword, named, omitted, anonymous, and explicit kernel functions remain valid", async () => {
  const source = `
    (type Maybe :constructors ((Some :number value) None))
    (func keyword :args () :returns :number :body 42)
    (func named :args () :returns :Maybe :body Maybe:None)
    (func omitted :args () :body 42)
    (bind anonymous (fn (:number value) (+ value 1)))
    (kernel:function raw () (return 42))
    (console:log (JSON:stringify
      (array (js:typeof (keyword)) (js:typeof (named)) (omitted) (anonymous 4) (raw))))
  `;

  for (const compile of [lykn, browserCompileLykn]) {
    const directory = await Deno.makeTempDir({ prefix: "lykn-return-shapes-" });
    try {
      const outputPath = `${directory}/probe.js`;
      await Deno.writeTextFile(outputPath, compile(source));
      const result = await new Deno.Command(Deno.execPath(), {
        args: [
          "run",
          "--no-config",
          "--cached-only",
          "--no-prompt",
          outputPath,
        ],
        cwd: directory,
        stdout: "piped",
        stderr: "piped",
      }).output();
      const stderr = new TextDecoder().decode(result.stderr);
      if (result.code !== 0 || stderr !== "") {
        throw new Error(`compiled output failed (${result.code}): ${stderr}`);
      }
      const stdout = new TextDecoder().decode(result.stdout);
      if (stdout !== '["number","object",42,5,42]\n') {
        throw new Error(`unexpected compiled output: ${stdout}`);
      }
    } finally {
      await Deno.remove(directory, { recursive: true });
    }
  }
});
