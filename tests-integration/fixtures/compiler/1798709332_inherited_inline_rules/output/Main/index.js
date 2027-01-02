import "../Control.Apply/index.js";
import "../Data.Function/index.js";
import "../Data.Ring/index.js";
import "../Inherited/index.js";
export function distance(project) {
  return (x) => (y) => project(x) - project(y) | 0;
}
export function select(f) {
  return (g) => {
    return (x) => f(x)(g(x));
  };
}
export const inherited = 12 | 0;
