module Data.Newtype where

import Prim.Row (class Nub)

class Newtype :: Type -> Type -> Nub () () => Type -> Constraint
class Newtype a b c
