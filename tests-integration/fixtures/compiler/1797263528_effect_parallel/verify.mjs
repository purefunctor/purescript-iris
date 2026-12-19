import { deepStrictEqual } from "node:assert/strict";
import * as Main from "./output/Main/index.js";

const collect = entry => {
  const reports = [];
  entry(message => () => reports.push(message))();
  return reports;
};

deepStrictEqual(collect(Main.resumeSerial), ["waiting", "resume", "ready", "use", "Succeeded"]);
deepStrictEqual(collect(Main.resumeConcurrent), ["waiting", "ready", "resume", "use", "Succeeded"]);

deepStrictEqual(collect(Main.failureCancelsLeft), ["waiting", "cancel", "Failed"]);
deepStrictEqual(collect(Main.failureCancelsRight), ["waiting", "cancel", "Failed"]);
deepStrictEqual(collect(Main.defectCancelsLeft), ["waiting", "cancel", "broken"]);
deepStrictEqual(collect(Main.defectCancelsRight), ["waiting", "cancel", "broken"]);

deepStrictEqual(collect(Main.failingCanceler), ["waiting", "cleanup"]);

deepStrictEqual(collect(Main.asyncLeftFailure), ["waiting", "fail left", "cancel", "Failed"]);

const killed = collect(Main.killPendingBranches);
deepStrictEqual(killed.slice(0, 3), ["waiting", "waiting", "kill"]);
deepStrictEqual(
  [killed.slice(3, 5).sort(), killed.slice(5)],
  [["cancel first", "cancel second"], ["Cancelled"]],
);
