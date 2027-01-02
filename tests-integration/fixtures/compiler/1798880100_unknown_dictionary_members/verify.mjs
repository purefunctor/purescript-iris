import { strictEqual } from "node:assert/strict";
import * as Data_Bounded from "./output/Data.Bounded/index.js";
import * as Data_Eq from "./output/Data.Eq/index.js";
import * as Data_Monoid from "./output/Data.Monoid/index.js";
import * as Data_Ord from "./output/Data.Ord/index.js";
import * as Data_Show from "./output/Data.Show/index.js";
import * as Main from "./output/Main/index.js";

strictEqual(Main.showBoth(Data_Show.showInt)(1)(-2), "1-2");
strictEqual(Main.same(Data_Eq.eqInt)(3)(3), true);
strictEqual(Main.same(Data_Eq.eqInt)(3)(4), false);
strictEqual(Main.highest(Data_Bounded.boundedInt), 2147483647);
strictEqual(Main.ordered(Data_Ord.ordInt)(1)(2), "LT");
strictEqual(Main.smaller(Data_Ord.ordInt)(2)(1), false);
strictEqual(Main.combine(Data_Monoid.monoidString)("a"), "a");
