import * as Data_Show from "../Data.Show/index.js";
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function equation($pair) {
  if ($pair.tag === "Pair") {
    const { _1: items, _2: count } = $pair;
    let $result;
    $case: {
      const empty = items;
      $result = /* @__PURE__ */ showArrayIntDictShow([...empty, count]);
      break $case;
    }
    let $result$1;
    $case$1: {
      if (Array.isArray(items) && items.length === 0) {
        $result$1 = "empty";
        break $case$1;
      }
      $result$1 = "full";
      break $case$1;
    }
    return $result + $result$1;
  } else {
    throw new Error("Pattern match failure");
  }
}
const showArrayIntDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showInt);
const showArrayIntDictShow = /* @__PURE__ */ Data_Show.show(showArrayIntDict);
export const pair = {
  tag: "Pair",
  _1: [],
  _2: 1 | 0
};
export const branch = (() => {
  if (pair.tag === "Pair") {
    const { _1: items, _2: count } = pair;
    let $result;
    const empty = items;
    $result = /* @__PURE__ */ showArrayIntDictShow([...empty, count]);
    let $result$1;
    $case: {
      if (Array.isArray(items) && items.length === 0) {
        $result$1 = "empty";
        break $case;
      }
      $result$1 = "full";
      break $case;
    }
    return $result + $result$1;
  }
  throw new Error("Pattern match failure");
})();
export const letName = /* @__PURE__ */ (() => {
  const items = [];
  let $result;
  const empty = items;
  $result = /* @__PURE__ */ showArrayIntDictShow([...empty, 1 | 0]);
  let $result$1;
  $case: {
    if (Array.isArray(items) && items.length === 0) {
      $result$1 = "empty";
      break $case;
    }
    $result$1 = "full";
    break $case;
  }
  return $result + $result$1;
})();
export const results = [
  branch,
  equation({
    tag: "Pair",
    _1: [],
    _2: 1 | 0
  }),
  letName
];
