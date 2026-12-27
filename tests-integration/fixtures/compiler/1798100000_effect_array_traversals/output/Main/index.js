import * as Control_Monad_ST_Internal from "../Control.Monad.ST.Internal/index.js";
import "../Data.Array/index.js";
import * as Data_Foldable from "../Data.Foldable/index.js";
import "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Exception from "../Effect.Exception/index.js";
import { rangeImpl as Data_Array_rangeImpl } from "../Data.Array/foreign.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
import * as $foreign from "./foreign.js";
export function forConstruction(counter) {
  return (elements) => {
    const $array = mark("elements")(elements);
    const $length = $array.length;
    const $actions = [];
    for (let $index = $length - 1; $index >= 0; $index--) {
      const element = $array[$index];
      const $function = mark("element " + /* @__PURE__ */ Data_Show_showIntImpl(element));
      $actions.push($function(() => {
        const section124 = counter.value;
        const $value = section124 + element | 0;
        counter.value = $value;
        return Data_Unit.unit;
      }));
    }
    return () => {
      for (let $index$1 = $length - 1; $index$1 >= 0; $index$1--) {
        $actions[$index$1]();
      }
      return Data_Unit.unit;
    };
  };
}
export function traverseArgumentOrder($function) {
  return (elements) => {
    const traverseFunction = mark("function")($function);
    const $array = mark("elements")(elements);
    const $length = $array.length;
    const $actions = [];
    for (let $index = $length - 1; $index >= 0; $index--) {
      $actions.push(traverseFunction($array[$index]));
    }
    return () => {
      for (let $index$1 = $length - 1; $index$1 >= 0; $index$1--) {
        $actions[$index$1]();
      }
      return Data_Unit.unit;
    };
  };
}
export function traverseResults(counter) {
  return (elements) => {
    const $length = elements.length;
    const $actions = [];
    for (let $index = $length - 1; $index >= 0; $index--) {
      const element = elements[$index];
      $actions.push(() => {
        const section200 = counter.value;
        const $value = section200 + element | 0;
        return counter.value = $value;
      });
    }
    return () => {
      for (let $index$1 = $length - 1; $index$1 >= 0; $index$1--) {
        $actions[$index$1]();
      }
      return Data_Unit.unit;
    };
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
  return () => {
    const $length = actions.length;
    for (let $index = 0; $index < $length; $index++) {
      actions[$index]();
    }
    return Data_Unit.unit;
  };
}
export function forThrows(counter) {
  const $array = [
    1 | 0,
    2 | 0,
    3 | 0
  ];
  const $length = $array.length;
  const $actions = [];
  for (let $index = $length - 1; $index >= 0; $index--) {
    const element = $array[$index];
    const $condition = element === (2 | 0);
    const $action = Effect_Exception.throw("two");
    $actions.push(() => {
      if ($condition) {
        $action();
      }
      const section312 = counter.value;
      const $value = section312 + element | 0;
      counter.value = $value;
      return Data_Unit.unit;
    });
  }
  return () => {
    for (let $index$1 = $length - 1; $index$1 >= 0; $index$1--) {
      $actions[$index$1]();
    }
    return Data_Unit.unit;
  };
}
export function forRange(counter) {
  return (count) => {
    const $array = Data_Array_rangeImpl(1 | 0, count);
    const $length = $array.length;
    const $actions = [];
    for (let $index = $length - 1; $index >= 0; $index--) {
      const element = $array[$index];
      $actions.push(() => {
        const section355 = counter.value;
        const $value = section355 + element | 0;
        counter.value = $value;
        return Data_Unit.unit;
      });
    }
    return () => {
      for (let $index$1 = $length - 1; $index$1 >= 0; $index$1--) {
        $actions[$index$1]();
      }
      return Data_Unit.unit;
    };
  };
}
export function stSum(elements) {
  const $function = Control_Monad_ST_Internal.run;
  return $function(() => {
    let total = 0 | 0;
    const $length = elements.length;
    const $actions = [];
    for (let $index = $length - 1; $index >= 0; $index--) {
      const element = elements[$index];
      $actions.push(() => {
        const section400 = total;
        const $value = section400 + element | 0;
        return total = $value;
      });
    }
    for (let $index$1 = $length - 1; $index$1 >= 0; $index$1--) {
      $actions[$index$1]();
    }
    return total;
  });
}
export const mark = $foreign["mark"];
export const fresh = /* @__PURE__ */ (() => {
  return () => {
    return { value: 0 | 0 };
  };
})();
