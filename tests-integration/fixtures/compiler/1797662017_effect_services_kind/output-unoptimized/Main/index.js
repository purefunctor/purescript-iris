export const Box = "Box";
export const Database = "Database";
export const Logger = "Logger";
export function extend($box) {
  return "Box";
}
export function polymorphic($box) {
  return "Box";
}
export function inferredArgument($box) {
  return "Box";
}
export function withLogger($box) {
  return "Box";
}
export function sharedTail(condition) {
  return (box) => {
    if (condition) {
      return extend(box);
    } else {
      return withLogger(box);
    }
  };
}
export const closed = "Box";
export const reordered = closed;
export const idempotent = closed;
export const grouped = "Box";
export const singleton = "Box";
export const empty = "Box";
export const emptyUnion = singleton;
export const extended = /* @__PURE__ */ extend("Box");
export const repeated = /* @__PURE__ */ extend(closed);
export const remaining = /* @__PURE__ */ polymorphic(closed);
export const inferred = /* @__PURE__ */ inferredArgument("Box");
export const bundled = extended;
