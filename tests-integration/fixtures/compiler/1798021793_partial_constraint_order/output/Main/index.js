export function a(dictionary) {
  return dictionary.a;
}
export function b(dictionary) {
  return dictionary.b;
}
export function join(left) {
  return ($int) => {
    return left;
  };
}
export function inCase(aADict) {
  return (partialDict) => {
    return (bADict) => {
      return (x) => {
        return (y) => {
          const $function = join(/* @__PURE__ */ a(aADict)(x));
          let $result;
          $case: {
            if (y === (0 | 0)) {
              $result = 1 | 0;
              break $case;
            }
            throw new Error("Pattern match failure");
          }
          return $function(join($result)(/* @__PURE__ */ b(bADict)(x)));
        };
      };
    };
  };
}
export function inEquation(aADict) {
  return (partialDict) => {
    return ($int) => {
      if ($int === (0 | 0)) {
        return (y) => {
          return /* @__PURE__ */ a(aADict)(y);
        };
      } else {
        throw new Error("Pattern match failure");
      }
    };
  };
}
