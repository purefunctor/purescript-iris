import * as $runtime from "../runtime.js";
import * as Data_Bifunctor from "../Data.Bifunctor/index.js";
import "../Data.Functor/index.js";
import * as Data_Functor_Contravariant from "../Data.Functor.Contravariant/index.js";
import "../Data.Profunctor/index.js";
export const Predicate = ($value0) => ({
  tag: "Predicate",
  _1: $value0
});
export const UnaryContravariant = ($value0) => ({
  tag: "UnaryContravariant",
  _1: $value0
});
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export const UnaryCovariant = ($value0) => ({
  tag: "UnaryCovariant",
  _1: $value0
});
export const Pair = ($value0) => ($value1) => ({
  tag: "Pair",
  _1: $value0,
  _2: $value1
});
export const BinaryFirst = ($value0) => ({
  tag: "BinaryFirst",
  _1: $value0
});
export const BinarySecond = ($value0) => ({
  tag: "BinarySecond",
  _1: $value0
});
export const BinaryBoth = ($value0) => ({
  tag: "BinaryBoth",
  _1: $value0
});
export const FunctionLike = ($value0) => ({
  tag: "FunctionLike",
  _1: $value0
});
export const NestedProfunctor = ($value0) => ({
  tag: "NestedProfunctor",
  _1: $value0
});
export const bifunctorPair = /* @__PURE__ */ (() => {
  return { bimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "Pair") {
          return {
            tag: "Pair",
            _1: firstFunction(value._1),
            _2: secondFunction(value._2)
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
const bifunctorPairDictBimap = /* @__PURE__ */ Data_Bifunctor.bimap(bifunctorPair);
export const contravariantPredicate = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "Predicate") {
        const { _1: field0 } = value;
        return {
          tag: "Predicate",
          _1: (argument) => field0($function(argument))
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const contravariantUnaryContravariant = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "UnaryContravariant") {
        return {
          tag: "UnaryContravariant",
          _1: Data_Functor_Contravariant.cmap(contravariantPredicate)((element) => $function(element))(value._1)
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const functorBox = /* @__PURE__ */ (() => {
  return { map: ($function) => {
    return (value) => {
      if (value.tag === "Box") {
        return {
          tag: "Box",
          _1: $function(value._1)
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const contravariantUnaryCovariant = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "UnaryCovariant") {
        const { _1: field0 } = value;
        let $result;
        $case: {
          if (field0.tag === "Box") {
            const { _1: field0$1 } = field0;
            $result = {
              tag: "Box",
              _1: (argument) => field0$1($function(argument))
            };
            break $case;
          }
          throw $runtime.patternFailure();
        }
        return {
          tag: "UnaryCovariant",
          _1: $result
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const functorPair = /* @__PURE__ */ (() => {
  return { map: ($function) => {
    return (value) => {
      if (value.tag === "Pair") {
        return {
          tag: "Pair",
          _1: value._1,
          _2: $function(value._2)
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const contravariantBinaryFirst = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "BinaryFirst") {
        const { _1: field0 } = value;
        let $result;
        $case: {
          if (field0.tag === "Pair") {
            const { _1: field0$1 } = field0;
            $result = {
              tag: "Pair",
              _1: (argument) => field0$1($function(argument)),
              _2: field0._2
            };
            break $case;
          }
          throw $runtime.patternFailure();
        }
        return {
          tag: "BinaryFirst",
          _1: $result
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const contravariantBinarySecond = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "BinarySecond") {
        const { _1: field0 } = value;
        let $result;
        $case: {
          if (field0.tag === "Pair") {
            const { _2: field1 } = field0;
            $result = {
              tag: "Pair",
              _1: field0._1,
              _2: (argument) => field1($function(argument))
            };
            break $case;
          }
          throw $runtime.patternFailure();
        }
        return {
          tag: "BinarySecond",
          _1: $result
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const contravariantBinaryBoth = /* @__PURE__ */ (() => {
  return { cmap: ($function) => {
    return (value) => {
      if (value.tag === "BinaryBoth") {
        const { _1: field0 } = value;
        let $result;
        $case: {
          if (field0.tag === "Pair") {
            const { _1: field0$1, _2: field1 } = field0;
            $result = {
              tag: "Pair",
              _1: (argument) => field0$1($function(argument)),
              _2: (argument$1) => field1($function(argument$1))
            };
            break $case;
          }
          throw $runtime.patternFailure();
        }
        return {
          tag: "BinaryBoth",
          _1: $result
        };
      }
      throw $runtime.patternFailure();
    };
  } };
})();
export const profunctorFunctionLike = /* @__PURE__ */ (() => {
  return { dimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "FunctionLike") {
          const { _1: field0 } = value;
          return {
            tag: "FunctionLike",
            _1: (argument) => secondFunction(field0(firstFunction(argument)))
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
export const profunctorNestedProfunctor = /* @__PURE__ */ (() => {
  return { dimap: (firstFunction) => {
    return (secondFunction) => {
      return (value) => {
        if (value.tag === "NestedProfunctor") {
          const { _1: field0 } = value;
          let $result;
          $case: {
            if (field0.tag === "FunctionLike") {
              const { _1: field0$1 } = field0;
              $result = {
                tag: "FunctionLike",
                _1: (argument) => secondFunction(field0$1(firstFunction(argument)))
              };
              break $case;
            }
            throw $runtime.patternFailure();
          }
          return {
            tag: "NestedProfunctor",
            _1: $result
          };
        }
        throw $runtime.patternFailure();
      };
    };
  } };
})();
