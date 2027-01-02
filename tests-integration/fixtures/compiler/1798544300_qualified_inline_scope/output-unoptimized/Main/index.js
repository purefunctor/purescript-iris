import * as Counter_Local from "../Counter.Local/index.js";
export function step(n) {
  return Counter_Local.increment(Counter_Local.double(n));
}
