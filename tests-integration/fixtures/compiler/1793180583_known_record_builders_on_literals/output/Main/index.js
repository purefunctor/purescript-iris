import "../Control.Semigroupoid/index.js";
import "../Record.Builder/index.js";
export function inserted(value) {
  return {
    x: 1 | 0,
    y: 2 | 0,
    z: value
  };
}
export function reshaped(value) {
  return {
    x: (1 | 0) + value | 0,
    w: 3 | 0,
    z: "new"
  };
}
export function fromScratch(value) {
  return {
    x: value,
    y: 2 | 0
  };
}
export function discarded(f) {
  const x = f(1 | 0);
  return { y: 5 | 0 };
}
export function ordered(f) {
  const y = f(1 | 0);
  return {
    x: f(2 | 0),
    y
  };
}
function $symbol(name) {
  return { reflectSymbol: ($argument) => name };
}
export const composedBackwards = {
  x: 1 | 0,
  y: 40 | 0
};
export const merged = {
  x: 1 | 0,
  y: 20 | 0,
  z: 30 | 0
};
