import { deepStrictEqual } from "node:assert/strict";
import { receipt } from "./output/Main/index.js";

deepStrictEqual(receipt("Coffee")("Tea"), {
  items: "Coffee\nTea\n",
  text: "Items:\nCoffee\nTea\nPaid\n",
});
