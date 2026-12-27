import { assertEquals } from "https://deno.land/std/assert/mod.ts";
import { lykn } from "lang/mod.js";
import { compileLykn } from "browser/compiler.js";

Deno.test("a top-level operator alias retains its identity in a checked generic body", async () => {
  const source = `
(import "@lykn/fp" (>>=))
(bind selected >>=)
(type (Box T) :constructors ((Full :T value) Empty) :implements ((>>= join-box)))
(func (join-box A B)
  :args ((:Box :A) box (:function (:A) (:Box :B)) next)
  :returns (:Box :B)
  :body (match box ((Box:Full value) (next value)) (Box:Empty Box:Empty)))
(func (through A B)
  :args ((:Box :A) box (:function (:A) (:Box :B)) next)
  :returns (:Box :B)
  :body (selected box next))
(bind (:function (:number) (:Box :string)) show
  (fn (:number n) (Box:Full (String n))))
(bind (:Box :number) input (Box:Full 5))
(bind (:Box :string) output (through input show))
(exports answer)
(bind answer (match output ((Box:Full text) text) (Box:Empty "empty")))
`;
  for (const compile of [lykn, compileLykn]) {
    const module = await import(`data:text/javascript,${encodeURIComponent(compile(source))}`);
    assertEquals(module.answer, "5");
  }
});
