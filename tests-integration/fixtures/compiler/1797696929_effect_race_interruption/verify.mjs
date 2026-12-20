import { deepStrictEqual } from "node:assert/strict";
import { beforeResume, duringStartup } from "./output/Main/index.js";

const events = [];
const report = event => () => events.push(event);
const record = error => events.push(error.message);
process.on("uncaughtException", record);
duringStartup(report)();
await new Promise(resolve => setTimeout(resolve, 0));
process.off("uncaughtException", record);
deepStrictEqual(events, ["cleanup", "cancelled", "startup"]);

events.length = 0;
beforeResume(report)();
deepStrictEqual(events, ["winner"]);
