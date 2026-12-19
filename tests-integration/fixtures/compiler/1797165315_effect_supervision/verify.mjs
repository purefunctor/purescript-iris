import { deepStrictEqual } from "node:assert/strict";
import {
  forkDuringCleanup,
  killDetached,
  nestedSupervision,
  scopedCancelled,
  scopedDied,
  scopedFailed,
  scopedSucceeded,
} from "./output/Main/index.js";

const collect = entry => {
  const reports = [];
  entry(message => () => reports.push(message))();
  return reports;
};

deepStrictEqual(collect(nestedSupervision), ["inner", "between", "outer", "Succeeded"]);

deepStrictEqual(collect(killDetached), ["killing detached", "body", "Succeeded"]);

deepStrictEqual(collect(forkDuringCleanup), ["Succeeded"]);

const releases = ['registered ["child","grandchild"]', "releasing child", "releasing grandchild"];
deepStrictEqual(collect(scopedSucceeded), ["body", ...releases, "Succeeded"]);
deepStrictEqual(collect(scopedFailed), [...releases, "Failed"]);
deepStrictEqual(collect(scopedDied), [...releases, "Died"]);
deepStrictEqual(collect(scopedCancelled), ["body", ...releases, "Cancelled", "Succeeded"]);
