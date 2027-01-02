import "../Control.Bind/index.js";
import "../Control.Monad.ST.Internal/index.js";
import "../Foreign.Object/index.js";
import * as Foreign_Object_ST from "../Foreign.Object.ST/index.js";
import { bind_ as Control_Monad_ST_Internal_bind_ } from "../Control.Monad.ST.Internal/foreign.js";
export function update(key) {
  return (value) => {
    return (object) => {
      const $key = key(1 | 0);
      const $value = value(2 | 0);
      const $object = object(3 | 0);
      return () => {
        $object[$key] = $value;
        const $key$1 = key(4 | 0);
        delete $object[$key$1];
        return $object;
      };
    };
  };
}
export function chain(f) {
  const $action = Control_Monad_ST_Internal_bind_(Foreign_Object_ST.new)(Foreign_Object_ST.poke("a")(f(2 | 0)));
  let bindValue;
  const bindValue$1 = $action();
  bindValue$1["b"] = 1 | 0;
  bindValue = bindValue$1;
  delete bindValue["a"];
  return bindValue;
}
