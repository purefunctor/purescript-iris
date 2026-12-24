export function offset(dictionary) {
  return dictionary.offset;
}
export function identity(value) {
  return value;
}
export function polymorphic($function) {
  return (value) => {
    return $function(value);
  };
}
export function constrained(value) {
  return (other) => {
    return [/* @__PURE__ */ value(offset1), other];
  };
}
export function withIdentity($continue) {
  return ($int) => {
    return $continue(identity);
  };
}
export function withOffset($continue) {
  return $continue((offsetDict) => /* @__PURE__ */ offset(offsetDict));
}
export const offset1 = { offset: 10 | 0 };
export const infixOperand = withIdentity(($function) => polymorphic($function)(1 | 0))(2 | 0);
export const blockOperand = withOffset((value) => constrained(value)(1 | 0));
