export const contravariantPredicate = { cmap: ($function) => (value) => (argument) => value($function(argument)) };
export const profunctorTransform = { dimap: (firstFunction) => (secondFunction) => (value) => (argument) => secondFunction(value(firstFunction(argument))) };
export const predicate = true;
export const transformed = "11!";
