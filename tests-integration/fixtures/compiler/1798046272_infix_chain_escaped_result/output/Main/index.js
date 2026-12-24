export const ST = ($value0) => ({
  tag: "ST",
  _1: $value0
});
export const Ref = "Ref";
export function run($sT) {
  if ($sT.tag === "ST") {
    const { _1: value } = $sT;
    return ($int) => {
      return value;
    };
  } else {
    throw new Error("Pattern match failure");
  }
}
export function second($a) {
  return (value) => {
    return value;
  };
}
const $new = {
  tag: "ST",
  _1: "Ref"
};
export const escaped = second(run($new)(1 | 0))(2 | 0);
export { $new as "new" };
