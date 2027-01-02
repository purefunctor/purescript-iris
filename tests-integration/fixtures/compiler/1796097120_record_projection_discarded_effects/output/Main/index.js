import * as $runtime from "../runtime.js";
import "../Partial.Unsafe/index.js";
import { _crashWith as Partial__crashWith } from "../Partial/foreign.js";
export function crashing(x) {
  return {
    kept: x,
    crash: Partial__crashWith("discarded field")
  }.kept;
}
export function computed(x) {
  return {
    kept: x,
    total: countdown(3 | 0)
  }.kept;
}
export function recursive(x) {
  return {
    kept: x,
    step: countdown
  }.kept;
}
export function select(source) {
  return {
    run: source.run,
    other: source.other
  }.run;
}
export function invoke(source) {
  return {
    run: source.run,
    other: source.other
  }.run(4 | 0);
}
export function countdown(n) {
  let $argument0 = n;
  while (true) {
    const $currentArgument0 = $argument0;
    if ($currentArgument0 <= (0 | 0)) {
      return 0 | 0;
    } else {
      $argument0 = $currentArgument0 - (1 | 0) | 0;
      continue;
    }
  }
}
export function strictCycle($boolean) {
  let $lazy_value;
  $lazy_value = $runtime.binding("value", () => {
    return {
      first: $lazy_value(),
      second: 1 | 0
    }.second;
  });
  const value = $lazy_value();
  return value;
}
