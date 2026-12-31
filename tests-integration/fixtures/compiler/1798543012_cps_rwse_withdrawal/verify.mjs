import { deepStrictEqual } from "node:assert/strict";
import { run } from "./output/Main/index.js";

const withdraw = run(20)(75);
deepStrictEqual(withdraw(55), { balance: 20, status: "ok", log: "approved;debited" });
deepStrictEqual(withdraw(56), { balance: 75, status: "below reserve", log: "" });
deepStrictEqual(run(0)(75)(56), { balance: 19, status: "ok", log: "approved;debited" });
