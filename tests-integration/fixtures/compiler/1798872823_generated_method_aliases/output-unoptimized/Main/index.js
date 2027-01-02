function pick(dictionary) {
  return dictionary.pick;
}
function first(a) {
  return ($boolean) => {
    return a;
  };
}
export function choose(b) {
  if (b) {
    return pickBooleanDictPick(true)(false);
  } else {
    return pickBooleanDictPick(false)(true);
  }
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
  return pickIntDictPick(pickIntDictPick(x)(1 | 0))(pickIntDictPick(2 | 0)(x));
}
export const pickBoolean = { pick: first };
const pickBooleanDictPick = /* @__PURE__ */ pick(pickBoolean);
export const pickInt = { pick: larger };
const pickIntDictPick = /* @__PURE__ */ pick(pickInt);
