export const Proxy = "Proxy";
export const A = ($value0) => ({
  tag: "A",
  _1: $value0
});
export const Stop = "Stop";
export function unwrap(value) {
  if (value.tag === "A") {
    const { _1: inner } = value;
    return inner;
  }
  if (value === "Stop") {
    return "Stop";
  }
  throw new Error("Pattern match failure");
}
