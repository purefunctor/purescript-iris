import * as $runtime from "../runtime.js";
function modify(transform) {
  return ($tuple) => {
    if ($tuple.tag === "Tuple") {
      return {
        tag: "Tuple",
        _1: transform($tuple._1),
        _2: $tuple._2
      };
    } else {
      throw $runtime.patternFailure();
    }
  };
}
export function update(read) {
  return (transform) => {
    return (write) => {
      return (n) => {
        const $scrutinee = modify(transform)({
          tag: "Tuple",
          _1: read(n),
          _2: write
        });
        if ($scrutinee.tag === "Tuple") {
          const { _2: setter } = $scrutinee;
          return setter($scrutinee._1);
        } else {
          throw $runtime.patternFailure();
        }
      };
    };
  };
}
export function discard(read) {
  return (transform) => {
    return (n) => {
      const $scrutinee = modify(transform)({
        tag: "Tuple",
        _1: read(n),
        _2: (section152) => section152 + (7 | 0) | 0
      });
      if ($scrutinee.tag === "Tuple") {
        const { _2: setter } = $scrutinee;
        return setter(n);
      } else {
        throw $runtime.patternFailure();
      }
    };
  };
}
