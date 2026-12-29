import { strictEqual, throws } from "node:assert/strict";
import { earlierCrash, lastWins, updated, updatedCrash, updatedLiteral } from "./output/Main/index.js";

strictEqual(lastWins, 2);
strictEqual(updated(9), 9);
strictEqual(updatedLiteral, 3);
throws(() => earlierCrash(undefined), /earlier duplicate/);
throws(() => updatedCrash(undefined), /overwritten/);
