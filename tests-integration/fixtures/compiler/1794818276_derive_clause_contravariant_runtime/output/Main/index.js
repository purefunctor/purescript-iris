import "../Data.Functor.Contravariant/index.js";
import "../Data.Profunctor/index.js";
import "../Data.Show/index.js";
export const contravariantPredicate = { cmap: ($function) => (value) => (argument) => value($function(argument)) };
export const profunctorTransform = { dimap: (firstFunction) => (secondFunction) => (value) => (argument) => secondFunction(value(firstFunction(argument))) };
export const predicate = true;
export const transformed = "11!";
