import * as Control_Apply from "../Control.Apply/index.js";
import * as Data_Eq from "../Data.Eq/index.js";
import * as Data_Function from "../Data.Function/index.js";
import * as Data_HeytingAlgebra from "../Data.HeytingAlgebra/index.js";
import * as Data_Maybe from "../Data.Maybe/index.js";
import * as Data_Ring from "../Data.Ring/index.js";
import * as Data_Unit from "../Data.Unit/index.js";
export function distance(project) {
  return Data_Function.on(Data_Ring.sub(Data_Ring.ringInt))(project);
}
export function select(f) {
  return (g) => {
    return Control_Apply.apply(Control_Apply.applyFn)(f)(g);
  };
}
export function staged(f) {
  return (b) => {
    const h = Data_HeytingAlgebra.implies(Data_HeytingAlgebra.heytingAlgebraBoolean)(f(Data_Unit.unit));
    return h(b);
  };
}
export function changed(enabled) {
  return (previous) => {
    return (current) => {
      return enabled && Data_Eq.notEq(Data_Maybe.eqMaybe(Data_Eq.eqRec({})(Data_Eq.eqRowCons(Data_Eq.eqRowCons(Data_Eq.eqRowNil)({})({ reflectSymbol: ($proxy) => "start" })(Data_Eq.eqInt))({})({ reflectSymbol: ($proxy) => "end" })(Data_Eq.eqInt))))(previous)(current);
    };
  };
}
