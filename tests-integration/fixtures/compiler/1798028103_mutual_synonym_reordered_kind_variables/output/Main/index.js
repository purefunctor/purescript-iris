export const Proxy = "Proxy";
export const D = ($value0) => ({
  tag: "D",
  _1: $value0
});
export const Stop = "Stop";
export function next(value) {
  if (value.tag === "D") {
    const { _1: fields } = value;
    return fields.next;
  }
  if (value === "Stop") {
    return "Stop";
  }
  throw new Error("Pattern match failure");
}
export function proxy(fields) {
  return fields.proxy;
}
