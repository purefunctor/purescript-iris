import "../Data.Functor.Contravariant/index.js";
import "../Data.Profunctor/index.js";
import "../Data.Show/index.js";
import { showIntImpl as Data_Show_showIntImpl } from "../Data.Show/foreign.js";
export const contravariantPredicate = { cmap: ($function) => (value) => (argument) => value($function(argument)) };
export const profunctorTransform = { dimap: (firstFunction) => (secondFunction) => (value) => (argument) => secondFunction(value(firstFunction(argument))) };
export const predicate = true;
export const transformed = Data_Show_showIntImpl(11 | 0) + "!";
