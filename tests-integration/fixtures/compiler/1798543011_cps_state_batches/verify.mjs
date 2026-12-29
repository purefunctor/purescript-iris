import { deepStrictEqual } from "node:assert/strict";
import { pack } from "./output/Main/index.js";

const byThree = pack(3);
deepStrictEqual(byThree(2), { boxes: 0, remaining: 2 });
deepStrictEqual(byThree(3), { boxes: 1, remaining: 0 });
deepStrictEqual(byThree(300002), { boxes: 100000, remaining: 2 });
deepStrictEqual(pack(0)(7), { boxes: 0, remaining: 7 });
deepStrictEqual(pack(-1)(7), { boxes: 0, remaining: 7 });
