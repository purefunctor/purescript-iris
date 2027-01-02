import { deepStrictEqual, strictEqual, throws } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

strictEqual(Main.literalHasX, true);
strictEqual(Main.literalHasZ, false);
strictEqual(Main.hasX({ x: 1, y: 2 }), true);
strictEqual(Main.hasX(Object.create({ x: 1 })), false);
deepStrictEqual(Main.literalDeleteY(1), { x: 1 });

const point = { x: 1, y: 2 };
deepStrictEqual(Main.deleteY(point), { x: 1 });
deepStrictEqual(point, { x: 1, y: 2 });

for (const query of [Main.testX, Main.removeX]) {
  throws(() => query({ get x() { throw new Error("read x"); }, y: 2 }), /read x/);
}
