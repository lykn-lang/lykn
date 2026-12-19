macroEnv.set("pick-local", () => macroEnv.get("private")());
macroEnv.set("pick-imported", () => macroEnv.get("imported-local")());
