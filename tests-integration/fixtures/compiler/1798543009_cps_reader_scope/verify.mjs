import { deepStrictEqual } from "node:assert/strict";
import { links } from "./output/Main/index.js";

deepStrictEqual(links("/team"), { invoice: "/team/billing/invoice", home: "/team/home" });
deepStrictEqual(links(""), { invoice: "/billing/invoice", home: "/home" });
