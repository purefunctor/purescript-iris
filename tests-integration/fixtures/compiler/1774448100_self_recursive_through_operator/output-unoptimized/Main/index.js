import * as $runtime from "../runtime.js";
export const Nil = "Nil";
export const Cons = ($value0) => ({
  tag: "Cons",
  _1: $value0
});
export function append(section36) {
  return (section37) => {
    if (section36 === "Nil" && section37 === "Nil") {
      return "Nil";
    }
    if (section36.tag === "Cons" && section37 === "Nil") {
      return {
        tag: "Cons",
        _1: append(section36._1)("Nil")
      };
    }
    if (section36 === "Nil" && section37.tag === "Cons") {
      return {
        tag: "Cons",
        _1: append("Nil")(section37._1)
      };
    }
    if (section36.tag === "Cons" && section37.tag === "Cons") {
      return {
        tag: "Cons",
        _1: append(section36._1)(section37._1)
      };
    }
    throw $runtime.patternFailure();
  };
}
