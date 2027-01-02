import { rejects } from "node:assert/strict";

await rejects(import("./output/Main/index.js"), { message: "second" });
