import { deepStrictEqual } from "node:assert/strict";

const { runLowered, runGeneric } = await import("./output/Main/index.js");
const { recorded, completed } = await import("./output/Main/foreign.js");

const observe = async (run) => {
  recorded.length = 0;
  completed.length = 0;
  const exits = [];
  run(exit => () => exits.push(exit))();
  deepStrictEqual(recorded, [4, 9]);
  deepStrictEqual(completed, []);
  deepStrictEqual(exits, []);
  await Promise.resolve();
  return {
    recorded: [...recorded],
    completed: [...completed],
    exits,
  };
};

const expected = {
  recorded: [4, 9, 35],
  completed: [70],
  exits: [{ tag: "Succeeded", _1: undefined }],
};

deepStrictEqual(await observe(runLowered), expected);
deepStrictEqual(await observe(runGeneric), expected);
