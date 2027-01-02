import { strictEqual } from "node:assert/strict";
import { Action, Call, Empty, Pair, apply, invoke, pick, run, runAction, share } from "./output/Main/index.js";

const pair = Pair(3)(7);
strictEqual(pick(false)(pair), 7);
strictEqual(pick(true)(pair), 3);
strictEqual(pick(true)(Empty), 0);

strictEqual(apply(false)(Pair(n => n + 1)(n => n * 3)), 6);
strictEqual(invoke(Call(x => y => x - y)(11)(4)), 7);

const effect = () => 5;
strictEqual(run(2)(true)(Pair(effect)(() => 7))(), 5);
strictEqual(runAction(Action(effect)(3)), 8);

const captured = share(false)(pair);
pair._2 = 9;
strictEqual(captured(1), 15);
