macroEnv.set("helper", (name) =>
  array(sym("console.log"), array(sym("template"), { type: "string", value: "Other, " }, name)));
