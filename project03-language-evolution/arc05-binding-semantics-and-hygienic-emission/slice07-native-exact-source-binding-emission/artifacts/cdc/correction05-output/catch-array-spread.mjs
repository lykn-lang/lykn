globalThis["someName"] = 100;
try {
  throw [{ "someName": 8 }];
} catch ([...[{ "someName": someName }]]) {
  console.log(someName, someName);
}
