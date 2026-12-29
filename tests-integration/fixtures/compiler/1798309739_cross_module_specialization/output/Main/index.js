import * as $runtime from "../runtime.js";
import "../Data.Boolean/index.js";
import "../Data.Eq/index.js";
import "../Data.Maybe/index.js";
import * as Data_Ord from "../Data.Ord/index.js";
import * as Library from "../Library/index.js";
import { observe as Library_observe } from "../Library/foreign.js";
export const Empty = "Empty";
export const Item = ($value0) => ({
  tag: "Item",
  _1: $value0
});
export function partial(n) {
  const a = Library_observe(n);
  return [a, a];
}
export function discarded(b) {
  if (b) {
    const a = Library_observe(-1 | 0);
    return 42 | 0;
  } else {
    return 7 | 0;
  }
}
export function shared(n) {
  return Library.twice({ value: n });
}
export function captured(n) {
  return Library.keep({ value: n });
}
export function same(x) {
  return (y) => {
    let $result;
    const $scrutinee = x.middle;
    const $scrutinee$1 = y.middle;
    $case: {
      if ($scrutinee === "Nothing" && $scrutinee$1 === "Nothing") {
        $result = true;
        break $case;
      }
      if ($scrutinee.tag === "Just" && $scrutinee$1.tag === "Just") {
        const { _1: left0 } = $scrutinee;
        const { _1: right0 } = $scrutinee$1;
        if (left0 === "Empty" && right0 === "Empty") {
          $result = true;
          break $case;
        }
        if (left0.tag === "Item" && right0.tag === "Item") {
          $result = left0._1 === right0._1;
          break $case;
        }
        $result = false;
        break $case;
      }
      $result = false;
      break $case;
    }
    const tail = $result;
    const tail$1 = x.last === y.last && tail;
    return x.first === y.first && tail$1;
  };
}
export function four(f) {
  return (i) => {
    return f(f(f(f(i))));
  };
}
export function large(n) {
  const sixteen = four(four((i) => Library_observe(i) + (1 | 0) | 0));
  const run = four(four(four(sixteen)));
  const a = Library_observe(n);
  return [
    run(a),
    run(a + (1 | 0) | 0),
    run(a + (2 | 0) | 0),
    run(a + (3 | 0) | 0)
  ];
}
export function membership(key) {
  return (tree) => {
    return [
      /* @__PURE__ */ $specialized_Library_member_0(key)(tree),
      /* @__PURE__ */ $specialized_Library_member_0(1)(tree),
      /* @__PURE__ */ $specialized_Library_member_0(2)(tree),
      /* @__PURE__ */ $specialized_Library_member_0(3)(tree),
      /* @__PURE__ */ $specialized_Library_member_0(4)(tree),
      /* @__PURE__ */ $specialized_Library_member_0(5)(tree),
      /* @__PURE__ */ $specialized_Library_member_0(6)(tree),
      /* @__PURE__ */ $specialized_Library_member_0(7)(tree),
      /* @__PURE__ */ $specialized_Library_member_0(8)(tree),
      /* @__PURE__ */ $specialized_Library_member_0(9)(tree)
    ];
  };
}
const $specialized_Library_member_0 = /* @__PURE__ */ (() => {
  const ordering = Data_Ord.ordNumber;
  return (key) => {
    const go = ($tree) => {
      let $argument0 = $tree;
      while (true) {
        const $currentArgument0 = $argument0;
        if ($currentArgument0 === "Leaf") {
          return false;
        }
        if ($currentArgument0.tag === "Node") {
          const { _1: value } = $currentArgument0;
          if (key < value) {
            $argument0 = $currentArgument0._2;
            continue;
          } else {
            if (key === value) {
              return true;
            } else {
              $argument0 = $currentArgument0._3;
              continue;
            }
          }
        }
        throw $runtime.patternFailure();
      }
    };
    return go;
  };
})();
export const eqMiddle = /* @__PURE__ */ (() => {
  return { eq: (left) => {
    return (right) => {
      if (left === "Empty" && right === "Empty") {
        return true;
      }
      if (left.tag === "Item" && right.tag === "Item") {
        return left._1 === right._1;
      }
      return false;
    };
  } };
})();
