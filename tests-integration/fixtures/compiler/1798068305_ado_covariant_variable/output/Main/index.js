import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Function from "../Data.Function/index.js";
import * as Data_Functor from "../Data.Functor/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
import * as Effect from "../Effect/index.js";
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
  const $function = (text) => both(empty) + text;
  const $action = (($unit) => {
    const $function$1 = (count) => /* @__PURE__ */ showIntDictShow(count) + /* @__PURE__ */ showArrayIntDictShow(/* @__PURE__ */ Data_Functor.map(Data_Functor.functorArray)(Data_Function.const(1 | 0))([...items, ...items]));
    return () => {
      let $value;
      $value = 1 | 0;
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
export const newCell = /* @__PURE__ */ (() => {
  const $value = [];
  return () => {
    return { value: $value };
  };
})();
export const writtenToCell = /* @__PURE__ */ (() => {
  const $function = Control_Bind.join(Effect.bindEffect);
  return /* @__PURE__ */ $function(() => {
    let $function$1;
    $function$1 = ((items) => {
      return (cell) => {
        const shared = items;
        return () => {
          cell.value = items;
          return both(shared);
        };
      };
    })(newItems());
    return $function$1(newCell());
  });
})();
export const writtenToOuterCell = /* @__PURE__ */ (() => {
  const $function = Control_Bind.join(Effect.bindEffect);
  return /* @__PURE__ */ $function(() => {
    return ((cell) => {
      const $function$1 = Control_Bind.join(Effect.bindEffect);
      return /* @__PURE__ */ $function$1(() => {
        return ((items) => {
          const shared = items;
          return () => {
            cell.value = items;
            const written = cell.value;
            return both(shared) + /* @__PURE__ */ showIntDictShow(written.length);
          };
        })(newItems());
      });
    })(newCell());
  });
})();
export const writtenInLocalAdo = /* @__PURE__ */ (() => {
  const $function = Control_Bind.join(Effect.bindEffect);
  return /* @__PURE__ */ $function(() => {
    return ((cell) => {
      const $action = (($unit) => {
        const $function$1 = Control_Bind.join(Effect.bindEffect);
        return /* @__PURE__ */ $function$1(() => {
          return ((items) => {
            const shared = items;
            return () => {
              cell.value = items;
              return both(shared);
            };
          })(newItems());
        });
      })(Data_Unit.unit);
      return () => {
        const text = $action();
        const written = cell.value;
        return text + /* @__PURE__ */ showIntDictShow(written.length);
      };
    })(newCell());
  });
})();
export const kindSynonym = /* @__PURE__ */ (() => {
  return () => {
    return ((items) => {
      const empty = items;
      return both(empty);
    })(newItems());
  };
})();
