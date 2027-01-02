function pick(dictionary) {
  return dictionary.pick;
}
function first(a) {
  return ($boolean) => {
    return a;
  };
}
export function choose(b) {
  return b;
}
function larger(a) {
  return (b) => {
    if (a > b) {
      return a;
    } else {
      return b;
    }
  };
}
export function twice(x) {
  return pickIntDictPick(x > (1 | 0) ? x : 1 | 0)((2 | 0) > x ? 2 | 0 : x);
}
const pickBooleanDictPick = first;
const pickIntDictPick = larger;
export const pickBoolean = { pick: first };
export const pickInt = { pick: larger };
