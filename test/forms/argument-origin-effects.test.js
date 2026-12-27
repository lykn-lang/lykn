import { assertEquals, assertThrows } from "jsr:@std/assert";
import { lykn } from "lang/mod.js";
import { compileLykn } from "../../packages/browser/compiler.js";

const prefix = `
  (type (Parcel T) :constructors ((Wrap :T item)))
  (func (identity T) :args (:T value) :returns :T :body value)
  (func (apply A B) :args (:A value (:function (:A) :B) callback) :returns :B :body (callback value))
  (bind (:Parcel :number) packet (Parcel:Wrap 8))`;

// Keep the mutable producer control so a direct-write diagnostic cannot hide
// a failure to track the earlier argument across the later effect.
function writableParcel(compiler) {
  return (source) => compiler(`(type Control :constructors (Ready))\n${source}`, {
    adtProducerProfile: "frozen-outer-v2",
    adtProducerOwner: "Control",
  });
}

Deno.test("ordinary Parcel rejects the later write at its source", () => {
  for (const compile of [lykn, compileLykn]) {
    assertThrows(() => compile(`${prefix}
      (bind (:Parcel :number) stale
        (apply packet (do (set! packet:item 0) (fn ((:Parcel :number) current) current))))`),
      Error, "forbids direct writes");
  }
});

Deno.test("later argument effects invalidate earlier values through expression wrappers", () => {
  const callback = `(fn ((:Parcel :number) current) current)`;
  for (const compile of [lykn, compileLykn].map(writableParcel)) {
    for (const earlier of [
      "packet", "(do packet)", "(if true packet packet)",
      "(cond (true packet) (:else packet))", "(identity packet)",
    ]) {
      for (const later of [
        `(do (set! packet:item "changed") ${callback})`,
        `(do (do (set! packet:item "changed")) ${callback})`,
      ]) {
        assertThrows(() => compile(`${prefix}
          (bind (:Parcel :number) stale (apply ${earlier} ${later}))`), Error, "crosses a mutable operation");
      }
    }
    assertThrows(() => compile(`${prefix}
      (bind (:Parcel (:Parcel :number)) stale
        (apply (Parcel:Wrap packet)
          (do (set! packet:item "changed")
            (fn ((:Parcel (:Parcel :number)) current) current))))`), Error, "crosses a mutable operation");
  }
});

Deno.test("pure callback creation and primitive snapshots preserve earlier values", () => {
  for (const compile of [lykn, compileLykn].map(writableParcel)) {
    const pure = `${prefix}
      (bind (:Parcel :number) result
        (apply (Parcel:Wrap 9) (fn ((:Parcel :number) current) (do (set! current:item 10) (Parcel:Wrap 10)))))
      (bind :number n (match result ((Parcel:Wrap value) value)))
      n`;
    const fresh = pure.replace(
      '(fn ((:Parcel :number) current) (do (set! current:item 10) (Parcel:Wrap 10)))',
      '(do (set! packet:item "changed") (fn ((:Parcel :number) current) current))',
    );
    const scalar = `${prefix}
      (bind :number n
        (apply (do 7) (do (set! packet:item "changed") (fn (:number current) current))))
      n`;
    assertEquals((0, eval)(compile(pure)), 10);
    assertThrows(() => compile(fresh), Error, "crosses a mutable operation");
    assertEquals((0, eval)(compile(scalar)), 7);
  }
});
