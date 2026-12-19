let count = 0;
macroEnv.set("next", () => ({ type: "number", value: ++count }));
