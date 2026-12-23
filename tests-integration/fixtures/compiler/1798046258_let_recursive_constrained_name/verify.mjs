import { strictEqual } from "node:assert/strict";
import { rendered, renderedByFirstUse } from "./output/Main/index.js";

strictEqual(rendered, "int");
strictEqual(renderedByFirstUse, "int");
