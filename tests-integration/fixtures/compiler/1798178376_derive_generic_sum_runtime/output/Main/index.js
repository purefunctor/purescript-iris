import * as $runtime from "../runtime.js";
import "../Data.Functor/index.js";
import * as Data_Generic_Rep from "../Data.Generic.Rep/index.js";
import "../Data.Show/index.js";
import { arrayMap as Data_Functor_arrayMap } from "../Data.Functor/foreign.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export const Empty = "Empty";
export const Point = ($value0) => ({
  tag: "Point",
  _1: $value0
});
export const Line = ($value0) => ($value1) => ({
  tag: "Line",
  _1: $value0,
  _2: $value1
});
export const Named = ($value0) => ({
  tag: "Named",
  _1: $value0
});
export const Full = "Full";
export function roundtrip(value) {
  return /* @__PURE__ */ Data_Generic_Rep.to(genericShapeSumConstructorNoArgumentsSumConstructorArgumentSumConstructorProductArgumentArgumentSumConstructorArgumentRecordRowConstructorNoArguments)(/* @__PURE__ */ Data_Generic_Rep.from(genericShapeSumConstructorNoArgumentsSumConstructorArgumentSumConstructorProductArgumentArgumentSumConstructorArgumentRecordRowConstructorNoArguments)(value));
}
export function describe(section67) {
  if (section67 === "Empty") {
    return "Empty";
  }
  if (section67.tag === "Point") {
    const { _1: x } = section67;
    return "Point " + /* @__PURE__ */ Data_Show_showIntImpl(x);
  }
  if (section67.tag === "Line") {
    const { _1: x$1, _2: y } = section67;
    return "Line " + (/* @__PURE__ */ Data_Show_showIntImpl(x$1) + (" " + /* @__PURE__ */ Data_Show_showIntImpl(y)));
  }
  if (section67.tag === "Named") {
    const { _1: record } = section67;
    return "Named " + record.name;
  }
  if (section67 === "Full") {
    return "Full";
  }
  throw $runtime.patternFailure();
}
const showIntDictShow = Data_Show_showIntImpl;
export const genericShapeSumConstructorNoArgumentsSumConstructorArgumentSumConstructorProductArgumentArgumentSumConstructorArgumentRecordRowConstructorNoArguments = /* @__PURE__ */ (() => {
  return {
    to: (representation) => {
      if (representation.tag === "Inl" && representation._1 === "NoArguments") {
        return "Empty";
      }
      if (representation.tag === "Inr" && representation._1.tag === "Inl") {
        const { _1: field0 } = representation._1;
        return {
          tag: "Point",
          _1: field0
        };
      }
      if (representation.tag === "Inr" && representation._1.tag === "Inr" && representation._1._1.tag === "Inl" && representation._1._1._1.tag === "Product") {
        const { _1: field0$1, _2: field1 } = representation._1._1._1;
        return {
          tag: "Line",
          _1: field0$1,
          _2: field1
        };
      }
      if (representation.tag === "Inr" && representation._1.tag === "Inr" && representation._1._1.tag === "Inr" && representation._1._1._1.tag === "Inl") {
        const { _1: field0$2 } = representation._1._1._1;
        return {
          tag: "Named",
          _1: field0$2
        };
      }
      if (representation.tag === "Inr" && representation._1.tag === "Inr" && representation._1._1.tag === "Inr" && representation._1._1._1.tag === "Inr" && representation._1._1._1._1 === "NoArguments") {
        return "Full";
      }
      throw $runtime.patternFailure();
    },
    from: (value) => {
      if (value === "Empty") {
        return {
          tag: "Inl",
          _1: "NoArguments"
        };
      }
      if (value.tag === "Point") {
        const { _1: field0$3 } = value;
        return {
          tag: "Inr",
          _1: {
            tag: "Inl",
            _1: field0$3
          }
        };
      }
      if (value.tag === "Line") {
        const { _1: field0$4, _2: field1$1 } = value;
        return {
          tag: "Inr",
          _1: {
            tag: "Inr",
            _1: {
              tag: "Inl",
              _1: {
                tag: "Product",
                _1: field0$4,
                _2: field1$1
              }
            }
          }
        };
      }
      if (value.tag === "Named") {
        const { _1: field0$5 } = value;
        return {
          tag: "Inr",
          _1: {
            tag: "Inr",
            _1: {
              tag: "Inr",
              _1: {
                tag: "Inl",
                _1: field0$5
              }
            }
          }
        };
      }
      if (value === "Full") {
        return {
          tag: "Inr",
          _1: {
            tag: "Inr",
            _1: {
              tag: "Inr",
              _1: {
                tag: "Inr",
                _1: "NoArguments"
              }
            }
          }
        };
      }
      throw $runtime.patternFailure();
    }
  };
})();
export const observed = /* @__PURE__ */ Data_Functor_arrayMap((composeArgument) => /* @__PURE__ */ describe(/* @__PURE__ */ roundtrip(composeArgument)))([
  "Empty",
  {
    tag: "Point",
    _1: 1 | 0
  },
  {
    tag: "Line",
    _1: 2 | 0,
    _2: 3 | 0
  },
  {
    tag: "Named",
    _1: { name: "line" }
  },
  "Full"
]);
