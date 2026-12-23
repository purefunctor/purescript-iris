export const Zero = "Zero";
export const Succ = ($value0) => ({
  tag: "Succ",
  _1: $value0
});
export function even(dictionary) {
  return dictionary.even;
}
function $tail_equationEven_lambdaOdd($state, $argument0) {
  while (true) {
    switch ($state) {
      // equationEven
      case 0: {
        const $currentArgument0 = $argument0;
        if ($currentArgument0 === "Zero") {
          return true;
        }
        if ($currentArgument0.tag === "Succ") {
          const { _1: n } = $currentArgument0;
          $argument0 = n;
          $state = 1;
          continue;
        }
        throw new Error("Pattern match failure");
      }
      // lambdaOdd
      case 1: {
        const $currentArgument0$1 = $argument0;
        if ($currentArgument0$1 === "Zero") {
          return false;
        }
        if ($currentArgument0$1.tag === "Succ") {
          const { _1: m } = $currentArgument0$1;
          $argument0 = m;
          $state = 0;
          continue;
        }
        throw new Error("Pattern match failure");
      }
    }
  }
}
export function equationEven($nat) {
  return $tail_equationEven_lambdaOdd(0, $nat);
}
export function lambdaOdd(n$1) {
  return $tail_equationEven_lambdaOdd(1, n$1);
}
export function whereEven(n) {
  const $tail_isOdd_isEven = ($state, $argument0) => {
    while (true) {
      switch ($state) {
        // isOdd
        case 0: {
          const $currentArgument0 = $argument0;
          if ($currentArgument0 === "Zero") {
            return false;
          }
          if ($currentArgument0.tag === "Succ") {
            const { _1: k } = $currentArgument0;
            $argument0 = k;
            $state = 1;
            continue;
          }
          throw new Error("Pattern match failure");
        }
        // isEven
        case 1: {
          const $currentArgument0$1 = $argument0;
          if ($currentArgument0$1 === "Zero") {
            return true;
          }
          if ($currentArgument0$1.tag === "Succ") {
            const { _1: m } = $currentArgument0$1;
            $argument0 = m;
            $state = 0;
            continue;
          }
          throw new Error("Pattern match failure");
        }
      }
    }
  };
  const isOdd = (m$1) => {
    return $tail_isOdd_isEven(0, m$1);
  };
  const isEven = (section87) => {
    return $tail_isOdd_isEven(1, section87);
  };
  return isEven(n);
}
export function instanceOdd(n) {
  if (n === "Zero") {
    return false;
  }
  if (n.tag === "Succ") {
    const { _1: m } = n;
    return /* @__PURE__ */ even(evenNat)(m);
  }
  throw new Error("Pattern match failure");
}
export const letEven = /* @__PURE__ */ (() => {
  const $tail_isOdd_isEven = ($state, $argument0) => {
    while (true) {
      switch ($state) {
        // isOdd
        case 0: {
          const $currentArgument0 = $argument0;
          if ($currentArgument0 === "Zero") {
            return false;
          }
          if ($currentArgument0.tag === "Succ") {
            const { _1: m } = $currentArgument0;
            $argument0 = m;
            $state = 1;
            continue;
          }
          throw new Error("Pattern match failure");
        }
        // isEven
        case 1: {
          const $currentArgument0$1 = $argument0;
          if ($currentArgument0$1 === "Zero") {
            return true;
          }
          if ($currentArgument0$1.tag === "Succ") {
            const { _1: m$1 } = $currentArgument0$1;
            $argument0 = m$1;
            $state = 0;
            continue;
          }
          throw new Error("Pattern match failure");
        }
      }
    }
  };
  const isOdd = ($nat) => {
    return $tail_isOdd_isEven(0, $nat);
  };
  const isEven = ($nat$1) => {
    return $tail_isOdd_isEven(1, $nat$1);
  };
  return isEven;
})();
export const evenNat = /* @__PURE__ */ (() => {
  return { even: (n) => {
    if (n === "Zero") {
      return true;
    }
    if (n.tag === "Succ") {
      const { _1: m } = n;
      return instanceOdd(m);
    }
    throw new Error("Pattern match failure");
  } };
})();
