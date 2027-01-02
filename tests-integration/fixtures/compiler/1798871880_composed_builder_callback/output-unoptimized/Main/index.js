import * as Record_Builder from "../Record.Builder/index.js";
export function transform(f) {
  return (g) => {
    return (point) => {
      const $function = Record_Builder.modify({})({})({ reflectSymbol: ($proxy) => "x" })("Proxy");
      const composeInner$13 = (composeArgument) => {
        return f(g(composeArgument));
      };
      const composeInner$12 = (composeArgument$1) => {
        return g(composeInner$13(composeArgument$1));
      };
      const composeInner$11 = (composeArgument$2) => {
        return f(composeInner$12(composeArgument$2));
      };
      const composeInner$10 = (composeArgument$3) => {
        return g(composeInner$11(composeArgument$3));
      };
      const composeInner$9 = (composeArgument$4) => {
        return f(composeInner$10(composeArgument$4));
      };
      const composeInner$8 = (composeArgument$5) => {
        return g(composeInner$9(composeArgument$5));
      };
      const composeInner$7 = (composeArgument$6) => {
        return f(composeInner$8(composeArgument$6));
      };
      const composeInner$6 = (composeArgument$7) => {
        return g(composeInner$7(composeArgument$7));
      };
      const composeInner$5 = (composeArgument$8) => {
        return f(composeInner$6(composeArgument$8));
      };
      const composeInner$4 = (composeArgument$9) => {
        return g(composeInner$5(composeArgument$9));
      };
      const composeInner$3 = (composeArgument$10) => {
        return f(composeInner$4(composeArgument$10));
      };
      const composeInner$2 = (composeArgument$11) => {
        return g(composeInner$3(composeArgument$11));
      };
      const composeInner$1 = (composeArgument$12) => {
        return f(composeInner$2(composeArgument$12));
      };
      const composeInner = (composeArgument$13) => {
        return g(composeInner$1(composeArgument$13));
      };
      const $result = (composeArgument$14) => f(composeInner(composeArgument$14));
      return Record_Builder.build($function($result))(point);
    };
  };
}
