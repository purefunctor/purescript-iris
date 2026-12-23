export function complete($tagged) {
  if ($tagged.tag === "Tagged" && $tagged._1 === true) {
    return 0 | 0;
  }
  if ($tagged.tag === "Tagged" && $tagged._1 === false && $tagged._2 === "Proxy") {
    return 1 | 0;
  }
  if ($tagged === "Untagged") {
    return 2 | 0;
  }
  throw new Error("Pattern match failure");
}
export function missingField($tagged) {
  if ($tagged.tag === "Tagged" && $tagged._1 === true) {
    return 0 | 0;
  }
  if ($tagged === "Untagged") {
    return 1 | 0;
  }
  throw new Error("Pattern match failure");
}
export function missingConstructor($tagged) {
  if ($tagged === "Untagged") {
    return 0 | 0;
  } else {
    throw new Error("Pattern match failure");
  }
}
