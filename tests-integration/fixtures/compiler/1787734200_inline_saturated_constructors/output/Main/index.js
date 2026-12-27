import * as $foreign from "./foreign.js";
function $Local($value0, $value1) {
  return {
    tag: "Local",
    _1: $value0,
    _2: $value1
  };
}
function $record($value0, $value1) {
  return {
    previous: $value0,
    current: $value1
  };
}
export const Local = ($value0) => ($value1) => ({
  tag: "Local",
  _1: $value0,
  _2: $value1
});
export const Empty = "Empty";
export function repeated(f) {
  return [
    /* @__PURE__ */ $Local(f(3 | 0), f(4 | 0)),
    /* @__PURE__ */ $Local(f(3 | 0), f(4 | 0)),
    /* @__PURE__ */ $Local(f(5 | 0), f(6 | 0))
  ];
}
export function records(f) {
  return [
    /* @__PURE__ */ $record(f(1 | 0), f(2 | 0)),
    /* @__PURE__ */ $record(f(1 | 0), f(2 | 0)),
    /* @__PURE__ */ $record(f(3 | 0), f(4 | 0)),
    /* @__PURE__ */ $record(f(5 | 0), f(6 | 0)),
    {
      current: f(7 | 0),
      previous: f(8 | 0)
    }
  ];
}
export const duringInitialization = $foreign["duringInitialization"];
export const local = /* @__PURE__ */ $Local(1 | 0, "local");
export const partial = /* @__PURE__ */ Local(2 | 0);
export const empty = "Empty";
export const external = {
  tag: "External",
  _1: "external"
};
