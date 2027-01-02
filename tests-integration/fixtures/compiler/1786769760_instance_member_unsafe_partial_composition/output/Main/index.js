import * as $runtime from "../runtime.js";
import "../Partial.Unsafe/index.js";
import { _unsafePartial as Partial_Unsafe__unsafePartial } from "../Partial.Unsafe/foreign.js";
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
  return {
    fromContent: (composeArgument) => {
      return Partial_Unsafe__unsafePartial((partialDict) => {
        if (composeArgument.tag === "Sentence") {
          return composeArgument._1;
        }
        throw $runtime.patternFailure();
      });
    },
    fromContentPartialLambda: (content) => {
      if (content.tag === "Sentence") {
        return content._1;
      }
      throw $runtime.patternFailure();
    },
    fromContentLambdaPartial: (content$1) => {
      if (content$1.tag === "Sentence") {
        return content$1._1;
      }
      throw $runtime.patternFailure();
    }
  };
})();
export const contentOverloadArrayString = /* @__PURE__ */ (() => {
  return {
    fromContent: (composeArgument) => {
      return Partial_Unsafe__unsafePartial((partialDict) => {
        if (composeArgument.tag === "Paragraph") {
          return composeArgument._1;
        }
        throw $runtime.patternFailure();
      });
    },
    fromContentPartialLambda: (content) => {
      if (content.tag === "Paragraph") {
        return content._1;
      }
      throw $runtime.patternFailure();
    },
    fromContentLambdaPartial: (content$1) => {
      if (content$1.tag === "Paragraph") {
        return content$1._1;
      }
      throw $runtime.patternFailure();
    }
  };
})();
