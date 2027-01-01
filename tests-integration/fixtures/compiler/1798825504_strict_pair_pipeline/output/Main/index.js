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
        return write(transform(read(n)));
      };
    };
  };
}
export function discard(read) {
  return (transform) => {
    return (n) => {
      const field = transform(read(n));
      return n + (7 | 0) | 0;
    };
  };
}
