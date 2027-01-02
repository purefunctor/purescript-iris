import * as $runtime from "../runtime.js";
import * as Partial_Unsafe from "../Partial.Unsafe/index.js";
export const Sentence = ($value0) => ({
  tag: "Sentence",
  _1: $value0
});
export const Paragraph = ($value0) => ({
  tag: "Paragraph",
  _1: $value0
});
export function fromContent(dictionary) {
  return dictionary.fromContent;
}
export function fromContentPartialLambda(dictionary) {
  return dictionary.fromContentPartialLambda;
}
export function fromContentLambdaPartial(dictionary) {
  return dictionary.fromContentLambdaPartial;
}
export const contentOverloadString = /* @__PURE__ */ (() => {
  const composeInner = (section54) => {
    return (partialDict) => {
      return ((partialDict$1) => {
        if (section54.tag === "Sentence") {
          return section54._1;
        }
        throw $runtime.patternFailure();
      })(partialDict);
    };
  };
  const $result = (composeArgument) => Partial_Unsafe.unsafePartial(composeInner(composeArgument));
  return {
    fromContent: $result,
    fromContentPartialLambda: /* @__PURE__ */ ((partialDict$2) => {
      return (content) => {
        if (content.tag === "Sentence") {
          return content._1;
        }
        throw $runtime.patternFailure();
      };
    })({}),
    fromContentLambdaPartial: (content$1) => {
      return ((partialDict$3) => {
        if (content$1.tag === "Sentence") {
          return content$1._1;
        }
        throw $runtime.patternFailure();
      })({});
    }
  };
})();
export const contentOverloadArrayString = /* @__PURE__ */ (() => {
  const composeInner = (section120) => {
    return (partialDict) => {
      return ((partialDict$1) => {
        if (section120.tag === "Paragraph") {
          return section120._1;
        }
        throw $runtime.patternFailure();
      })(partialDict);
    };
  };
  const $result = (composeArgument) => Partial_Unsafe.unsafePartial(composeInner(composeArgument));
  return {
    fromContent: $result,
    fromContentPartialLambda: /* @__PURE__ */ ((partialDict$2) => {
      return (content) => {
        if (content.tag === "Paragraph") {
          return content._1;
        }
        throw $runtime.patternFailure();
      };
    })({}),
    fromContentLambdaPartial: (content$1) => {
      return ((partialDict$3) => {
        if (content$1.tag === "Paragraph") {
          return content$1._1;
        }
        throw $runtime.patternFailure();
      })({});
    }
  };
})();
