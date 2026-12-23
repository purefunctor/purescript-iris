module Main where

import Hidden (Hidden)
import Prim.Coerce (class Coercible)

pair :: forall a b. Coercible a Int => Coercible b Int => a -> b -> Int
pair _ _ = 0

declared :: Hidden -> Int
declared x = pair x x

inferred x = pair (x :: Hidden) x

class Sized a where
  sized :: a -> Int

instance Sized Hidden where
  sized x = pair x x
