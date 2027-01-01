import * as $runtime from "../runtime.js";
import * as Data_Tuple from "../Data.Tuple/index.js";
export function view(input) {
  return Data_Tuple.fst({
    tag: "Tuple",
    _1: input.value,
    _2: (value) => {
      return {
        ...input,
        value
      };
    }
  });
}
export function first(read) {
  return Data_Tuple.fst({
    tag: "Tuple",
    _1: read(5 | 0),
    _2: read(9 | 0)
  });
}
export function partial(read) {
  return (($tuple) => {
    if ($tuple.tag === "Tuple") {
      const { _1: a } = $tuple;
      return (b) => {
        return a + b | 0;
      };
    } else {
      throw $runtime.patternFailure();
    }
  })({
    tag: "Tuple",
    _1: read(1 | 0),
    _2: read(6 | 0)
  });
}
export function combine(read) {
  const pair = {
    left: read(2 | 0),
    right: read(8 | 0)
  };
  const right = pair.right;
  return (right - pair.left | 0) + right | 0;
}
export function select(read) {
  const row = {
    value: read(7 | 0),
    config: { limit: 4 | 0 }
  };
  if ((row.config.limit + (1 | 0) | 0) === (5 | 0)) {
    return row;
  } else {
    return {
      ...row,
      value: read(0 | 0)
    };
  }
}
export function invoke(make) {
  const pair = {
    run: make(2 | 0),
    bias: 4 | 0
  };
  return pair.run(3 | 0);
}
