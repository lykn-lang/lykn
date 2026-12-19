macroEnv.set("greet", (name) => macroEnv.get("helper")(name));
