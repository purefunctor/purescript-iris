export const Empty = "Empty";
export const One = ($value0) => ({
  tag: "One",
  _1: $value0
});
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export function identity(value) {
  return value;
}
export function nested(choice) {
  if (choice.tag === "One") {
    const { _1: inner } = choice;
    if (inner.tag === "One") {
      return inner._1;
    }
    if (inner.tag === "Pair") {
      return inner._1;
    }
    return 0 | 0;
  }
  return 0 | 0;
}
export function applied(choice) {
  let $result;
  $case: {
    if (choice.tag === "One") {
      $result = choice._1;
      break $case;
    }
    $result = 0 | 0;
    break $case;
  }
  return identity($result);
}
export function refined(choice) {
  if (choice.tag === "One") {
    return {
      original: choice,
      values: [choice._1, applied(choice)]
    };
  }
  return {
    original: choice,
    values: []
  };
}
