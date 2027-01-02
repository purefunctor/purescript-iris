import "../Control.Bind/index.js";
import "../Control.Monad.ST.Internal/index.js";
import * as Foreign_Object from "../Foreign.Object/index.js";
import * as Foreign_Object_ST from "../Foreign.Object.ST/index.js";
import { bind_ as Control_Monad_ST_Internal_bind_ } from "../Control.Monad.ST.Internal/foreign.js";
export function update(key) {
  return (value) => {
    return (object) => {
      const $action = Foreign_Object_ST.poke(key(1 | 0))(value(2 | 0))(object(3 | 0));
      return () => {
        const target = $action();
        return Foreign_Object_ST.delete(key(4 | 0))(target)();
      };
    };
  };
}
export function chain(f) {
  return Foreign_Object.runST(Control_Monad_ST_Internal_bind_(Control_Monad_ST_Internal_bind_(Control_Monad_ST_Internal_bind_(Foreign_Object_ST.new)(Foreign_Object_ST.poke("a")(f(2 | 0))))(Foreign_Object_ST.poke("b")(1 | 0)))(Foreign_Object_ST.delete("a")));
}
