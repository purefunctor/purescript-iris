import * as $runtime from "../runtime.js";
export function updated(mark) {
  return (record) => {
    return mark(0 | 0) - (mark(1 | 0) + {
      ...record,
      value: mark(2 | 0)
    }.value | 0) | 0;
  };
}
export function withCase(mark) {
  const $left = mark(0 | 0);
  const $left$1 = mark(1 | 0);
  let $result;
  const $scrutinee = mark(2 | 0);
  $case: {
    if ($scrutinee === (0 | 0)) {
      $result = 10 | 0;
      break $case;
    }
    const n = $scrutinee;
    $result = n;
    break $case;
  }
  return $left - (($left$1 + $result | 0) + mark(3 | 0) | 0) | 0;
}
export function beforeOr(match) {
  return (record) => {
    const $left = match(0 | 0);
    let $result;
    if (match(1 | 0)) {
      $result = true;
    } else {
      $result = {
        ...record,
        value: match(2 | 0)
      }.value;
    }
    return $left === $result;
  };
}
export function subtractSum(mark) {
  const $left = mark(0 | 0);
  const $operand = ((((((((((((((((((((((((((((((((mark(1 | 0) + mark(2 | 0) | 0) + mark(3 | 0) | 0) + mark(4 | 0) | 0) + mark(5 | 0) | 0) + mark(6 | 0) | 0) + mark(7 | 0) | 0) + mark(8 | 0) | 0) + mark(9 | 0) | 0) + mark(10 | 0) | 0) + mark(11 | 0) | 0) + mark(12 | 0) | 0) + mark(13 | 0) | 0) + mark(14 | 0) | 0) + mark(15 | 0) | 0) + mark(16 | 0) | 0) + mark(17 | 0) | 0) + mark(18 | 0) | 0) + mark(19 | 0) | 0) + mark(20 | 0) | 0) + mark(21 | 0) | 0) + mark(22 | 0) | 0) + mark(23 | 0) | 0) + mark(24 | 0) | 0) + mark(25 | 0) | 0) + mark(26 | 0) | 0) + mark(27 | 0) | 0) + mark(28 | 0) | 0) + mark(29 | 0) | 0) + mark(30 | 0) | 0) + mark(31 | 0) | 0) + mark(32 | 0) | 0) + mark(33 | 0) | 0) + mark(34 | 0) | 0;
  return $left - $operand | 0;
}
export function allMatch(match) {
  const $operand = match(0 | 0) && match(1 | 0) && match(2 | 0) && match(3 | 0) && match(4 | 0) && match(5 | 0) && match(6 | 0) && match(7 | 0) && match(8 | 0) && match(9 | 0) && match(10 | 0) && match(11 | 0) && match(12 | 0) && match(13 | 0) && match(14 | 0) && match(15 | 0) && match(16 | 0) && match(17 | 0) && match(18 | 0) && match(19 | 0) && match(20 | 0) && match(21 | 0) && match(22 | 0) && match(23 | 0) && match(24 | 0) && match(25 | 0) && match(26 | 0) && match(27 | 0) && match(28 | 0) && match(29 | 0) && match(30 | 0) && match(31 | 0) && match(32 | 0) && match(33 | 0) && match(34 | 0) && match(35 | 0);
  return $operand;
}
export function anyMatch(match) {
  const $operand = match(0 | 0) || match(1 | 0) || match(2 | 0) || match(3 | 0) || match(4 | 0) || match(5 | 0) || match(6 | 0) || match(7 | 0) || match(8 | 0) || match(9 | 0) || match(10 | 0) || match(11 | 0) || match(12 | 0) || match(13 | 0) || match(14 | 0) || match(15 | 0) || match(16 | 0) || match(17 | 0) || match(18 | 0) || match(19 | 0) || match(20 | 0) || match(21 | 0) || match(22 | 0) || match(23 | 0) || match(24 | 0) || match(25 | 0) || match(26 | 0) || match(27 | 0) || match(28 | 0) || match(29 | 0) || match(30 | 0) || match(31 | 0) || match(32 | 0) || match(33 | 0);
  let $result;
  if ($operand || match(34 | 0)) {
    $result = true;
  } else {
    const $scrutinee = match(35 | 0);
    $case: {
      if ($scrutinee === true) {
        $result = true;
        break $case;
      }
      if ($scrutinee === false) {
        $result = false;
        break $case;
      }
      throw $runtime.patternFailure();
    }
  }
  return $result;
}
