import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import * as Data_Array from "../Data.Array/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import * as $foreign from "./foreign.js";
export function forConstruction(counter) {
  return (elements) => {
    return /* @__PURE__ */ Data_Foldable.for_(Effect.applicativeEffect)(Data_Foldable.foldableArray)(mark("elements")(elements))((element) => {
      const $function = mark("element " + /* @__PURE__ */ Data_Show.show(Data_Show.showInt)(element));
      return $function(() => {
        const section124 = counter.value;
        const $value = section124 + element | 0;
        counter.value = $value;
        return Data_Unit.unit;
      });
    });
  };
}
export function traverseArgumentOrder($function) {
  return (elements) => {
    return /* @__PURE__ */ Data_Foldable.traverse_(Effect.applicativeEffect)(Data_Foldable.foldableArray)(mark("function")($function))(mark("elements")(elements));
  };
}
export function traverseResults(counter) {
  return (elements) => {
    return /* @__PURE__ */ Data_Foldable.traverse_(Effect.applicativeEffect)(Data_Foldable.foldableArray)((element) => {
      return () => {
        const section200 = counter.value;
        const $value = section200 + element | 0;
        return counter.value = $value;
      };
    })(elements);
  };
}
export function traversePartial(counter) {
  return /* @__PURE__ */ Data_Foldable.traverse_(Effect.applicativeEffect)(Data_Foldable.foldableArray)((element) => {
    return () => {
      const section237 = counter.value;
      const $value = section237 + element | 0;
      counter.value = $value;
      return Data_Unit.unit;
    };
  });
}
export function sequenceSaturated(actions) {
  return /* @__PURE__ */ Data_Foldable.sequence_(Effect.applicativeEffect)(Data_Foldable.foldableArray)(actions);
}
export function forThrows(counter) {
  return /* @__PURE__ */ Data_Foldable.for_(Effect.applicativeEffect)(Data_Foldable.foldableArray)([
    1 | 0,
    2 | 0,
    3 | 0
  ])((element) => {
    const $condition = element === (2 | 0);
    const $action = Effect_Exception.throw("two");
    return () => {
      if ($condition) {
        $action();
      }
      const section312 = counter.value;
      const $value = section312 + element | 0;
      counter.value = $value;
      return Data_Unit.unit;
    };
  });
}
export function forRange(counter) {
  return (count) => {
    return /* @__PURE__ */ Data_Foldable.for_(Effect.applicativeEffect)(Data_Foldable.foldableArray)(Data_Array.range(1 | 0)(count))((element) => {
      return () => {
        const section355 = counter.value;
        const $value = section355 + element | 0;
        counter.value = $value;
        return Data_Unit.unit;
      };
    });
  };
}
export function stSum(elements) {
  const $function = Control_Monad_ST_Internal.run;
  return $function(() => {
    let total = 0 | 0;
    const $action = /* @__PURE__ */ Data_Foldable.for_(Control_Monad_ST_Internal.applicativeST)(Data_Foldable.foldableArray)(elements)((element) => {
      return () => {
        const section400 = total;
        const $value = section400 + element | 0;
        return total = $value;
      };
    });
    const $unit = $action();
    return total;
  });
}
export const mark = $foreign["mark"];
export const fresh = /* @__PURE__ */ (() => {
  return () => {
    return { value: 0 | 0 };
  };
})();
