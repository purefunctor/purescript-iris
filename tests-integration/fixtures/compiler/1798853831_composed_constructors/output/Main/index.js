import * as $runtime from "../runtime.js";
import * as Control_Applicative from "../Control.Applicative/index.js";
import * as Control_Category from "../Control.Category/index.js";
export const Packet = ($value0) => ($value1) => ({
  tag: "Packet",
  _1: $value0,
  _2: $value1
});
const Chain = ($value0) => ($value1) => ({
  tag: "Chain",
  _1: $value0,
  _2: $value1
});
function payload(dictionary) {
  return dictionary.payload;
}
function encode(payloadADict) {
  const composeInner = payload(payloadADict);
  return (composeArgument) => ({
    tag: "Packet",
    _1: "single",
    _2: composeInner(composeArgument)
  });
}
export function single(read) {
  return {
    tag: "Packet",
    _1: "single",
    _2: [read(4 | 0)]
  };
}
export function many(composeArgument) {
  return {
    tag: "Packet",
    _1: "many",
    _2: composeArgument
  };
}
export function delayed(label) {
  return (values) => {
    const composeOuter = Packet(label(1 | 0));
    return (composeArgument) => composeOuter(values(composeArgument));
  };
}
export function ordered(read) {
  return {
    tag: "Packet",
    _1: "pair",
    _2: [read(2 | 0), read(1 | 0)]
  };
}
export function reversed(read) {
  const n = read(2 | 0);
  return {
    tag: "Packet",
    _1: "pair",
    _2: [read(1 | 0), n]
  };
}
export function shared(read) {
  const n = read(2 | 0);
  return {
    tag: "Packet",
    _1: "pair",
    _2: [n, n]
  };
}
export function loop(n) {
  let $lazy_next;
  $lazy_next = $runtime.binding("next", () => {
    const composeOuter = Chain($lazy_next());
    return (composeArgument) => composeOuter(categoryFunctionDictIdentity(composeArgument));
  });
  const next = $lazy_next();
  const $scrutinee = next(n);
  if ($scrutinee.tag === "Chain") {
    return $scrutinee._2;
  }
  throw $runtime.patternFailure();
}
const categoryFunctionDictIdentity = /* @__PURE__ */ Control_Category.identity(Control_Category.categoryFn);
export const payloadInt = { payload: /* @__PURE__ */ Control_Applicative.pure(Control_Applicative.applicativeArray) };
