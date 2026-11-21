try {
  throw [{ "value": 8 }];
} catch ([...[...[{"value": captured}]]]) {
  console.log(captured);
}
