import { resolve } from "node:path";
import { Worker } from "node:worker_threads";

const worker = new Worker(resolve(process.argv[2]), {
  argv: ["--unoptimized"],
  resourceLimits: { stackSizeMb: 256 },
});

worker.on("exit", code => {
  process.exitCode = code;
});
