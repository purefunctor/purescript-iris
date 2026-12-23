module Main where

import Hidden (makeAge)
import Prim.Coerce (class Coercible)

coerceInt :: forall a. Coercible a Int => a -> Int
coerceInt _ = 0

age = coerceInt (makeAge 0)
