import * as Control_Bind from "../Control.Bind/index.js";
import * as Data_Show from "../Data.Show/index.js";
import * as Effect from "../Effect/index.js";
import * as Effect_Console from "../Effect.Console/index.js";
export const main = /* @__PURE__ */ (() => {
  const $function = Control_Bind.join(Effect.bindEffect);
  const $value$1 = [];
  return /* @__PURE__ */ $function(() => {
    return ((reference) => {
      const $value = [1 | 0];
      return () => {
        reference.value = $value;
        const text = reference.value;
        return Effect_Console.log(/* @__PURE__ */ Data_Show.show(/* @__PURE__ */ Data_Show.showArray(Data_Show.showString))(text))();
      };
    })({ value: $value$1 });
  });
})();
