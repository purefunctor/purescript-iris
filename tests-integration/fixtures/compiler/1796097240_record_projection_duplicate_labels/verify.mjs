import { strictEqual, throws } from "node:assert/strict";
import { earlierCrash, lastWins } from "./output/Main/index.js";

strictEqual(lastWins, 2);
throws(() => earlierCrash(undefined), /earlier duplicate/);
