import * as Record_Builder from "../Record.Builder/index.js";
import { unsafeModify as Record_Builder_unsafeModify } from "../Record.Builder/foreign.js";
export function transform(f) {
  return (g) => {
    return (point) => {
      return Record_Builder.build(((f$1) => (r1) => Record_Builder_unsafeModify("x")(f$1)(r1))((composeArgument) => f(g(f(g(f(g(f(g(f(g(f(g(f(g(f(g(composeArgument))))))))))))))))))(point);
    };
  };
}
