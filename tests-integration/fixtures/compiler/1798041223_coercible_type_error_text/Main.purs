module Main where

import Prim.Coerce (class Coercible)
import Prim.TypeError (Doc, Text)

data Box :: Doc -> Type
data Box message = Box

type role Box representational

coercible :: forall a b. Coercible a b => a -> b -> Int
coercible _ _ = 1

main :: Int
main = coercible (Box :: Box (Text "a")) (Box :: Box (Text "b"))
