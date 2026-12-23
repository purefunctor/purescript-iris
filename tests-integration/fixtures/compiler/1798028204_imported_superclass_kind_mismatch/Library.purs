module Library where

type Q :: Type -> Constraint
type Q a = (forall b. a)
