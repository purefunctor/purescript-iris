import assert from "node:assert/strict";
import * as Main from "./output/Main/index.js";

const given = { describe: () => "given" };
assert.equal(Main.render(given)(0), "given");
