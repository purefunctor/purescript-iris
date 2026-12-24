import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export const Box = ($value0) => ({
  tag: "Box",
  _1: $value0
});
export function keep(value) {
  return ($b) => {
    return value;
  };
}
export function same(value) {
  return ($a) => {
    return value;
  };
}
export function exchange(ref) {
  return (next) => {
    return () => {
      const previous = ref.value;
      const $value = {
        tag: "Just",
        _1: next
      };
      ref.value = $value;
      return Data_Maybe.fromMaybe(next)(previous);
    };
  };
}
export function text($box) {
  if ($box.tag === "Box") {
    const { _1: box } = $box;
    const $action = box.run(1 | 0);
    return () => {
      const $int = $action();
      return box.run("text")();
    };
  } else {
    throw new Error("Pattern match failure");
  }
}
export const runner = /* @__PURE__ */ (() => {
  return { run: (value) => {
    return () => {
      return value;
    };
  } };
})();
export const boxed = /* @__PURE__ */ (() => {
  const $value = {
    tag: "Box",
    _1: runner
  };
  return () => {
    return $value;
  };
})();
export const abstracted = /* @__PURE__ */ (() => {
  const shared = (count) => {
    return keep(() => {
      const ref = { value: "Nothing" };
      return {
        tag: "Box",
        _1: { run: (next) => exchange(ref)(next) }
      };
    })(($argument0) => user(count));
  };
  const user = (count$1) => {
    return keep(same(shared(count$1))(boxed))(($argument0$1) => user(count$1));
  };
  const $action = user(Data_Unit.unit);
  return () => {
    const bindValue = $action();
    return text(bindValue)();
  };
})();
export const named = /* @__PURE__ */ (() => {
  const shared = (count) => {
    return keep(() => {
      const ref = { value: "Nothing" };
      return {
        tag: "Box",
        _1: { run: (next) => exchange(ref)(next) }
      };
    })(($argument0) => user(count));
  };
  const user = (count$1) => {
    return keep(same(shared(count$1))(boxed))(($argument0$1) => user(count$1));
  };
  const $action = user(Data_Unit.unit);
  return () => {
    const bindValue = $action();
    return text(bindValue)();
  };
})();
