import * as Data_Function from "../Data.Function/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function both(items) {
  return /* @__PURE__ */ showArrayIntDictShow([...items, 1 | 0]) + /* @__PURE__ */ Data_Show.show(showArrayStringDict)([...items, "a"]);
}
export function none($unit) {
  return [];
}
const showArrayIntDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showInt);
const showArrayStringDict = /* @__PURE__ */ Data_Show.showArray(Data_Show.showString);
const showIntDictShow = /* @__PURE__ */ Data_Show.show(Data_Show.showInt);
const showArrayIntDictShow = /* @__PURE__ */ Data_Show.show(showArrayIntDict);
export const newItems = /* @__PURE__ */ (() => {
  const $value = [];
  return () => {
    return $value;
  };
})();
export const newNested = /* @__PURE__ */ (() => {
  const $value = [[]];
  return () => {
    return $value;
  };
})();
export const newRecord = /* @__PURE__ */ (() => {
  const $value = {
    items: [],
    count: 1 | 0
  };
  return () => {
    return $value;
  };
})();
export const newThunk = /* @__PURE__ */ (() => {
  const $value = ($unit) => [];
  return () => {
    return $value;
  };
})();
export const newSynonym = /* @__PURE__ */ (() => {
  const $value = [];
  return () => {
    return $value;
  };
})();
export const inCase = /* @__PURE__ */ (() => {
  return () => {
    return ((items) => {
      const empty = items;
      return both(empty);
    })(newItems());
  };
})();
export const inLet = /* @__PURE__ */ (() => {
  return () => {
    return ((items) => {
      const empty = items;
      return both(empty);
    })(newItems());
  };
})();
export const inGuard = /* @__PURE__ */ (() => {
  return () => {
    return ((items) => {
      {
        const empty = items;
        return both(empty);
      }
      throw new Error("Pattern match failure");
    })(newItems());
  };
})();
export const nested = /* @__PURE__ */ (() => {
  return () => {
    return ((items) => {
      const empty = items;
      return /* @__PURE__ */ Data_Show.show(/* @__PURE__ */ Data_Show.showArray(showArrayIntDict))([...empty, [1 | 0]]) + /* @__PURE__ */ Data_Show.show(/* @__PURE__ */ Data_Show.showArray(showArrayStringDict))([...empty, ["a"]]);
    })(newNested());
  };
})();
export const recordField = /* @__PURE__ */ (() => {
  return () => {
    return (($record) => {
      const items = $record.items;
      const count = $record.count;
      const empty = items;
      return both(empty) + /* @__PURE__ */ showIntDictShow(count);
    })(newRecord());
  };
})();
export const wholeRecord = /* @__PURE__ */ (() => {
  return () => {
    return ((record) => {
      const empty = record;
      return both(empty.items) + /* @__PURE__ */ showIntDictShow(empty.count);
    })(newRecord());
  };
})();
export const functionResult = /* @__PURE__ */ (() => {
  return () => {
    return ((thunk) => {
      const make = thunk;
      return both(make(Data_Unit.unit));
    })(newThunk());
  };
})();
export const synonym = /* @__PURE__ */ (() => {
  return () => {
    return ((items) => {
      const empty = items;
      return both(empty);
    })(newSynonym());
  };
})();
export const otherStatement = /* @__PURE__ */ (() => {
  return () => {
    let $function;
    $function = ((items) => {
      return (count) => {
        const empty = items;
        return both(empty) + /* @__PURE__ */ showIntDictShow(count);
      };
    })(newItems());
    let $argument;
    $argument = 1 | 0;
    return $function($argument);
  };
})();
export const localAdo = /* @__PURE__ */ (() => {
  const $scrutinee = none(Data_Unit.unit);
  const items = $scrutinee;
  const empty = items;
  const $function = (others) => both(empty) + /* @__PURE__ */ showArrayIntDictShow(/* @__PURE__ */ Data_Functor.map(Data_Functor.functorArray)(Data_Function.const(1 | 0))(others));
  const $action = (($unit) => {
    const $function$1 = (others$1) => others$1;
    return () => {
      let $value;
      $value = items;
      return $function$1($value);
    };
  })(Data_Unit.unit);
  return () => {
    return $function($action());
  };
})();
export const twoForalls = /* @__PURE__ */ (() => {
  return () => {
    return ((items) => {
      const $scrutinee = {
        items,
        nothing: "Nothing"
      };
      const shared = $scrutinee;
      return both(shared.items);
    })(newItems());
  };
})();
