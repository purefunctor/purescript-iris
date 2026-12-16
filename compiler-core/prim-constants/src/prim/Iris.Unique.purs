module Iris.Unique where

foreign import data Key :: Type -> Type
type role Key nominal

class Unique :: Type -> Constraint
class Unique a where
  unique :: Key a
