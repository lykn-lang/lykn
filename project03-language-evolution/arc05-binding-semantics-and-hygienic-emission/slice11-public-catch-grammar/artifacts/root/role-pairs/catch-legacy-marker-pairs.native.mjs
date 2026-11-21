try {
  throw { "rest": 11, "default": 12, "alias": 13 };
} catch ({ rest: r, default: d, alias: a }) {
  console.log(r, d, a);
}
