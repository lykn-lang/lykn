globalThis["someName"] = 100;
try {
  throw [{ "someName": 8 }];
} catch ([...[{"someName": someName__lyknName0}]]) {
  console.log(someName, someName__lyknName0);
}
