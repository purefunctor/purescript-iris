export const Proxy = "Proxy";
export const Next = ($value0) => ($value1) => ({
  tag: "Next",
  _1: $value0,
  _2: $value1
});
export const Stop = "Stop";
export function next(value) {
  if (value.tag === "Next") {
    const { _2: rest } = value;
    return rest;
  }
  if (value === "Stop") {
    return "Stop";
  }
  throw new Error("Pattern match failure");
}
