function attempt() {
  try {
    throw [{}];
  } catch ([...[{"value": captured = Reflect.apply = 7}]]) {
    return captured;
  }
}
