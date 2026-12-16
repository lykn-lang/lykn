const lyknIntrinsicTypeError0 = TypeError;
function rethrow(error) {
  const result__gensym0 = throw error;
  ;
  if (typeof result__gensym0 !== "object" || result__gensym0 === null) {
    throw new lyknIntrinsicTypeError0("rethrow: return value expected object, got " + typeof result__gensym0);
  }
  return result__gensym0;
}
rethrow(new Error("Expected runtime exception, not a generated syntax error"));
